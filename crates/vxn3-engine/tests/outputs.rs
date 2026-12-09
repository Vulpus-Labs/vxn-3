//! Multi-out (ADR 0001 §7): handed a pair per voice beside the main
//! pair, the engine puts each voice on its own, lined up with the main
//! output, and the main output doesn't change.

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
