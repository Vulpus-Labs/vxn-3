//! A voice and its slots (ADR 0001 §2). Two hits sound at once; a third
//! fades the older over 2 ms while it starts in a spare slot, so a voice
//! has three slots and never more than two at full level.
//!
//! Each voice has one modelled DAC (ADR 0001 §5): its slots' layers are
//! summed layer by layer and held at the voice's clock, each layer
//! through the hold or past it (delayed the same) as its Degrade switch
//! says.
//!
//! The layers are silent stubs until E002: a slot "sounds" for its
//! voice's longest layer decay, rendering zeros.

use vxn3_dsp::{Hold, Smoothed, StepTable};
use vxn3_params::{Param, Voice, VoiceParam};

/// Slots per voice: two sounding, one for the hit that steals.
pub const SLOTS: usize = 3;

/// How long a stolen slot takes to fade out.
const FADE_MS: f32 = 2.0;

/// How fast level and pan glide.
const SMOOTH_MS: f32 = 5.0;

/// The layers: body, noise, PCM.
pub const LAYERS: usize = 3;

/// The layers' Degrade switches, in layer order.
const DEGRADE: [VoiceParam; LAYERS] = [
    VoiceParam::BodyDegrade,
    VoiceParam::NoiseDegrade,
    VoiceParam::PcmDegrade,
];

/// Where a slot is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotState {
    /// Free.
    Idle,
    /// Playing a hit.
    Sounding,
    /// Playing a stolen hit out, fading to silence.
    Fading,
}

/// What a test or the editor may see of a slot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlotView {
    /// Where it is in its life.
    pub state: SlotState,
    /// Which of the voice's hits it plays, counting from 1; 0 if none yet.
    pub hit: u32,
    /// The hit's velocity, `0..=1`.
    pub velocity: f32,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    state: SlotState,
    hit: u32,
    velocity: f32,
    /// Samples left before the stub's layers are done.
    remaining: u32,
    /// The fade's gain, 1 until stolen.
    fade: f32,
}

impl Slot {
    const IDLE: Self = Self {
        state: SlotState::Idle,
        hit: 0,
        velocity: 0.0,
        remaining: 0,
        fade: 1.0,
    };

    /// Add this slot's layers for `n` samples to `layers`.
    fn render(&mut self, layers: &mut [[f32; crate::BLOCK]; LAYERS], n: usize, fade_step: f32) {
        for i in 0..n {
            if self.state == SlotState::Idle {
                return;
            }
            // The stub's layers: silence.
            for layer in layers.iter_mut() {
                layer[i] += 0.0 * self.fade;
            }
            if self.state == SlotState::Fading {
                self.fade -= fade_step;
                if self.fade <= 0.0 {
                    *self = Self {
                        hit: self.hit,
                        ..Self::IDLE
                    };
                    continue;
                }
            }
            self.remaining = self.remaining.saturating_sub(1);
            if self.remaining == 0 {
                *self = Self {
                    hit: self.hit,
                    ..Self::IDLE
                };
            }
        }
    }
}

/// One voice: its slots, its DAC, level and pan.
#[derive(Clone, Copy, Debug)]
pub struct VoiceState {
    voice: Voice,
    slots: [Slot; SLOTS],
    hits: u32,
    hold: Hold<LAYERS>,
    /// Each layer's hold bypassed (its Degrade off).
    bypass: [bool; LAYERS],
    /// Samples still to run through the hold after the last slot ends.
    tail: usize,
    level: Smoothed,
    pan: Smoothed,
    /// Equal-power pan gains while the pan is settled.
    pan_gains: (f32, f32),
    fade_step: f32,
    sample_rate: f32,
}

impl VoiceState {
    /// `voice` at rest, its level and pan from `values`.
    pub fn new(voice: Voice, values: &[f32], sample_rate: f32) -> Self {
        let level = level_gain(values[at(voice, VoiceParam::Level)]);
        let pan = values[at(voice, VoiceParam::Pan)];
        Self {
            voice,
            slots: [Slot::IDLE; SLOTS],
            hits: 0,
            hold: Hold::new(values[at(voice, VoiceParam::Clock)], sample_rate),
            bypass: DEGRADE.map(|p| values[at(voice, p)] < 0.5),
            tail: 0,
            level: Smoothed::new(level, SMOOTH_MS, sample_rate),
            pan: Smoothed::new(pan, SMOOTH_MS, sample_rate),
            pan_gains: pan_gains(pan),
            fade_step: 1.0 / (FADE_MS * 0.001 * sample_rate).max(1.0),
            sample_rate,
        }
    }

    /// A parameter of this voice's changed.
    pub fn set(&mut self, param: VoiceParam, value: f32) {
        match param {
            VoiceParam::Level => self.level.set(level_gain(value)),
            VoiceParam::Pan => self.pan.set(value),
            VoiceParam::Clock => self.hold.set_clock(value, self.sample_rate),
            p => {
                if let Some(l) = DEGRADE.iter().position(|&d| d == p) {
                    self.bypass[l] = value < 0.5;
                }
            }
        }
    }

    /// Play a hit at `velocity`, reading the voice's parameters from
    /// `values`.
    pub fn hit(&mut self, velocity: f32, values: &[f32]) {
        let sounding = self
            .slots
            .iter()
            .filter(|s| s.state == SlotState::Sounding)
            .count();
        if sounding >= 2
            && let Some(oldest) = self
                .slots
                .iter_mut()
                .filter(|s| s.state == SlotState::Sounding)
                .min_by_key(|s| s.hit)
        {
            oldest.state = SlotState::Fading;
        }
        // An idle slot; else (hits under 2 ms apart) the fade nearest done.
        let slot = match self.slots.iter().position(|s| s.state == SlotState::Idle) {
            Some(i) => i,
            None => self
                .slots
                .iter()
                .enumerate()
                .filter(|(_, s)| s.state == SlotState::Fading)
                .min_by(|a, b| a.1.fade.total_cmp(&b.1.fade))
                .map_or(0, |(i, _)| i),
        };
        self.hits = self.hits.wrapping_add(1);
        self.slots[slot] = Slot {
            state: SlotState::Sounding,
            hit: self.hits,
            velocity,
            remaining: self.stub_length(values),
            fade: 1.0,
        };
    }

    /// The stub's length: the longest layer decay.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn stub_length(&self, values: &[f32]) -> u32 {
        let ms = [
            VoiceParam::BodyDecay,
            VoiceParam::NoiseDecay,
            VoiceParam::PcmDecay,
        ]
        .into_iter()
        .map(|p| values[at(self.voice, p)])
        .fold(0.0, f32::max);
        ((ms * 0.001 * self.sample_rate) as u32).max(1)
    }

    /// Whether any slot is playing.
    pub fn active(&self) -> bool {
        self.slots.iter().any(|s| s.state != SlotState::Idle)
    }

    /// Add this voice's `n` samples to `left` and `right`, using `layers`
    /// for its layers' sums and `table` for the hold's steps. A voice at
    /// rest, its hold flushed, costs nothing; its level and pan jump to
    /// their targets.
    pub fn render(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        layers: &mut [[f32; crate::BLOCK]; LAYERS],
        table: &StepTable,
    ) {
        let n = left.len();
        if self.active() {
            self.tail = Hold::<LAYERS>::LATENCY + n;
        } else if self.tail == 0 {
            self.level.snap(self.level.target());
            self.pan.snap(self.pan.target());
            self.pan_gains = pan_gains(self.pan.target());
            return;
        }
        for layer in layers.iter_mut() {
            layer[..n].fill(0.0);
        }
        for slot in &mut self.slots {
            slot.render(layers, n, self.fade_step);
        }
        for (i, (l, r)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let held = self.hold.tick(
                table,
                [layers[0][i], layers[1][i], layers[2][i]],
                self.bypass,
            );
            let s = held[0] + held[1] + held[2];
            let g = self.level.tick();
            if !self.pan.settled() {
                self.pan_gains = pan_gains(self.pan.tick());
            }
            let x = s * g;
            *l += x * self.pan_gains.0;
            *r += x * self.pan_gains.1;
        }
        if !self.active() {
            self.tail = self.tail.saturating_sub(n);
            if self.tail == 0 {
                self.hold.reset();
            }
        }
    }

    /// Silence every slot at once.
    pub fn reset(&mut self) {
        self.slots = [Slot::IDLE; SLOTS];
        self.hold.reset();
        self.tail = 0;
        self.level.snap(self.level.target());
        self.pan.snap(self.pan.target());
        self.pan_gains = pan_gains(self.pan.target());
    }

    /// Its slots, for tests and the editor.
    pub fn slots(&self) -> [SlotView; SLOTS] {
        self.slots.map(|s| SlotView {
            state: s.state,
            hit: s.hit,
            velocity: s.velocity,
        })
    }
}

/// Where a voice's parameter sits in the values.
fn at(voice: Voice, param: VoiceParam) -> usize {
    Param::Voice(voice, param).index().0 as usize
}

/// A level in dB as a gain; the range's floor, -60 dB, is off.
#[must_use]
pub fn level_gain(db: f32) -> f32 {
    if db <= -60.0 {
        0.0
    } else {
        10f32.powf(db / 20.0)
    }
}

/// Equal-power gains for a pan in `-1..=1`.
fn pan_gains(pan: f32) -> (f32, f32) {
    let (r, l) = ((pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4).sin_cos();
    (l, r)
}
