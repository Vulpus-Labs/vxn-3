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

/// A note number, exactly.
fn assert_note(value: f32, note: f32) {
    assert_eq!(value.to_bits(), note.to_bits(), "{value} is not {note}");
}

/// The kick's note, learnt as the editor's learn button does (0025), from
/// the slot the engine reports its notes in.
fn learn_kick(h: &mut Harness, key: u8) -> vxn3_params::ParamIndex {
    use silkscreen::bridge::LastNote;
    let note = Param::Voice(vxn3::Voice::Kick, vxn3::VoiceParam::Note).index();
    let mut last = LastNote::new();
    last.on(36);
    h.engine_value(vxn3_params::LAST_NOTE_VALUE, last.value())
        .advance(16.0);
    h.editor_mut().state.edit(|e| {
        e.set_learning(Some(silkscreen::Learning {
            param: note,
            source: vxn3_params::LAST_NOTE_VALUE,
        }));
    });
    last.on(key);
    h.engine_value(vxn3_params::LAST_NOTE_VALUE, last.value())
        .advance(16.0);
    note
}

#[test]
fn learn_sets_a_voice_note_as_one_undo_step() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let note = learn_kick(&mut h, 40);
    assert_note(h.model().get(note), 40.0);
    assert!(h.model().learning().is_none());
    assert!(h.editor_mut().undo());
    assert_note(h.model().get(note), 36.0);
}

#[test]
fn a_learnt_note_saves_and_loads_with_the_patch() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let note = learn_kick(&mut h, 35);
    let specs = &vxn3::PARAMS;
    let values = (0..specs.len()).map(|i| {
        h.model()
            .get(vxn3_params::ParamIndex(u32::try_from(i).unwrap()))
    });
    let text = silkscreen::Preset::capture("Learnt", specs, values).to_text(specs);
    let loaded = silkscreen::Preset::parse(&text).unwrap().values_for(specs);
    assert_note(loaded[note.0 as usize], 35.0);

    let mut fresh = Harness::new(vxn3::editor, 1.0);
    fresh.host_load(&[(note, loaded[note.0 as usize])]);
    assert_note(fresh.model().get(note), 35.0);
}
