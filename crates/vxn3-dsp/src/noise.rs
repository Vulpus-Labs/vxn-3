//! White noise.

/// White noise, uniform in `-1..1`, from a 32-bit xorshift: the same
/// seed gives the same noise, so a voice's grain is repeatable.
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    state: u32,
}

impl Noise {
    /// From `seed`; 0 is replaced, as xorshift would stick there.
    #[must_use]
    pub const fn new(seed: u32) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9 } else { seed },
        }
    }

    /// The next sample.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        // The top 24 bits, exact in f32, onto -1..1.
        #[allow(clippy::cast_precision_loss)]
        let u = (x >> 8) as f32 * (1.0 / 16_777_216.0);
        2.0 * u - 1.0
    }
}
