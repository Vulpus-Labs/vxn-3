//! The snare macros (ADR 0001 §8, ticket 0024): Weight, Crack and Size,
//! each `−1..=1`, offsetting the parameters they move. The parameters
//! keep their own values (and their automation); the snare plays each
//! as set plus every macro's offset, held within the parameter's range.
//! A level that's off stays off. The amounts are a first guess, to be
//! set by ear (ticket 0028).

use vxn3_params::def::{Kind, VOICE};
use vxn3_params::{Global, Param, Voice, VoiceParam};

/// The voice the macros play.
pub const VOICE_OF: Voice = Voice::Snare;

/// What a macro moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// One of the snare's parameters, by this much at ±1.
    Voice(VoiceParam),
    /// The snare's low shelf, in dB at ±1.
    Shelf,
    /// The gate's hold, in octaves at ±1.
    Hold,
}

/// The macros, and what each moves by at +1 (at −1 the opposite).
pub const MACROS: [(Global, &[(Target, f32)]); 3] = [
    // Weight: a deeper, fuller body.
    (
        Global::Weight,
        &[
            (Target::Voice(VoiceParam::BodyTune), -2.0),
            (Target::Voice(VoiceParam::BodyLevel), 4.0),
            (Target::Shelf, 6.0),
        ],
    ),
    // Crack: more snap, from the noise, the transient and the PCM layer.
    (
        Global::Crack,
        &[
            (Target::Voice(VoiceParam::NoiseLevel), 6.0),
            (Target::Voice(VoiceParam::Transient), 0.5),
            (Target::Voice(VoiceParam::PcmLevel), 6.0),
        ],
    ),
    // Size: more reverb, held longer.
    (
        Global::Size,
        &[(Target::Voice(VoiceParam::Send), 0.3), (Target::Hold, 1.0)],
    ),
];

/// Whether a macro moves `target`.
pub fn moves(target: Target) -> bool {
    MACROS
        .iter()
        .any(|(_, moved)| moved.iter().any(|&(t, _)| t == target))
}

/// Whether `global` is a macro.
pub fn is_macro(global: Global) -> bool {
    MACROS.iter().any(|&(g, _)| g == global)
}

/// The macros' summed offset to `target`, from `values`.
fn offset(target: Target, values: &[f32]) -> f32 {
    MACROS
        .iter()
        .map(|&(g, moved)| {
            let amount = values[Param::Global(g).index().0 as usize].clamp(-1.0, 1.0);
            moved
                .iter()
                .filter(|&&(t, _)| t == target)
                .map(|&(_, by)| amount * by)
                .sum::<f32>()
        })
        .sum()
}

/// A voice parameter's range.
#[allow(clippy::cast_precision_loss)]
fn range(param: VoiceParam) -> (f32, f32) {
    match VOICE[param.position()].kind {
        Kind::Linear { min, max, .. } | Kind::Exp { min, max, .. } => (min, max),
        Kind::Bipolar { max } => (-max, max),
        Kind::Stepped { labels, .. } => (0.0, (labels.len() - 1) as f32),
        Kind::Toggle { .. } => (0.0, 1.0),
    }
}

/// The value the snare plays `param` at: as set, plus the macros'
/// offsets, within its range. A level at its least (off) stays there.
pub fn voice_value(param: VoiceParam, values: &[f32]) -> f32 {
    let set = values[Param::Voice(VOICE_OF, param).index().0 as usize];
    let (min, max) = range(param);
    let level = matches!(
        param,
        VoiceParam::BodyLevel | VoiceParam::NoiseLevel | VoiceParam::PcmLevel
    );
    if level && set <= min {
        return set;
    }
    (set + offset(Target::Voice(param), values)).clamp(min, max)
}

/// The snare's low shelf, in dB.
pub fn shelf_db(values: &[f32]) -> f32 {
    offset(Target::Shelf, values)
}

/// The gate's hold's scale.
pub fn hold_scale(values: &[f32]) -> f32 {
    offset(Target::Hold, values).exp2()
}

#[cfg(test)]
mod tests {
    use super::*;
    use vxn3_params::DEFAULTS;

    fn with(globals: &[(Global, f32)]) -> [f32; vxn3_params::COUNT] {
        let mut v = DEFAULTS;
        for &(g, x) in globals {
            v[Param::Global(g).index().0 as usize] = x;
        }
        v
    }

    fn set(v: &mut [f32], p: VoiceParam, x: f32) {
        v[Param::Voice(VOICE_OF, p).index().0 as usize] = x;
    }

    #[test]
    fn at_zero_everything_plays_as_set() {
        let v = DEFAULTS;
        for &(_, moved) in &MACROS {
            for &(t, _) in moved {
                if let Target::Voice(p) = t {
                    let i = Param::Voice(VOICE_OF, p).index().0 as usize;
                    assert_eq!(voice_value(p, &v).to_bits(), v[i].to_bits(), "{p:?}");
                }
            }
        }
        assert!(shelf_db(&v).to_bits() == 0 && hold_scale(&v).to_bits() == 1f32.to_bits());
    }

    #[test]
    fn each_moves_its_parameters_together() {
        let v = with(&[(Global::Weight, 1.0)]);
        let i = |p| Param::Voice(VOICE_OF, p).index().0 as usize;
        assert!(
            (voice_value(VoiceParam::BodyTune, &v) - (v[i(VoiceParam::BodyTune)] - 2.0)).abs()
                < 1e-6
        );
        assert!(
            (voice_value(VoiceParam::BodyLevel, &v) - (v[i(VoiceParam::BodyLevel)] + 4.0)).abs()
                < 1e-6
        );
        assert!((shelf_db(&v) - 6.0).abs() < 1e-6);
        let v = with(&[(Global::Crack, -1.0)]);
        assert!(
            (voice_value(VoiceParam::NoiseLevel, &v) - (v[i(VoiceParam::NoiseLevel)] - 6.0)).abs()
                < 1e-6
        );
        assert!(
            (voice_value(VoiceParam::Transient, &v) - (v[i(VoiceParam::Transient)] - 0.5)).abs()
                < 1e-6
        );
        assert!(
            (voice_value(VoiceParam::PcmLevel, &v) - (v[i(VoiceParam::PcmLevel)] - 6.0)).abs()
                < 1e-6
        );
        let v = with(&[(Global::Size, 0.5)]);
        assert!((voice_value(VoiceParam::Send, &v) - (v[i(VoiceParam::Send)] + 0.15)).abs() < 1e-6);
        assert!((hold_scale(&v) - 2f32.sqrt()).abs() < 1e-6);
    }

    #[test]
    fn offsets_stay_in_range_and_off_stays_off() {
        let mut v = with(&[(Global::Size, 1.0), (Global::Crack, 1.0)]);
        set(&mut v, VoiceParam::Send, 0.9);
        assert!((voice_value(VoiceParam::Send, &v) - 1.0).abs() < f32::EPSILON);
        set(&mut v, VoiceParam::PcmLevel, -60.0);
        assert!((voice_value(VoiceParam::PcmLevel, &v) + 60.0).abs() < f32::EPSILON);
        set(&mut v, VoiceParam::NoiseLevel, 3.0);
        assert!((voice_value(VoiceParam::NoiseLevel, &v) - 6.0).abs() < f32::EPSILON);
    }
}
