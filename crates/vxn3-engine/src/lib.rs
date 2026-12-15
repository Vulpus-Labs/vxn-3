//! vxn-3's engine (ADR 0001): the drum machine's sound. It sees only
//! silkscreen's bridge, `vxn3-dsp` and `vxn3-params`, and runs on the
//! audio thread, so it never allocates or locks: everything is built in
//! [`Drums::new`].
//!
//! The frame: notes through the [`NoteMap`] to fourteen voices of three
//! slots each, rendered in blocks of [`BLOCK`] samples, each voice's
//! layers through its modelled DAC, summed through each voice's level
//! and pan. Each voice's send, after its level, feeds the gated reverb,
//! whose gate its hits key. The sum and the reverb's return go through
//! the bus (clipper, glue, mix), then the master level.
//!
//! The output is [`LATENCY`] samples behind the notes: the DAC's hold
//! draws its steps that late, the voices' drive and the bus's clipper
//! add their oversampling's round trips, and every path waits for all.
//!
//! Handed more than the main pair, the engine puts each voice on its own
//! pair after it, in [`Voice::ALL`]'s order: what the voice adds to the
//! mix (after its chain, level and pan), dry; then the effects' pair,
//! what the reverb and echo add to the bus's input. All are delayed to
//! line up with the main output, which doesn't change for them (ADR 0001
//! §7, multi-out). A voice with To Main off, and the effects with FX to
//! Main off, leave the main output and play on their own pairs alone
//! (0072).

pub mod balance;
mod body;
mod bus;
mod chain;
mod dac;
mod echo;
mod noise;
mod nonlinear;
mod notes;
mod pcm;
mod ret;
mod reverb;
pub mod rom;
mod voice;

use silkscreen_bridge::{Engine, LastNote, NoteEvent, ParamIndex, Transport};
use vxn3_dsp::{Delay, Hold, Smoothed, StepTable};
use vxn3_params::{COUNT, DEFAULTS, Global, KIT_VALUES, Param, Voice, VoiceParam, actions, meters};

use echo::Echo;
pub use notes::NoteMap;
pub use reverb::DIVISION_BEATS;
use reverb::Reverb;
use voice::VoiceState;
pub use voice::{LAYERS, SLOTS, SlotState, SlotView, level_gain};

/// The voices' latency, in samples: their DACs' holds and their drive's
/// oversampling. A hit's sound reaches the reverb this late, and its
/// gate opens then.
#[allow(clippy::cast_possible_truncation)]
pub const VOICES_LATENCY: u32 = (Hold::<LAYERS>::LATENCY + chain::Chain::LATENCY) as u32;

/// The engine's latency, in samples, at every sample rate: the voices'
/// and the bus's. The hosts are told it.
#[allow(clippy::cast_possible_truncation)]
pub const LATENCY: u32 = VOICES_LATENCY + bus::Bus::LATENCY as u32;

/// The most samples rendered at once; longer host blocks are split.
pub const BLOCK: usize = 64;

/// The channels a host hands for every output: the main pair, a pair
/// for each voice, then the effects' pair.
pub const OUTPUT_CHANNELS: usize = 2 + 2 * Voice::ALL.len() + 2;

/// How fast the master level glides.
const SMOOTH_MS: f32 = 5.0;

/// The drum machine. Build it with [`Drums::new`] at the host's sample
/// rate, off the audio thread.
#[derive(Debug)]
pub struct Drums {
    sample_rate: f32,
    /// Every parameter's value, by index, as the host last set it.
    values: [f32; COUNT],
    notes: NoteMap,
    /// The latest note-on, mapped or not, for the editor's learn.
    last_note: LastNote,
    voices: [VoiceState; Voice::ALL.len()],
    reverb: Reverb,
    echo: Echo,
    bus: bus::Bus,
    master: Smoothed,
    /// The DACs' step, for this sample rate.
    table: StepTable,
    left: [f32; BLOCK],
    right: [f32; BLOCK],
    /// The voices' sends, summed.
    send: [f32; BLOCK],
    /// The voices' echo sends, summed.
    echo_send: [f32; BLOCK],
    /// The reverb's and echo's returns, this block: left, right.
    fx: [[f32; BLOCK]; 2],
    /// The effects' output's delay, as a voice's.
    fx_delays: [Delay; 2],
    /// How many samples the effects' output has been silent.
    fx_quiet: usize,
    /// A voice's layers' sums, while it renders.
    layers: [[f32; BLOCK]; LAYERS],
    /// Whether the host's transport was playing last block.
    playing: bool,
    /// Each meter's peak since [`Engine::meters`] last took them.
    meters: [[f32; 2]; meters::COUNT],
    /// Each voice's own output, this block: left, right.
    outs: [[[f32; BLOCK]; 2]; Voice::ALL.len()],
    /// Each voice's own output's delay, the bus's latency, so it lines up
    /// with the main output.
    out_delays: [[Delay; 2]; Voice::ALL.len()],
    /// How many samples each voice's own output has been silent: past the
    /// delay's length, its delay holds nothing and is left alone.
    out_quiet: [usize; Voice::ALL.len()],
}

impl Drop for Drums {
    /// The ROM released: the last engine to go stops its generator if
    /// it's still running ([`rom::Rom::release`]). A host drops its engine
    /// off the audio thread.
    fn drop(&mut self) {
        rom::Rom::release();
    }
}

impl Drums {
    /// An engine at `sample_rate`, every parameter at its default. It
    /// starts the ROM's generation on a thread of its own and doesn't
    /// wait: until [`rom_ready`](Self::rom_ready), hits play without
    /// their PCM layers.
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        rom::Rom::load();
        let values = DEFAULTS;
        let mut e = Self {
            sample_rate,
            values,
            notes: NoteMap::new(&values),
            last_note: LastNote::new(),
            voices: Voice::ALL.map(|v| VoiceState::new(v, &values, sample_rate)),
            reverb: Reverb::new(&values, sample_rate),
            echo: Echo::new(&values, sample_rate),
            bus: bus::Bus::new(&values, sample_rate),
            master: Smoothed::new(
                master_gain(values[Param::Global(Global::Master).slot()]),
                SMOOTH_MS,
                sample_rate,
            ),
            table: StepTable::for_rate(sample_rate),
            left: [0.0; BLOCK],
            right: [0.0; BLOCK],
            send: [0.0; BLOCK],
            echo_send: [0.0; BLOCK],
            fx: [[0.0; BLOCK]; 2],
            fx_delays: [Delay::new(bus::Bus::LATENCY), Delay::new(bus::Bus::LATENCY)],
            fx_quiet: usize::MAX,
            layers: [[0.0; BLOCK]; LAYERS],
            playing: false,
            meters: [[0.0; 2]; meters::COUNT],
            outs: [[[0.0; BLOCK]; 2]; Voice::ALL.len()],
            out_delays: std::array::from_fn(|_| {
                [Delay::new(bus::Bus::LATENCY), Delay::new(bus::Bus::LATENCY)]
            }),
            out_quiet: [usize::MAX; Voice::ALL.len()],
        };
        e.hear();
        e
    }

    /// Which voices mute and solo let through: a voice is heard unless
    /// muted, and while any voice is soloed only the soloed ones are.
    fn hear(&mut self) {
        let heard = vxn3_params::heard(|p| self.values[p.slot()]);
        for (voice, heard) in self.voices.iter_mut().zip(heard) {
            voice.set_heard(heard);
        }
    }

    /// An engine as [`new`](Self::new) builds it, once the ROM is
    /// loaded: for tests and offline renders, never the audio thread.
    #[must_use]
    pub fn loaded(sample_rate: f32) -> Self {
        rom::Rom::get();
        Self::new(sample_rate)
    }

    /// Whether the ROM is loaded, so hits play their PCM layers: for the
    /// editor. Never blocks.
    #[must_use]
    pub fn rom_ready() -> bool {
        rom::Rom::ready().is_some()
    }

    /// The sample rate it was built for.
    #[must_use]
    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    /// Set a control, a parameter or a kit's: what a host's parameter
    /// change does, and how a kit's values are played. Tests and offline
    /// renders set a kit's controls here directly.
    pub fn set(&mut self, p: Param, value: f32) {
        self.values[p.slot()] = value;
        match p {
            Param::Global(Global::Master) => self.master.set(master_gain(value)),
            Param::Global(Global::Kit) => self.kit_wide(value),
            // Degrade (0038): every voice's machine, and the return's DAC.
            Param::Global(Global::Degrade) => {
                for v in &mut self.voices {
                    v.set_degradation(value);
                }
                self.reverb.set(Global::Degrade, value, &self.values);
            }
            Param::Global(Global::Modern) => {
                for v in &mut self.voices {
                    v.set_modern(value >= 0.5);
                }
                self.reverb.set(Global::Modern, value, &self.values);
            }
            Param::Voice(v, VoiceParam::Kit) => {
                self.kit(v, value);
                self.voices[v.position()].set_kit(value);
            }
            Param::Voice(_, VoiceParam::Note | VoiceParam::PitchChannel) => {
                self.notes.rebuild(&self.values);
            }
            Param::Voice(_, VoiceParam::Mute | VoiceParam::Solo) => self.hear(),
            Param::Voice(v, vp) => self.voices[v.position()].set(vp, value),
            Param::Global(g) => {
                self.reverb.set(g, value, &self.values);
                self.echo.set(g, value);
                self.bus.set(g, value);
            }
        }
    }

    /// Kit `value`'s values for `voice`'s kit controls (ADR 0002 §2):
    /// those that differ are set, so a change mid-note glides where
    /// its controls do.
    fn kit(&mut self, voice: Voice, value: f32) {
        let kit = &KIT_VALUES[kit_position(value)];
        for q in VoiceParam::ALL {
            let p = Param::Voice(voice, q);
            if q.is_kit() && self.values[p.slot()].to_bits() != kit[p.slot()].to_bits() {
                self.set(p, kit[p.slot()]);
            }
        }
    }

    /// Kit `value`'s values for the kit-wide controls: the machine's
    /// Kit (ADR 0002 §2).
    fn kit_wide(&mut self, value: f32) {
        let kit = &KIT_VALUES[kit_position(value)];
        for g in Global::ALL {
            let p = Param::Global(g);
            if g.is_kit() && self.values[p.slot()].to_bits() != kit[p.slot()].to_bits() {
                self.set(p, kit[p.slot()]);
            }
        }
    }

    /// A parameter's value, as last set.
    #[must_use]
    pub fn value(&self, param: Param) -> f32 {
        self.values[param.slot()]
    }

    /// A voice's slots.
    #[must_use]
    pub fn slots(&self, voice: Voice) -> [SlotView; SLOTS] {
        self.voices[voice.position()].slots()
    }

    /// Play `voice` at `velocity` (`0..=1`), as a note mapped to it would.
    pub fn hit(&mut self, voice: Voice, velocity: f32) {
        self.strike(voice, velocity, None);
    }

    /// Play `voice` at `velocity` with its body at MIDI note `key`'s
    /// pitch, as a note on its Pitch Channel would (ADR 0004).
    pub fn pitched(&mut self, voice: Voice, velocity: f32, key: u8) {
        self.strike(voice, velocity, Some(key));
    }

    /// Play `voice`, pitched to `key` if given.
    fn strike(&mut self, voice: Voice, velocity: f32, key: Option<u8>) {
        // It chokes the other voices in its group, never itself.
        let group = self.voices[voice.position()].group();
        if group != 0 {
            for (i, v) in self.voices.iter_mut().enumerate() {
                if i != voice.position() && v.group() == group {
                    v.choke();
                }
            }
        }
        let v = &mut self.voices[voice.position()];
        match key {
            Some(key) => v.pitched(velocity, key),
            None => v.hit(velocity),
        }
        // A voice that sends keys the gate, which opens with its sound.
        if v.sends() {
            self.reverb.trigger(VOICES_LATENCY, v.softness());
        }
    }

    /// The reverb gate's gain at the last sample rendered (`0..=1`).
    #[must_use]
    pub fn gate(&self) -> f32 {
        self.reverb.gate()
    }

    /// The gate's hold now, in ms: Gate Hold, or Gate Division at the
    /// host's tempo.
    #[must_use]
    pub fn gate_hold_ms(&self) -> f32 {
        self.reverb.hold_ms()
    }

    /// Whether `voice` plays in the main mix (To Main).
    fn to_main(&self, voice: Voice) -> bool {
        self.values[Param::Voice(voice, VoiceParam::Main).slot()] >= 0.5
    }

    /// Render `left` and `right` (the same length, at most [`BLOCK`]).
    /// `n` samples into `left` and `right`, and the effects' into `fx`;
    /// with `apart`, each voice's own into `outs` too.
    fn render(&mut self, n: usize, apart: bool) {
        let mains = Voice::ALL.map(|v| self.to_main(v));
        let fx_main = self.values[Param::Global(Global::FxMain).slot()] >= 0.5;
        let (left, right) = (&mut self.left[..n], &mut self.right[..n]);
        let send = &mut self.send[..n];
        let echo = &mut self.echo_send[..n];
        left.fill(0.0);
        right.fill(0.0);
        send.fill(0.0);
        echo.fill(0.0);
        for ((v, [ol, or]), main) in self.voices.iter_mut().zip(&mut self.outs).zip(mains) {
            if apart || !main {
                // Rendered alone, then added: the sum is the same, bit for
                // bit, as each voice added in turn.
                let (ol, or) = (&mut ol[..n], &mut or[..n]);
                ol.fill(0.0);
                or.fill(0.0);
                v.render(
                    ol,
                    or,
                    [&mut *send, &mut *echo],
                    &mut self.layers,
                    &self.table,
                );
                if main {
                    for (s, x) in left.iter_mut().zip(&*ol) {
                        *s += x;
                    }
                    for (s, x) in right.iter_mut().zip(&*or) {
                        *s += x;
                    }
                }
            } else {
                v.render(
                    left,
                    right,
                    [&mut *send, &mut *echo],
                    &mut self.layers,
                    &self.table,
                );
            }
        }
        let [fl, fr] = &mut self.fx;
        let (fl, fr) = (&mut fl[..n], &mut fr[..n]);
        fl.fill(0.0);
        fr.fill(0.0);
        self.reverb.render(send, fl, fr, &self.table);
        self.echo.render(echo, fl, fr);
        if fx_main {
            for (s, x) in left.iter_mut().zip(&*fl) {
                *s += x;
            }
            for (s, x) in right.iter_mut().zip(&*fr) {
                *s += x;
            }
        }
        self.bus.process(left, right);
        // The meters, each the largest since the editor last took them.
        let mut raise = |n: usize, peak: [f32; 2]| {
            let m = &mut self.meters[n];
            *m = [m[0].max(peak[0]), m[1].max(peak[1])];
        };
        for (v, voice) in self.voices.iter_mut().zip(Voice::ALL) {
            raise(meters::voice(voice), v.take_peak());
        }
        raise(meters::RETURN, self.reverb.take_peak());
        raise(meters::ECHO, self.echo.take_peak());
        let (input, reduction) = self.bus.take_meters();
        raise(meters::BUS_IN, input);
        raise(meters::GAIN_REDUCTION, reduction);
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            let g = self.master.tick();
            *l *= g;
            *r *= g;
        }
    }
}

impl Drums {
    /// Each voice's own output, then the effects', this block's `n`
    /// samples, through its delay into its pair of `channels` from `at`;
    /// the channels past them silent.
    fn write_outs(&mut self, channels: &mut [&mut [f32]], at: usize, n: usize) {
        let (pairs, rest) = channels.split_at_mut(2 * Voice::ALL.len());
        let (fx, rest) = rest.split_at_mut(2);
        for c in rest {
            c[at..at + n].fill(0.0);
        }
        for (((pair, out), delays), quiet) in pairs
            .chunks_exact_mut(2)
            .zip(&self.outs)
            .zip(&mut self.out_delays)
            .zip(&mut self.out_quiet)
        {
            write_pair(pair, out, delays, quiet, at, n);
        }
        write_pair(fx, &self.fx, &mut self.fx_delays, &mut self.fx_quiet, at, n);
    }
}

/// `out`'s `n` samples through `delays` into `pair` from `at`. A pair
/// silent longer than its delay writes silence and leaves the delay be.
fn write_pair(
    pair: &mut [&mut [f32]],
    out: &[[f32; BLOCK]; 2],
    delays: &mut [Delay; 2],
    quiet: &mut usize,
    at: usize,
    n: usize,
) {
    let silent = out.iter().all(|c| c[..n].iter().all(|&x| x == 0.0));
    *quiet = if silent { quiet.saturating_add(n) } else { 0 };
    if *quiet > bus::Bus::LATENCY + n {
        for c in pair {
            c[at..at + n].fill(0.0);
        }
        return;
    }
    for ((c, o), d) in pair.iter_mut().zip(out).zip(delays.iter_mut()) {
        for (y, &x) in c[at..at + n].iter_mut().zip(&o[..n]) {
            *y = d.tick(x);
        }
    }
}

/// A Kit parameter's value as a kit's position.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn kit_position(value: f32) -> usize {
    (value.round().max(0.0) as usize).min(KIT_VALUES.len() - 1)
}

/// Master Level's dB as a gain: its whole range sounds.
fn master_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

impl Engine for Drums {
    fn set_param(&mut self, index: ParamIndex, value: f32) {
        if let Some(p) = Param::from_index(index) {
            self.set(p, value);
        }
    }

    fn transport(&mut self, transport: &Transport) {
        // Transport start: Variation's draws begin again (0030).
        if transport.playing && !self.playing {
            for v in &mut self.voices {
                v.reseed();
            }
        }
        self.playing = transport.playing;
        self.reverb.set_tempo(transport.tempo);
        self.echo.set_tempo(transport.tempo);
    }

    fn note(&mut self, event: NoteEvent) {
        if let NoteEvent::On {
            channel,
            key,
            velocity,
        } = event
        {
            // Learn hears every note, the map's or not.
            self.last_note.on(key);
            let notes = self.notes;
            // A pitched channel plays its voices at the note's pitch, and
            // nothing from the map (ADR 0004 §1).
            if notes.is_pitched(channel) {
                for v in notes.pitched(channel) {
                    self.pitched(v, velocity, key);
                }
            } else {
                for v in notes.voices(key) {
                    self.hit(v, velocity);
                }
            }
        }
    }

    fn action(&mut self, id: u16, value: f32) {
        // An audition pad: its own voice, whatever the note map says,
        // and not a note, so learn doesn't hear it.
        if let Some(voice) = actions::auditioned(id) {
            self.hit(voice, value.clamp(0.0, 1.0));
        }
    }

    fn meters(&mut self, report: &mut dyn FnMut(usize, [f32; 2])) {
        for (n, m) in self.meters.iter_mut().enumerate() {
            report(n, std::mem::take(m));
        }
    }

    fn values(&mut self, report: &mut dyn FnMut(usize, f32)) {
        report(vxn3_params::LAST_NOTE_VALUE, self.last_note.value());
        // Each voice's hits, for its tab's lamp.
        for (voice, state) in Voice::ALL.into_iter().zip(&self.voices) {
            #[allow(clippy::cast_precision_loss)]
            let hits = (state.hits() % vxn3_params::HITS_WRAP) as f32;
            report(vxn3_params::hits_value(voice), hits);
        }
    }

    fn process(&mut self, channels: &mut [&mut [f32]]) {
        let len = channels.first().map_or(0, |c| c.len());
        let apart = channels.len() >= OUTPUT_CHANNELS;
        let mut at = 0;
        while at < len {
            let n = BLOCK.min(len - at);
            self.render(n, apart);
            match channels {
                [] => {}
                [mono] => {
                    for ((o, l), r) in mono[at..at + n].iter_mut().zip(&self.left).zip(&self.right)
                    {
                        *o = 0.5 * (l + r);
                    }
                }
                [l, r, rest @ ..] => {
                    l[at..at + n].copy_from_slice(&self.left[..n]);
                    r[at..at + n].copy_from_slice(&self.right[..n]);
                    if apart {
                        self.write_outs(rest, at, n);
                    } else {
                        for c in rest {
                            c[at..at + n].fill(0.0);
                        }
                    }
                }
            }
            at += n;
        }
    }

    fn reset(&mut self) {
        for v in &mut self.voices {
            v.reset();
        }
        for d in self.out_delays.iter_mut().flatten() {
            d.clear();
        }
        self.out_quiet = [usize::MAX; Voice::ALL.len()];
        for d in &mut self.fx_delays {
            d.clear();
        }
        self.fx_quiet = usize::MAX;
        self.reverb.reset();
        self.echo.reset();
        self.bus.reset();
        self.master.snap(self.master.target());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    fn on(key: u8) -> NoteEvent {
        NoteEvent::On {
            channel: 9,
            key,
            velocity: 0.8,
        }
    }

    fn states(e: &Drums, v: Voice) -> Vec<SlotState> {
        e.slots(v).iter().map(|s| s.state).collect()
    }

    fn run(e: &mut Drums, samples: usize) {
        let (mut l, mut r) = (vec![0.0; samples], vec![0.0; samples]);
        e.process(&mut [&mut l, &mut r]);
    }

    #[test]
    fn an_audition_plays_its_voice_alone_and_learn_hears_nothing() {
        let mut e = Drums::loaded(SR);
        let before = e.last_note.value();
        e.action(actions::audition(Voice::Clap), 0.7);
        let s = e.slots(Voice::Clap);
        assert_eq!(s[0].state, SlotState::Sounding);
        assert_eq!((s[0].hit, s[0].velocity), (1, 0.7));
        for v in Voice::ALL.into_iter().filter(|&v| v != Voice::Clap) {
            assert!(states(&e, v).iter().all(|&s| s == SlotState::Idle), "{v:?}");
        }
        assert_eq!(e.last_note.value().to_bits(), before.to_bits());
        // Past the voices, nothing.
        e.action(actions::audition(Voice::Tambourine) + 1, 1.0);
        assert_eq!(e.slots(Voice::Clap)[1].state, SlotState::Idle);
    }

    #[test]
    fn each_voice_reports_its_hits_for_its_lamp() {
        let mut e = Drums::loaded(SR);
        let values = |e: &mut Drums| {
            let mut v = [0.0f32; 16];
            e.values(&mut |n, x| v[n] = x);
            v
        };
        let snare = vxn3_params::hits_value(Voice::Snare);
        let kick = vxn3_params::hits_value(Voice::Kick);
        assert_eq!((values(&mut e)[snare], values(&mut e)[kick]), (0.0, 0.0));
        e.note(on(38));
        e.action(actions::audition(Voice::Snare), 1.0);
        let v = values(&mut e);
        assert_eq!((v[snare], v[kick]), (2.0, 0.0));
    }

    #[test]
    fn a_note_plays_its_voices_next_slot() {
        let mut e = Drums::loaded(SR);
        e.note(on(38));
        let s = e.slots(Voice::Snare);
        assert_eq!(s[0].state, SlotState::Sounding);
        assert_eq!((s[0].hit, s[0].velocity), (1, 0.8));
        assert!(
            e.slots(Voice::Kick)
                .iter()
                .all(|s| s.state == SlotState::Idle)
        );
        e.note(on(60));
        assert!(
            Voice::ALL
                .iter()
                .filter(|&&v| v != Voice::Snare)
                .all(|&v| e.slots(v).iter().all(|s| s.state == SlotState::Idle))
        );
    }

    #[test]
    fn two_hits_overlap_and_a_third_fades_the_oldest() {
        use SlotState::{Fading, Idle, Sounding};
        let mut e = Drums::loaded(SR);
        e.note(on(38));
        run(&mut e, 480);
        e.note(on(38));
        assert_eq!(states(&e, Voice::Snare), [Sounding, Sounding, Idle]);
        run(&mut e, 480);
        e.note(on(38));
        assert_eq!(states(&e, Voice::Snare), [Fading, Sounding, Sounding]);
        let hits: Vec<u32> = e.slots(Voice::Snare).iter().map(|s| s.hit).collect();
        assert_eq!(hits, [1, 2, 3]);
        // 2 ms at 48 kHz: 96 samples.
        run(&mut e, 95);
        assert_eq!(states(&e, Voice::Snare)[0], Fading);
        run(&mut e, 1);
        assert_eq!(states(&e, Voice::Snare), [Idle, Sounding, Sounding]);
        // The fourth hit fades the second and takes the first slot.
        e.note(on(38));
        assert_eq!(states(&e, Voice::Snare), [Sounding, Fading, Sounding]);
    }

    #[test]
    fn hits_closer_than_the_fade_cut_the_fading_slot() {
        use SlotState::{Fading, Sounding};
        let mut e = Drums::loaded(SR);
        for _ in 0..3 {
            e.note(on(38));
        }
        e.note(on(38));
        // The fourth took the fading slot; the second now fades.
        let s = e.slots(Voice::Snare);
        assert_eq!(s.map(|s| s.state), [Sounding, Fading, Sounding]);
        assert_eq!(s.map(|s| s.hit), [4, 2, 3]);
    }

    /// Samples until the voice's first slot falls idle.
    fn lifetime(e: &mut Drums, voice: Voice) -> usize {
        let mut n = 0;
        while e.slots(voice)[0].state != SlotState::Idle {
            run(e, 1);
            n += 1;
        }
        n
    }

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn a_hit_ends_when_its_longest_layer_decays() {
        // A decay is to −60 dB; a layer ends at −100 dB, 5/3 as long.
        let ms_to_end = |ms: f32| ms * 0.001 * SR * 100.0 / 60.0;
        let p = |v| Param::Voice(Voice::Claves, v);
        // Claves: body 40 ms, noise and PCM off.
        let mut e = Drums::loaded(SR);
        e.note(on(75));
        let n = lifetime(&mut e, Voice::Claves);
        assert!((n as f32 - ms_to_end(40.0)).abs() < 2.0, "{n}");
        // The noise on and longer.
        let mut e = Drums::loaded(SR);
        e.set(p(VoiceParam::NoiseLevel), -12.0);
        e.set(p(VoiceParam::NoiseDecay), 100.0);
        e.set(p(VoiceParam::Snappy), 0.5);
        e.note(on(75));
        let n = lifetime(&mut e, Voice::Claves);
        assert!((n as f32 - ms_to_end(100.0)).abs() < 2.0, "{n}");
        // The PCM layer on, its decay long: the ROM sound's length,
        // exactly (rate 1 at 48 kHz). Its decay short: that.
        let rim = rom::Rom::get().sound(2, 1, 0).len;
        for (decay, want) in [(5_000.0, rim as f32), (40.0, ms_to_end(40.0))] {
            let mut e = Drums::loaded(SR);
            e.set(p(VoiceParam::PcmLevel), -12.0);
            e.set(p(VoiceParam::PcmHit), 2.0);
            e.set(p(VoiceParam::PcmDecay), decay);
            // The middle layer whatever the note's velocity.
            e.set(p(VoiceParam::Accent), 0.0);
            e.note(on(75));
            let n = lifetime(&mut e, Voice::Claves);
            assert!((n as f32 - want).abs() < 2.0, "{n} against {want}");
        }
    }

    #[test]
    fn layers_off_render_zeros_bit_exactly() {
        // The voices with no body, their noise and PCM off.
        use vxn3_params::def::{Body, VOICES};
        let mut e = Drums::loaded(SR);
        e.set(Param::Global(Global::Master), 6.0);
        for v in Voice::ALL
            .into_iter()
            .filter(|v| matches!(VOICES[v.position()].body, Body::None))
        {
            e.set(Param::Voice(v, VoiceParam::Pan), 0.7);
            e.set(Param::Voice(v, VoiceParam::NoiseLevel), -60.0);
            e.set(Param::Voice(v, VoiceParam::PcmLevel), -60.0);
            e.hit(v, 1.0);
        }
        for len in [1, 63, 64, 65, 1000] {
            let (mut l, mut r) = (vec![1.0; len], vec![-1.0; len]);
            e.process(&mut [&mut l, &mut r]);
            assert!(l.iter().chain(&r).all(|s| s.to_bits() == 0), "{len}");
            let mut m = vec![1.0; len];
            e.process(&mut [&mut m]);
            assert!(m.iter().all(|s| s.to_bits() == 0), "{len}");
        }
    }

    #[test]
    fn it_starts_at_the_defaults_and_keeps_parameters_by_their_typed_names() {
        let mut e = Drums::loaded(SR);
        let p = Param::Voice(Voice::Kick, VoiceParam::Note);
        assert!((e.value(p) - 36.0).abs() < f32::EPSILON);
        let p = Param::Voice(Voice::Claves, VoiceParam::BodyDecay);
        e.set(p, 40.0);
        assert!((e.value(p) - 40.0).abs() < f32::EPSILON);
        e.set_param(ParamIndex(u32::MAX), 1.0);
    }

    fn last_note(e: &mut Drums) -> f32 {
        let mut seen = None;
        e.values(&mut |n, v| {
            if n == vxn3_params::LAST_NOTE_VALUE {
                seen = Some(v);
            }
        });
        seen.expect("the engine reports its last note")
    }

    #[test]
    fn notes_outside_the_map_play_nothing_but_reach_learn() {
        let mut e = Drums::loaded(SR);
        let before = last_note(&mut e);
        e.note(on(60));
        for v in Voice::ALL {
            assert!(states(&e, v).iter().all(|s| *s == SlotState::Idle), "{v:?}");
        }
        let after = last_note(&mut e);
        assert_ne!(after.to_bits(), before.to_bits());
        assert_eq!(LastNote::key(after), 60);
        // The same key again is a new note.
        e.note(on(60));
        assert_ne!(last_note(&mut e).to_bits(), after.to_bits());
    }

    /// Every meter's reading, taken as a host does after a block.
    fn take_meters(e: &mut Drums) -> [[f32; 2]; meters::COUNT] {
        let mut seen = [[f32::NAN; 2]; meters::COUNT];
        e.meters(&mut |n, m| seen[n] = m);
        seen
    }

    /// A reading's bits, to compare exactly.
    fn bits(m: [f32; 2]) -> [u32; 2] {
        m.map(f32::to_bits)
    }

    /// Process `samples`, keeping the output's peak per side.
    fn run_peak(e: &mut Drums, samples: usize) -> [f32; 2] {
        let (mut l, mut r) = (vec![0.0; samples], vec![0.0; samples]);
        e.process(&mut [&mut l, &mut r]);
        let peak = |c: &[f32]| c.iter().fold(0f32, |m, s| m.max(s.abs()));
        [peak(&l), peak(&r)]
    }

    #[test]
    fn a_voice_alone_meters_what_it_adds_to_the_bus() {
        // Claves panned hard left, no send: the bus's input is the voice.
        let mut e = Drums::loaded(SR);
        let p = |v| Param::Voice(Voice::Claves, v);
        e.set(p(VoiceParam::Pan), -1.0);
        e.set(Param::Global(Global::BusMix), 0.0);
        e.note(on(75));
        let out = run_peak(&mut e, 4_800);
        let m = take_meters(&mut e);
        let claves = m[meters::voice(Voice::Claves)];
        assert!(claves[0] > 0.01, "{claves:?}");
        assert_eq!(claves[1].to_bits(), 0, "hard left: nothing right");
        // The bus's input is that voice and nothing else; at Bus Mix 0
        // and Master 0 dB the output is the input, late.
        assert_eq!(bits(m[meters::BUS_IN]), bits(claves));
        assert_eq!(bits(out), bits(claves));
        for v in Voice::ALL.into_iter().filter(|&v| v != Voice::Claves) {
            assert_eq!(bits(m[meters::voice(v)]), [0; 2], "{v:?}");
        }
        assert_eq!(bits(m[meters::RETURN]), [0; 2], "no send, no return");
        // Taken: the next block's reading starts again.
        run(&mut e, 64);
        let again = take_meters(&mut e);
        assert!(again[meters::voice(Voice::Claves)][0] < claves[0]);
    }

    #[test]
    fn mute_and_solo_silence_a_voice_its_send_and_its_meter() {
        let mut e = Drums::loaded(SR);
        let set = |e: &mut Drums, v, p, on: bool| {
            e.set(Param::Voice(v, p), if on { 1.0 } else { 0.0 });
        };
        // Snare (which sends) and claves, hit together; the meters say
        // which were heard.
        let heard = |e: &mut Drums| {
            take_meters(e);
            e.note(on(38));
            e.note(on(75));
            run(e, 9_600);
            let m = take_meters(e);
            let loud = |x: [f32; 2]| x[0] > 1e-3;
            (
                loud(m[meters::voice(Voice::Snare)]),
                loud(m[meters::voice(Voice::Claves)]),
                loud(m[meters::RETURN]),
            )
        };
        assert_eq!(heard(&mut e), (true, true, true));
        set(&mut e, Voice::Snare, VoiceParam::Mute, true);
        run(&mut e, 48_000);
        // Muted, the snare neither sounds nor keys the reverb.
        assert_eq!(heard(&mut e), (false, true, false));
        set(&mut e, Voice::Snare, VoiceParam::Mute, false);
        set(&mut e, Voice::Claves, VoiceParam::Solo, true);
        run(&mut e, 48_000);
        assert_eq!(heard(&mut e), (false, true, false));
        // Soloed too, the snare joins; muting a soloed voice silences it.
        set(&mut e, Voice::Snare, VoiceParam::Solo, true);
        set(&mut e, Voice::Claves, VoiceParam::Mute, true);
        run(&mut e, 48_000);
        assert_eq!(heard(&mut e), (true, false, true));
        set(&mut e, Voice::Snare, VoiceParam::Solo, false);
        set(&mut e, Voice::Claves, VoiceParam::Solo, false);
        set(&mut e, Voice::Claves, VoiceParam::Mute, false);
        run(&mut e, 48_000);
        assert_eq!(heard(&mut e), (true, true, true));
    }

    #[test]
    fn the_return_meters_the_reverb_it_adds() {
        // The snare sends 0.3 by default.
        let mut e = Drums::loaded(SR);
        e.note(on(38));
        run(&mut e, 9_600);
        let m = take_meters(&mut e);
        let ret = m[meters::RETURN];
        assert!(ret[0] > 1e-3 && ret[1] > 1e-3, "{ret:?}");
        // The voice and the return reach the bus together.
        let snare = m[meters::voice(Voice::Snare)];
        for side in 0..2 {
            assert!(m[meters::BUS_IN][side] <= snare[side] + ret[side] + 1e-6);
            assert!(m[meters::BUS_IN][side] >= snare[side].max(ret[side]) * 0.5);
        }
    }

    #[test]
    fn the_echo_repeats_a_sending_voice_after_its_time() {
        // Claves alone, no reverb send: at rest, no echo.
        let mut e = Drums::loaded(SR);
        let claves = |vp| Param::Voice(Voice::Claves, vp);
        e.set(claves(VoiceParam::Send), 0.0);
        e.note(on(75));
        run(&mut e, 48_000);
        assert_eq!(
            bits(take_meters(&mut e)[meters::ECHO]),
            [0; 2],
            "no send, no echo"
        );
        // Sent, the claves come back after Echo Time (250 ms), not before.
        e.set(claves(VoiceParam::EchoSend), 1.0);
        e.set(Param::Global(Global::EchoTime), 250.0);
        run(&mut e, 48_000);
        e.note(on(75));
        run(&mut e, 9_600);
        let early = take_meters(&mut e)[meters::ECHO];
        assert!(early[0] < 1e-4, "{early:?}");
        run(&mut e, 4_800);
        let back = take_meters(&mut e)[meters::ECHO];
        assert!(back[0] > 1e-2, "{back:?}");
        assert_eq!(bits([back[0]; 2]), bits(back), "mono");
        // Reset clears the tape.
        Engine::reset(&mut e);
        run(&mut e, 48_000);
        assert_eq!(bits(take_meters(&mut e)[meters::ECHO]), [0; 2]);
    }

    #[test]
    fn gain_reduction_reads_one_at_rest() {
        let mut e = Drums::loaded(SR);
        run(&mut e, 64);
        assert_eq!(
            bits(take_meters(&mut e)[meters::GAIN_REDUCTION]),
            bits([1.0, 1.0])
        );
    }

    #[test]
    fn a_new_note_moves_its_voice() {
        let mut e = Drums::loaded(SR);
        e.set(Param::Voice(Voice::Kick, VoiceParam::Note), 35.0);
        e.note(on(36));
        assert_eq!(e.slots(Voice::Kick)[0].state, SlotState::Idle);
        e.note(on(35));
        assert_eq!(e.slots(Voice::Kick)[0].state, SlotState::Sounding);
    }
}
