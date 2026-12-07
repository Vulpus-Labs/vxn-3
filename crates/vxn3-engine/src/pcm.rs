//! The PCM layer (ADR 0001 §3): a ROM hit read at a rate set by Tune and
//! PCM Tune, under PCM Decay's envelope. The hit's velocity layer comes
//! from Velocity → PCM, crossfading the two nearest; its variant from
//! Variation.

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
}

impl PcmCtl {
    /// All at rest.
    pub const ZERO: Self = Self {
        rate: [1.0; BLOCK],
        gain: [0.0; BLOCK],
        decay: 0.0,
    };
}

/// Velocity → PCM's choice at `velocity` and `amount` (both `0..=1`):
/// the lower of the two layers to read and how much of the upper. At
/// amount 0 the middle layer alone.
#[must_use]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn velocity_layers(velocity: f32, amount: f32) -> (usize, f32) {
    let top = (VELOCITY_LAYERS - 1) as f32;
    let pos = (0.5 * top + amount * (velocity - 0.5) * top).clamp(0.0, top);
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
        let y = if self.mix == 0.0 {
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
        };
        let out = y * self.amp * ctl.gain[i];
        self.amp *= decay;
        self.frac += rate;
        let whole = self.frac.floor();
        self.index += whole as usize;
        self.frac -= whole;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velocity_layers_cover_the_range() {
        assert_eq!(velocity_layers(0.0, 0.0), (1, 0.0));
        assert_eq!(velocity_layers(1.0, 0.0), (1, 0.0));
        assert_eq!(velocity_layers(0.0, 1.0), (0, 0.0));
        assert_eq!(velocity_layers(0.5, 1.0), (1, 0.0));
        assert_eq!(velocity_layers(1.0, 1.0), (1, 1.0));
        assert_eq!(velocity_layers(0.25, 1.0), (0, 0.5));
    }
}
