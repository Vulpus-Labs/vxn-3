//! The voice's DAC (0014): its clock tracks Tune by Clock Track, and
//! the envelope's position against the quantiser sets how the tail's
//! noise behaves; Era (0015) moves clock and bits together.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

/// The kick's body alone, a steady 50 Hz sine (no bend, a long decay),
/// degraded at `settings`.
fn kick(settings: &[(VoiceParam, f32)]) -> Vec<f32> {
    kick_at_era(0.0, settings)
}

/// [`kick`] with the Era macro at `era`.
fn kick_at_era(era: f32, settings: &[(VoiceParam, f32)]) -> Vec<f32> {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    e.set_param(Param::Global(Global::Era).index(), era);
    let p = |v| Param::Voice(Voice::Kick, v).index();
    for (q, x) in [
        (VoiceParam::NoiseLevel, -60.0),
        (VoiceParam::PcmLevel, -60.0),
        (VoiceParam::BodyBend, 0.0),
        (VoiceParam::BodyDegrade, 1.0),
        (VoiceParam::BodyBits, 13.0),
        (VoiceParam::Recon, 0.0),
    ] {
        e.set_param(p(q), x);
    }
    for &(q, x) in settings {
        e.set_param(p(q), x);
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
fn level(x: &[f32], f: f32) -> f32 {
    let n = x.len();
    let w = std::f64::consts::TAU * f64::from(f) / f64::from(SR);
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
fn at_full_track_an_octave_down_halves_the_clock() {
    // The hold's first image sits at the clock less the tone. (A halved
    // clock's second image is where the whole clock's first would be,
    // so the absent image checked is the halved clock's first, or one
    // neither would have.)
    let clock = 8_000.0;
    for (track, tune, want, not) in [
        (1.0, 0.0, clock - 50.0, clock / 2.0 - 50.0),
        (1.0, -12.0, clock / 2.0 - 25.0, 0.75 * clock - 25.0),
        (0.0, -12.0, clock - 25.0, clock / 2.0 - 25.0),
        (0.5, -12.0, clock / 2f32.sqrt() - 25.0, clock / 2.0 - 25.0),
    ] {
        let x = kick(&[
            (VoiceParam::Clock, clock),
            (VoiceParam::Track, track),
            (VoiceParam::Tune, tune),
            (VoiceParam::BodyDecay, 5_000.0),
        ]);
        let seg = &x[4_800..];
        let f0 = 50.0 * (tune / 12.0f32).exp2();
        let fund = level(seg, f0);
        let (image, other) = (db(level(seg, want) / fund), db(level(seg, not) / fund));
        println!(
            "track {track}, tune {tune:+}: image at {want:.0} Hz {image:.1} dB; at {not:.0} Hz {other:.1} dB"
        );
        assert!(image > -60.0, "{image}");
        assert!(other < image - 30.0, "{other}");
    }
}

#[test]
fn the_envelopes_position_sets_the_tails_noise() {
    // 6-bit linear quantising on a decaying sine: its error against the
    // same render unquantised, early and 60 dB down.
    let render = |bits: f32, env_at: f32| {
        kick(&[
            (VoiceParam::BodyBits, bits),
            (VoiceParam::BodyEnvAt, env_at),
            (VoiceParam::BodyDecay, 300.0),
            (VoiceParam::Clock, 48_000.0),
        ])
    };
    let clean = render(13.0, 0.0);
    let snr = |y: &[f32], from: usize| {
        let w = &clean[from..from + 2_400];
        let e: f32 = y[from..from + 2_400]
            .iter()
            .zip(w)
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        let s: f32 = w.iter().map(|v| v * v).sum();
        10.0 * (s / e.max(1e-30)).log10()
    };
    let mut late = [0.0; 2];
    for (k, (env_at, name)) in [
        (0.0, "degrade, then envelope"),
        (1.0, "envelope, then degrade"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = render(2.0, env_at);
        let (a, b) = (snr(&y, 1_200), snr(&y, 13_200));
        late[k] = b;
        println!("{name}: SNR {a:.1} dB at 25 ms, {b:.1} dB at 275 ms (−55 dB)");
    }
    assert!(late[0] > late[1] + 20.0, "{late:?}");
}

#[test]
fn era_moves_the_clock_and_the_bits_from_where_they_are_set() {
    let base = [
        (VoiceParam::Clock, 16_000.0),
        (VoiceParam::BodyBits, 8.0), // 12 bits
        (VoiceParam::BodyDecay, 5_000.0),
    ];
    let unquantised = [
        (VoiceParam::Clock, 16_000.0),
        (VoiceParam::BodyBits, 13.0),
        (VoiceParam::BodyDecay, 5_000.0),
    ];
    for (era, clock) in [(0.0, 16_000.0), (0.5, 8_000.0), (1.0, 4_000.0)] {
        let x = kick_at_era(era, &base);
        let seg = &x[4_800..];
        let fund = level(seg, 50.0);
        let image = db(level(seg, clock - 50.0) / fund);
        // The quantising noise: against the same Era unquantised.
        let clean = kick_at_era(era, &unquantised);
        let e: f32 = x[4_800..]
            .iter()
            .zip(&clean[4_800..])
            .map(|(a, b)| (a - b) * (a - b))
            .sum();
        let s: f32 = clean[4_800..].iter().map(|v| v * v).sum();
        let snr = 10.0 * (s / e).log10();
        println!("era {era}: image at {clock:.0} Hz less the tone {image:.1} dB; SNR {snr:.1} dB");
        assert!(image > -60.0, "{era}: {image}");
        let bits = 12.0 - 6.0 * era;
        // About 6 dB a bit.
        assert!((snr - 6.02 * bits).abs() < 8.0, "{era}: {snr}");
    }
}
