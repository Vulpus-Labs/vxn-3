//! The TPT state-variable filter.

use crate::prewarp;

/// One sample of an [`Svf`]'s outputs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvfOut {
    /// Low-pass: `1 / (s² + s/Q + 1)`.
    pub low: f32,
    /// Band-pass, unity at the cutoff: `(s/Q) / (s² + s/Q + 1)`.
    pub band: f32,
    /// High-pass: `s² / (s² + s/Q + 1)`.
    pub high: f32,
}

/// A two-pole state-variable filter (Zavalishin's TPT form): the
/// bilinear image of the analogue prototype, prewarped at the cutoff,
/// stable under per-sample retuning.
#[derive(Clone, Copy, Debug)]
pub struct Svf {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    ic1: f32,
    ic2: f32,
}

impl Svf {
    /// At rest and untuned: [`set`](Self::set) it before use.
    pub const REST: Self = Self {
        k: 0.0,
        a1: 0.0,
        a2: 0.0,
        a3: 0.0,
        ic1: 0.0,
        ic2: 0.0,
    };

    /// At `cutoff` Hz and resonance `q` (0.5 and up; 0.707 is
    /// Butterworth), at rest.
    #[must_use]
    pub fn new(cutoff: f32, q: f32, sample_rate: f32) -> Self {
        let mut f = Self {
            k: 0.0,
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            ic1: 0.0,
            ic2: 0.0,
        };
        f.set(cutoff, q, sample_rate);
        f
    }

    /// Retune; the state carries over.
    #[inline]
    pub fn set(&mut self, cutoff: f32, q: f32, sample_rate: f32) {
        let g = prewarp(cutoff, sample_rate);
        self.k = 1.0 / q.max(0.05);
        self.a1 = 1.0 / (1.0 + g * (g + self.k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    /// One sample.
    #[inline]
    pub fn tick(&mut self, x: f32) -> SvfOut {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        SvfOut {
            low: v2,
            band: self.k * v1,
            high: x - self.k * v1 - v2,
        }
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }
}
