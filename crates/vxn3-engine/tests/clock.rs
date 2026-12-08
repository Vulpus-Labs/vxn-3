//! The voice's DAC (0014, 0033): its clock follows Tune at Pitch Clock
//! and stays at Resample; the envelope's position against the
//! quantiser sets how the tail's noise behaves; Bits' depths sit about
//! 6 dB a bit apart.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param, Voice, VoiceParam};

/// Clock positions.
const CLOCK_25K: f32 = 0.0;
const CLOCK_40K: f32 = 4.0;
/// Bits positions.
const BITS_12: f32 = 0.0;
const BITS_8: f32 = 1.0;
const BITS_6: f32 = 2.0;
const BITS_4: f32 = 3.0;

/// The kick's body alone at `sr`, a steady 50 Hz sine (no bend, a long
/// decay), degraded at `settings`, linear, with no reconstruction, the
/// machine's DAC otherwise at `globals`.
fn kick(sr: f32, globals: &[(Global, f32)], settings: &[(VoiceParam, f32)]) -> Vec<f32> {
    let mut e = Drums::loaded(sr);
    let g = |q| Param::Global(q);
    e.set(g(Global::BusMix), 0.0);
    for &(q, x) in globals {
        e.set(g(q), x);
    }
    let p = |v| Param::Voice(Voice::Kick, v);
    for (q, x) in [
        (VoiceParam::NoiseLevel, -60.0),
        (VoiceParam::PcmLevel, -60.0),
        (VoiceParam::BodyBend, 0.0),
        (VoiceParam::BodyDegrade, 1.0),
        (VoiceParam::DacBits, BITS_12),
        (VoiceParam::DacLaw, 0.0),
        (VoiceParam::DacRecon, 0.0),
    ] {
        e.set(p(q), x);
    }
    for &(q, x) in settings {
        e.set(p(q), x);
    }
    e.note(NoteEvent::On {
        channel: 9,
        key: 36,
        velocity: 1.0,
    });
    let n = 48_000;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.process(&mut [a, b]);
    }
    l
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
fn at_pitch_clock_an_octave_down_halves_the_clock() {
    // The hold's first image sits at the clock less the tone; at 96 kHz,
    // so the 25 kHz clock's is in band. (A halved clock's second image
    // is where the whole clock's first would be, so the absent image
    // checked is one neither would have, or the other's first.)
    const SR: f32 = 96_000.0;
    let clock = 25_000.0;
    for (pitch, tune, want, not) in [
        (0.0, 0.0, clock - 50.0, clock / 2.0 - 50.0),
        (0.0, -12.0, clock / 2.0 - 25.0, 0.75 * clock - 25.0),
        (1.0, -12.0, clock - 25.0, clock / 2.0 - 25.0),
    ] {
        let x = kick(
            SR,
            &[],
            &[
                (VoiceParam::DacClock, CLOCK_25K),
                (VoiceParam::Pitch, pitch),
                (VoiceParam::Tune, tune),
                (VoiceParam::BodyDecay, 5_000.0),
            ],
        );
        let seg = &x[9_600..];
        let f0 = 50.0 * (tune / 12.0f32).exp2();
        let fund = level(seg, f0, SR);
        let (image, other) = (
            db(level(seg, want, SR) / fund),
            db(level(seg, not, SR) / fund),
        );
        println!(
            "pitch {pitch}, tune {tune:+}: image at {want:.0} Hz {image:.1} dB; at {not:.0} Hz {other:.1} dB"
        );
        assert!(image > -70.0, "{image}");
        assert!(other < image - 30.0, "{other}");
    }
}

/// The signal-to-error ratio of `y` against `clean`, in dB, over 50 ms
/// from `from`.
fn snr(y: &[f32], clean: &[f32], from: usize) -> f32 {
    let w = &clean[from..from + 2_400];
    let e: f32 = y[from..from + 2_400]
        .iter()
        .zip(w)
        .map(|(a, b)| (a - b) * (a - b))
        .sum();
    let s: f32 = w.iter().map(|v| v * v).sum();
    10.0 * (s / e.max(1e-30)).log10()
}

#[test]
fn the_envelopes_position_sets_the_tails_noise() {
    // 4-bit linear quantising on a decaying sine: its error against the
    // same render at 12 bits (48 dB finer), early and 55 dB down.
    const SR: f32 = 48_000.0;
    let render = |bits: f32, env_at: f32| {
        kick(
            SR,
            &[],
            &[
                (VoiceParam::DacBits, bits),
                (VoiceParam::BodyDecay, 300.0),
                (VoiceParam::DacClock, CLOCK_40K),
                (VoiceParam::DacEnvelope, env_at),
            ],
        )
    };
    let clean = render(BITS_12, 0.0);
    let mut late = [0.0; 2];
    for (k, (env_at, name)) in [
        (0.0, "degrade, then envelope"),
        (1.0, "envelope, then degrade"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = render(BITS_4, env_at);
        let (a, b) = (snr(&y, &clean, 1_200), snr(&y, &clean, 13_200));
        late[k] = b;
        println!("{name}: SNR {a:.1} dB at 25 ms, {b:.1} dB at 275 ms (−55 dB)");
    }
    assert!(late[0] > late[1] + 15.0, "{late:?}");
}

#[test]
fn the_bit_depths_sit_about_6_db_a_bit_apart() {
    // A steady sine at each depth against 12 bits' render: about 6 dB a
    // bit.
    const SR: f32 = 48_000.0;
    let render = |bits: f32| {
        kick(
            SR,
            &[],
            &[
                (VoiceParam::DacBits, bits),
                (VoiceParam::BodyDecay, 5_000.0),
                (VoiceParam::DacClock, CLOCK_40K),
            ],
        )
    };
    let clean = render(BITS_12);
    let (eight, six, four) = (
        snr(&render(BITS_8), &clean, 4_800),
        snr(&render(BITS_6), &clean, 4_800),
        snr(&render(BITS_4), &clean, 4_800),
    );
    println!("SNR: 8 bits {eight:.1} dB, 6 bits {six:.1} dB, 4 bits {four:.1} dB");
    assert!((eight - 6.02 * 8.0).abs() < 8.0, "{eight}");
    assert!((six - 6.02 * 6.0).abs() < 8.0, "{six}");
    assert!((four - 6.02 * 4.0).abs() < 8.0, "{four}");
    assert!((eight - four - 24.0).abs() < 4.0, "{eight} {four}");
    assert!((eight - six - 12.0).abs() < 3.0, "{eight} {six}");
    assert!((six - four - 12.0).abs() < 3.0, "{six} {four}");
}

/// The snare's PCM layer alone at 48 kHz, its DAC at the SP-12's clock,
/// 12 bits, at `pitch` (0 Clock, 1 Resample) and Tune `tune`, through
/// the DAC or past it as `through` says.
fn snare_pcm(pitch: f32, tune: f32, through: bool) -> Vec<f32> {
    let mut e = Drums::loaded(48_000.0);
    e.set(Param::Global(Global::BusMix), 0.0);
    let p = |v| Param::Voice(Voice::Snare, v);
    for (q, x) in [
        (VoiceParam::BodyLevel, -120.0),
        (VoiceParam::NoiseLevel, -120.0),
        (VoiceParam::PcmLevel, 0.0),
        (VoiceParam::PcmDegrade, if through { 1.0 } else { 0.0 }),
        (VoiceParam::DacClock, 1.0),
        (VoiceParam::DacBits, BITS_12),
        (VoiceParam::Pitch, pitch),
        (VoiceParam::Tune, tune),
    ] {
        e.set(p(q), x);
    }
    e.hit(Voice::Snare, 1.0);
    let n = 12_000;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        e.process(&mut [a, b]);
    }
    l
}

#[test]
fn at_resample_tune_0_the_sampler_plays_the_hit_as_the_clock_does() {
    // The sampler reads every stored sample once; Pitch: Clock reads the
    // ROM continuously and the hold samples it at the same clock. They
    // differ by where in a tick the read falls: a sliver of a sample.
    let (clock, sampler) = (snare_pcm(0.0, 0.0, true), snare_pcm(1.0, 0.0, true));
    let ratio = snr(&sampler, &clock, 200);
    println!("Resample against Clock at Tune 0: {ratio:.1} dB");
    assert!(ratio > 15.0, "{ratio}");
}

#[test]
fn pitched_the_sampler_aliases_and_past_the_dac_there_is_none() {
    // At +7 the sampler drops stored samples: against Pitch: Clock (the
    // clock risen with the pitch, nothing folded) its error is 20 dB
    // more than at Tune 0 (measured: 9.4 dB against 29.4, 0034). Past
    // the DAC, Pitch changes nothing, bit for bit.
    let ratio = snr(&snare_pcm(1.0, 7.0, true), &snare_pcm(0.0, 7.0, true), 200);
    println!("Resample against Clock at +7: {ratio:.1} dB");
    assert!(ratio < 15.0, "{ratio}");
    let (a, b) = (snare_pcm(1.0, 7.0, false), snare_pcm(0.0, 7.0, false));
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn a_fixed_reconstruction_lets_a_pitched_down_hits_images_through() {
    // At Pitch: Clock an octave down the 25 kHz clock runs at 12.5 kHz,
    // its first image of the 25 Hz tone at 12 475 Hz. A tracking 4-pole
    // filter, cut at 0.45 of the running clock (5.6 kHz), takes it out;
    // a fixed one, left at the base clock's (11.25 kHz), lets it by:
    // the pitched-down hit's ringing top (0034, 0036). Measured: −83 dB
    // against the tone tracking, −59 fixed (unfiltered, about −54).
    const SR: f32 = 96_000.0;
    let image = |fixed: f32| {
        let x = kick(
            SR,
            &[],
            &[
                (VoiceParam::DacClock, CLOCK_25K),
                (VoiceParam::Tune, -12.0),
                (VoiceParam::BodyDecay, 5_000.0),
                (VoiceParam::DacRecon, 2.0),
                (VoiceParam::DacReconFixed, fixed),
            ],
        );
        let seg = &x[9_600..];
        db(level(seg, 12_475.0, SR) / level(seg, 25.0, SR))
    };
    let (tracking, fixed) = (image(0.0), image(1.0));
    println!("image an octave down: tracking {tracking:.1} dB, fixed {fixed:.1} dB");
    assert!(fixed > tracking + 20.0, "{fixed} against {tracking}");
}
