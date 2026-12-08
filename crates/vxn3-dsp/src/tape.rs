//! A tape echo: a record head that saturates, a playback head behind it
//! whose distance wanders (wow, flutter and drift), and feedback from
//! the playback head to the record head through the losses of each
//! pass (a high-pass against low build-up, the tone's low-pass).
//!
//! The time glides, as a tape's speed does when it changes: the repeats
//! already on the tape bend in pitch rather than jump.

use crate::{Delay, Noise, OnePole, Oversampler4, Smoothed};

/// The longest time, in seconds.
pub const MAX_SECONDS: f32 = 1.0;
/// Wow's rate, its depth at full (a fraction of the time).
const WOW: (f32, f32) = (0.55, 0.006);
/// Flutter's.
const FLUTTER: (f32, f32) = (6.5, 0.0015);
/// Drift's depth at full, and its noise's low-pass.
const DRIFT: (f32, f32) = (0.003, 1.2);
/// How long a time change takes to glide, ms.
const GLIDE_MS: f32 = 180.0;
/// The feedback path's high-pass.
const LOW_CUT: f32 = 90.0;
/// The level, linear (−12 dBFS), that the playback returns at unity
/// whatever the drive: louder is squashed, quieter comes up.
const MAKEUP_REF: f32 = 0.25;

/// The record head's soft clip, `tanh`-like and bounded at ±1.
#[inline]
fn saturate(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// One tape echo, mono.
#[derive(Clone, Debug)]
pub struct TapeEcho {
    line: Delay,
    sample_rate: f32,
    /// The time, in samples.
    time: Smoothed,
    feedback: f32,
    /// The record head's input gain, linear.
    drive: f32,
    /// The playback's gain, after the loop, so drive changes the
    /// colour more than the level.
    makeup: f32,
    /// Wow, flutter and drift together, `0..=1`.
    wobble: f32,
    phases: [f32; 2],
    noise: Noise,
    drift: OnePole,
    low_cut: OnePole,
    tone: [OnePole; 2],
    /// The record head at 4×, or at the base rate.
    oversampler: Option<Oversampler4>,
}

impl TapeEcho {
    /// At rest, at `sample_rate`; `oversample` runs the record head at
    /// 4× (against its harmonics aliasing).
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn new(sample_rate: f32, oversample: bool) -> Self {
        let len = (sample_rate * MAX_SECONDS * (1.0 + WOW.1 + FLUTTER.1 + DRIFT.0)) as usize + 16;
        let mut e = Self {
            line: Delay::new(len),
            sample_rate,
            time: Smoothed::new(0.3 * sample_rate, GLIDE_MS, sample_rate),
            feedback: 0.4,
            drive: 1.0,
            makeup: 1.0,
            wobble: 0.3,
            phases: [0.0, 0.37],
            noise: Noise::new(0x7A9E),
            drift: OnePole::new(DRIFT.1, sample_rate),
            low_cut: OnePole::new(LOW_CUT, sample_rate),
            tone: [OnePole::new(6_000.0, sample_rate); 2],
            oversampler: oversample.then(Oversampler4::new),
        };
        e.set_tone(0.5);
        e
    }

    /// The time, in seconds, up to [`MAX_SECONDS`]: it glides there.
    pub fn set_time(&mut self, seconds: f32) {
        self.time
            .set(seconds.clamp(0.005, MAX_SECONDS) * self.sample_rate);
    }

    /// How much of each repeat comes round again, `0..1`.
    pub fn set_feedback(&mut self, feedback: f32) {
        self.feedback = feedback.clamp(0.0, 0.98);
    }

    /// The record head's drive, in dB: harder, it saturates.
    pub fn set_drive(&mut self, db: f32) {
        self.drive = 10f32.powf(db / 20.0);
        // The head returns `saturate(g x) / g`: unity for small x, and
        // a level at the reference squashed by this much.
        self.makeup = MAKEUP_REF * self.drive / saturate(MAKEUP_REF * self.drive);
    }

    /// Wow, flutter and drift, `0..=1`.
    pub fn set_wobble(&mut self, wobble: f32) {
        self.wobble = wobble.clamp(0.0, 1.0);
    }

    /// The playback's brightness, `0..=1`: a two-pole low-pass from
    /// 1.5 kHz to 16 kHz.
    pub fn set_tone(&mut self, tone: f32) {
        let hz = 1_500.0 * (16_000.0f32 / 1_500.0).powf(tone.clamp(0.0, 1.0));
        for f in &mut self.tone {
            f.set(hz, self.sample_rate);
        }
    }

    /// One sample in, the playback head's out, made up for the drive.
    #[inline]
    #[allow(clippy::cast_precision_loss)]
    pub fn tick(&mut self, input: f32) -> f32 {
        use std::f32::consts::TAU;
        let sr = self.sample_rate;
        for (p, rate) in self.phases.iter_mut().zip([WOW.0, FLUTTER.0]) {
            *p += rate / sr;
            if *p >= 1.0 {
                *p -= 1.0;
            }
        }
        let drift = self.drift.tick(self.noise.tick()).0 * 40.0;
        let wander = WOW.1 * (TAU * self.phases[0]).sin()
            + FLUTTER.1 * (TAU * self.phases[1]).sin()
            + DRIFT.0 * drift.clamp(-1.0, 1.0);
        let latency = if self.oversampler.is_some() {
            Oversampler4::LATENCY as f32
        } else {
            0.0
        };
        let max = (self.line.len() - 3) as f32;
        let delay = (self.time.tick() * (1.0 + self.wobble * wander) - latency).clamp(2.0, max);
        let mut y = self.line.read_hermite(delay);
        for f in &mut self.tone {
            y = f.tick(y).0;
        }
        let back = self.low_cut.tick(y).1 * self.feedback;
        let g = self.drive;
        let into = (input + back) * g;
        let w = match &mut self.oversampler {
            Some(o) => o.tick(into, saturate),
            None => saturate(into),
        } / g;
        self.line.push(w);
        y * self.makeup
    }

    /// Silence, and the time where it was set.
    pub fn reset(&mut self) {
        self.line.clear();
        self.time.snap(self.time.target());
        self.low_cut.reset();
        for f in &mut self.tone {
            f.reset();
        }
        if let Some(o) = &mut self.oversampler {
            o.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    /// An echo at rest: `ms` long, no wobble, the time not gliding.
    fn echo(ms: f32, feedback: f32, oversample: bool) -> TapeEcho {
        let mut e = TapeEcho::new(SR, oversample);
        e.set_time(ms * 0.001);
        e.set_wobble(0.0);
        e.set_feedback(feedback);
        e.set_drive(0.0);
        e.set_tone(1.0);
        e.reset();
        e
    }

    /// An impulse through `e` for `n` samples.
    fn impulse(e: &mut TapeEcho, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| e.tick(if i == 0 { 0.5 } else { 0.0 }))
            .collect()
    }

    /// Where the loudest sample of `y[from..to]` is.
    fn loudest(y: &[f32], from: usize, to: usize) -> (usize, f32) {
        y[from..to]
            .iter()
            .enumerate()
            .map(|(i, &v)| (from + i, v.abs()))
            .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a })
    }

    #[test]
    fn an_impulse_comes_back_after_the_time_and_again_by_the_feedback() {
        for oversample in [false, true] {
            let mut e = echo(100.0, 0.5, oversample);
            let y = impulse(&mut e, 15_000);
            // Nothing before the time; the repeat within a few samples of it.
            assert!(y[..4_700].iter().all(|v| v.abs() < 1e-4), "{oversample}");
            let (at, first) = loudest(&y, 4_700, 5_000);
            assert!(at.abs_diff(4_800) <= 4, "{oversample}: {at}");
            // The second, a time later, smaller by about the feedback.
            let (at2, second) = loudest(&y, 9_400, 9_800);
            assert!(at2.abs_diff(9_600) <= 8, "{oversample}: {at2}");
            let ratio = second / first;
            assert!((0.3..0.6).contains(&ratio), "{oversample}: {ratio}");
        }
    }

    #[test]
    fn without_feedback_it_repeats_once() {
        let mut e = echo(50.0, 0.0, true);
        let y = impulse(&mut e, 10_000);
        assert!(loudest(&y, 2_300, 2_500).1 > 0.1);
        assert!(y[3_000..].iter().all(|v| v.abs() < 1e-3));
    }

    #[test]
    fn loud_input_at_full_feedback_stays_bounded() {
        let mut e = echo(30.0, 0.98, true);
        e.set_drive(24.0);
        e.set_wobble(1.0);
        let mut noise = Noise::new(9);
        let peak = (0..96_000)
            .map(|_| e.tick(noise.tick() * 4.0).abs())
            .fold(0.0, f32::max);
        assert!(peak.is_finite() && peak < 4.0, "{peak}");
    }

    #[test]
    fn reset_clears_the_tape() {
        let mut e = echo(20.0, 0.9, true);
        impulse(&mut e, 500);
        e.reset();
        assert!((0..2_000).all(|_| e.tick(0.0) == 0.0));
    }
}
