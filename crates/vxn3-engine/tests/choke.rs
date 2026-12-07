//! Choke groups (ADR 0001 §8, ticket 0023): a hit fades the other
//! voices in its group over 3 ms, never its own.

#![allow(clippy::cast_precision_loss)]

use silkscreen_bridge::Engine;
use vxn3_engine::{Drums, LATENCY, SlotState};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;
/// The choke's fade, in samples.
const FADE: usize = 144;

fn run(e: &mut Drums, len: usize) -> Vec<f32> {
    let (mut left, mut right) = (vec![0.0; len], vec![0.0; len]);
    for (l, r) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        e.process(&mut [l, r]);
    }
    left
}

/// The open hat rung, then at `at` the closed hat, silenced by its
/// level so only the open hat is heard; or without the closed hat.
fn open_hat(choked: bool, at: usize, len: usize) -> Vec<f32> {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.set_param(Param::Global(Global::ReturnLevel).index(), -60.0);
    e.set_param(
        Param::Voice(Voice::OpenHat, VoiceParam::BodyDecay).index(),
        2_000.0,
    );
    e.set_param(
        Param::Voice(Voice::ClosedHat, VoiceParam::Level).index(),
        -60.0,
    );
    e.hit(Voice::OpenHat, 1.0);
    let mut out = run(&mut e, at);
    if choked {
        e.hit(Voice::ClosedHat, 1.0);
    }
    out.extend(run(&mut e, len - at));
    out
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn a_closed_hat_chokes_a_ringing_open_hat_without_a_click() {
    let (at, len) = (9_600, 19_200);
    let (choked, alone) = (open_hat(true, at, len), open_hat(false, at, len));
    let heard = at + LATENCY as usize;
    // Untouched before the choke. (The drive's linear-phase half-band
    // lets it in a few samples before it's heard, at a rounding.)
    assert!(
        choked[..at]
            .iter()
            .zip(&alone)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
    // Then gone: 3 ms of fade and the reconstruction filter's ring.
    let ringing = rms(&alone[heard - 960..heard]);
    let after = rms(&choked[heard + FADE + 48..]);
    let gone = 20.0 * (after / ringing).log10();
    println!("after the choke: {gone:.1} dB against the hat's ring");
    assert!(gone < -80.0, "{gone}");
    // No click: the fade adds at most the hat's level over the fade's
    // length to any step from one sample to the next.
    let step = |x: &[f32]| {
        x.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0f32, f32::max)
    };
    let window = heard - 2..heard + FADE + 48;
    let peak = alone[window.clone()]
        .iter()
        .fold(0f32, |m, s| m.max(s.abs()));
    let (with, without) = (step(&choked[window.clone()]), step(&alone[window]));
    println!("largest step: {with:.4} choked, {without:.4} ringing on");
    assert!(with <= without + peak / FADE as f32 * 1.01);
}

#[test]
fn the_fade_takes_3_ms() {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.hit(Voice::OpenHat, 1.0);
    run(&mut e, 4_800);
    e.hit(Voice::ClosedHat, 1.0);
    let states = |e: &Drums| e.slots(Voice::OpenHat).map(|s| s.state);
    assert_eq!(states(&e)[0], SlotState::Fading);
    let mut n: usize = 0;
    while states(&e)[0] != SlotState::Idle {
        run(&mut e, 1);
        n += 1;
    }
    assert!(n.abs_diff(FADE) <= 1, "{n}");
}

#[test]
fn a_voice_doesnt_choke_itself() {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.hit(Voice::OpenHat, 1.0);
    run(&mut e, 4_800);
    e.hit(Voice::OpenHat, 1.0);
    let s = e.slots(Voice::OpenHat).map(|s| s.state);
    assert_eq!(
        s,
        [SlotState::Sounding, SlotState::Sounding, SlotState::Idle]
    );
}

#[test]
fn only_its_group() {
    // The open hat out of the hats' group: the closed hat leaves it.
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.set_param(Param::Voice(Voice::OpenHat, VoiceParam::Choke).index(), 0.0);
    e.hit(Voice::OpenHat, 1.0);
    e.hit(Voice::ClosedHat, 1.0);
    assert_eq!(e.slots(Voice::OpenHat)[0].state, SlotState::Sounding);
    // Snare and clap put in group 2: they choke each other, not the hats.
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    for v in [Voice::Snare, Voice::Clap] {
        e.set_param(Param::Voice(v, VoiceParam::Choke).index(), 2.0);
    }
    e.hit(Voice::OpenHat, 1.0);
    e.hit(Voice::Snare, 1.0);
    e.hit(Voice::Clap, 1.0);
    assert_eq!(e.slots(Voice::Snare)[0].state, SlotState::Fading);
    assert_eq!(e.slots(Voice::OpenHat)[0].state, SlotState::Sounding);
}
