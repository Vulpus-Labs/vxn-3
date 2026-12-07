//! The editor, driven headlessly. Snapshots live in `tests/snapshots/`;
//! after a deliberate visual change, re-bless them with
//! `SILKSCREEN_BLESS=1 cargo test` and look at the diffs.

use silkscreen_harness::{Harness, assert_snapshot};
use vxn3::{LEVEL, faceplate::ids};

#[test]
fn the_faceplate_draws() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    assert_snapshot!(h, "initial_1x");
}

#[test]
fn dragging_the_level_knob_raises_the_level() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let before = h.model().get(LEVEL);
    h.drag(ids::LEVEL, -20.0);
    assert!(h.model().get(LEVEL) > before);
}
