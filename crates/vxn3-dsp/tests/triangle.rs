//! The triangle's aliasing over a kick's range, BLAMP against naive,
//! measured below the Blackman-Harris window's floor.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use vxn3_dsp::Triangle;

const SR: f64 = 48_000.0;
const N: usize = 1 << 17;

fn naive(dt: f32) -> Vec<f32> {
    let mut p = 0.25f32;
    (0..N)
        .map(|_| {
            let y = if p < 0.5 {
                4.0 * p - 1.0
            } else {
                3.0 - 4.0 * p
            };
            p += dt;
            if p >= 1.0 {
                p -= 1.0;
            }
            y
        })
        .collect()
}

#[test]
fn the_triangle_aliases_below_90_db_over_a_kicks_range() {
    // A kick sits at 30–120 Hz; its pitch envelope starts up to two
    // octaves above. Frequencies that divide 48 kHz would put their
    // aliases on their harmonics, out of sight.
    for f in [31.3, 52.7, 83.1, 121.9, 243.7, 487.3] {
        let dt = (f / SR) as f32;
        let f0 = f64::from(dt) * SR; // the frequency the f32 step plays
        let mut t = Triangle::new();
        let blamp: Vec<f32> = (0..N).map(|_| t.tick(dt)).collect();
        let a = common::aliasing_db_deep(&naive(dt), f0, SR, 20_000.0);
        let b = common::aliasing_db_deep(&blamp, f0, SR, 20_000.0);
        println!("triangle {f} Hz: aliasing naive {a:.1} dB, BLAMP {b:.1} dB");
        if f <= 120.0 {
            assert!(b < -90.0, "{f}: {b}");
        }
        // Where naive is already near the measurement's floor, there's
        // nothing to gain.
        if a > -140.0 {
            assert!(b < a - 10.0, "{f}: {a} → {b}");
        }
    }
}

#[test]
fn it_starts_at_zero_rising_and_peaks_at_half_phase() {
    let mut t = Triangle::new();
    // A fine step, so BLAMP's rounding of the corner is small.
    let dt = 0.001;
    let y: Vec<f32> = (0..1001).map(|_| t.tick(dt)).collect();
    assert!(y[0].to_bits() == 0 && y[1] > 0.0 && y[2] > y[1]);
    let peak = y.iter().copied().fold(f32::MIN, f32::max);
    assert!((peak - 1.0).abs() < 0.01, "{peak}");
}
