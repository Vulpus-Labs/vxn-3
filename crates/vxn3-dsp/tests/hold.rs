//! The hold against ticket 0004's figures, its bypass and its clock.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::many_single_char_names
)] // measuring code

mod common;

use std::f64::consts::PI;
use vxn3_dsp::{Hold, Quantiser, StepTable};

/// A sine at `f` held at `fc`, `n` samples at `sr`, latency trimmed.
fn held_sine(f: f64, fc: f64, sr: f64, n: usize) -> Vec<f32> {
    let table = StepTable::for_rate(sr as f32);
    let mut h = Hold::<1>::new(fc as f32, sr as f32);
    let lat = Hold::<1>::LATENCY;
    (0..n + lat)
        .map(|i| {
            let x = (2.0 * PI * f * i as f64 / sr).sin() as f32;
            h.tick(&table, [x], [false], &[Quantiser::OFF])[0]
        })
        .skip(lat)
        .collect()
}

#[test]
fn aliasing_is_within_3_db_of_0004s() {
    // 0004's 16-tap table with a Hermite read: a 5 kHz sine at 48 kHz.
    let clocks = [
        4_100.0, 7_900.0, 11_025.0, 16_300.0, 22_050.0, 31_250.0, 40_000.0, 47_500.0,
    ];
    let measured = [-49.0, -49.0, -48.0, -49.0, -49.0, -50.0, -49.0, -49.0];
    for (fc, want) in clocks.into_iter().zip(measured) {
        let got = common::held_aliasing_db(
            &held_sine(5_000.0, fc, 48_000.0, 1 << 16),
            5_000.0,
            fc,
            48_000.0,
            20_000.0,
        );
        println!("hold, 48 kHz, clock {fc} Hz, 5 kHz sine: {got:.1} dB (0004: {want})");
        assert!(got < want + 3.0, "{fc}: {got} against {want}");
    }
}

#[test]
fn aliasing_at_96_khz_and_on_a_low_tone() {
    for (sr, f, bound) in [
        (48_000.0, 1_000.0, -84.0),
        (96_000.0, 5_000.0, -64.0),
        (96_000.0, 1_000.0, -85.0),
    ] {
        for fc in [4_100.0, 11_025.0, 31_250.0, 47_500.0] {
            let got = common::held_aliasing_db(&held_sine(f, fc, sr, 1 << 16), f, fc, sr, 20_000.0);
            println!(
                "hold, {} kHz, clock {fc} Hz, {f} Hz sine: {got:.1} dB",
                sr / 1000.0
            );
            assert!(got < bound, "{sr} {fc} {f}: {got}");
        }
    }
}

#[test]
fn a_bypassed_layer_is_its_input_delayed_bit_for_bit() {
    let table = StepTable::for_rate(48_000.0);
    let mut h = Hold::<3>::new(9_000.0, 48_000.0);
    let lat = Hold::<3>::LATENCY;
    let x: Vec<f32> = (0..2000)
        .map(|i| ((i * 7919) % 2001) as f32 / 1000.0 - 1.0)
        .collect();
    let y: Vec<[f32; 3]> = x
        .iter()
        .map(|&s| {
            h.tick(
                &table,
                [s, s, s],
                [true, false, true],
                &[Quantiser::new(6, true); 3],
            )
        })
        .collect();
    for i in lat..x.len() {
        assert_eq!(y[i][0].to_bits(), x[i - lat].to_bits());
        assert_eq!(y[i][2].to_bits(), x[i - lat].to_bits());
    }
}

#[test]
fn silence_holds_silence_exactly() {
    let table = StepTable::for_rate(44_100.0);
    let mut h = Hold::<3>::new(7_000.0, 44_100.0);
    for _ in 0..1000 {
        let y = h.tick(
            &table,
            [0.0; 3],
            [false, true, false],
            &[Quantiser::new(8, true); 3],
        );
        assert!(y.iter().all(|s| s.to_bits() == 0));
    }
}

#[test]
fn the_held_signal_follows_its_input() {
    // A slow sine held at 40 kHz is the sine, give or take a step.
    let sr = 48_000.0;
    let y = held_sine(100.0, 40_000.0, sr, 4800);
    let worst = y
        .iter()
        .enumerate()
        .skip(100)
        .map(|(i, &s)| (f64::from(s) - (2.0 * PI * 100.0 * i as f64 / sr).sin()).abs())
        .fold(0.0, f64::max);
    println!("100 Hz held at 40 kHz: worst error {worst:.4}");
    assert!(worst < 0.03, "{worst}");
}

#[test]
fn clock_changes_mid_note_do_not_click() {
    // A 200 Hz sine, its clock jumping between 6 and 30 kHz every 1001
    // samples, against the same sine held steadily at 6 kHz: the error
    // from the input never exceeds the slow clock's.
    let sr = 48_000.0f32;
    let table = StepTable::for_rate(sr);
    let lat = Hold::<1>::LATENCY;
    let x = |i: usize| (2.0 * std::f32::consts::PI * 200.0 * i as f32 / sr).sin();
    let worst = |jump: bool| {
        let mut h = Hold::<1>::new(6_000.0, sr);
        let mut worst = 0.0f32;
        for i in 0..48_000 {
            if jump && i % 1001 == 0 {
                h.set_clock(
                    if (i / 1001) % 2 == 0 {
                        30_000.0
                    } else {
                        6_000.0
                    },
                    sr,
                );
            }
            let y = h.tick(&table, [x(i)], [false], &[Quantiser::OFF])[0];
            if i > 1000 {
                worst = worst.max((y - x(i - lat)).abs());
            }
        }
        worst
    };
    let (steady, jumping) = (worst(false), worst(true));
    println!("clock jumps 6 ↔ 30 kHz: worst error {jumping:.4}, steady 6 kHz {steady:.4}");
    assert!(jumping <= steady * 1.05, "{jumping} against {steady}");
}
