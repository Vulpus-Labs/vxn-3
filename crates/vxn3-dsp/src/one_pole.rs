//! The TPT one-pole.

use crate::prewarp;

/// A one-pole filter, low- and high-pass at once: the bilinear image of
/// `1 / (1 + s)` and `s / (1 + s)`, prewarped so the −3 dB point is
/// exact.
#[derive(Clone, Copy, Debug)]
pub struct OnePole {
    g: f32,
    state: f32,
}

impl OnePole {
    /// At `cutoff` Hz, at rest.
    #[must_use]
    pub fn new(cutoff: f32, sample_rate: f32) -> Self {
        let mut f = Self { g: 0.0, state: 0.0 };
        f.set(cutoff, sample_rate);
        f
    }

    /// Retune; the state carries over.
    #[inline]
    pub fn set(&mut self, cutoff: f32, sample_rate: f32) {
        let g = prewarp(cutoff, sample_rate);
        self.g = g / (1.0 + g);
    }

    /// One sample: `(low, high)`.
    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let v = (x - self.state) * self.g;
        let low = v + self.state;
        self.state = low + v;
        (low, x - low)
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.state = 0.0;
    }
}
