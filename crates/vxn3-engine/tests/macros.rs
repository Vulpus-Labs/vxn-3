//! The snare macros (ADR 0001 §8, ticket 0024): each moves its
//! parameters together, as moving them by hand would; the parameters
//! stay automatable under them; nothing else moves.

#![allow(clippy::cast_precision_loss)]

use silkscreen_bridge::Engine;
use vxn3_engine::Drums;
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

enum Set {
    G(Global, f32),
    S(VoiceParam, f32),
}

/// The snare (or `voice`) hit after `settings`, the bus a delay: left.
fn render(voice: Voice, settings: &[Set]) -> Vec<f32> {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    for s in settings {
        match *s {
            Set::G(g, x) => e.set_param(Param::Global(g).index(), x),
            Set::S(p, x) => e.set_param(Param::Voice(Voice::Snare, p).index(), x),
        }
    }
    e.hit(voice, 1.0);
    let (mut left, mut right) = (vec![0.0; 24_000], vec![0.0; 24_000]);
    for (l, r) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        e.process(&mut [l, r]);
    }
    left
}

fn same(a: &[f32], b: &[f32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn value(p: VoiceParam) -> f32 {
    Drums::loaded(SR).value(Param::Voice(Voice::Snare, p))
}

#[test]
fn crack_is_its_three_parameters_moved_together() {
    use Set::{G, S};
    let by_macro = render(Voice::Snare, &[G(Global::Crack, 0.5)]);
    let by_hand = render(
        Voice::Snare,
        &[
            S(VoiceParam::NoiseLevel, value(VoiceParam::NoiseLevel) + 3.0),
            S(VoiceParam::Transient, value(VoiceParam::Transient) + 0.25),
            S(VoiceParam::PcmLevel, value(VoiceParam::PcmLevel) + 3.0),
        ],
    );
    assert!(same(&by_macro, &by_hand));
    assert!(!same(&by_macro, &render(Voice::Snare, &[])));
}

#[test]
fn size_is_the_send_and_the_hold_moved_together() {
    use Set::{G, S};
    let by_macro = render(Voice::Snare, &[G(Global::Size, 1.0)]);
    let by_hand = render(
        Voice::Snare,
        &[
            S(VoiceParam::Send, value(VoiceParam::Send) + 0.3),
            G(Global::GateHold, 500.0),
        ],
    );
    assert!(same(&by_macro, &by_hand));
}

#[test]
fn weight_is_tune_and_level_and_a_low_shelf() {
    use Set::{G, S};
    let by_macro = render(Voice::Snare, &[G(Global::Weight, 1.0)]);
    let by_hand = render(
        Voice::Snare,
        &[
            S(VoiceParam::BodyTune, value(VoiceParam::BodyTune) - 2.0),
            S(VoiceParam::BodyLevel, value(VoiceParam::BodyLevel) + 4.0),
        ],
    );
    // Tune and level by hand, the shelf on top: the macro is louder in
    // the lows than the parameters alone, by up to the shelf's 6 dB.
    let energy = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
    let more = 10.0 * (energy(&by_macro) / energy(&by_hand)).log10();
    println!("Weight 1 over its tune and level alone: {more:+.2} dB (the shelf)");
    assert!(more > 1.0 && more < 6.0, "{more}");
}

#[test]
fn the_parameters_stay_automatable_under_a_macro() {
    use Set::{G, S};
    // With Crack at 1, the noise automated to −30 plays at −24.
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::Crack).index(), 1.0);
    e.set_param(
        Param::Voice(Voice::Snare, VoiceParam::NoiseLevel).index(),
        -30.0,
    );
    assert!(
        (e.value(Param::Voice(Voice::Snare, VoiceParam::NoiseLevel)) + 30.0).abs() < f32::EPSILON
    );
    let automated = render(
        Voice::Snare,
        &[G(Global::Crack, 1.0), S(VoiceParam::NoiseLevel, -30.0)],
    );
    let by_hand = render(
        Voice::Snare,
        &[
            S(VoiceParam::NoiseLevel, -24.0),
            S(VoiceParam::Transient, value(VoiceParam::Transient) + 0.5),
            S(VoiceParam::PcmLevel, value(VoiceParam::PcmLevel) + 6.0),
        ],
    );
    assert!(same(&automated, &by_hand));
    // And a macro back at 0 leaves the parameter as automated.
    let back = render(
        Voice::Snare,
        &[
            G(Global::Crack, 1.0),
            S(VoiceParam::NoiseLevel, -30.0),
            G(Global::Crack, 0.0),
        ],
    );
    assert!(same(
        &back,
        &render(Voice::Snare, &[S(VoiceParam::NoiseLevel, -30.0)])
    ));
}

#[test]
fn only_the_snare_moves() {
    use Set::G;
    let all = [G(Global::Weight, 1.0), G(Global::Crack, -1.0)];
    for v in [Voice::Kick, Voice::Clap, Voice::ClosedHat] {
        assert!(same(&render(v, &all), &render(v, &[])), "{v:?}");
    }
}
