//! 4× oversampling: two half-band stages, for a nonlinearity whose
//! harmonics would alias at 2× (vxn-3's bus clipper).

use crate::halfband::{HalfBand, HalfBandDown, HalfBandUp};

/// A function run at four times the rate, between two half-band stages
/// each way.
#[derive(Clone, Copy, Debug)]
pub struct Oversampler4 {
    up: HalfBandUp,
    down: HalfBandDown,
    inner_up: HalfBandUp,
    inner_down: HalfBandDown,
    /// The 2× stream's last sample: the inner stage runs one 2× sample
    /// late, so its round trip is a whole number of base samples.
    carry: f32,
}

impl Oversampler4 {
    /// Input to output in base samples: the outer round trip, and the
    /// inner one (at 2×) padded by a 2× sample to a whole base sample.
    pub const LATENCY: usize = HalfBand::ROUND_TRIP + HalfBand::ROUND_TRIP.div_ceil(2);

    /// At rest.
    #[must_use]
    pub fn new() -> Self {
        let taps = HalfBand::new();
        Self {
            up: HalfBandUp::new(taps),
            down: HalfBandDown::new(taps),
            inner_up: HalfBandUp::new(taps),
            inner_down: HalfBandDown::new(taps),
            carry: 0.0,
        }
    }

    /// `x` through `f` at 4×, [`Self::LATENCY`] late.
    #[inline]
    pub fn tick(&mut self, x: f32, mut f: impl FnMut(f32) -> f32) -> f32 {
        let pair = self.up.tick(x);
        // The 2× stream, one sample late.
        let late = [self.carry, pair[0]];
        self.carry = pair[1];
        let mut twice = [0.0; 2];
        for (t, &s) in twice.iter_mut().zip(&late) {
            let quad = self.inner_up.tick(s).map(&mut f);
            *t = self.inner_down.tick(quad);
        }
        self.down.tick(twice)
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.up.reset();
        self.down.reset();
        self.inner_up.reset();
        self.inner_down.reset();
        self.carry = 0.0;
    }
}

impl Default for Oversampler4 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss)]
mod tests {
    use super::*;

    #[test]
    fn an_impulse_comes_out_latency_late() {
        let mut o = Oversampler4::new();
        let out: Vec<f32> = (0..200)
            .map(|i| o.tick(if i == 0 { 1.0 } else { 0.0 }, |v| v))
            .collect();
        let peak = out
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .unwrap()
            .0;
        assert_eq!(Oversampler4::LATENCY, 53);
        assert_eq!(peak, Oversampler4::LATENCY);
        // Symmetric about it: linear phase, a whole-sample delay.
        for k in 1..30 {
            let (a, b) = (out[peak - k], out[peak + k]);
            assert!((a - b).abs() < 1e-6, "{k}: {a} {b}");
        }
    }

    #[test]
    fn identity_is_flat_through_the_band() {
        for hz in [100.0, 5_000.0, 15_000.0, 19_000.0] {
            let mut o = Oversampler4::new();
            let (mut e_in, mut e_out) = (0.0f64, 0.0f64);
            for i in 0..48_000 {
                let x = (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin();
                let y = o.tick(x, |v| v);
                if i > 1_000 {
                    e_in += f64::from(x * x);
                    e_out += f64::from(y * y);
                }
            }
            let db = 10.0 * (e_out / e_in).log10();
            assert!(db.abs() < 0.05, "{hz}: {db}");
        }
    }
}
