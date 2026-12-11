//! The modelled DAC's quantiser.

/// µ-law's µ, as G.711.
const MU: f32 = 255.0;

/// A quantiser: `bits` of resolution over `-1..1`, linear or µ-law
/// companded, or off. Mid-tread, so silence stays exactly silent.
///
/// µ-law compresses the signal (`ln(1 + µ|x|) / ln(1 + µ)`) before
/// rounding and expands it after, so its steps are fine near zero and
/// coarse near full scale: the noise follows the signal's level instead
/// of sitting as a floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quantiser {
    /// Steps per unit, `2^(bits − 1)`; 0 when off.
    scale: f32,
    mu: bool,
}

impl Quantiser {
    /// No quantising: bit-transparent.
    pub const OFF: Self = Self {
        scale: 0.0,
        mu: false,
    };

    /// `bits` (clamped to 2–24), µ-law companded if `mu`.
    #[must_use]
    pub fn new(bits: u32, mu: bool) -> Self {
        #[allow(clippy::cast_precision_loss)]
        let scale = (1u32 << (bits.clamp(2, 24) - 1)) as f32;
        Self { scale, mu }
    }

    /// `bits` of resolution, a fraction allowed (clamped to 2–24): its
    /// steps between those of the depths either side. Whole bits give
    /// [`new`](Self::new)'s quantiser.
    #[must_use]
    pub fn fractional(bits: f32, mu: bool) -> Self {
        Self {
            scale: (bits.clamp(2.0, 24.0) - 1.0).exp2(),
            mu,
        }
    }

    /// Whether it does anything.
    #[must_use]
    pub fn is_off(&self) -> bool {
        self.scale == 0.0
    }

    /// `x` quantised, clipped to the converter's range.
    #[inline]
    #[must_use]
    pub fn apply(&self, x: f32) -> f32 {
        if self.scale == 0.0 {
            return x;
        }
        let top = 1.0 - 1.0 / self.scale;
        if self.mu {
            let a = x.abs().min(1.0);
            let c = (MU * a).ln_1p() / MU.ln_1p();
            let q = ((c * self.scale).round() / self.scale).min(top);
            (MU.ln_1p() * q).exp_m1() / MU * x.signum()
        } else {
            ((x * self.scale).round() / self.scale).clamp(-1.0, top)
        }
    }
}
