//! The modelled DAC's resampler (ADR 0001 §5): a zero-order hold at a
//! fractional clock, each step drawn with a windowed-sinc residual so
//! the staircase's images above the host's Nyquist don't fold back.
//!
//! [`StepTable`] is the residual, built once per sample rate and shared;
//! [`Hold`] is one clock driving `L` layers. The hold reads its input at
//! each clock instant by cubic Hermite, which needs one sample of
//! look-ahead, and draws each step [`Hold::DELAY`] samples late, so its
//! output is [`Hold::LATENCY`] samples behind its input at every sample
//! rate. A bypassed layer is delayed the same, bit for bit.
//!
//! A layer may instead be *sampled* (0034): its source knows the clock
//! (from [`Hold::edges`]) and sets its value on the host sample whose
//! tick falls in it, and the hold takes that value as it is rather than
//! reading between samples. A sampler reading its memory a whole sample
//! per tick is one.

use crate::Quantiser;

/// Table entries per sample of the kernel.
const PHASES: usize = 512;

/// The longest kernel's half-length, in samples.
const MAX_Z: usize = 8;

/// The ring buffers' length: at least `DELAY + MAX_Z + 4`.
const RING: usize = 32;

/// A windowed-sinc step, tabulated: the band-limited unit step `S(t)` on
/// `[−z, z]` samples around the step. The residual a step needs is
/// `S(t) − H(t)`, with `H`, the unit step, subtracted exactly; the table
/// holds `S`, which is smooth, because interpolating the residual itself
/// would read across its jump at 0.
#[derive(Clone, Debug)]
pub struct StepTable {
    z: usize,
    s: Box<[f32]>,
}

impl StepTable {
    /// The kernel for `sample_rate` (ticket 0004): 16 taps below
    /// 88.2 kHz, 8 at and above.
    #[must_use]
    pub fn for_rate(sample_rate: f32) -> Self {
        Self::new(if sample_rate < 88_200.0 { 8 } else { 4 })
    }

    /// A kernel of `2z` taps (`z` at most 8): a Kaiser-windowed sinc
    /// (β 8) cut at 0.9 × Nyquist, integrated. Allocates: build it off
    /// the audio thread.
    ///
    /// # Panics
    ///
    /// If `z` is 0 or over 8.
    #[must_use]
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    pub fn new(z: usize) -> Self {
        assert!(
            (1..=MAX_Z).contains(&z),
            "a step table's half-length is 1–8"
        );
        let (cut, beta) = (0.9f64, 8.0f64);
        let entries = 2 * z * PHASES;
        let i0b = crate::bessel_i0(beta);
        let kern: Vec<f64> = (0..=entries)
            .map(|i| {
                let time = i as f64 / PHASES as f64 - z as f64;
                let arg = std::f64::consts::PI * cut * time;
                let sinc = if arg.abs() < 1e-12 {
                    1.0
                } else {
                    arg.sin() / arg
                };
                let ratio = time / z as f64;
                cut * sinc * crate::bessel_i0(beta * (1.0 - ratio * ratio).max(0.0).sqrt()) / i0b
            })
            .collect();
        let total: f64 = kern.iter().sum();
        let mut acc = 0.0;
        let s = kern
            .iter()
            .map(|k| {
                acc += k / total;
                acc as f32
            })
            .collect();
        Self { z, s }
    }

    /// The kernel's half-length, in samples.
    #[must_use]
    pub fn half_length(&self) -> usize {
        self.z
    }

    /// The residual `t` samples after a unit step, `|t| < z`.
    #[inline]
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    pub fn residual(&self, t: f32) -> f32 {
        let pos = (t + self.z as f32) * PHASES as f32;
        let i = (pos as usize).min(self.s.len() - 2);
        let frac = pos - i as f32;
        let (lo, hi) = (self.s[i], self.s[i + 1]);
        let step = if t >= 0.0 { 1.0 } else { 0.0 };
        lo + (hi - lo) * frac - step
    }
}

/// One clock holding `L` layers. Allocation-free.
#[derive(Clone, Copy, Debug)]
pub struct Hold<const L: usize> {
    /// The clock's phase, in clock periods.
    phase: f32,
    /// Clock periods per host sample, at most 1.
    inc: f32,
    held: [f32; L],
    /// The host-rate input: for the Hermite read and the bypass.
    input: [[f32; RING]; L],
    /// The held values, by the sample they hold at.
    stairs: [[f32; RING]; L],
    /// The steps' residuals, accumulating until read.
    residuals: [[f32; RING]; L],
    at: usize,
}

impl<const L: usize> Hold<L> {
    /// How late each step is drawn: the longest kernel's half-length.
    pub const DELAY: usize = MAX_Z;
    /// Input to output, in samples: [`Self::DELAY`] and the read's one
    /// sample of look-ahead. The same at every sample rate.
    pub const LATENCY: usize = MAX_Z + 1;

    /// At rest, clocked at `clock` Hz.
    #[must_use]
    pub fn new(clock: f32, sample_rate: f32) -> Self {
        let mut h = Self {
            phase: 0.0,
            inc: 0.0,
            held: [0.0; L],
            input: [[0.0; RING]; L],
            stairs: [[0.0; RING]; L],
            residuals: [[0.0; RING]; L],
            at: 0,
        };
        h.set_clock(clock, sample_rate);
        h
    }

    /// Retune the clock, at once: the hold changes rate from its next
    /// step, so a change never clicks. Held at or below the host rate.
    #[inline]
    pub fn set_clock(&mut self, clock: f32, sample_rate: f32) {
        self.inc = (clock / sample_rate).clamp(1e-4, 1.0);
    }

    /// One host sample of each layer in, one out, [`Self::LATENCY`] late.
    /// Each layer's new value at a clock tick goes through its
    /// quantiser. A layer with `bypass` set comes out as it went in.
    #[inline]
    pub fn tick(
        &mut self,
        table: &StepTable,
        input: [f32; L],
        bypass: [bool; L],
        quantise: &[Quantiser; L],
    ) -> [f32; L] {
        self.tick_scaled(table, input, bypass, quantise, [1.0; L])
    }

    /// Which of the next `out.len()` host samples have a clock tick in
    /// them, as a tick will find, the clock unchanged.
    #[inline]
    pub fn edges(&self, out: &mut [bool]) {
        let mut phase = self.phase;
        for e in out {
            phase += self.inc;
            *e = phase >= 1.0;
            if *e {
                phase -= 1.0;
            }
        }
    }

    /// [`tick`](Self::tick) with each quantiser's full scale at `scale`
    /// (above 0): a value `x` is quantised as `scale · q(x / scale)`,
    /// its steps shrinking with the scale. An envelope passed as the
    /// scale makes the quantisation noise die with it, as a DAC before
    /// an analogue VCA. At 1 it is [`tick`](Self::tick), bit for bit.
    #[inline]
    pub fn tick_scaled(
        &mut self,
        table: &StepTable,
        input: [f32; L],
        bypass: [bool; L],
        quantise: &[Quantiser; L],
        scale: [f32; L],
    ) -> [f32; L] {
        self.tick_sampled(table, input, bypass, quantise, scale, [false; L])
    }

    /// [`tick_scaled`](Self::tick_scaled), with each layer that has
    /// `sampled` set held at this sample's input when a tick falls in
    /// it, not read between samples at the tick.
    #[inline]
    #[allow(clippy::cast_precision_loss)]
    pub fn tick_sampled(
        &mut self,
        table: &StepTable,
        input: [f32; L],
        bypass: [bool; L],
        quantise: &[Quantiser; L],
        scale: [f32; L],
        sampled: [bool; L],
    ) -> [f32; L] {
        let mask = RING - 1;
        let at = self.at;
        for (ring, &sample) in self.input.iter_mut().zip(&input) {
            ring[at] = sample;
        }
        // The hold's time is a sample behind the input, so the read
        // between samples `now − 1` and `now` has `now + 1` in hand.
        let now = (at + RING - 1) & mask;
        self.phase += self.inc;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            // The step was `ago` samples before `now`.
            let ago = self.phase / self.inc;
            let z = table.z;
            let mut taps = [0.0f32; 2 * MAX_Z];
            for (k, tap) in taps.iter_mut().enumerate().take(2 * z) {
                *tap = table.residual(k as f32 - z as f32 + ago);
            }
            for (((((ring, (held, res)), &bypassed), q), &s), &taken) in self
                .input
                .iter()
                .zip(self.held.iter_mut().zip(self.residuals.iter_mut()))
                .zip(&bypass)
                .zip(quantise)
                .zip(&scale)
                .zip(&sampled)
            {
                let value = if taken {
                    ring[at]
                } else {
                    hermite(
                        [
                            ring[(at + RING - 3) & mask],
                            ring[(at + RING - 2) & mask],
                            ring[now],
                            ring[at],
                        ],
                        1.0 - ago,
                    )
                };
                let value = if s.to_bits() == 1f32.to_bits() || q.is_off() {
                    q.apply(value)
                } else {
                    s * q.apply(value / s)
                };
                let height = value - *held;
                *held = value;
                if !bypassed && height != 0.0 {
                    for (k, tap) in taps.iter().enumerate().take(2 * z) {
                        res[(now + RING + k - z) & mask] += height * tap;
                    }
                }
            }
        }
        // Sample `now − DELAY` takes no more residuals: it is final.
        let read = (now + RING - Self::DELAY) & mask;
        let mut out = [0.0; L];
        for (l, o) in out.iter_mut().enumerate() {
            self.stairs[l][now] = self.held[l];
            *o = if bypass[l] {
                self.input[l][read]
            } else {
                self.stairs[l][read] + self.residuals[l][read]
            };
            self.residuals[l][read] = 0.0;
        }
        self.at = (at + 1) & mask;
        out
    }

    /// Back to rest: silence in, silence out.
    pub fn reset(&mut self) {
        self.phase = 0.0;
        self.held = [0.0; L];
        self.input = [[0.0; RING]; L];
        self.stairs = [[0.0; RING]; L];
        self.residuals = [[0.0; RING]; L];
    }
}

/// Cubic Hermite through `p[1]` and `p[2]`, at `f` in `0..=1` between them.
#[inline]
fn hermite(p: [f32; 4], f: f32) -> f32 {
    let c1 = 0.5 * (p[2] - p[0]);
    let c2 = p[0] - 2.5 * p[1] + 2.0 * p[2] - 0.5 * p[3];
    let c3 = 0.5 * (p[3] - p[0]) + 1.5 * (p[1] - p[2]);
    ((c3 * f + c2) * f + c1) * f + p[1]
}
