//! A voice and its slots (ADR 0001 §2). Two hits sound at once; a third
//! fades the older over 2 ms while it starts in a spare slot, so a voice
//! has three slots and never more than two at full level.
//!
//! Each voice has one modelled DAC (ADR 0001 §5): its slots' layers are
//! summed layer by layer and held at the voice's clock, each layer
//! through the hold or past it (delayed the same) as its Degrade switch
//! says.
//!
//! Each slot plays a hit's three layers: its body (0005–0007), its noise
//! (0008, 0009) and its PCM sound (0010). A hit ends when all three
//! have.
//!
//! A pitched hit (ADR 0004) lands its body on a MIDI note: one ratio on
//! the whole hit, as Variation's jitter is, and the DAC's clock with it
//! at Pitch: Clock. It fades the voice's sounding hits, and may glide
//! from the note the last one was heading to.

use crate::body::{self, Body, BodyCtl, Strike};
use crate::chain::Chain;
use crate::dac;
use crate::noise::{self, Bursts, NoiseCtl, NoiseHit};
use crate::pcm::{self, PcmCtl, PcmHit};
use crate::rom::{ROM_RATE, Rom, VARIANTS};
use vxn3_dsp::{
    Hold, MAX_SQUARES, OnePole, Quantiser, Reconstruction, Smoothed, SquareBank, StepTable, Svf,
};
use vxn3_params::def::{self, Character};
use vxn3_params::{Param, Voice, VoiceParam};

/// Slots per voice: two sounding, one for the hit that steals.
pub const SLOTS: usize = 3;

/// How long a stolen slot takes to fade out.
const FADE_MS: f32 = 2.0;

/// A choke's fade (ADR 0001 §8), and a pitched hit's of the voice's
/// sounding hits (ADR 0004 §3).
const CHOKE_MS: f32 = 3.0;

/// How far a note may move a voice's body from its own pitch, in
/// semitones: Tune's range (ADR 0004 §2).
const NOTE_REACH: f32 = 24.0;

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
/// Variation's jitter at 100 % (ADR 0001 §8; 0030's starting point, to
/// be settled by ear): tune in cents, decay and clock as fractions.
const JITTER_CENTS: f32 = 15.0;
const JITTER_DECAY: f32 = 0.05;
const JITTER_CLOCK: f32 = 0.02;

/// A metal bank's starting phases: spread, as free-running oscillators'
/// would be.
const BANK_PHASES: [f32; MAX_SQUARES] = [0.0, 0.37, 0.71, 0.19, 0.53, 0.88];

/// The least full scale a quantiser placed before the envelope takes:
/// −120 dB, where a layer is silent.
const MIN_SCALE: f32 = 1e-6;

/// A voice's modelled DAC's settings (ADR 0001 §5), as plain values:
/// the voice's clock, bits and pitch, and the machine's design (the
/// globals Law, Reconstruction, Envelope and Input Filter).
#[derive(Clone, Copy, Debug)]
struct DacSettings {
    /// The base clock, in Hz.
    clock: f32,
    /// Tune moves the clock (Pitch at Clock); else the clock stays and
    /// the hit is resampled before it.
    tracks: bool,
    /// The clock as it runs: the base clock tracking Tune, with
    /// Variation's jitter.
    running: f32,
    /// The layers' envelopes applied before the DAC (Envelope, then
    /// degrade) rather than after it.
    env_first: bool,
    /// The input filter, `0..=1`; 0 is off.
    prefilter: f32,
    /// The Bits position.
    bits: f32,
    /// The Law position.
    law: f32,
    /// Reconstruction poles: 0 (off), 2, 4, 6.
    poles: usize,
    /// The reconstruction's cutoff stays at the base clock's when Tune
    /// moves the clock, rather than tracking it (0036).
    fixed: bool,
}

impl DacSettings {
    /// The input filter's cutoff (amount above 0): a gentle one-pole
    /// from twice the clock (amount near 0) down to half the clock, its
    /// Nyquist (amount 1).
    fn prefilter_cutoff(&self) -> f32 {
        dac::prefilter_cutoff(self.running, self.prefilter)
    }
}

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

/// A block's controls for every layer, and the ROM once it's loaded.
#[derive(Clone, Copy)]
struct Controls<'a> {
    body: &'a BodyCtl,
    noise: &'a NoiseCtl,
    pcm: &'a PcmCtl,
    rom: Option<&'a Rom>,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    state: SlotState,
    hit: u32,
    velocity: f32,
    body: Body,
    /// The hit's pitch offset, a ratio: its note's (ADR 0004) and
    /// Variation's jitter; 1 for an unpitched hit at Variation 0.
    pitch: f32,
    /// Glide's offset from `pitch` still to slide, in semitones, and its
    /// step a sample (ADR 0004 §4); 0 when not gliding.
    glide: f32,
    glide_step: f32,
    /// Struck at a note's pitch (ADR 0004).
    pitched: bool,
    /// The hit's decay time's scale (Variation's jitter; 1 at 0).
    decay_scale: f32,
    /// The hit's noise.
    noise: NoiseHit,
    /// The hit's PCM sound.
    pcm: PcmHit,
    /// The fade's gain, 1 until stolen or choked, and its step a sample
    /// while fading.
    fade: f32,
    step: f32,
    /// Each layer's gain from the hit's accent (1 at full velocity).
    gains: [f32; LAYERS],
}

impl Slot {
    const IDLE: Self = Self {
        state: SlotState::Idle,
        hit: 0,
        velocity: 0.0,
        body: Body::None,
        pitch: 1.0,
        glide: 0.0,
        glide_step: 0.0,
        pitched: false,
        decay_scale: 1.0,
        noise: NoiseHit::IDLE,
        pcm: PcmHit::IDLE,
        fade: 1.0,
        step: 0.0,
        gains: [1.0; LAYERS],
    };

    /// Add this slot's layers for `n` samples to `layers`.
    #[allow(clippy::needless_range_loop)] // `i` also indexes the controls
    fn render(
        &mut self,
        layers: &mut [[f32; crate::BLOCK]; LAYERS],
        n: usize,
        envs: &mut [[f32; crate::BLOCK]; LAYERS],
        Controls {
            body: ctl,
            noise: nctl,
            pcm: pctl,
            rom,
        }: Controls<'_>,
    ) {
        if self.state == SlotState::Idle {
            return;
        }
        // The hit's decay: the voice's, unless Variation stretched it.
        // (A time scaled by `s` is the multiplier to the power 1/s.)
        let scale = |decay: f32| {
            if self.decay_scale.to_bits() == 1f32.to_bits() {
                decay
            } else {
                decay.powf(1.0 / self.decay_scale)
            }
        };
        let decay = scale(ctl.decay);
        let mut strike = Strike {
            pitch: self.pitch,
            decay,
            // A time a quarter as long is the multiplier to the 4th.
            second: if self.pitched {
                decay.powi(body::PITCHED_SECOND_DECAY)
            } else {
                decay
            },
        };
        let noise_decay = scale(nctl.decay);
        let pcm_decay = scale(pctl.decay);
        for i in 0..n {
            if self.state == SlotState::Idle {
                return;
            }
            // Glide: the offset slides to 0, and the hit's pitch with it.
            if self.glide == 0.0 {
                strike.pitch = self.pitch;
            } else {
                strike.pitch = self.pitch * (self.glide / 12.0).exp2();
                self.glide = toward_zero(self.glide, self.glide_step);
            }
            // Each layer's envelope and level, for a quantiser placed
            // before the envelope: the loudest slot's.
            let env = [
                self.body.envelope() * ctl.gain[i],
                self.noise.envelope() * nctl.gain[i],
                self.pcm.envelope() * pctl.gain[i],
            ];
            let g = self.gains.map(|g| self.fade * g);
            for ((e, v), g) in envs.iter_mut().zip(env).zip(g) {
                e[i] = e[i].max(v * g);
            }
            layers[0][i] += self.body.tick(ctl, i, strike) * g[0];
            layers[1][i] += self.noise.tick(nctl, i, strike.pitch, noise_decay) * g[1];
            // A PCM layer strikes only once the ROM is loaded.
            if let Some(rom) = rom {
                layers[2][i] += self.pcm.tick(pctl, &rom.reader, i, strike.pitch, pcm_decay) * g[2];
            }
            if self.state == SlotState::Fading {
                self.fade -= self.step;
                if self.fade <= 0.0 {
                    self.end();
                    continue;
                }
            }
            if !self.body.alive() && !self.noise.alive() && !self.pcm.alive() {
                self.end();
            }
        }
    }

    /// Free the slot, keeping its hit number.
    fn end(&mut self) {
        *self = Self {
            hit: self.hit,
            ..Self::IDLE
        };
    }
}

/// One voice: its slots, its DAC, level and pan.
#[derive(Clone, Copy, Debug)]
// Its switches (Modern, round-robin, heard, noise high…) are
// independent: no state machine hides among them.
#[allow(clippy::struct_excessive_bools)]
pub struct VoiceState {
    voice: Voice,
    slots: [Slot; SLOTS],
    hits: u32,
    hold: Hold<LAYERS>,
    /// Each layer's hold bypassed: its Degrade off, or Modern on.
    bypass: [bool; LAYERS],
    /// Each layer's Degrade switch, as the kit sets it.
    degrade: [bool; LAYERS],
    /// Modern: every layer past the DAC, whatever its switch.
    modern: bool,
    dac: DacSettings,
    /// The body's parameters, gliding.
    tune: Smoothed,
    bend: Smoothed,
    wave: Smoothed,
    body_gain: Smoothed,
    body_decay: Smoothed,
    bend_time: Smoothed,
    detune: Smoothed,
    /// Tune and Body Tune, which `tune` glides to the sum of.
    tunes: (f32, f32),
    ctl: BodyCtl,
    /// The noise's cutoff, in octaves (log₂ Hz), with Tune.
    noise_cut: Smoothed,
    noise_tune: f32,
    noise_gain: Smoothed,
    noise_decay: Smoothed,
    snappy: Smoothed,
    noise_q: f32,
    noise_high: bool,
    /// Noise Bursts' position and Burst Spacing, taken at each strike.
    bursts: (f32, f32),
    nctl: NoiseCtl,
    /// Tune and PCM Tune, in semitones, gliding.
    pcm_semis: Smoothed,
    pcm_tune: f32,
    pcm_gain: Smoothed,
    pcm_decay: Smoothed,
    /// The layers' decays as set (body, noise, PCM), in ms, before Decay.
    decays: [f32; LAYERS],
    /// Decay as a scale on the layers' decay times.
    length: f32,
    /// The layers' gains as the kit sets them, before Character.
    levels: [f32; LAYERS],
    /// The body's pitch envelope and Snappy as the kit sets them.
    kit_bend: f32,
    kit_snappy: f32,
    /// What Character does on this voice, and where it's set.
    character: (Character, f32),
    /// Weight's and Crack's shares (the snare's Character): the body's
    /// tune offset, semitones, and Transient's.
    weight_semis: f32,
    crack: f32,
    /// A metal body's band-pass, scaled by Character (Band).
    band_scale: f32,
    /// Balance's tilt for the voice's kit, dB ([`crate::balance`]).
    tilt: f32,
    /// Degrade (0038), `0..=1`, and what it does past the DAC: the body's
    /// wander, and the hiss's gain under the layers' envelopes.
    degradation: f32,
    wander: Wander,
    hiss: f32,
    /// The PRNG Degrade draws from (xorshift32), apart from Variation's.
    degrade_rng: u32,
    /// Drive, tilt and transient.
    chain: Chain,
    /// Drive and Transient as set: the chain's at full velocity.
    drive: f32,
    transient: f32,
    /// Accent depth, and the last hit's softness (see [`softness`]).
    accent: f32,
    soft: f32,
    /// PCM Hit's position and Velocity → PCM (`0..=1`), taken at each
    /// strike.
    pcm_hit: f32,
    velocity_pcm: f32,
    /// The variant the last hit played.
    variant: usize,
    pctl: PcmCtl,
    /// The ROM, once its thread has generated it (`Rom::load`); until
    /// then the PCM layer is silent.
    rom: Option<&'static Rom>,
    /// Variation, `0..=1`.
    variation: f32,
    /// The per-voice PRNG Variation draws from (xorshift32).
    rng: u32,
    /// The voice's clock's scale from the last hit's jitter.
    clock_scale: f32,
    /// The last hit's note's ratio, which the clock follows at Pitch:
    /// Clock (1 for an unpitched hit), and the clock's glide still to
    /// slide, in semitones, with its step a sample (ADR 0004 §2, §4).
    note_ratio: f32,
    clock_glide: (f32, f32),
    /// The last hit's note, in semitones from the voice's own pitch, if
    /// it was pitched: where a pitched hit glides from.
    last_note: Option<f32>,
    /// Glide, in ms.
    glide_ms: f32,
    /// A metal voice's bank, band-pass and settings.
    metal: Option<(body::Metal, SquareBank, Svf)>,
    prefilters: [OnePole; LAYERS],
    /// The voice's quantiser, one per layer for the hold.
    quantisers: [Quantiser; LAYERS],
    recon: Reconstruction,
    /// Samples still to run through the hold after the last slot ends.
    tail: usize,
    /// Level as set, as a gain; `level` glides to it while the voice is
    /// heard, to 0 while mute or solo silence it.
    fader: f32,
    heard: bool,
    level: Smoothed,
    pan: Smoothed,
    /// The reverb send, after level, before pan (ADR 0001 §6).
    send: Smoothed,
    /// The echo send, likewise (ADR 0003).
    echo: Smoothed,
    /// Equal-power pan gains while the pan is settled.
    pan_gains: (f32, f32),
    /// The largest of each side's output since [`take_peak`](Self::take_peak).
    peak: [f32; 2],
    fade_step: f32,
    /// A choke's fade step, and the voice's Choke Group (0: none).
    choke_step: f32,
    group: u8,
    sample_rate: f32,
}

impl VoiceState {
    /// `voice` at rest, its settings from `values`.
    // One line a field: long, not complicated.
    #[allow(clippy::too_many_lines)]
    pub fn new(voice: Voice, values: &[f32], sample_rate: f32) -> Self {
        let get = |p| values[at(voice, p)];
        let modern = values[Param::Global(vxn3_params::Global::Modern).slot()] >= 0.5;
        let level = level_gain(get(VoiceParam::Level));
        let pan = get(VoiceParam::Pan);
        let dac = DacSettings {
            clock: dac::clock(get(VoiceParam::DacClock)),
            tracks: get(VoiceParam::Pitch) < 0.5,
            running: dac::clock(get(VoiceParam::DacClock)),
            env_first: get(VoiceParam::DacEnvelope) >= 0.5,
            prefilter: get(VoiceParam::DacInput),
            bits: get(VoiceParam::DacBits),
            law: get(VoiceParam::DacLaw),
            poles: dac::poles(get(VoiceParam::DacRecon)),
            fixed: get(VoiceParam::DacReconFixed) >= 0.5,
        };
        let length = get(VoiceParam::Decay).exp2();
        let decays = [
            get(VoiceParam::BodyDecay),
            get(VoiceParam::NoiseDecay),
            get(VoiceParam::PcmDecay),
        ];
        let smooth = |v| Smoothed::new(v, SMOOTH_MS, sample_rate);
        let tunes = (get(VoiceParam::Tune), get(VoiceParam::BodyTune));
        let levels = [
            VoiceParam::BodyLevel,
            VoiceParam::NoiseLevel,
            VoiceParam::PcmLevel,
        ]
        .map(|p| level_gain(get(p)));
        let mut v = Self {
            voice,
            tune: smooth(tunes.0 + tunes.1),
            bend: smooth(get(VoiceParam::BodyBend)),
            wave: smooth(get(VoiceParam::BodyWave)),
            body_gain: smooth(levels[0]),
            body_decay: smooth(decays[0] * length),
            bend_time: smooth(get(VoiceParam::BodyBendTime)),
            detune: smooth(get(VoiceParam::BodyDetune)),
            tunes,
            ctl: BodyCtl::ZERO,
            noise_cut: smooth(get(VoiceParam::NoiseTune).log2() + tunes.0 / 12.0),
            noise_tune: get(VoiceParam::NoiseTune),
            noise_gain: smooth(levels[1]),
            noise_decay: smooth(decays[1] * length),
            snappy: smooth(get(VoiceParam::Snappy)),
            noise_q: noise::resonance_q(get(VoiceParam::NoiseResonance)),
            noise_high: get(VoiceParam::NoiseFilter) >= 0.5,
            bursts: (get(VoiceParam::NoiseBursts), get(VoiceParam::NoiseSpacing)),
            nctl: NoiseCtl {
                sample_rate,
                ..NoiseCtl::ZERO
            },
            pcm_semis: smooth(tunes.0 + get(VoiceParam::PcmTune)),
            pcm_tune: get(VoiceParam::PcmTune),
            pcm_gain: smooth(levels[2]),
            pcm_decay: smooth(decays[2] * length),
            decays,
            length,
            levels,
            kit_bend: get(VoiceParam::BodyBend),
            kit_snappy: get(VoiceParam::Snappy),
            character: (
                def::VOICES[voice.position()].character,
                get(VoiceParam::Character),
            ),
            band_scale: 1.0,
            weight_semis: 0.0,
            crack: 0.0,
            degradation: 0.0,
            wander: Wander::REST,
            hiss: 0.0,
            degrade_rng: degrade_seed(voice),
            tilt: crate::balance::tilt(voice, get(VoiceParam::Kit)),
            chain: Chain::new(
                get(VoiceParam::Drive),
                get(VoiceParam::Tilt),
                get(VoiceParam::Transient),
                sample_rate,
            ),
            drive: get(VoiceParam::Drive),
            transient: get(VoiceParam::Transient),
            accent: get(VoiceParam::Accent),
            soft: 0.0,
            pcm_hit: get(VoiceParam::PcmHit),
            velocity_pcm: get(VoiceParam::VelocityPcm) / 100.0,
            variant: 0,
            pctl: PcmCtl::ZERO,
            rom: Rom::ready(),
            variation: get(VoiceParam::Variation) / 100.0,
            rng: seed(voice),
            clock_scale: 1.0,
            note_ratio: 1.0,
            clock_glide: (0.0, 0.0),
            last_note: None,
            glide_ms: get(VoiceParam::Glide),
            metal: body::metal(voice).map(|m| {
                let band = Svf::new(m.band, m.q, sample_rate);
                (m, SquareBank::new(m.count, BANK_PHASES), band)
            }),
            slots: [Slot::IDLE; SLOTS],
            hits: 0,
            hold: Hold::new(dac.clock, sample_rate),
            bypass: DEGRADE.map(|p| get(p) < 0.5 || modern),
            degrade: DEGRADE.map(|p| get(p) >= 0.5),
            modern,
            dac,
            prefilters: [OnePole::new(1_000.0, sample_rate); LAYERS],
            quantisers: [Quantiser::OFF; LAYERS],
            recon: Reconstruction::new(0, 1_000.0, sample_rate),
            tail: 0,
            fader: level,
            heard: true,
            level: Smoothed::new(level, SMOOTH_MS, sample_rate),
            pan: Smoothed::new(pan, SMOOTH_MS, sample_rate),
            send: Smoothed::new(get(VoiceParam::Send), SMOOTH_MS, sample_rate),
            echo: Smoothed::new(get(VoiceParam::EchoSend), SMOOTH_MS, sample_rate),
            pan_gains: pan_gains(pan),
            peak: [0.0; 2],
            fade_step: 1.0 / (FADE_MS * 0.001 * sample_rate).max(1.0),
            choke_step: 1.0 / (CHOKE_MS * 0.001 * sample_rate).max(1.0),
            group: choke_group(get(VoiceParam::Choke)),
            sample_rate,
        };
        v.set_degradation(values[Param::Global(vxn3_params::Global::Degrade).slot()]);
        v.apply_character();
        v.snap();
        v.retune();
        v
    }

    /// Retune the DAC's clock and filters to its settings.
    fn retune(&mut self) {
        let sr = self.sample_rate;
        // The clock tracks the voice's Tune (not a layer's own tune).
        // A pitched hit's note moves it too, gliding as the hit does.
        let (octaves, note) = if self.dac.tracks {
            let glide = self.clock_glide.0;
            let note = if glide == 0.0 {
                self.note_ratio
            } else {
                self.note_ratio * (glide / 12.0).exp2()
            };
            (self.tunes.0 / 12.0, note)
        } else {
            (0.0, 1.0)
        };
        let slower = (-def::DEGRADE_OCTAVES * self.degradation).exp2();
        self.dac.running = self.dac.clock * octaves.exp2() * self.clock_scale * note * slower;
        self.hold.set_clock(self.dac.running, sr);
        if self.dac.prefilter > 0.0 {
            let cutoff = self.dac.prefilter_cutoff();
            for f in &mut self.prefilters {
                f.set(cutoff, sr);
            }
        }
        // A fixed filter stays where the base clock (and the hit's
        // jitter) puts it; a tracking one follows Tune's clock.
        let cut = if self.dac.fixed {
            self.dac.clock * self.clock_scale * slower
        } else {
            self.dac.running
        };
        self.recon
            .set(self.dac.poles, dac::RECON_TRACKING * cut, sr);
        self.requantise();
    }

    /// The quantiser from Bits and Law, degraded.
    fn requantise(&mut self) {
        self.quantisers = [dac::quantiser(self.dac.bits, self.dac.law, self.degradation); LAYERS];
    }

    /// Degrade changed (0038): through the DAC, fewer bits; past it, the
    /// body's drift and the layers' hiss.
    pub fn set_degradation(&mut self, degradation: f32) {
        self.degradation = degradation.clamp(0.0, 1.0);
        self.retune();
        self.hiss = if self.degradation > 0.0 {
            self.degradation * 10f32.powf(def::DEGRADE_HISS_DB / 20.0)
        } else {
            0.0
        };
    }

    /// The body's pitch ratio from Degrade for the next `n` samples: off by
    /// the voice's detune, wandering; exactly 1 at 0, or with the body
    /// through the DAC.
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn drift(&mut self, n: usize) -> f32 {
        if self.degradation == 0.0 || !self.bypass[0] {
            return 1.0;
        }
        if self.wander.left == 0 {
            let to = bipolar(&mut self.degrade_rng) * def::DEGRADE_WANDER_CENTS;
            let period = (def::DEGRADE_WANDER_MS * 0.001 * self.sample_rate).max(1.0);
            self.wander = Wander {
                now: self.wander.now,
                step: (to - self.wander.now) / period,
                left: period as usize,
            };
        }
        let w = &mut self.wander;
        w.now += w.step * n as f32;
        w.left = w.left.saturating_sub(n);
        let detune = def::degrade_sign(self.voice.position()) * def::DEGRADE_CENTS;
        (self.degradation * (detune + w.now) / 1200.0).exp2()
    }

    /// A parameter of this voice's changed.
    pub fn set(&mut self, param: VoiceParam, value: f32) {
        match param {
            VoiceParam::Level => {
                self.fader = level_gain(value);
                self.level.set(self.gain());
            }
            // The engine hears mute and solo across the kit
            // (`set_heard`), and plays a kit's values through the rest.
            // The engine routes a pitched voice's channel (the note map)
            // and the voice's output (To Main).
            VoiceParam::Mute
            | VoiceParam::Solo
            | VoiceParam::Kit
            | VoiceParam::PitchChannel
            | VoiceParam::Main => {}
            VoiceParam::Glide => self.glide_ms = value,
            VoiceParam::Pan => self.pan.set(value),
            VoiceParam::Send => self.send.set(value),
            VoiceParam::EchoSend => self.echo.set(value),
            VoiceParam::Decay => {
                self.length = value.exp2();
                self.body_decay.set(self.decays[0] * self.length);
                self.noise_decay.set(self.decays[1] * self.length);
                self.pcm_decay.set(self.decays[2] * self.length);
            }
            VoiceParam::Tune => {
                self.tunes.0 = value;
                self.tune.set(self.body_semis());
                self.noise_cut.set(self.noise_cutoff_octaves());
                self.pcm_semis.set(self.tunes.0 + self.pcm_tune);
                if self.dac.tracks {
                    self.retune();
                }
            }
            VoiceParam::BodyTune => {
                self.tunes.1 = value;
                self.tune.set(self.body_semis());
            }
            VoiceParam::BodyBend => {
                self.kit_bend = value;
                self.apply_character();
            }
            VoiceParam::BodyWave => self.wave.set(value),
            VoiceParam::BodyLevel => {
                self.levels[0] = level_gain(value);
                self.apply_character();
            }
            VoiceParam::Character => {
                self.character.1 = value;
                self.apply_character();
            }
            VoiceParam::BodyDecay => {
                self.decays[0] = value;
                self.body_decay.set(value * self.length);
            }
            VoiceParam::BodyBendTime => self.bend_time.set(value),
            VoiceParam::BodyDetune => self.detune.set(value),
            VoiceParam::Variation => self.variation = value / 100.0,
            VoiceParam::NoiseTune => {
                self.noise_tune = value;
                self.noise_cut.set(self.noise_cutoff_octaves());
            }
            VoiceParam::NoiseLevel => {
                self.levels[1] = level_gain(value);
                self.apply_character();
            }
            VoiceParam::NoiseDecay => {
                self.decays[1] = value;
                self.noise_decay.set(value * self.length);
            }
            VoiceParam::Snappy => {
                self.kit_snappy = value;
                self.apply_character();
            }
            VoiceParam::NoiseResonance => self.noise_q = noise::resonance_q(value),
            VoiceParam::NoiseFilter => self.noise_high = value >= 0.5,
            VoiceParam::NoiseBursts => self.bursts.0 = value,
            VoiceParam::NoiseSpacing => self.bursts.1 = value,
            VoiceParam::PcmTune => {
                self.pcm_tune = value;
                self.pcm_semis.set(self.tunes.0 + value);
            }
            VoiceParam::PcmLevel => {
                self.levels[2] = level_gain(value);
                self.apply_character();
            }
            VoiceParam::PcmDecay => {
                self.decays[2] = value;
                self.pcm_decay.set(value * self.length);
            }
            VoiceParam::PcmHit => self.pcm_hit = value,
            VoiceParam::VelocityPcm => self.velocity_pcm = value / 100.0,
            VoiceParam::Drive => {
                self.drive = value;
                self.rechain();
            }
            VoiceParam::Tilt => self.chain.set_tilt(value),
            VoiceParam::Transient => {
                self.transient = value;
                self.rechain();
            }
            VoiceParam::Accent => self.accent = value,
            VoiceParam::Choke => self.group = choke_group(value),
            p => self.set_dac(p, value),
        }
    }

    /// The kit's layer gains, pitch envelope, Snappy and band, as this
    /// voice's Character moves them (ADR 0002 §4).
    fn apply_character(&mut self) {
        let (kind, x) = (self.character.0, self.character.1.clamp(-1.0, 1.0));
        let mut gains = self.levels;
        let (mut bend, mut snappy, mut band_scale) = (self.kit_bend, self.kit_snappy, 1.0);
        // The first layer against the rest: the second, and the third
        // with it, so either end is all that sounds there. Toward the
        // quieter end, its layers rise by the tilt, so the two ends are
        // as loud as the louder alone (ADR 0002 §4, 0059): neither is
        // cut. The middle is the kit's.
        if let Some((first, _)) = kind.balance() {
            let rise = |by: f32| 10f32.powf(by / 20.0);
            let (up_first, up_rest) = (self.tilt.max(0.0), (-self.tilt).max(0.0));
            for (n, gain) in gains.iter_mut().enumerate() {
                *gain *= if n == first.position() {
                    (1.0 - x).min(1.0) * rise((-x).max(0.0) * up_first)
                } else {
                    (1.0 + x).min(1.0) * rise(x.max(0.0) * up_rest)
                };
            }
        }
        // The snare's ends shaped too (0024's macros, 0038): Weight a
        // lower body and a low shelf, Crack more transient.
        let (weight, crack) = match kind {
            Character::WeightCrack => ((-x).max(0.0), x.max(0.0)),
            _ => (0.0, 0.0),
        };
        self.weight_semis = def::WEIGHT_SEMIS * weight;
        self.crack = def::CRACK_TRANSIENT * crack;
        self.tune.set(self.body_semis());
        self.chain.set_shelf(def::WEIGHT_SHELF_DB * weight);
        self.rechain();
        match kind {
            Character::Balance(..) | Character::WeightCrack => {}
            Character::Sweep => {
                bend = (bend + def::SWEEP_SEMIS * x).clamp(def::SWEEP_FLOOR, 48.0);
            }
            Character::Snap => snappy = (snappy + def::SNAP_REACH * x).clamp(0.0, 1.0),
            Character::Band => band_scale = (def::BAND_OCTAVES * x).exp2(),
        }
        self.body_gain.set(gains[0]);
        self.noise_gain.set(gains[1]);
        self.pcm_gain.set(gains[2]);
        self.bend.set(bend);
        self.snappy.set(snappy);
        self.band_scale = band_scale;
    }

    /// Its Kit changed (the engine has set the kit's values): Balance's
    /// tilt follows.
    pub fn set_kit(&mut self, value: f32) {
        self.tilt = crate::balance::tilt(self.voice, value);
        self.apply_character();
    }

    /// Modern changed: every layer past the DAC while on, else as its
    /// Degrade switch says.
    pub fn set_modern(&mut self, modern: bool) {
        self.modern = modern;
        for (b, &d) in self.bypass.iter_mut().zip(&self.degrade) {
            *b = !d || modern;
        }
    }

    /// The chain's drive and transient: as set, less the last hit's
    /// softness.
    fn rechain(&mut self) {
        self.chain.set_drive(self.drive * (1.0 - self.soft));
        let transient = (self.transient + self.crack).clamp(-1.0, 1.0);
        self.chain
            .set_transient((transient - ACCENT_TRANSIENT * self.soft).max(-1.0));
    }

    /// The body's pitch, semitones from the voice's own: Tune, Body
    /// Tune and Weight's share.
    fn body_semis(&self) -> f32 {
        self.tunes.0 + self.tunes.1 + self.weight_semis
    }

    /// Its Choke Group, 1–3, or 0 for none.
    pub fn group(&self) -> u8 {
        self.group
    }

    /// Another voice in its group was hit: every slot still sounding
    /// fades over [`CHOKE_MS`]; one already fading faster keeps its pace.
    pub fn choke(&mut self) {
        for s in &mut self.slots {
            if s.state != SlotState::Idle {
                s.state = SlotState::Fading;
                s.step = s.step.max(self.choke_step);
            }
        }
    }

    /// The last hit's softness, `0..=1`: 0 for a full-velocity hit.
    pub fn softness(&self) -> f32 {
        self.soft
    }

    /// The noise's cutoff in octaves: Noise Tune moved by Tune.
    fn noise_cutoff_octaves(&self) -> f32 {
        self.noise_tune.max(1.0).log2() + self.tunes.0 / 12.0
    }

    /// One of the voice's DAC settings changed: its design, its clock
    /// and bits, or a layer's switch.
    fn set_dac(&mut self, param: VoiceParam, value: f32) {
        match param {
            VoiceParam::DacClock => {
                self.dac.clock = dac::clock(value);
                self.retune();
            }
            VoiceParam::DacBits => {
                self.dac.bits = value;
                self.requantise();
            }
            VoiceParam::Pitch => {
                self.dac.tracks = value < 0.5;
                self.retune();
            }
            VoiceParam::DacLaw => {
                self.dac.law = value;
                self.requantise();
            }
            VoiceParam::DacRecon => {
                self.dac.poles = dac::poles(value);
                self.retune();
            }
            VoiceParam::DacEnvelope => self.dac.env_first = value >= 0.5,
            VoiceParam::DacInput => {
                self.dac.prefilter = value;
                self.retune();
            }
            VoiceParam::DacReconFixed => {
                self.dac.fixed = value >= 0.5;
                self.retune();
            }
            p => {
                if let Some(l) = DEGRADE.iter().position(|&q| q == p) {
                    self.degrade[l] = value >= 0.5;
                    self.bypass[l] = !self.degrade[l] || self.modern;
                }
            }
        }
    }

    /// Play a hit at `velocity`, at the voice's own pitch.
    pub fn hit(&mut self, velocity: f32) {
        self.strike(velocity, None);
    }

    /// Play a hit at `velocity` with its body at MIDI note `key`'s pitch
    /// (ADR 0004): mono, gliding from a sounding pitched hit.
    pub fn pitched(&mut self, velocity: f32, key: u8) {
        self.strike(velocity, Some(key));
    }

    /// `key`'s pitch in semitones from the voice's own, within
    /// [`NOTE_REACH`].
    fn note_semis(&self, key: u8) -> f32 {
        let hz = 440.0 * ((f32::from(key) - 69.0) / 12.0).exp2();
        (12.0 * (hz / body::pitch(self.voice)).log2()).clamp(-NOTE_REACH, NOTE_REACH)
    }

    /// A hit at `note` (semitones from the voice's own pitch) or at the
    /// voice's own (`None`) begins: a pitched hit fades every sounding
    /// hit (mono), and returns the glide it starts with, its offset and
    /// step a sample, if one was `sounding` toward another note.
    fn begin_note(&mut self, note: Option<f32>, sounding: bool) -> Option<(f32, f32)> {
        let glide = match (note, self.last_note) {
            (Some(to), Some(from)) if sounding && self.glide_ms > 0.0 => {
                let steps = self.glide_ms * 0.001 * self.sample_rate;
                Some((from - to, (from - to).abs() / steps.max(1.0)))
            }
            _ => None,
        };
        self.last_note = note;
        if note.is_some() {
            self.choke();
        }
        glide
    }

    /// Play a hit at `velocity`, pitched to `key` if given.
    fn strike(&mut self, velocity: f32, key: Option<u8>) {
        // The ROM, if its thread has finished since: one atomic load.
        if self.rom.is_none() {
            self.rom = Rom::ready();
        }
        // Accent: the chain's drive and transient for this hit (snapped
        // below if the voice is at rest), its layers' gains at the strike.
        let soft = softness(velocity, self.accent);
        self.soft = soft;
        self.rechain();
        // Struck from rest: what changed while it was quiet applies at
        // once, not as a glide into the hit.
        let sounding_before = self.active();
        if !sounding_before && self.tail == 0 {
            self.snap();
        }
        let note = key.map(|k| self.note_semis(k));
        let glide = self.begin_note(note, sounding_before);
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
            oldest.step = self.fade_step;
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
        // Variation: at 0, every hit the same; above, small offsets and a
        // fresh noise seed from the voice's PRNG.
        let clock = (self.clock_scale, self.note_ratio, self.clock_glide);
        let (pitch, decay_scale, seed) = if self.variation > 0.0 {
            let v = self.variation;
            let cents = self.bipolar() * JITTER_CENTS * v;
            let decay = 1.0 + self.bipolar() * JITTER_DECAY * v;
            self.clock_scale = 1.0 + self.bipolar() * JITTER_CLOCK * v;
            ((cents / 1200.0).exp2(), decay, self.next_random())
        } else {
            self.clock_scale = 1.0;
            (1.0, 1.0, seed(self.voice))
        };
        // The note's ratio: the body lands on it whatever Tune and the
        // kit's Body Tune say; the other layers keep their offsets.
        self.note_ratio = note.map_or(1.0, |semis| ((semis - self.body_semis()) / 12.0).exp2());
        let pitch = pitch * self.note_ratio;
        let (glide, glide_step) = glide.unwrap_or((0.0, 0.0));
        self.clock_glide = (glide, glide_step);
        if (self.clock_scale, self.note_ratio, self.clock_glide) != clock {
            self.retune();
        }
        // The PCM variant (round-robin): the first at Variation 0; above,
        // another than the last, from the PRNG.
        #[allow(clippy::cast_possible_truncation)]
        let variant = if self.variation > 0.0 {
            (self.variant + 1 + self.next_random() as usize % (VARIANTS - 1)) % VARIANTS
        } else {
            0
        };
        self.variant = variant;
        self.slots[slot] = Slot {
            state: SlotState::Sounding,
            hit: self.hits,
            velocity,
            // A layer that's off at the strike stays silent for the hit.
            body: if self.body_gain.target() > 0.0 {
                Body::strike(self.voice)
            } else {
                Body::None
            },
            pitch,
            glide,
            glide_step,
            pitched: note.is_some(),
            decay_scale,
            noise: if self.noise_gain.target() > 0.0 {
                let (count, spacing) = self.bursts;
                NoiseHit::strike(seed, Bursts::new(count, spacing, self.sample_rate))
            } else {
                NoiseHit::IDLE
            },
            pcm: match self.rom {
                Some(rom) if self.pcm_gain.target() > 0.0 => {
                    let layers = pcm::velocity_layers(velocity, self.velocity_pcm, self.accent);
                    PcmHit::strike(rom, self.pcm_hit, layers, variant)
                }
                _ => PcmHit::IDLE,
            },
            fade: 1.0,
            step: 0.0,
            gains: accent_gains(soft),
        };
    }

    /// The body's controls for the next `n` samples.
    fn control(&mut self, n: usize, table: &StepTable) {
        let base = body::pitch(self.voice) / self.sample_rate;
        let drift = self.drift(n);
        let c = &mut self.ctl;
        let mut dt = base * (self.tune.target() / 12.0).exp2();
        for i in 0..n {
            if !self.tune.settled() {
                dt = base * (self.tune.tick() / 12.0).exp2();
            }
            c.dt[i] = dt * drift;
            c.bend[i] = self.bend.tick();
            c.wave[i] = self.wave.tick();
            c.gain[i] = self.body_gain.tick();
            c.detune[i] = self.detune.tick();
        }
        let (mut decay, mut fall) = (0.0, 0.0);
        for _ in 0..n {
            decay = self.body_decay.tick();
            fall = self.bend_time.tick();
        }
        c.decay = body::decay_step(decay, self.sample_rate);
        c.fall = body::time_step(fall, self.sample_rate);
        if let Some((m, bank, band)) = &mut self.metal {
            // Tune moves the squares and the band together.
            let sr = self.sample_rate;
            let mut ratio = f32::NAN;
            let mut dt = [0.0; MAX_SQUARES];
            for i in 0..n {
                let r = c.dt[i] / base;
                if r.to_bits() != ratio.to_bits() {
                    ratio = r;
                    for (d, f) in dt.iter_mut().zip(&m.freqs) {
                        *d = (f * r / sr).min(0.45);
                    }
                    band.set((m.band * r * self.band_scale).min(0.45 * sr), m.q, sr);
                }
                c.metal[i] = band.tick(bank.tick(table, &dt)).band * m.gain;
            }
        }
    }

    /// The noise's controls for the next `n` samples.
    fn noise_control(&mut self, n: usize) {
        let nc = &mut self.nctl;
        let nyquist = 0.45 * self.sample_rate;
        let mut cutoff = self.noise_cut.target().exp2().min(nyquist);
        let (mut snappy, mut decay) = (0.0, 0.0);
        for _ in 0..n {
            snappy = self.snappy.tick();
            decay = self.noise_decay.tick();
        }
        let snap_gain = noise::snappy_gain(snappy);
        for i in 0..n {
            if !self.noise_cut.settled() {
                cutoff = self.noise_cut.tick().exp2().min(nyquist);
            }
            nc.cutoff[i] = cutoff;
            nc.gain[i] = self.noise_gain.tick() * snap_gain;
        }
        nc.q = self.noise_q;
        nc.high = self.noise_high;
        nc.decay = body::decay_step(decay * noise::snappy_decay(snappy), self.sample_rate);
    }

    /// The PCM layer's controls for the next `n` samples.
    fn pcm_control(&mut self, n: usize) {
        let pc = &mut self.pctl;
        let base = ROM_RATE / self.sample_rate;
        let mut rate = base * (self.pcm_semis.target() / 12.0).exp2();
        let mut decay = 0.0;
        for i in 0..n {
            if !self.pcm_semis.settled() {
                rate = base * (self.pcm_semis.tick() / 12.0).exp2();
            }
            pc.rate[i] = rate;
            pc.gain[i] = self.pcm_gain.tick();
            decay = self.pcm_decay.tick();
        }
        pc.decay = body::decay_step(decay, self.sample_rate);
        // At Resample, through the DAC, the PCM layer is a sampler's
        // memory read at the clock (0034).
        pc.sampler = (!self.dac.tracks && !self.bypass[2]).then(|| pcm::Sampler {
            per_tick: ROM_RATE / self.dac.running,
            base,
        });
        if pc.sampler.is_some() {
            self.hold.edges(&mut pc.edges[..n]);
        }
    }

    /// The next draw from the voice's PRNG.
    fn next_random(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        x
    }

    /// A draw in `-1..1`.
    #[allow(clippy::cast_precision_loss)]
    fn bipolar(&mut self) -> f32 {
        (self.next_random() >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    }

    /// Back to the voice's first draw, and a resting voice's bank to its
    /// start: at transport start, so a bounce renders the same twice
    /// whatever played before it.
    pub fn reseed(&mut self) {
        self.rng = seed(self.voice);
        self.degrade_rng = degrade_seed(self.voice);
        self.wander = Wander::REST;
        self.variant = 0;
        if !self.active() && self.tail == 0 {
            self.reset_bank();
        }
    }

    /// The metal bank and its band at their starting state.
    fn reset_bank(&mut self) {
        if let Some((m, bank, band)) = &mut self.metal {
            *bank = SquareBank::new(m.count, BANK_PHASES);
            band.reset();
        }
    }

    /// Every glide jumps to its target: for a voice at rest.
    fn snap(&mut self) {
        for s in [
            &mut self.level,
            &mut self.pan,
            &mut self.send,
            &mut self.echo,
            &mut self.tune,
            &mut self.bend,
            &mut self.wave,
            &mut self.body_gain,
            &mut self.body_decay,
            &mut self.bend_time,
            &mut self.detune,
            &mut self.noise_cut,
            &mut self.noise_gain,
            &mut self.noise_decay,
            &mut self.snappy,
            &mut self.pcm_semis,
            &mut self.pcm_gain,
            &mut self.pcm_decay,
        ] {
            s.snap(s.target());
        }
        self.pan_gains = pan_gains(self.pan.target());
        self.chain.snap();
    }

    /// Whether any slot is playing.
    pub fn active(&self) -> bool {
        self.slots.iter().any(|s| s.state != SlotState::Idle)
    }

    /// Add this voice's `n` samples to `left` and `right`, its sends to
    /// `sends` (the reverb's, the echo's), using `layers`
    /// for its layers' sums and `table` for the hold's steps. A voice at
    /// rest, its hold flushed, costs nothing; its level and pan jump to
    /// their targets.
    pub fn render(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        sends: [&mut [f32]; 2],
        layers: &mut [[f32; crate::BLOCK]; LAYERS],
        table: &StepTable,
    ) {
        let n = left.len();
        if self.active() {
            self.tail = Hold::<LAYERS>::LATENCY + Chain::LATENCY + n;
        } else if self.tail == 0 {
            self.snap();
            return;
        }
        // A glide moves the clock a block at a time.
        if self.clock_glide.0 != 0.0 {
            #[allow(clippy::cast_precision_loss)]
            let step = self.clock_glide.1 * n as f32;
            self.clock_glide.0 = toward_zero(self.clock_glide.0, step);
            self.retune();
        }
        self.control(n, table);
        self.noise_control(n);
        self.pcm_control(n);
        for layer in layers.iter_mut() {
            layer[..n].fill(0.0);
        }
        let mut envs = [[0.0; crate::BLOCK]; LAYERS];
        for slot in &mut self.slots {
            let controls = Controls {
                body: &self.ctl,
                noise: &self.nctl,
                pcm: &self.pctl,
                rom: self.rom,
            };
            slot.render(layers, n, &mut envs, controls);
        }
        let mut mono = [0.0; crate::BLOCK];
        self.dac(layers, &envs, &mut mono[..n], table);
        self.output(&mono[..n], left, right, sends);
        if !self.active() {
            self.tail = self.tail.saturating_sub(n);
            if self.tail == 0 {
                self.hold.reset();
                self.recon.reset();
                self.chain.reset();
                for f in &mut self.prefilters {
                    f.reset();
                }
                // At Variation 0 the next hit starts the bank afresh, so
                // it sounds as this one did; above, the bank runs on.
                if self.variation == 0.0 {
                    self.reset_bank();
                }
            }
        }
    }

    /// The layers' `out.len()` samples through the DAC, summed into
    /// `out`. A layer degraded before its envelope (the default) has its
    /// quantiser's full scale follow `envs`.
    fn dac(
        &mut self,
        layers: &[[f32; crate::BLOCK]; LAYERS],
        envs: &[[f32; crate::BLOCK]; LAYERS],
        out: &mut [f32],
        table: &StepTable,
    ) {
        // A sampler's layer is already at the clock: its steps are what
        // the hold takes, unfiltered.
        let sampled = [false, false, self.pctl.sampler.is_some()];
        for (i, o) in out.iter_mut().enumerate() {
            let mut input = [layers[0][i], layers[1][i], layers[2][i]];
            if self.dac.prefilter > 0.0 {
                for (((x, f), &bypassed), &taken) in input
                    .iter_mut()
                    .zip(&mut self.prefilters)
                    .zip(&self.bypass)
                    .zip(&sampled)
                {
                    if !bypassed && !taken {
                        *x = f.tick(*x).0;
                    }
                }
            }
            let mut scale = [1.0; LAYERS];
            if !self.dac.env_first {
                for (s, e) in scale.iter_mut().zip(envs) {
                    *s = e[i].max(MIN_SCALE);
                }
            }
            let held =
                self.hold
                    .tick_sampled(table, input, self.bypass, &self.quantisers, scale, sampled);
            // The degraded layers through the reconstruction filter; the
            // others past it.
            let (mut dac, mut dry) = (0.0, 0.0);
            for (&y, &bypassed) in held.iter().zip(&self.bypass) {
                if bypassed {
                    dry += y;
                } else {
                    dac += y;
                }
            }
            // Degrade's hiss, under the analogue layers' envelopes.
            if self.hiss > 0.0 {
                let env: f32 = envs
                    .iter()
                    .zip(&self.bypass)
                    .filter(|(_, b)| **b)
                    .map(|(e, _)| e[i])
                    .sum();
                if env > 0.0 {
                    dry += self.hiss * env * bipolar(&mut self.degrade_rng);
                }
            }
            *o = self.recon.tick(dac) + dry;
        }
    }

    /// The DAC's output through the chain, then level and pan, added to
    /// `left` and `right`; after level, the sends added to `sends`.
    fn output(
        &mut self,
        mono: &[f32],
        left: &mut [f32],
        right: &mut [f32],
        sends: [&mut [f32]; 2],
    ) {
        let [send, echo] = sends;
        let to_reverb = self.send.target() > 0.0 || !self.send.settled();
        let to_echo = self.echo.target() > 0.0 || !self.echo.settled();
        for ((((&s, l), r), b), e) in mono
            .iter()
            .zip(left.iter_mut())
            .zip(right.iter_mut())
            .zip(send.iter_mut())
            .zip(echo.iter_mut())
        {
            let s = self.chain.tick(s);
            let g = self.level.tick();
            if !self.pan.settled() {
                self.pan_gains = pan_gains(self.pan.tick());
            }
            let x = s * g;
            let (xl, xr) = (x * self.pan_gains.0, x * self.pan_gains.1);
            *l += xl;
            *r += xr;
            self.peak[0] = self.peak[0].max(xl.abs());
            self.peak[1] = self.peak[1].max(xr.abs());
            if to_reverb {
                *b += x * self.send.tick();
            }
            if to_echo {
                *e += x * self.echo.tick();
            }
        }
    }

    /// The largest of each side's output since the last take: its meter
    /// (ADR 0001 §7).
    pub fn take_peak(&mut self) -> [f32; 2] {
        std::mem::take(&mut self.peak)
    }

    /// How many hits the voice has played, wrapping.
    pub fn hits(&self) -> u32 {
        self.hits
    }

    /// Whether a hit keys the gate: it is heard and its send is above
    /// zero.
    pub fn sends(&self) -> bool {
        self.heard && self.send.target() > 0.0
    }

    /// Whether mute and solo let the voice be heard: unheard, its level
    /// glides to 0, its send and meter with it.
    pub fn set_heard(&mut self, heard: bool) {
        self.heard = heard;
        self.level.set(self.gain());
    }

    /// The level's target: the fader's, or 0 while unheard.
    fn gain(&self) -> f32 {
        if self.heard { self.fader } else { 0.0 }
    }

    /// Silence every slot at once.
    pub fn reset(&mut self) {
        self.slots = [Slot::IDLE; SLOTS];
        self.hold.reset();
        self.recon.reset();
        self.chain.reset();
        for f in &mut self.prefilters {
            f.reset();
        }
        self.tail = 0;
        self.reset_bank();
        self.snap();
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

/// `x` moved `step` toward 0, stopping there.
fn toward_zero(x: f32, step: f32) -> f32 {
    if x > 0.0 {
        (x - step).max(0.0)
    } else {
        (x + step).min(0.0)
    }
}

/// A voice's PRNG and noise seed: fixed, distinct per voice, never 0.
fn seed(voice: Voice) -> u32 {
    #[allow(clippy::cast_possible_truncation)]
    let i = voice.position() as u32 + 1;
    0x9E37_79B9 ^ i.wrapping_mul(0x85EB_CA6B)
}

/// A voice's first draw for Degrade.
fn degrade_seed(voice: Voice) -> u32 {
    seed(voice) ^ 0x5BD1_E995
}

/// A draw in `-1..1` from xorshift32 state `x`.
#[allow(clippy::cast_precision_loss)]
fn bipolar(x: &mut u32) -> f32 {
    *x ^= *x << 13;
    *x ^= *x >> 17;
    *x ^= *x << 5;
    (*x >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
}

/// Degrade's wander of an analogue body's pitch (0038), in cents at Degrade 1.
#[derive(Clone, Copy, Debug)]
struct Wander {
    /// Where it is.
    now: f32,
    /// Its move a sample, and the samples left before the next point.
    step: f32,
    left: usize,
}

impl Wander {
    /// At pitch, a point due.
    const REST: Self = Self {
        now: 0.0,
        step: 0.0,
        left: 0,
    };
}

/// Where a voice's parameter sits in the values.
fn at(voice: Voice, param: VoiceParam) -> usize {
    Param::Voice(voice, param).slot()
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

/// Accent (ADR 0001 §8): a hit at full velocity plays as set; a softer
/// one is quieter by up to this many dB at full Accent depth…
const ACCENT_LEVEL_DB: f32 = 18.0;
/// …its noise this much quieter again (less snap)…
const ACCENT_SNAP_DB: f32 = 12.0;
/// …its transient this much less, and its drive scaled by
/// `1 − softness`.
const ACCENT_TRANSIENT: f32 = 1.0;

/// Choke Group's step: 0 for none, else 1–3.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn choke_group(value: f32) -> u8 {
    value.round().clamp(0.0, 3.0) as u8
}

/// A hit's softness, `0..=1`: how far below full velocity, scaled by the
/// voice's Accent depth. 0 plays the hit as set.
#[must_use]
pub fn softness(velocity: f32, depth: f32) -> f32 {
    depth.clamp(0.0, 1.0) * (1.0 - velocity.clamp(0.0, 1.0))
}

/// The layers' gains at a hit's softness: body, noise, PCM.
fn accent_gains(soft: f32) -> [f32; LAYERS] {
    if soft <= 0.0 {
        return [1.0; LAYERS];
    }
    let level = 10f32.powf(-ACCENT_LEVEL_DB * soft / 20.0);
    let snap = 10f32.powf(-ACCENT_SNAP_DB * soft / 20.0);
    [level, level * snap, level]
}

/// Equal-power gains for a pan in `-1..=1`.
fn pan_gains(pan: f32) -> (f32, f32) {
    let (r, l) = ((pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4).sin_cos();
    (l, r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dac::quantiser;
    use vxn3_params::DEFAULTS;

    const SR: f32 = 48_000.0;

    fn voice() -> VoiceState {
        VoiceState::new(Voice::Snare, &DEFAULTS, SR)
    }

    /// The voice's DAC clocked at `hz`, off the Clock's positions.
    fn clock_at(v: &mut VoiceState, hz: f32) {
        v.dac.clock = hz;
        v.retune();
    }

    fn recon_cutoff(v: &VoiceState) -> f32 {
        dac::RECON_TRACKING * v.dac.running
    }

    #[test]
    fn the_clock_tracks_tune_at_pitch_clock_and_stays_at_resample() {
        let mut v = voice();
        v.set(VoiceParam::DacClock, 5.0);
        assert!((v.dac.running - 40_000.0).abs() < 0.01);
        assert!((recon_cutoff(&v) - 18_000.0).abs() < 0.01);
        v.set(VoiceParam::Tune, -12.0);
        assert!((v.dac.running - 20_000.0).abs() < 0.01);
        assert!((recon_cutoff(&v) - 9_000.0).abs() < 0.01);
        v.set(VoiceParam::Pitch, 1.0);
        assert!((v.dac.running - 40_000.0).abs() < 0.01);
        v.set(VoiceParam::Tune, 7.0);
        assert!((v.dac.running - 40_000.0).abs() < 0.01);
    }

    #[test]
    fn the_settings_decode() {
        assert_eq!(quantiser(0.0, 0.0, 0.0), Quantiser::new(12, false));
        assert_eq!(quantiser(1.0, 1.0, 0.0), Quantiser::new(8, true));
        assert_eq!(quantiser(2.0, 0.0, 0.0), Quantiser::new(6, false));
        assert_eq!(quantiser(3.0, 0.0, 0.0), Quantiser::new(4, false));
        assert_eq!([0.0, 1.0, 2.0, 3.0].map(dac::poles), [0, 2, 4, 6]);
        let clocks = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(dac::clock);
        assert_eq!(
            clocks.map(f32::to_bits),
            vxn3_params::def::DAC_CLOCKS.map(f32::to_bits)
        );
    }

    #[test]
    fn the_machines_settings_reach_every_voice() {
        let mut v = voice();
        v.set(VoiceParam::DacRecon, 3.0);
        v.set(VoiceParam::DacLaw, 0.0);
        v.set(VoiceParam::DacEnvelope, 1.0);
        v.set(VoiceParam::DacInput, 0.5);
        assert_eq!(v.dac.poles, 6);
        assert!(v.dac.env_first);
        assert!(v.quantisers.iter().all(|&q| q == Quantiser::new(8, false)));
        assert!((v.dac.prefilter - 0.5).abs() < f32::EPSILON);
    }

    #[allow(clippy::needless_range_loop)]
    /// `n` samples of each layer (distinct, busy signals) through the
    /// DAC: its mono output, before the chain.
    fn through(v: &mut VoiceState, n: usize) -> (Vec<[f32; LAYERS]>, Vec<f32>) {
        let table = StepTable::for_rate(SR);
        let mut ins = Vec::new();
        let mut out = Vec::new();
        let mut layers = [[0.0; crate::BLOCK]; LAYERS];
        for b in 0..n / crate::BLOCK {
            for i in 0..crate::BLOCK {
                #[allow(clippy::cast_precision_loss)]
                let t = (b * crate::BLOCK + i) as f32;
                let x = [
                    (t * 0.031).sin() * 0.7,
                    (t * 0.37).sin() * 0.4,
                    (t * 0.0071).cos() * 0.9,
                ];
                for l in 0..LAYERS {
                    layers[l][i] = x[l];
                }
                ins.push(x);
            }
            let mut mono = [0.0; crate::BLOCK];
            v.dac(&layers, &[[1.0; crate::BLOCK]; LAYERS], &mut mono, &table);
            out.extend(mono);
        }
        (ins, out)
    }

    #[test]
    fn a_layer_with_degrade_off_passes_untouched() {
        // Every other setting as rough as it goes; Degrade off on all.
        let mut v = voice();
        for p in DEGRADE {
            v.set(p, 0.0);
        }
        v.set(VoiceParam::DacInput, 1.0);
        v.set(VoiceParam::DacLaw, 1.0);
        v.set(VoiceParam::DacRecon, 3.0);
        v.set(VoiceParam::DacBits, 3.0);
        clock_at(&mut v, 4_000.0);
        let (ins, out) = through(&mut v, 4096);
        let lat = Hold::<LAYERS>::LATENCY;
        for i in lat..out.len() {
            let x = ins[i - lat];
            let want = x[0] + x[1] + x[2];
            assert_eq!(out[i].to_bits(), want.to_bits(), "{i}");
        }
    }

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn a_voices_layers_step_on_the_same_clock_edges() {
        // The same signal in each layer alone, each layer degraded alike:
        // the same output, bit for bit, so the same steps at the same
        // instants.
        let table = StepTable::for_rate(SR);
        let render = |layer: usize| {
            let mut v = voice();
            for p in DEGRADE {
                v.set(p, 1.0);
            }
            v.set(VoiceParam::DacBits, 3.0);
            v.set(VoiceParam::DacLaw, 1.0);
            v.set(VoiceParam::DacInput, 0.4);
            clock_at(&mut v, 7_123.0);
            let mut out = Vec::new();
            for b in 0..32 {
                let mut layers = [[0.0; crate::BLOCK]; LAYERS];
                for (i, x) in layers[layer].iter_mut().enumerate() {
                    let t = (b * crate::BLOCK + i) as f32;
                    *x = (t * 0.043).sin() * 0.8 * (-t / 900.0).exp();
                }
                let mut mono = [0.0; crate::BLOCK];
                v.dac(&layers, &[[0.5; crate::BLOCK]; LAYERS], &mut mono, &table);
                out.extend(mono);
            }
            out
        };
        let first = render(0);
        assert!(first.iter().any(|x| x.abs() > 0.1));
        for layer in 1..LAYERS {
            let y = render(layer);
            assert!(
                first
                    .iter()
                    .zip(&y)
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
                "{layer}"
            );
        }
    }

    #[test]
    fn every_step_off_leaves_only_the_hold() {
        // Degrade on, but no input filter, no quantising, no
        // reconstruction: the same as the hold alone.
        let mut v = voice();
        for p in DEGRADE {
            v.set(p, 1.0);
        }
        v.set(VoiceParam::DacInput, 0.0);
        v.set(VoiceParam::DacRecon, 0.0);
        clock_at(&mut v, 9_000.0);
        // No quantising: no Bits position offers it, so set it here.
        v.quantisers = [Quantiser::OFF; LAYERS];
        let (ins, out) = through(&mut v, 4096);
        let table = StepTable::for_rate(SR);
        let mut hold = Hold::<LAYERS>::new(9_000.0, SR);
        for (i, x) in ins.iter().enumerate() {
            let y = hold.tick(&table, *x, [false; LAYERS], &[Quantiser::OFF; LAYERS]);
            let want = y[0] + y[1] + y[2];
            assert_eq!(out[i].to_bits(), want.to_bits(), "{i}");
        }
    }
}
