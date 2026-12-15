//! Multi-out (ADR 0001 §7): handed a pair per voice and one for the
//! effects beside the main pair, the engine puts each voice and the
//! effects on their own, lined up with the main output, and the main
//! output doesn't change. To Main and FX to Main take a voice or the
//! effects out of the main output alone (0072).

use silkscreen_bridge::Engine;
use vxn3_engine::{Drums, OUTPUT_CHANNELS};
use vxn3_params::{Global, Param, Voice, VoiceParam};

const LEN: usize = 12_000;

/// The kick and the closed hat, struck at once, then the kick again,
/// rendered in uneven blocks onto `channels` channels.
fn render(channels: usize, setup: &[(Param, f32)]) -> Vec<Vec<f32>> {
    let mut e = Drums::loaded(48_000.0);
    for &(p, x) in setup {
        e.set(p, x);
    }
    let mut out = vec![vec![0.0f32; LEN]; channels];
    let mut at = 0;
    for (k, block) in [100, 37, 512, 64, 1000].iter().cycle().enumerate() {
        if at >= LEN {
            break;
        }
        if k == 0 {
            e.hit(Voice::Kick, 0.9);
            e.hit(Voice::ClosedHat, 0.7);
        }
        if k == 5 {
            e.hit(Voice::Kick, 0.5);
        }
        let n = (*block).min(LEN - at);
        let mut chans: Vec<&mut [f32]> = out.iter_mut().map(|c| &mut c[at..at + n]).collect();
        e.process(&mut chans);
        at += n;
    }
    out
}

#[test]
fn the_main_pair_is_unchanged_bit_for_bit() {
    let two = render(2, &[]);
    let all = render(OUTPUT_CHANNELS, &[]);
    for c in 0..2 {
        assert!(
            two[c]
                .iter()
                .zip(&all[c])
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "main channel {c}"
        );
    }
}

#[test]
fn each_voice_is_on_its_own_pair_lined_up_with_the_main_output() {
    // The bus passing the sum, no reverb or echo: the main output is the
    // voices' sum, which the pairs must add up to, sample for sample.
    let dry = [
        (Param::Global(Global::BusMix), 0.0),
        (Param::Global(Global::ReturnLevel), -120.0),
        (Param::Voice(Voice::Kick, VoiceParam::Send), 0.0),
        (Param::Voice(Voice::ClosedHat, VoiceParam::Send), 0.0),
    ];
    let out = render(OUTPUT_CHANNELS, &dry);
    let pair = |v: Voice| &out[2 + 2 * v.position()..4 + 2 * v.position()];
    for v in Voice::ALL {
        let heard = pair(v).iter().flatten().any(|x| x.abs() > 1e-4);
        assert_eq!(heard, matches!(v, Voice::Kick | Voice::ClosedHat), "{v:?}");
    }
    let (kick, hat) = (pair(Voice::Kick), pair(Voice::ClosedHat));
    for c in 0..2 {
        let worst = (0..LEN)
            .map(|i| (out[c][i] - (kick[c][i] + hat[c][i])).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-5, "channel {c}: {worst}");
    }
}

/// The effects' pair: after the voices'.
fn fx(out: &[Vec<f32>]) -> &[Vec<f32>] {
    let at = 2 + 2 * Voice::ALL.len();
    &out[at..at + 2]
}

fn bits(x: &[f32]) -> Vec<u32> {
    x.iter().map(|x| x.to_bits()).collect()
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, x| m.max(x.abs()))
}

#[test]
fn the_effects_are_on_their_pair_and_the_main_is_voices_plus_effects() {
    // The bus passing the sum; the kick sends to both effects.
    let wet = [
        (Param::Global(Global::BusMix), 0.0),
        (Param::Voice(Voice::Kick, VoiceParam::Send), 0.8),
        (Param::Voice(Voice::Kick, VoiceParam::EchoSend), 0.8),
        (Param::Global(Global::EchoTime), 40.0),
        (Param::Voice(Voice::ClosedHat, VoiceParam::Send), 0.0),
    ];
    let out = render(OUTPUT_CHANNELS, &wet);
    let pair = |v: Voice| &out[2 + 2 * v.position()..4 + 2 * v.position()];
    let (kick, hat, fx) = (pair(Voice::Kick), pair(Voice::ClosedHat), fx(&out));
    assert!(peak(&fx[0]) > 1e-3, "the effects' pair is silent");
    for c in 0..2 {
        let worst = (0..LEN)
            .map(|i| (out[c][i] - (kick[c][i] + hat[c][i] + fx[c][i])).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-5, "channel {c}: {worst}");
    }
}

#[test]
fn to_main_off_takes_a_voice_out_of_the_main_output_alone() {
    let dry = [
        (Param::Global(Global::BusMix), 0.0),
        (Param::Voice(Voice::Kick, VoiceParam::Send), 0.0),
        (Param::Voice(Voice::Kick, VoiceParam::EchoSend), 0.0),
        (Param::Voice(Voice::ClosedHat, VoiceParam::Send), 0.0),
    ];
    let on = render(OUTPUT_CHANNELS, &dry);
    let mut off_setup = dry.to_vec();
    off_setup.push((Param::Voice(Voice::Kick, VoiceParam::Main), 0.0));
    let off = render(OUTPUT_CHANNELS, &off_setup);
    let kick = |o: &[Vec<f32>]| o[2 + 2 * Voice::Kick.position()].clone();
    let hat = |o: &[Vec<f32>]| o[2 + 2 * Voice::ClosedHat.position()].clone();
    // Its own output and the others' don't change.
    assert_eq!(bits(&kick(&on)), bits(&kick(&off)));
    assert_eq!(bits(&hat(&on)), bits(&hat(&off)));
    // The main output is the rest: here, the hat alone.
    let worst = (0..LEN)
        .map(|i| (off[0][i] - hat(&off)[i]).abs())
        .fold(0.0f32, f32::max);
    assert!(worst < 1e-5, "{worst}");
    assert!(peak(&kick(&off)) > 1e-2);
}

#[test]
fn to_main_off_still_feeds_the_effects() {
    let setup = [
        (Param::Voice(Voice::Kick, VoiceParam::Main), 0.0),
        (Param::Voice(Voice::Kick, VoiceParam::Send), 0.8),
        (Param::Voice(Voice::ClosedHat, VoiceParam::Main), 0.0),
    ];
    // Even on the main pair alone: its reverb is heard.
    let two = render(2, &setup);
    assert!(peak(&two[0]) > 1e-3, "the kick's reverb is missing");
    let all = render(OUTPUT_CHANNELS, &setup);
    assert!(peak(&fx(&all)[0]) > 1e-3);
}

#[test]
fn fx_to_main_off_takes_the_effects_out_of_the_main_output_alone() {
    let wet = [
        (Param::Global(Global::BusMix), 0.0),
        (Param::Voice(Voice::Kick, VoiceParam::Send), 0.8),
        (Param::Voice(Voice::ClosedHat, VoiceParam::Send), 0.0),
    ];
    let on = render(OUTPUT_CHANNELS, &wet);
    let mut off_setup = wet.to_vec();
    off_setup.push((Param::Global(Global::FxMain), 0.0));
    let off = render(OUTPUT_CHANNELS, &off_setup);
    for c in 0..2 {
        assert_eq!(bits(&fx(&on)[c]), bits(&fx(&off)[c]), "fx {c}");
    }
    for c in 0..2 {
        let kick = &off[2 + 2 * Voice::Kick.position() + c];
        let hat = &off[2 + 2 * Voice::ClosedHat.position() + c];
        let worst = (0..LEN)
            .map(|i| (off[c][i] - (kick[i] + hat[i])).abs())
            .fold(0.0f32, f32::max);
        assert!(worst < 1e-5, "channel {c}: {worst}");
    }
}

#[test]
fn every_part_out_the_main_output_is_silent() {
    let mut setup: Vec<(Param, f32)> = Voice::ALL
        .iter()
        .map(|&v| (Param::Voice(v, VoiceParam::Main), 0.0))
        .collect();
    setup.push((Param::Global(Global::FxMain), 0.0));
    setup.push((Param::Voice(Voice::Kick, VoiceParam::Send), 0.8));
    let out = render(OUTPUT_CHANNELS, &setup);
    assert_eq!(peak(&out[0]).to_bits(), 0);
    assert_eq!(peak(&out[1]).to_bits(), 0);
    assert!(peak(&fx(&out)[0]) > 1e-3);
}
