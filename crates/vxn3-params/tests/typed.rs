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
        let absent = matches!(p, Param::Voice(v, q) if !v.has(*q));
        assert_eq!(p.index().is_none(), p.is_kit() || absent, "{p:?}");
        hosted += usize::from(p.index().is_some());
    }
    assert_eq!(hosted, HOST_COUNT);
}

#[test]
fn only_the_kick_and_toms_have_pitch_channel_and_glide() {
    let pitched = [Voice::Kick, Voice::LowTom, Voice::MidTom, Voice::HighTom];
    for v in Voice::ALL {
        for q in [VoiceParam::PitchChannel, VoiceParam::Glide] {
            assert_eq!(v.has(q), pitched.contains(&v), "{v:?} {q:?}");
            assert_eq!(Param::Voice(v, q).index().is_some(), v.has(q));
        }
        assert!(v.has(VoiceParam::Level));
    }
    // After every voice's parameters, voice by voice.
    let last_every = Param::Voice(Voice::Tambourine, VoiceParam::EchoSend)
        .index()
        .unwrap();
    let first_few = Param::Voice(Voice::Kick, VoiceParam::PitchChannel)
        .index()
        .unwrap();
    assert_eq!(first_few.0, last_every.0 + 1);
    assert_eq!(
        Param::Voice(Voice::HighTom, VoiceParam::Glide).index(),
        Some(ParamIndex(u32::try_from(HOST_COUNT - 1).unwrap()))
    );
    // A voice without it keeps it at Off.
    let channel = |v| DEFAULTS[Param::Voice(v, VoiceParam::PitchChannel).slot()].to_bits();
    assert_eq!(channel(Voice::Snare), 0f32.to_bits());
    assert_eq!(channel(Voice::Kick), 2f32.to_bits());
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
    let mut ids: Vec<u32> = rows.iter().filter(|r| r.issued).map(|r| r.id).collect();
    let issued = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), issued);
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
