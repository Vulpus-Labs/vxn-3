//! A bank of band-limited square oscillators.

use crate::StepTable;

/// The most oscillators in a bank.
pub const MAX_SQUARES: usize = 6;

/// How late the bank's output is: the step table's longest half-length.
const DELAY: usize = 8;

/// The ring buffers' length.
const RING: usize = 32;

/// Up to six square oscillators summed, each edge drawn with a
/// windowed-sinc step from a [`StepTable`] (ticket 0004's kernel), so
/// the sum is [`SquareBank::DELAY`] samples late. Each square swings
/// between −1 and 1.
#[derive(Clone, Copy, Debug)]
pub struct SquareBank {
    phase: [f32; MAX_SQUARES],
    count: usize,
    /// The naive sum, by sample.
    naive: [f32; RING],
    /// The edges' residuals, accumulating until read.
    residuals: [f32; RING],
    at: usize,
}

impl SquareBank {
    /// How late the output is, in samples, at every sample rate.
    pub const DELAY: usize = DELAY;

    /// `count` oscillators (at most six), at the given starting phases
    /// (`0..1`; a square is high below 0.5).
    #[must_use]
    pub fn new(count: usize, phases: [f32; MAX_SQUARES]) -> Self {
        Self {
            phase: phases,
            count: count.min(MAX_SQUARES),
            naive: [0.0; RING],
            residuals: [0.0; RING],
            at: 0,
        }
    }

    /// One sample, each oscillator advanced by its `dt` (cycles per
    /// sample, under 0.5): the sum [`Self::DELAY`] samples ago.
    #[inline]
    #[allow(clippy::cast_precision_loss)]
    pub fn tick(&mut self, table: &StepTable, dt: &[f32; MAX_SQUARES]) -> f32 {
        let mask = RING - 1;
        let now = self.at;
        let z = table.half_length();
        let mut sum = 0.0;
        for (p, &d) in self.phase.iter_mut().zip(dt).take(self.count) {
            let prev = *p;
            let mut next = prev + d;
            // Edges in (prev, next]: falling at 0.5, rising at 1.
            let mut edge = |at: f32, height: f32| {
                let ago = (next - at) / d;
                for k in 0..2 * z {
                    let t = k as f32 - z as f32 + ago;
                    self.residuals[(now + RING + k - z) & mask] += height * table.residual(t);
                }
            };
            if prev < 0.5 && next >= 0.5 {
                edge(0.5, -2.0);
            }
            if next >= 1.0 {
                edge(1.0, 2.0);
                next -= 1.0;
            }
            *p = next;
            sum += if next < 0.5 { 1.0 } else { -1.0 };
        }
        self.naive[now] = sum;
        let read = (now + RING - DELAY) & mask;
        let out = self.naive[read] + self.residuals[read];
        self.residuals[read] = 0.0;
        self.at = (now + 1) & mask;
        out
    }
}
