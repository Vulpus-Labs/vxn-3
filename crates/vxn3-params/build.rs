//! Generates the typed enums (`Voice`, `VoiceParam`, `Global`, `Param`)
//! from `src/def.rs`. A mistake in the declaration fails the build with
//! what is wrong and the fix.

#![allow(missing_docs, dead_code)]

#[path = "src/codegen.rs"]
mod codegen;
#[path = "src/def.rs"]
mod def;

fn main() {
    println!("cargo::rerun-if-changed=src/def.rs");
    println!("cargo::rerun-if-changed=src/codegen.rs");
    let code = match codegen::typed() {
        Ok(code) => code,
        Err(e) => {
            println!("cargo::error=vxn-3's parameters: {e}");
            return;
        }
    };
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("typed.rs"), code).expect("OUT_DIR is writable");
}
