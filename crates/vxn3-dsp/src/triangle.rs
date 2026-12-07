//! A band-limited triangle.

use crate::blamp;

/// A triangle oscillator, its corners corrected by [`blamp`] residuals,
/// so it runs one sample late. Its phase starts at a quarter cycle: the
/// first sample is 0, rising, as a sine from phase 0 would be.
#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    phase: f32,
    held: f32,
}

impl Triangle {
    /// At the start of its cycle.
    #[must_use]
    pub fn new() -> Self {
        Self {
            phase: 0.25,
            held: 0.0,
        }
    }

    /// The phase, `0..1`, of the sample [`tick`](Self::tick) returns
    /// next: rising through 0 at 0.25, peaking at 0.5.
    #[must_use]
    pub fn phase(&self) -> f32 {
        self.phase
    }

    /// Advance by `dt` cycles (under 0.5) and return the previous
    /// sample, corrected.
    #[inline]
    pub fn tick(&mut self, dt: f32) -> f32 {
        let prev = self.phase;
        let mut phase = prev + dt;
        if phase >= 1.0 {
            phase -= 1.0;
        }
        let slope = 4.0 * dt;
        let mut now = 0.0;
        // A corner at 0.5 (slope −2·slope) and at 0 (+2·slope).
        if prev < 0.5 && phase >= 0.5 {
            let (before, at) = blamp((phase - 0.5) / dt);
            self.held -= 2.0 * slope * before;
            now -= 2.0 * slope * at;
        } else if phase < prev {
            let (before, at) = blamp(phase / dt);
            self.held += 2.0 * slope * before;
            now += 2.0 * slope * at;
        }
        now += if phase < 0.5 {
            4.0 * phase - 1.0
        } else {
            3.0 - 4.0 * phase
        };
        self.phase = phase;
        std::mem::replace(&mut self.held, now)
    }
}

impl Default for Triangle {
    fn default() -> Self {
        Self::new()
    }
}
