//! Kits (ADR 0002 §1–2, ticket 0036): a voice's Kit plays its kit's
//! values through the voice's kit controls and leaves the other voices
//! alone; the machine's Kit sets the kit-wide ones; a change mid-note
//! doesn't click; Decay scales the layers' decays together.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use silkscreen_bridge::Engine;
use vxn3_engine::Drums;
use vxn3_params::{DEFAULTS, Global, KIT_VALUES, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;
const KIT_1980: f32 = 0.0;
const KIT_1987: f32 = 4.0;

#[test]
fn a_voices_kit_sets_its_own_kit_controls_and_no_one_elses() {
    let mut e = Drums::loaded(SR);
    e.set(Param::Voice(Voice::Snare, VoiceParam::Kit), KIT_1987);
    for v in Voice::ALL {
        for q in VoiceParam::ALL.into_iter().filter(|q| q.is_kit()) {
            let p = Param::Voice(v, q);
            let want = if v == Voice::Snare {
                KIT_VALUES[KIT_1987 as usize][p.slot()]
            } else {
                DEFAULTS[p.slot()]
            };
            assert_eq!(e.value(p).to_bits(), want.to_bits(), "{p:?}");
        }
    }
    // The machine's Kit sets the kit-wide controls, no voice's.
    e.set(Param::Global(Global::Kit), KIT_1980);
    for g in Global::ALL.into_iter().filter(|g| g.is_kit()) {
        let p = Param::Global(g);
        assert_eq!(
            e.value(p).to_bits(),
            KIT_VALUES[0][p.slot()].to_bits(),
            "{p:?}"
        );
    }
    let clock = Param::Voice(Voice::Snare, VoiceParam::DacClock);
    assert_eq!(
        e.value(clock).to_bits(),
        KIT_VALUES[KIT_1987 as usize][clock.slot()].to_bits()
    );
}

#[test]
fn every_kit_sounds_and_each_differs_from_the_next() {
    let render = |kit: f32| {
        let mut e = Drums::loaded(SR);
        e.set(Param::Global(Global::BusMix), 0.0);
        e.set(Param::Voice(Voice::Snare, VoiceParam::Kit), kit);
        e.hit(Voice::Snare, 1.0);
        let (mut l, mut r) = (vec![0.0f32; 12_000], vec![0.0f32; 12_000]);
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            e.process(&mut [a, b]);
        }
        l
    };
    let kits: Vec<Vec<f32>> = (0..KIT_VALUES.len()).map(|k| render(k as f32)).collect();
    for (k, x) in kits.iter().enumerate() {
        let energy: f32 = x.iter().map(|v| v * v).sum();
        assert!(energy > 1.0, "kit {k}: {energy}");
    }
    for (k, pair) in kits.windows(2).enumerate() {
        assert!(
            pair[0]
                .iter()
                .zip(&pair[1])
                .any(|(a, b)| a.to_bits() != b.to_bits()),
            "kits {k} and {} sound the same",
            k + 1
        );
    }
}

/// The largest sample-to-sample step in `x[from..to]`.
fn largest_step(x: &[f32], from: usize, to: usize) -> f32 {
    x[from..to]
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn a_kit_change_mid_note_does_not_click() {
    // A long open hat, its kit moved from 1984 to 1980 (out of the DAC,
    // the PCM off) and to 1987 at 100 ms: the steps around the change no
    // larger than the note's own.
    let render = |to: Option<f32>| {
        let mut e = Drums::loaded(SR);
        e.set(Param::Global(Global::BusMix), 0.0);
        e.hit(Voice::OpenHat, 1.0);
        let (mut l, mut r) = (vec![0.0f32; 9_600], vec![0.0f32; 9_600]);
        for (k, (a, b)) in l.chunks_mut(64).zip(r.chunks_mut(64)).enumerate() {
            if k == 75
                && let Some(kit) = to
            {
                e.set(Param::Voice(Voice::OpenHat, VoiceParam::Kit), kit);
            }
            e.process(&mut [a, b]);
        }
        l
    };
    let steady = largest_step(&render(None), 4_000, 6_000);
    for kit in [KIT_1980, KIT_1987] {
        let moved = largest_step(&render(Some(kit)), 4_000, 6_000);
        println!("to kit {kit}: largest step {moved:.4}, steady {steady:.4}");
        assert!(moved < 1.5 * steady, "{moved} against {steady}");
    }
}

#[test]
fn decay_scales_every_layers_decay_together() {
    // The kick's tail, Decay +1 (an octave of time): it falls 40 dB in
    // about twice the time.
    let fall = |decay: f32| {
        let mut e = Drums::loaded(SR);
        e.set(Param::Global(Global::BusMix), 0.0);
        e.set(Param::Voice(Voice::Kick, VoiceParam::Decay), decay);
        e.hit(Voice::Kick, 1.0);
        let n = 96_000;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            e.process(&mut [a, b]);
        }
        // 10 ms envelope peaks.
        let env: Vec<f32> = l
            .chunks(480)
            .map(|c| c.iter().fold(0.0f32, |m, v| m.max(v.abs())))
            .collect();
        let peak = env.iter().copied().fold(0.0, f32::max);
        env.iter().rposition(|&v| v > peak * 0.01).unwrap_or(0) as f32 * 10.0
    };
    let (as_set, longer) = (fall(0.0), fall(1.0));
    println!("40 dB down: {as_set} ms at Decay 0, {longer} ms at +1");
    let ratio = longer / as_set;
    assert!((1.6..2.4).contains(&ratio), "{ratio}");
}

/// The closed hat, its first 6000 samples, with `set` applied.
fn hat(set: &[(VoiceParam, f32)]) -> Vec<f32> {
    let mut e = Drums::loaded(SR);
    e.set(Param::Global(Global::BusMix), 0.0);
    for &(p, v) in set {
        e.set(Param::Voice(Voice::ClosedHat, p), v);
    }
    e.hit(Voice::ClosedHat, 1.0);
    let (mut l, mut r) = (vec![0.0f32; 6_000], vec![0.0f32; 6_000]);
    for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
        e.process(&mut [a, b]);
    }
    l
}

/// A hat's Character is Body/Noise (ADR 0002 §4): at +1 the hat is its
/// noise and ROM hit alone, as with its metal body silenced (the default
/// kit's hat is the ROM's, 0059); at -1 its body alone;
/// at 0 as the kit voices it. The quieter end rises by the kit's tilt
/// (0059).
#[test]
fn balance_takes_a_hat_to_its_noise_or_its_metal_alone() {
    let same = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits());
    let close = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5);
    let level = |q| DEFAULTS[Param::Voice(Voice::ClosedHat, q).slot()];
    let tilt = vxn3_engine::balance::tilt(
        Voice::ClosedHat,
        DEFAULTS[Param::Voice(Voice::ClosedHat, VoiceParam::Kit).slot()],
    );
    let (up_body, up_rest) = (tilt.max(0.0), (-tilt).max(0.0));
    let kit = hat(&[]);
    let noise = hat(&[(VoiceParam::Character, 1.0)]);
    let metal = hat(&[(VoiceParam::Character, -1.0)]);
    assert!(close(
        &noise,
        &hat(&[
            (VoiceParam::BodyLevel, -60.0),
            (
                VoiceParam::NoiseLevel,
                level(VoiceParam::NoiseLevel) + up_rest
            ),
            (VoiceParam::PcmLevel, level(VoiceParam::PcmLevel) + up_rest),
        ])
    ));
    assert!(close(
        &metal,
        &hat(&[
            (VoiceParam::NoiseLevel, -60.0),
            (VoiceParam::PcmLevel, -60.0),
            (
                VoiceParam::BodyLevel,
                level(VoiceParam::BodyLevel) + up_body
            ),
        ])
    ));
    assert!(same(&kit, &hat(&[(VoiceParam::Character, 0.0)])));
    let energy = |x: &[f32]| x.iter().map(|s| s * s).sum::<f32>();
    assert!(energy(&noise) > 0.0 && energy(&metal) > 0.0);
    assert!(!same(&noise, &kit) && !same(&metal, &kit));
}

/// Every voice's Character moves its sound at both ends (but the
/// hats' +1, below): the
/// difference from the kit's render is at least a tenth of the render's
/// level (-20 dB). 0035's harness scores it (`-- character`).
#[test]
fn every_voices_character_is_heard_at_both_ends() {
    let render = |v: Voice, x: f32| {
        let mut e = Drums::loaded(SR);
        e.set(Param::Global(Global::BusMix), 0.0);
        e.set(Param::Voice(v, VoiceParam::Character), x);
        e.hit(v, 1.0);
        let (mut l, mut r) = (vec![0.0f32; 12_000], vec![0.0f32; 12_000]);
        for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            e.process(&mut [a, b]);
        }
        l
    };
    let energy = |x: &[f32]| x.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>();
    let mut quiet = Vec::new();
    for v in Voice::ALL {
        let kit = render(v, 0.0);
        for x in [-1.0, 1.0] {
            // The default kit's hats are the ROM's, their metal 24 dB
            // under (0059): +1 takes out only the metal, and the ROM
            // hat stays as loud. The user chose that end to boost, not
            // cut, knowing it.
            if x > 0.0 && matches!(v, Voice::ClosedHat | Voice::OpenHat) {
                continue;
            }
            let moved = render(v, x);
            let diff: Vec<f32> = kit.iter().zip(&moved).map(|(a, b)| a - b).collect();
            let db = 10.0 * (energy(&diff) / energy(&kit)).log10();
            if db < -20.0 {
                quiet.push(format!("{v:?} at {x}: {db:.1} dB"));
            }
        }
    }
    assert!(quiet.is_empty(), "{quiet:?}");
}

/// Snare, hats and ride hit together, the reverb on, `set` applied.
fn kit_render(set: &dyn Fn(&mut Drums)) -> Vec<f32> {
    let mut e = Drums::loaded(SR);
    e.set(Param::Global(Global::BusMix), 0.0);
    set(&mut e);
    for v in [Voice::Snare, Voice::ClosedHat, Voice::Ride] {
        e.hit(v, 0.9);
    }
    let (mut l, mut r) = (vec![0.0f32; 24_000], vec![0.0f32; 24_000]);
    for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
        e.process(&mut [a, b]);
    }
    l
}

/// Modern (0046): every layer and the return past their DACs, as with
/// every DAC switch off; off, the kit's DAC again.
#[test]
fn modern_takes_every_layer_and_the_return_past_the_dac() {
    let bits = |x: &[f32]| x.iter().map(|s| s.to_bits()).collect::<Vec<_>>();
    let modern = |e: &mut Drums| e.set(Param::Global(Global::Modern), 1.0);
    let switches_off = |e: &mut Drums| {
        for v in Voice::ALL {
            for q in [
                VoiceParam::BodyDegrade,
                VoiceParam::NoiseDegrade,
                VoiceParam::PcmDegrade,
            ] {
                e.set(Param::Voice(v, q), 0.0);
            }
        }
        e.set(Param::Global(Global::ReturnDegrade), 0.0);
    };
    let kit = kit_render(&|_| {});
    let clean = kit_render(&modern);
    assert_eq!(bits(&clean), bits(&kit_render(&switches_off)));
    assert_ne!(bits(&clean), bits(&kit));
    let back = kit_render(&|e: &mut Drums| {
        modern(e);
        e.set(Param::Global(Global::Modern), 0.0);
    });
    assert_eq!(bits(&back), bits(&kit));
}
