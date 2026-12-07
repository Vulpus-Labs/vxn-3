//! The residuals' aliasing: a sawtooth (steps) and a triangle (corners),
//! naive against corrected, at 48 kHz. Aliasing is the power below 20
//! kHz away from the harmonics, against the fundamental.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use common::aliasing_db;
use vxn3_dsp::{blamp, blep};

const SR: f64 = 48_000.0;
const N: usize = 1 << 15;

/// A sawtooth at `f0`, naive or with BLEP residuals, one sample late.
fn saw(f0: f64, corrected: bool) -> Vec<f32> {
    #[allow(clippy::cast_possible_truncation)]
    let dt = (f0 / SR) as f32;
    let mut phase = 0.0f32;
    let mut held = 0.0f32; // sample n − 1, still open to correction
    let mut out = Vec::with_capacity(N);
    for _ in 0..=N {
        phase += dt;
        let mut now = 0.0;
        if phase >= 1.0 {
            phase -= 1.0;
            if corrected {
                let (before, at) = blep(phase / dt);
                held += -2.0 * before;
                now += -2.0 * at;
            }
        }
        now += 2.0 * phase - 1.0;
        out.push(held);
        held = now;
    }
    out.split_off(1)
}

/// A triangle at `f0`, naive or with BLAMP residuals, one sample late.
fn triangle(f0: f64, corrected: bool) -> Vec<f32> {
    #[allow(clippy::cast_possible_truncation)]
    let dt = (f0 / SR) as f32;
    let slope = 4.0 * dt; // per sample
    let mut phase = 0.25f32; // start mid-rise, at 0
    let mut held = 0.0f32;
    let mut out = Vec::with_capacity(N);
    let tri = |p: f32| {
        if p < 0.5 {
            4.0 * p - 1.0
        } else {
            3.0 - 4.0 * p
        }
    };
    for _ in 0..=N {
        let prev = phase;
        phase += dt;
        let mut now = 0.0;
        if phase >= 1.0 {
            phase -= 1.0;
        }
        if corrected {
            // A corner at 0.5 (slope −2·slope) and at 0/1 (+2·slope).
            if prev < 0.5 && phase >= 0.5 {
                let (before, at) = blamp((phase - 0.5) / dt);
                held += -2.0 * slope * before;
                now += -2.0 * slope * at;
            } else if phase < prev {
                let (before, at) = blamp(phase / dt);
                held += 2.0 * slope * before;
                now += 2.0 * slope * at;
            }
        }
        now += tri(phase);
        out.push(held);
        held = now;
    }
    out.split_off(1)
}

#[test]
fn blep_cuts_a_sawtooths_aliasing() {
    for f0 in [440.0, 1_234.567, 4_321.0] {
        let naive = aliasing_db(&saw(f0, false), f0, SR, 20_000.0);
        let fixed = aliasing_db(&saw(f0, true), f0, SR, 20_000.0);
        println!("saw {f0} Hz: aliasing naive {naive:.1} dB, BLEP {fixed:.1} dB");
        assert!(fixed < naive - 10.0, "{f0}: {naive} → {fixed}");
    }
}

#[test]
fn blamp_cuts_a_triangles_aliasing() {
    for f0 in [440.0, 1_234.567, 4_321.0] {
        let naive = aliasing_db(&triangle(f0, false), f0, SR, 20_000.0);
        let fixed = aliasing_db(&triangle(f0, true), f0, SR, 20_000.0);
        println!("triangle {f0} Hz: aliasing naive {naive:.1} dB, BLAMP {fixed:.1} dB");
        assert!(fixed < naive - 10.0, "{f0}: {naive} → {fixed}");
    }
}
