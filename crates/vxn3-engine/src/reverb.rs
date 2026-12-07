//! The gated reverb (ADR 0001 §6): the voices' sends summed into one
//! mono bus, a reverb, a pre-gate compressor and the gate, keyed by the
//! hits of the voices that send, so the user routes nothing.
//!
//! The reverb itself is a placeholder Schroeder network until the
//! non-linear program (0017); the return's filters, width and
//! degradation come with 0019. The return goes to both sides equally.

use vxn3_dsp::Smoothed;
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

    fn tick(&mut self, x: f32) -> f32 {
        if self.amount <= 0.0 {
            return x;
        }
        let a = x.abs();
        let c = if a > self.env {
            self.attack
        } else {
            self.release
        };
        self.env += (a - self.env) * c;
        let db = 20.0 * self.env.max(1e-9).log10();
        x * 10f32.powf(self.gain_db(db) / 20.0)
    }

    fn reset(&mut self) {
        self.env = 0.0;
    }
}

/// A delay line of a fixed length, allocated once.
#[derive(Clone, Debug)]
struct Delay {
    buf: Vec<f32>,
    at: usize,
}

impl Delay {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    fn new(ms: f32, sample_rate: f32) -> Self {
        Self {
            buf: vec![0.0; ((ms * 0.001 * sample_rate).round() as usize).max(1)],
            at: 0,
        }
    }

    /// The sample `len` ago.
    fn out(&self) -> f32 {
        self.buf[self.at]
    }

    fn push(&mut self, x: f32) {
        self.buf[self.at] = x;
        self.at = (self.at + 1) % self.buf.len();
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.at = 0;
    }
}

/// The placeholder reverb (until 0017): parallel feedback combs into
/// series all-passes.
#[derive(Clone, Debug)]
struct Diffuser {
    combs: [Delay; 4],
    allpasses: [Delay; 2],
}

impl Diffuser {
    const COMBS_MS: [f32; 4] = [29.7, 37.1, 41.1, 43.7];
    const ALLPASSES_MS: [f32; 2] = [5.0, 1.7];
    const FEEDBACK: f32 = 0.8;
    const ALLPASS: f32 = 0.7;

    fn new(sample_rate: f32) -> Self {
        Self {
            combs: Self::COMBS_MS.map(|ms| Delay::new(ms, sample_rate)),
            allpasses: Self::ALLPASSES_MS.map(|ms| Delay::new(ms, sample_rate)),
        }
    }

    fn tick(&mut self, x: f32) -> f32 {
        let mut y = 0.0;
        for c in &mut self.combs {
            let d = c.out();
            c.push(x + Self::FEEDBACK * d);
            y += d;
        }
        y *= 0.25;
        for a in &mut self.allpasses {
            let d = a.out();
            let v = y + Self::ALLPASS * d;
            a.push(v);
            y = d - Self::ALLPASS * v;
        }
        y
    }

    fn clear(&mut self) {
        for d in self.combs.iter_mut().chain(&mut self.allpasses) {
            d.clear();
        }
    }
}

/// The gated reverb.
#[derive(Clone, Debug)]
pub struct Reverb {
    sample_rate: f32,
    gate: Gate,
    comp: Compressor,
    diffuser: Diffuser,
    level: Smoothed,
    hold_ms: f32,
    sync: bool,
    division: usize,
    tempo: f64,
    /// Samples rendered so far: the stream's clock.
    now: u64,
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
}

impl Reverb {
    /// At rest, its settings from `values`.
    pub fn new(values: &[f32], sample_rate: f32) -> Self {
        let get = |g: Global| values[Param::Global(g).index().0 as usize];
        Self {
            sample_rate,
            gate: Gate::new(get(Global::GateRelease), sample_rate),
            comp: Compressor::new(get(Global::GateComp), sample_rate),
            diffuser: Diffuser::new(sample_rate),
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
            first: NONE,
            last: NONE,
            first_scale: 1.0,
            last_scale: 1.0,
            accent_hold: get(Global::AccentHold).clamp(0.0, 1.0),
        }
    }

    /// A global changed; those not the reverb's are ignored.
    pub fn set(&mut self, global: Global, value: f32) {
        match global {
            Global::GateHold => self.hold_ms = value,
            Global::GateSync => self.sync = value >= 0.5,
            Global::GateDivision => self.division = division(value),
            Global::GateRelease => self.gate.set_release(value, self.sample_rate),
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

    /// The hold, in ms: Gate Hold, or Gate Division at the tempo.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn hold_ms(&self) -> f32 {
        if self.sync {
            (DIVISION_BEATS[self.division] * 60_000.0 / self.tempo) as f32
        } else {
            self.hold_ms
        }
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
    pub fn render(&mut self, send: &[f32], left: &mut [f32], right: &mut [f32]) {
        for ((&x, l), r) in send.iter().zip(left.iter_mut()).zip(right.iter_mut()) {
            let now = self.now;
            self.now += 1;
            if now == self.first {
                self.gate.trigger(self.hold_samples(self.first_scale));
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
            let wet = self.comp.tick(self.diffuser.tick(x));
            let y = wet * self.gate.tick() * self.level.tick();
            *l += y;
            *r += y;
            if self.gate.phase == Phase::Closed {
                self.diffuser.clear();
                self.comp.reset();
            }
        }
    }

    /// Silence now.
    pub fn reset(&mut self) {
        self.gate.phase = Phase::Closed;
        self.gate.gain = 0.0;
        self.diffuser.clear();
        self.comp.reset();
        self.first = NONE;
        self.last = NONE;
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
