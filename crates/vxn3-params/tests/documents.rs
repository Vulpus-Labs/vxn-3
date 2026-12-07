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
