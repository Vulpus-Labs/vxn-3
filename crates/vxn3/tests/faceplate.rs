//! The committed `vxn3.svg` is the layout's output (ticket 0026): it is
//! what people and the faceplate's art are drawn from, so it may not
//! drift from what the plugin renders. After changing `layout.rs`,
//! `VXN3_BLESS=1 cargo test -p vxn3` rewrites it; inspect the diff.
//!
//! `cargo test -p vxn3 --test faceplate -- --ignored` renders each page
//! with its controls drawn in place, to `target/faceplate/preview/`, for
//! reviewing a layout.

#[allow(dead_code, clippy::pedantic)]
#[path = "../layout.rs"]
mod layout;

use std::path::{Path, PathBuf};

fn committed() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("vxn3.svg")
}

#[test]
fn the_committed_svg_is_the_layouts() {
    let svg = layout::plate().svg();
    if std::env::var_os("VXN3_BLESS").is_some() {
        std::fs::write(committed(), &svg).expect("vxn3.svg is writable");
        return;
    }
    let on_disk = std::fs::read_to_string(committed()).unwrap_or_default();
    assert!(
        on_disk == svg,
        "crates/vxn3/vxn3.svg is not layout.rs's output: run VXN3_BLESS=1 cargo test -p vxn3 \
         and inspect the diff"
    );
}

/// The hash `blender/faceplate.py` writes to `render/STAMP`.
fn fnv1a64(data: &[u8]) -> u64 {
    data.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The renders (ticket 0048) are the layout's: `render/STAMP` holds the
/// hash of the SVG they were baked from.
#[test]
fn the_renders_are_the_layouts() {
    let svg = layout::plate().svg();
    let stamp = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(layout::RENDER)
        .join("STAMP");
    let baked = std::fs::read_to_string(&stamp).unwrap_or_default();
    assert!(
        baked.trim() == format!("{:016x}", fnv1a64(svg.as_bytes())),
        "crates/vxn3/render/ was baked from another layout: with vxn3.svg current, run \
         /Applications/Blender.app/Contents/MacOS/Blender -b -P blender/faceplate.py -- --bake \
         and inspect the renders"
    );
}

/// The widgets draw a knob's arc and a pad's ring where the layout's
/// markers leave room for them.
#[test]
fn the_rings_are_the_layouts() {
    assert!((layout::KNOB_RING - vxn3::KNOB_RING).abs() < f32::EPSILON);
    assert!((layout::PAD_RING - vxn3::PAD_RING).abs() < f32::EPSILON);
}

#[test]
#[ignore = "renders previews for review"]
fn previews() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/faceplate/preview");
    std::fs::create_dir_all(&root).expect("target/ is writable");
    let plate = layout::plate();
    // Each voice's page with the reverb; the first's with the echo too.
    let views = (0..layout::PAGES)
        .map(|page| (format!("page{page}"), page, 0))
        .chain([("echo".to_owned(), 0, 1)]);
    for (name, page, fx) in views {
        let svg = root.join(format!("{name}.svg"));
        let linked = layout::linked(&plate.preview_svg(page, fx), env!("CARGO_MANIFEST_DIR"));
        std::fs::write(&svg, linked).expect("target/ is writable");
        silkscreen_build::Faceplate::new(&svg)
            .font_dir(silkscreen_build::TEXT_FONT_DIR)
            .scales(&[1.0, 2.0])
            .out_dir(&root)
            .generate()
            .unwrap_or_else(|e| panic!("{e}"));
    }
    println!("wrote {}", root.display());
}

/// Every host parameter has a control (0039): a voice's on its strip or
/// in its voice panel, the machine's in the header or the column. The kits'
/// own controls have none (`layout.rs` refuses them).
#[test]
fn every_parameter_is_on_the_faceplate() {
    use vxn3_params::codegen::camel;
    use vxn3_params::def;
    let plate = layout::plate();
    let bound = |expr: &str| plate.bindings.iter().any(|(_, b)| b.contains(expr));
    let mut missing = Vec::new();
    for voice in def::VOICES {
        let has = |p: &def::Param| p.only.is_empty() || p.only.contains(&voice.key);
        for p in def::VOICE.iter().filter(|p| !p.kit && has(p)) {
            let expr = format!(
                "host(Param::Voice(Voice::{}, VoiceParam::{}))",
                camel(voice.key),
                camel(p.key)
            );
            if !bound(&expr) {
                missing.push(format!("{} {}", voice.key, p.key));
            }
        }
    }
    for p in def::GLOBAL.iter().filter(|p| !p.kit) {
        if !bound(&format!("host(Param::Global(Global::{}))", camel(p.key))) {
            missing.push(p.key.to_owned());
        }
    }
    assert!(missing.is_empty(), "no control for: {missing:?}");
}

/// The manual's figures crop the previews to the layout's regions:
/// `manual/generated/regions.typ`, rewritten by `VXN3_BLESS=1`.
#[test]
fn the_manuals_regions_are_the_layouts() {
    use std::fmt::Write as _;
    let mut want = String::from(
        "// Generated from crates/vxn3/layout.rs by its tests (`VXN3_BLESS=1 cargo test -p vxn3`\n\
         // rewrites it): the faceplate's areas, in layout units, for the manual's figures.\n\n\
         #let regions = (\n",
    );
    for (name, [x, y, w, h]) in &layout::plate().regions {
        let _ = writeln!(want, "  {name}: (x: {x}, y: {y}, w: {w}, h: {h}),");
    }
    want.push_str(")\n");
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../manual/generated/regions.typ");
    let have = std::fs::read_to_string(&file).unwrap_or_default();
    if have == want {
        return;
    }
    if std::env::var_os("VXN3_BLESS").is_some() {
        std::fs::write(&file, want).expect("manual/ is writable");
        return;
    }
    panic!("manual/generated/regions.typ is not layout.rs's: run VXN3_BLESS=1 cargo test -p vxn3");
}
