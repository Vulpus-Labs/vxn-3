//! The TPT filters' responses against their analogue prototypes, read
//! through the bilinear transform's frequency warping: a TPT filter's
//! gain at `f` is its prototype's at `tan(πf/fs) / tan(πfc/fs)`.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use common::sine_gain_db;
use std::f64::consts::PI;
use vxn3_dsp::{OnePole, Svf};

const SR: f64 = 48_000.0;

/// The prototype's frequency for a digital frequency `f`, cutoff `fc`.
fn warped(f: f64, fc: f64) -> f64 {
    (PI * f / SR).tan() / (PI * fc / SR).tan()
}

fn db(x: f64) -> f64 {
    20.0 * x.log10()
}

#[test]
fn the_one_pole_matches_its_prototype() {
    let fc = 1_000.0;
    for f in [100.0, 1_000.0, 5_000.0, 15_000.0] {
        let w = warped(f, fc);
        let want_low = db(1.0 / (1.0 + w * w).sqrt());
        let want_high = db(w / (1.0 + w * w).sqrt());
        let mut lp = OnePole::new(fc as f32, SR as f32);
        let mut hp = OnePole::new(fc as f32, SR as f32);
        let low = sine_gain_db(f, SR, |x| lp.tick(x).0);
        let high = sine_gain_db(f, SR, |x| hp.tick(x).1);
        println!(
            "one-pole at {f} Hz: low {low:.3} dB (want {want_low:.3}), high {high:.3} dB (want {want_high:.3})"
        );
        assert!((low - want_low).abs() < 0.05, "{f}: {low} vs {want_low}");
        assert!(
            (high - want_high).abs() < 0.05,
            "{f}: {high} vs {want_high}"
        );
    }
    // The −3 dB point is exact.
    let mut lp = OnePole::new(1_000.0, SR as f32);
    let g = sine_gain_db(1_000.0, SR, |x| lp.tick(x).0);
    assert!((g + 3.0103).abs() < 0.02, "{g}");
}

#[test]
fn the_svf_matches_its_prototype() {
    let fc = 1_000.0;
    for q in [0.707, 4.0] {
        let k = 1.0 / q;
        for f in [100.0, 700.0, 1_000.0, 1_400.0, 10_000.0] {
            let w = warped(f, fc);
            // |1 / (1 − w² + jkw)|, times 1, kw, w² for low, band, high.
            let den = ((1.0 - w * w).powi(2) + (k * w).powi(2)).sqrt();
            let want = [db(1.0 / den), db(k * w / den), db(w * w / den)];
            let mut got = [0.0; 3];
            for (o, g) in got.iter_mut().enumerate() {
                let mut f1 = Svf::new(fc as f32, q as f32, SR as f32);
                *g = sine_gain_db(f, SR, |x| {
                    let y = f1.tick(x);
                    [y.low, y.band, y.high][o]
                });
            }
            println!("svf q {q} at {f} Hz: {got:.3?} dB (want {want:.3?})");
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 0.05, "q {q}, {f} Hz: {g} vs {w}");
            }
        }
    }
}

#[test]
fn the_svf_stays_stable_retuned_every_sample() {
    let mut f = Svf::new(1_000.0, 8.0, SR as f32);
    let mut peak = 0.0f32;
    for i in 0..96_000 {
        #[allow(clippy::cast_precision_loss)]
        let t = i as f32 / SR as f32;
        let cutoff = 200.0 + 15_000.0 * (0.5 + 0.5 * (2.0 * std::f32::consts::PI * 30.0 * t).sin());
        f.set(cutoff, 8.0, SR as f32);
        let x = if i % 480 == 0 { 1.0 } else { 0.0 };
        let y = f.tick(x);
        peak = peak.max(y.low.abs()).max(y.band.abs()).max(y.high.abs());
        assert!(y.low.is_finite());
    }
    println!("svf swept 200 Hz – 15.2 kHz at 30 Hz, q 8, impulses: peak {peak:.2}");
    assert!(peak < 20.0, "{peak}");
}
