//! The half-band's passband ripple and stopband, from its taps, and the
//! two directions end to end.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use std::f64::consts::PI;
use vxn3_dsp::{HalfBand, HalfBandDown, HalfBandUp};

/// The taps' gain at `f`, a fraction of the doubled rate.
fn response(h: &[f32], f: f64) -> f64 {
    let (mut re, mut im) = (0.0, 0.0);
    for (n, &t) in h.iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let a = -2.0 * PI * f * n as f64;
        re += f64::from(t) * a.cos();
        im += f64::from(t) * a.sin();
    }
    (re * re + im * im).sqrt()
}

#[test]
fn passband_ripple_and_stopband() {
    let h = HalfBand::new().taps();
    // At 48 kHz base: doubled rate 96 kHz; passband to 20 kHz, stopband
    // from 28 kHz.
    let (pass, stop) = (20.0 / 96.0, 28.0 / 96.0);
    let mut ripple = 0.0f64;
    let mut floor = f64::NEG_INFINITY;
    for i in 0..=2000 {
        let f = f64::from(i) / 2000.0;
        let g = 20.0 * response(&h, f * pass).log10();
        ripple = ripple.max(g.abs());
        let s = 20.0 * response(&h, stop + f * (0.5 - stop)).log10();
        floor = floor.max(s);
    }
    println!(
        "half-band, {} taps: passband (to 20 kHz at 48k) ripple ±{ripple:.4} dB; stopband (from 28 kHz) ≤ {floor:.1} dB",
        HalfBand::TAPS
    );
    assert!(ripple < 0.001, "{ripple}");
    assert!(floor < -88.0, "{floor}");
}

#[test]
fn up_then_down_returns_the_signal_delayed() {
    let taps = HalfBand::new();
    let (mut up, mut down) = (HalfBandUp::new(taps), HalfBandDown::new(taps));
    let sr = 48_000.0;
    let n = 4800u32;
    let x: Vec<f32> = (0..n)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let t = f64::from(i) / sr;
            (0.5 * (2.0 * PI * 1_000.0 * t).sin() + 0.3 * (2.0 * PI * 15_000.0 * t).sin()) as f32
        })
        .collect();
    let y: Vec<f32> = x.iter().map(|&s| down.tick(up.tick(s))).collect();
    let d = HalfBand::ROUND_TRIP;
    let err = (1000..n as usize)
        .map(|i| (y[i] - x[i - d]).abs())
        .fold(0.0f32, f32::max);
    println!("half-band up then down, 1 kHz + 15 kHz: worst error {err:.2e} after {d} samples");
    assert!(err < 1e-3, "{err}");
}

#[test]
fn upsampling_leaves_little_image() {
    let taps = HalfBand::new();
    let mut up = HalfBandUp::new(taps);
    // 10 kHz at 48k: its image at 2× is at 38 kHz.
    let n = 1 << 14;
    let mut y = Vec::with_capacity(2 * n);
    for i in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let t = i as f64 / 48_000.0;
        y.extend(up.tick((2.0 * PI * 10_000.0 * t).sin() as f32));
    }
    let p = common::power(&y[4096..4096 + (1 << 14)]);
    let bin = 96_000.0 / f64::from(1u32 << 14);
    let at = |f: f64| {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let k = (f / bin).round() as usize;
        p[k - 5..=k + 5].iter().sum::<f64>()
    };
    let image = common::db(at(38_000.0) / at(10_000.0));
    println!("half-band up: 10 kHz's image at 38 kHz {image:.1} dB");
    assert!(image < -85.0, "{image}");
}
