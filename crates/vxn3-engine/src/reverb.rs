//! The gated reverb (ADR 0001 §6): the voices' sends summed into one
//! mono bus, a reverb, a pre-gate compressor and the gate, keyed by the
//! hits of the voices that send, so the user routes nothing.
//!
//! Two programs: non-linear ([`NonLinear`], the default) and the plate
//! ([`Plate`]), gated alike. Each runs through the return
//! ([`Return`]: its DAC, high-pass, low-pass and width), then the
//! pre-gate compressor and the gate.

use crate::nonlinear::{MAX_SPAN_MS, NonLinear, Shape};
use crate::ret::Return;
use vxn3_dsp::{Plate, Smoothed, StepTable};
use vxn3_params::{Global, Param};

/// Beats per Gate Division step: 1/32 … 1/1, triplets at a third and
/// two thirds of a beat.
pub const DIVISION_BEATS: [f64; 8] = [0.125, 0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0, 2.0, 4.0];

/// The gate's opening ramp, so a tail still in the reverb doesn't click.
const ATTACK_MS: f32 = 1.0;

/// The pre-gate compressor: its threshold, its slope at full amount
/// (ratio 1 / (1 − slope)), its detector's times, and the share of the
/// reduction at the threshold's distance from 0 dBFS it makes up.
const COMP_THRESHOLD_DB: f32 = -40.0;
const COMP_SLOPE: f32 = 0.8;
const COMP_ATTACK_MS: f32 = 1.0;
const COMP_RELEASE_MS: f32 = 80.0;
const COMP_MAKEUP: f32 = 0.5;

/// The share of the hold a soft hit loses at Accent to Hold 1 and full
/// softness (ADR 0001 §8): a full-velocity hit holds for the hold as set.
const ACCENT_HOLD: f32 = 0.5;

/// A Reverb Mode change while the gate is open crossfades the programs
/// over this long.
const CROSSFADE_MS: f32 = 20.0;

/// The plate's decay across Reverb Density.
const PLATE_DECAY: (f32, f32) = (0.5, 0.9);

/// No pending trigger.
const NONE: u64 = u64::MAX;

/// How fast the return level glides.
const SMOOTH_MS: f32 = 5.0;

/// The gate's state.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Closed,
    /// Open: samples of hold still to run.
    Open(u32),
    /// Releasing from a gain, the release's position in `0..1`.
    Release(f32, f32),
}

/// The gate: open for the hold from each trigger (a ramp of
/// [`ATTACK_MS`] up), then a smoothstep release to silence.
#[derive(Clone, Copy, Debug)]
struct Gate {
    phase: Phase,
    gain: f32,
    attack_step: f32,
    release_step: f32,
}

impl Gate {
    fn new(release_ms: f32, sample_rate: f32) -> Self {
        let mut g = Self {
            phase: Phase::Closed,
            gain: 0.0,
            attack_step: 1.0 / (ATTACK_MS * 0.001 * sample_rate).max(1.0),
            release_step: 1.0,
        };
        g.set_release(release_ms, sample_rate);
        g
    }

    fn set_release(&mut self, ms: f32, sample_rate: f32) {
        self.release_step = 1.0 / (ms * 0.001 * sample_rate).max(1.0);
    }

    /// Open, or hold again from now, for `hold` samples.
    fn trigger(&mut self, hold: u32) {
        self.phase = Phase::Open(hold.max(1));
    }

    fn tick(&mut self) -> f32 {
        match self.phase {
            Phase::Closed => {}
            Phase::Open(left) => {
                self.gain = (self.gain + self.attack_step).min(1.0);
                self.phase = if left > 1 {
                    Phase::Open(left - 1)
                } else {
                    Phase::Release(self.gain, 0.0)
                };
            }
            Phase::Release(from, at) => {
                let at = at + self.release_step;
                if at >= 1.0 {
                    self.gain = 0.0;
                    self.phase = Phase::Closed;
                } else {
                    self.gain = from * (1.0 - at * at * (3.0 - 2.0 * at));
                    self.phase = Phase::Release(from, at);
                }
            }
        }
        self.gain
    }
}

/// A feed-forward compressor on the reverb before the gate: it holds
/// the tail up so the gate's cut is heard.
#[derive(Clone, Copy, Debug)]
struct Compressor {
    amount: f32,
    env: f32,
    attack: f32,
    release: f32,
}

impl Compressor {
    fn new(amount: f32, sample_rate: f32) -> Self {
        let coeff = |ms: f32| 1.0 - (-1.0 / (ms * 0.001 * sample_rate)).exp();
        Self {
            amount: amount.clamp(0.0, 1.0),
            env: 0.0,
            attack: coeff(COMP_ATTACK_MS),
            release: coeff(COMP_RELEASE_MS),
        }
    }

    /// The gain, in dB, for a detector level in dB.
    fn gain_db(&self, level_db: f32) -> f32 {
        let slope = COMP_SLOPE * self.amount;
        let over = (level_db - COMP_THRESHOLD_DB).max(0.0);
        slope * (COMP_MAKEUP * -COMP_THRESHOLD_DB - over)
    }

    /// The gain for the next sample, its detector fed `a` (the louder
    /// side's magnitude: the sides are compressed together).
    fn gain(&mut self, a: f32) -> f32 {
        if self.amount <= 0.0 {
            return 1.0;
        }
        let c = if a > self.env {
            self.attack
        } else {
            self.release
        };
        self.env += (a - self.env) * c;
        let db = 20.0 * self.env.max(1e-9).log10();
        10f32.powf(self.gain_db(db) / 20.0)
    }

    fn reset(&mut self) {
        self.env = 0.0;
    }
}

/// The gated reverb.
#[derive(Clone, Debug)]
pub struct Reverb {
    sample_rate: f32,
    gate: Gate,
    comp: Compressor,
    program: NonLinear,
    plate: Plate,
    ret: Return,
    /// The program playing; while `crossfade` is above 0, the other one
    /// fades out from that gain.
    plate_on: bool,
    crossfade: f32,
    crossfade_step: f32,
    /// The non-linear program's settings, taken when the gate opens from
    /// closed.
    shape: Shape,
    density: f32,
    release_ms: f32,
    level: Smoothed,
    hold_ms: f32,
    sync: bool,
    division: usize,
    tempo: f64,
    /// Samples rendered so far: the stream's clock.
    now: u64,
    /// The largest of each side's return since [`take_peak`](Self::take_peak).
    peak: [f32; 2],
    /// The first and last pending triggers, as stream times. A trigger
    /// waits the engine's latency, so it opens with the hit's sound;
    /// the hold is longer than that wait, so between those two the gate
    /// stays open and the last restarts its hold.
    first: u64,
    last: u64,
    /// Their holds' scales, from their hits' accents.
    first_scale: f32,
    last_scale: f32,
    /// Accent to Hold.
    accent_hold: f32,
    /// The hold's scale from the snare's Size macro.
    hold_scale: f32,
}

impl Reverb {
    /// At rest, its settings from `values`.
    pub fn new(values: &[f32], sample_rate: f32) -> Self {
        let get = |g: Global| values[Param::Global(g).index().0 as usize];
        Self {
            sample_rate,
            gate: Gate::new(get(Global::GateRelease), sample_rate),
            comp: Compressor::new(get(Global::GateComp), sample_rate),
            program: NonLinear::new(sample_rate),
            plate: Plate::new(plate_decay(get(Global::ReverbDensity)), sample_rate),
            ret: Return::new(values, sample_rate),
            plate_on: get(Global::ReverbMode) >= 0.5,
            crossfade: 0.0,
            crossfade_step: 1.0 / (CROSSFADE_MS * 0.001 * sample_rate),
            shape: shape(get(Global::ReverbShape)),
            density: get(Global::ReverbDensity),
            release_ms: get(Global::GateRelease),
            level: Smoothed::new(
                crate::level_gain(get(Global::ReturnLevel)),
                SMOOTH_MS,
                sample_rate,
            ),
            hold_ms: get(Global::GateHold),
            sync: get(Global::GateSync) >= 0.5,
            division: division(get(Global::GateDivision)),
            tempo: silkscreen_bridge::Transport::FALLBACK_TEMPO,
            now: 0,
            peak: [0.0; 2],
            first: NONE,
            last: NONE,
            first_scale: 1.0,
            last_scale: 1.0,
            accent_hold: get(Global::AccentHold).clamp(0.0, 1.0),
            hold_scale: crate::macros::hold_scale(values),
        }
    }

    /// A global changed (`values` holding every parameter's value, it
    /// included); those not the reverb's are ignored.
    pub fn set(&mut self, global: Global, value: f32, values: &[f32]) {
        self.ret.set(global, value, values);
        match global {
            Global::GateHold => self.hold_ms = value,
            Global::GateSync => self.sync = value >= 0.5,
            Global::GateDivision => self.division = division(value),
            Global::GateRelease => {
                self.release_ms = value;
                self.gate.set_release(value, self.sample_rate);
            }
            Global::ReverbShape => self.shape = shape(value),
            Global::ReverbDensity => {
                self.density = value;
                self.plate.set_decay(plate_decay(value));
            }
            Global::ReverbMode => self.set_mode(value >= 0.5),
            Global::GateComp => self.comp.amount = value.clamp(0.0, 1.0),
            Global::ReturnLevel => self.level.set(crate::level_gain(value)),
            Global::AccentHold => self.accent_hold = value.clamp(0.0, 1.0),
            _ => {}
        }
    }

    /// The host's tempo, for a synced hold; none (0 or less) is
    /// silkscreen's fallback.
    pub fn set_tempo(&mut self, bpm: f64) {
        self.tempo = if bpm > 0.0 {
            bpm
        } else {
            silkscreen_bridge::Transport::FALLBACK_TEMPO
        };
    }

    /// The hold, in ms: Gate Hold, or Gate Division at the tempo, scaled
    /// by the snare's Size.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn hold_ms(&self) -> f32 {
        let hold = if self.sync {
            (DIVISION_BEATS[self.division] * 60_000.0 / self.tempo) as f32
        } else {
            self.hold_ms
        };
        hold * self.hold_scale
    }

    /// The hold's scale (the snare's Size macro).
    pub fn set_hold_scale(&mut self, scale: f32) {
        self.hold_scale = scale;
    }

    /// The hold in samples, scaled.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn hold_samples(&self, scale: f32) -> u32 {
        (self.hold_ms() * scale * 0.001 * self.sample_rate).round() as u32
    }

    /// A sending voice was hit, its softness `soft` (0 at full
    /// velocity): the gate opens `delay` samples from the next sample
    /// rendered, when its sound arrives, and holds the shorter the
    /// softer the hit, by Accent to Hold.
    pub fn trigger(&mut self, delay: u32, soft: f32) {
        let at = self.now + u64::from(delay);
        let scale = 1.0 - ACCENT_HOLD * self.accent_hold * soft.clamp(0.0, 1.0);
        if self.first == NONE {
            self.first = at;
            self.first_scale = scale;
        }
        self.last = at;
        self.last_scale = scale;
    }

    /// The gate's gain at the last sample rendered, for tests and the
    /// editor.
    #[must_use]
    pub fn gate(&self) -> f32 {
        self.gate.gain
    }

    /// The return of `send` added to `left` and `right`. While the gate
    /// is closed nothing runs, and nothing passes.
    pub fn render(&mut self, send: &[f32], left: &mut [f32], right: &mut [f32], table: &StepTable) {
        for ((&x, l), r) in send.iter().zip(left.iter_mut()).zip(right.iter_mut()) {
            let now = self.now;
            self.now += 1;
            if now == self.first {
                let hold = self.hold_samples(self.first_scale);
                // From closed, the taps over this hold and the release;
                // while open they stay, so a retrigger doesn't jump.
                if self.gate.phase == Phase::Closed {
                    self.retap(hold);
                }
                self.gate.trigger(hold);
                if self.first == self.last {
                    (self.first, self.last) = (NONE, NONE);
                } else {
                    (self.first, self.first_scale) = (self.last, self.last_scale);
                }
            }
            if self.gate.phase == Phase::Closed {
                self.level.snap(self.level.target());
                continue;
            }
            let wet = self.wet(x);
            let (wl, wr) = self.ret.tick(wet, table);
            let g = self.comp.gain(wl.abs().max(wr.abs())) * self.gate.tick() * self.level.tick();
            let (rl, rr) = (wl * g, wr * g);
            *l += rl;
            *r += rr;
            self.peak[0] = self.peak[0].max(rl.abs());
            self.peak[1] = self.peak[1].max(rr.abs());
            if self.gate.phase == Phase::Closed {
                self.silence();
            }
        }
    }

    /// The largest of each side's return since the last take: its meter
    /// (ADR 0001 §7).
    pub fn take_peak(&mut self) -> [f32; 2] {
        std::mem::take(&mut self.peak)
    }

    /// Silence now.
    pub fn reset(&mut self) {
        self.gate.phase = Phase::Closed;
        self.gate.gain = 0.0;
        self.silence();
        self.first = NONE;
        self.last = NONE;
    }
}

impl Reverb {
    /// Reverb Mode: the plate or not. With the gate closed both programs
    /// are silent, so it's at once; open, a crossfade. A change back
    /// mid-crossfade turns it round from where it is.
    fn set_mode(&mut self, plate: bool) {
        if plate == self.plate_on {
            return;
        }
        self.plate_on = plate;
        self.crossfade = if self.gate.phase == Phase::Closed {
            0.0
        } else {
            1.0 - self.crossfade
        };
    }

    /// The playing program's output for `x`, and while crossfading the
    /// other's, faded out. The faded one is cleared when it's out, so it
    /// starts again from silence.
    #[inline]
    fn wet(&mut self, x: f32) -> (f32, f32) {
        let on = if self.plate_on {
            self.plate.tick(x)
        } else {
            self.program.tick(x)
        };
        if self.crossfade <= 0.0 {
            return on;
        }
        let off = if self.plate_on {
            self.program.tick(x)
        } else {
            self.plate.tick(x)
        };
        let out = self.crossfade;
        self.crossfade -= self.crossfade_step;
        if self.crossfade <= 0.0 {
            self.crossfade = 0.0;
            if self.plate_on {
                self.program.clear();
            } else {
                self.plate.clear();
            }
        }
        let inn = 1.0 - out;
        (on.0 * inn + off.0 * out, on.1 * inn + off.1 * out)
    }

    /// Both programs and the compressor silent, the crossfade over.
    fn silence(&mut self) {
        self.ret.reset();
        self.program.clear();
        self.plate.clear();
        self.crossfade = 0.0;
        self.comp.reset();
    }

    /// The program's taps over `hold` samples and the release.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn retap(&mut self, hold: u32) {
        let release = (self.release_ms * 0.001 * self.sample_rate).round() as usize;
        let longest = (MAX_SPAN_MS * 0.001 * self.sample_rate) as usize;
        let span = (hold as usize + release).min(longest);
        self.program.retap(span, self.density, self.shape);
    }
}

/// The plate's decay at Reverb Density `density`.
fn plate_decay(density: f32) -> f32 {
    PLATE_DECAY.0 + (PLATE_DECAY.1 - PLATE_DECAY.0) * density.clamp(0.0, 1.0)
}

/// Reverb Envelope's shape from its value.
fn shape(value: f32) -> Shape {
    if value >= 0.5 {
        Shape::Rising
    } else {
        Shape::Flat
    }
}

/// Gate Division's step from its value.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn division(value: f32) -> usize {
    (value.round().max(0.0) as usize).min(DIVISION_BEATS.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    #[test]
    fn the_compressor_makes_up_at_threshold_and_flattens_above() {
        let c = Compressor::new(1.0, SR);
        // At or below the threshold: the makeup, 16 dB.
        assert!((c.gain_db(-50.0) - 16.0).abs() < 1e-4);
        assert!((c.gain_db(COMP_THRESHOLD_DB) - 16.0).abs() < 1e-4);
        // 20 dB over comes out 4 dB over: 5:1.
        let out = -20.0 + c.gain_db(-20.0);
        assert!(
            (out - (COMP_THRESHOLD_DB + 4.0 + 16.0)).abs() < 1e-4,
            "{out}"
        );
        assert!(Compressor::new(0.0, SR).gain_db(-20.0).abs() < f32::EPSILON);
    }

    #[test]
    fn the_release_is_smooth_and_monotone() {
        let mut g = Gate::new(30.0, SR);
        g.trigger(100);
        for _ in 0..100 {
            g.tick();
        }
        assert!(matches!(g.phase, Phase::Release(..)));
        let n = 30.0 * 0.001 * SR;
        let mut last = g.gain;
        let mut steps = 0;
        while g.phase != Phase::Closed {
            let y = g.tick();
            assert!(y <= last);
            // A smoothstep's steepest slope: 1.5 per release.
            assert!(last - y <= 1.5 / n + 1e-6, "{}", last - y);
            last = y;
            steps += 1;
        }
        assert!((1440..=1441).contains(&steps), "{steps}");
    }
}
