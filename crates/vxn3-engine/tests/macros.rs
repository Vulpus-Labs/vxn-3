//! The macros (ADR 0002 §4, ticket 0038). The snare's Character is a
//! Body/Noise balance whose ends are shaped as 0024's Weight and Crack
//! were: toward −1 a lower body and a low shelf, toward +1 more
//! transient. Each end is its balance plus those moves, as making them
//! by hand would be; at 0 the snare plays as voiced.

#![allow(clippy::cast_precision_loss)]

use silkscreen_bridge::Engine;
use vxn3_engine::{Drums, balance};
use vxn3_params::{Global, Param, Voice, VoiceParam, def};

const SR: f32 = 48_000.0;

/// The snare hit after `settings` (its own parameters), the bus a
/// delay: left.
fn render(settings: &[(VoiceParam, f32)]) -> Vec<f32> {
    let mut e = Drums::loaded(SR);
    e.set(Param::Global(Global::BusMix), 0.0);
    for &(p, x) in settings {
        e.set(Param::Voice(Voice::Snare, p), x);
    }
    e.hit(Voice::Snare, 1.0);
    let (mut left, mut right) = (vec![0.0; 24_000], vec![0.0; 24_000]);
    for (l, r) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        e.process(&mut [l, r]);
    }
    left
}

fn same(a: &[f32], b: &[f32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

/// Within float rounding of each other: layer gains set as dB by hand
/// aren't bit for bit Character's products.
fn close(a: &[f32], b: &[f32]) -> bool {
    let peak = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    let worst = a
        .iter()
        .zip(b)
        .fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    println!("worst difference {:.2e} of peak", worst / peak);
    worst < 1e-4 * peak
}

fn value(p: VoiceParam) -> f32 {
    Drums::loaded(SR).value(Param::Voice(Voice::Snare, p))
}

/// The snare's Balance tilt at its default kit, dB.
fn tilt() -> f32 {
    balance::tilt(Voice::Snare, def::DEFAULT_KIT as f32)
}

/// A gain as dB.
fn db(gain: f32) -> f32 {
    20.0 * gain.log10()
}

#[test]
fn the_snares_character_is_weight_and_crack() {
    assert_eq!(
        def::VOICES[Voice::Snare.position()].character,
        def::Character::WeightCrack
    );
    assert_eq!(def::Character::WeightCrack.name(), "Weight/Crack");
}

#[test]
fn crack_is_the_balance_and_more_transient() {
    let x = 0.5;
    let by_macro = render(&[(VoiceParam::Character, x)]);
    // The body down to half; the noise and PCM up by their share of the
    // tilt, if they're the quieter end; Transient up.
    let rest = x * (-tilt()).max(0.0);
    let by_hand = render(&[
        (
            VoiceParam::BodyLevel,
            value(VoiceParam::BodyLevel) + db(1.0 - x),
        ),
        (VoiceParam::NoiseLevel, value(VoiceParam::NoiseLevel) + rest),
        (VoiceParam::PcmLevel, value(VoiceParam::PcmLevel) + rest),
        (
            VoiceParam::Transient,
            value(VoiceParam::Transient) + x * def::CRACK_TRANSIENT,
        ),
    ]);
    assert!(close(&by_macro, &by_hand));
    // Without the transient, it isn't.
    let balance_only = render(&[
        (
            VoiceParam::BodyLevel,
            value(VoiceParam::BodyLevel) + db(1.0 - x),
        ),
        (VoiceParam::NoiseLevel, value(VoiceParam::NoiseLevel) + rest),
        (VoiceParam::PcmLevel, value(VoiceParam::PcmLevel) + rest),
    ]);
    assert!(!close(&by_macro, &balance_only));
}

#[test]
fn weight_is_the_balance_a_lower_body_and_a_low_shelf() {
    let x = -0.5;
    let by_macro = render(&[(VoiceParam::Character, x)]);
    // The noise and PCM down to half, the body up by its share of the
    // tilt, its tune down: by hand, all but the shelf.
    let first = -x * tilt().max(0.0);
    let half = db(1.0 + x);
    let by_hand = render(&[
        (VoiceParam::BodyLevel, value(VoiceParam::BodyLevel) + first),
        (VoiceParam::NoiseLevel, value(VoiceParam::NoiseLevel) + half),
        (VoiceParam::PcmLevel, value(VoiceParam::PcmLevel) + half),
        (
            VoiceParam::BodyTune,
            value(VoiceParam::BodyTune) - x * def::WEIGHT_SEMIS,
        ),
    ]);
    // The shelf on top: louder in the lows than the moves by hand, by
    // up to its 3 dB at half travel.
    let energy = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
    let more = 10.0 * (energy(&by_macro) / energy(&by_hand)).log10();
    println!("Weight 0.5 over its balance and tune alone: {more:+.2} dB (the shelf)");
    assert!(more > 0.3 && more < 3.0, "{more}");
}

#[test]
fn at_zero_the_snare_plays_as_voiced() {
    let voiced = render(&[]);
    for end in [-1.0, 1.0] {
        let back = render(&[(VoiceParam::Character, end), (VoiceParam::Character, 0.0)]);
        assert!(same(&back, &voiced), "from {end}");
    }
}

#[test]
fn transient_stays_automatable_under_crack() {
    // Crack's share is added to Transient as set, and comes off again.
    let mut e = Drums::loaded(SR);
    e.set(Param::Voice(Voice::Snare, VoiceParam::Character), 1.0);
    e.set(Param::Voice(Voice::Snare, VoiceParam::Transient), -0.5);
    assert!((e.value(Param::Voice(Voice::Snare, VoiceParam::Transient)) + 0.5).abs() < 1e-6);
    let back = render(&[
        (VoiceParam::Character, 1.0),
        (VoiceParam::Transient, -0.5),
        (VoiceParam::Character, 0.0),
    ]);
    assert!(same(&back, &render(&[(VoiceParam::Transient, -0.5)])));
}
