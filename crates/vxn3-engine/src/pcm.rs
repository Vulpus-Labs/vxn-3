//! The PCM layer (ADR 0001 §3): a ROM hit read at a rate set by Tune and
//! PCM Tune, under PCM Decay's envelope. The hit's velocity layer comes
//! from Velocity → PCM, crossfading the two nearest; its variant from
//! Variation.
//!
//! At Pitch: Resample, through the DAC, it's read as a fixed-clock
//! sampler read its memory (0034): the hit stored at the DAC's clock and
//! read a whole stored sample per tick, the read stepping by the pitch,
//! so pitched up it drops samples and pitched down it repeats them,
//! with nothing between to smooth the steps. At Tune 0 that's every
//! stored sample once: the hit as at Pitch: Clock.

use crate::BLOCK;
use crate::rom::{HITS, Rom, VARIANTS, VELOCITY_LAYERS};
use vxn3_dsp::Resampler;

/// The level PCM Decay's envelope ends at: −100 dB.
const SILENT: f32 = 1e-5;

/// The PCM layer's controls for one block.
#[derive(Clone, Copy, Debug)]
pub struct PcmCtl {
    /// ROM samples per output sample, before a hit's own pitch.
    pub rate: [f32; BLOCK],
    /// PCM Level as a gain.
    pub gain: [f32; BLOCK],
    /// PCM Decay's per-sample multiplier.
    pub decay: f32,
    /// Read as a sampler, when set.
    pub sampler: Option<Sampler>,
    /// Which samples the DAC's clock ticks in, for a sampler.
    pub edges: [bool; BLOCK],
}

/// A sampler's reading: the DAC's clock against the ROM.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sampler {
    /// ROM samples per stored sample: the ROM's rate over the clock's.
    pub per_tick: f32,
    /// ROM samples per host sample at the hit's own pitch: what
    /// [`PcmCtl::rate`] holds at Tune 0.
    pub base: f32,
}

impl PcmCtl {
    /// All at rest.
    pub const ZERO: Self = Self {
        rate: [1.0; BLOCK],
        gain: [0.0; BLOCK],
        decay: 0.0,
        sampler: None,
        edges: [false; BLOCK],
    };
}

/// The velocity layers for a hit at `velocity`, Velocity → PCM `amount`
/// and Sensitivity `sens` (all `0..=1`): the lower of the two layers to
/// read and how much of the upper. A softer hit's strike is softer, a
/// whole layer down at velocity 0; the kit's Velocity → PCM spreads
/// velocity over the layers about the middle; Sensitivity scales both
/// (ADR 0001 §8). At Sensitivity 0 the middle layer alone, whatever the
/// velocity.
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn velocity_layers(velocity: f32, amount: f32, sens: f32) -> (usize, f32) {
    let top = (VELOCITY_LAYERS - 1) as f32;
    let spread = amount * (velocity - 0.5) * top - 0.5 * top * (1.0 - velocity);
    let pos = (0.5 * top + sens * spread).clamp(0.0, top);
    let lower = (pos.floor() as usize).min(VELOCITY_LAYERS - 2);
    (lower, pos - lower as f32)
}

/// One hit's PCM sound.
#[derive(Clone, Copy, Debug)]
pub struct PcmHit {
    /// The lower and upper velocity layers' samples, padded.
    lower: &'static [f32],
    upper: &'static [f32],
    /// How much of the upper.
    mix: f32,
    /// Where the sound ends.
    end: usize,
    /// Where it's being read.
    index: usize,
    frac: f32,
    /// PCM Decay's envelope.
    amp: f32,
    /// A sampler's read, in stored samples, and the value it last read.
    stored: f32,
    held: f32,
}

impl PcmHit {
    /// Silent.
    pub const IDLE: Self = Self {
        lower: &[],
        upper: &[],
        mix: 0.0,
        end: 0,
        index: 0,
        frac: 0.0,
        amp: 0.0,
        stored: 0.0,
        held: 0.0,
    };

    /// `rom`'s hit at PCM Hit position `hit`, variant `variant`, its
    /// velocity layers as [`velocity_layers`] chose.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn strike(rom: &'static Rom, hit: f32, (lower, mix): (usize, f32), variant: usize) -> Self {
        let hit = (hit.round().max(0.0) as usize).min(HITS - 1);
        let variant = variant % VARIANTS;
        let a = rom.sound(hit, lower, variant);
        let b = rom.sound(hit, lower + 1, variant);
        Self {
            lower: a.samples,
            upper: b.samples,
            mix,
            // The layers' lengths differ: play to the longer, the shorter
            // reading its padding's zeros and then past it, clamped.
            end: Resampler::PAD + if mix > 0.0 { a.len.max(b.len) } else { a.len },
            index: Resampler::PAD,
            frac: 0.0,
            amp: 1.0,
            stored: 0.0,
            held: 0.0,
        }
    }

    /// PCM Decay's envelope now, from 1 at the strike: the sound's own
    /// decay is in the ROM, quantised at full scale as a ROM machine's.
    #[must_use]
    pub fn envelope(&self) -> f32 {
        if self.alive() { self.amp } else { 0.0 }
    }

    /// Whether it still sounds.
    #[must_use]
    pub fn alive(&self) -> bool {
        self.amp > SILENT && self.index < self.end
    }

    /// Sample `i` of the block, the hit's pitch scaling the rate and its
    /// envelope falling by `decay`.
    #[inline]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn tick(
        &mut self,
        ctl: &PcmCtl,
        reader: &Resampler,
        i: usize,
        pitch: f32,
        decay: f32,
    ) -> f32 {
        if !self.alive() {
            return 0.0;
        }
        let rate = ctl.rate[i] * pitch;
        if let Some(sampler) = ctl.sampler {
            return self.sample(ctl, sampler, reader, i, rate, decay);
        }
        let y = self.read(reader, rate);
        let out = y * self.amp * ctl.gain[i];
        self.amp *= decay;
        self.frac += rate;
        let whole = self.frac.floor();
        self.index += whole as usize;
        self.frac -= whole;
        // Where a sampler would be, if Pitch moves to Resample.
        self.stored = -1.0;
        out
    }

    /// A sampler's sample `i`: on a tick, the next stored sample read
    /// and held, the read moving on by the pitch.
    #[inline]
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    fn sample(
        &mut self,
        ctl: &PcmCtl,
        sampler: Sampler,
        reader: &Resampler,
        i: usize,
        rate: f32,
        decay: f32,
    ) -> f32 {
        if ctl.edges[i] {
            if self.stored < 0.0 {
                // From a continuous read: the stored sample it's at.
                let at = (self.index - Resampler::PAD) as f32 + self.frac;
                self.stored = (at / sampler.per_tick).round();
            }
            // The stored sample's place in the ROM: a whole number of
            // stored samples, read from the ROM's band as the sampler
            // recorded it, unfiltered by the pitch.
            let at = self.stored.floor() * sampler.per_tick;
            let whole = at.floor();
            self.index = Resampler::PAD + whole as usize;
            self.frac = at - whole;
            self.held = if self.alive() {
                self.read(reader, 1.0)
            } else {
                0.0
            };
            self.stored += rate / sampler.base;
        }
        let out = self.held * self.amp * ctl.gain[i];
        self.amp *= decay;
        out
    }

    /// The ROM at the read, its kernel stretched for `rate`.
    #[inline]
    fn read(&self, reader: &Resampler, rate: f32) -> f32 {
        if self.mix == 0.0 {
            reader.read(self.lower, self.index, self.frac, rate)
        } else {
            // A shorter layer is read as silence past its end.
            let (a, b) = (self.lower, self.upper);
            let fits = |s: &[f32]| self.index + Resampler::PAD < s.len();
            match (fits(a), fits(b)) {
                (true, true) => reader.read_mixed(a, b, self.mix, self.index, self.frac, rate),
                (true, false) => reader.read(a, self.index, self.frac, rate) * (1.0 - self.mix),
                (false, true) => reader.read(b, self.index, self.frac, rate) * self.mix,
                (false, false) => 0.0,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sampler's first `n` ticks of the snare's middle layer at
    /// pitch `ratio`, a tick every sample.
    fn sampled(ratio: f32, n: usize) -> Vec<f32> {
        let rom = Rom::get();
        let mut hit = PcmHit::strike(rom, 1.0, (1, 0.0), 0);
        let ctl = PcmCtl {
            rate: [ratio; BLOCK],
            gain: [1.0; BLOCK],
            decay: 1.0,
            sampler: Some(Sampler {
                per_tick: 48_000.0 / 26_040.0,
                base: 1.0,
            }),
            edges: [true; BLOCK],
        };
        (0..n)
            .map(|i| hit.tick(&ctl, &rom.reader, i % BLOCK, 1.0, 1.0))
            .collect()
    }

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn a_sampler_drops_stored_samples_up_and_repeats_them_down() {
        let rom = Rom::get();
        let sound = rom.sound(1, 1, 0).samples;
        let stored = |j: usize| {
            let at = j as f32 * (48_000.0 / 26_040.0);
            let whole = at.floor();
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            rom.reader
                .read(sound, Resampler::PAD + whole as usize, at - whole, 1.0)
        };
        let unison = sampled(1.0, 200);
        let up = sampled(2.0, 100);
        let down = sampled(0.5, 200);
        for k in 0..100 {
            assert_eq!(unison[k].to_bits(), stored(k).to_bits(), "unison {k}");
            assert_eq!(up[k].to_bits(), stored(2 * k).to_bits(), "up {k}");
            assert_eq!(down[2 * k].to_bits(), stored(k).to_bits(), "down {k}");
            assert_eq!(down[2 * k + 1].to_bits(), stored(k).to_bits(), "down {k}");
        }
    }

    #[test]
    fn velocity_layers_cover_the_range() {
        // Sensitivity 0: the middle layer, whatever the velocity.
        assert_eq!(velocity_layers(0.0, 0.0, 0.0), (1, 0.0));
        assert_eq!(velocity_layers(0.0, 1.0, 0.0), (1, 0.0));
        // Full velocity plays as set without the kit's spread…
        assert_eq!(velocity_layers(1.0, 0.0, 1.0), (1, 0.0));
        // …a softer hit a softer strike, a layer down at velocity 0…
        assert_eq!(velocity_layers(0.0, 0.0, 1.0), (0, 0.0));
        assert_eq!(velocity_layers(0.5, 0.0, 0.5), (0, 0.75));
        // …and with it, the soft layer to the hard.
        assert_eq!(velocity_layers(0.0, 1.0, 1.0), (0, 0.0));
        assert_eq!(velocity_layers(0.5, 1.0, 1.0), (0, 0.5));
        assert_eq!(velocity_layers(1.0, 1.0, 1.0), (1, 1.0));
    }
}
