//! 2× oversampling through a half-band FIR.
//!
//! A Kaiser-windowed half-band low-pass of [`HalfBand::TAPS`] taps: every
//! other tap but the centre is zero, so each direction runs only the
//! [`HalfBand::SIDE`] nonzero pairs. At 48 kHz the band edge is the base
//! rate's Nyquist; the passband reaches 20 kHz and the stopband starts at
//! 28 kHz, with ripple and attenuation as its tests measure.

/// Nonzero taps on each side of the centre.
const SIDE: usize = 18;

/// The half-band filter's taps, shared by both directions.
#[derive(Clone, Copy, Debug)]
pub struct HalfBand {
    /// The nonzero side taps, nearest the centre first: tap `35 ± (2i+1)`.
    side: [f32; SIDE],
}

impl HalfBand {
    /// Nonzero taps on each side of the centre.
    pub const SIDE: usize = SIDE;
    /// Taps in all, zeros included.
    pub const TAPS: usize = 4 * SIDE - 1;
    /// Latency of one direction, in samples at the doubled rate.
    pub const DELAY: usize = 2 * SIDE - 1;
    /// Latency of up then down, in base-rate samples.
    pub const ROUND_TRIP: usize = Self::DELAY;
    /// The Kaiser window's β: about 90 dB of stopband.
    const BETA: f64 = 8.96;

    /// The taps, designed in `f64`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    pub fn new() -> Self {
        let m = Self::DELAY as f64;
        let i0_beta = bessel_i0(Self::BETA);
        let mut side = [0.0; SIDE];
        for (i, t) in side.iter_mut().enumerate() {
            let n = (2 * i + 1) as f64;
            let ideal = (std::f64::consts::FRAC_PI_2 * n).sin() / (std::f64::consts::PI * n);
            let r = n / m;
            let w = bessel_i0(Self::BETA * (1.0 - r * r).max(0.0).sqrt()) / i0_beta;
            *t = (ideal * w) as f32;
        }
        Self { side }
    }

    /// Every tap, zeros included: for measuring.
    #[must_use]
    pub fn taps(&self) -> [f32; 4 * SIDE - 1] {
        let mut h = [0.0; 4 * SIDE - 1];
        let c = Self::DELAY;
        h[c] = 0.5;
        for (i, &t) in self.side.iter().enumerate() {
            h[c - (2 * i + 1)] = t;
            h[c + 2 * i + 1] = t;
        }
        h
    }
}

impl Default for HalfBand {
    fn default() -> Self {
        Self::new()
    }
}

/// `I₀`, the modified Bessel function of the first kind, by its series.
fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term, q) = (1.0, 1.0, x * x / 4.0);
    let mut k = 1.0;
    while term > 1e-12 * sum {
        term *= q / (k * k);
        sum += term;
        k += 1.0;
    }
    sum
}

/// A delay line of `SIDE * 2` base samples, read newest first.
#[derive(Clone, Copy, Debug)]
struct History {
    /// Twice over, so a window is always one contiguous slice.
    buf: [f32; 4 * SIDE],
    /// Where the newest sample is.
    at: usize,
}

impl History {
    const LEN: usize = 2 * SIDE;
    const ZERO: Self = Self {
        buf: [0.0; 4 * SIDE],
        at: 0,
    };

    #[inline]
    fn push(&mut self, x: f32) {
        self.at = if self.at == 0 {
            Self::LEN - 1
        } else {
            self.at - 1
        };
        self.buf[self.at] = x;
        self.buf[self.at + Self::LEN] = x;
    }

    /// The last `LEN` samples, newest first.
    #[inline]
    fn window(&self) -> &[f32] {
        &self.buf[self.at..self.at + Self::LEN]
    }
}

/// Base rate to 2×.
#[derive(Clone, Copy, Debug)]
pub struct HalfBandUp {
    taps: HalfBand,
    history: History,
}

impl HalfBandUp {
    /// With `taps`, at rest.
    #[must_use]
    pub fn new(taps: HalfBand) -> Self {
        Self {
            taps,
            history: History::ZERO,
        }
    }

    /// One base-rate sample in, two at the doubled rate out, delayed by
    /// [`HalfBand::DELAY`] of those.
    #[inline]
    pub fn tick(&mut self, x: f32) -> [f32; 2] {
        self.history.push(x);
        let w = self.history.window();
        // Even outputs: the side taps over the zero-stuffed input. Taps
        // DELAY ∓ (2i+1) meet the inputs 17 − i and 18 + i samples back.
        let mut even = 0.0;
        for i in 0..SIDE {
            even += self.taps.side[i] * (w[SIDE - 1 - i] + w[SIDE + i]);
        }
        // Odd outputs: the centre tap alone, 0.5 × the gain of 2.
        let odd = w[SIDE - 1];
        [2.0 * even, odd]
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.history = History::ZERO;
    }
}

/// 2× to base rate.
#[derive(Clone, Copy, Debug)]
pub struct HalfBandDown {
    taps: HalfBand,
    /// The pairs' first samples, which meet the side taps.
    even: History,
    /// The pairs' second samples, which meet the centre tap.
    odd: History,
}

impl HalfBandDown {
    /// With `taps`, at rest.
    #[must_use]
    pub fn new(taps: HalfBand) -> Self {
        Self {
            taps,
            even: History::ZERO,
            odd: History::ZERO,
        }
    }

    /// Two doubled-rate samples in, one base-rate sample out: the
    /// filter's output at the pair's first sample, [`HalfBand::DELAY`]
    /// doubled-rate samples late. Filtered there, after [`HalfBandUp`]
    /// the round trip is a whole number of base-rate samples,
    /// [`HalfBand::ROUND_TRIP`].
    #[inline]
    pub fn tick(&mut self, pair: [f32; 2]) -> f32 {
        self.even.push(pair[0]);
        self.odd.push(pair[1]);
        let w = self.even.window();
        let mut y = 0.5 * self.odd.window()[SIDE];
        for i in 0..SIDE {
            y += self.taps.side[i] * (w[SIDE - 1 - i] + w[SIDE + i]);
        }
        y
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.even = History::ZERO;
        self.odd = History::ZERO;
    }
}
