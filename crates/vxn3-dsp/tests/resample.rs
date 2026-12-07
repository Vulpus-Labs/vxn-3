//! The resampler (0010): a sine read two octaves either way aliases
//! below −80 dB under 18 kHz; rate 1 at whole positions reads the source
//! untouched; the passband is flat to 16 kHz of the source.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use vxn3_dsp::Resampler;

const SR: f64 = 48_000.0;

/// A sine at `f` Hz, `len` samples, padded.
fn source(f: f64, len: usize) -> Vec<f32> {
    let pad = Resampler::PAD;
    let mut x = vec![0.0; len + 2 * pad];
    for (i, s) in x[pad..pad + len].iter_mut().enumerate() {
        *s = (std::f64::consts::TAU * f * i as f64 / SR).sin() as f32;
    }
    x
}

/// `n` output samples of `x` read at `rate` from a little way in.
fn play(r: &Resampler, x: &[f32], rate: f64, n: usize) -> Vec<f32> {
    let mut pos = (Resampler::PAD + 200) as f64;
    (0..n)
        .map(|_| {
            let i = pos.floor();
            let y = r.read(x, i as usize, (pos - i) as f32, rate as f32);
            pos += rate;
            y
        })
        .collect()
}

#[test]
fn two_octaves_either_way_alias_below_80_db() {
    let r = Resampler::new();
    let n = 16_384;
    let mut worst = f64::NEG_INFINITY;
    for semis in [-24.0, -17.0, -12.0, -5.0, 0.0, 3.0, 7.0, 12.0, 19.0, 24.0] {
        let rate = 2f64.powf(semis / 12.0);
        for f in [397.0, 1_031.0, 4_999.0, 9_013.0, 13_007.0, 15_991.0] {
            let out_f = f * rate;
            let x = source(f, (n as f64 * rate) as usize + 1_000);
            let y = play(&r, &x, rate, n);
            // Above the output's Nyquist the tone itself must go: count
            // all of it below 18 kHz against a full-scale sine.
            let a = if out_f < 0.5 * SR * 0.98 {
                common::aliasing_db_deep(&y, out_f, SR, 18_000.0)
            } else {
                let p = common::power_kaiser(&y, 20.0);
                let full = common::power_kaiser(&source(1_000.0, n)[..n], 20.0);
                let bin = SR / n as f64;
                let below: f64 = (1..p.len())
                    .filter(|&k| (k as f64) * bin < 18_000.0)
                    .map(|k| p[k])
                    .sum();
                common::db(below / full.iter().sum::<f64>())
            };
            println!("{semis:+} st, {f} Hz → {out_f:.0} Hz: {a:.1} dB");
            worst = worst.max(a);
            assert!(a < -80.0, "{semis:+} st, {f} Hz: {a:.1} dB");
        }
    }
    println!("worst: {worst:.1} dB");
}

#[test]
fn rate_one_at_whole_positions_reads_the_source() {
    let r = Resampler::new();
    let x = source(3_001.0, 2_000);
    for i in Resampler::PAD..Resampler::PAD + 2_000 {
        assert_eq!(r.read(&x, i, 0.0, 1.0).to_bits(), x[i].to_bits(), "{i}");
    }
}

#[test]
fn the_passband_is_flat_to_16_khz() {
    let r = Resampler::new();
    let n = 9_600;
    for semis in [-24.0, -7.0, 0.5, 5.0, 12.0, 24.0] {
        let rate = 2f64.powf(semis / 12.0);
        for f in [1_000.0, 8_000.0, 16_000.0] {
            if f * rate > 20_000.0 {
                continue;
            }
            let x = source(f, (n as f64 * rate) as usize + 1_000);
            let y = play(&r, &x, rate, n);
            let rms = (y.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / n as f64).sqrt();
            let db = 20.0 * (rms * std::f64::consts::SQRT_2).log10();
            println!("{semis:+} st, {f} Hz: {db:+.3} dB");
            assert!(db.abs() < 0.05, "{semis:+} st, {f} Hz: {db:+.3} dB");
        }
    }
}
