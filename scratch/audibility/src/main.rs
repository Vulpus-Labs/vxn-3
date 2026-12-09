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
    clippy::cast_sign_loss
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

/// The snare macros, scored per voice.
const VOICE_GLOBALS: [Global; 3] = [Global::Weight, Global::Crack, Global::Size];

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("character") => return balance(),
        Some("kits") => return kits(),
        Some("bits") => return bits(),
        Some("clean") => return clean(),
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
