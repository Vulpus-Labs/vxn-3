//! The kick and toms played at a note's pitch (ADR 0004, 0052): a note
//! on a voice's Pitch Channel lands its body on the note on every kit,
//! within ±24 semitones of its own pitch; the channel plays nothing from
//! the note map; pitched hits are mono and glide; the DAC's clock
//! follows the note at Pitch: Clock.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::{Drums, SlotState};
use vxn3_params::def::YEARS;
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

/// The kick's and low tom's Pitch Channels here, 0-based: 2 and 3 as
/// the player sets them (every voice's is Off by default, 0070).
const KICK_CHANNEL: u8 = 1;
const LOW_TOM_CHANNEL: u8 = 2;

fn set(e: &mut Drums, v: Voice, p: VoiceParam, x: f32) {
    e.set(Param::Voice(v, p), x);
}

/// A loaded engine with the kick on channel 2 and the low tom on 3.
fn drums(sample_rate: f32) -> Drums {
    let mut e = Drums::loaded(sample_rate);
    set(
        &mut e,
        Voice::Kick,
        VoiceParam::PitchChannel,
        f32::from(KICK_CHANNEL + 1),
    );
    set(
        &mut e,
        Voice::LowTom,
        VoiceParam::PitchChannel,
        f32::from(LOW_TOM_CHANNEL + 1),
    );
    e
}

/// An engine with `voice`'s body alone at the voice's `kit`: dry, past
/// the DAC, no pitch envelope, one resonator, a long decay; Tune and
/// Body Tune well off 0, which a pitched hit must ignore.
fn body_only(voice: Voice, kit: f32) -> Drums {
    let mut e = drums(SR);
    e.set(Param::Global(Global::BusMix), 0.0);
    set(&mut e, voice, VoiceParam::Kit, kit);
    for (p, x) in [
        (VoiceParam::BodyDegrade, 0.0),
        (VoiceParam::NoiseLevel, -60.0),
        (VoiceParam::PcmLevel, -60.0),
        (VoiceParam::Send, 0.0),
        (VoiceParam::BodyBend, 0.0),
        (VoiceParam::BodyDetune, 1.0),
        (VoiceParam::BodyDecay, 5_000.0),
        (VoiceParam::Drive, 0.0),
        (VoiceParam::Tune, 5.0),
        (VoiceParam::BodyTune, -3.0),
    ] {
        set(&mut e, voice, p, x);
    }
    e
}

fn on(channel: u8, key: u8) -> NoteEvent {
    NoteEvent::On {
        channel,
        key,
        velocity: 1.0,
    }
}

/// The next `samples` of the left channel, in hosts' blocks of 256.
fn render(e: &mut Drums, samples: usize) -> Vec<f32> {
    let (mut l, mut r) = (vec![0.0f32; samples], vec![0.0f32; samples]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.process(&mut [a, b]);
    }
    l
}

/// The frequency over `x[from..to]`, from its rising zero crossings.
fn frequency(x: &[f32], from: usize, to: usize) -> f32 {
    let ups: Vec<f32> = (from + 1..to)
        .filter(|&i| x[i - 1] < 0.0 && x[i] >= 0.0)
        .map(|i| (i - 1) as f32 + x[i - 1] / (x[i - 1] - x[i]))
        .collect();
    assert!(ups.len() >= 2, "too few crossings in {from}..{to}");
    (ups.len() - 1) as f32 * SR / (ups[ups.len() - 1] - ups[0])
}

fn note_hz(key: u8) -> f32 {
    440.0 * ((f32::from(key) - 69.0) / 12.0).exp2()
}

fn cents(f: f32, want: f32) -> f32 {
    1200.0 * (f / want).log2()
}

#[test]
fn the_body_lands_on_the_note_on_every_kit() {
    // The kick at E1, the low tom at A1, whatever the kit tunes them to.
    for (voice, channel, key) in [
        (Voice::Kick, KICK_CHANNEL, 28),
        (Voice::LowTom, LOW_TOM_CHANNEL, 33),
    ] {
        for (kit, year) in YEARS.iter().enumerate() {
            let mut e = body_only(voice, kit as f32);
            e.note(on(channel, key));
            let x = render(&mut e, 48_000);
            let f = frequency(&x, 4_800, 43_200);
            let c = cents(f, note_hz(key));
            println!("{voice:?} at {year}: {f:.3} Hz, {c:+.2} cents");
            assert!(c.abs() < 1.0, "{voice:?} {year}: {c}");
        }
    }
}

#[test]
fn a_note_beyond_two_octaves_plays_at_the_nearest_end() {
    // The kick's own pitch is 50 Hz: its notes reach 12.5 to 200 Hz.
    for (key, want) in [(127, 200.0), (0, 12.5)] {
        let mut e = body_only(Voice::Kick, 2.0);
        e.note(on(KICK_CHANNEL, key));
        let x = render(&mut e, 96_000);
        let f = frequency(&x, 4_800, 91_200);
        println!("key {key}: {f:.3} Hz");
        assert!(cents(f, want).abs() < 1.0, "{key}: {f}");
    }
}

#[test]
fn a_pitched_channel_plays_only_its_voices() {
    let mut e = drums(SR);
    let sounding = |e: &Drums, v| {
        e.slots(v)
            .iter()
            .filter(|s| s.state == SlotState::Sounding)
            .count()
    };
    // The snare's note on the kick's channel plays the kick, not the
    // snare.
    e.note(on(KICK_CHANNEL, 38));
    assert_eq!(sounding(&e, Voice::Kick), 1);
    assert_eq!(sounding(&e, Voice::Snare), 0);
    // Channel 10 plays the note map.
    e.note(on(9, 38));
    assert_eq!(sounding(&e, Voice::Snare), 1);
    // With the kick's channel Off, that channel plays the map again.
    set(&mut e, Voice::Kick, VoiceParam::PitchChannel, 0.0);
    e.note(on(KICK_CHANNEL, 38));
    assert_eq!(sounding(&e, Voice::Snare), 2);
}

#[test]
fn pitched_hits_are_mono_and_note_hits_overlap() {
    let mut e = drums(SR);
    let states = |e: &Drums| e.slots(Voice::Kick).map(|s| s.state);
    e.note(on(KICK_CHANNEL, 33));
    render(&mut e, 480);
    e.note(on(KICK_CHANNEL, 36));
    let s = states(&e);
    assert_eq!(s.iter().filter(|&&s| s == SlotState::Sounding).count(), 1);
    assert_eq!(s.iter().filter(|&&s| s == SlotState::Fading).count(), 1);
    // Faded within the choke's 3 ms.
    render(&mut e, 256);
    let s = states(&e);
    assert_eq!(s.iter().filter(|&&s| s != SlotState::Idle).count(), 1);
    // Two hits from the note map still ring together.
    e.note(on(9, 36));
    e.note(on(9, 36));
    let s = states(&e);
    assert_eq!(s.iter().filter(|&&s| s == SlotState::Sounding).count(), 2);
}

#[test]
fn glide_slides_from_the_sounding_note() {
    // A1 then A2, an octave up, over 200 ms.
    let mut e = body_only(Voice::Kick, 2.0);
    set(&mut e, Voice::Kick, VoiceParam::Glide, 200.0);
    e.note(on(KICK_CHANNEL, 33));
    render(&mut e, 4_800);
    e.note(on(KICK_CHANNEL, 45));
    let x = render(&mut e, 24_000);
    let (from, to) = (note_hz(33), note_hz(45));
    // 25–75 ms in: from an eighth to three eighths of the way, about 3
    // semitones up on average.
    let early = frequency(&x, 1_200, 3_600);
    let mid = cents(early, from) / 100.0;
    println!("glide: {early:.1} Hz ({mid:.2} st up) 25–75 ms in");
    assert!((2.0..4.0).contains(&mid), "{mid}");
    // Past 200 ms: there.
    let late = frequency(&x, 12_000, 24_000);
    println!("glide: {late:.2} Hz after it");
    assert!(cents(late, to).abs() < 1.0, "{late}");

    // At Glide 0, or from rest, it starts on its note.
    for glide in [0.0, 200.0] {
        let mut e = body_only(Voice::Kick, 2.0);
        set(&mut e, Voice::Kick, VoiceParam::Glide, glide);
        if glide == 0.0 {
            e.note(on(KICK_CHANNEL, 33));
            render(&mut e, 4_800);
        }
        e.note(on(KICK_CHANNEL, 45));
        let x = render(&mut e, 4_800);
        let f = frequency(&x, 480, 2_880);
        println!("glide {glide} ms: {f:.2} Hz from the start");
        assert!(cents(f, to).abs() < 2.0, "{glide}: {f}");
    }
}

#[test]
fn glide_ignores_a_sounding_note_hit() {
    // A hit from the note map isn't a pitched note to slide from.
    let mut e = body_only(Voice::Kick, 2.0);
    set(&mut e, Voice::Kick, VoiceParam::Glide, 200.0);
    e.note(on(9, 36));
    render(&mut e, 4_800);
    e.note(on(KICK_CHANNEL, 45));
    let x = render(&mut e, 4_800);
    let f = frequency(&x, 480, 2_880);
    assert!(cents(f, note_hz(45)).abs() < 2.0, "{f}");
}

/// The amplitude at `f` Hz over `x` (Goertzel, Hann window).
fn level(x: &[f32], f: f32, sr: f32) -> f32 {
    let n = x.len();
    let w = std::f64::consts::TAU * f64::from(f) / f64::from(sr);
    let c = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0f64, 0.0f64);
    for (i, &v) in x.iter().enumerate() {
        let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
        let s0 = f64::from(v) * hann + c * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    ((s1 * s1 + s2 * s2 - c * s1 * s2).sqrt() * 4.0 / n as f64) as f32
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-12).log10()
}

#[test]
fn at_pitch_clock_the_clock_follows_the_note() {
    // G0 (24.5 Hz), 12.35 semitones under the kick's own 50 Hz: at Pitch
    // Clock the 25 kHz clock runs at 12.25 kHz and its first image sits
    // there less the tone; at Resample it stays at 25 kHz. At 96 kHz, so
    // both are in band.
    const SR96: f32 = 96_000.0;
    let key = 19;
    let f0 = note_hz(key);
    let low = 25_000.0 * (f0 / 50.0);
    for (pitch, want, not) in [
        (0.0, low - f0, 25_000.0 - f0),
        (1.0, 25_000.0 - f0, low - f0),
    ] {
        let mut e = drums(SR96);
        e.set(Param::Global(Global::BusMix), 0.0);
        for (p, x) in [
            (VoiceParam::NoiseLevel, -60.0),
            (VoiceParam::PcmLevel, -60.0),
            (VoiceParam::BodyBend, 0.0),
            (VoiceParam::BodyDegrade, 1.0),
            (VoiceParam::BodyDecay, 5_000.0),
            (VoiceParam::DacClock, 0.0),
            (VoiceParam::DacBits, 0.0),
            (VoiceParam::DacLaw, 0.0),
            (VoiceParam::DacRecon, 0.0),
            (VoiceParam::Pitch, pitch),
        ] {
            set(&mut e, Voice::Kick, p, x);
        }
        e.note(on(KICK_CHANNEL, key));
        let n = 96_000;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
            e.process(&mut [a, b]);
        }
        let seg = &l[19_200..];
        let fund = level(seg, f0, SR96);
        let (image, other) = (
            db(level(seg, want, SR96) / fund),
            db(level(seg, not, SR96) / fund),
        );
        println!(
            "pitch {pitch}: image at {want:.0} Hz {image:.1} dB; at {not:.0} Hz {other:.1} dB"
        );
        assert!(image > -70.0, "{image}");
        assert!(other < image - 30.0, "{other}");
    }
}

#[test]
fn a_pitched_toms_second_resonance_dies_first() {
    // The low tom at 1984, Body Detune 2.5 (far enough from the note for
    // the analysis to part them), a 400 ms decay: its second
    // resonance against its fundamental, 20–100 ms in and 100–180 ms in.
    // On a note-map hit they fall together; on a pitched hit the second
    // falls 4× as fast, about 36 dB more over those 80 ms.
    let fall = |pitched: bool| {
        let mut e = drums(SR);
        e.set(Param::Global(Global::BusMix), 0.0);
        for (p, x) in [
            (VoiceParam::BodyDegrade, 0.0),
            (VoiceParam::NoiseLevel, -60.0),
            (VoiceParam::PcmLevel, -60.0),
            (VoiceParam::Send, 0.0),
            (VoiceParam::BodyBend, 0.0),
            (VoiceParam::BodyDetune, 2.5),
            (VoiceParam::BodyDecay, 400.0),
        ] {
            set(&mut e, Voice::LowTom, p, x);
        }
        let f0 = if pitched {
            e.note(on(LOW_TOM_CHANNEL, 45));
            note_hz(45)
        } else {
            e.note(on(9, 41));
            90.0
        };
        let x = render(&mut e, 9_600);
        let ratio = |from: usize| {
            let seg = &x[from..from + 3_840];
            db(level(seg, 2.5 * f0, SR) / level(seg, f0, SR))
        };
        let (early, late) = (ratio(960), ratio(4_800));
        println!("pitched {pitched}: second against first {early:.1} dB, then {late:.1} dB");
        early - late
    };
    let (note_map, pitched) = (fall(false), fall(true));
    assert!(note_map.abs() < 3.0, "{note_map}");
    assert!((pitched - 36.0).abs() < 6.0, "{pitched}");
}
