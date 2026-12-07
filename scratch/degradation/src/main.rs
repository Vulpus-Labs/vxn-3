//! Ticket 0004's harness: the degradation stage's zero-order hold at
//! fractional clock rates, with and without step residuals, measured for
//! aliasing and cost. Not shipped; run with
//! `cargo run --release -p degradation-measure`.
//!
//! A DAC clocked at `fc` holds each sample for `1/fc`: a staircase. Its
//! spectrum is the input's at `|k·fc ± f|` for every `k`, each weighted
//! by `sinc((f + k·fc) / fc)`. The components below the host's Nyquist
//! are wanted (they are the machine's images and grain); those above
//! fold back when the staircase is rendered at the host rate, and that
//! folding is the aliasing measured here.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    clippy::too_many_lines,
    clippy::needless_range_loop,
    clippy::format_push_string,
    missing_docs
)]

use std::f64::consts::PI;
use std::hint::black_box;
use std::time::Instant;

use vxn3_dsp::{Noise, OnePole, Svf};

// ---------------------------------------------------------------- kernels

/// How a hold step is drawn at the host rate.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kernel {
    /// The staircase sampled as it is.
    Naive,
    /// `vxn3_dsp::blep`: the two-sample polynomial residual.
    Poly,
    /// A windowed-sinc residual table, `z` zero crossings each side.
    Table(usize),
}

impl Kernel {
    fn name(self) -> String {
        match self {
            Kernel::Naive => "naive".into(),
            Kernel::Poly => "polyBLEP (2)".into(),
            Kernel::Table(z) => format!("table ({})", 2 * z),
        }
    }
}

/// A windowed-sinc step residual, `r(t) = S(t) − H(t)` on `[−z, z]`.
/// The smooth `S` is tabulated `PHASES` times per sample and `H`, the
/// unit step, subtracted exactly: interpolating `r` itself would read
/// across its jump at 0 whenever a step lands a rounding error after a
/// sample.
struct Table {
    z: usize,
    s: Vec<f32>,
}

const PHASES: usize = 512;

impl Table {
    fn new(z: usize) -> Self {
        // Cutoff a little under Nyquist; Kaiser window.
        let cut = 0.9;
        let beta = 8.0;
        let n = 2 * z * PHASES;
        let i0 = |x: f64| {
            let (mut s, mut t, q) = (1.0, 1.0, x * x / 4.0);
            let mut k = 1.0;
            while t > 1e-12 * s {
                t *= q / (k * k);
                s += t;
                k += 1.0;
            }
            s
        };
        let mut kern = vec![0.0f64; n + 1];
        for (i, k) in kern.iter_mut().enumerate() {
            let t = i as f64 / PHASES as f64 - z as f64;
            let x = PI * cut * t;
            let sinc = if x.abs() < 1e-12 { 1.0 } else { x.sin() / x };
            let r = t / z as f64;
            let w = i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0(beta);
            *k = cut * sinc * w;
        }
        let total: f64 = kern.iter().sum();
        let mut acc = 0.0;
        let s = kern
            .iter()
            .map(|k| {
                acc += k / total;
                acc as f32
            })
            .collect();
        Self { z, s }
    }

    /// The residual at `t` samples after the step (`|t| < z`).
    #[inline]
    fn at(&self, t: f32) -> f32 {
        let x = (t + self.z as f32) * PHASES as f32;
        let i = x as usize;
        let f = x - i as f32;
        let a = self.s[i];
        let b = self.s[(i + 1).min(self.s.len() - 1)];
        let h = if t >= 0.0 { 1.0 } else { 0.0 };
        a + (b - a) * f - h
    }
}

// ------------------------------------------------------------- the hold

/// Cubic Hermite read of `x` at fractional index `t`.
#[inline]
fn hermite(x: &[f32], t: f64) -> f32 {
    let i = t.floor() as isize;
    let f = (t - i as f64) as f32;
    let get = |k: isize| {
        if k < 0 || k as usize >= x.len() {
            0.0
        } else {
            x[k as usize]
        }
    };
    let (xm, x0, x1, x2) = (get(i - 1), get(i), get(i + 1), get(i + 2));
    let c1 = 0.5 * (x1 - xm);
    let c2 = xm - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
    let c3 = 0.5 * (x2 - xm) + 1.5 * (x0 - x1);
    ((c3 * f + c2) * f + c1) * f + x0
}

/// Where the DAC's samples come from.
enum Source<'a> {
    /// A sine at `f` Hz, read exactly at each clock instant.
    Sine(f64),
    /// A host-rate signal, read by cubic Hermite at each clock instant.
    Host(&'a [f32]),
}

/// Render `len` host samples of the staircase clocked at `fc`, drawn
/// with `kernel`, latency removed.
fn hold(src: &Source, fs: f64, fc: f64, len: usize, kernel: Kernel) -> Vec<f32> {
    let period = fs / fc; // host samples per clock
    let table = match kernel {
        Kernel::Table(z) => Some(Table::new(z)),
        _ => None,
    };
    let z = table.as_ref().map_or(1, |t| t.z);
    let pad = z + 2;
    let mut naive = vec![0.0f32; len + 2 * pad];
    let mut corr = vec![0.0f32; len + 2 * pad];
    let read = |t: f64| -> f32 {
        match src {
            Source::Sine(f) => (2.0 * PI * f * t / fs).sin() as f32,
            Source::Host(x) => hermite(x, t),
        }
    };
    let mut held = 0.0f32;
    let mut m = 0usize;
    let mut next = 0.0f64;
    for n in 0..len + pad {
        // Clock events in (n − 1, n].
        while next <= n as f64 {
            let v = read(next);
            let h = v - held;
            held = v;
            let t = next;
            match (kernel, &table) {
                (Kernel::Poly, _) => {
                    let d = (n as f64 - t) as f32;
                    let (before, at) = vxn3_dsp::blep(d);
                    if n > 0 {
                        corr[n - 1] += h * before;
                    }
                    corr[n] += h * at;
                }
                (Kernel::Table(_), Some(tab)) => {
                    let lo = (t - z as f64).ceil().max(0.0) as usize;
                    let hi = ((t + z as f64).floor() as usize).min(len + 2 * pad - 1);
                    for k in lo..=hi {
                        let dt = (k as f64 - t) as f32;
                        if dt.abs() < z as f32 {
                            corr[k] += h * tab.at(dt);
                        }
                    }
                }
                _ => {}
            }
            m += 1;
            next = m as f64 * period;
        }
        naive[n] = held;
    }
    (0..len).map(|n| naive[n] + corr[n]).collect()
}

// ------------------------------------------------------------- spectra

fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        for s in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (sn, cs) = (ang * k as f64).sin_cos();
                let (a, b) = (s + k, s + k + len / 2);
                let (tr, ti) = (re[b] * cs - im[b] * sn, re[b] * sn + im[b] * cs);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len <<= 1;
    }
}

/// Power spectrum, Blackman-Harris windowed, bins `0..=n/2`.
fn power(x: &[f32], window: bool) -> Vec<f64> {
    let n = x.len();
    let mut re: Vec<f64> = x
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let w = if window {
                let t = 2.0 * PI * i as f64 / n as f64;
                0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos()
            } else {
                1.0
            };
            f64::from(s) * w
        })
        .collect();
    let mut im = vec![0.0; n];
    fft(&mut re, &mut im);
    (0..=n / 2).map(|k| re[k] * re[k] + im[k] * im[k]).collect()
}

fn db(p: f64) -> f64 {
    10.0 * p.max(1e-30).log10()
}

const N: usize = 1 << 16;
const LOBE: f64 = 6.0;

/// The staircase of a sine at `f`, clock `fc`, host `fs`: aliasing below
/// 20 kHz against the wanted components' power, in dB.
fn sine_aliasing(f: f64, fc: f64, fs: f64, kernel: Kernel, hermite_read: bool) -> f64 {
    let y = if hermite_read {
        let x: Vec<f32> = (0..N + 4 * N / 8)
            .map(|i| (2.0 * PI * f * i as f64 / fs).sin() as f32)
            .collect();
        hold(&Source::Host(&x), fs, fc, N, kernel)
    } else {
        hold(&Source::Sine(f), fs, fc, N, kernel)
    };
    let p = power(&y, true);
    let bin = fs / N as f64;
    let nyq = fs / 2.0;
    // The wanted components' frequencies.
    let mut wanted = Vec::new();
    let kmax = (nyq / fc).ceil() as i64 + 2;
    for k in -kmax..=kmax {
        for s in [f, -f] {
            let fr = (k as f64 * fc + s).abs();
            if fr < nyq {
                wanted.push(fr);
            }
        }
    }
    let is_wanted = |b: usize| {
        let fr = b as f64 * bin;
        wanted.iter().any(|&w| (fr - w).abs() <= LOBE * bin)
    };
    let (mut want, mut alias) = (0.0, 0.0);
    for (b, &pw) in p.iter().enumerate().skip(1) {
        let fr = b as f64 * bin;
        if is_wanted(b) {
            want += pw;
        } else if fr < 20_000.0 {
            alias += pw;
        }
    }
    db(alias / want)
}

/// A synthesised snare at the host rate: two decaying modes with a
/// pitch drop and high-passed noise.
fn snare(fs: f64, len: usize) -> Vec<f32> {
    let mut noise = Noise::new(7);
    let mut hp = OnePole::new(1_500.0, fs as f32);
    let (mut p1, mut p2) = (0.0f64, 0.0f64);
    (0..len)
        .map(|i| {
            let t = i as f64 / fs;
            let bend = 1.0 + 0.5 * (-t / 0.01).exp();
            p1 += 2.0 * PI * 180.0 * bend / fs;
            p2 += 2.0 * PI * 330.0 * bend / fs;
            let body = 0.5 * p1.sin() * (-t / 0.12).exp() + 0.3 * p2.sin() * (-t / 0.08).exp();
            let n = hp.tick(noise.tick()).1 * (-t / 0.18).exp() as f32;
            (body as f32 + 0.5 * n) * 0.8
        })
        .collect()
}

/// The snare's staircase drawn with `kernel`, against a long table's:
/// the error below `limit` Hz against the reference's power there, in dB.
fn snare_error(fc: f64, fs: f64, kernel: Kernel, limit: f64) -> f64 {
    let len = (fs * 0.6) as usize;
    let n = len.next_power_of_two();
    let x = snare(fs, len);
    let reference = hold(&Source::Host(&x), fs, fc, n, Kernel::Table(32));
    let y = hold(&Source::Host(&x), fs, fc, n, kernel);
    let e: Vec<f32> = y.iter().zip(&reference).map(|(a, b)| a - b).collect();
    let pe = power(&e, false);
    let pr = power(&reference, false);
    let bin = fs / n as f64;
    let band = |p: &[f64]| -> f64 {
        p.iter()
            .enumerate()
            .filter(|(b, _)| (*b as f64) * bin < limit)
            .map(|(_, v)| v)
            .sum()
    };
    db(band(&pe) / band(&pr))
}

// ---------------------------------------------------------------- costs

/// A clock shared by `L` layers: the per-host-sample work of the hold.
struct Zoh<const L: usize> {
    period: f64,
    next: f64,
    now: f64,
    held: [f32; L],
    /// The held values, delayed with the corrections.
    hist: [[f32; 64]; L],
    out: [[f32; 64]; L],
    at: usize,
    kernel: Kernel,
    table: Option<Table>,
    z: usize,
}

impl<const L: usize> Zoh<L> {
    fn new(fs: f64, fc: f64, kernel: Kernel) -> Self {
        let table = match kernel {
            Kernel::Table(z) => Some(Table::new(z)),
            _ => None,
        };
        let z = table.as_ref().map_or(1, |t| t.z);
        Self {
            period: fs / fc,
            next: 0.0,
            now: 0.0,
            held: [0.0; L],
            hist: [[0.0; 64]; L],
            out: [[0.0; 64]; L],
            at: 0,
            kernel,
            table,
            z,
        }
    }

    /// One host sample: `input` is the layers' host-rate samples (read
    /// at the clock instant by linear interpolation from the last two).
    #[inline]
    fn tick(&mut self, prev: [f32; L], input: [f32; L]) -> [f32; L] {
        let mask = 63;
        while self.next <= self.now {
            let frac = (self.now - self.next) as f32; // d: how long ago
            let mut h = [0.0f32; L];
            for l in 0..L {
                let v = input[l] + (prev[l] - input[l]) * frac;
                h[l] = v - self.held[l];
                self.held[l] = v;
            }
            match (self.kernel, &self.table) {
                (Kernel::Poly, _) => {
                    let (b, a) = vxn3_dsp::blep(frac);
                    for l in 0..L {
                        self.out[l][(self.at + 63) & mask] += h[l] * b;
                        self.out[l][self.at] += h[l] * a;
                    }
                }
                (Kernel::Table(_), Some(t)) => {
                    // Samples at − z ..= at + z − 1: `frac` after the step
                    // at `at`, so `k − z + frac` at each. The taps are
                    // looked up once and shared by the layers.
                    let mut taps = [0.0f32; 64];
                    for (k, tap) in taps.iter_mut().enumerate().take(2 * self.z) {
                        *tap = t.at(k as f32 - self.z as f32 + frac);
                    }
                    for l in 0..L {
                        for (k, tap) in taps.iter().enumerate().take(2 * self.z) {
                            self.out[l][(self.at + k + 64 - self.z) & mask] += h[l] * tap;
                        }
                    }
                }
                _ => {}
            }
            self.next += self.period;
        }
        // `at − z` takes no more corrections: it is final.
        let read = (self.at + 64 - self.z) & mask;
        let mut y = [0.0; L];
        for l in 0..L {
            self.hist[l][self.at] = self.held[l];
            y[l] = self.out[l][read] + self.hist[l][read];
            self.out[l][read] = 0.0;
        }
        self.at = (self.at + 1) & mask;
        self.now += 1.0;
        y
    }
}

/// ns per call of `f`, over `n` calls.
fn time(n: usize, mut f: impl FnMut(usize)) -> f64 {
    for i in 0..n / 10 {
        f(i);
    }
    let t = Instant::now();
    for i in 0..n {
        f(i);
    }
    t.elapsed().as_secs_f64() * 1e9 / n as f64
}

fn quantise(x: f32, bits: u32, mu: bool) -> f32 {
    let q = (1u32 << (bits - 1)) as f32;
    if mu {
        let m = 255.0f32;
        let c = x.signum() * (1.0 + m * x.abs().min(1.0)).ln() / (1.0 + m).ln();
        let c = (c * q).round() / q;
        c.signum() * ((1.0 + m).powf(c.abs()) - 1.0) / m
    } else {
        ((x * q).round() / q).clamp(-1.0, 1.0)
    }
}

fn costs() {
    let fs = 48_000.0;
    let n = 4_800_000;
    let mut noise = Noise::new(1);
    let input: Vec<f32> = (0..4096).map(|_| noise.tick()).collect();
    println!("\n## Cost, ns per host sample (48 kHz, M3, release)\n");
    println!("| stage | clock 12 kHz | clock 24 kHz | clock 44 kHz |");
    println!("|---|---:|---:|---:|");
    for kernel in [
        Kernel::Naive,
        Kernel::Poly,
        Kernel::Table(4),
        Kernel::Table(8),
    ] {
        for layers in [1usize, 3] {
            let mut row = format!(
                "| hold, {}, {layers} layer{} |",
                kernel.name(),
                if layers == 1 { "" } else { "s" }
            );
            for fc in [12_000.0, 24_000.0, 44_000.0] {
                let ns = if layers == 1 {
                    let mut z = Zoh::<1>::new(fs, fc, kernel);
                    time(n, |i| {
                        let a = input[i & 4095];
                        let b = input[(i + 1) & 4095];
                        black_box(z.tick([a], [b]));
                    })
                } else {
                    let mut z = Zoh::<3>::new(fs, fc, kernel);
                    time(n, |i| {
                        let a = input[i & 4095];
                        let b = input[(i + 1) & 4095];
                        black_box(z.tick([a, b, a], [b, a, b]));
                    })
                };
                row += &format!(" {ns:.1} |");
            }
            println!("{row}");
        }
    }
    // Quantisers run once per clock tick; given per tick and per host
    // sample at 24 kHz.
    let mut x = 0.0f32;
    let lin = time(n, |i| {
        x = black_box(quantise(input[i & 4095], 12, false));
    });
    let mu = time(n, |i| {
        x = black_box(quantise(input[i & 4095], 8, true));
    });
    black_box(x);
    println!(
        "| quantiser, linear (per clock tick) | {:.1} | {:.1} | {:.1} |",
        lin * 0.25,
        lin * 0.5,
        lin * 44.0 / 48.0
    );
    println!(
        "| quantiser, µ-law (per clock tick) | {:.1} | {:.1} | {:.1} |",
        mu * 0.25,
        mu * 0.5,
        mu * 44.0 / 48.0
    );
    let mut one = OnePole::new(8_000.0, fs as f32);
    let p1 = time(n, |i| {
        black_box(one.tick(input[i & 4095]));
    });
    println!("| input filter (one-pole) | {p1:.1} | {p1:.1} | {p1:.1} |");
    for poles in [2, 4, 6] {
        let mut f = [Svf::new(9_000.0, 0.7, fs as f32); 3];
        let ns = time(n, |i| {
            let mut y = input[i & 4095];
            for s in f.iter_mut().take(poles / 2) {
                y = s.tick(y).low;
            }
            black_box(y);
        });
        println!("| reconstruction, {poles} poles | {ns:.1} | {ns:.1} | {ns:.1} |");
    }
    // Retuned every sample (tracking a moving clock).
    let mut f = [Svf::new(9_000.0, 0.7, fs as f32); 3];
    let ns = time(n, |i| {
        let mut y = input[i & 4095];
        for s in &mut f {
            s.set(8_000.0 + (i & 1023) as f32, 0.7, fs as f32);
            y = s.tick(y).low;
        }
        black_box(y);
    });
    println!("| reconstruction, 6 poles, retuned every sample | {ns:.1} | {ns:.1} | {ns:.1} |");
}

fn main() {
    if std::env::args().any(|a| a == "--debug") {
        for k in [Kernel::Poly, Kernel::Table(8)] {
            let (fs, fc, f) = (48_000.0, 11_025.0, 1_000.0);
            let y = hold(&Source::Sine(f), fs, fc, N, k);
            let p = power(&y, true);
            let bin = fs / N as f64;
            let mut wanted = Vec::new();
            for kk in -8i64..=8 {
                for sgn in [f, -f] {
                    let fr = (kk as f64 * fc + sgn).abs();
                    if fr < fs / 2.0 {
                        wanted.push(fr);
                    }
                }
            }
            let top = p.iter().copied().fold(0.0, f64::max);
            let mut v: Vec<(usize, f64)> = p
                .iter()
                .copied()
                .enumerate()
                .filter(|(b, _)| {
                    let fr = *b as f64 * bin;
                    fr < 20_000.0 && !wanted.iter().any(|w| (fr - w).abs() <= LOBE * bin)
                })
                .map(|(b, pw)| (b, pw / top))
                .collect();
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
            println!("{}:", k.name());
            for (b, pw) in v.iter().take(24) {
                println!("  {:8.1} Hz {:6.1} dB", *b as f64 * bin, db(*pw));
            }
        }
        return;
    }
    let kernels = [
        Kernel::Naive,
        Kernel::Poly,
        Kernel::Table(4),
        Kernel::Table(8),
        Kernel::Table(16),
    ];
    for fs in [48_000.0, 96_000.0] {
        println!("\n## Sine aliasing, host {} kHz\n", fs / 1000.0);
        println!(
            "Aliasing below 20 kHz against the wanted components (dB); clock in kHz, sine 1 kHz | 5 kHz.\n"
        );
        let clocks = [
            4_100.0, 7_900.0, 11_025.0, 16_300.0, 22_050.0, 31_250.0, 40_000.0, 47_500.0,
        ];
        let mut head = "| kernel |".to_string();
        let mut rule = "|---|".to_string();
        for c in clocks {
            head += &format!(" {} |", c / 1000.0);
            rule += "---:|";
        }
        println!("{head}\n{rule}");
        for k in kernels {
            let mut row = format!("| {} |", k.name());
            for fc in clocks {
                let a = sine_aliasing(1_000.0, fc, fs, k, false);
                let b = sine_aliasing(5_000.0, fc, fs, k, false);
                row += &format!(" {a:.0} / {b:.0} |");
            }
            println!("{row}");
        }
        if fs < 50_000.0 {
            println!(
                "\nThe same, 5 kHz sine read from the host rate by cubic Hermite (table (16) and polyBLEP):\n"
            );
            let mut row = "| polyBLEP, Hermite read |".to_string();
            let mut row2 = "| table (16), Hermite read |".to_string();
            for fc in clocks {
                row += &format!(
                    " {:.0} |",
                    sine_aliasing(5_000.0, fc, fs, Kernel::Poly, true)
                );
                row2 += &format!(
                    " {:.0} |",
                    sine_aliasing(5_000.0, fc, fs, Kernel::Table(8), true)
                );
            }
            println!("{head}\n{rule}\n{row}\n{row2}");
        }
        println!("\n## Snare, host {} kHz\n", fs / 1000.0);
        println!(
            "Error against a 64-tap table, against the reference's power, below 20 kHz | below 15 kHz (dB).\n"
        );
        let clocks = [8_000.0, 16_000.0, 26_040.0, 40_000.0];
        let mut head = "| kernel |".to_string();
        let mut rule = "|---|".to_string();
        for c in clocks {
            head += &format!(" {} |", c / 1000.0);
            rule += "---:|";
        }
        println!("{head}\n{rule}");
        for k in kernels {
            let mut row = format!("| {} |", k.name());
            for fc in clocks {
                row += &format!(
                    " {:.0} / {:.0} |",
                    snare_error(fc, fs, k, 20_000.0),
                    snare_error(fc, fs, k, 15_000.0)
                );
            }
            println!("{row}");
        }
    }
    costs();
}
