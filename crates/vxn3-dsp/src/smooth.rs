//! Parameter smoothing.

/// A value that glides to its target: a one-pole low-pass, so a step
/// reaches 63% of the way in the time constant and 99% in about 4.6 of
/// them.
#[derive(Clone, Copy, Debug)]
pub struct Smoothed {
    value: f32,
    target: f32,
    coeff: f32,
}

impl Smoothed {
    /// Settled at `value`, gliding with time constant `ms` at
    /// `sample_rate`.
    #[must_use]
    pub fn new(value: f32, ms: f32, sample_rate: f32) -> Self {
        Self {
            value,
            target: value,
            coeff: 1.0 - (-1.0 / (ms * 0.001 * sample_rate)).exp(),
        }
    }

    /// Glide to `target`.
    pub fn set(&mut self, target: f32) {
        self.target = target;
    }

    /// Jump to `target` now.
    pub fn snap(&mut self, target: f32) {
        self.target = target;
        self.value = target;
    }

    /// The target.
    #[must_use]
    pub fn target(&self) -> f32 {
        self.target
    }

    /// Whether it has arrived: it is exactly at its target.
    #[must_use]
    pub fn settled(&self) -> bool {
        self.value.to_bits() == self.target.to_bits()
    }

    /// The next sample's value. It lands on the target exactly once a
    /// step no longer moves it (or it is within a millionth of the
    /// target's scale), so settled values are exact.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let d = self.target - self.value;
        let next = self.value + d * self.coeff;
        if next.to_bits() == self.value.to_bits() || d.abs() <= 1e-6 * self.target.abs().max(1e-3) {
            self.value = self.target;
        } else {
            self.value = next;
        }
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_takes_its_time_constant_to_reach_63_percent() {
        let sr = 48_000.0;
        let mut s = Smoothed::new(0.0, 5.0, sr);
        s.set(1.0);
        let mut v = 0.0;
        for _ in 0..240 {
            v = s.tick();
        }
        assert!((v - (1.0 - (-1.0f32).exp())).abs() < 0.01, "{v}");
    }

    #[test]
    fn it_settles_exactly() {
        let mut s = Smoothed::new(0.0, 1.0, 48_000.0);
        s.set(0.5);
        for _ in 0..48_000 {
            s.tick();
        }
        assert!(s.settled());
        assert_eq!(s.tick().to_bits(), 0.5f32.to_bits());
    }
}
