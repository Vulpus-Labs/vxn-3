//! Accent from velocity (ADR 0001 §8, ticket 0022): a full-velocity hit
//! plays as set; a softer one is quieter, less snappy and less driven,
//! by the voice's Accent depth, and holds the gate for less, by Accent
//! to Hold. Velocity → PCM stays separate.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use silkscreen_bridge::Engine;
use vxn3_engine::{Drums, LATENCY};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

/// `voice` dry and undegraded, chain flat, Accent depth 1, then
/// `settings`.
fn engine(voice: Voice, settings: &[(VoiceParam, f32)]) -> Drums {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.set_param(Param::Global(Global::ReturnLevel).index(), -60.0);
    let p = |v| Param::Voice(voice, v).index();
    for (v, x) in [
        (VoiceParam::BodyDegrade, 0.0),
        (VoiceParam::NoiseDegrade, 0.0),
        (VoiceParam::PcmDegrade, 0.0),
        (VoiceParam::Drive, 0.0),
        (VoiceParam::Transient, 0.0),
        (VoiceParam::Accent, 1.0),
    ]
    .iter()
    .chain(settings)
    {
        e.set_param(p(*v), *x);
    }
    e
}

fn play(voice: Voice, velocity: f32, settings: &[(VoiceParam, f32)], len: usize) -> Vec<f32> {
    let mut e = engine(voice, settings);
    e.hit(voice, velocity);
    let (mut left, mut right) = (vec![0.0; len], vec![0.0; len]);
    for (l, r) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        e.process(&mut [l, r]);
    }
    left
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

fn db(x: f32) -> f32 {
    20.0 * x.log10()
}

/// After the attack: 30 ms from the hit's sound on, where the transient
/// (which accent also moves) has let go.
fn after_attack(x: &[f32]) -> &[f32] {
    &x[LATENCY as usize + 1_440..]
}

const BODY: [(VoiceParam, f32); 2] = [
    (VoiceParam::NoiseLevel, -60.0),
    (VoiceParam::PcmLevel, -60.0),
];
const NOISE: [(VoiceParam, f32); 2] = [
    (VoiceParam::BodyLevel, -60.0),
    (VoiceParam::PcmLevel, -60.0),
];

#[test]
fn a_softer_hit_is_quieter_and_less_snappy() {
    // Velocity 0.5 at depth 1: softness 0.5, the body 9 dB down, the
    // noise 6 dB more, after the attack.
    let n = 9_600;
    let level = |s: &[(VoiceParam, f32)]| {
        let (soft, full) = (play(Voice::Snare, 0.5, s, n), play(Voice::Snare, 1.0, s, n));
        db(rms(after_attack(&soft)) / rms(after_attack(&full)))
    };
    let (body, noise) = (level(&BODY), level(&NOISE));
    println!("velocity 0.5 against 1: body {body:+.2} dB, noise {noise:+.2} dB");
    assert!((body + 9.0).abs() < 0.05, "{body}");
    assert!((noise + 15.0).abs() < 0.05, "{noise}");
    // At depth 0, velocity changes nothing.
    let flat = [BODY[0], BODY[1], (VoiceParam::Accent, 0.0)];
    let (a, b) = (
        play(Voice::Snare, 0.3, &flat, n),
        play(Voice::Snare, 1.0, &flat, n),
    );
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn a_softer_hit_has_less_transient_and_less_drive() {
    let n = 9_600;
    // Transient: the attack's peak over the body's level just after,
    // each hit against itself, so level doesn't count.
    let set = [BODY[0], BODY[1], (VoiceParam::Transient, 1.0)];
    let crest = |v| {
        let x = play(Voice::Snare, v, &set, n);
        let at = LATENCY as usize;
        let peak = x[at..at + 240].iter().fold(0f32, |m, s| m.max(s.abs()));
        db(peak / rms(&x[at + 960..at + 2_880]))
    };
    let (full, soft) = (crest(1.0), crest(0.5));
    println!("transient 1: attack over body {full:.2} dB at velocity 1, {soft:.2} dB at 0.5");
    assert!(full > soft + 1.0);
    // Drive: what the drive adds (on against off), against the clean
    // hit, on the low tom's sine.
    let distortion = |v| {
        let s = [BODY[0], BODY[1]];
        let clean = play(Voice::LowTom, v, &s, n);
        let driven = play(
            Voice::LowTom,
            v,
            &[BODY[0], BODY[1], (VoiceParam::Drive, 1.0)],
            n,
        );
        let d: Vec<f32> = driven.iter().zip(&clean).map(|(a, b)| a - b).collect();
        db(rms(&d) / rms(&clean))
    };
    let (full, soft) = (distortion(1.0), distortion(0.5));
    println!("drive 1: drive's share {full:.1} dB at velocity 1, {soft:.1} dB at 0.5");
    assert!(full > soft + 3.0);
}

#[test]
fn with_velocity_to_pcm_at_zero_accent_scales_but_keeps_the_layer() {
    // The PCM layer alone: after the attack, a soft hit is the full one,
    // scaled; another velocity layer would differ throughout.
    let set = [
        (VoiceParam::BodyLevel, -60.0),
        (VoiceParam::NoiseLevel, -60.0),
    ];
    let n = 9_600;
    let (full, soft) = (
        play(Voice::Snare, 1.0, &set, n),
        play(Voice::Snare, 0.5, &set, n),
    );
    let g = 10f32.powf(-9.0 / 20.0);
    let (full, soft) = (after_attack(&full), after_attack(&soft));
    let d: Vec<f32> = soft.iter().zip(full).map(|(s, f)| s - f * g).collect();
    let residue = db(rms(&d) / rms(soft));
    println!("PCM: soft against full × −9 dB: {residue:.1} dB");
    assert!(residue < -80.0, "{residue}");
}

/// Samples from the gate's opening to its release's half-way point.
fn half(e: &mut Drums, len: usize) -> usize {
    let mut gates = Vec::with_capacity(len);
    for _ in 0..len {
        let (mut l, mut r) = ([0.0], [0.0]);
        e.process(&mut [&mut l, &mut r]);
        gates.push(e.gate());
    }
    let start = gates.iter().position(|&g| g > 0.0).unwrap();
    let open = start + gates[start..].iter().position(|&g| g >= 1.0).unwrap();
    (open..len).find(|&i| gates[i] <= 0.5).unwrap() - start
}

#[test]
fn accented_snares_hold_the_gate_longer_by_the_set_amount() {
    // Hold 250 ms, release 30 ms (half-way 15 ms in); the snare at
    // depth 0.5. Velocity 0.5: softness 0.25, so at Accent to Hold 1
    // the hold loses an eighth (0.5 × 0.25), at 0 nothing.
    for (amount, velocity, ms) in [
        (1.0, 1.0, 250.0),
        (1.0, 0.5, 218.75),
        (1.0, 0.0, 187.5),
        (0.0, 0.5, 250.0),
    ] {
        let mut e = Drums::loaded(SR);
        e.set_param(Param::Global(Global::BusMix).index(), 0.0);
        e.set_param(Param::Global(Global::GateHold).index(), 250.0);
        e.set_param(Param::Global(Global::AccentHold).index(), amount);
        e.set_param(Param::Voice(Voice::Snare, VoiceParam::Accent).index(), 0.5);
        e.hit(Voice::Snare, velocity);
        let got = half(&mut e, 24_000);
        let want = ((ms + 15.0) * 0.001 * SR).round() as usize;
        assert!(
            got.abs_diff(want) <= 1,
            "{amount}, {velocity}: {got} against {want}"
        );
    }
}
