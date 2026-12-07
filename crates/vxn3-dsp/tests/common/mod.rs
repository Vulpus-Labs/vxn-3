//! Measuring tools for the kernels' tests.

#![allow(dead_code)]

use std::f64::consts::PI;

/// A radix-2 FFT, in place; `re.len()` a power of two.
pub fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    assert!(n.is_power_of_two());
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        #[allow(clippy::cast_precision_loss)]
        let ang = -2.0 * PI / len as f64;
        for start in (0..n).step_by(len) {
            for k in 0..len / 2 {
                #[allow(clippy::cast_precision_loss)]
                let (s, c) = (ang * k as f64).sin_cos();
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * c - im[b] * s, re[b] * s + im[b] * c);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// The power spectrum of `x` (Blackman-Harris windowed), bins `0..=n/2`.
#[allow(clippy::cast_precision_loss)]
pub fn power(x: &[f32]) -> Vec<f64> {
    let n = x.len();
    let mut re: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let t = 2.0 * PI * i as f64 / n as f64;
            let w =
                0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos();
            f64::from(s) * w
        })
        .collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    (0..=n / 2).map(|k| re[k] * re[k] + im[k] * im[k]).collect()
}

/// Decibels of a power ratio.
pub fn db(ratio: f64) -> f64 {
    10.0 * ratio.log10()
}

/// Aliasing in `x`, a periodic signal at `f0` sampled at `sr`: the power
/// in bins below `limit` Hz further than the window's main lobe from any
/// harmonic, against the fundamental's, in dB.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn aliasing_db(x: &[f32], f0: f64, sr: f64, limit: f64) -> f64 {
    let p = power(x);
    let bin = sr / x.len() as f64;
    let lobe = 5.0; // Blackman-Harris main lobe half-width, bins (with margin)
    let near_harmonic = |k: usize| {
        let f = k as f64 * bin;
        let h = (f / f0).round();
        h >= 1.0 && (f - h * f0).abs() <= lobe * bin
    };
    let fundamental: f64 = (0..p.len())
        .filter(|&k| ((k as f64 * bin) - f0).abs() <= lobe * bin)
        .map(|k| p[k])
        .sum();
    let alias: f64 = (1..p.len())
        .filter(|&k| (k as f64) * bin < limit && !near_harmonic(k))
        .map(|k| p[k])
        .sum();
    db(alias / fundamental)
}

/// The gain in dB of a filter run by `tick` on a sine at `f` Hz, after
/// it settles.
#[allow(clippy::cast_precision_loss)]
pub fn sine_gain_db(f: f64, sr: f64, mut tick: impl FnMut(f32) -> f32) -> f64 {
    let settle = (sr * 0.5) as usize;
    let n = (sr * 0.5) as usize;
    let mut sum_in = 0.0;
    let mut sum_out = 0.0;
    for i in 0..settle + n {
        let x = (2.0 * PI * f * i as f64 / sr).sin();
        let y = f64::from(tick(x as f32));
        if i >= settle {
            sum_in += x * x;
            sum_out += y * y;
        }
    }
    db(sum_out / sum_in)
}

/// Aliasing in a held sine: `y` is a sine at `f0` held at clock `fc`,
/// rendered at `sr`. The power below `limit` Hz away from every wanted
/// component (`|k·fc ± f0|` below Nyquist), against the wanted power, in
/// dB.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn held_aliasing_db(y: &[f32], f0: f64, fc: f64, sr: f64, limit: f64) -> f64 {
    let p = power(y);
    let bin = sr / y.len() as f64;
    let nyq = sr / 2.0;
    let kmax = (nyq / fc).ceil() as i64 + 2;
    let mut wanted = Vec::new();
    for k in -kmax..=kmax {
        for s in [f0, -f0] {
            let f = (k as f64 * fc + s).abs();
            if f < nyq {
                wanted.push(f);
            }
        }
    }
    let lobe = 6.0;
    let (mut want, mut alias) = (0.0, 0.0);
    for (b, &pw) in p.iter().enumerate().skip(1) {
        let f = b as f64 * bin;
        if wanted.iter().any(|w| (f - w).abs() <= lobe * bin) {
            want += pw;
        } else if f < limit {
            alias += pw;
        }
    }
    db(alias / want)
}

/// The power spectrum of `x` with a Kaiser window of `beta` (20 puts its
/// sidelobes near −150 dB), bins `0..=n/2`.
#[allow(clippy::cast_precision_loss)]
pub fn power_kaiser(x: &[f32], beta: f64) -> Vec<f64> {
    let i0 = |v: f64| {
        let (mut s, mut t, q) = (1.0, 1.0, v * v / 4.0);
        let mut k = 1.0;
        while t > 1e-15 * s {
            t *= q / (k * k);
            s += t;
            k += 1.0;
        }
        s
    };
    let n = x.len();
    let i0b = i0(beta);
    let mut re: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let r = 2.0 * i as f64 / (n - 1) as f64 - 1.0;
            f64::from(s) * i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0b
        })
        .collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    (0..=n / 2).map(|k| re[k] * re[k] + im[k] * im[k]).collect()
}

/// [`aliasing_db`], through a Kaiser window (β 20): for figures below the
/// Blackman-Harris window's −92 dB floor.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn aliasing_db_deep(x: &[f32], f0: f64, sr: f64, limit: f64) -> f64 {
    let p = power_kaiser(x, 20.0);
    let bin = sr / x.len() as f64;
    let lobe = 9.0;
    let near = |f: f64, at: f64| (f - at).abs() <= lobe * bin;
    let fundamental: f64 = (0..p.len())
        .filter(|&k| near(k as f64 * bin, f0))
        .map(|k| p[k])
        .sum();
    let alias: f64 = (lobe as usize + 1..p.len())
        .filter(|&k| {
            let f = k as f64 * bin;
            let h = (f / f0).round();
            f < limit && !(h >= 1.0 && near(f, h * f0))
        })
        .map(|k| p[k])
        .sum();
    db(alias / fundamental)
}
