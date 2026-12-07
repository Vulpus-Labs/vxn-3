//! The bus (ADR 0001 §7, ticket 0020): the dry sum and the reverb's
//! return together into a soft clipper (tanh, its drive at 4×), then a
//! glue compressor linked across the sides, then Bus Mix against the
//! unprocessed sum, which waits for the clipper's oversampling so the
//! two line up. At Bus Mix 0 the output is the unprocessed sum, bit for
//! bit, [`Bus::LATENCY`] late.

use vxn3_dsp::{Compressor, Delay, Oversampler4, Smoothed};
use vxn3_params::{Global, Param};

/// How fast the drive and mix glide.
const SMOOTH_MS: f32 = 5.0;

/// Silent input this long and the bus is at rest: its delay lines and
/// filters hold only zeros, so it's silent too, and a change applies at
/// once, as a voice's does at rest.
const REST: usize = 4 * Bus::LATENCY;

/// The bus.
#[derive(Clone, Debug)]
pub struct Bus {
    clippers: [Oversampler4; 2],
    /// Clip Drive, as a gain.
    drive: Smoothed,
    glue: Compressor,
    mix: Smoothed,
    /// The unprocessed sum, waiting for the clipper.
    dry: [Delay; 2],
    /// Samples of silent input in a row, up to [`REST`].
    quiet: usize,
    /// Since [`take_meters`](Self::take_meters): the input's peak per
    /// side, the clipper's largest driven magnitude and the glue's
    /// deepest reduction in dB. Each reduction grows with these, so the
    /// largest is taken per sample and turned into `1 / gain` once.
    input: [f32; 2],
    driven: f32,
    glue_db: f32,
}

impl Bus {
    /// Input to output, in samples: the clipper's oversampling.
    pub const LATENCY: usize = Oversampler4::LATENCY;

    /// At rest, its settings from `values`.
    pub fn new(values: &[f32], sample_rate: f32) -> Self {
        let get = |g: Global| values[Param::Global(g).index().0 as usize];
        Self {
            clippers: [Oversampler4::new(); 2],
            drive: Smoothed::new(db(get(Global::ClipDrive)), SMOOTH_MS, sample_rate),
            glue: Compressor::new(
                get(Global::GlueThreshold),
                get(Global::GlueRatio),
                get(Global::GlueAttack),
                get(Global::GlueRelease),
                get(Global::GlueMakeup),
                sample_rate,
            ),
            mix: Smoothed::new(get(Global::BusMix).clamp(0.0, 1.0), SMOOTH_MS, sample_rate),
            dry: [Delay::new(Self::LATENCY), Delay::new(Self::LATENCY)],
            quiet: REST,
            input: [0.0; 2],
            driven: 0.0,
            glue_db: 0.0,
        }
    }

    /// A global changed; those not the bus's are ignored.
    pub fn set(&mut self, global: Global, value: f32) {
        match global {
            Global::ClipDrive => self.drive.set(db(value)),
            Global::GlueThreshold => self.glue.set_threshold(value),
            Global::GlueRatio => self.glue.set_ratio(value),
            Global::GlueAttack => self.glue.set_attack(value),
            Global::GlueRelease => self.glue.set_release(value),
            Global::GlueMakeup => self.glue.set_makeup(value),
            Global::BusMix => self.mix.set(value.clamp(0.0, 1.0)),
            _ => {}
        }
    }

    /// `left` and `right` through the bus, in place.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32]) {
        if self.quiet >= REST {
            self.drive.snap(self.drive.target());
            self.mix.snap(self.mix.target());
        }
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            self.quiet = if *l == 0.0 && *r == 0.0 {
                (self.quiet + 1).min(REST)
            } else {
                0
            };
            let dry = [self.dry[0].tick(*l), self.dry[1].tick(*r)];
            let g = self.drive.tick();
            let clip = |v: f32| (g * v).tanh();
            let wet = [
                self.clippers[0].tick(*l, clip),
                self.clippers[1].tick(*r, clip),
            ];
            let gain = self.glue.tick(wet[0].abs().max(wet[1].abs()));
            self.input[0] = self.input[0].max(l.abs());
            self.input[1] = self.input[1].max(r.abs());
            self.driven = self.driven.max(g * l.abs().max(r.abs()));
            self.glue_db = self.glue_db.max(self.glue.reduction());
            let m = self.mix.tick();
            // At 0, the sum itself, not a sum of it with zero.
            if m == 0.0 {
                (*l, *r) = (dry[0], dry[1]);
            } else {
                *l = dry[0] + m * (wet[0] * gain - dry[0]);
                *r = dry[1] + m * (wet[1] * gain - dry[1]);
            }
        }
    }

    /// Since the last take: the input's peak per side, and the deepest
    /// reduction as `1 / gain` (1 or more), the clipper's and the
    /// glue's. Its meters (ADR 0001 §7).
    pub fn take_meters(&mut self) -> ([f32; 2], [f32; 2]) {
        let reduction = [clip_reduction(self.driven), db(self.glue_db)];
        (self.driven, self.glue_db) = (0.0, 0.0);
        (std::mem::take(&mut self.input), reduction)
    }

    /// Back to rest, its glides at their targets.
    pub fn reset(&mut self) {
        for c in &mut self.clippers {
            c.reset();
        }
        for d in &mut self.dry {
            d.clear();
        }
        self.glue.reset();
        self.quiet = REST;
        self.drive.snap(self.drive.target());
        self.mix.snap(self.mix.target());
    }
}

/// A gain from dB.
fn db(value: f32) -> f32 {
    10f32.powf(value / 20.0)
}

/// How far the clipper holds a sample down, as `1 / gain` (1 or more):
/// `a / tanh(a)` at its driven magnitude `a`. Measured at the host rate,
/// before oversampling: the clipper's own reading of the sample.
fn clip_reduction(a: f32) -> f32 {
    // Below this, tanh(a) is a to within f32's precision.
    if a < 1e-3 { 1.0 } else { a / a.tanh() }
}

#[cfg(test)]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::many_single_char_names
)]
mod tests {
    use super::*;
    use vxn3_params::DEFAULTS;

    const SR: f32 = 48_000.0;

    fn bus(globals: &[(Global, f32)]) -> Bus {
        let mut values = DEFAULTS;
        for &(g, x) in globals {
            values[Param::Global(g).index().0 as usize] = x;
        }
        Bus::new(&values, SR)
    }

    fn sine(hz: f64, amp: f32, n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| amp * (std::f64::consts::TAU * hz * i as f64 / f64::from(SR)).sin() as f32)
            .collect()
    }

    #[test]
    fn at_mix_0_it_is_the_sum_bit_for_bit_latency_late() {
        let noise: Vec<f32> = (0..4_000u32)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 8) as f32 / (1u32 << 24) as f32 - 0.5)
            .map(|x| 3.0 * x)
            .collect();
        for drive in [0.0, 24.0] {
            let mut b = bus(&[(Global::BusMix, 0.0), (Global::ClipDrive, drive)]);
            let (mut l, mut r) = (noise.clone(), noise.iter().map(|x| -x).collect::<Vec<_>>());
            b.process(&mut l, &mut r);
            let n = Bus::LATENCY;
            assert!(l[..n].iter().chain(&r[..n]).all(|s| s.to_bits() == 0));
            for i in n..noise.len() {
                assert_eq!(l[i].to_bits(), noise[i - n].to_bits());
                assert_eq!(r[i].to_bits(), (-noise[i - n]).to_bits());
            }
        }
    }

    /// The worst alias below 20 kHz, against the fundamental, of a sine
    /// at `hz` and −6 dB through the clipper alone at `drive` dB.
    fn worst_alias(hz: f64, drive: f32) -> f64 {
        let mut b = bus(&[(Global::ClipDrive, drive), (Global::GlueRatio, 1.0)]);
        let n = 1 << 15;
        let mut l = sine(hz, 0.5, n);
        let mut r = l.clone();
        b.process(&mut l, &mut r);
        let tail = &l[n / 2..];
        let m = tail.len() as f64;
        let level = |f: f64| {
            let (mut re, mut im) = (0.0, 0.0);
            for (i, &y) in tail.iter().enumerate() {
                let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / m).cos();
                let p = std::f64::consts::TAU * f * i as f64 / f64::from(SR);
                re += w * f64::from(y) * p.cos();
                im += w * f64::from(y) * p.sin();
            }
            20.0 * ((re * re + im * im).sqrt() * 4.0 / m).log10()
        };
        let fundamental = level(hz);
        let sr = f64::from(SR);
        (2..40)
            .map(|k| f64::from(k) * hz)
            .filter(|&h| h > sr / 2.0)
            .map(|h| {
                let f = h % sr;
                if f > sr / 2.0 { sr - f } else { f }
            })
            .filter(|&f| f > 20.0 && f < 20_000.0 && ((f / hz) - (f / hz).round()).abs() > 1e-3)
            .map(|f| level(f) - fundamental)
            .fold(-300.0, f64::max)
    }

    #[test]
    fn the_clippers_aliasing_at_full_drive() {
        for (hz, drive, under) in [
            (7_000.0, 24.0, -45.0),
            (5_100.0, 24.0, -60.0),
            (7_000.0, 12.0, -110.0),
        ] {
            let a = worst_alias(hz, drive);
            println!("{hz} Hz at −6 dB, drive {drive} dB: worst alias {a:.1} dB");
            assert!(a < under, "{a}");
        }
    }

    #[test]
    fn the_glue_holds_a_steady_tone_by_its_ratio() {
        // A 1 kHz sine at −6 dB, through the clipper at 0 dB (tanh takes
        // it to −6.7), then the glue at its defaults, −12 dB and 2:1.
        let level = |globals: &[(Global, f32)]| {
            let mut b = bus(globals);
            let mut l = sine(1_000.0, 0.5, 48_000);
            let mut r = l.clone();
            b.process(&mut l, &mut r);
            let peak = l[24_000..].iter().fold(0f32, |m, s| m.max(s.abs()));
            20.0 * peak.log10()
        };
        let off = level(&[(Global::GlueRatio, 1.0)]);
        let on = level(&[]);
        let makeup = level(&[(Global::GlueMakeup, 3.0)]);
        println!("tanh alone {off:.2} dB; glued {on:.2} dB; with 3 dB makeup {makeup:.2} dB");
        // Its peak 5.3 dB over at 2:1 is 2.65 dB on the static curve;
        // the detector reads each sample's level, and the smoothing
        // averages the sine's swing to a little less.
        let reduction = off - on;
        assert!((2.0..2.65).contains(&reduction), "{reduction}");
        assert!((makeup - on - 3.0).abs() < 0.01);
    }

    #[test]
    fn its_meters_read_the_glues_reduction_and_the_clippers() {
        // A 1 kHz sine at −6 dB, as `the_glue_holds_a_steady_tone_by_its_ratio`:
        // the glue holds it about 2.3 dB down, whatever its makeup.
        for makeup in [0.0, 6.0] {
            let mut b = bus(&[(Global::GlueMakeup, makeup)]);
            let mut l = sine(1_000.0, 0.5, 48_000);
            let mut r = l.clone();
            b.process(&mut l[..24_000], &mut r[..24_000]);
            b.take_meters();
            b.process(&mut l[24_000..], &mut r[24_000..]);
            let (input, [clip, glue]) = b.take_meters();
            let glue_db = 20.0 * glue.log10();
            assert!(
                (2.0..2.65).contains(&glue_db),
                "{glue_db} at makeup {makeup}"
            );
            // At 0 dB drive the clipper holds the peak by 0.5 / tanh(0.5).
            let want = 0.5 / 0.5f32.tanh();
            assert!((clip - want).abs() < 1e-3, "{clip} against {want}");
            assert!((input[0] - 0.5).abs() < 1e-3 && (input[1] - 0.5).abs() < 1e-3);
        }
        // At 12 dB drive, the clipper's reading follows: a / tanh(a).
        let mut b = bus(&[(Global::ClipDrive, 12.0), (Global::GlueRatio, 1.0)]);
        let mut l = sine(1_000.0, 0.5, 4_800);
        let mut r = l.clone();
        b.process(&mut l, &mut r);
        let (_, [clip, glue]) = b.take_meters();
        let a = 0.5 * db(12.0);
        assert!((clip - a / a.tanh()).abs() < 1e-3, "{clip}");
        assert_eq!(
            glue.to_bits(),
            1f32.to_bits(),
            "the glue at 1:1 reduces nothing"
        );
        // Taken: silence next reads no reduction.
        let (mut l, mut r) = (vec![0.0; 64], vec![0.0; 64]);
        b.process(&mut l, &mut r);
        let (input, reduction) = b.take_meters();
        assert_eq!(input.map(f32::to_bits), [0; 2]);
        assert_eq!(reduction.map(f32::to_bits), [1f32.to_bits(); 2]);
    }

    #[test]
    #[ignore = "a measurement: run in release"]
    fn cost() {
        let mut b = bus(&[(Global::ClipDrive, 12.0)]);
        let n = 480_000;
        let mut l = sine(1_000.0, 0.5, n);
        let mut r = sine(1_100.0, 0.5, n);
        let t = std::time::Instant::now();
        for (a, c) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
            b.process(a, c);
        }
        let ns = t.elapsed().as_secs_f64() * 1e9 / n as f64;
        std::hint::black_box(&l);
        println!(
            "the bus: {ns:.0} ns a sample, {:.2} % of a core at 48 kHz",
            ns * 48e3 * 1e-9 * 100.0
        );
    }
}
