//! Renders `vxn3.svg` to PNGs at each scale and generates the
//! `faceplate` module, and writes the parameter table from
//! `vxn3-params`' declaration.

fn main() {
    silkscreen_build::Faceplate::new("vxn3.svg")
        // The legends are Jost, the face the editor's own text uses.
        .font_dir(silkscreen_build::TEXT_FONT_DIR)
        .build();
    let table = match vxn3_params::codegen::table() {
        Ok(table) => table,
        Err(e) => {
            println!("cargo::error=vxn-3's parameters: {e}");
            return;
        }
    };
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("params.rs"), table).expect("OUT_DIR is writable");
}
