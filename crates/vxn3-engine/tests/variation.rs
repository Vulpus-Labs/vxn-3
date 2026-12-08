//! Variation (0030): at 0 every hit is bit-identical, a ROM kit's too
//! (the PCM layer's round-robin is Variation's, 0045); above, hits
//! differ, and a render from transport start is the same every time.

use silkscreen_bridge::{Engine, NoteEvent, Transport};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;
/// Hits this far apart have ended, their DAC flushed.
const GAP: usize = 9_600;

/// The voices' notes, in `Voice::ALL`'s order.
const NOTES: [u8; 14] = [36, 38, 37, 39, 41, 45, 48, 42, 46, 49, 51, 56, 75, 54];

/// An engine with every voice's layers short, so hits `GAP` apart end,
/// at Variation `amount`, dry (the reverb's gate outlasts `GAP`).
fn engine(amount: f32) -> Drums {
    let mut e = Drums::loaded(SR);
    e.set(Param::Global(Global::BusMix), 0.0);
    e.set(Param::Global(Global::ReturnLevel), -60.0);
    for v in Voice::ALL {
        let mut set = |p, x| e.set(Param::Voice(v, p), x);
        set(VoiceParam::BodyDecay, 40.0);
        set(VoiceParam::NoiseDecay, 40.0);
        set(VoiceParam::PcmDecay, 40.0);
        set(VoiceParam::Variation, amount);
        // Every layer through the DAC, so its clock is in play.
        set(VoiceParam::BodyDegrade, 1.0);
        set(VoiceParam::NoiseDegrade, 1.0);
        set(VoiceParam::PcmDegrade, 1.0);
        set(VoiceParam::DacClock, 0.0);
    }
    e
}

/// `hits` hits of the voice on `key`, `GAP` apart: each hit's window.
fn hits(e: &mut Drums, key: u8, hits: usize) -> Vec<Vec<f32>> {
    (0..hits)
        .map(|_| {
            e.note(NoteEvent::On {
                channel: 9,
                key,
                velocity: 0.8,
            });
            let (mut l, mut r) = (vec![0.0f32; GAP], vec![0.0f32; GAP]);
            for (a, b) in l.chunks_mut(128).zip(r.chunks_mut(128)) {
                e.process(&mut [a, b]);
            }
            l
        })
        .collect()
}

fn bits(x: &[f32]) -> Vec<u32> {
    x.iter().map(|s| s.to_bits()).collect()
}

#[test]
fn at_zero_every_hit_is_bit_identical() {
    for (v, key) in Voice::ALL.into_iter().zip(NOTES) {
        let mut e = engine(0.0);
        let h = hits(&mut e, key, 16);
        if !matches!(v, Voice::Clap | Voice::Tambourine) {
            assert!(h[0].iter().any(|s| *s != 0.0), "{v:?} silent");
        }
        for (i, hit) in h.iter().enumerate().skip(1) {
            assert_eq!(bits(hit), bits(&h[0]), "{v:?}: hit {i}");
        }
    }
}

#[test]
fn at_zero_a_rom_kit_plays_one_variant() {
    // The snare's PCM layer alone at 1987, a ROM kit: identical hits at
    // Variation 0, and round-robin above.
    let pcm = |amount: f32| {
        let mut e = engine(amount);
        for (p, x) in [
            (VoiceParam::Kit, 3.0),
            (VoiceParam::BodyLevel, -60.0),
            (VoiceParam::NoiseLevel, -60.0),
            (VoiceParam::PcmLevel, 0.0),
            (VoiceParam::PcmDecay, 40.0),
        ] {
            e.set(Param::Voice(Voice::Snare, p), x);
        }
        hits(&mut e, 38, 4)
    };
    let still = pcm(0.0);
    for i in 1..4 {
        assert_eq!(bits(&still[i]), bits(&still[0]), "hit {i}");
    }
    let varied = pcm(100.0);
    for i in 1..4 {
        assert_ne!(bits(&varied[i]), bits(&varied[i - 1]), "hit {i}");
    }
}

#[test]
fn above_zero_hits_differ() {
    // Voices with a sounding body today (the clap and tambourine have
    // none until their noise and PCM layers).
    for (v, key) in Voice::ALL.into_iter().zip(NOTES) {
        if matches!(v, Voice::Clap | Voice::Tambourine) {
            continue;
        }
        let mut e = engine(100.0);
        let h = hits(&mut e, key, 4);
        assert!(
            h.iter().any(|x| x.iter().any(|s| *s != 0.0)),
            "{v:?} silent"
        );
        for (i, hit) in h.iter().enumerate().skip(1) {
            assert_ne!(bits(hit), bits(&h[0]), "{v:?}: hit {i} repeats the first");
        }
    }
}

#[test]
fn a_render_from_transport_start_is_the_same_every_time() {
    let start = |e: &mut Drums| {
        e.transport(&Transport {
            playing: false,
            ..Transport::default()
        });
        e.transport(&Transport {
            playing: true,
            ..Transport::default()
        });
    };
    let take = |e: &mut Drums| -> Vec<Vec<u32>> {
        NOTES
            .iter()
            .flat_map(|&key| hits(e, key, 3))
            .map(|x| bits(&x))
            .collect()
    };
    // One engine fresh; the other has played before the transport
    // starts, drawing from its PRNGs and running its banks on.
    let mut fresh = engine(100.0);
    start(&mut fresh);
    let a = take(&mut fresh);
    let mut used = engine(100.0);
    for &key in &NOTES {
        hits(&mut used, key, 2);
    }
    start(&mut used);
    let b = take(&mut used);
    assert_eq!(a, b);
}
