//! A kit's CPU (0011): every voice sounding through its whole chain and
//! sending to the reverb, held open at its densest (0017), at 48 kHz. Run in release: `cargo test --release -p vxn3-engine --test
//! cost -- --ignored --nocapture`.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)] // measuring code

use silkscreen_bridge::{Engine, NoteEvent};
use vxn3_engine::Drums;
use vxn3_params::{Global, Param, Voice, VoiceParam};

const SR: f32 = 48_000.0;

#[test]
#[ignore = "a measurement: run in release"]
fn a_kit_playing() {
    let all = measure(&[], 0.0);
    println!(
        "14 voices, every layer degraded, chain on: {:.0} ns a sample, {:.1} % of one core at 48 kHz",
        all,
        all * 1e-9 * f64::from(SR) * 100.0
    );
    for (label, off) in [
        (
            "chain off",
            &[
                (VoiceParam::Drive, 0.0),
                (VoiceParam::Tilt, 0.0),
                (VoiceParam::Transient, 0.0),
            ][..],
        ),
        ("PCM off", &[(VoiceParam::PcmLevel, -60.0)][..]),
        ("noise off", &[(VoiceParam::NoiseLevel, -60.0)][..]),
        (
            "degradation off",
            &[
                (VoiceParam::BodyDegrade, 0.0),
                (VoiceParam::NoiseDegrade, 0.0),
                (VoiceParam::PcmDegrade, 0.0),
            ][..],
        ),
        ("Variation 0", &[(VoiceParam::Variation, 0.0)][..]),
        (
            "sends off (the reverb idle)",
            &[(VoiceParam::Send, 0.0)][..],
        ),
    ] {
        let t = measure(off, 0.0);
        println!("  {label}: {t:.0} ns ({:+.0})", t - all);
    }
    let t = measure(&[], 1.0);
    println!("  the plate: {t:.0} ns ({:+.0})", t - all);
    let t = measure_bus_off();
    println!("  bus mix 0: {t:.0} ns ({:+.0})", t - all);
    APART.with(|a| a.set(true));
    let t = measure(&[], 0.0);
    APART.with(|a| a.set(false));
    println!(
        "  every voice on its own output too: {t:.0} ns ({:+.0})",
        t - all
    );
}

/// The worst case at Bus Mix 0 (the bus a delay, its clipper and glue
/// still running).
fn measure_bus_off() -> f64 {
    BUS_MIX.with(|m| m.set(0.0));
    let t = measure(&[], 0.0);
    BUS_MIX.with(|m| m.set(1.0));
    t
}

thread_local! {
    static BUS_MIX: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) };
    /// Whether the host hands a pair per voice (multi-out).
    static APART: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// ns a sample for the kit, with `changes` over the worst case.
fn measure(changes: &[(VoiceParam, f32)], mode: f32) -> f64 {
    let mut e = Drums::loaded(SR);
    // The reverb always open, at its densest.
    for (g, x) in [
        (Global::GateHold, 2_000.0),
        (Global::ReverbDensity, 1.0),
        (Global::ReverbMode, mode),
        (Global::BusMix, BUS_MIX.with(std::cell::Cell::get)),
        (Global::ClipDrive, 12.0),
    ] {
        e.set(Param::Global(g), x);
    }
    for v in Voice::ALL {
        let p = |q| Param::Voice(v, q);
        // The worst case: every layer on and degraded, the chain busy.
        for (q, x) in [
            (VoiceParam::BodyDegrade, 1.0),
            (VoiceParam::DacRecon, 3.0),
            (VoiceParam::NoiseDegrade, 1.0),
            (VoiceParam::PcmDegrade, 1.0),
            (VoiceParam::NoiseLevel, -12.0),
            (VoiceParam::PcmLevel, -12.0),
            (VoiceParam::PcmDecay, 5_000.0),
            (VoiceParam::Drive, 0.5),
            (VoiceParam::Tilt, 3.0),
            (VoiceParam::Transient, 0.5),
            (VoiceParam::BodyDecay, 5_000.0),
            (VoiceParam::NoiseDecay, 5_000.0),
            (VoiceParam::Variation, 50.0),
            (VoiceParam::Send, 0.3),
        ] {
            e.set(p(q), x);
        }
        for &(q, x) in changes {
            e.set(p(q), x);
        }
    }
    let notes: Vec<u8> = Voice::ALL
        .iter()
        .map(|&v| e.value(Param::Voice(v, VoiceParam::Note)) as u8)
        .collect();
    let block = 256;
    let channels = if APART.with(std::cell::Cell::get) {
        vxn3_engine::OUTPUT_CHANNELS
    } else {
        2
    };
    let mut outs = vec![vec![0.0f32; block]; channels];
    let seconds = 4.0;
    let blocks = (seconds * SR) as usize / block;
    let t = std::time::Instant::now();
    for b in 0..blocks {
        // Each voice struck twice a second, so two slots ring.
        if b % 94 == 0 {
            for &key in &notes {
                e.note(NoteEvent::On {
                    channel: 9,
                    key,
                    velocity: 0.9,
                });
            }
        }
        let mut chans: Vec<&mut [f32]> = outs.iter_mut().map(Vec::as_mut_slice).collect();
        e.process(&mut chans);
    }
    t.elapsed().as_secs_f64() / (blocks * block) as f64 * 1e9
}
