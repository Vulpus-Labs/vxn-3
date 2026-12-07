//! The reconstruction filter: Butterworth at 2, 4 and 6 poles, −3 dB at
//! its cutoff, falling 12 dB an octave per section; off is transparent.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use common::sine_gain_db;
use vxn3_dsp::Reconstruction;

const SR: f64 = 48_000.0;

#[test]
fn butterworth_at_each_order() {
    let fc = 4_000.0;
    for poles in [2usize, 4, 6] {
        let gain = |f: f64| {
            let mut r = Reconstruction::new(poles, fc as f32, SR as f32);
            sine_gain_db(f, SR, |x| r.tick(x))
        };
        let (pass, at, octave) = (gain(500.0), gain(fc), gain(2.0 * fc));
        // The prototype's at 2·fc, through the bilinear warping.
        let pi = std::f64::consts::PI;
        let w = (pi * 2.0 * fc / SR).tan() / (pi * fc / SR).tan();
        #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
        let want = -10.0 * (1.0 + w.powi(2 * poles as i32)).log10();
        println!(
            "{poles} poles at {fc} Hz: 500 Hz {pass:.3} dB, cutoff {at:.3} dB, octave up {octave:.2} dB (want {want:.2})"
        );
        assert!(pass.abs() < 0.01);
        assert!((at + 3.0103).abs() < 0.03, "{at}");
        assert!((octave - want).abs() < 0.1, "{octave} vs {want}");
    }
}

#[test]
fn off_is_bit_transparent() {
    let mut r = Reconstruction::new(0, 4_000.0, SR as f32);
    for i in 0..10_000u16 {
        let x = (f32::from(i) * 0.013).sin();
        assert_eq!(r.tick(x).to_bits(), x.to_bits());
    }
}
