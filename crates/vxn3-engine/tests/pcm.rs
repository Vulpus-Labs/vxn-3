//! The PCM layer (0010): Velocity → PCM picks and crossfades the
//! velocity layers with no step, at full Sensitivity (0045); Tune and PCM Tune set the rate; the
//! variants follow Variation.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::rom::Rom;
use vxn3_engine::{Drums, SlotState};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

/// The snare with only its PCM layer, undegraded, its Sensitivity 0
/// (so velocity doesn't reach it), at `settings`.
fn pcm_only(settings: &[(VoiceParam, f32)]) -> Drums {
    let mut e = Drums::loaded(SR);
    e.set(Param::Global(Global::BusMix), 0.0);
    let p = |v| Param::Voice(Voice::Snare, v);
    e.set(p(VoiceParam::BodyLevel), -60.0);
    e.set(p(VoiceParam::NoiseLevel), -60.0);
    e.set(p(VoiceParam::PcmLevel), 0.0);
    e.set(p(VoiceParam::PcmDegrade), 0.0);
    e.set(p(VoiceParam::PcmDecay), 5_000.0);
    e.set(p(VoiceParam::Accent), 0.0);
    for &(v, x) in settings {
        e.set(p(v), x);
    }
    e
}

fn play(e: &mut Drums, velocity: f32, samples: usize) -> Vec<f32> {
    e.note(NoteEvent::On {
        channel: 9,
        key: 38,
        velocity,
    });
    let (mut l, mut r) = (vec![0.0f32; samples], vec![0.0f32; samples]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.process(&mut [a, b]);
    }
    l
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

fn diff_db(a: &[f32], b: &[f32]) -> f32 {
    let d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    20.0 * (rms(&d) / rms(a)).log10()
}

#[test]
fn at_zero_velocity_doesnt_reach_the_pcm_layer() {
    let render = |v| play(&mut pcm_only(&[]), v, 9_600);
    let mid = render(0.6);
    assert!(rms(&mid) > 0.01);
    for v in [0.05, 0.3, 1.0] {
        let x = render(v);
        assert!(
            x.iter().zip(&mid).all(|(a, b)| a.to_bits() == b.to_bits()),
            "{v}"
        );
    }
}

#[test]
fn at_full_velocity_crossfades_the_layers_with_no_step() {
    // At full Sensitivity, which also scales the level and the
    // transient: each render to the same RMS, and each step against
    // Sensitivity's own without the layers (Velocity → PCM 0).
    let render = |amount: f32, v: f32| {
        let set = [(VoiceParam::VelocityPcm, amount), (VoiceParam::Accent, 1.0)];
        let x = play(&mut pcm_only(&set), v, 9_600);
        let g = 0.1 / rms(&x);
        x.iter().map(|s| s * g).collect::<Vec<f32>>()
    };
    let apart = diff_db(&render(100.0, 1.0), &render(100.0, 0.0));
    // Adjacent MIDI velocities: the layers make no step of their own.
    let worst = |amount: f32| {
        let renders: Vec<Vec<f32>> = (0..=127)
            .map(|k| render(amount, k as f32 / 127.0))
            .collect();
        renders
            .windows(2)
            .map(|w| diff_db(&w[1], &w[0]))
            .fold(f32::NEG_INFINITY, f32::max)
    };
    let (layered, own) = (worst(100.0), worst(0.0));
    // Either side of the middle layer, where the pair of layers changes
    // (velocity ⅔ at full Sensitivity, Velocity → PCM 100 %).
    let seam = diff_db(
        &render(100.0, 2.0 / 3.0 + 1e-4),
        &render(100.0, 2.0 / 3.0 - 1e-4),
    );
    println!(
        "soft against hard: {apart:.1} dB; worst adjacent velocity step {layered:.1} dB, \
         {own:.1} without the layers; across the middle layer {seam:.1} dB"
    );
    assert!(apart > -20.0, "the layers barely differ: {apart}");
    assert!(layered < own + 1.0, "{layered} against {own}");
    assert!(seam < -45.0, "{seam}");
}

#[test]
fn tune_and_pcm_tune_set_the_rate() {
    // An octave up plays the sound in half the time: the slot ends when
    // its sound does.
    let len = Rom::get().sound(1, 1, 0).len as f32;
    for (tune, pcm_tune) in [(0.0, 0.0), (12.0, 0.0), (5.0, 7.0), (-12.0, 0.0)] {
        let mut e = pcm_only(&[(VoiceParam::Tune, tune), (VoiceParam::PcmTune, pcm_tune)]);
        e.note(NoteEvent::On {
            channel: 9,
            key: 38,
            velocity: 1.0,
        });
        let (mut l, mut r) = ([0.0f32; 1], [0.0f32; 1]);
        let mut n = 0;
        while e.slots(Voice::Snare)[0].state != SlotState::Idle {
            e.process(&mut [&mut l, &mut r]);
            n += 1;
        }
        let want = len / ((tune + pcm_tune) / 12.0).exp2();
        println!("{:+} st: {n} samples (want {want:.0})", tune + pcm_tune);
        assert!((n as f32 - want).abs() < 2.0, "{n} against {want}");
    }
}

#[test]
fn above_zero_variation_moves_through_the_variants() {
    let mut e = pcm_only(&[(VoiceParam::Variation, 100.0)]);
    let hits: Vec<Vec<f32>> = (0..8).map(|_| play(&mut e, 1.0, 24_000)).collect();
    for w in hits.windows(2) {
        assert!(diff_db(&w[1][..4_800], &w[0][..4_800]) > -40.0);
    }
}
