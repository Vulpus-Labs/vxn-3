//! The PCM layer's ROM (0010): the same on every load, its size and
//! generation time, and velocity layers that differ in spectrum.

#![allow(clippy::cast_precision_loss)] // measuring code

use vxn3_dsp::Svf;
use vxn3_engine::rom::{HITS, ROM_RATE, Rom, VARIANTS, VELOCITY_LAYERS};

const NAMES: [&str; HITS] = [
    "kick", "snare", "rim", "clap", "tom", "crash", "ride", "jingle", "hat",
];

fn hash(x: &[f32]) -> u64 {
    x.iter().fold(0xCBF2_9CE4_8422_2325, |h, v| {
        (h ^ u64::from(v.to_bits())).wrapping_mul(0x0100_0000_01B3)
    })
}

#[test]
fn it_is_the_same_on_every_load() {
    let t = std::time::Instant::now();
    let a = Rom::generate();
    let took = t.elapsed();
    let b = Rom::generate();
    println!(
        "ROM: {:.2} MB, generated in {:.0} ms, hash {:016x}",
        a.bytes() as f64 / 1e6,
        took.as_secs_f64() * 1e3,
        hash(a.samples())
    );
    for (h, name) in NAMES.iter().enumerate() {
        let secs: f64 = (0..VELOCITY_LAYERS)
            .flat_map(|l| (0..VARIANTS).map(move |v| (l, v)))
            .map(|(l, v)| a.sound(h, l, v).len as f64 / f64::from(ROM_RATE))
            .sum();
        println!("  {name}: {secs:.2} s over 12 sounds");
    }
    assert!(
        a.samples()
            .iter()
            .zip(b.samples())
            .all(|(x, y)| x.to_bits() == y.to_bits())
    );
}

/// The share of `x`'s energy above 4 kHz.
fn high_share(x: &[f32]) -> f64 {
    let mut f = Svf::new(4_000.0, 0.707, ROM_RATE);
    let (mut all, mut high) = (0.0, 0.0);
    for &v in x {
        let h = f.tick(v).high;
        all += f64::from(v * v);
        high += f64::from(h * h);
    }
    high / all
}

#[test]
fn harder_layers_are_brighter_at_matched_loudness() {
    let rom = Rom::get();
    for (h, name) in NAMES.iter().enumerate() {
        for v in 0..VARIANTS {
            let share = |l| {
                let s = rom.sound(h, l, v);
                high_share(s.samples)
            };
            let (soft, mid, hard) = (share(0), share(1), share(2));
            if v == 0 {
                println!(
                    "{name}: above 4 kHz, soft {:.1} dB, middle {:.1} dB, hard {:.1} dB",
                    10.0 * soft.log10(),
                    10.0 * mid.log10(),
                    10.0 * hard.log10()
                );
            }
            assert!(hard > soft, "{name} variant {v}: {hard} ≤ {soft}");
        }
    }
}

/// `x`'s energy where a 25 kHz clock folds (12.5 to 18 kHz) against
/// its energy where the folds land and are heard (2 to 10 kHz), in dB:
/// two-pole filters, each run twice.
fn fold_ratio(x: &[f32]) -> f64 {
    let sr = ROM_RATE;
    let energy = |hp: f32, lp: Option<f32>| {
        let mut high = [Svf::new(hp, 0.707, sr), Svf::new(hp, 0.707, sr)];
        let mut low = lp.map(|f| [Svf::new(f, 0.707, sr), Svf::new(f, 0.707, sr)]);
        x.iter().fold(0.0, |e, &v| {
            let once = high[0].tick(v).high;
            let mut out = high[1].tick(once).high;
            if let Some(low) = &mut low {
                let once = low[0].tick(out).low;
                out = low[1].tick(once).low;
            }
            e + f64::from(out * out)
        })
    };
    10.0 * (energy(12_500.0, None) / energy(2_000.0, Some(10_000.0))).log10()
}

/// The least fold ratio of each hit's middle layer (0034): enough
/// above a 25 kHz clock's Nyquist that the clock is heard. Kick and tom
/// reach it with their click alone; their 2–10 kHz is small too.
const FOLD_FLOOR: [f64; HITS] = [
    -14.0, -11.0, -25.0, -16.0, -13.0, -18.0, -22.0, -17.0, -12.0,
];

#[test]
fn every_strike_reaches_where_the_clocks_fold() {
    let rom = Rom::get();
    for (h, name) in NAMES.iter().enumerate() {
        for v in 0..VARIANTS {
            let r = fold_ratio(rom.sound(h, 1, v).samples);
            if v == 0 {
                println!("{name}: 12.5–18 kHz against 2–10 kHz, {r:.1} dB");
            }
            assert!(r >= FOLD_FLOOR[h], "{name} variant {v}: {r:.1} dB");
        }
    }
}

/// The ROM's hash as generated on ARM64 macOS: the platform's `sin`,
/// `cos` and `exp` make it, so elsewhere this is ignored. A change to
/// the generator changes it: listen, then update it.
#[test]
#[cfg_attr(
    not(all(target_os = "macos", target_arch = "aarch64")),
    ignore = "the ROM's hash is ARM64 macOS's"
)]
fn its_hash_is_known() {
    assert_eq!(
        format!("{:016x}", hash(Rom::get().samples())),
        "4eb968af0e513c8a"
    );
}

/// Every sound as raw f32 in `$VXN3_ROM_DUMP`, for listening.
#[test]
fn dump_for_listening() {
    let Some(dir) = std::env::var_os("VXN3_ROM_DUMP") else {
        return;
    };
    let rom = Rom::get();
    for (h, name) in NAMES.iter().enumerate() {
        for l in 0..VELOCITY_LAYERS {
            for v in 0..VARIANTS {
                let s = rom.sound(h, l, v);
                let bytes: Vec<u8> = s.samples.iter().flat_map(|x| x.to_le_bytes()).collect();
                let path = std::path::Path::new(&dir).join(format!("{name}-{l}-{v}.f32"));
                std::fs::write(path, bytes).expect("writable");
            }
        }
    }
}
