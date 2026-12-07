//! The body layer (ADR 0001 §3). The kick's for now: a sine or triangle
//! whose pitch falls exponentially, in semitones, from `bend` above the
//! voice's pitch to it, under an exponential decay. The others' bodies
//! (bridged-T, metal) come with 0006 and 0007.

use crate::BLOCK;
use vxn3_dsp::Triangle;
use vxn3_params::Voice;

/// The level a body's envelope ends at: −100 dB.
const SILENT: f32 = 1e-5;

/// A voice's own pitch, before Tune and Body Tune, in hertz.
#[must_use]
pub fn pitch(voice: Voice) -> f32 {
    match voice {
        Voice::Kick => 50.0,
        _ => 200.0,
    }
}

/// A decay time (to −60 dB) as a per-sample multiplier.
#[must_use]
pub fn decay_step(ms: f32, sample_rate: f32) -> f32 {
    // ln(10⁻³) = −6.9078
    (-6.907_755 / (ms.max(0.1) * 0.001 * sample_rate)).exp()
}

/// A time constant as a per-sample multiplier.
#[must_use]
pub fn time_step(ms: f32, sample_rate: f32) -> f32 {
    (-1.0 / (ms.max(0.1) * 0.001 * sample_rate)).exp()
}

/// The body's controls for one block, from the voice's smoothed
/// parameters: per sample where they glide, per block where they don't
/// need to.
#[derive(Clone, Copy, Debug)]
pub struct BodyCtl {
    /// The pitch the bend falls to, in cycles per sample.
    pub dt: [f32; BLOCK],
    /// The pitch envelope's depth, in semitones.
    pub bend: [f32; BLOCK],
    /// Sine (0) to triangle (1).
    pub wave: [f32; BLOCK],
    /// Body Level as a gain.
    pub gain: [f32; BLOCK],
    /// The amplitude envelope's per-sample multiplier.
    pub decay: f32,
    /// The pitch envelope's per-sample multiplier.
    pub fall: f32,
}

impl BodyCtl {
    /// All at rest.
    pub const ZERO: Self = Self {
        dt: [0.0; BLOCK],
        bend: [0.0; BLOCK],
        wave: [0.0; BLOCK],
        gain: [0.0; BLOCK],
        decay: 0.0,
        fall: 0.0,
    };
}

/// One hit's body.
#[derive(Clone, Copy, Debug)]
pub enum Body {
    /// No body model yet: silent.
    None,
    /// The kick's swept oscillator.
    Kick(Kick),
}

impl Body {
    /// The body `voice` plays, struck.
    #[must_use]
    pub fn strike(voice: Voice) -> Self {
        match voice {
            Voice::Kick => Self::Kick(Kick::new()),
            _ => Self::None,
        }
    }

    /// Whether it still sounds.
    #[must_use]
    pub fn alive(&self) -> bool {
        match self {
            Self::None => false,
            Self::Kick(k) => k.amp > SILENT,
        }
    }

    /// Sample `i` of the block.
    #[inline]
    pub fn tick(&mut self, ctl: &BodyCtl, i: usize) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Kick(k) => k.tick(ctl, i),
        }
    }
}

/// The kick's body: one oscillator, a pitch envelope and a decay.
#[derive(Clone, Copy, Debug)]
pub struct Kick {
    tri: Triangle,
    /// The amplitude envelope, from 1.
    amp: f32,
    /// The pitch envelope, from 1 (all of `bend`) towards 0.
    env: f32,
}

impl Kick {
    fn new() -> Self {
        Self {
            tri: Triangle::new(),
            amp: 1.0,
            env: 1.0,
        }
    }

    #[inline]
    fn tick(&mut self, ctl: &BodyCtl, i: usize) -> f32 {
        let dt = (ctl.dt[i] * (ctl.bend[i] * self.env * (1.0 / 12.0)).exp2()).min(0.45);
        // The sine shares the triangle's phase, a sample behind as the
        // triangle's corrected output is.
        let sine = -(std::f32::consts::TAU * self.tri.phase()).cos();
        let tri = self.tri.tick(dt);
        let y = sine + (tri - sine) * ctl.wave[i];
        let out = y * self.amp * ctl.gain[i];
        self.amp *= ctl.decay;
        self.env *= ctl.fall;
        out
    }
}
