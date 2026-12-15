//! The editor, driven headlessly. Snapshots live in `tests/snapshots/`;
//! after a deliberate visual change, re-bless them with
//! `SILKSCREEN_BLESS=1 cargo test` and look at the diffs.

use silkscreen_harness::{Harness, assert_snapshot};
use vxn3::{Global, Param, faceplate::ids};

const LEVEL: vxn3_params::ParamIndex = match Param::Global(Global::Master).index() {
    Some(i) => i,
    None => panic!("Master is a parameter"),
};

/// Each voice's pad, the tab of its page in the voice panel.
const PADS: [silkscreen::ControlId; 14] = [
    ids::VOICE_0,
    ids::VOICE_1,
    ids::VOICE_2,
    ids::VOICE_3,
    ids::VOICE_4,
    ids::VOICE_5,
    ids::VOICE_6,
    ids::VOICE_7,
    ids::VOICE_8,
    ids::VOICE_9,
    ids::VOICE_10,
    ids::VOICE_11,
    ids::VOICE_12,
    ids::VOICE_13,
];

#[test]
fn each_pad_shows_its_voice() {
    // Silent meters still settle for a while; let them rest first.
    let mut h = Harness::new(vxn3::editor, 1.0);
    h.advance(5000.0);
    assert_snapshot!(h, "page_00_1x");
    for (n, &pad) in PADS.iter().enumerate().skip(1) {
        h.click(pad).advance(16.0);
        assert_eq!(
            h.editor().state().shown_pages(),
            &[0, u16::try_from(n).unwrap()]
        );
        assert_snapshot!(h, &format!("page_{n:02}_1x"));
    }
}

#[test]
fn a_pad_plays_its_voice_and_shift_accents_it() {
    use silkscreen::bridge::EngineEvent;
    use silkscreen::core::Modifiers;
    use vxn3_params::actions::audition;

    let mut h = Harness::new(vxn3::editor, 1.0);
    let _ = h.engine_events();
    h.click(ids::VOICE_1).advance(16.0);
    h.click_with(
        ids::VOICE_1,
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    )
    .advance(16.0);
    let actions: Vec<_> = h
        .engine_events()
        .into_iter()
        .filter(|e| matches!(e, EngineEvent::Action { .. }))
        .collect();
    let snare = audition(vxn3::Voice::Snare);
    assert_eq!(
        actions,
        [
            EngineEvent::Action {
                id: snare,
                value: vxn3::pad::VELOCITY
            },
            EngineEvent::Action {
                id: snare,
                value: vxn3::pad::ACCENTED
            },
        ]
    );
    assert!(!h.model().can_undo(), "auditioning is not an edit");
    assert_eq!(h.editor().state().shown_pages(), &[0, 1], "and selects it");
}

#[test]
fn the_voice_panels_play_key_plays_its_voice_and_stays_put() {
    use silkscreen::bridge::EngineEvent;
    use silkscreen::core::Modifiers;
    use vxn3_params::actions::audition;

    let mut h = Harness::new(vxn3::editor, 1.0);
    h.click(ids::VOICE_1).advance(16.0);
    let _ = h.engine_events();
    h.click(ids::SNARE_PLAY).advance(16.0);
    h.click_with(
        ids::SNARE_PLAY,
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    )
    .advance(16.0);
    let actions: Vec<_> = h
        .engine_events()
        .into_iter()
        .filter(|e| matches!(e, EngineEvent::Action { .. }))
        .collect();
    let snare = audition(vxn3::Voice::Snare);
    assert_eq!(
        actions,
        [
            EngineEvent::Action {
                id: snare,
                value: vxn3::pad::VELOCITY
            },
            EngineEvent::Action {
                id: snare,
                value: vxn3::pad::ACCENTED
            },
        ]
    );
    assert!(!h.model().can_undo(), "auditioning is not an edit");
    assert_eq!(
        h.editor().state().shown_pages(),
        &[0, 1],
        "the snare still shown"
    );
}

#[test]
fn init_returns_every_param_to_its_default() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let default = h.model().get(LEVEL);
    h.drag(ids::MASTER, -40.0);
    assert_ne!(h.model().get(LEVEL).to_bits(), default.to_bits());
    h.click(ids::INIT).advance(16.0);
    assert_eq!(h.model().get(LEVEL).to_bits(), default.to_bits());
}

#[test]
fn the_mixers_mute_and_solo_buttons_latch() {
    use vxn3::{Voice, VoiceParam};
    let on = |h: &Harness, v, p| h.model().get(Param::Voice(v, p).index().unwrap()) >= 0.5;
    let mut h = Harness::new(vxn3::editor, 2.0);
    h.click(ids::MIX_SNARE_MUTE)
        .click(ids::MIX_KICK_SOLO)
        .advance(16.0);
    assert!(on(&h, Voice::Snare, VoiceParam::Mute));
    assert!(on(&h, Voice::Kick, VoiceParam::Solo));
    assert!(!on(&h, Voice::Kick, VoiceParam::Mute));
    h.move_to(silkscreen::core::Point::new(0.0, 0.0))
        .advance(16.0);
    assert_snapshot!(h, "mute_solo_2x");
    h.click(ids::MIX_SNARE_MUTE).advance(16.0);
    assert!(!on(&h, Voice::Snare, VoiceParam::Mute));
}

#[test]
fn a_hit_flashes_its_pads_lamp() {
    let slot = vxn3_params::hits_value(vxn3::Voice::Snare);
    let mut h = Harness::new(vxn3::editor, 2.0);
    h.engine_value(slot, 0.0).advance(16.0);
    let dark = h.snapshot().data().to_vec();
    // The engine reports a hit: the lamp lights.
    h.engine_value(slot, 1.0).advance(16.0);
    assert_snapshot!(h, "pad_flash_2x");
    assert_ne!(h.snapshot().data(), &dark[..], "lit");
    let bright = h.snapshot().data().to_vec();
    // And goes out after the flash.
    h.advance(vxn3::pad::FLASH_MS + 50.0);
    assert_eq!(h.snapshot().data(), &dark[..], "out again");
    // Muted, the snare still flashes, amber.
    h.click(ids::MIX_SNARE_MUTE)
        .move_to(silkscreen::core::Point::new(0.0, 0.0));
    h.advance(vxn3::pad::FLASH_MS + 50.0);
    let muted_dark = h.snapshot().data().to_vec();
    h.engine_value(slot, 2.0).advance(16.0);
    assert_snapshot!(h, "pad_flash_muted_2x");
    let dull = h.snapshot().data().to_vec();
    assert_ne!(dull, muted_dark, "lit");
    assert_ne!(dull, bright, "but not as brightly");
}

#[test]
fn dragging_the_master_knob_raises_the_master_level() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let before = h.model().get(LEVEL);
    h.drag(ids::MASTER, -20.0);
    assert!(h.model().get(LEVEL) > before);
}

#[test]
fn a_mixer_fader_moves_its_voices_level() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let level = Param::Voice(vxn3::Voice::Snare, vxn3::VoiceParam::Level)
        .index()
        .unwrap();
    let before = h.model().get(level);
    h.drag(ids::MIX_SNARE_LEVEL, 30.0);
    assert!(h.model().get(level) < before);
}

/// The meters, each from its engine meter: the voices', the return's,
/// the bus's input and output, and its gain reduction hanging down.
#[test]
fn the_meters_show_the_engines() {
    use vxn3_params::meters;
    let mut h = Harness::new(vxn3::editor, 2.0);
    let loud = vec![0.7_f32; 256];
    h.output(&[&loud, &loud]);
    for (i, v) in vxn3::Voice::ALL.into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let level = 0.05 + 0.065 * i as f32;
        h.engine_meter(meters::voice(v), [level, level * 0.5]);
    }
    h.engine_meter(meters::RETURN, [0.2, 0.3])
        .engine_meter(meters::BUS_IN, [0.9, 0.8])
        // 6 dB from the clipper, 12 from the glue.
        .engine_meter(meters::GAIN_REDUCTION, [2.0, 4.0])
        .engine_meter(meters::ECHO, [0.4, 0.4])
        .advance(16.0);
    assert_snapshot!(h, "meters_2x");
}

/// The effects' tabs: the gated reverb's page, or the tape echo's, the
/// voice panel's page kept.
#[test]
fn the_effects_tabs_show_the_reverb_or_the_echo() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    h.advance(5000.0);
    h.click(PADS[1]).advance(16.0);
    h.click(ids::FX_1).advance(16.0);
    assert_eq!(h.editor().state().shown_pages(), &[1, 1]);
    assert_snapshot!(h, "echo_1x");
    h.click(ids::FX_0).advance(16.0);
    assert_eq!(h.editor().state().shown_pages(), &[0, 1]);
}

#[test]
fn a_voices_learn_button_arms_its_note() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let note = Param::Voice(vxn3::Voice::Kick, vxn3::VoiceParam::Note)
        .index()
        .unwrap();
    h.click(PADS[0]).advance(16.0);
    h.click(ids::KICK_LEARN).advance(16.0);
    let learning = h.model().learning().expect("the button arms learn");
    assert_eq!(learning.param, note);
    assert_eq!(learning.source, vxn3_params::LAST_NOTE_VALUE);
}

#[test]
fn the_table_matches_the_typed_layout() {
    assert_eq!(vxn3::PARAMS.len(), vxn3_params::HOST_COUNT);
    let snare_decay = Param::Voice(vxn3::Voice::Snare, vxn3::VoiceParam::Decay)
        .index()
        .unwrap();
    assert_eq!(vxn3::PARAMS[snare_decay.0 as usize].name, "Snare Decay");
    // A kit's control has no place in the table.
    assert_eq!(
        Param::Voice(vxn3::Voice::Snare, vxn3::VoiceParam::BodyTune).index(),
        None
    );
}

/// A note number, exactly.
fn assert_note(value: f32, note: f32) {
    assert_eq!(value.to_bits(), note.to_bits(), "{value} is not {note}");
}

/// The kick's note, learnt as the editor's learn button does (0025), from
/// the slot the engine reports its notes in.
fn learn_kick(h: &mut Harness, key: u8) -> vxn3_params::ParamIndex {
    use silkscreen::bridge::LastNote;
    let note = Param::Voice(vxn3::Voice::Kick, vxn3::VoiceParam::Note)
        .index()
        .unwrap();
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

/// Every Kit's value: the machine's, then each voice's.
fn kits(h: &Harness) -> Vec<f32> {
    std::iter::once(Param::Global(Global::Kit))
        .chain(
            vxn3::Voice::ALL
                .into_iter()
                .map(|v| Param::Voice(v, vxn3::VoiceParam::Kit)),
        )
        .map(|p| h.model().get(p.index().unwrap()))
        .collect()
}

#[test]
#[allow(clippy::float_cmp)] // kit positions are whole numbers, exactly
fn the_machines_kit_sets_every_voices_as_one_step() {
    let mut h = Harness::new(vxn3::editor, 1.0);
    let before = kits(&h);
    // A voice of its own first: the machine's Kit overrides it.
    h.editor_mut().state.edit(|e| {
        let p = Param::Voice(vxn3::Voice::Snare, vxn3::VoiceParam::Kit);
        e.begin(p.index().unwrap());
        e.set(p.index().unwrap(), 4.0);
        e.end(p.index().unwrap());
    });
    // Open the list, above the field (at the bottom of the window, there
    // is no room under it), and choose 1980, its first row.
    h.click(ids::KIT).advance(16.0);
    assert_snapshot!(h, "kit_list_1x");
    let field = vxn3::faceplate::LAYOUT.control(ids::KIT).rect;
    let row = silkscreen::list::ROW_H;
    #[allow(clippy::cast_precision_loss)]
    let list_h = vxn3_params::def::YEARS.len() as f32 * row + 6.0;
    let top = field.y - 2.0 - list_h;
    assert!(top > 0.0);
    h.click_at(silkscreen::core::Point::new(
        field.x + 10.0,
        top + 3.0 + row / 2.0,
    ))
    .advance(16.0);
    assert!(kits(&h).iter().all(|&k| k == 0.0), "{:?}", kits(&h));
    // The wheel steps them all.
    h.wheel(ids::KIT, -1.0).advance(16.0);
    assert!(kits(&h).iter().all(|&k| k == 1.0), "{:?}", kits(&h));
    // One undo each.
    assert!(h.editor_mut().undo());
    assert!(kits(&h).iter().all(|&k| k == 0.0));
    assert!(h.editor_mut().undo());
    assert_eq!(kits(&h)[2], 4.0, "the snare's own, back");
    assert!(h.editor_mut().undo());
    assert_eq!(kits(&h), before);
}

/// MODERN (0046) latches the machine's Modern.
#[test]
fn the_modern_button_latches_modern() {
    let modern = Param::Global(Global::Modern).index().unwrap();
    let mut h = Harness::new(vxn3::editor, 1.0);
    assert!(h.model().get(modern) < 0.5);
    h.click(ids::MODERN).advance(16.0);
    assert!(h.model().get(modern) >= 0.5);
    h.click(ids::MODERN).advance(16.0);
    assert!(h.model().get(modern) < 0.5);
}

/// The reverb's mode is a paddle switch (0049): a click on its upper
/// half throws it up, to Plate; on its lower half, down, to Non-linear.
#[test]
fn the_reverb_mode_paddle_throws_up_and_down() {
    let mode = Param::Global(Global::ReverbMode).index().unwrap();
    let mut h = Harness::new(vxn3::editor, 1.0);
    assert!(h.model().get_normalized(mode) < 0.5, "Non-linear to start");
    let c = h.centre(ids::REVERB_MODE);
    h.click_at(silkscreen::core::Point::new(c.x, c.y - 6.0))
        .advance(16.0);
    assert!(h.model().get_normalized(mode) > 0.5, "up: Plate");
    h.click_at(silkscreen::core::Point::new(c.x, c.y + 6.0))
        .advance(16.0);
    assert!(h.model().get_normalized(mode) < 0.5, "down: Non-linear");
}

/// The manual's figures (ticket 0066): the editor as it draws, at 2x, on
/// the kick's page, the snare's, and the kick's with the tape echo shown,
/// to `target/manual/figures/`. `manual/build.sh` runs it.
#[test]
#[ignore = "renders the manual's figures"]
fn manual_figures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/manual/figures");
    std::fs::create_dir_all(&root).expect("target/ is writable");
    let away = silkscreen::core::Point::new(0.0, 0.0);
    let mut h = Harness::new(vxn3::editor, 2.0);
    // Silent meters still settle for a while; let them rest first.
    h.advance(5000.0).move_to(away).advance(16.0);
    h.save_png(root.join("page0.png"));
    h.click(ids::FX_1).move_to(away).advance(16.0);
    h.save_png(root.join("echo.png"));
    h.click(ids::FX_0)
        .click(PADS[1])
        .move_to(away)
        .advance(16.0);
    h.save_png(root.join("page1.png"));
}
