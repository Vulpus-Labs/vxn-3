//! The square bank's aliasing at the 808's metal frequencies, and its
//! sum.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use vxn3_dsp::{MAX_SQUARES, SquareBank, StepTable};

const N: usize = 1 << 17;

fn square(f: f64, sr: f64) -> (Vec<f32>, f64) {
    let table = StepTable::for_rate(sr as f32);
    let d = (f / sr) as f32;
    let mut dt = [0.0; MAX_SQUARES];
    dt[0] = d;
    let mut bank = SquareBank::new(1, [0.13; MAX_SQUARES]);
    let x = (0..N + 64)
        .map(|_| bank.tick(&table, &dt))
        .skip(64)
        .collect();
    (x, f64::from(d) * sr)
}

#[test]
fn each_square_aliases_below_80_db() {
    for sr in [48_000.0, 96_000.0] {
        for f in [205.3, 304.4, 369.6, 522.7, 540.0, 800.0, 799.1] {
            // 800 divides 48 kHz, hiding its aliases on its harmonics;
            // 799.1 shows them.
            let (x, f0) = square(f, sr);
            let a = common::aliasing_db_deep(&x, f0, sr, 20_000.0);
            println!("square {f} Hz at {} kHz: aliasing {a:.1} dB", sr / 1000.0);
            assert!(a < -80.0, "{f} at {sr}: {a}");
        }
    }
}

#[test]
fn a_square_swings_between_minus_one_and_one() {
    let (x, _) = square(500.0, 48_000.0);
    let (lo, hi) = x
        .iter()
        .fold((0.0f32, 0.0f32), |(l, h), &s| (l.min(s), h.max(s)));
    // The band-limited edges overshoot a little (Gibbs).
    assert!(
        hi > 1.0 && hi < 1.15 && lo < -1.0 && lo > -1.15,
        "{lo} {hi}"
    );
    let mean = x.iter().map(|&s| f64::from(s)).sum::<f64>() / x.len() as f64;
    assert!(mean.abs() < 0.01, "{mean}");
}
