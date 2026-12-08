//! The noise layer (ADR 0001 §3): white noise from the hit's seed
//! through a band-pass or high-pass (TPT state-variable), under an
//! exponential decay. Each hit has its own noise and filter, starting at
//! rest, so a hit with the voice's fixed seed renders the same every time.
//!
//! **Multi-trigger** (the clap's and tambourine's, 0009): Noise Bursts
//! above 1 strikes the envelope again every Burst Spacing, each burst
//! falling 20 dB by the next; the last falls by Noise Decay, the tail.
//! Count and spacing are taken at the strike.
//!
//! **Snappy** moves the layer against the body: from 0 to 1 the noise's
//! level goes from −12 dB to +12 dB and its decay from half to twice
//! Noise Decay, neutral at 0.5. The body is untouched.

use crate::BLOCK;
use vxn3_dsp::{Noise, Svf};

/// The level the noise's envelope ends at: −100 dB.
const SILENT: f32 = 1e-5;

/// How far a burst falls before the next, in dB.
const BURST_FALL_DB: f32 = 20.0;

/// A hit's bursts: how many, how far apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bursts {
    /// How many, 1 or more; 1 is a plain decay.
    pub count: u32,
    /// Samples between them.
    pub spacing: u32,
}

impl Bursts {
    /// Noise Bursts' position and Burst Spacing in ms, at `sample_rate`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn new(position: f32, spacing_ms: f32, sample_rate: f32) -> Self {
        Self {
            count: position.round().max(0.0) as u32 + 1,
            spacing: ((spacing_ms * 0.001 * sample_rate).round() as u32).max(1),
        }
    }
}

/// Snappy's reach either side of 0.5: level in dB, decay in octaves.
const SNAPPY_DB: f32 = 12.0;
const SNAPPY_OCTAVES: f32 = 1.0;

/// Snappy's level gain at `snappy` in `0..=1`.
#[must_use]
pub fn snappy_gain(snappy: f32) -> f32 {
    10f32.powf((snappy - 0.5) * 2.0 * SNAPPY_DB / 20.0)
}

/// Snappy's decay-time scale at `snappy` in `0..=1`.
#[must_use]
pub fn snappy_decay(snappy: f32) -> f32 {
    ((snappy - 0.5) * 2.0 * SNAPPY_OCTAVES).exp2()
}

/// Noise Resonance (`0..=1`) as the filter's Q: 0.5 to 10, exponential.
#[must_use]
pub fn resonance_q(resonance: f32) -> f32 {
    0.5 * 20f32.powf(resonance.clamp(0.0, 1.0))
}

/// The noise layer's controls for one block, from the voice's smoothed
/// parameters.
#[derive(Clone, Copy, Debug)]
pub struct NoiseCtl {
    /// The filter's cutoff, in hertz (Noise Tune moved by the voice's
    /// Tune).
    pub cutoff: [f32; BLOCK],
    /// The layer's gain: Noise Level and Snappy.
    pub gain: [f32; BLOCK],
    /// The filter's Q.
    pub q: f32,
    /// High-pass rather than band-pass.
    pub high: bool,
    /// The envelope's per-sample multiplier (Noise Decay and Snappy).
    pub decay: f32,
    /// The sample rate, for retuning.
    pub sample_rate: f32,
}

impl NoiseCtl {
    /// All at rest.
    pub const ZERO: Self = Self {
        cutoff: [1_000.0; BLOCK],
        gain: [0.0; BLOCK],
        q: 0.707,
        high: false,
        decay: 0.0,
        sample_rate: 48_000.0,
    };
}

/// One hit's noise.
#[derive(Clone, Copy, Debug)]
pub struct NoiseHit {
    noise: Noise,
    filter: Svf,
    /// The envelope, from 1.
    amp: f32,
    /// The cutoff and Q the filter was last set to.
    cutoff: f32,
    q: f32,
    /// Bursts still to strike after this one.
    bursts: u32,
    /// Samples to the next burst.
    next: u32,
    spacing: u32,
    /// A burst's per-sample fall.
    burst_step: f32,
}

impl NoiseHit {
    /// Silent: a slot at rest.
    pub const IDLE: Self = Self {
        noise: Noise::new(1),
        filter: Svf::REST,
        amp: 0.0,
        cutoff: f32::NAN,
        q: f32::NAN,
        bursts: 0,
        next: 0,
        spacing: 0,
        burst_step: 0.0,
    };

    /// A hit's noise from `seed`, its envelope at 1, in `bursts`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn strike(seed: u32, bursts: Bursts) -> Self {
        Self {
            noise: Noise::new(seed),
            amp: 1.0,
            bursts: bursts.count - 1,
            next: bursts.spacing,
            spacing: bursts.spacing,
            burst_step: 10f32.powf(-BURST_FALL_DB / 20.0 / bursts.spacing as f32),
            ..Self::IDLE
        }
    }

    /// Its envelope now, from 1 at the strike.
    #[must_use]
    pub fn envelope(&self) -> f32 {
        self.amp
    }

    /// Whether it still sounds.
    #[must_use]
    pub fn alive(&self) -> bool {
        self.amp > SILENT || self.bursts > 0
    }

    /// Sample `i` of the block, the hit's pitch moving the cutoff and its
    /// envelope falling by `decay`.
    #[inline]
    pub fn tick(&mut self, ctl: &NoiseCtl, i: usize, pitch: f32, decay: f32) -> f32 {
        if self.bursts > 0 {
            if self.next == 0 {
                self.amp = 1.0;
                self.bursts -= 1;
                self.next = self.spacing;
            }
        } else if self.amp <= SILENT {
            return 0.0;
        }
        // A pitched hit may carry it far (ADR 0004): it stays below Nyquist.
        let cutoff = (ctl.cutoff[i] * pitch).min(0.45 * ctl.sample_rate);
        if cutoff.to_bits() != self.cutoff.to_bits() || ctl.q.to_bits() != self.q.to_bits() {
            self.cutoff = cutoff;
            self.q = ctl.q;
            self.filter.set(cutoff, ctl.q, ctl.sample_rate);
        }
        let y = self.filter.tick(self.noise.tick());
        // The band-pass is unity at its centre and narrows with Q: √Q
        // keeps its level roughly where the resonance leaves it.
        let y = if ctl.high {
            y.high
        } else {
            y.band * ctl.q.sqrt()
        };
        let out = y * self.amp * ctl.gain[i];
        if self.bursts > 0 {
            self.amp *= self.burst_step;
            self.next -= 1;
        } else {
            self.amp *= decay;
        }
        out
    }
}
