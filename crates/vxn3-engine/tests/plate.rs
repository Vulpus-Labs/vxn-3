//! The plate mode (ADR 0001 §6, ticket 0018): gated as the non-linear
//! program is, and Reverb Mode switched without a click.

#![allow(clippy::cast_precision_loss)]

use silkscreen_bridge::Engine;
use vxn3_engine::{Drums, LATENCY, VOICES_LATENCY};
use vxn3_params::{Global, Param, Voice};

const SR: f32 = 48_000.0;
const PLATE: f32 = 1.0;
const NON_LINEAR: f32 = 0.0;

fn global(e: &mut Drums, g: Global, value: f32) {
    e.set_param(Param::Global(g).index(), value);
}

/// The default snare in `mode`, its return on or off, one sample at a
/// time: the left channel and the gate. `switches`: at each sample,
/// Reverb Mode to that; with any, the return clean (Degrade off,
/// filters open), so its low-pass doesn't hide a click from the switch,
/// which comes before it.
fn snare(
    mode: f32,
    on: bool,
    hold: f32,
    switches: &[(usize, f32)],
    len: usize,
) -> (Vec<f32>, Vec<f32>) {
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    global(&mut e, Global::ReverbMode, mode);
    global(&mut e, Global::GateHold, hold);
    if !switches.is_empty() {
        global(&mut e, Global::ReturnDegrade, 0.0);
        global(&mut e, Global::ReturnHp, 20.0);
        global(&mut e, Global::ReturnLp, 20_000.0);
    }
    if !on {
        global(&mut e, Global::ReturnLevel, -60.0);
    }
    e.hit(Voice::Snare, 1.0);
    let (mut out, mut gates) = (Vec::with_capacity(len), Vec::with_capacity(len));
    for i in 0..len {
        for &(at, to) in switches {
            if at == i {
                global(&mut e, Global::ReverbMode, to);
            }
        }
        let (mut l, mut r) = ([0.0], [0.0]);
        e.process(&mut [&mut l, &mut r]);
        out.push(l[0]);
        gates.push(e.gate());
    }
    (out, gates)
}

/// The return alone: wet against dry.
fn wet(mode: f32, hold: f32, switches: &[(usize, f32)], len: usize) -> (Vec<f32>, Vec<f32>) {
    let (on, gates) = snare(mode, true, hold, switches, len);
    let (off, _) = snare(mode, false, hold, switches, len);
    (on.iter().zip(&off).map(|(a, b)| a - b).collect(), gates)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

#[test]
fn the_gate_shapes_the_plate_as_the_non_linear_program() {
    let len = 24_000;
    let mut halves = vec![];
    for mode in [NON_LINEAR, PLATE] {
        let (w, gates) = wet(mode, 250.0, &[], len);
        let start = gates.iter().position(|&g| g > 0.0).unwrap();
        let closed = start + gates[start..].iter().position(|&g| g == 0.0).unwrap();
        // Nothing before the gate opens or after it closes, heard the
        // bus's latency later.
        let bus = (LATENCY - VOICES_LATENCY) as usize;
        assert!(w[..start + bus].iter().all(|&s| s == 0.0));
        assert!(w[closed + bus..].iter().all(|&s| s == 0.0));
        let held = rms(&w[start + bus + 480..start + bus + 12_000]);
        let db: Vec<String> = w[start + bus..closed + bus]
            .chunks(2_400)
            .map(|c| format!("{:6.1}", 20.0 * rms(c).log10()))
            .collect();
        println!("mode {mode}: {} (dBFS per 50 ms)", db.concat());
        assert!(held > 1e-4);
        halves.push((start, closed));
    }
    // The same gate, opening and closing on the same samples.
    assert_eq!(halves[0], halves[1]);
    assert_eq!(halves[0].0, VOICES_LATENCY as usize);
}

#[test]
fn reverb_mode_switches_without_a_click() {
    // Hold 1 s; the switch 100 ms in, while the snare still sends,
    // either way, and there and back 5 ms apart, mid-crossfade.
    let (len, at) = (48_000, 4_800);
    for (from, to, back) in [
        (NON_LINEAR, PLATE, false),
        (PLATE, NON_LINEAR, false),
        (NON_LINEAR, PLATE, true),
    ] {
        let switches = [(at, to), (if back { at + 240 } else { len }, from)];
        let (w, _) = wet(from, 1_000.0, &switches, len);
        let step = |x: &[f32]| {
            x.windows(2)
                .map(|p| (p[1] - p[0]).abs())
                .fold(0f32, f32::max)
        };
        let around = step(&w[at - 480..at + 1_440]);
        let elsewhere = step(&w[2_400..at - 480]).max(step(&w[at + 1_440..40_000]));
        println!(
            "{from} to {to} (back: {back}): largest step around {around:.5}, elsewhere {elsewhere:.5}"
        );
        assert!(around <= elsewhere, "{around} against {elsewhere}");
        // And the program sounds after.
        assert!(rms(&w[at + 2_400..at + 7_200]) > 1e-4);
    }
}

#[test]
fn switching_while_closed_is_at_once() {
    // Closed: the next hit plays the new mode exactly.
    let len = 9_600;
    let mut e = Drums::loaded(SR);
    e.set_param(Param::Global(Global::BusMix).index(), 0.0);
    global(&mut e, Global::ReverbMode, PLATE);
    let (direct, _) = snare(PLATE, true, 250.0, &[], len);
    e.hit(Voice::Snare, 1.0);
    let mut out = vec![];
    for _ in 0..len {
        let (mut l, mut r) = ([0.0], [0.0]);
        e.process(&mut [&mut l, &mut r]);
        out.push(l[0]);
    }
    assert!(
        out.iter()
            .zip(&direct)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}
