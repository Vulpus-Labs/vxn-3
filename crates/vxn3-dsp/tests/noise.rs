//! The noise is white: mean 0, the uniform distribution's variance, and
//! a flat spectrum.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use common::{db, power};
use vxn3_dsp::Noise;

#[test]
fn the_noise_is_uniform_and_white() {
    let mut n = Noise::new(1);
    let x: Vec<f32> = (0..1 << 16).map(|_| n.tick()).collect();
    #[allow(clippy::cast_precision_loss)]
    let len = x.len() as f64;
    let mean = x.iter().map(|&s| f64::from(s)).sum::<f64>() / len;
    let var = x.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>() / len - mean * mean;
    assert!(mean.abs() < 0.01, "{mean}");
    assert!((var - 1.0 / 3.0).abs() < 0.01, "{var}");
    assert!(x.iter().all(|s| (-1.0..1.0).contains(s)));
    let p = power(&x);
    let half = p.len() / 2;
    let low: f64 = p[1..half].iter().sum();
    let high: f64 = p[half..].iter().sum();
    println!("noise: low half vs high half {:.3} dB", db(low / high));
    assert!(db(low / high).abs() < 0.2);
}

#[test]
fn a_seed_repeats_and_seeds_differ() {
    let take = |seed| {
        let mut n = Noise::new(seed);
        (0..64).map(|_| n.tick()).collect::<Vec<_>>()
    };
    assert_eq!(take(7), take(7));
    assert_ne!(take(7), take(8));
    assert!(take(0).iter().any(|&s| s != 0.0));
}
