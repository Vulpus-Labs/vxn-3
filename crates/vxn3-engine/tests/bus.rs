//! The bus (ADR 0001 §7, ticket 0020) in the engine: the reverb's return
//! goes into the clipper with the dry sum, not after it.

#![allow(clippy::cast_precision_loss)]

use silkscreen_bridge::Engine;
use vxn3_engine::{Drums, LATENCY};
use vxn3_params::{Global, Param, Voice};

const SR: f32 = 48_000.0;

/// The default snare, its return at −6 dB, through the bus at `globals`.
fn snare(return_on: bool, globals: &[(Global, f32)]) -> Vec<f32> {
    let mut e = Drums::loaded(SR);
    e.set_param(
        Param::Global(Global::ReturnLevel).index(),
        if return_on { -6.0 } else { -60.0 },
    );
    for &(g, x) in globals {
        e.set_param(Param::Global(g).index(), x);
    }
    e.hit(Voice::Snare, 1.0);
    let (mut left, mut right) = (vec![0.0; 24_000], vec![0.0; 24_000]);
    for (l, r) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        e.process(&mut [l, r]);
    }
    left
}

fn energy(x: &[f32]) -> f32 {
    x.iter().map(|s| s * s).sum()
}

/// What the return adds to the output, in dB of the return itself,
/// over `window` (output samples).
fn gain(added: &[f32], ret: &[f32], window: std::ops::Range<usize>) -> f32 {
    10.0 * (energy(&added[window.clone()]) / energy(&ret[window])).log10()
}

#[test]
fn the_return_is_clipped_with_the_dry_sum() {
    // At Bus Mix 0 the return passes untouched: on less off is it.
    let thru = [(Global::BusMix, 0.0), (Global::GateHold, 400.0)];
    let ret: Vec<f32> = snare(true, &thru)
        .iter()
        .zip(&snare(false, &thru))
        .map(|(a, b)| a - b)
        .collect();
    // Driven 24 dB, the glue off: what the return adds. (The return
    // alone, about −36 dBFS, stays nearly linear through the drive.)
    let driven = [
        (Global::ClipDrive, 24.0),
        (Global::GlueRatio, 1.0),
        (Global::GateHold, 400.0),
    ];
    let added: Vec<f32> = snare(true, &driven)
        .iter()
        .zip(&snare(false, &driven))
        .map(|(a, b)| a - b)
        .collect();
    let at = LATENCY as usize;
    // The snare's first 20 ms, the clipper saturated by it; and 300 to
    // 380 ms, the snare gone, the gate still open.
    let (loud, quiet) = (
        gain(&added, &ret, at..at + 960),
        gain(&added, &ret, at + 14_400..at + 18_240),
    );
    println!(
        "the return through the bus at 24 dB drive: {loud:+.1} dB under the snare, {quiet:+.1} dB after it"
    );
    // Through the drive: about +24 dB where it's alone (after the
    // clipper it would be 0 dB)...
    assert!((quiet - 24.0).abs() < 1.5, "{quiet}");
    // ...and squashed with the snare where the snare drives the clipper
    // (clipped on its own, it would be +24 dB there too).
    assert!(loud < quiet - 6.0, "{loud}");
}
