//! The typed enums against the table's layout.

use vxn3_params::{COUNT, Global, Param, ParamIndex, Voice, VoiceParam};

#[test]
fn every_index_round_trips() {
    for i in 0..COUNT {
        let index = ParamIndex(u32::try_from(i).unwrap());
        let p = Param::from_index(index).expect("every index is a parameter");
        assert_eq!(p.index(), index);
    }
    assert_eq!(
        Param::from_index(ParamIndex(u32::try_from(COUNT).unwrap())),
        None
    );
}

#[test]
fn the_layout_is_globals_then_voices() {
    assert_eq!(Param::Global(Global::Master).index(), ParamIndex(0));
    let first = Param::Voice(Voice::Kick, VoiceParam::Level).index();
    assert_eq!(first.0 as usize, Global::ALL.len());
    assert_eq!(
        COUNT,
        Global::ALL.len() + Voice::ALL.len() * VoiceParam::ALL.len()
    );
    assert_eq!(Voice::ALL.len(), 14);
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
