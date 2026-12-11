//! The voice chain (ADR 0001 §4): after the DAC, drive, tilt and
//! transient, then the voice's level and pan.
//!
//! - **Drive** (`0..=1`): a tanh saturator at 2× through `vxn3-dsp`'s
//!   half-band filters, which always run so the latency never changes
//!   ([`Chain::LATENCY`]). The input is raised by up to 24 dB and the
//!   saturated signal lowered by half that, mixed in by the amount: at 0
//!   the signal passes clean, at 1 small signals rise 12 dB and full
//!   scale is held near −12 dB.
//! - **Tilt** (±12 dB): a first-order shelf pair turning about 1 kHz,
//!   the lows lowered and the highs raised by half the tilt each, unity
//!   at the pivot: `A·(s + ω/A)/(s + ω·A)` with `A` half the tilt, built
//!   as a one-pole split at `ω·A`. Exactly bypassed at 0.
//! - **Low shelf** (dB, set by the snare's Character toward Weight,
//!   not a parameter): first order at 200 Hz, `x + (G − 1)·lowpass(x)`. Its
//!   low-pass always runs; exactly bypassed at 0 dB.
//! - **Transient** (±1): the signal's envelope (instant attack, 100 ms
//!   release) against a slow copy of it (15 ms attack, following it
//!   down at once); where the envelope leads by more than 10 % (an
//!   attack, not a held note's ripple), the gain moves by up to ±12 dB in
//!   proportion. Exactly bypassed at 0.

use vxn3_dsp::{HalfBand, HalfBandDown, HalfBandUp, OnePole, Smoothed};

/// Drive's most input gain, in dB.
const DRIVE_DB: f32 = 24.0;

/// Tilt's pivot, in Hz.
const PIVOT: f32 = 1_000.0;

/// The low shelf's corner, in Hz.
const SHELF_HZ: f32 = 200.0;

/// The transient's envelope's release and its slow copy's attack, ms.
const RELEASE_MS: f32 = 100.0;
const SLOW_MS: f32 = 15.0;

/// How far the envelope must lead before the transient acts: a held
/// note's ripple stays below it.
const DEAD_ZONE: f32 = 0.1;

/// The transient's reach at ±1, in octaves of gain (2: 12 dB).
const TRANSIENT_OCTAVES: f32 = 2.0;

/// How fast the chain's parameters glide.
const SMOOTH_MS: f32 = 5.0;

/// The transient's detector: an envelope and its slow copy.
#[derive(Clone, Copy, Debug)]
struct Detector {
    release: f32,
    attack: f32,
    env: f32,
    slow: f32,
}

impl Detector {
    fn new(sample_rate: f32) -> Self {
        let coef = |ms: f32| (-1.0 / (ms * 0.001 * sample_rate)).exp();
        Self {
            release: coef(RELEASE_MS),
            attack: coef(SLOW_MS),
            env: 0.0,
            slow: 0.0,
        }
    }

    /// How far the envelope leads its slow copy, beyond the dead zone,
    /// `0..=1`.
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        self.env = x.abs().max(self.env * self.release);
        self.slow = if self.env > self.slow {
            self.env + (self.slow - self.env) * self.attack
        } else {
            self.env
        };
        let lead = (self.env - self.slow) / (self.env + 1e-9);
        ((lead - DEAD_ZONE) / (1.0 - DEAD_ZONE)).max(0.0)
    }
}

/// One voice's chain.
#[derive(Clone, Copy, Debug)]
pub struct Chain {
    up: HalfBandUp,
    down: HalfBandDown,
    drive: Smoothed,
    split: OnePole,
    tilt: Smoothed,
    /// The tilt's gains while it's settled: lows, highs.
    tilt_gains: (f32, f32),
    transient: Smoothed,
    detector: Detector,
    /// The low shelf: its low-pass and its gain, linear.
    shelf: OnePole,
    shelf_gain: Smoothed,
    sample_rate: f32,
}

impl Chain {
    /// The drive's half-band round trip, in samples: the chain's latency.
    pub const LATENCY: usize = HalfBand::ROUND_TRIP;

    /// At rest, at Drive `drive`, Tilt `tilt` dB and Transient
    /// `transient`.
    #[must_use]
    pub fn new(drive: f32, tilt: f32, transient: f32, sample_rate: f32) -> Self {
        let taps = HalfBand::new();
        let smooth = |v| Smoothed::new(v, SMOOTH_MS, sample_rate);
        Self {
            up: HalfBandUp::new(taps),
            down: HalfBandDown::new(taps),
            drive: smooth(drive),
            split: OnePole::new(PIVOT * tilt_gains(tilt).1, sample_rate),
            tilt: smooth(tilt),
            tilt_gains: tilt_gains(tilt),
            transient: smooth(transient),
            detector: Detector::new(sample_rate),
            shelf: OnePole::new(SHELF_HZ, sample_rate),
            shelf_gain: smooth(1.0),
            sample_rate,
        }
    }

    /// The low shelf's new target, in dB.
    pub fn set_shelf(&mut self, db: f32) {
        self.shelf_gain.set(10f32.powf(db / 20.0));
    }

    /// Drive's new target.
    pub fn set_drive(&mut self, v: f32) {
        self.drive.set(v);
    }

    /// Tilt's new target, in dB.
    pub fn set_tilt(&mut self, v: f32) {
        self.tilt.set(v);
    }

    /// Transient's new target.
    pub fn set_transient(&mut self, v: f32) {
        self.transient.set(v);
    }

    /// Every glide at its target: for a voice at rest.
    pub fn snap(&mut self) {
        for s in [
            &mut self.drive,
            &mut self.tilt,
            &mut self.transient,
            &mut self.shelf_gain,
        ] {
            s.snap(s.target());
        }
        self.retilt(self.tilt.target());
    }

    /// The tilt's gains and split at `db`.
    fn retilt(&mut self, db: f32) {
        self.tilt_gains = tilt_gains(db);
        self.split.set(PIVOT * self.tilt_gains.1, self.sample_rate);
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.up.reset();
        self.down.reset();
        self.split.reset();
        self.shelf.reset();
        self.detector.env = 0.0;
        self.detector.slow = 0.0;
    }

    /// One sample through the chain.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let y = self.drive_tick(x);
        let y = self.tilt_tick(y);
        let y = self.shelf_tick(y);
        self.transient_tick(y)
    }

    #[inline]
    fn shelf_tick(&mut self, x: f32) -> f32 {
        let low = self.shelf.tick(x).0;
        let g = self.shelf_gain.tick();
        if g.to_bits() == 1f32.to_bits() {
            x
        } else {
            x + (g - 1.0) * low
        }
    }

    #[inline]
    fn drive_tick(&mut self, x: f32) -> f32 {
        let d = self.drive.tick();
        let pair = self.up.tick(x);
        let pair = if d > 0.0 {
            let g = (d * DRIVE_DB / 20.0 * std::f32::consts::LOG2_10).exp2();
            let makeup = 1.0 / g.sqrt();
            pair.map(|v| v + d * ((g * v).tanh() * makeup - v))
        } else {
            pair
        };
        self.down.tick(pair)
    }

    #[inline]
    fn tilt_tick(&mut self, x: f32) -> f32 {
        let settled = self.tilt.settled();
        let t = self.tilt.tick();
        if settled && t == 0.0 {
            // Keep the split's state moving, so a tilt arriving later
            // starts from the signal, not from rest.
            self.split.tick(x);
            return x;
        }
        if !settled {
            self.retilt(t);
        }
        let (low, high) = self.split.tick(x);
        low * self.tilt_gains.0 + high * self.tilt_gains.1
    }

    #[inline]
    fn transient_tick(&mut self, x: f32) -> f32 {
        let lead = self.detector.tick(x);
        let amount = self.transient.tick();
        if amount == 0.0 || lead == 0.0 {
            return x;
        }
        x * (amount * TRANSIENT_OCTAVES * lead).exp2()
    }
}

/// Tilt's gains, lows and highs, at `db`: `1/A` and `A`.
fn tilt_gains(db: f32) -> (f32, f32) {
    let g = (db / 40.0 * std::f32::consts::LOG2_10).exp2();
    (1.0 / g, g)
}

#[cfg(test)]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::many_single_char_names
)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    /// `x` through a chain at these settings, settled.
    fn run(drive: f32, tilt: f32, transient: f32, x: &[f32]) -> Vec<f32> {
        let mut c = Chain::new(drive, tilt, transient, SR);
        x.iter().map(|&v| c.tick(v)).collect()
    }

    fn sine(f: f32, amp: f32, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| amp * (std::f32::consts::TAU * f * i as f32 / SR).sin())
            .collect()
    }

    /// The amplitude at `f` Hz (Goertzel, Hann window), from sample 4800.
    fn level(x: &[f32], f: f32) -> f32 {
        let x = &x[4_800..];
        let n = x.len();
        let w = std::f64::consts::TAU * f64::from(f) / f64::from(SR);
        let c = 2.0 * w.cos();
        let (mut s1, mut s2) = (0.0f64, 0.0f64);
        for (i, &v) in x.iter().enumerate() {
            let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
            let s0 = f64::from(v) * hann + c * s1 - s2;
            s2 = s1;
            s1 = s0;
        }
        ((s1 * s1 + s2 * s2 - c * s1 * s2).sqrt() * 4.0 / n as f64) as f32
    }

    fn db(x: f32) -> f32 {
        20.0 * x.max(1e-12).log10()
    }

    /// `f` folded into `0..SR/2`.
    fn fold(f: f32) -> f32 {
        let m = f % SR;
        if m > SR / 2.0 { SR - m } else { m }
    }

    #[test]
    fn drive_adds_odd_harmonics_and_little_aliasing() {
        // A 1 kHz sine at −6 dB: harmonics as the drive rises.
        let x = sine(1_000.0, 0.5, 48_000);
        for d in [0.0, 0.5, 1.0] {
            let y = run(d, 0.0, 0.0, &x);
            let h1 = level(&y, 1_000.0);
            let rel = |k: f32| db(level(&y, 1_000.0 * k) / h1);
            println!(
                "drive {d}: fundamental {:+.1} dB, H2 {:.1}, H3 {:.1}, H5 {:.1} dB",
                db(h1 / 0.5),
                rel(2.0),
                rel(3.0),
                rel(5.0)
            );
            if d == 0.0 {
                assert!(rel(3.0) < -100.0);
            } else {
                assert!(rel(3.0) > -40.0, "{d}");
                assert!(rel(2.0) < -100.0, "{d}");
            }
        }
        // A 7 kHz sine: harmonics above the doubled rate's Nyquist fold
        // back. At full drive the saturator nearly clips and 2× can't
        // hold them (ADR 0001 §4 records the figures).
        let x = sine(7_000.0, 0.5, 48_000);
        for (d, limit) in [(0.5, -60.0), (1.0, -20.0)] {
            let y = run(d, 0.0, 0.0, &x);
            let h1 = level(&y, 7_000.0);
            let worst = (2..=31)
                .map(|k| fold(7_000.0 * k as f32))
                .filter(|&f| f > 100.0 && (f / 7_000.0 - (f / 7_000.0).round()).abs() > 0.01)
                .map(|f| db(level(&y, f) / h1))
                .fold(f32::NEG_INFINITY, f32::max);
            println!("drive {d}, 7 kHz at −6 dB: worst alias {worst:.1} dB");
            assert!(worst < limit, "{d}: {worst}");
        }
    }

    #[test]
    fn tilt_turns_about_the_pivot() {
        for t in [12.0, -12.0, 6.0] {
            let gain = |f| {
                let x = sine(f, 0.25, 24_000);
                db(level(&run(0.0, t, 0.0, &x), f) / 0.25)
            };
            let (lo, mid, hi) = (gain(50.0), gain(1_000.0), gain(16_000.0));
            println!("tilt {t:+}: 50 Hz {lo:+.2}, 1 kHz {mid:+.2}, 16 kHz {hi:+.2} dB");
            assert!((lo + t / 2.0).abs() < 0.3, "{lo}");
            assert!((hi - t / 2.0).abs() < 0.3, "{hi}");
            assert!(mid.abs() < 0.5 * t.abs() / 2.0, "{mid}");
        }
    }

    #[test]
    fn at_zero_the_chain_is_the_half_band_round_trip() {
        let x = sine(3_001.0, 0.8, 4_800);
        let y = run(0.0, 0.0, 0.0, &x);
        let taps = HalfBand::new();
        let (mut up, mut down) = (HalfBandUp::new(taps), HalfBandDown::new(taps));
        for (a, &v) in y.iter().zip(&x) {
            assert_eq!(a.to_bits(), down.tick(up.tick(v)).to_bits());
        }
    }

    #[test]
    fn the_transient_moves_the_attack_and_leaves_the_sustain() {
        // A 300 Hz tone starting at 0.1 s and holding.
        let start = 4_800;
        let mut x = vec![0.0; start];
        x.extend(sine(300.0, 0.3, 19_200));
        let lat = Chain::LATENCY;
        let rms = |y: &[f32], from: usize, len: usize| {
            (y[from..from + len].iter().map(|v| v * v).sum::<f32>() / len as f32).sqrt()
        };
        let reference = run(0.0, 0.0, 0.0, &x);
        for t in [1.0, 0.5, -1.0] {
            let y = run(0.0, 0.0, t, &x);
            // The first 3.3 ms of the tone, and 300 ms in.
            let gain = |from, len| db(rms(&y, from, len) / rms(&reference, from, len));
            let attack = gain(start + lat, 160);
            let sustain = gain(start + lat + 14_400, 960);
            println!("transient {t:+}: attack {attack:+.1} dB, sustain {sustain:+.2} dB");
            assert!(attack * t > 3.0 * t.abs(), "{attack}");
            assert!(sustain.abs() < 0.5, "{sustain}");
        }
    }

    #[test]
    fn the_low_shelf_lifts_the_lows_and_bypasses_at_0() {
        let gain = |db: f32, hz: f32| {
            let mut c = Chain::new(0.0, 0.0, 0.0, SR);
            c.set_shelf(db);
            c.snap();
            let (mut e_in, mut e_out) = (0.0f64, 0.0f64);
            for i in 0..48_000 {
                let x = (std::f32::consts::TAU * hz * i as f32 / SR).sin() * 0.25;
                let y = c.tick(x);
                if i > 4_800 {
                    e_in += f64::from(x * x);
                    e_out += f64::from(y * y);
                }
            }
            10.0 * (e_out / e_in).log10()
        };
        for (hz, want, within) in [(30.0, 6.0, 0.3), (200.0, 3.5, 0.6), (5_000.0, 0.0, 0.1)] {
            let g = gain(6.0, hz);
            println!("shelf +6 dB at {hz} Hz: {g:+.2} dB");
            assert!((g - want).abs() < within, "{hz}: {g}");
        }
        assert!((gain(-6.0, 30.0) + 6.0).abs() < 0.3);
        // At 0 dB the chain is as it was, bit for bit.
        let x: Vec<f32> = (0..4_000)
            .map(|i| ((i * 37 % 101) as f32 / 101.0) - 0.5)
            .collect();
        let mut a = Chain::new(0.0, 0.0, 0.0, SR);
        let mut b = Chain::new(0.0, 0.0, 0.0, SR);
        b.set_shelf(6.0);
        b.set_shelf(0.0);
        b.snap();
        assert!(
            x.iter()
                .all(|&s| a.tick(s).to_bits() == b.tick(s).to_bits())
        );
    }
}
