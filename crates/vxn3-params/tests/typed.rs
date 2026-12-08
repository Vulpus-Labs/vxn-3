//! The typed enums against the table's layout.

use vxn3_params::{
    COUNT, DEFAULTS, Global, HOST_COUNT, KIT_VALUES, Param, ParamIndex, Voice, VoiceParam,
};

/// Every control, in slot order.
fn controls() -> Vec<Param> {
    Global::ALL
        .iter()
        .map(|&g| Param::Global(g))
        .chain(
            Voice::ALL
                .iter()
                .flat_map(|&v| VoiceParam::ALL.iter().map(move |&p| Param::Voice(v, p))),
        )
        .collect()
}

#[test]
fn every_index_round_trips() {
    for i in 0..HOST_COUNT {
        let index = ParamIndex(u32::try_from(i).unwrap());
        let p = Param::from_index(index).expect("every index is a parameter");
        assert_eq!(p.index(), Some(index));
        assert!(!p.is_kit());
    }
    assert_eq!(
        Param::from_index(ParamIndex(u32::try_from(HOST_COUNT).unwrap())),
        None
    );
}

#[test]
fn every_control_has_its_slot_and_a_kits_has_no_index() {
    let all = controls();
    assert_eq!(all.len(), COUNT);
    let mut hosted = 0;
    for (slot, p) in all.iter().enumerate() {
        assert_eq!(p.slot(), slot);
        assert_eq!(p.index().is_none(), p.is_kit(), "{p:?}");
        hosted += usize::from(!p.is_kit());
    }
    assert_eq!(hosted, HOST_COUNT);
}

#[test]
fn the_layout_is_globals_then_voices() {
    assert_eq!(Param::Global(Global::Master).index(), Some(ParamIndex(0)));
    let first = Param::Voice(Voice::Kick, VoiceParam::Level)
        .index()
        .unwrap();
    assert_eq!(
        first.0 as usize,
        Global::ALL.iter().filter(|g| !g.is_kit()).count()
    );
    assert_eq!(
        COUNT,
        Global::ALL.len() + Voice::ALL.len() * VoiceParam::ALL.len()
    );
    assert_eq!(Voice::ALL.len(), 14);
}

#[test]
fn the_default_kit_is_the_defaults_and_kits_differ_only_in_their_controls() {
    let default = Param::Global(Global::Kit).slot();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let at = DEFAULTS[default] as usize;
    assert_eq!(KIT_VALUES[at].map(f32::to_bits), DEFAULTS.map(f32::to_bits));
    for kit in &KIT_VALUES {
        for p in controls() {
            if !p.is_kit() {
                assert_eq!(
                    kit[p.slot()].to_bits(),
                    DEFAULTS[p.slot()].to_bits(),
                    "{p:?}"
                );
            }
        }
    }
}

#[test]
fn every_row_has_an_id_and_they_differ() {
    let rows = vxn3_params::codegen::rows().unwrap();
    assert_eq!(rows.len(), COUNT);
    let mut ids: Vec<u32> = rows.iter().map(|r| r.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), COUNT);
}

#[test]
fn the_dacs_labels_name_their_rates_and_depths() {
    use vxn3_params::def::{self, DAC_BITS, DAC_CLOCKS, Kind};
    let labels = |key: &str| match def::VOICE.iter().find(|p| p.key == key).map(|p| p.kind) {
        Some(Kind::Stepped { labels, .. }) => labels,
        other => panic!("{key}: {other:?}"),
    };
    let clocks: Vec<f32> = labels("dac_clock")
        .iter()
        .map(|l| l.trim_end_matches(" kHz").parse::<f32>().unwrap() * 1_000.0)
        .collect();
    assert_eq!(clocks.len(), DAC_CLOCKS.len());
    for (l, c) in clocks.iter().zip(DAC_CLOCKS) {
        assert!((l - c).abs() < 0.5, "{l} {c}");
    }
    let bits: Vec<u32> = labels("dac_bits")
        .iter()
        .map(|l| l.parse().unwrap())
        .collect();
    assert_eq!(bits, DAC_BITS);
}
