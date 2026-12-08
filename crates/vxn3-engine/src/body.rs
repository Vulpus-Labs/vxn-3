//! The body layer (ADR 0001 §3).
//!
//! - The kick's: a sine or triangle whose pitch falls exponentially, in
//!   semitones, from `bend` above the voice's pitch to it, under an
//!   exponential decay.
//! - The bridged-T voices' (snare, rim, toms, claves): two struck modal
//!   resonators, the second at Body Detune times the first, bent by the
//!   same pitch envelope.
//!
//! - The metal voices' (hats, crash, ride, cowbell): the 808's square
//!   oscillators summed into a band-pass, one bank per voice shared by
//!   its hits (as the 808's six squares were shared), each hit applying
//!   its own envelope.

use crate::BLOCK;
use vxn3_dsp::{MAX_SQUARES, Triangle};
use vxn3_params::Voice;
use vxn3_params::def::{Body as Model, VOICES};

/// The level a body's envelope ends at: −100 dB.
const SILENT: f32 = 1e-5;

/// A voice's own pitch, before Tune and Body Tune, in hertz: the 808's
/// and 909's neighbourhoods.
#[must_use]
pub fn pitch(voice: Voice) -> f32 {
    match voice {
        Voice::Kick => 50.0,
        Voice::Snare => 180.0,
        Voice::Rim => 1_700.0,
        Voice::LowTom => 90.0,
        Voice::MidTom => 130.0,
        Voice::HighTom => 185.0,
        Voice::Claves => 2_500.0,
        _ => 200.0,
    }
}

/// The second resonator's level against the first's.
const SECOND: f32 = 0.7;

/// The 808's six metal oscillators, in hertz.
const CYMBAL: [f32; MAX_SQUARES] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];

/// A metal voice's oscillators and band: `count` of `freqs`, through a
/// band-pass at `band` hertz and `q`, scaled by `gain`. Tune moves the
/// oscillators and the band together.
#[derive(Clone, Copy, Debug)]
pub struct Metal {
    /// The oscillators' frequencies at Tune 0.
    pub freqs: [f32; MAX_SQUARES],
    /// How many sound.
    pub count: usize,
    /// The band-pass's centre at Tune 0.
    pub band: f32,
    /// Its resonance.
    pub q: f32,
    /// Its output's scale.
    pub gain: f32,
}

/// The metal voices' banks (first picks; tuned by ear in 0028).
#[must_use]
pub fn metal(voice: Voice) -> Option<Metal> {
    let cymbal = |band, q, gain| Metal {
        freqs: CYMBAL,
        count: 6,
        band,
        q,
        gain,
    };
    match voice {
        Voice::ClosedHat | Voice::OpenHat => Some(cymbal(8_000.0, 1.0, 0.6)),
        Voice::Crash => Some(cymbal(5_500.0, 0.8, 0.45)),
        Voice::Ride => Some(cymbal(3_800.0, 2.0, 0.7)),
        Voice::Cowbell => Some(Metal {
            freqs: [540.0, 800.0, 0.0, 0.0, 0.0, 0.0],
            count: 2,
            band: 800.0,
            q: 1.5,
            gain: 0.5,
        }),
        _ => None,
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
    /// The second resonator's ratio to the first.
    pub detune: [f32; BLOCK],
    /// The voice's metal bank through its band, for metal hits.
    pub metal: [f32; BLOCK],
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
        detune: [1.0; BLOCK],
        metal: [0.0; BLOCK],
        decay: 0.0,
        fall: 0.0,
    };
}

/// A hit's own offsets (0030's Variation): its pitch and its decay's
/// per-sample multiplier this block. At Variation 0 the pitch is exactly
/// 1 and the decay the voice's own.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    /// Multiplies the voice's pitch.
    pub pitch: f32,
    /// The amplitude envelope's per-sample multiplier.
    pub decay: f32,
    /// A bridged-T body's second resonator's per-sample multiplier:
    /// `decay`, but faster on a pitched hit, so the note is the tail
    /// (ADR 0004 §2).
    pub second: f32,
}

/// How many times faster a pitched hit's second resonator decays than
/// its first (ADR 0004 §2): the user (2026-12-08) heard it swamp the
/// note at the same decay.
pub const PITCHED_SECOND_DECAY: i32 = 4;

/// One hit's body.
#[derive(Clone, Copy, Debug)]
pub enum Body {
    /// No body model yet: silent.
    None,
    /// The kick's swept oscillator.
    Kick(Kick),
    /// The bridged-T voices' resonators.
    BridgedT(BridgedT),
    /// A metal voice's hit: an envelope over its bank.
    Metal {
        /// The amplitude envelope, from 1.
        amp: f32,
    },
}

impl Body {
    /// The body `voice` plays, struck.
    #[must_use]
    pub fn strike(voice: Voice) -> Self {
        match VOICES[voice.position()].body {
            Model::Kick => Self::Kick(Kick::new()),
            Model::BridgedT => Self::BridgedT(BridgedT::new()),
            Model::Metal => Self::Metal { amp: 1.0 },
            Model::None => Self::None,
        }
    }

    /// Its amplitude envelope now, from 1 at the strike.
    #[must_use]
    pub fn envelope(&self) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Kick(k) => k.amp,
            Self::BridgedT(b) => b.amp,
            Self::Metal { amp } => *amp,
        }
    }

    /// Whether it still sounds.
    #[must_use]
    pub fn alive(&self) -> bool {
        match self {
            Self::None => false,
            Self::Kick(k) => k.amp > SILENT,
            Self::BridgedT(b) => b.amp > SILENT,
            Self::Metal { amp } => *amp > SILENT,
        }
    }

    /// Sample `i` of the block. A metal hit shares its voice's bank, so
    /// it takes the strike's decay but not its pitch.
    #[inline]
    pub fn tick(&mut self, ctl: &BodyCtl, i: usize, strike: Strike) -> f32 {
        match self {
            Self::None => 0.0,
            Self::Kick(k) => k.tick(ctl, i, strike),
            Self::BridgedT(b) => b.tick(ctl, i, strike),
            Self::Metal { amp } => {
                let out = ctl.metal[i] * *amp * ctl.gain[i];
                *amp *= strike.decay;
                out
            }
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
    fn tick(&mut self, ctl: &BodyCtl, i: usize, strike: Strike) -> f32 {
        let dt =
            (ctl.dt[i] * strike.pitch * (ctl.bend[i] * self.env * (1.0 / 12.0)).exp2()).min(0.45);
        // The sine shares the triangle's phase, a sample behind as the
        // triangle's corrected output is.
        let sine = -(std::f32::consts::TAU * self.tri.phase()).cos();
        let tri = self.tri.tick(dt);
        let y = sine + (tri - sine) * ctl.wave[i];
        let out = y * self.amp * ctl.gain[i];
        self.amp *= strike.decay;
        self.env *= ctl.fall;
        out
    }
}

/// Two struck modal resonators: complex one-poles, each an exact decaying
/// sinusoid. Struck by a unit impulse, each starts at 0 as a sine does,
/// so the hit doesn't click; retuned, each keeps its state, so a bend
/// doesn't either.
#[derive(Clone, Copy, Debug)]
pub struct BridgedT {
    /// The resonators' states, real and imaginary.
    re: [f32; 2],
    im: [f32; 2],
    /// The envelope the resonators decay by, tracked to end the hit.
    amp: f32,
    /// The pitch envelope, from 1 towards 0.
    env: f32,
    /// The last rotation, so a steady pitch costs no `sin_cos`.
    omega: [f32; 2],
    rot: [(f32, f32); 2],
}

impl BridgedT {
    fn new() -> Self {
        Self {
            re: [1.0, 1.0],
            im: [0.0, 0.0],
            amp: 1.0,
            env: 1.0,
            omega: [f32::NAN; 2],
            rot: [(0.0, 0.0); 2],
        }
    }

    #[inline]
    fn tick(&mut self, ctl: &BodyCtl, i: usize, strike: Strike) -> f32 {
        let bend = (ctl.bend[i] * self.env * (1.0 / 12.0)).exp2();
        let dt = (ctl.dt[i] * strike.pitch * bend).min(0.45);
        let ratios = [1.0, ctl.detune[i]];
        let weights = [1.0, SECOND];
        let decays = [strike.decay, strike.second];
        let mut out = 0.0;
        for (k, ((ratio, weight), r)) in ratios.into_iter().zip(weights).zip(decays).enumerate() {
            let omega = std::f32::consts::TAU * (dt * ratio).min(0.45);
            if omega.to_bits() != self.omega[k].to_bits() {
                self.omega[k] = omega;
                let (s, c) = omega.sin_cos();
                self.rot[k] = (c, s);
            }
            let (c, s) = self.rot[k];
            let (re, im) = (self.re[k], self.im[k]);
            self.re[k] = r * (re * c - im * s);
            self.im[k] = r * (re * s + im * c);
            out += weight * im;
        }
        self.amp *= strike.decay;
        self.env *= ctl.fall;
        out * ctl.gain[i] / (1.0 + SECOND)
    }
}
