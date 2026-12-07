//! The reverb's gate (ADR 0001 §6, ticket 0016): keyed by the hits of
//! the voices that send, open with their sound, for the hold in ms or
//! synced to the host's tempo, then released.

// The gate's gains are compared exactly: it lands on 1 and 0.
#![allow(
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use silkscreen_bridge::{Engine, Transport};
use vxn3_engine::{Drums, LATENCY, VOICES_LATENCY};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

fn global(e: &mut Drums, g: Global, value: f32) {
    e.set_param(Param::Global(g).index(), value);
}

fn send(e: &mut Drums, v: Voice, value: f32) {
    e.set_param(Param::Voice(v, VoiceParam::Send).index(), value);
}

/// `n` samples, one at a time: the gate's gain after each, and the left
/// channel.
fn run(e: &mut Drums, n: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut gates, mut out) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for _ in 0..n {
        let (mut l, mut r) = ([0.0], [0.0]);
        e.process(&mut [&mut l, &mut r]);
        gates.push(e.gate());
        out.push(l[0]);
    }
    (gates, out)
}

/// Samples from the gate's opening to its release's half-way point, and
/// to its closing. The release is a smoothstep, symmetric about its
/// middle, so the first is the hold plus half the release. (Its start
/// can't be timed: a long release's first steps round to 1 in `f32`.)
fn open_for(gates: &[f32]) -> (usize, usize) {
    let start = gates.iter().position(|&g| g > 0.0).expect("the gate opens");
    let open = start
        + gates[start..]
            .iter()
            .position(|&g| g == 1.0)
            .expect("fully open");
    let half = (open..gates.len())
        .find(|&i| gates[i] <= 0.5)
        .expect("the gate releases");
    let closed = (half..gates.len())
        .find(|&i| gates[i] == 0.0)
        .expect("the gate closes");
    (half - start, closed - start)
}

fn samples(ms: f64) -> usize {
    (ms * 0.001 * f64::from(SR)).round() as usize
}

#[test]
fn a_snare_with_send_opens_the_gate_and_a_kick_without_does_not() {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.hit(Voice::Kick, 1.0);
    let (gates, _) = run(&mut e, 24_000);
    assert!(gates.iter().all(|&g| g == 0.0));

    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.hit(Voice::Snare, 1.0);
    let (gates, _) = run(&mut e, 24_000);
    // It opens with the snare's sound reaching the reverb,
    // VOICES_LATENCY samples after the hit.
    let start = gates.iter().position(|&g| g > 0.0).unwrap();
    assert_eq!(start, VOICES_LATENCY as usize);
    // 1 ms up.
    assert!(gates[start + 46] < 1.0 && gates[start + 48] == 1.0);
}

#[test]
fn the_send_alone_decides_no_routing() {
    // The kick given a send keys the gate; the snare without, doesn't.
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    send(&mut e, Voice::Kick, 0.5);
    e.hit(Voice::Kick, 1.0);
    assert!(run(&mut e, 2_000).0.iter().any(|&g| g > 0.0));
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    send(&mut e, Voice::Snare, 0.0);
    e.hit(Voice::Snare, 1.0);
    assert!(run(&mut e, 24_000).0.iter().all(|&g| g == 0.0));
}

#[test]
fn a_kick_without_send_sounds_as_with_the_return_off() {
    let render = |return_on: bool| {
        let mut e = Drums::loaded(SR);
        e.set_param(Param::Global(Global::BusMix).index(), 0.0);
        if !return_on {
            global(&mut e, Global::ReturnLevel, -60.0);
        }
        e.hit(Voice::Kick, 1.0);
        run(&mut e, 24_000).1
    };
    let (on, off) = (render(true), render(false));
    assert!(on.iter().zip(&off).all(|(a, b)| a.to_bits() == b.to_bits()));
}

#[test]
fn the_return_sounds_while_the_gate_is_open_and_not_after() {
    let render = |return_on: bool| {
        let mut e = Drums::loaded(SR);
        e.set_param(Param::Global(Global::BusMix).index(), 0.0);
        global(&mut e, Global::GateHold, 100.0);
        global(&mut e, Global::GateRelease, 10.0);
        if !return_on {
            global(&mut e, Global::ReturnLevel, -60.0);
        }
        e.hit(Voice::Snare, 1.0);
        run(&mut e, 24_000)
    };
    let ((gates, on), (_, off)) = (render(true), render(false));
    let (_, closed) = open_for(&gates);
    let closed = closed + LATENCY as usize;
    let diff = |r: std::ops::Range<usize>| r.map(|i| (on[i] - off[i]).abs()).fold(0.0f32, f32::max);
    assert!(diff(0..LATENCY as usize) == 0.0);
    assert!(diff(LATENCY as usize..closed) > 1e-3);
    assert!(diff(closed..on.len()) == 0.0);
}

#[test]
fn hold_in_ms_measured() {
    for (hold, release) in [(250.0, 30.0), (100.0, 5.0), (20.0, 500.0)] {
        let mut e = Drums::loaded(SR);
        e.set_param(Param::Global(Global::BusMix).index(), 0.0);
        global(&mut e, Global::GateHold, hold);
        global(&mut e, Global::GateRelease, release);
        e.hit(Voice::Snare, 1.0);
        let (gates, _) = run(&mut e, 48_000);
        let (half, closed) = open_for(&gates);
        let (hold, release) = (f64::from(hold), f64::from(release));
        assert!(
            half.abs_diff(samples(hold + release / 2.0)) <= 1,
            "hold {hold}: {half}"
        );
        assert!(closed.abs_diff(samples(hold + release)) <= 1, "{closed}");
        #[allow(clippy::cast_possible_truncation)]
        let hold = hold as f32;
        assert!((e.gate_hold_ms() - hold).abs() < f32::EPSILON);
    }
}

#[test]
fn hold_synced_to_the_hosts_tempo_measured() {
    // (bpm, Gate Division's step, the hold in ms)
    for (bpm, step, ms) in [
        (120.0, 5.0, 500.0),            // 1/4
        (90.0, 2.0, 1_000.0 / 4.5),     // 1/8T: a third of a beat
        (140.0, 1.0, 60_000.0 / 560.0), // 1/16
    ] {
        let mut e = Drums::loaded(SR);
        e.set_param(Param::Global(Global::BusMix).index(), 0.0);
        global(&mut e, Global::GateSync, 1.0);
        global(&mut e, Global::GateDivision, step);
        e.transport(&Transport {
            tempo: bpm,
            ..Transport::default()
        });
        e.hit(Voice::Snare, 1.0);
        let (gates, _) = run(&mut e, 48_000);
        // The default release, 30 ms.
        let (half, _) = open_for(&gates);
        assert!(
            half.abs_diff(samples(ms + 15.0)) <= 1,
            "{bpm} bpm, step {step}: {half}"
        );
        #[allow(clippy::cast_possible_truncation)]
        let ms = ms as f32;
        assert!((e.gate_hold_ms() - ms).abs() < 1e-3);
    }
}

#[test]
fn a_second_hit_holds_again_from_itself() {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    global(&mut e, Global::GateHold, 250.0);
    e.hit(Voice::Snare, 1.0);
    let (mut gates, _) = run(&mut e, 4_800);
    e.hit(Voice::Clap, 1.0);
    gates.extend(run(&mut e, 24_000).0);
    let (half, _) = open_for(&gates);
    assert!(half.abs_diff(samples(100.0 + 250.0 + 15.0)) <= 1, "{half}");
}

#[test]
fn release_is_smooth() {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    global(&mut e, Global::GateHold, 50.0);
    global(&mut e, Global::GateRelease, 100.0);
    e.hit(Voice::Snare, 1.0);
    let (gates, _) = run(&mut e, 24_000);
    let start = gates.iter().position(|&g| g > 0.0).unwrap();
    let release = &gates[start + 2_400 - 1..];
    let n = 0.1 * SR;
    for w in release.windows(2) {
        assert!(w[1] <= w[0]);
        assert!(w[0] - w[1] <= 1.5 / n + 1e-6);
    }
}
