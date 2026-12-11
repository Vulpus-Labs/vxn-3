//! The quantiser: µ-law's noise follows the signal; linear's sits as a
//! floor. Silence stays silent; off is transparent.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use std::f64::consts::PI;
use vxn3_dsp::Quantiser;

/// Signal-to-quantisation-noise of a 997 Hz sine at `level` dB, in dB.
fn snr(q: Quantiser, level: f64) -> f64 {
    let a = 10f64.powf(level / 20.0);
    let (mut sig, mut noise) = (0.0, 0.0);
    for i in 0..48_000 {
        let x = a * (2.0 * PI * 997.0 * f64::from(i) / 48_000.0).sin();
        let y = f64::from(q.apply(x as f32));
        sig += x * x;
        noise += (y - x) * (y - x);
    }
    10.0 * (sig / noise).log10()
}

#[test]
fn mu_laws_noise_follows_the_signal_and_linears_does_not() {
    let levels = [-1.0, -12.0, -24.0, -36.0];
    let lin: Vec<f64> = levels
        .iter()
        .map(|&l| snr(Quantiser::new(8, false), l))
        .collect();
    let mu: Vec<f64> = levels
        .iter()
        .map(|&l| snr(Quantiser::new(8, true), l))
        .collect();
    for ((l, a), b) in levels.iter().zip(&lin).zip(&mu) {
        println!("8 bits, sine at {l} dB: SNR linear {a:.1} dB, µ-law {b:.1} dB");
    }
    let spread = |v: &[f64]| {
        v.iter().copied().fold(f64::MIN, f64::max) - v.iter().copied().fold(f64::MAX, f64::min)
    };
    // Linear: the noise is a floor, so SNR falls with the level, dB for dB.
    assert!(spread(&lin) > 30.0, "{lin:?}");
    // µ-law: the noise rides the signal, so SNR barely moves.
    assert!(spread(&mu) < 6.0, "{mu:?}");
    // At full scale linear is the finer; quietly, µ-law.
    assert!(lin[0] > mu[0] && mu[3] > lin[3]);
}

#[test]
fn silence_stays_silent_and_off_is_transparent() {
    for q in [
        Quantiser::new(4, false),
        Quantiser::new(4, true),
        Quantiser::new(16, true),
    ] {
        assert_eq!(q.apply(0.0).to_bits(), 0);
        assert!(q.apply(0.001).abs() <= 0.001 + 1e-6 || q.apply(0.001) == 0.0);
    }
    let off = Quantiser::OFF;
    for i in 0..10_000 {
        let x = (i as f32 * 0.000_37).sin() * 1.3;
        assert_eq!(off.apply(x).to_bits(), x.to_bits());
    }
}

#[test]
fn the_steps_are_the_bit_depths() {
    // Linear, 4 bits: steps of 1/8, clipped below +1.
    let q = Quantiser::new(4, false);
    assert!((q.apply(0.3) - 0.25).abs() < 1e-6);
    assert!((q.apply(0.99) - 0.875).abs() < 1e-6);
    assert!((q.apply(-2.0) + 1.0).abs() < 1e-6);
    // Distinct outputs over the range: 2^bits.
    for bits in [4u32, 6, 8] {
        for mu in [false, true] {
            let q = Quantiser::new(bits, mu);
            let mut seen: Vec<u32> = (0..=40_000)
                .map(|i| q.apply(i as f32 / 20_000.0 - 1.0).to_bits())
                .collect();
            seen.sort_unstable();
            seen.dedup();
            // −0.0 and +0.0 may both appear for µ-law.
            assert!(
                seen.len() <= (1 << bits) + 1 && seen.len() >= (1 << bits) - 1,
                "{bits} {mu}: {}",
                seen.len()
            );
        }
    }
}

#[test]
fn fractional_bits_fall_between_whole_ones() {
    // Whole bits are `new`'s quantiser; a fraction between them, its
    // noise between theirs.
    for mu in [false, true] {
        for bits in [4u32, 8, 12] {
            let f = Quantiser::fractional(bits as f32, mu);
            assert_eq!(f, Quantiser::new(bits, mu), "{bits} bits, µ-law {mu}");
        }
        let (coarse, mid, fine) = (
            snr(Quantiser::new(6, mu), -6.0),
            snr(Quantiser::fractional(6.5, mu), -6.0),
            snr(Quantiser::new(7, mu), -6.0),
        );
        println!("µ-law {mu}: 6 bits {coarse:.1} dB, 6.5 {mid:.1}, 7 {fine:.1}");
        assert!(coarse < mid && mid < fine, "{coarse} {mid} {fine}");
    }
}
