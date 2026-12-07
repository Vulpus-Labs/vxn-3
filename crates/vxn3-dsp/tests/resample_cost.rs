//! The resampler's cost (0011): ns a read, at rate 1 and a little off.
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code
use vxn3_dsp::Resampler;

#[test]
#[ignore = "a measurement: run in release"]
fn a_read() {
    let r = Resampler::new();
    let x: Vec<f32> = (0..200_000).map(|i| (i as f32 * 0.01).sin()).collect();
    for rate in [1.0f32, 0.99, 1.01, 2.0, 4.0] {
        let t = std::time::Instant::now();
        let (mut pos, mut acc) = (200.0f64, 0.0f32);
        let n = 1_000_000;
        for _ in 0..n {
            if pos > 190_000.0 {
                pos = 200.0;
            }
            let i = pos.floor();
            acc += r.read(&x, i as usize, (pos - i) as f32, rate);
            pos += f64::from(rate);
        }
        let ns = t.elapsed().as_secs_f64() / f64::from(n) * 1e9;
        println!("rate {rate}: {ns:.1} ns a read ({acc})");
    }
}
