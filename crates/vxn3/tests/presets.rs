//! The factory bank (ticket 0064): the drafts in `presets.rs`, written
//! as whole presets under `presets/factory/` and embedded by the build
//! (silkscreen's `FactoryBank`). The files are the drafts'
//! (`VXN3_BLESS=1 cargo test -p vxn3 --test presets` writes them); the
//! bank is sound against the parameter table; and every preset plays: it
//! sounds, never clips, and sits near Init's loudness.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

#[allow(dead_code)]
#[path = "../presets.rs"]
mod presets;

use presets::{DRAFTS, Draft};
use silkscreen::model::preset::{Preset, check_factory};
use silkscreen_bridge::Engine;
use std::path::{Path, PathBuf};
use vxn3::{PARAMS, UI};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param, Voice, VoiceParam};

/// Every host parameter, typed.
fn host_params() -> Vec<Param> {
    let voices = Voice::ALL
        .into_iter()
        .flat_map(|v| VoiceParam::ALL.into_iter().map(move |p| Param::Voice(v, p)));
    voices
        .chain(Global::ALL.into_iter().map(Param::Global))
        .filter(|p| p.index().is_some())
        .collect()
}

/// A draft's plain values, in the table's order.
fn values(d: &Draft) -> Vec<f32> {
    let mut values: Vec<f32> = PARAMS.iter().map(|s| s.default).collect();
    let mut set = |p: Param, x: f32| {
        let i = p
            .index()
            .unwrap_or_else(|| panic!("{}: {p:?} isn't a parameter", d.name));
        values[i.0 as usize] = x;
    };
    set(Param::Global(Global::Kit), d.kit);
    for v in Voice::ALL {
        set(Param::Voice(v, VoiceParam::Kit), d.kit);
    }
    for &(p, x) in d.set {
        set(p, x);
    }
    values
}

/// A draft as a preset's text.
fn text(d: &Draft) -> String {
    let mut p = Preset::capture(d.name, &PARAMS, values(d));
    p.product = Some(UI.product.to_owned());
    p.category = Some(d.category.to_owned());
    p.author = Some(UI.vendor.to_owned());
    p.comment = Some(d.comment.to_owned());
    p.to_text(&PARAMS)
}

fn bank() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("presets/factory")
}

fn path(d: &Draft) -> PathBuf {
    bank().join(d.category).join(format!("{}.preset", d.name))
}

#[test]
fn the_files_are_the_drafts() {
    if std::env::var_os("VXN3_BLESS").is_some() {
        let _ = std::fs::remove_dir_all(bank());
        for d in DRAFTS {
            let p = path(d);
            std::fs::create_dir_all(p.parent().expect("a category folder"))
                .expect("presets/ is writable");
            std::fs::write(&p, text(d)).expect("presets/ is writable");
        }
    }
    let mut stale = Vec::new();
    for d in DRAFTS {
        match std::fs::read_to_string(path(d)) {
            Ok(t) if t == text(d) => {}
            _ => stale.push(format!("{}/{}", d.category, d.name)),
        }
    }
    let files = std::fs::read_dir(bank())
        .expect("presets/factory exists")
        .flat_map(|c| std::fs::read_dir(c.expect("a category").path()).expect("a folder"))
        .count();
    assert!(
        stale.is_empty() && files == DRAFTS.len(),
        "the bank isn't the drafts' ({files} files, {} drafts; stale: {stale:?}): \
         VXN3_BLESS=1 cargo test -p vxn3 --test presets",
        DRAFTS.len()
    );
}

/// The manual's table of the bank (`manual/generated/presets.typ`): each
/// category in the drafts' order, its presets by name, as the browser
/// lists them, with their comments.
#[test]
fn the_manuals_table_is_the_drafts() {
    use std::fmt::Write as _;
    let quote = |t: &str| format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""));
    let mut categories: Vec<&str> = Vec::new();
    for d in DRAFTS {
        if !categories.contains(&d.category) {
            categories.push(d.category);
        }
    }
    let mut want = String::from(
        "// Generated from crates/vxn3/presets.rs by its tests (`VXN3_BLESS=1 cargo test -p vxn3\n\
         // --test presets` rewrites it): the factory bank, by category.\n\n#let bank = (\n",
    );
    for c in categories {
        let mut list: Vec<&Draft> = DRAFTS.iter().filter(|d| d.category == c).collect();
        list.sort_by_key(|d| d.name);
        let _ = writeln!(want, "  ({}, (", quote(c));
        for d in list {
            let _ = writeln!(want, "    ({}, {}),", quote(d.name), quote(d.comment));
        }
        want.push_str("  )),\n");
    }
    want.push_str(")\n");
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../manual/generated/presets.typ");
    let have = std::fs::read_to_string(&file).unwrap_or_default();
    if have == want {
        return;
    }
    if std::env::var_os("VXN3_BLESS").is_some() {
        std::fs::write(&file, want).expect("manual/ is writable");
        return;
    }
    panic!(
        "manual/generated/presets.typ isn't the drafts': VXN3_BLESS=1 cargo test -p vxn3 --test presets"
    );
}

#[test]
fn the_bank_is_embedded_and_sound() {
    assert_eq!(UI.factory.len(), DRAFTS.len(), "rebuild after blessing");
    let problems = check_factory(UI.factory, &PARAMS);
    assert!(problems.is_empty(), "{problems:#?}");
    let init = values(&DRAFTS[0]);
    for d in &DRAFTS[1..] {
        assert_ne!(values(d), init, "{} is Init", d.name);
    }
}

const SR: f32 = 48_000.0;
/// A sixteenth at 120 bpm, in samples.
const STEP: usize = 6_000;

/// Two bars of every voice, by sixteenth.
const GROOVE: &[(Voice, &[usize])] = &[
    (Voice::Kick, &[0, 10, 16, 26]),
    (Voice::Snare, &[8, 24]),
    (Voice::Clap, &[24]),
    (Voice::Rim, &[6, 22]),
    (
        Voice::ClosedHat,
        &[0, 2, 4, 6, 8, 10, 12, 16, 18, 20, 22, 24, 26],
    ),
    (Voice::OpenHat, &[14, 30]),
    (Voice::HighTom, &[28]),
    (Voice::MidTom, &[29]),
    (Voice::LowTom, &[31]),
    (Voice::Crash, &[0]),
    (Voice::Ride, &[4, 12, 20]),
    (Voice::Cowbell, &[3, 19]),
    (Voice::Claves, &[11, 27]),
    (Voice::Tambourine, &[4, 12, 20, 28]),
];

/// The groove played through a draft: its peak and its RMS, in dB.
fn play(d: &Draft) -> (f32, f32) {
    play_values(&values(d))
}

/// The groove played through `values`, plain, in the table's order.
fn play_values(values: &[f32]) -> (f32, f32) {
    let mut e = Drums::loaded(SR);
    for p in host_params() {
        let i = p.index().expect("a host parameter").0 as usize;
        e.set(p, values[i]);
    }
    // At rest a while first, as a preset loaded before playing is:
    // what glides (Master among them) has arrived.
    let block = 64;
    let (mut sl, mut sr) = ([0.0f32; 64], [0.0f32; 64]);
    for _ in 0..(SR as usize / 10) / block {
        e.process(&mut [&mut sl[..], &mut sr[..]]);
    }
    let n = 34 * STEP;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (k, (a, b)) in l.chunks_mut(block).zip(r.chunks_mut(block)).enumerate() {
        for (voice, steps) in GROOVE {
            for &s in *steps {
                if (s * STEP) / block == k {
                    e.hit(*voice, 0.8);
                }
            }
        }
        e.process(&mut [a, b]);
    }
    let peak = l.iter().chain(&r).fold(0.0f32, |m, x| m.max(x.abs()));
    let power = l.iter().chain(&r).map(|x| f64::from(x * x)).sum::<f64>() / (2 * n) as f64;
    let rms = (10.0 * power.log10()) as f32;
    (20.0 * peak.log10(), rms)
}

/// How far from Init's loudness a preset may sit, dB.
const LOUDNESS_DB: f32 = 4.0;

/// How far from Init's loudness Random's sounds may sit, dB. Wider than
/// a preset's: Random moves kits, and a preset's Master was set for its
/// own, so a varied sound can drift several dB (the user, 2026-12-12,
/// chose to allow it rather than correct for it).
const RANDOM_LOUDNESS_DB: f32 = 7.0;

#[test]
fn every_preset_plays_near_inits_loudness() {
    let (_, init) = play(&DRAFTS[0]);
    let mut wrong = Vec::new();
    for d in DRAFTS {
        let (peak, rms) = play(d);
        println!(
            "{:<14} {:<18} peak {peak:+5.1} dBFS, rms {rms:+5.1} dB ({:+.1} from Init)",
            d.category,
            d.name,
            rms - init
        );
        if peak >= 0.0 || (rms - init).abs() > LOUDNESS_DB {
            wrong.push(d.name);
        }
    }
    assert!(
        wrong.is_empty(),
        "too loud, too quiet or clipping: {wrong:?}"
    );
}

/// Random (the browser's): what it keeps, and that what it makes stays
/// in range and plays near Init's loudness, over many seeds.
mod random {
    use super::{DRAFTS, PARAMS, RANDOM_LOUDNESS_DB, UI, play, play_values};
    use silkscreen::random::Rng;
    use vxn3::random::{Rule, rule, vary};
    use vxn3_params::{Param, ParamIndex};

    const SEEDS: u64 = 40;

    fn defaults() -> Vec<f32> {
        PARAMS.iter().map(|s| s.default).collect()
    }

    /// A player's setup: every voice muted, soloed or moved to another
    /// note, channel and choke group where it can be.
    fn setup() -> Vec<f32> {
        PARAMS
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let p = Param::from_index(ParamIndex(i as u32)).expect("a parameter");
                if rule(p) == Rule::Keep {
                    s.max
                } else {
                    s.default
                }
            })
            .collect()
    }

    /// Every control Random nudges is continuous: the stepped ones (Kit,
    /// Mode, Sync, Division, Modern, the setup) each have their own rule
    /// (0071).
    #[test]
    fn varies_only_continuous_controls() {
        for (i, s) in PARAMS.iter().enumerate() {
            let p = Param::from_index(ParamIndex(i as u32)).expect("a parameter");
            assert!(
                rule(p) != Rule::Vary || s.position_labels().is_empty(),
                "{} is stepped: give it a rule in random::rule",
                s.name
            );
        }
    }

    #[test]
    fn keeps_the_setup_and_stays_in_range() {
        let before = setup();
        for seed in 0..200 {
            let sound = vary(
                &mut Rng::new(seed),
                UI.factory,
                &PARAMS,
                &before,
                &defaults(),
            );
            assert_ne!(sound.name, "Init Varied");
            for (i, (s, x)) in PARAMS.iter().zip(&sound.values).enumerate() {
                let p = Param::from_index(ParamIndex(i as u32)).expect("a parameter");
                assert!(
                    (s.min..=s.max).contains(x),
                    "seed {seed}: {} = {x}, out of range",
                    s.name
                );
                if rule(p) == Rule::Keep {
                    assert!(
                        x.to_bits() == before[i].to_bits(),
                        "seed {seed}: {} not kept",
                        s.name
                    );
                }
            }
        }
    }

    #[test]
    fn plays_near_inits_loudness() {
        let (_, init) = play(&DRAFTS[0]);
        let mut wrong = Vec::new();
        for seed in 0..SEEDS {
            let sound = vary(
                &mut Rng::new(seed),
                UI.factory,
                &PARAMS,
                &defaults(),
                &defaults(),
            );
            let (peak, rms) = play_values(&sound.values);
            println!(
                "seed {seed:>2} {:<24} peak {peak:+5.1} dBFS, rms {:+.1} from Init",
                sound.name,
                rms - init
            );
            if peak >= 0.0 || (rms - init).abs() > RANDOM_LOUDNESS_DB {
                wrong.push((seed, sound.name));
            }
        }
        assert!(
            wrong.is_empty(),
            "too loud, too quiet or clipping: {wrong:?}"
        );
    }
}
