//! Balance (ADR 0002 §4): a voice whose Character is a Balance (the
//! snare's Weight/Crack among them, its ends' shaping included) is as
//! loud at full left (its first layer alone) as at full right (its
//! second), at every kit.
//!
//! Loudness is momentary loudness (ITU-R BS.1770: K-weighted, a 400 ms
//! window), the largest over a hit at full velocity. The tilt that
//! evens the ends is in `src/balance_table.rs`; `VXN3_BLESS=1 cargo
//! test -p vxn3-engine --test balance` measures it again and rewrites
//! the table (run it twice: the chain's drive bends the measure a
//! little).

#![allow(clippy::cast_precision_loss)]

use silkscreen_bridge::Engine;
use std::fmt::Write as _;
use vxn3_engine::{Drums, balance::TILT_DB};
use vxn3_params::{Global, KIT_VALUES, Param, Voice, VoiceParam, def};

const SR: f32 = 48_000.0;
/// The ends may differ by this much, dB.
const TOLERANCE_DB: f32 = 0.5;

/// A biquad, run in place.
fn biquad(x: &mut [f32], b: [f64; 3], a: [f64; 2]) {
    let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
    for v in x {
        let x0 = f64::from(*v);
        let y0 = b[0] * x0 + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2;
        (x2, x1, y2, y1) = (x1, x0, y1, y0);
        #[allow(clippy::cast_possible_truncation)]
        {
            *v = y0 as f32;
        }
    }
}

/// BS.1770's K-weighting at 48 kHz: its high shelf, then its high-pass.
fn k_weight(x: &mut [f32]) {
    biquad(
        x,
        [
            1.535_124_859_586_97,
            -2.691_696_189_406_38,
            1.198_392_810_852_85,
        ],
        [-1.690_659_293_182_41, 0.732_480_774_215_85],
    );
    biquad(
        x,
        [1.0, -2.0, 1.0],
        [-1.990_047_454_833_98, 0.990_072_250_366_21],
    );
}

/// The layers' level parameters, by layer position.
const LEVELS: [VoiceParam; 3] = [
    VoiceParam::BodyLevel,
    VoiceParam::NoiseLevel,
    VoiceParam::PcmLevel,
];

/// The largest momentary loudness of `voice` hit once, at `kit` with
/// Character at `end` (−1 or 1), in LUFS, the sounding end's layers
/// leaning `lean` dB beyond the table's tilt.
fn loudness(voice: Voice, kit: usize, end: f32, lean: f32) -> f32 {
    let mut e = Drums::loaded(SR);
    let param = |q| Param::Voice(voice, q);
    e.set(Param::Global(Global::BusMix), 0.0);
    e.set(param(VoiceParam::Kit), kit as f32);
    e.set(param(VoiceParam::Character), end);
    e.set(param(VoiceParam::Send), 0.0);
    e.set(param(VoiceParam::EchoSend), 0.0);
    e.set(param(VoiceParam::Variation), 0.0);
    let Some((first, _)) = def::VOICES[voice.position()].character.balance() else {
        unreachable!("only balances are measured")
    };
    for (n, q) in LEVELS.into_iter().enumerate() {
        let level = e.value(param(q));
        if (n == first.position()) == (end < 0.0) && level > -60.0 {
            e.set(param(q), level + lean);
        }
    }
    e.hit(voice, 1.0);
    let n = 72_000;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for (a, b) in l.chunks_mut(64).zip(r.chunks_mut(64)) {
        e.process(&mut [a, b]);
    }
    k_weight(&mut l);
    k_weight(&mut r);
    let window = 19_200;
    let power: Vec<f64> = l
        .iter()
        .zip(&r)
        .map(|(a, b)| f64::from(a * a + b * b))
        .collect();
    let loudest = (0..n - window)
        .step_by(480)
        .map(|at| power[at..at + window].iter().sum::<f64>() / window as f64)
        .fold(1e-20, f64::max);
    #[allow(clippy::cast_possible_truncation)]
    let lufs = (-0.691 + 10.0 * loudest.log10()) as f32;
    lufs
}

/// Whether either of `voice`'s balanced layers sounds at `kit`: its
/// level above the range's floor, which is off.
fn sounds(voice: Voice, kit: usize) -> bool {
    let mut e = Drums::loaded(SR);
    e.set(Param::Voice(voice, VoiceParam::Kit), kit as f32);
    let Some((first, second)) = def::VOICES[voice.position()].character.balance() else {
        unreachable!("only balances are measured")
    };
    [first, second]
        .iter()
        .any(|l| e.value(Param::Voice(voice, LEVELS[l.position()])) > -60.0)
}

/// The voices whose Character is a Balance.
fn balanced() -> impl Iterator<Item = Voice> {
    Voice::ALL
        .into_iter()
        .filter(|v| def::VOICES[v.position()].character.balance().is_some())
}

#[test]
#[allow(clippy::needless_range_loop)]
fn a_balance_is_as_loud_at_either_end() {
    let bless = std::env::var_os("VXN3_BLESS").is_some();
    let mut table = TILT_DB;
    let mut uneven = Vec::new();
    for voice in balanced() {
        for kit in 0..KIT_VALUES.len() {
            // Neither layer sounds at this kit (as 1983's hats did for a
            // while, 0058): there's nothing to balance, and no tilt.
            if !sounds(voice, kit) {
                table[voice.position()][kit] = 0.0;
                continue;
            }
            // How much louder the right end is than the left with the
            // tilt `d` dB past the table's.
            let off =
                |d: f32| loudness(voice, kit, 1.0, -d / 2.0) - loudness(voice, kit, -1.0, d / 2.0);
            let now = off(0.0);
            if now.abs() > TOLERANCE_DB {
                uneven.push(format!(
                    "{voice:?} at {}: the right end {now:+.1} dB",
                    def::YEARS[kit]
                ));
            }
            if bless {
                // The tilt that evens the ends, by the secant method.
                let (mut a, mut fa) = (0.0, now);
                let (mut b, mut fb) = (now, off(now));
                for _ in 0..12 {
                    if fb.abs() < 0.05 || (fb - fa).abs() < 1e-6 {
                        break;
                    }
                    let c = b - fb * (b - a) / (fb - fa);
                    (a, fa) = (b, fb);
                    (b, fb) = (c, off(c));
                }
                assert!(
                    fb.abs() < TOLERANCE_DB,
                    "{voice:?} at kit {kit}: {fb:+.2} dB"
                );
                table[voice.position()][kit] += b;
            }
        }
    }
    if bless {
        let mut s = String::from(
            "/// Each voice's Balance tilt at each kit, dB: by voice, then kit\n\
             /// (generated by `tests/balance.rs`; don't edit).\n",
        );
        let _ = writeln!(
            s,
            "pub const TILT_DB: [[f32; {}]; {}] = [",
            KIT_VALUES.len(),
            Voice::ALL.len()
        );
        for (v, row) in Voice::ALL.iter().zip(table) {
            let cells: Vec<String> = row.iter().map(|t| format!("{t:.2}")).collect();
            let _ = writeln!(s, "    // {v:?}\n    [{}],", cells.join(", "));
        }
        s.push_str("];\n");
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/balance_table.rs");
        std::fs::write(path, s).expect("src/ is writable");
        return;
    }
    assert!(
        uneven.is_empty(),
        "uneven by more than {TOLERANCE_DB} dB (VXN3_BLESS=1 to measure again):\n{}",
        uneven.join("\n")
    );
}
