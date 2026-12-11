//! The reverb's return (ADR 0001 §6, ticket 0019): its own modelled DAC,
//! then high-pass, low-pass and width. Early digital reverbs were
//! themselves low-fidelity: the DAC defaults to 12 bits at a 24 kHz
//! clock. It's the voices' stage ([`crate::dac`] and `vxn3-dsp`'s
//! kernels), at two lanes, its input filter fully in and its
//! reconstruction four poles tracking the clock.

use crate::dac::{self, RECON_TRACKING};
use vxn3_dsp::{Hold, OnePole, Quantiser, Reconstruction, Smoothed, StepTable, Svf};
use vxn3_params::{Global, Param};

/// The return's reconstruction filter's poles.
const POLES: usize = 4;

/// The high- and low-pass's Q: Butterworth.
const Q: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// How fast width glides.
const SMOOTH_MS: f32 = 5.0;

/// Whether the return goes through its DAC: Return Degrade, unless
/// Modern.
fn degrades(values: &[f32]) -> bool {
    let get = |g: Global| values[Param::Global(g).slot()];
    get(Global::ReturnDegrade) >= 0.5 && get(Global::Modern) < 0.5
}

/// The return.
#[derive(Clone, Debug)]
pub struct Return {
    sample_rate: f32,
    degrade: bool,
    clock: f32,
    hold: Hold<2>,
    quantiser: Quantiser,
    prefilters: [OnePole; 2],
    recon: [Reconstruction; 2],
    high: [Svf; 2],
    low: [Svf; 2],
    width: Smoothed,
}

impl Return {
    /// At rest, its settings from `values`.
    pub fn new(values: &[f32], sample_rate: f32) -> Self {
        let get = |g: Global| values[Param::Global(g).slot()];
        let clock = get(Global::ReturnClock);
        let mut r = Self {
            sample_rate,
            degrade: degrades(values),
            clock,
            hold: Hold::new(clock, sample_rate),
            quantiser: dac::quantiser(
                get(Global::ReturnDacBits),
                get(Global::ReturnLaw),
                get(Global::Degrade),
            ),
            prefilters: [OnePole::new(1_000.0, sample_rate); 2],
            recon: [Reconstruction::new(POLES, 1_000.0, sample_rate); 2],
            high: [Svf::new(get(Global::ReturnHp), Q, sample_rate); 2],
            low: [Svf::new(get(Global::ReturnLp), Q, sample_rate); 2],
            width: Smoothed::new(get(Global::ReturnWidth), SMOOTH_MS, sample_rate),
        };
        r.retune();
        r
    }

    /// The DAC's filters and hold at its clock.
    fn retune(&mut self) {
        let sr = self.sample_rate;
        self.hold.set_clock(self.clock, sr);
        for f in &mut self.prefilters {
            f.set(dac::prefilter_cutoff(self.clock, 1.0), sr);
        }
        for r in &mut self.recon {
            r.set(POLES, RECON_TRACKING * self.clock, sr);
        }
    }

    /// A global changed; those not the return's are ignored.
    pub fn set(&mut self, global: Global, value: f32, values: &[f32]) {
        let get = |g: Global| values[Param::Global(g).slot()];
        let sr = self.sample_rate;
        match global {
            Global::ReturnHp => {
                for f in &mut self.high {
                    f.set(value, Q, sr);
                }
            }
            Global::ReturnLp => {
                for f in &mut self.low {
                    f.set(value, Q, sr);
                }
            }
            Global::ReturnWidth => self.width.set(value),
            Global::ReturnDegrade | Global::Modern => self.degrade = degrades(values),
            Global::ReturnClock => {
                self.clock = value;
                self.retune();
            }
            Global::ReturnDacBits | Global::ReturnLaw | Global::Degrade => {
                self.quantiser = dac::quantiser(
                    get(Global::ReturnDacBits),
                    get(Global::ReturnLaw),
                    get(Global::Degrade),
                );
            }
            _ => {}
        }
    }

    /// One sample of each side through the DAC (late by its hold, as the
    /// voices' are, degraded or not), the filters and width.
    #[inline]
    pub fn tick(&mut self, input: (f32, f32), table: &StepTable) -> (f32, f32) {
        let mut x = [input.0, input.1];
        if self.degrade {
            for (s, f) in x.iter_mut().zip(&mut self.prefilters) {
                *s = f.tick(*s).0;
            }
        }
        let bypass = [!self.degrade; 2];
        let mut y = self.hold.tick(table, x, bypass, &[self.quantiser; 2]);
        if self.degrade {
            for (s, r) in y.iter_mut().zip(&mut self.recon) {
                *s = r.tick(*s);
            }
        }
        for ((s, h), l) in y.iter_mut().zip(&mut self.high).zip(&mut self.low) {
            *s = l.tick(h.tick(*s).high).low;
        }
        let w = self.width.tick();
        let mid = 0.5 * (y[0] + y[1]);
        let side = 0.5 * (y[0] - y[1]) * w;
        (mid + side, mid - side)
    }

    /// Back to rest, its glides at their targets.
    pub fn reset(&mut self) {
        self.hold.reset();
        for f in &mut self.prefilters {
            f.reset();
        }
        for r in &mut self.recon {
            r.reset();
        }
        for f in self.high.iter_mut().chain(&mut self.low) {
            f.reset();
        }
        self.width.snap(self.width.target());
    }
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

    /// A return with `globals` changed from the defaults.
    fn ret(globals: &[(Global, f32)]) -> (Return, StepTable) {
        let mut values = DEFAULTS;
        for &(g, x) in globals {
            values[Param::Global(g).slot()] = x;
        }
        (Return::new(&values, SR), StepTable::for_rate(SR))
    }

    /// The gain, in dB, for a sine at `hz` on both sides (mid).
    fn gain_db(globals: &[(Global, f32)], hz: f32) -> f32 {
        let (mut r, table) = ret(globals);
        let n = 48_000;
        let (mut e_in, mut e_out) = (0.0f64, 0.0f64);
        for i in 0..n {
            let x = (std::f32::consts::TAU * hz * i as f32 / SR).sin() * 0.5;
            let (l, _) = r.tick((x, x), &table);
            if i >= n / 2 {
                e_in += f64::from(x * x);
                e_out += f64::from(l * l);
            }
        }
        (10.0 * (e_out / e_in).log10()) as f32
    }

    const CLEAN: [(Global, f32); 3] = [
        (Global::ReturnDegrade, 0.0),
        (Global::ReturnHp, 20.0),
        (Global::ReturnLp, 20_000.0),
    ];

    #[test]
    fn high_pass_and_low_pass_at_their_cutoffs() {
        for hp in [100.0, 500.0] {
            let set = [CLEAN[0], (Global::ReturnHp, hp), CLEAN[2]];
            let (at, octave_down, pass) = (
                gain_db(&set, hp),
                gain_db(&set, hp / 2.0),
                gain_db(&set, hp * 8.0),
            );
            println!(
                "high-pass {hp}: {at:.2} dB at, {octave_down:.1} an octave down, {pass:.2} three up"
            );
            assert!(
                (at + 3.01).abs() < 0.2 && (octave_down + 12.3).abs() < 1.0 && pass.abs() < 0.1
            );
        }
        for lp in [2_000.0, 9_000.0] {
            let set = [CLEAN[0], CLEAN[1], (Global::ReturnLp, lp)];
            let (at, octave_up, pass) = (
                gain_db(&set, lp),
                gain_db(&set, lp * 2.0),
                gain_db(&set, lp / 8.0),
            );
            println!(
                "low-pass {lp}: {at:.2} dB at, {octave_up:.1} an octave up, {pass:.2} three down"
            );
            assert!((at + 3.01).abs() < 0.3 && octave_up < -11.0 && pass.abs() < 0.1);
        }
    }

    #[test]
    fn width_scales_the_side() {
        // A sine on the left alone: as much side as mid. Out, the side's
        // energy against the mid's is the width squared.
        for w in [0.0, 0.5, 1.0, 2.0] {
            let (mut r, table) = ret(&[CLEAN[0], CLEAN[1], CLEAN[2], (Global::ReturnWidth, w)]);
            let (mut mid, mut side) = (0.0f64, 0.0f64);
            for i in 0..24_000 {
                let x = (std::f32::consts::TAU * 1_000.0 * i as f32 / SR).sin();
                let (l, rt) = r.tick((x, 0.0), &table);
                if i > 1_000 {
                    mid += f64::from(0.5 * (l + rt)).powi(2);
                    side += f64::from(0.5 * (l - rt)).powi(2);
                }
            }
            let db = 10.0 * (side / mid).log10();
            let want = 20.0 * f64::from(w).log10();
            println!("width {w}: side against mid {db:.2} dB");
            assert!(
                if w == 0.0 {
                    side == 0.0
                } else {
                    (db - want).abs() < 0.01
                },
                "{w}: {db}"
            );
        }
    }

    #[test]
    fn off_it_passes_the_signal_as_the_voices_bypass_does() {
        // Degrade off, filters wide open: the input, late by the hold,
        // through the two Butterworths only.
        let (mut r, table) = ret(&[
            (Global::ReturnDegrade, 0.0),
            (Global::ReturnHp, 20.0),
            (Global::ReturnLp, 20_000.0),
        ]);
        let n = Hold::<2>::LATENCY;
        let out: Vec<f32> = (0..n + 2)
            .map(|i| r.tick((if i == 0 { 1.0 } else { 0.0 }, 0.0), &table).0)
            .collect();
        assert!(out[..n].iter().all(|&s| s == 0.0));
        assert!(out[n] > 0.5, "{out:?}");
    }

    #[test]
    fn the_dac_quantises_at_its_bits_and_images_at_its_clock() {
        // A 1 kHz sine at −6 dB: the error's level against it, by bits,
        // against 12 bits' (74 dB down, so near enough clean).
        let snr = |bits: f32| {
            let (mut deg, table) = ret(&[
                (Global::ReturnDacBits, bits),
                (Global::ReturnClock, 48_000.0),
                CLEAN[1],
                CLEAN[2],
            ]);
            let (mut clean, _) = ret(&[
                (Global::ReturnDacBits, 0.0),
                (Global::ReturnClock, 48_000.0),
                CLEAN[1],
                CLEAN[2],
            ]);
            let (mut s, mut e) = (0.0f64, 0.0f64);
            for i in 0..48_000 {
                let x = (std::f32::consts::TAU * 1_000.0 * i as f32 / SR).sin() * 0.5;
                let (a, _) = deg.tick((x, x), &table);
                let (b, _) = clean.tick((x, x), &table);
                if i > 2_000 {
                    s += f64::from(b * b);
                    e += f64::from((a - b) * (a - b));
                }
            }
            10.0 * (s / e).log10()
        };
        let (four, six, eight) = (snr(3.0), snr(2.0), snr(1.0));
        println!("SNR: 4 bits {four:.1} dB, 6 bits {six:.1} dB, 8 bits {eight:.1} dB");
        assert!((eight - four - 24.0).abs() < 2.0);
        // Through the return's stage the steps aren't even (6 bits sits
        // 16 dB over 4 and 8 under 8): between, clearly apart from both.
        assert!(
            four + 6.0 < six && six + 6.0 < eight,
            "{four} {six} {eight}"
        );
        // The clock: a 5 kHz sine at 24 kHz images at 19 kHz, then the
        // reconstruction takes it down; at 12 kHz the sine itself is
        // above the input filter's knee, and the image at 7 kHz.
        let image = |clock: f32, hz: f32| {
            let (mut r, table) = ret(&[
                (Global::ReturnClock, clock),
                (Global::ReturnDacBits, 0.0),
                CLEAN[1],
                CLEAN[2],
            ]);
            let out: Vec<f32> = (0..48_000)
                .map(|i| {
                    let x = (std::f32::consts::TAU * 5_000.0 * i as f32 / SR).sin() * 0.5;
                    r.tick((x, x), &table).0
                })
                .collect();
            let tail = &out[24_000..];
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, &y) in tail.iter().enumerate() {
                let p = std::f64::consts::TAU * f64::from(hz) * i as f64 / f64::from(SR);
                re += f64::from(y) * p.cos();
                im += f64::from(y) * p.sin();
            }
            let amp = 2.0 * (re * re + im * im).sqrt() / tail.len() as f64;
            (20.0 * (amp / 0.5).log10()) as f32
        };
        let (at24, at12) = (image(24_000.0, 19_000.0), image(12_000.0, 7_000.0));
        println!(
            "5 kHz: its image at 19 kHz (clock 24 k) {at24:.1} dB, at 7 kHz (clock 12 k) {at12:.1} dB"
        );
        assert!(at24 < -30.0 && at12 > -40.0);
    }
}
