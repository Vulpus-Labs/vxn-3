//! The kick's body (0005): pitch, sweep, wave, decay and glides, through
//! the whole engine; and a bit-exact render against a golden file.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

fn set(e: &mut Drums, p: VoiceParam, v: f32) {
    e.set_param(Param::Voice(Voice::Kick, p).index(), v);
}

fn kick(e: &mut Drums, samples: usize) -> Vec<f32> {
    e.note(NoteEvent::On {
        channel: 9,
        key: 36,
        velocity: 1.0,
    });
    render(e, samples)
}

/// The next `samples` of the left channel, exactly: hosts' blocks of
/// up to 256.
fn render(e: &mut Drums, samples: usize) -> Vec<f32> {
    let (mut l, mut r) = (vec![0.0f32; samples], vec![0.0f32; samples]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.process(&mut [a, b]);
    }
    l
}

/// The frequency over `x[from..to]`, from its rising zero crossings.
fn frequency(x: &[f32], from: usize, to: usize) -> f32 {
    let ups: Vec<f32> = (from + 1..to)
        .filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0)
        .map(|i| (i - 1) as f32 + x[i - 1] / (x[i - 1] - x[i]))
        .collect();
    assert!(ups.len() >= 2, "too few crossings in {from}..{to}");
    (ups.len() - 1) as f32 * SR / (ups[ups.len() - 1] - ups[0])
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, s| m.max(s.abs()))
}

#[test]
fn it_falls_from_two_octaves_up_to_its_pitch() {
    let mut e = Drums::new(SR);
    let x = kick(&mut e, 48_000);
    let late = frequency(&x, 12_000, 24_000);
    println!("kick: settles at {late:.2} Hz");
    // 50 Hz, the pitch envelope (24 st, 30 ms time constant) gone.
    assert!((late - 50.0).abs() < 0.2, "{late}");
    // The first cycle is well above: the envelope starts at 200 Hz.
    let first = frequency(&x, 9, 700);
    println!("kick: first cycles {first:.1} Hz");
    assert!(first > 120.0, "{first}");
}

#[test]
fn tune_and_body_tune_move_it() {
    let mut e = Drums::new(SR);
    set(&mut e, VoiceParam::Tune, 12.0);
    set(&mut e, VoiceParam::BodyTune, -5.0);
    set(&mut e, VoiceParam::BodyBend, 0.0);
    let x = kick(&mut e, 24_000);
    let f = frequency(&x, 2_000, 20_000);
    let want = 50.0 * 2f32.powf(7.0 / 12.0);
    assert!((f - want).abs() < 0.2, "{f} vs {want}");
}

#[test]
fn decay_is_the_time_to_minus_60_db() {
    let mut e = Drums::new(SR);
    set(&mut e, VoiceParam::BodyDecay, 200.0);
    set(&mut e, VoiceParam::BodyBend, 0.0);
    let x = kick(&mut e, 24_000);
    // A cycle's peak, and the same 200 ms later: 60 dB down.
    let start = peak(&x[2_000..2_960]);
    let then = peak(&x[2_000 + 9_600..2_960 + 9_600]);
    let db = 20.0 * (then / start).log10();
    println!("kick: {db:.1} dB at the decay time");
    assert!((db + 60.0).abs() < 1.5, "{db}");
}

#[test]
fn the_triangle_has_the_odd_harmonics_the_sine_lacks() {
    let third = |wave: f32| {
        let mut e = Drums::new(SR);
        set(&mut e, VoiceParam::BodyBend, 0.0);
        set(&mut e, VoiceParam::BodyDecay, 5_000.0);
        set(&mut e, VoiceParam::BodyWave, wave);
        let x = kick(&mut e, 48_000);
        // Hann-windowed DFT bins at 50 and 150 Hz over 30 cycles.
        let g = |f: f64| {
            let w = std::f64::consts::TAU * f / f64::from(SR);
            let span = &x[9_600..9_600 + 28_800];
            let n = span.len() as f64;
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, &s) in span.iter().enumerate() {
                let t = i as f64;
                let hann = 0.5 - 0.5 * (std::f64::consts::TAU * t / n).cos();
                re += f64::from(s) * hann * (w * t).cos();
                im += f64::from(s) * hann * (w * t).sin();
            }
            (re * re + im * im).sqrt()
        };
        20.0 * (g(150.0) / g(50.0)).log10()
    };
    let (sine, tri) = (third(0.0), third(1.0));
    println!("third harmonic: sine {sine:.1} dB, triangle {tri:.1} dB");
    // A triangle's third is 1/9 of its fundamental: −19.1 dB.
    assert!((tri + 19.1).abs() < 0.5, "{tri}");
    assert!(sine < -60.0, "{sine}");
}

#[test]
fn changes_while_it_sounds_glide() {
    // Tune jumping an octave mid-hit, and the wave switching: no sample
    // steps further than the signal moves on its own.
    let mut e = Drums::new(SR);
    set(&mut e, VoiceParam::BodyBend, 0.0);
    set(&mut e, VoiceParam::BodyDecay, 5_000.0);
    let mut x = kick(&mut e, 4_800);
    set(&mut e, VoiceParam::Tune, 12.0);
    set(&mut e, VoiceParam::BodyWave, 1.0);
    x.extend(render(&mut e, 4_800));
    let (at, worst) = x
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .enumerate()
        .fold((0, 0.0f32), |m, (i, d)| if d > m.1 { (i, d) } else { m });
    // A 100 Hz full-scale wave moves by at most 2π·100/48000 a sample.
    let bound = std::f32::consts::TAU * 100.0 / SR * 1.2;
    println!("kick: largest step through the change {worst:.4} at {at} (bound {bound:.4})");
    assert!(worst < bound, "{worst}");
}

/// A default kick, bit for bit, against `tests/golden/kick.f32`
/// (`VXN3_BLESS=1` rewrites it). The engine uses the platform's `sin`
/// and `exp2`, so the golden file is ARM64 macOS's, where it is blessed.
#[test]
#[cfg_attr(
    not(all(target_os = "macos", target_arch = "aarch64")),
    ignore = "golden renders are ARM64 macOS's"
)]
fn a_default_kick_renders_bit_exactly() {
    let mut e = Drums::new(SR);
    let x = kick(&mut e, 24_000);
    let bytes: Vec<u8> = x.iter().flat_map(|s| s.to_le_bytes()).collect();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/kick.f32");
    if std::env::var_os("VXN3_BLESS").is_some() {
        std::fs::write(&path, &bytes).expect("writable");
        return;
    }
    let want = std::fs::read(&path).expect("tests/golden/kick.f32: bless it with VXN3_BLESS=1");
    if let Some(i) = (0..x.len()).find(|&i| bytes[4 * i..4 * i + 4] != want[4 * i..4 * i + 4]) {
        panic!(
            "the kick differs from sample {i}; if that's intended, re-bless with VXN3_BLESS=1 and listen"
        );
    }
    assert_eq!(bytes.len(), want.len());
}
