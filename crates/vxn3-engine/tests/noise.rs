//! The noise layer (0008): its filter sits where Noise Tune and Tune put
//! it, it decays as set, Snappy moves its level and decay, and a seed
//! renders the same noise every time. A high-pass is checked by its zero crossings,
//! a band-pass by where its spectrum peaks.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::{Drums, LATENCY};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

/// The snare with its body and PCM layers and send off: the noise
/// alone, undegraded and dry, at `settings`.
fn noise_only(settings: &[(VoiceParam, f32)]) -> Drums {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    let p = |v| Param::Voice(Voice::Snare, v).index();
    e.set_param(p(VoiceParam::BodyLevel), -60.0);
    e.set_param(p(VoiceParam::PcmLevel), -60.0);
    e.set_param(p(VoiceParam::NoiseLevel), 0.0);
    e.set_param(p(VoiceParam::NoiseDegrade), 0.0);
    e.set_param(p(VoiceParam::Send), 0.0);
    for &(v, x) in settings {
        e.set_param(p(v), x);
    }
    e
}

fn play(e: &mut Drums, samples: usize) -> Vec<f32> {
    e.note(NoteEvent::On {
        channel: 9,
        key: 38,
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

/// Half the zero-crossing rate, in hertz: a narrow band's centre.
fn crossings(x: &[f32]) -> f32 {
    let n = (1..x.len())
        .filter(|&i| (x[i - 1] < 0.0) != (x[i] < 0.0))
        .count();
    n as f32 * SR / (2.0 * x.len() as f32)
}

/// Power at `f` hertz, averaged over Hann-windowed 2048-sample segments
/// (Goertzel).
fn power(x: &[f32], f: f32) -> f32 {
    let n = 2_048;
    let w = std::f32::consts::TAU * f / SR;
    let c = 2.0 * w.cos();
    x.chunks_exact(n)
        .map(|seg| {
            let (mut s1, mut s2) = (0.0f32, 0.0f32);
            for (i, &v) in seg.iter().enumerate() {
                let hann = 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos();
                let s0 = v * hann + c * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            s1 * s1 + s2 * s2 - c * s1 * s2
        })
        .sum()
}

/// Where the spectrum peaks between half and twice `near`, in 1 % steps.
fn peak(x: &[f32], near: f32) -> f32 {
    (-70..=70)
        .map(|k| near * 1.01f32.powi(k))
        .map(|f| (f, power(x, f)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0.0, |p| p.0)
}

/// The T60 in ms from RMS over two 20 ms windows 100 ms apart.
fn t60(x: &[f32], from: usize) -> f32 {
    let w = 960;
    let (a, b) = (
        rms(&x[from..from + w]),
        rms(&x[from + 4_800..from + 4_800 + w]),
    );
    60.0 / (20.0 * (a / b).log10() / 0.1) * 1000.0
}

#[test]
fn the_band_pass_sits_at_noise_tune_moved_by_tune() {
    for (tune, semis, want) in [
        (2_000.0, 0.0, 2_000.0),
        (2_000.0, 12.0, 4_000.0),
        (6_000.0, -12.0, 3_000.0),
    ] {
        let mut e = noise_only(&[
            (VoiceParam::NoiseTune, tune),
            (VoiceParam::Tune, semis),
            (VoiceParam::NoiseResonance, 1.0),
            (VoiceParam::NoiseDecay, 5_000.0),
        ]);
        let x = play(&mut e, 48_000);
        let f = peak(&x[480..], want);
        println!("{tune} Hz {semis:+} st: peak at {f:.0} Hz (want {want})");
        assert!((f / want - 1.0).abs() < 0.04, "{f}");
    }
}

#[test]
fn the_high_pass_takes_away_the_lows() {
    // White noise's crossings sit at a quarter of the rate (12 kHz);
    // high-passed at 10 kHz they rise.
    let mut e = noise_only(&[
        (VoiceParam::NoiseFilter, 1.0),
        (VoiceParam::NoiseTune, 10_000.0),
        (VoiceParam::NoiseDecay, 5_000.0),
    ]);
    let x = play(&mut e, 24_000);
    let f = crossings(&x[480..]);
    println!("high-pass at 10 kHz: {f:.0} Hz");
    assert!(f > 14_000.0, "{f}");
}

#[test]
fn it_decays_as_set_and_snappy_moves_it() {
    for (snappy, decay, want) in [
        (0.5, 300.0, 300.0),
        (1.0, 150.0, 300.0),
        (0.0, 600.0, 300.0),
    ] {
        let mut e = noise_only(&[
            (VoiceParam::NoiseFilter, 1.0),
            (VoiceParam::NoiseTune, 500.0),
            (VoiceParam::NoiseDecay, decay),
            (VoiceParam::Snappy, snappy),
        ]);
        let x = play(&mut e, 12_000);
        let t = t60(&x, 960);
        println!("Snappy {snappy}, decay {decay}: T60 {t:.1} ms (want {want})");
        assert!((t / want - 1.0).abs() < 0.03, "{t}");
    }
}

#[test]
fn snappy_moves_the_level_twelve_db_either_way() {
    // The same seed, so the same noise: only the level and decay differ.
    let start = |snappy| {
        let mut e = noise_only(&[
            (VoiceParam::NoiseFilter, 1.0),
            (VoiceParam::NoiseDecay, 5_000.0),
            (VoiceParam::Snappy, snappy),
        ]);
        rms(&play(&mut e, 480))
    };
    let mid = start(0.5);
    for (snappy, db) in [(1.0, 12.0), (0.0, -12.0)] {
        let got = 20.0 * (start(snappy) / mid).log10();
        println!("Snappy {snappy}: {got:+.2} dB");
        assert!((got - db).abs() < 0.1, "{got}");
    }
}

#[test]
fn a_seed_renders_the_same_noise_every_time() {
    let render = || play(&mut noise_only(&[]), 9_600);
    let (a, b) = (render(), render());
    assert!(rms(&a) > 0.01);
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn a_layer_off_at_the_strike_is_silent_for_the_hit() {
    let mut e = noise_only(&[(VoiceParam::NoiseLevel, -60.0)]);
    let x = play(&mut e, 480);
    assert!(x.iter().all(|s| s.to_bits() == 0));
}

#[test]
fn the_clap_and_tambourine_burst_at_their_spacing_then_tail() {
    for (voice, key) in [(Voice::Clap, 39), (Voice::Tambourine, 54)] {
        let mut e = Drums::loaded(SR);
        e.set_param(Param::Global(Global::BusMix).index(), 0.0);
        let p = |v| Param::Voice(voice, v).index();
        e.set_param(p(VoiceParam::PcmLevel), -60.0);
        e.set_param(p(VoiceParam::NoiseDegrade), 0.0);
        e.set_param(p(VoiceParam::Send), 0.0);
        let bursts = e.value(Param::Voice(voice, VoiceParam::NoiseBursts)) as usize + 1;
        let ms = e.value(Param::Voice(voice, VoiceParam::NoiseSpacing));
        let decay = e.value(Param::Voice(voice, VoiceParam::NoiseDecay));
        let spacing = (ms * 0.001 * SR).round() as usize;
        e.note(NoteEvent::On {
            channel: 9,
            key,
            velocity: 1.0,
        });
        let n = 24_000;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            e.process(&mut [a, b]);
        }
        // Each burst: a jump of about 20 dB from the 1 ms before it to
        // the 1 ms after.
        let w = 48;
        let jump = |at: usize| 20.0 * (rms(&l[at..at + w]) / rms(&l[at - w..at])).log10();
        for k in 1..bursts {
            let j = jump(LATENCY as usize + k * spacing);
            println!("{voice:?} burst {}: +{j:.1} dB", k + 1);
            assert!(j > 12.0, "{voice:?} burst {}: {j}", k + 1);
        }
        // None after the last, and the tail falls by Noise Decay.
        let last = LATENCY as usize + bursts * spacing;
        let j = jump(last);
        assert!(j < 3.0, "{voice:?} after the last: {j}");
        let t = t60(&l, last + 480);
        println!("{voice:?}: {bursts} bursts {ms} ms apart, tail T60 {t:.0} ms (want {decay})");
        assert!((t / decay - 1.0).abs() < 0.1, "{voice:?}: {t}");
    }
}
