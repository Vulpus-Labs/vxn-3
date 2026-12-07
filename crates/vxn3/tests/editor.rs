//! The editor, driven headlessly. Snapshots live in `tests/snapshots/`;
//! after a deliberate visual change, re-bless them with
//! `SILKSCREEN_BLESS=1 cargo test` and look at the diffs.

use silkscreen_harness::{Harness, assert_snapshot};
use vxn3::{Global, Param, faceplate::ids};

const LEVEL: vxn3_params::ParamIndex = Param::Global(Global::Master).index();

#[test]
fn the_faceplate_draws() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    assert_snapshot!(h, "initial_1x");
}

#[test]
fn dragging_the_level_knob_raises_the_master_level() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let before = h.model().get(LEVEL);
    h.drag(ids::LEVEL, -20.0);
    assert!(h.model().get(LEVEL) > before);
}

#[test]
fn the_table_matches_the_typed_layout() {
    assert_eq!(vxn3::PARAMS.len(), vxn3_params::COUNT);
    let snare_tune = Param::Voice(vxn3::Voice::Snare, vxn3::VoiceParam::BodyTune).index();
    assert_eq!(vxn3::PARAMS[snare_tune.0 as usize].name, "Snare Body Tune");
}
