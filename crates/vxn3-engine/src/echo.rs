//! The tape echo (ADR 0003): the voices' echo sends summed into one
//! mono bus, through a [`TapeEcho`] whose record head runs at 4×, and
//! back into the mix, centred, at Echo Level, before the bus.

use vxn3_dsp::{Smoothed, TapeEcho};
use vxn3_params::{DIVISION_BEATS, Global, Param};

/// Level's smoothing, ms.
const SMOOTH_MS: f32 = 20.0;

/// The echo and its return.
#[derive(Debug)]
pub struct Echo {
    tape: TapeEcho,
    level: Smoothed,
    /// Echo Time, ms; Echo Sync; Echo Division's position.
    time_ms: f32,
    sync: bool,
    division: usize,
    tempo: f64,
    /// The return's largest magnitude since [`take_peak`](Self::take_peak).
    peak: f32,
}

impl Echo {
    /// At rest, from the globals in `values`.
    #[must_use]
    pub fn new(values: &[f32], sample_rate: f32) -> Self {
        let get = |g| values[Param::Global(g).slot()];
        let mut e = Self {
            tape: TapeEcho::new(sample_rate, true),
            level: Smoothed::new(
                crate::level_gain(get(Global::EchoLevel)),
                SMOOTH_MS,
                sample_rate,
            ),
            time_ms: get(Global::EchoTime),
            sync: get(Global::EchoSync) >= 0.5,
            division: division(get(Global::EchoDivision)),
            tempo: silkscreen_bridge::Transport::FALLBACK_TEMPO,
            peak: 0.0,
        };
        for g in [
            Global::EchoFeedback,
            Global::EchoTone,
            Global::EchoWobble,
            Global::EchoDrive,
        ] {
            e.set(g, get(g));
        }
        e.retime();
        // At rest the time is where it was set, not gliding there.
        e.tape.reset();
        e
    }

    /// A global changed; those not the echo's are ignored.
    pub fn set(&mut self, g: Global, value: f32) {
        match g {
            Global::EchoTime => {
                self.time_ms = value;
                self.retime();
            }
            Global::EchoSync => {
                self.sync = value >= 0.5;
                self.retime();
            }
            Global::EchoDivision => {
                self.division = division(value);
                self.retime();
            }
            Global::EchoFeedback => self.tape.set_feedback(value),
            Global::EchoTone => self.tape.set_tone(value),
            Global::EchoWobble => self.tape.set_wobble(value),
            Global::EchoDrive => self.tape.set_drive(value),
            Global::EchoLevel => self.level.set(crate::level_gain(value)),
            _ => {}
        }
    }

    /// The host's tempo, for a synced time.
    pub fn set_tempo(&mut self, bpm: f64) {
        let bpm = if bpm > 0.0 {
            bpm
        } else {
            silkscreen_bridge::Transport::FALLBACK_TEMPO
        };
        if bpm.to_bits() != self.tempo.to_bits() {
            self.tempo = bpm;
            self.retime();
        }
    }

    /// The time, in ms: Echo Time, or Echo Division at the tempo, at
    /// most the tape's length.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn time_ms(&self) -> f32 {
        let ms = if self.sync {
            (DIVISION_BEATS[self.division] * 60_000.0 / self.tempo) as f32
        } else {
            self.time_ms
        };
        ms.min(vxn3_dsp::TAPE_SECONDS * 1000.0)
    }

    fn retime(&mut self) {
        self.tape.set_time(self.time_ms() * 0.001);
    }

    /// `send` through the tape, added to `left` and `right` alike.
    pub fn render(&mut self, send: &[f32], left: &mut [f32], right: &mut [f32]) {
        for ((&x, l), r) in send.iter().zip(left.iter_mut()).zip(right.iter_mut()) {
            let y = self.tape.tick(x) * self.level.tick();
            *l += y;
            *r += y;
            self.peak = self.peak.max(y.abs());
        }
    }

    /// The return's peak since the last take, for both sides.
    pub fn take_peak(&mut self) -> [f32; 2] {
        let p = std::mem::take(&mut self.peak);
        [p, p]
    }

    /// Silence.
    pub fn reset(&mut self) {
        self.tape.reset();
        self.level.snap(self.level.target());
    }
}

/// Echo Division's value as a position.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn division(value: f32) -> usize {
    (value.round().max(0.0) as usize).min(DIVISION_BEATS.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vxn3_params::DEFAULTS;

    #[test]
    fn synced_it_plays_the_division_at_the_tempo_dotted_too() {
        let mut e = Echo::new(&DEFAULTS, 48_000.0);
        e.set(Global::EchoSync, 1.0);
        e.set_tempo(120.0);
        // By default 1/8D: three sixteenths at 120 bpm.
        assert!((e.time_ms() - 375.0).abs() < 1e-3, "{}", e.time_ms());
        for (division, ms) in [
            (1.0, 1000.0 / 12.0),
            (3.0, 187.5),
            (9.0, 750.0),
            (10.0, 2000.0 / 3.0),
            (13.0, 1000.0),
        ] {
            e.set(Global::EchoDivision, division);
            assert!(
                (e.time_ms() - ms).abs() < 1e-3,
                "{division}: {}",
                e.time_ms()
            );
        }
        // Past the tape's length it plays at 1 s.
        e.set_tempo(60.0);
        assert!((e.time_ms() - 1000.0).abs() < 1e-3);
    }
}
