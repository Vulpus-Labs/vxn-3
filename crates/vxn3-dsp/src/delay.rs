//! Delay lines and all-passes of fixed length, allocated once.

/// A delay line `len` samples long.
#[derive(Clone, Debug)]
pub struct Delay {
    buf: Vec<f32>,
    /// The next write, which is also the oldest sample.
    at: usize,
}

impl Delay {
    /// Silent, `len` samples long (at least 1).
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(1)],
            at: 0,
        }
    }

    /// Its length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    /// Never: a delay is at least one sample long.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        false
    }

    /// `x` in; out, the sample pushed `len` samples ago.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let y = self.buf[self.at];
        self.push(x);
        y
    }

    /// `x` in.
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.buf[self.at] = x;
        self.at += 1;
        if self.at == self.buf.len() {
            self.at = 0;
        }
    }

    /// The sample pushed `n` samples ago, `1..=len`.
    #[inline]
    #[must_use]
    pub fn read(&self, n: usize) -> f32 {
        let len = self.buf.len();
        debug_assert!((1..=len).contains(&n));
        let i = self.at + len - n;
        self.buf[if i >= len { i - len } else { i }]
    }

    /// The signal `d` samples ago, `1.0..len`, between samples by
    /// straight line.
    #[inline]
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn read_frac(&self, d: f32) -> f32 {
        let n = d as usize;
        let f = d - n as f32;
        let a = self.read(n);
        a + (self.read(n + 1) - a) * f
    }

    /// The signal `d` samples ago, `2.0..len − 1`, between samples by a
    /// four-point Hermite cubic: for a read that moves, where a straight
    /// line's dulling would come and go with the motion.
    #[inline]
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    pub fn read_hermite(&self, d: f32) -> f32 {
        let n = d as usize;
        let t = d - n as f32;
        // Newest to oldest: the samples n − 1, n, n + 1 and n + 2 ago.
        let (y0, y1, y2, y3) = (
            self.read(n - 1),
            self.read(n),
            self.read(n + 1),
            self.read(n + 2),
        );
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * t + c2) * t + c1) * t + y1
    }

    /// Silence.
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
        self.at = 0;
    }
}

/// A Schroeder all-pass: `y = −g·x + d`, `v = x + g·d` into a delay
/// `len` long, `d` its output. Its delay can be read inside, and
/// modulated below its length.
#[derive(Clone, Debug)]
pub struct Allpass {
    line: Delay,
}

impl Allpass {
    /// Silent, `len` samples long.
    #[must_use]
    pub fn new(len: usize) -> Self {
        Self {
            line: Delay::new(len),
        }
    }

    /// `x` through it at gain `g`, its delay its length.
    #[inline]
    pub fn tick(&mut self, x: f32, g: f32) -> f32 {
        let d = self.line.read(self.line.len());
        let v = x + g * d;
        self.line.push(v);
        d - g * v
    }

    /// `x` through it at gain `g`, its delay `delay` samples
    /// (`1.0..len − 1`), read between samples.
    #[inline]
    pub fn tick_at(&mut self, x: f32, g: f32, delay: f32) -> f32 {
        let d = self.line.read_frac(delay);
        let v = x + g * d;
        self.line.push(v);
        d - g * v
    }

    /// Its inside `n` samples ago, `1..=len`: for taps.
    #[inline]
    #[must_use]
    pub fn read(&self, n: usize) -> f32 {
        self.line.read(n)
    }

    /// Silence.
    pub fn clear(&mut self) {
        self.line.clear();
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact: delays move samples, not compute them
mod tests {
    use super::*;

    #[test]
    fn a_delay_delays_by_its_length() {
        let mut d = Delay::new(5);
        let out: Vec<f32> = (0..12)
            .map(|i| d.tick(if i == 0 { 1.0 } else { 0.0 }))
            .collect();
        assert_eq!(out.iter().position(|&s| s == 1.0), Some(5));
        let mut d = Delay::new(4);
        for x in [0.0, 1.0, 2.0, 3.0] {
            d.push(x);
        }
        assert_eq!([d.read(1), d.read(4)], [3.0, 0.0]);
        assert!((d.read_frac(1.25) - 2.75).abs() < 1e-6);
    }

    #[test]
    fn an_allpass_passes_all_energy() {
        for g in [-0.7, 0.5, 0.75] {
            let mut a = Allpass::new(37);
            let e: f64 = (0..20_000)
                .map(|i| f64::from(a.tick(if i == 0 { 1.0 } else { 0.0 }, g).powi(2)))
                .sum();
            assert!((e - 1.0).abs() < 1e-5, "{g}: {e}");
        }
    }
}
