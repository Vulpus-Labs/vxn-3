//! Runs the faceplate's layout (`layout.rs`), renders its SVG to PNGs at
//! each scale and generates the `faceplate` module, writes every
//! control's binding, and writes the parameter table from `vxn3-params`'
//! declaration.

use std::fmt::Write as _;
use std::path::PathBuf;

#[allow(dead_code)]
#[path = "layout.rs"]
mod layout;

fn main() {
    println!("cargo::rerun-if-changed=layout.rs");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let plate = layout::plate();

    // The faceplate renders from the layout's own SVG; the committed
    // vxn3.svg is checked against it by tests/faceplate.rs. Its renders
    // (ticket 0048) are linked from the crate's render/, which
    // tests/faceplate.rs checks are the layout's.
    let dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let render = PathBuf::from(&dir).join(layout::RENDER);
    println!("cargo::rerun-if-changed={}", render.display());
    let svg = out.join("vxn3.svg");
    std::fs::write(&svg, layout::linked(&plate.svg(), &dir)).expect("OUT_DIR is writable");
    let mut faceplate = silkscreen_build::Faceplate::new(&svg)
        // The legends are Jost, the face the editor's own text uses.
        .font_dir(silkscreen_build::TEXT_FONT_DIR);
    for (skin, frames) in &plate.skins {
        let frames: Vec<PathBuf> = (0..*frames)
            .map(|i| render.join(format!("{skin}.{i}.png")))
            .collect();
        faceplate = faceplate.skin(skin, &frames);
        // A knob is round and plain: its pointer turns over a still
        // body, so the light stays put (frame 0 the pointer, 1 the
        // body; one body frame for any angle).
        if skin.starts_with("knob_") {
            faceplate = faceplate.skin_cycle(skin, 360.0);
        }
    }
    faceplate.build();
    std::fs::write(out.join("bindings.rs"), bindings(&plate)).expect("OUT_DIR is writable");

    // The factory bank (ticket 0064), checked and embedded: the files
    // `tests/presets.rs` writes from `presets.rs`.
    silkscreen_build::FactoryBank::new("presets/factory").build();

    let table = match vxn3_params::codegen::table() {
        Ok(table) => table,
        Err(e) => {
            println!("cargo::error=vxn-3's parameters: {e}");
            return;
        }
    };
    std::fs::write(out.join("params.rs"), table).expect("OUT_DIR is writable");
}

/// `controls()`, every control bound, `meter_sources()`, each meter's
/// source, and `widgets()`, the controls vxn-3 draws itself, as Rust.
fn bindings(plate: &layout::Plate) -> String {
    let mut s = String::from(
        "/// Every control on the faceplate, bound (generated from `layout.rs`).\n\
         #[allow(clippy::too_many_lines)]\n\
         fn controls() -> faceplate::Controls<Box<dyn Binding>> {\n    faceplate::Controls {\n",
    );
    for (name, binding) in &plate.bindings {
        let _ = writeln!(s, "        {name}: {binding},");
    }
    s.push_str("    }\n}\n\n");
    let _ = writeln!(
        s,
        "/// Each meter control and what it shows (generated from `layout.rs`).\n\
         fn meter_sources() -> [(ControlId, MeterSource); {}] {{\n    [",
        plate.meters.len()
    );
    for (name, source) in &plate.meters {
        let _ = writeln!(
            s,
            "        (faceplate::ids::{}, {source}),",
            name.to_uppercase()
        );
    }
    s.push_str("    ]\n}\n\n");
    let _ = writeln!(
        s,
        "/// Each control vxn-3 draws itself, and its widget (generated from `layout.rs`).\n\
         #[allow(clippy::too_many_lines)]\n\
         fn widgets() -> [(ControlId, MakeWidget); {}] {{\n    [",
        plate.widgets.len()
    );
    for (name, widget) in &plate.widgets {
        let _ = writeln!(
            s,
            "        (faceplate::ids::{}, |control| {{ let _ = control; {widget} }}),",
            name.to_uppercase()
        );
    }
    s.push_str("    ]\n}\n");
    s
}
