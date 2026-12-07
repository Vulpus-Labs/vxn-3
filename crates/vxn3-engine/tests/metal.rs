//! The metal bodies (0007): hats, crash, ride and cowbell sound, their
//! energy in their bands, decaying as set; Tune moves them.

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

/// The metal voices, their notes and bands.
const VOICES: [(Voice, u8, f32); 5] = [
    (Voice::ClosedHat, 42, 8_000.0),
    (Voice::OpenHat, 46, 8_000.0),
    (Voice::Crash, 49, 5_500.0),
    (Voice::Ride, 51, 3_800.0),
    (Voice::Cowbell, 56, 800.0),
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

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

/// The spectral centroid of `x`, in hertz, from a Hann-windowed DFT
/// over 64 bands.
fn centroid(x: &[f32]) -> f32 {
    let n = x.len();
    let (mut num, mut den) = (0.0f64, 0.0f64);
    for b in 1..256 {
        let f = f64::from(b) * f64::from(SR) / 2.0 / 256.0;
        let w = std::f64::consts::TAU * f / f64::from(SR);
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, &s) in x.iter().enumerate() {
            let t = i as f64;
            let hann = 0.5 - 0.5 * (std::f64::consts::TAU * t / n as f64).cos();
            re += f64::from(s) * hann * (w * t).cos();
            im += f64::from(s) * hann * (w * t).sin();
        }
        let p = re * re + im * im;
        num += f * p;
        den += p;
    }
    (num / den) as f32
}

#[test]
fn each_sounds_in_its_band_and_decays_as_set() {
    for (voice, key, band) in VOICES {
        let mut e = body_only();
        // Body alone, at 0 dB, a decay long enough to measure.
        let set = |e: &mut Drums, p, v| e.set_param(Param::Voice(voice, p).index(), v);
        set(&mut e, VoiceParam::BodyLevel, 0.0);
        let decay = 400.0;
        set(&mut e, VoiceParam::BodyDecay, decay);
        let x = play(&mut e, key, 24_000);
        let peak = x.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        let c = centroid(&x[480..480 + 4_096]);
        let (a, b) = (rms(&x[960..1_920]), rms(&x[960 + 4_800..1_920 + 4_800]));
        let t60 = 60.0 / (20.0 * (a / b).log10() / 0.1) * 1000.0;
        println!("{voice:?}: peak {peak:.2}, centroid {c:.0} Hz (band {band}), decay {t60:.0} ms");
        assert!(peak > 0.3 && peak < 1.0, "{voice:?}: peak {peak}");
        assert!((t60 / decay - 1.0).abs() < 0.05, "{voice:?}: {t60}");
        assert!(c > band * 0.5 && c < band * 2.0, "{voice:?}: {c}");
    }
}

/// The Hann-windowed DFT magnitude of `x` at `f`.
fn at(x: &[f32], f: f32) -> f64 {
    let n = x.len() as f64;
    let w = std::f64::consts::TAU * f64::from(f) / f64::from(SR);
    let (mut re, mut im) = (0.0f64, 0.0f64);
    for (i, &s) in x.iter().enumerate() {
        let t = i as f64;
        let hann = 0.5 - 0.5 * (std::f64::consts::TAU * t / n).cos();
        re += f64::from(s) * hann * (w * t).cos();
        im += f64::from(s) * hann * (w * t).sin();
    }
    (re * re + im * im).sqrt()
}

#[test]
fn tune_moves_the_squares() {
    // The cowbell's 540 and 800 Hz squares; an octave up, 1080 and 1600,
    // and nothing left at 800.
    let play_at = |tune: f32| {
        let mut e = body_only();
        let set = |e: &mut Drums, p, v| e.set_param(Param::Voice(Voice::Cowbell, p).index(), v);
        set(&mut e, VoiceParam::BodyDecay, 5_000.0);
        set(&mut e, VoiceParam::Tune, tune);
        play(&mut e, 56, 48_000)[4_800..4_800 + 38_400].to_vec()
    };
    let (low, high) = (play_at(0.0), play_at(12.0));
    let db = |a: f64, b: f64| 20.0 * (a / b).log10();
    let at_800 = db(at(&high, 800.0), at(&low, 800.0));
    let moved = db(at(&high, 1_600.0), at(&low, 800.0));
    println!(
        "cowbell up an octave: 800 Hz {at_800:.1} dB, 1600 Hz {moved:.1} dB against 800 Hz at Tune 0"
    );
    assert!(at_800 < -40.0, "{at_800}");
    assert!(moved > -6.0, "{moved}");
}
