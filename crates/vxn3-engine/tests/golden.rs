//! Each sounding voice with its defaults, dry (the reverb's return
//! off), and the snare and clap wet, through the non-linear reverb in
//! each shape and the plate, and the snare through the bus, bit for
//! bit, against
//! `tests/golden/<voice>.f32` (`VXN3_BLESS=1` rewrites them; listen to
//! what changed before you do). The engine uses the platform's `sin`,
//! `cos` and `exp2`, so the golden files are ARM64 macOS's, where they
//! are blessed; elsewhere these tests are ignored.

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param};

fn check(name: &str, key: u8) {
    render(name, key, &[(Global::ReturnLevel, -60.0)]);
}

/// The reverb's return on, the envelope in `shape`; a shape of 2 is
/// the plate.
fn wet(name: &str, key: u8, shape: f32) {
    if shape > 1.0 {
        render(name, key, &[(Global::ReverbMode, 1.0)]);
    } else {
        render(name, key, &[(Global::ReverbShape, shape)]);
    }
}

fn render(name: &str, key: u8, globals: &[(Global, f32)]) {
    let mut e = Drums::loaded(48_000.0);
    // The bus a delay: these pin the voices and the reverb, `bus` the bus.
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    for &(g, x) in globals {
        e.set_param(Param::Global(g).index(), x);
    }
    e.note(NoteEvent::On {
        channel: 9,
        key,
        velocity: 1.0,
    });
    let n = 24_000;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.process(&mut [a, b]);
    }
    let bytes: Vec<u8> = l.iter().flat_map(|s| s.to_le_bytes()).collect();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.f32"));
    if std::env::var_os("VXN3_BLESS").is_some() {
        std::fs::write(&path, &bytes).expect("writable");
        return;
    }
    let want = std::fs::read(&path)
        .unwrap_or_else(|_| panic!("{}: bless it with VXN3_BLESS=1", path.display()));
    assert_eq!(bytes.len(), want.len(), "{name}: length");
    if let Some(i) = (0..n).find(|&i| bytes[4 * i..4 * i + 4] != want[4 * i..4 * i + 4]) {
        panic!(
            "{name} differs from sample {i}; if that's intended, re-bless with VXN3_BLESS=1 and listen"
        );
    }
}

macro_rules! golden {
    ($($test:ident: $name:literal at $key:literal),* $(,)?) => {$(
        #[test]
        #[cfg_attr(
            not(all(target_os = "macos", target_arch = "aarch64")),
            ignore = "golden renders are ARM64 macOS's"
        )]
        fn $test() {
            check($name, $key);
        }
    )*};
}

golden! {
    kick: "kick" at 36,
    snare: "snare" at 38,
    rim: "rim" at 37,
    low_tom: "low_tom" at 41,
    mid_tom: "mid_tom" at 45,
    high_tom: "high_tom" at 48,
    claves: "claves" at 75,
    closed_hat: "closed_hat" at 42,
    open_hat: "open_hat" at 46,
    crash: "crash" at 49,
    ride: "ride" at 51,
    cowbell: "cowbell" at 56,
    clap: "clap" at 39,
    tambourine: "tambourine" at 54,
}

macro_rules! golden_wet {
    ($($test:ident: $name:literal at $key:literal, $shape:literal),* $(,)?) => {$(
        #[test]
        #[cfg_attr(
            not(all(target_os = "macos", target_arch = "aarch64")),
            ignore = "golden renders are ARM64 macOS's"
        )]
        fn $test() {
            wet($name, $key, $shape);
        }
    )*};
}

golden_wet! {
    snare_flat: "snare_flat" at 38, 0.0,
    snare_rising: "snare_rising" at 38, 1.0,
    clap_flat: "clap_flat" at 39, 0.0,
    snare_plate: "snare_plate" at 38, 2.0,
}

/// The snare through the bus in use: driven 12 dB, the glue at its
/// defaults, Bus Mix 1.
#[test]
#[cfg_attr(
    not(all(target_os = "macos", target_arch = "aarch64")),
    ignore = "golden renders are ARM64 macOS's"
)]
fn snare_bus() {
    render(
        "snare_bus",
        38,
        &[(Global::BusMix, 1.0), (Global::ClipDrive, 12.0)],
    );
}
