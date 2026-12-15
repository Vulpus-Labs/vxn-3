//! Ticket 0035: which controls are heard (ADR 0002 §5).
//!
//! Each voice alone, struck at velocity 0.8, its first 500 ms at 48 kHz,
//! the bus and reverb out. Each parameter is set to each of its extremes
//! (a stepped one to every position, a toggle to both) against the
//! voice as voiced, and the change scored:
//!
//! - the render is cut into 20 ms frames, and each frame into
//!   third-octave bands (two-pole band-passes, 31.5 Hz to 16 kHz);
//! - a frame's score is the mean of its bands' level differences in dB,
//!   each band weighted by its share of the two renders' power there,
//!   a band floored 60 dB under the frame's loudest;
//! - the change's score is its loudest frames' worst: over frames within
//!   40 dB of the reference's loudest, on the worse of the two channels.
//!
//! A level change of `g` dB scores `g`; a change nobody hears scores
//! near 0. Each parameter is scored in two contexts: as voiced, and
//! "through": every layer through the DAC and Tune at −5, where the
//! DAC's controls act. Globals are scored on a short pattern (kick,
//! snare with a send, hat) with the bus and reverb in.
//!
//! `cargo run --release -p audibility-measure > scratch/audibility/RESULTS.md`

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    clippy::too_many_lines
)] // measuring code

use silkscreen_bridge::Engine;
use vxn3_dsp::Svf;
use vxn3_engine::Drums;
use vxn3_params::def::{self, Kind};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;
const LEN: usize = 24_000;
const FRAME: usize = 960;
const VELOCITY: f32 = 0.8;

/// Parameters that route or vary rather than shape a hit: not scored.
const UNSCORED: [VoiceParam; 8] = [
    VoiceParam::Note,
    VoiceParam::PitchChannel,
    VoiceParam::Glide,
    VoiceParam::Choke,
    VoiceParam::Mute,
    VoiceParam::Solo,
    VoiceParam::Variation,
    VoiceParam::Send,
];

/// Third-octave band centres, 31.5 Hz to 16 kHz.
fn centres() -> Vec<f32> {
    (0..28).map(|i| 31.5 * 2f32.powf(i as f32 / 3.0)).collect()
}

/// Each frame's band powers.
fn bands(x: &[f32]) -> Vec<Vec<f64>> {
    let cs = centres();
    let mut out = vec![vec![0.0; cs.len()]; x.len() / FRAME];
    for (b, &c) in cs.iter().enumerate() {
        let mut f = Svf::new(c, 4.32, SR);
        for (i, &v) in x.iter().enumerate() {
            let y = f.tick(v).band;
            if let Some(frame) = out.get_mut(i / FRAME) {
                frame[b] += f64::from(y * y);
            }
        }
    }
    out
}

/// The score of `test` against `reference`, in dB.
fn score(reference: &[Vec<f64>], test: &[Vec<f64>]) -> f64 {
    let total = |f: &Vec<f64>| f.iter().sum::<f64>();
    let loudest = reference.iter().map(total).fold(0.0, f64::max);
    let mut worst = 0.0f64;
    for (r, t) in reference.iter().zip(test) {
        if total(r).max(total(t)) < loudest * 1e-4 {
            continue;
        }
        let peak = r.iter().chain(t).copied().fold(0.0, f64::max);
        let floor = peak * 1e-6;
        let sum: f64 = r
            .iter()
            .zip(t)
            .map(|(a, b)| a.max(floor) + b.max(floor))
            .sum();
        let d: f64 = r
            .iter()
            .zip(t)
            .map(|(a, b)| {
                let (a, b) = (a.max(floor), b.max(floor));
                (a + b) / sum * (10.0 * (b / a).log10()).abs()
            })
            .sum();
        worst = worst.max(d);
    }
    worst
}

/// The values a parameter is scored at: its extremes, or every position.
fn values(kind: Kind) -> Vec<f32> {
    match kind {
        Kind::Linear { min, max, .. } | Kind::Exp { min, max, .. } => vec![min, max],
        Kind::Bipolar { max } => vec![-max, max],
        Kind::Stepped { labels, .. } => (0..labels.len()).map(|i| i as f32).collect(),
        Kind::Toggle { .. } => vec![0.0, 1.0],
    }
}

/// An engine as voiced, the bus and reverb out, with `setup` applied.
fn engine(setup: &[(Param, f32)]) -> Drums {
    let mut e = Drums::loaded(SR);
    e.set(Param::Global(Global::BusMix), 0.0);
    e.set(Param::Global(Global::ReturnLevel), -120.0);
    for &(p, x) in setup {
        e.set(p, x);
    }
    e
}

/// `hits` (sample, voice) rendered for `LEN` samples: left, right.
fn render(mut e: Drums, hits: &[(usize, Voice)]) -> [Vec<f32>; 2] {
    let (mut l, mut r) = (vec![0.0f32; LEN], vec![0.0f32; LEN]);
    let block = 64;
    for (k, (a, b)) in l.chunks_mut(block).zip(r.chunks_mut(block)).enumerate() {
        for &(at, v) in hits {
            if at / block == k {
                e.hit(v, VELOCITY);
            }
        }
        e.process(&mut [a, b]);
    }
    [l, r]
}

/// Each channel's frames' band powers.
fn stereo(x: &[Vec<f32>; 2]) -> [Vec<Vec<f64>>; 2] {
    [bands(&x[0]), bands(&x[1])]
}

/// The worse channel's score.
fn score2(reference: &[Vec<Vec<f64>>; 2], test: &[Vec<Vec<f64>>; 2]) -> f64 {
    score(&reference[0], &test[0]).max(score(&reference[1], &test[1]))
}

/// The context's setup for `voice`.
fn context(voice: Voice, through: bool) -> Vec<(Param, f32)> {
    if !through {
        return Vec::new();
    }
    [
        (VoiceParam::BodyDegrade, 1.0),
        (VoiceParam::NoiseDegrade, 1.0),
        (VoiceParam::PcmDegrade, 1.0),
        (VoiceParam::Tune, -5.0),
    ]
    .iter()
    .map(|&(p, x)| (Param::Voice(voice, p), x))
    .collect()
}

/// The worst score of `param` over its values, on `hits`, from `base`.
fn sweep(base: &[(Param, f32)], param: Param, kind: Kind, hits: &[(usize, Voice)]) -> (f64, f32) {
    let reference = engine(base);
    let default = reference.value(param);
    let r = stereo(&render(reference, hits));
    let mut worst = (0.0, default);
    for x in values(kind) {
        if (x - default).abs() < 1e-6 {
            continue;
        }
        let mut setup = base.to_vec();
        setup.push((param, x));
        let s = score2(&r, &stereo(&render(engine(&setup), hits)));
        if s > worst.0 {
            worst = (s, x);
        }
    }
    worst
}

/// The kit-wide macro, scored per voice.
const VOICE_GLOBALS: [Global; 1] = [Global::Degrade];

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("character") => return balance(),
        Some("macros") => return macros(),
        Some("residual") => return residual(),
        Some("kits") => return kits(),
        Some("bits") => return bits(),
        Some("clean") => return clean(),
        Some("closing") if std::env::args().nth(2).as_deref() == Some("cost") => {
            return closing_cost();
        }
        Some("closing") => return closing(),
        _ => {}
    }
    let voices = Voice::ALL;
    println!("# Ticket 0035: audibility\n");
    println!("Generated by `cargo run --release -p audibility-measure`; method in `src/main.rs`.");
    println!(
        "Each cell: the worst score over the parameter's values, in dB, as voiced / through the DAC at Tune −5.\n"
    );
    print!("| Parameter |");
    for v in voices {
        print!(" {} |", def::VOICES[v.position()].name);
    }
    print!("\n|---|");
    for _ in voices {
        print!("---:|");
    }
    println!();
    let mut rows: Vec<(String, Param, Kind, bool)> = Vec::new();
    for p in VoiceParam::ALL {
        if UNSCORED.contains(&p) {
            continue;
        }
        let d = def::VOICE[p.position()];
        rows.push((
            d.name.to_string(),
            Param::Voice(Voice::Kick, p),
            d.kind,
            true,
        ));
    }
    for g in VOICE_GLOBALS {
        let d = def::GLOBAL[g.position()];
        rows.push((d.name.to_string(), Param::Global(g), d.kind, false));
    }
    for (name, param, kind, per_voice) in &rows {
        print!("| {name} |");
        for v in voices {
            let param = match (param, per_voice) {
                (Param::Voice(_, p), true) => Param::Voice(v, *p),
                (p, _) => *p,
            };
            let cells: Vec<String> = [false, true]
                .iter()
                .map(|&through| {
                    let (s, _) = sweep(&context(v, through), param, *kind, &[(0, v)]);
                    format!("{s:.1}")
                })
                .collect();
            print!(" {} |", cells.join(" / "));
        }
        println!();
    }
    println!("\n## Globals, on a pattern\n");
    println!(
        "Kick at 0, snare at 250 ms with Reverb Send 0.5, closed hat at 125 and 375 ms; bus and reverb in.\n"
    );
    println!("| Parameter | Score | At |\n|---|---:|---:|");
    let hits = [
        (0, Voice::Kick),
        (6_000, Voice::ClosedHat),
        (12_000, Voice::Snare),
        (18_000, Voice::ClosedHat),
    ];
    let base = vec![
        (Param::Global(Global::BusMix), 1.0),
        (Param::Global(Global::ReturnLevel), 0.0),
        (Param::Voice(Voice::Snare, VoiceParam::Send), 0.5),
    ];
    for g in Global::ALL {
        if VOICE_GLOBALS.contains(&g) {
            continue;
        }
        let d = def::GLOBAL[g.position()];
        let (s, x) = sweep(&base, Param::Global(g), d.kind, &hits);
        println!("| {} | {s:.1} | {x} |", d.name);
    }
}

/// `cargo run --release -p audibility-measure -- character`: what each
/// voice's Character does to it as voiced, and how loud each layer is.
#[allow(dead_code)]
fn balance() {
    println!("| Voice | Character | −1 | +1 | Body dBFS | Noise dBFS | PCM dBFS |");
    println!("|---|---|---:|---:|---:|---:|---:|");
    let rms = |x: &[f32]| {
        let e = x.iter().map(|s| f64::from(*s).powi(2)).sum::<f64>() / x.len() as f64;
        10.0 * e.max(1e-20).log10()
    };
    for v in Voice::ALL {
        let p = |q| Param::Voice(v, q);
        let r = stereo(&render(engine(&[]), &[(0, v)]));
        let at = |b: f32| {
            score2(
                &r,
                &stereo(&render(engine(&[(p(VoiceParam::Character), b)]), &[(0, v)])),
            )
        };
        let off = [
            VoiceParam::BodyLevel,
            VoiceParam::NoiseLevel,
            VoiceParam::PcmLevel,
        ];
        let alone = |keep: VoiceParam| {
            let setup: Vec<_> = off
                .iter()
                .filter(|&&q| q != keep)
                .map(|&q| (p(q), -60.0))
                .collect();
            rms(&render(engine(&setup), &[(0, v)])[0])
        };
        println!(
            "| {} | {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
            def::VOICES[v.position()].name,
            def::VOICES[v.position()].character.name(),
            at(-1.0),
            at(1.0),
            alone(VoiceParam::BodyLevel),
            alone(VoiceParam::NoiseLevel),
            alone(VoiceParam::PcmLevel)
        );
    }
}

/// `cargo run --release -p audibility-measure -- macros`: each macro
/// (0038) on every voice at every kit, on 0035's score: Character at
/// −1 / +1, and Degrade at 0.5 / 1, against the kit as voiced.
#[allow(dead_code)]
fn macros() {
    let only_degrade = std::env::args().nth(2).as_deref() == Some("degrade");
    let clip: Option<f32> = (std::env::args().nth(3).as_deref() == Some("clip"))
        .then(|| std::env::args().nth(4).and_then(|d| d.parse().ok()))
        .flatten();
    for (title, param, at) in [
        ("Character, −1 / +1", None, [-1.0, 1.0]),
        ("Degrade, 0.5 / 1", Some(Global::Degrade), [0.5, 1.0]),
    ] {
        if only_degrade && param.is_none() {
            continue;
        }
        println!("\n## {title}\n");
        print!("| Voice |");
        for y in def::YEARS {
            print!(" {y} |");
        }
        print!("\n|---|");
        for _ in def::YEARS {
            print!("---:|");
        }
        println!();
        let mut least = f64::INFINITY;
        for v in Voice::ALL {
            print!("| {} |", def::VOICES[v.position()].name);
            for k in 0..def::YEARS.len() {
                let kit = (Param::Voice(v, VoiceParam::Kit), k as f32);
                // `macros degrade clip <dB>`: the bus in, Clip Drive up.
                let mut base = vec![kit];
                if let Some(db) = clip {
                    base.push((Param::Global(Global::BusMix), 1.0));
                    base.push((Param::Global(Global::ClipDrive), db));
                }
                let r = stereo(&render(engine(&base), &[(0, v)]));
                let cells: Vec<String> = at
                    .iter()
                    .map(|&x| {
                        let p = param.map_or(Param::Voice(v, VoiceParam::Character), Param::Global);
                        let mut setup = base.clone();
                        setup.push((p, x));
                        let s = score2(&r, &stereo(&render(engine(&setup), &[(0, v)])));
                        if (x - at[1]).abs() < 1e-6 || param.is_none() {
                            least = least.min(s);
                        }
                        format!("{s:.1}")
                    })
                    .collect();
                print!(" {} |", cells.join(" / "));
            }
            println!();
        }
        println!("\nLeast (Character either end, Degrade at 1): {least:.1} dB");
    }
}

/// `cargo run --release -p audibility-measure -- residual`: what Degrade
/// at 1 adds to each voice at each kit (0073), as the difference from
/// the voice as voiced, in dB under it: 0035's score weights bands by
/// their power, so grit far above a kick's fundamental hardly counts
/// there. Each cell: the whole difference / its part above 2 kHz.
#[allow(dead_code)]
fn residual() {
    let high = |x: &[f32]| {
        let mut f = Svf::new(2000.0, 0.7, SR);
        x.iter().map(|&s| f.tick(s).high).collect::<Vec<f32>>()
    };
    let power = |x: &[f32]| x.iter().map(|&s| f64::from(s) * f64::from(s)).sum::<f64>();
    print!("| Voice |");
    for y in def::YEARS {
        print!(" {y} |");
    }
    print!("\n|---|");
    for _ in def::YEARS {
        print!("---:|");
    }
    println!();
    for v in Voice::ALL {
        print!("| {} |", def::VOICES[v.position()].name);
        for k in 0..def::YEARS.len() {
            let base = [(Param::Voice(v, VoiceParam::Kit), k as f32)];
            let r = render(engine(&base), &[(0, v)]);
            let mut setup = base.to_vec();
            setup.push((Param::Global(Global::Degrade), 1.0));
            let t = render(engine(&setup), &[(0, v)]);
            // `VXN3_DUMP=<dir>`: both renders' left channels, raw f32, to
            // listen to.
            if let Ok(dir) = std::env::var("VXN3_DUMP") {
                let name = def::VOICES[v.position()].key;
                for (x, at) in [(&r, 0), (&t, 1)] {
                    let bytes: Vec<u8> = x[0].iter().flat_map(|s| s.to_le_bytes()).collect();
                    let path = format!("{dir}/{name}_{}_{at}.f32", def::YEARS[k]);
                    std::fs::write(path, bytes).expect("writes the dump");
                }
            }
            let (mut whole, mut above, mut reference) = (0.0, 0.0, 0.0);
            for c in 0..2 {
                let d: Vec<f32> = t[c].iter().zip(&r[c]).map(|(a, b)| a - b).collect();
                whole += power(&d);
                above += power(&high(&d));
                reference += power(&r[c]);
            }
            let db = |p: f64| 10.0 * (p / reference).log10();
            print!(" {:.0} / {:.0} |", db(whole), db(above));
        }
        println!();
    }
}

/// `cargo run --release -p audibility-measure -- kits [year]`: how far
/// each voice's kit moves it from `year`'s (default 1984), on 0035's
/// score.
#[allow(dead_code)]
fn kits() {
    let reference = std::env::args().nth(2).map_or(def::DEFAULT_KIT, |y| {
        def::YEARS
            .iter()
            .position(|k| *k == y)
            .unwrap_or_else(|| panic!("no kit {y}: {:?}", def::YEARS))
    });
    print!("| Voice |");
    for y in def::YEARS {
        print!(" {y} |");
    }
    print!("\n|---|");
    for _ in def::YEARS {
        print!("---:|");
    }
    println!();
    for v in Voice::ALL {
        let base = [(Param::Voice(v, VoiceParam::Kit), reference as f32)];
        let r = stereo(&render(engine(&base), &[(0, v)]));
        print!("| {} |", def::VOICES[v.position()].name);
        for k in 0..def::YEARS.len() {
            let setup = [(Param::Voice(v, VoiceParam::Kit), k as f32)];
            let s = score2(&r, &stereo(&render(engine(&setup), &[(0, v)])));
            print!(" {s:.1} |");
        }
        println!();
    }
}

/// `cargo run --release -p audibility-measure -- bits`: how far each
/// step of Bits moves a voice (0054), on 0035's score: through the DAC
/// (every layer, Tune −5) and as the 1982 kit voices it (its ROM hit
/// through the DAC, forward), µ-law and linear.
#[allow(dead_code)]
fn bits() {
    let steps = [
        (0.0, 1.0, "12 → 8"),
        (1.0, 2.0, "8 → 6"),
        (2.0, 3.0, "6 → 4"),
    ];
    print!("| Voice | Context |");
    for (_, _, name) in steps {
        print!(" {name} |");
    }
    println!("\n|---|---|---:|---:|---:|");
    for v in [
        Voice::ClosedHat,
        Voice::OpenHat,
        Voice::Crash,
        Voice::Ride,
        Voice::Snare,
        Voice::Kick,
    ] {
        let kit_1982 = vec![(Param::Voice(v, VoiceParam::Kit), 1.0)];
        let kit_1983 = vec![(Param::Voice(v, VoiceParam::Kit), 2.0)];
        let with = |base: &[(Param, f32)], more: &[(VoiceParam, f32)]| {
            let mut b = base.to_vec();
            b.extend(more.iter().map(|&(q, x)| (Param::Voice(v, q), x)));
            b
        };
        let linear = [(VoiceParam::DacLaw, 0.0)];
        let crumbling = [(VoiceParam::DacLaw, 0.0), (VoiceParam::DacEnvelope, 1.0)];
        for (name, base) in [
            ("through, µ-law", context(v, true)),
            ("through, linear", with(&context(v, true), &linear)),
            (
                "through, linear, envelope first",
                with(&context(v, true), &crumbling),
            ),
            ("1982, µ-law", kit_1982.clone()),
            ("1982, linear", with(&kit_1982, &linear)),
            // 1983 crushes, then fades (0057); as 0055 built it, the other way.
            ("1983", kit_1983.clone()),
            (
                "1983, input filter",
                with(&kit_1983, &[(VoiceParam::DacInput, 1.0)]),
            ),
            (
                "1983, envelope first",
                with(&kit_1983, &[(VoiceParam::DacEnvelope, 1.0)]),
            ),
        ] {
            print!("| {} | {name} |", def::VOICES[v.position()].name);
            for (from, to, _) in steps {
                let at = |bits: f32| {
                    let mut setup = base.clone();
                    setup.push((Param::Voice(v, VoiceParam::DacBits), bits));
                    stereo(&render(engine(&setup), &[(0, v)]))
                };
                print!(" {:.1} |", score2(&at(from), &at(to)));
            }
            println!();
        }
    }
}

/// `cargo run --release -p audibility-measure -- clean`: how far each
/// sampler kit's DAC moves a voice from the same kit with every layer
/// past it, on 0035's score (0056: whether 16 bits at 44.1 kHz would be
/// heard).
#[allow(dead_code)]
fn clean() {
    // "44.1": 1988 at 44.1 kHz.
    let years = ["1987", "1988", "44.1"];
    print!("| Voice |");
    for y in years {
        print!(" {y} |");
    }
    println!("\n|---|---:|---:|---:|");
    for v in Voice::ALL {
        print!("| {} |", def::VOICES[v.position()].name);
        for y in years {
            let year = if y == "44.1" { "1988" } else { y };
            let k = def::YEARS.iter().position(|x| *x == year).expect("a kit") as f32;
            let mut kit = vec![(Param::Voice(v, VoiceParam::Kit), k)];
            if y == "44.1" {
                kit.push((Param::Voice(v, VoiceParam::DacClock), 6.0));
            }
            let mut past = kit.clone();
            for q in [
                VoiceParam::BodyDegrade,
                VoiceParam::NoiseDegrade,
                VoiceParam::PcmDegrade,
            ] {
                past.push((Param::Voice(v, q), 0.0));
            }
            let at = |setup: &[(Param, f32)]| stereo(&render(engine(setup), &[(0, v)]));
            print!(" {:.1} |", score2(&at(&kit), &at(&past)));
        }
        println!();
    }
}

/// A closing low-pass's cutoff, in Hz, at sample `i` of a hit whose
/// envelope is `env` (0 to 1).
#[derive(Clone, Copy)]
enum Drive {
    /// From `hi` at full level to `lo` at none: `lo·(hi/lo)^env`, as an
    /// exponential filter driven by the voice's envelope.
    Envelope { lo: f32, hi: f32 },
    /// From `hi` at the strike toward `lo`, in log frequency, with time
    /// constant `tau` ms: as a separate envelope from the trigger.
    Time { lo: f32, hi: f32, tau: f32 },
}

impl Drive {
    fn cutoff(self, i: usize, env: f32) -> f32 {
        match self {
            Self::Envelope { lo, hi } => lo * (hi / lo).powf(env),
            Self::Time { lo, hi, tau } => {
                let t = i as f32 / SR * 1000.0;
                lo * (hi / lo).powf((-t / tau).exp())
            }
        }
    }
}

/// The render's envelope: the two channels' sum, its RMS over 2.5 ms
/// windows (×√2, so a sine reads its peak), held at the loudest window
/// and linearly interpolated, normalised to its peak.
fn envelope(x: &[Vec<f32>; 2]) -> Vec<f32> {
    const W: usize = 120;
    let sum: Vec<f32> = x[0].iter().zip(&x[1]).map(|(a, b)| a + b).collect();
    let rms: Vec<f32> = sum
        .chunks(W)
        .map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt() * 2f32.sqrt())
        .collect();
    let peak = rms.iter().copied().fold(1e-12, f32::max);
    (0..sum.len())
        .map(|i| {
            let f = i as f32 / W as f32 - 0.5;
            let k = (f.floor().max(0.0) as usize).min(rms.len() - 1);
            let n = (k + 1).min(rms.len() - 1);
            let t = (f - k as f32).clamp(0.0, 1.0);
            (rms[k] * (1.0 - t) + rms[n] * t) / peak
        })
        .collect()
}

/// `x` through a closing low-pass of `poles` (2 or 4: one or two
/// unresonant two-pole sections, Q 0.5), its cutoff from `drive` on
/// `env`, retuned every sample.
fn close(x: &[Vec<f32>; 2], env: &[f32], drive: Drive, poles: usize) -> [Vec<f32>; 2] {
    let sections = poles / 2;
    let mut out = [x[0].clone(), x[1].clone()];
    for ch in &mut out {
        let mut f = [Svf::new(16_000.0, 0.5, SR); 2];
        for (i, v) in ch.iter_mut().enumerate() {
            let c = drive.cutoff(i, env[i]).min(20_000.0);
            for s in &mut f[..sections] {
                s.set(c, 0.5, SR);
                *v = s.tick(*v).low;
            }
        }
    }
    out
}

/// `cargo run --release -p audibility-measure -- closing`: a closing
/// low-pass after the DAC (0060). For each kit and voice, each
/// candidate is scored three ways on 0035's score: the filter in
/// against out ("heard"); and how much of the DAC it leaves, the kit
/// against the same with every layer past the DAC, both through the
/// filter ("DAC left"), beside the same without it ("DAC").
///
/// The filter is put on the voice's output, after its chain, not
/// between the reconstruction and the chain where it would sit: at
/// these kits' settings the chain is near linear, and every layer goes
/// through the DAC, so the difference is small.
#[allow(dead_code)]
fn closing() {
    let candidates: [(&str, Drive, usize); 8] = [
        (
            "env 250, 4p",
            Drive::Envelope {
                lo: 250.0,
                hi: 16_000.0,
            },
            4,
        ),
        (
            "env 250, 2p",
            Drive::Envelope {
                lo: 250.0,
                hi: 16_000.0,
            },
            2,
        ),
        (
            "env 1k, 4p",
            Drive::Envelope {
                lo: 1_000.0,
                hi: 16_000.0,
            },
            4,
        ),
        (
            "env 1k, 2p",
            Drive::Envelope {
                lo: 1_000.0,
                hi: 16_000.0,
            },
            2,
        ),
        (
            "time 250/70ms, 4p",
            Drive::Time {
                lo: 250.0,
                hi: 16_000.0,
                tau: 70.0,
            },
            4,
        ),
        (
            "time 250/70ms, 2p",
            Drive::Time {
                lo: 250.0,
                hi: 16_000.0,
                tau: 70.0,
            },
            2,
        ),
        (
            "time 1k/70ms, 4p",
            Drive::Time {
                lo: 1_000.0,
                hi: 16_000.0,
                tau: 70.0,
            },
            4,
        ),
        (
            "time 1k/200ms, 4p",
            Drive::Time {
                lo: 1_000.0,
                hi: 16_000.0,
                tau: 200.0,
            },
            4,
        ),
    ];
    let cases: [(&str, Voice); 7] = [
        ("1982", Voice::Kick),
        ("1982", Voice::LowTom),
        ("1982", Voice::HighTom),
        ("1984", Voice::Kick),
        ("1984", Voice::LowTom),
        ("1984", Voice::HighTom),
        ("1987", Voice::Kick),
    ];
    let cases = cases.iter().copied().chain([
        ("1987", Voice::LowTom),
        ("1987", Voice::HighTom),
        ("1987", Voice::Snare),
    ]);
    if std::env::args().nth(2).as_deref() == Some("hiss") {
        println!(
            "| Kit | Voice | Frame | Level | Clean | DAC | DAC, env 1k 4p | DAC, env 250 4p |"
        );
        println!("|---|---|---:|---:|---:|---:|---:|---:|");
    } else {
        println!("| Kit | Voice | DAC | Candidate | Heard | DAC left |");
        println!("|---|---|---:|---|---:|---:|");
    }
    for (year, v) in cases {
        let k = def::YEARS.iter().position(|x| *x == year).expect("a kit") as f32;
        let mut kit = vec![(Param::Voice(v, VoiceParam::Kit), k)];
        if std::env::args().any(|a| a == "first") {
            kit.push((Param::Voice(v, VoiceParam::DacEnvelope), 1.0));
        }
        let mut past = kit.clone();
        for q in [
            VoiceParam::BodyDegrade,
            VoiceParam::NoiseDegrade,
            VoiceParam::PcmDegrade,
        ] {
            past.push((Param::Voice(v, q), 0.0));
        }
        let degraded = render(engine(&kit), &[(0, v)]);
        let clean = render(engine(&past), &[(0, v)]);
        let env = envelope(&degraded);
        let dac = score2(&stereo(&clean), &stereo(&degraded));
        if std::env::args().nth(2).as_deref() == Some("hiss") {
            hiss(year, v, &clean, &degraded, &env);
            continue;
        }
        for (name, drive, poles) in candidates {
            let d = close(&degraded, &env, drive, poles);
            let c = close(&clean, &env, drive, poles);
            let heard = score2(&stereo(&degraded), &stereo(&d));
            let left = score2(&stereo(&c), &stereo(&d));
            println!(
                "| {year} | {} | {dac:.1} | {name} | {heard:.1} | {left:.1} |",
                def::VOICES[v.position()].name
            );
        }
    }
}

/// `closing hiss`: in some of a hit's frames, its level (dB under its
/// loudest frame) and the share of its power above 4 kHz (dB): clean,
/// through the DAC, and through the DAC and two closing filters.
fn hiss(year: &str, v: Voice, clean: &[Vec<f32>; 2], degraded: &[Vec<f32>; 2], env: &[f32]) {
    let lo1k = close(
        degraded,
        env,
        Drive::Envelope {
            lo: 1_000.0,
            hi: 16_000.0,
        },
        4,
    );
    let lo250 = close(
        degraded,
        env,
        Drive::Envelope {
            lo: 250.0,
            hi: 16_000.0,
        },
        4,
    );
    let first = centres()
        .iter()
        .position(|&c| c >= 4_000.0)
        .expect("a band");
    let b = [clean, degraded, &lo1k, &lo250].map(|x| bands(&x[0]));
    let total = |f: &Vec<f64>| f.iter().sum::<f64>();
    let loudest = b[1].iter().map(total).fold(1e-30, f64::max);
    for frame in [1, 5, 10, 15, 20, 24] {
        print!(
            "| {year} | {} | {} ms | {:.0} |",
            def::VOICES[v.position()].name,
            frame * 20,
            10.0 * (total(&b[1][frame]) / loudest).log10()
        );
        for x in &b {
            let f = &x[frame];
            let high: f64 = f[first..].iter().sum();
            print!(
                " {:.0} |",
                10.0 * (high.max(1e-30) / total(f).max(1e-30)).log10()
            );
        }
        println!();
    }
}

/// `closing cost`: ns a sample for the closing filter retuned every
/// sample, its cutoff mapped from an envelope (`lo·(hi/lo)^env`), 2 and
/// 4 poles; and the same with the map by a cheaper exp2.
#[allow(dead_code)]
fn closing_cost() {
    use std::hint::black_box;
    use std::time::Instant;
    const N: usize = 4_800_000;
    let x: Vec<f32> = (0..4096)
        .map(|i| ((i * 7919) % 4096) as f32 / 2048.0 - 1.0)
        .collect();
    for (name, poles, cheap) in [
        ("2 poles, powf", 2, false),
        ("4 poles, powf", 4, false),
        ("4 poles, exp2 + tan", 4, true),
    ] {
        let mut f = [Svf::new(16_000.0, 0.5, SR); 2];
        let (lo, ratio) = (250.0f32, (16_000.0f32 / 250.0).log2());
        let mut env = 1.0f32;
        let mut acc = 0.0;
        let start = Instant::now();
        for i in 0..N {
            env *= 0.9999;
            let c = if cheap {
                lo * (ratio * black_box(env)).exp2()
            } else {
                lo * (16_000.0f32 / lo).powf(black_box(env))
            };
            let mut v = x[i & 4095];
            for s in &mut f[..poles / 2] {
                s.set(c, 0.5, SR);
                v = s.tick(v).low;
            }
            acc += v;
        }
        black_box(acc);
        println!(
            "{name}: {:.1} ns",
            start.elapsed().as_nanos() as f64 / N as f64
        );
    }
}
