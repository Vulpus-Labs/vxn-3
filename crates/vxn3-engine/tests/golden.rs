//! Each sounding voice with its defaults, dry (the reverb's return
//! off: the reverb has its own tests), bit for bit, against
//! `tests/golden/<voice>.f32` (`VXN3_BLESS=1` rewrites them; listen to
//! what changed before you do). The engine uses the platform's `sin`,
//! `cos` and `exp2`, so the golden files are ARM64 macOS's, where they
//! are blessed; elsewhere these tests are ignored.

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param};

fn check(name: &str, key: u8) {
    let mut e = Drums::loaded(48_000.0);
    e.set_param(Param::Global(Global::ReturnLevel).index(), -60.0);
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
