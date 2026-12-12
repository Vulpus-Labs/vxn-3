//! `PARAMETERS.md` and `ids.ledger` are generated from the declaration
//! and committed. These tests fail when either is out of date; after a
//! deliberate change, `VXN3_BLESS=1 cargo test -p vxn3-params` rewrites
//! them. The ledger's check can't be blessed away: an id given to another
//! parameter fails either way.

use std::path::PathBuf;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn bless() -> bool {
    std::env::var_os("VXN3_BLESS").is_some()
}

fn compare(name: &str, want: &str) {
    let file = path(name);
    let have = std::fs::read_to_string(&file).unwrap_or_default();
    if have == want {
        return;
    }
    if bless() {
        std::fs::write(&file, want).expect("writable");
        return;
    }
    panic!(
        "{} is out of date with def.rs. Run `VXN3_BLESS=1 cargo test -p vxn3-params` and review the diff",
        file.display()
    );
}

#[test]
fn parameters_md_is_current() {
    let md = vxn3_params::codegen::markdown().expect("the declaration checks");
    compare("../../PARAMETERS.md", &md);
}

#[test]
fn no_id_is_reused_and_the_ledger_is_current() {
    let have = std::fs::read_to_string(path("ids.ledger")).unwrap_or_default();
    let want = vxn3_params::codegen::ledger(&have).unwrap_or_else(|e| panic!("{e}"));
    compare("ids.ledger", &want);
}

#[test]
fn the_manuals_reference_is_current() {
    let typ = vxn3_params::codegen::typst().expect("the declaration checks");
    compare("../../manual/generated/parameters.typ", &typ);
}

/// Every parameter a host sees is in the manual's reference: each
/// global by id, each voice parameter by its offset from every base.
#[test]
fn every_host_parameter_is_in_the_reference() {
    let typ = vxn3_params::codegen::typst().expect("the declaration checks");
    let globals = typ.split("#let voices").next().expect("globals first");
    let voices = typ
        .split("#let every")
        .nth(1)
        .expect("voice parameters after the voices");
    let rows = vxn3_params::codegen::rows().expect("the declaration checks");
    let mut missing = Vec::new();
    for r in rows.iter().filter(|r| r.issued && !r.param.kit) {
        let (within, id) = if r.id < 1000 {
            (globals, r.id)
        } else {
            (voices, r.param.id)
        };
        let entry = format!("(id: {id}, name: \"{}\"", r.param.name);
        if !within.contains(&entry) {
            missing.push(r.name.clone());
        }
    }
    assert!(
        missing.is_empty(),
        "not in the manual's reference: {missing:?}"
    );
}
