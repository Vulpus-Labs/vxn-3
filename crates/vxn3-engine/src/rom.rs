//! The PCM layer's ROM (ADR 0001 §3): a few hits, synthesised once per
//! process from fixed seeds, at 48 kHz and full quality, and shared by
//! every instance. Each hit has three velocity layers (soft, middle,
//! hard: the strike changes, not only the level) and four variants (the
//! seeds change and the strike moves a little).
//!
//! The hits are modal sketches of acoustic ones: damped partials struck
//! by an excitation whose hardness sets their brightness and attack, and
//! filtered noise. Each is band-limited to 16 kHz (a 141-tap Kaiser
//! low-pass, stopband from 18 kHz) so the [`Resampler`] reads it without
//! images two octaves down; each is trimmed where it falls below −100 dB.
//!
//! The strikes reach that band on purpose (0034): a stick's or beater's
//! click, bright wires and cymbals, so a DAC clocked below the band has
//! something to fold into the audible range.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread::JoinHandle;
use vxn3_dsp::{Noise, Resampler, Svf};

/// The ROM's sample rate.
pub const ROM_RATE: f32 = 48_000.0;

/// The hits, in PCM Hit's order.
pub const HITS: usize = 9;

/// Velocity layers per hit.
pub const VELOCITY_LAYERS: usize = 3;

/// Variants per layer.
pub const VARIANTS: usize = 4;

/// Each layer's hardness, soft to hard.
const HARDNESS: [f64; VELOCITY_LAYERS] = [0.15, 0.5, 0.9];

/// Each layer's peak level, soft to hard.
const PEAK: [f64; VELOCITY_LAYERS] = [0.45, 0.68, 0.9];

/// Each hit's length before trimming, in seconds.
const LENGTH: [f64; HITS] = [0.5, 0.5, 0.25, 0.6, 0.8, 2.0, 2.0, 0.8, 1.4];

/// Where one sound sits in the ROM.
#[derive(Clone, Copy, Debug, Default)]
struct Span {
    /// Its first sample.
    start: usize,
    /// Its length.
    len: usize,
}

/// One sound, padded for the resampler.
#[derive(Clone, Copy, Debug)]
pub struct Sound<'a> {
    /// The sound with [`Resampler::PAD`] zeros either side.
    pub samples: &'a [f32],
    /// Its length, without the padding: it plays from index
    /// `Resampler::PAD` to `Resampler::PAD + len`.
    pub len: usize,
}

/// The generated hits and the reader for them.
#[derive(Debug)]
pub struct Rom {
    data: Box<[f32]>,
    spans: [[[Span; VARIANTS]; VELOCITY_LAYERS]; HITS],
    /// The windowed-sinc reader.
    pub reader: Resampler,
}

static ROM: OnceLock<Rom> = OnceLock::new();

/// The generator's thread while it may still be running.
static GENERATOR: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// Set to stop the generator early: no engine is left to want the ROM.
static CANCEL: AtomicBool = AtomicBool::new(false);

/// How many engines have [`Rom::load`]ed and not yet [`Rom::release`]d.
static USERS: AtomicUsize = AtomicUsize::new(0);

impl Rom {
    /// Start generating the process's ROM on a thread of its own, unless
    /// it's done or under way: it takes a while, and the host mustn't
    /// wait for it. [`ready`](Self::ready) has it when it's done. Should
    /// no thread start, it's generated here instead. Each call is paired
    /// with a [`release`](Self::release). Never on the audio thread.
    pub fn load() {
        USERS.fetch_add(1, Ordering::AcqRel);
        if ROM.get().is_some() {
            return;
        }
        let mut generator = GENERATOR.lock().unwrap_or_else(PoisonError::into_inner);
        if generator.is_some() {
            return;
        }
        CANCEL.store(false, Ordering::Release);
        let spawned = std::thread::Builder::new()
            .name("vxn3-rom".into())
            .spawn(|| {
                if let Some(rom) = Self::generate_unless(&CANCEL) {
                    let _ = ROM.set(rom);
                }
            });
        match spawned {
            Ok(handle) => *generator = Some(handle),
            Err(_) => {
                ROM.get_or_init(Self::generate);
            }
        }
    }

    /// An engine's done with the ROM. When the last is, the generator, if
    /// it's still running, is stopped and joined: a host may unload the
    /// plugin next, and a thread left running in its code then crashes
    /// the host (Windows, 0075's release build). A later
    /// [`load`](Self::load) starts it again. Never on the audio thread.
    pub fn release() {
        if USERS.fetch_sub(1, Ordering::AcqRel) != 1 {
            return;
        }
        let mut generator = GENERATOR.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handle) = generator.take() {
            CANCEL.store(true, Ordering::Release);
            let _ = handle.join();
        }
    }

    /// Whether the generator's thread is still held: started and not yet
    /// joined by the last [`release`](Self::release).
    #[must_use]
    pub fn generating() -> bool {
        GENERATOR
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    }

    /// The process's ROM if it's been generated. Never blocks or
    /// allocates: one atomic load, safe on the audio thread.
    #[must_use]
    pub fn ready() -> Option<&'static Self> {
        ROM.get()
    }

    /// The process's ROM, waiting for it (or generating it here) if need
    /// be: for tests and offline renders, never the audio thread.
    pub fn get() -> &'static Self {
        ROM.get_or_init(Self::generate)
    }

    /// A fresh ROM. Allocates and takes a while; [`get`](Self::get)
    /// shares one.
    ///
    /// # Panics
    ///
    /// Never: nothing cancels it.
    #[must_use]
    pub fn generate() -> Self {
        Self::generate_unless(&AtomicBool::new(false)).expect("never cancelled")
    }

    /// A fresh ROM, or `None` as soon as `cancel` is set (it's checked
    /// between sounds).
    fn generate_unless(cancel: &AtomicBool) -> Option<Self> {
        let fir = band_limit();
        let pad = Resampler::PAD;
        let mut data = Vec::new();
        let mut spans = [[[Span::default(); VARIANTS]; VELOCITY_LAYERS]; HITS];
        for (hit, hit_spans) in spans.iter_mut().enumerate() {
            for variant in 0..VARIANTS {
                let mut rng = Rng::new(0x5EED_0000 + 0x100 * hit as u64 + variant as u64);
                // A variant's seed for its parts, and its nudges.
                let seed = rng.next();
                let nudge = Nudge {
                    hard: 0.06 * rng.bipolar(),
                    tune: 1.0 + 0.012 * rng.bipolar(),
                    decay: 1.0 + 0.06 * rng.bipolar(),
                };
                for (layer, layer_spans) in hit_spans.iter_mut().enumerate() {
                    if cancel.load(Ordering::Acquire) {
                        return None;
                    }
                    let strike = Strike {
                        hard: (HARDNESS[layer] + nudge.hard).clamp(0.0, 1.0),
                        tune: nudge.tune,
                        decay: nudge.decay,
                    };
                    let mut raw = render(hit, seed, strike);
                    fade_out(&mut raw);
                    let mut x = filter(&raw, &fir);
                    finish(&mut x, PEAK[layer]);
                    data.resize(data.len() + pad, 0.0);
                    layer_spans[variant] = Span {
                        start: data.len(),
                        len: x.len(),
                    };
                    data.extend_from_slice(&x);
                }
            }
        }
        data.resize(data.len() + pad, 0.0);
        Some(Self {
            data: data.into_boxed_slice(),
            spans,
            reader: Resampler::new(),
        })
    }

    /// Hit `hit`'s velocity layer `layer`, variant `variant`.
    #[must_use]
    pub fn sound(&self, hit: usize, layer: usize, variant: usize) -> Sound<'_> {
        let s = self.spans[hit][layer][variant];
        let pad = Resampler::PAD;
        Sound {
            samples: &self.data[s.start - pad..s.start + s.len + pad],
            len: s.len,
        }
    }

    /// Its size in bytes.
    #[must_use]
    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(&*self.data)
    }

    /// Every sample, for hashing.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.data
    }
}

/// How a variant moves its strike.
struct Nudge {
    hard: f64,
    tune: f64,
    decay: f64,
}

/// How a sound is struck: `hard` in `0..=1`, and its variant's tune and
/// decay scales.
#[derive(Clone, Copy)]
struct Strike {
    hard: f64,
    tune: f64,
    decay: f64,
}

impl Strike {
    /// The excitation's corner: harder strikes reach higher partials.
    fn corner(self, soft: f64, octaves: f64) -> f64 {
        soft * octaves.exp2().powf(self.hard)
    }

    /// The attack's time constant in seconds: harder is faster.
    fn attack(self) -> f64 {
        0.0015 * 0.1f64.powf(self.hard)
    }
}

/// A partial's weight under an excitation cornering at `fc`.
fn bright(f: f64, fc: f64) -> f64 {
    1.0 / (1.0 + (f / fc).powi(2))
}

/// A 64-bit xorshift* for the generator's choices.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        let mut r = Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        r.next();
        r
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `0..1`.
    #[allow(clippy::cast_precision_loss)]
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in `-1..1`.
    fn bipolar(&mut self) -> f64 {
        2.0 * self.unit() - 1.0
    }

    /// Uniform in `lo..hi`.
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// A phase in `0..2π`.
    fn phase(&mut self) -> f64 {
        self.range(0.0, std::f64::consts::TAU)
    }

    /// A seed for a noise source.
    #[allow(clippy::cast_possible_truncation)]
    fn seed32(&mut self) -> u32 {
        (self.next() >> 32) as u32 | 1
    }
}

/// A sound being drawn: samples at the ROM's rate.
struct Canvas {
    x: Vec<f64>,
}

const SR: f64 = ROM_RATE as f64;

impl Canvas {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn new(seconds: f64) -> Self {
        Self {
            x: vec![0.0; (seconds * SR) as usize],
        }
    }

    /// A damped partial at `f` Hz from `at` seconds: `amp`, a T60 of
    /// `t60` seconds, an attack of time constant `attack`. Above 17 kHz,
    /// where the band limit's transition ends it, it is left out.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    fn partial(&mut self, at: f64, f: f64, amp: f64, t60: f64, attack: f64, phase: f64) {
        if f >= 17_000.0 || amp == 0.0 {
            return;
        }
        let start = (at * SR) as usize;
        let decay = (-6.907_755 / (t60 * SR)).exp();
        let rise = (-1.0 / (attack.max(1e-5) * SR)).exp();
        let (s, c) = (std::f64::consts::TAU * f / SR).sin_cos();
        let (mut re, mut im) = (phase.cos() * amp, phase.sin() * amp);
        let mut onset = 1.0;
        for y in self.x.iter_mut().skip(start) {
            *y += im * (1.0 - onset);
            onset *= rise;
            let r = re * c - im * s;
            im = (re * s + im * c) * decay;
            re = r * decay;
            if re.abs() + im.abs() < 1e-7 * amp {
                break;
            }
        }
    }

    /// A partial whose pitch falls from `f · bend` to `f`, the offset
    /// shrinking with time constant `fall`.
    #[allow(clippy::cast_precision_loss)]
    fn swept(&mut self, f: f64, bend: f64, fall: f64, amp: f64, t60: f64, attack: f64) {
        let decay = (-6.907_755 / (t60 * SR)).exp();
        let shrink = (-1.0 / (fall * SR)).exp();
        let rise = (-1.0 / (attack.max(1e-5) * SR)).exp();
        let (mut env, mut a, mut onset, mut phase) = (bend.ln(), amp, 1.0, 0.0f64);
        for y in &mut self.x {
            *y += a * (1.0 - onset) * phase.sin();
            phase += std::f64::consts::TAU * f * env.exp() / SR;
            env *= shrink;
            a *= decay;
            onset *= rise;
        }
    }

    /// Noise from `seed`, high-passed at `hp` and low-passed at `lp`
    /// (two poles each), from `at` seconds: `amp`, a T60 of `t60`, an
    /// attack of time constant `attack`.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::too_many_arguments
    )]
    fn noise(&mut self, seed: u32, at: f64, (hp, lp): (f64, f64), amp: f64, t60: f64, attack: f64) {
        let start = (at * SR) as usize;
        let mut n = Noise::new(seed);
        let sr = ROM_RATE;
        let mut high = Svf::new(hp as f32, 0.707, sr);
        let mut low = Svf::new(lp.min(20_000.0) as f32, 0.707, sr);
        let decay = (-6.907_755 / (t60 * SR)).exp();
        let rise = (-1.0 / (attack.max(1e-5) * SR)).exp();
        let (mut a, mut onset) = (amp, 1.0);
        for y in self.x.iter_mut().skip(start) {
            let v = low.tick(high.tick(n.tick()).high).low;
            *y += f64::from(v) * a * (1.0 - onset);
            a *= decay;
            onset *= rise;
            if a < 1e-7 {
                break;
            }
        }
    }

    /// A stick's or beater's click: noise across the ROM's band (2.5 to
    /// 18 kHz) from `at` seconds, `amp`, a T60 of `t60` and an instant
    /// attack. What a clock below the source's band folds down.
    fn click(&mut self, seed: u32, at: f64, amp: f64, t60: f64) {
        self.noise(seed, at, (2_500.0, 18_000.0), amp, t60, 0.000_02);
    }

    /// Noise through a band-pass at `f`, Q `q`; as [`noise`](Self::noise).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn band(&mut self, seed: u32, at: f64, (f, q): (f64, f64), amp: f64, t60: f64, attack: f64) {
        let start = (at * SR) as usize;
        let mut n = Noise::new(seed);
        let mut bp = Svf::new(f as f32, q as f32, ROM_RATE);
        let decay = (-6.907_755 / (t60 * SR)).exp();
        let rise = (-1.0 / (attack.max(1e-5) * SR)).exp();
        let (mut a, mut onset) = (amp, 1.0);
        for y in self.x.iter_mut().skip(start) {
            *y += f64::from(bp.tick(n.tick()).band) * a * (1.0 - onset);
            a *= decay;
            onset *= rise;
            if a < 1e-7 {
                break;
            }
        }
    }
}

/// A circular membrane's first modes, against its fundamental.
const MEMBRANE: [f64; 10] = [1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.50, 3.60, 4.06];

/// Hit `hit` struck as `s`, its parts from `seed`.
#[allow(
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::many_single_char_names
)]
fn render(hit: usize, seed: u64, s: Strike) -> Vec<f64> {
    let mut rng = Rng::new(seed);
    let mut c = Canvas::new(LENGTH[hit]);
    let h = s.hard;
    let atk = s.attack();
    match hit {
        // Kick: a swept fundamental, a weak overtone, a beater click,
        // saturated harder as it's struck harder.
        0 => {
            let f = 52.0 * s.tune;
            c.swept(f, 1.6 + 2.4 * h, 0.03, 1.0, 0.45 * s.decay, atk);
            c.swept(
                f * 2.4,
                1.3 + h,
                0.02,
                0.12 * bright(f * 2.4, s.corner(200.0, 3.0)),
                0.12,
                atk,
            );
            c.noise(
                rng.seed32(),
                0.0,
                (800.0, s.corner(2_500.0, 2.5)),
                0.12 + 0.5 * h,
                0.012,
                0.0002,
            );
            c.click(rng.seed32(), 0.0, 0.08 + 0.3 * h, 0.004);
            let g = 1.0 + 2.0 * h;
            let k = g.tanh();
            for y in &mut c.x {
                *y = (g * *y).tanh() / k;
            }
        }
        // Snare: the head's modes, bent down a little, and the wires.
        1 => {
            let f = 190.0 * s.tune;
            let fc = s.corner(500.0, 4.0);
            for (i, r) in MEMBRANE.iter().enumerate() {
                let amp = bright(f * r, fc) / (1.0 + 0.4 * i as f64);
                let t60 = 0.18 * s.decay * (1.0 - 0.05 * i as f64);
                c.partial(0.0, f * r, amp, t60, atk, rng.phase());
            }
            c.noise(
                rng.seed32(),
                0.0,
                (1_800.0, s.corner(8_000.0, 1.5)),
                0.5 + 0.6 * h,
                0.22 * s.decay,
                0.0008,
            );
            c.click(rng.seed32(), 0.0, 0.15 + 0.45 * h, 0.008);
        }
        // Rim: a stick across the hoop: hard, short, high partials and a
        // click over a little of the head.
        2 => {
            let fc = s.corner(2_500.0, 3.0);
            for f in [
                470.0, 1_180.0, 1_730.0, 2_390.0, 3_070.0, 4_520.0, 6_100.0, 8_300.0, 11_200.0,
                14_700.0,
            ] {
                let f = f * s.tune * rng.range(0.98, 1.02);
                let amp = rng.range(0.3, 1.0) * bright(f, fc);
                c.partial(
                    0.0,
                    f,
                    amp,
                    rng.range(0.04, 0.09) * s.decay,
                    atk * 0.3,
                    rng.phase(),
                );
            }
            for r in &MEMBRANE[..4] {
                c.partial(0.0, 190.0 * s.tune * r, 0.15, 0.08, atk, rng.phase());
            }
            c.noise(
                rng.seed32(),
                0.0,
                (2_000.0, s.corner(9_000.0, 1.5)),
                0.6,
                0.004,
                0.0001,
            );
            c.click(rng.seed32(), 0.0, 0.3 + 0.4 * h, 0.006);
        }
        // Clap: hands a few ms apart, then the room.
        3 => {
            let centre = 1_100.0 * s.tune * (1.0 + 0.5 * h);
            let mut at = 0.0;
            for burst in 0..4 {
                let last = burst == 3;
                let t60 = if last { 0.22 * s.decay } else { 0.025 };
                c.band(
                    rng.seed32(),
                    at,
                    (centre * rng.range(0.9, 1.1), 1.2),
                    1.0,
                    t60,
                    0.0003,
                );
                c.noise(
                    rng.seed32(),
                    at,
                    (3_000.0, 12_000.0),
                    0.15 + 0.35 * h,
                    t60 * 0.6,
                    0.0003,
                );
                at += rng.range(0.006, 0.012);
            }
            c.noise(
                rng.seed32(),
                0.01,
                (300.0, 2_500.0),
                0.12,
                0.35 * s.decay,
                0.005,
            );
        }
        // Tom: a lower head, its pitch falling further, and the stick.
        4 => {
            let f = 110.0 * s.tune;
            let fc = s.corner(300.0, 4.0);
            for (i, r) in MEMBRANE[..5].iter().enumerate() {
                let amp = bright(f * r, fc) * [1.0, 0.45, 0.3, 0.22, 0.15][i];
                c.swept(
                    f * r,
                    1.04 + 0.1 * h,
                    0.06,
                    amp,
                    0.55 * s.decay * (1.0 - 0.15 * i as f64),
                    atk,
                );
            }
            c.noise(
                rng.seed32(),
                0.0,
                (1_500.0, s.corner(7_000.0, 1.5)),
                0.2 + 0.4 * h,
                0.015,
                0.0001,
            );
            c.click(rng.seed32(), 0.0, 0.08 + 0.3 * h, 0.005);
        }
        // Crash: dense inharmonic partials and a noisy wash.
        5 => {
            let fc = s.corner(2_500.0, 2.0);
            for _ in 0..90 {
                let f = 300.0 * 55f64.powf(rng.unit()) * s.tune;
                let amp = rng.range(0.3, 1.0) * bright(f, fc) * 0.25;
                let t60 = rng.range(1.2, 2.2) * s.decay * (1.0 - 0.3 * f / 14_000.0);
                c.partial(0.0, f, amp, t60, 0.0005 + atk, rng.phase());
            }
            c.noise(
                rng.seed32(),
                0.0,
                (5_000.0, 17_000.0),
                0.35 + 0.3 * h,
                1.0 * s.decay,
                0.001,
            );
        }
        // Ride: a bell's few strong partials over a long, quieter wash,
        // and the stick's ping.
        6 => {
            let fb = 520.0 * s.tune;
            for (r, a) in [
                (1.0, 0.6),
                (2.02, 0.4),
                (2.74, 0.3),
                (3.42, 0.2),
                (4.18, 0.15),
            ] {
                c.partial(
                    0.0,
                    fb * r,
                    a * (0.6 + 0.4 * h),
                    1.8 * s.decay,
                    atk,
                    rng.phase(),
                );
            }
            let fc = s.corner(3_000.0, 1.5);
            for _ in 0..60 {
                let f = rng.range(1_200.0, 16_000.0) * s.tune;
                let amp = rng.range(0.1, 0.4) * bright(f, fc);
                c.partial(0.0, f, amp, rng.range(1.5, 3.0) * s.decay, atk, rng.phase());
            }
            c.noise(
                rng.seed32(),
                0.0,
                (3_000.0, 17_000.0),
                0.2 + 0.4 * h,
                0.02,
                0.0001,
            );
        }
        // Jingle: a tambourine's jingles, struck a little apart, over the
        // frame.
        7 => {
            let fc = s.corner(4_000.0, 1.6);
            for _ in 0..7 {
                let at = rng.range(0.0, 0.015) * (1.2 - 0.5 * h);
                for _ in 0..4 {
                    let f = rng.range(4_500.0, 13_000.0) * s.tune;
                    let amp = rng.range(0.3, 1.0) * bright(f, fc) * 0.4;
                    c.partial(
                        at,
                        f,
                        amp,
                        rng.range(0.08, 0.25) * s.decay,
                        atk * 0.5,
                        rng.phase(),
                    );
                }
            }
            c.noise(
                rng.seed32(),
                0.0,
                (6_000.0, 15_000.0),
                0.2 + 0.2 * h,
                0.12 * s.decay,
                0.0005,
            );
            c.partial(0.0, 300.0 * s.tune, 0.1, 0.03, atk, 0.0);
        }
        // Hat (0058): a pair of plates, open, as the TR-909's ROM held
        // one. Each plate's own dense inharmonic partials, the lower a
        // little apart from the upper (a mismatched pair), most of the
        // weight from 3 kHz up; a wash; the stick's tip. It rings about
        // a second: a closed hat is this cut short by PCM Decay.
        _ => {
            let fc = s.corner(3_500.0, 2.0);
            for plate in [1.0, 1.065] {
                for _ in 0..70 {
                    let f = 420.0 * 38f64.powf(rng.unit()) * plate * s.tune;
                    // the plates' weight: low partials a tenth of the
                    // rest, rising through 3 kHz
                    let lift = 0.1 + bright(3_000.0, f);
                    let amp = rng.range(0.3, 1.0) * bright(f, fc) * lift * 0.18;
                    let t60 = rng.range(0.55, 1.0) * s.decay * (1.0 - 0.35 * f / 17_000.0);
                    c.partial(0.0, f, amp, t60, 0.0003 + atk * 0.5, rng.phase());
                }
            }
            c.noise(
                rng.seed32(),
                0.0,
                (6_000.0, 17_000.0),
                0.3 + 0.35 * h,
                0.7 * s.decay,
                0.0004,
            );
            c.click(rng.seed32(), 0.0, 0.15 + 0.4 * h, 0.002);
        }
    }
    c.x
}

/// A raised-cosine fade over the last tenth of `x` (20 ms at least),
/// for the sounds still ringing at their length.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn fade_out(x: &mut [f64]) {
    let n = ((x.len() / 10).max((0.02 * SR) as usize)).min(x.len());
    let start = x.len() - n;
    for (i, y) in x[start..].iter_mut().enumerate() {
        *y *= 0.5 + 0.5 * (std::f64::consts::PI * i as f64 / n as f64).cos();
    }
}

/// Taps either side of the band-limiting filter's centre.
const FIR_HALF: usize = 70;

/// The band-limiting low-pass: a Kaiser-windowed sinc (β 9) cut at
/// 17 kHz, its transition 16–18 kHz; one side, centre first.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn band_limit() -> [f32; FIR_HALF + 1] {
    let fc = 17_000.0 / SR;
    let beta = 9.0;
    let i0 = |v: f64| {
        let (mut s, mut t, q) = (1.0, 1.0, v * v / 4.0);
        let mut k = 1.0;
        while t > 1e-17 * s {
            t *= q / (k * k);
            s += t;
            k += 1.0;
        }
        s
    };
    let mut h = [0.0; FIR_HALF + 1];
    for (k, tap) in h.iter_mut().enumerate() {
        let arg = std::f64::consts::TAU * fc * k as f64;
        let sinc = if k == 0 { 1.0 } else { arg.sin() / arg };
        let r = k as f64 / (FIR_HALF + 1) as f64;
        *tap = (2.0 * fc * sinc * i0(beta * (1.0 - r * r).sqrt()) / i0(beta)) as f32;
    }
    h
}

/// `x` through the symmetric filter `h`, aligned (its delay removed).
#[allow(clippy::cast_possible_truncation, clippy::many_single_char_names)]
fn filter(x: &[f64], h: &[f32; FIR_HALF + 1]) -> Vec<f32> {
    let n = x.len();
    let pad = FIR_HALF;
    let mut p = vec![0.0f32; n + 2 * pad];
    for (d, s) in p[pad..pad + n].iter_mut().zip(x) {
        *d = *s as f32;
    }
    (0..n)
        .map(|i| {
            let c = i + pad;
            let mut acc = h[0] * p[c];
            for k in 1..=FIR_HALF {
                acc += h[k] * (p[c - k] + p[c + k]);
            }
            acc
        })
        .collect()
}

/// Scale `x` to peak at `peak` and trim it where it stays below −100 dB.
#[allow(clippy::cast_possible_truncation)]
fn finish(x: &mut Vec<f32>, peak: f64) {
    let top = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if top == 0.0 {
        x.clear();
        return;
    }
    let g = (peak / f64::from(top)) as f32;
    for v in x.iter_mut() {
        *v *= g;
    }
    let floor = 1e-5 * peak as f32;
    let end = x.iter().rposition(|v| v.abs() > floor).map_or(0, |i| i + 1);
    x.truncate(end);
}
