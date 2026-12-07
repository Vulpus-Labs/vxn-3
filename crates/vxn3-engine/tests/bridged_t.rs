//! The bridged-T bodies (0006): each resonator rings at its pitch and
//! decays as set, within 1%; a bend doesn't click; two resonators sound
//! at their ratio.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param, Voice, VoiceParam};

/// An engine with every voice's noise and PCM layers and send off: the
/// body alone, dry.
fn body_only() -> Drums {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    for v in Voice::ALL {
        e.set_param(Param::Voice(v, VoiceParam::NoiseLevel).index(), -60.0);
        e.set_param(Param::Voice(v, VoiceParam::PcmLevel).index(), -60.0);
        e.set_param(Param::Voice(v, VoiceParam::Send).index(), 0.0);
    }
    e
}

const SR: f32 = 48_000.0;

/// The bridged-T voices, their notes and own pitches.
const VOICES: [(Voice, u8, f32); 6] = [
    (Voice::Snare, 38, 180.0),
    (Voice::Rim, 37, 1_700.0),
    (Voice::LowTom, 41, 90.0),
    (Voice::MidTom, 45, 130.0),
    (Voice::HighTom, 48, 185.0),
    (Voice::Claves, 75, 2_500.0),
];

fn play(e: &mut Drums, key: u8, samples: usize) -> Vec<f32> {
    e.note(NoteEvent::On {
        channel: 9,
        key,
        velocity: 1.0,
    });
    let (mut l, mut r) = (vec![0.0f32; samples], vec![0.0f32; samples]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.process(&mut [a, b]);
    }
    l
}

fn frequency(x: &[f32]) -> f32 {
    let ups: Vec<f32> = (1..x.len())
        .filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0)
        .map(|i| (i - 1) as f32 + x[i - 1] / (x[i - 1] - x[i]))
        .collect();
    (ups.len() - 1) as f32 * SR / (ups[ups.len() - 1] - ups[0])
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn each_rings_at_its_pitch_and_decays_as_set() {
    for (voice, key, pitch) in VOICES {
        let mut e = body_only();
        let set = |e: &mut Drums, p, v| e.set_param(Param::Voice(voice, p).index(), v);
        // One resonator (Detune 1), a decay long enough to measure.
        set(&mut e, VoiceParam::BodyDetune, 1.0);
        let decay = 300.0;
        set(&mut e, VoiceParam::BodyDecay, decay);
        let x = play(&mut e, key, 24_000);
        let f = frequency(&x[480..9_600]);
        // RMS over 20 ms, 100 ms apart: an exponential's ratio.
        let (a, b) = (rms(&x[960..1_920]), rms(&x[960 + 4_800..1_920 + 4_800]));
        let db_per_s = 20.0 * (a / b).log10() / 0.1;
        let t60 = 60.0 / db_per_s * 1000.0;
        println!("{voice:?}: {f:.2} Hz (want {pitch}), decay {t60:.1} ms (want {decay})");
        assert!((f / pitch - 1.0).abs() < 0.01, "{voice:?}: {f}");
        assert!((t60 / decay - 1.0).abs() < 0.01, "{voice:?}: {t60}");
    }
}

#[test]
fn two_resonators_sound_at_their_ratio() {
    // Snare at Detune 1.6: energy at 180 and 288 Hz.
    let mut e = body_only();
    let p = |v| Param::Voice(Voice::Snare, v).index();
    e.set_param(p(VoiceParam::BodyDecay), 2_000.0);
    let x = play(&mut e, 38, 48_000);
    let bin = |f: f32| {
        let w = std::f32::consts::TAU * f / SR;
        let span = &x[4_800..4_800 + 24_000];
        let n = span.len() as f32;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, &s) in span.iter().enumerate() {
            let t = i as f32;
            let hann = 0.5 - 0.5 * (std::f32::consts::TAU * t / n).cos();
            re += f64::from(s * hann * (w * t).cos());
            im += f64::from(s * hann * (w * t).sin());
        }
        (re * re + im * im).sqrt()
    };
    let (low, high, between) = (bin(180.0), bin(288.0), bin(234.0));
    let ratio = 20.0 * (high / low).log10();
    println!(
        "snare: 288 Hz against 180 Hz {ratio:.1} dB; between them {:.1} dB",
        20.0 * (between / low).log10()
    );
    // The second resonator is mixed at 0.7: −3.1 dB.
    assert!((ratio + 3.1).abs() < 0.5, "{ratio}");
    assert!(between < low * 0.01);
}

#[test]
fn a_bend_does_not_click() {
    // A tom bent an octave and a half down to its pitch: no sample steps
    // further than the bent wave's own slope allows.
    let mut e = body_only();
    let p = |v| Param::Voice(Voice::LowTom, v).index();
    e.set_param(p(VoiceParam::BodyBend), 18.0);
    e.set_param(p(VoiceParam::BodyBendTime), 40.0);
    e.set_param(p(VoiceParam::BodyDetune), 1.0);
    let x = play(&mut e, 41, 9_600);
    let worst = x
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max);
    let top = 90.0 * 2f32.powf(18.0 / 12.0);
    let bound = std::f32::consts::TAU * top / SR * 1.1;
    println!("tom bent 18 st: largest step {worst:.4} (bound {bound:.4})");
    assert!(worst < bound, "{worst}");
    // And it arrives at its pitch.
    let f = frequency(&x[4_800..9_600]);
    assert!((f / 90.0 - 1.0).abs() < 0.05, "{f}");
}
