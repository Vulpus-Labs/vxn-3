//! The preset browser's Random: a factory kit, varied. A uniform draw
//! over every parameter is noise, and scrambles mute, solo and the
//! MIDI setup, so vxn-3 builds its own: a factory preset (not Init)
//! picked at random, its sound controls moved a little, with the
//! player's setup kept and the preset's balance left alone.

use silkscreen::ParamSpec;
use silkscreen::model::preset::{FactoryPreset, Preset};
use silkscreen::random::{RandomSound, Rng};
use vxn3_params::def::YEARS;
use vxn3_params::{Global, Param, ParamIndex, VoiceParam};

/// How far a continuous control moves, either way, as a fraction of its
/// travel.
pub const NUDGE: f32 = 0.08;
/// The chance the machine moves to another year (every voice with it).
pub const MACHINE_KIT_CHANCE: f32 = 0.3;
/// The chance a voice then takes a year of its own.
pub const VOICE_KIT_CHANCE: f32 = 0.1;
/// What Master gives up on a varied sound, dB: the nudges together can
/// lift a hit's peak about that far over its preset's.
pub const HEADROOM_DB: f32 = 1.0;
/// The chance any other stepped control (a wave, a filter, a hit) moves.
pub const STEP_CHANCE: f32 = 0.1;

/// What happens to a parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// The player's setup: the value before Random.
    Keep,
    /// The preset's balance and choices: its value, unmoved.
    Preset,
    /// A Kit: moved by the kit rules.
    Kit,
    /// Moved a little.
    Vary,
}

/// What Random does to `param`.
#[must_use]
pub fn rule(param: Param) -> Rule {
    match param {
        Param::Voice(
            _,
            VoiceParam::Mute
            | VoiceParam::Solo
            | VoiceParam::Note
            | VoiceParam::PitchChannel
            | VoiceParam::Choke,
        ) => Rule::Keep,
        Param::Voice(_, VoiceParam::Kit) | Param::Global(Global::Kit) => Rule::Kit,
        Param::Voice(_, VoiceParam::Level)
        | Param::Global(
            Global::Master
            | Global::ReturnLevel
            | Global::EchoLevel
            | Global::ClipDrive
            | Global::GlueThreshold
            | Global::GlueMakeup
            | Global::Modern
            | Global::ReverbMode
            | Global::GateSync
            | Global::GateDivision
            | Global::EchoSync
            | Global::EchoDivision,
        ) => Rule::Preset,
        _ => Rule::Vary,
    }
}

/// A random sound: a factory preset from `bank` other than Init, varied
/// by [`rule`], with `before` the values Random replaces.
///
/// # Panics
///
/// If the bank has no preset but Init, or one doesn't parse (the
/// bank's test checks both).
#[must_use]
pub fn vary(
    rng: &mut Rng,
    bank: &[FactoryPreset],
    specs: &[ParamSpec],
    before: &[f32],
    defaults: &[f32],
) -> RandomSound {
    let choices: Vec<&FactoryPreset> = bank.iter().filter(|p| p.name != "Init").collect();
    let base = choices[rng.below(choices.len())];
    let preset = Preset::parse(base.text).expect("the factory bank parses");
    let mut values: Vec<f32> = specs
        .iter()
        .zip(defaults)
        .map(|(s, d)| {
            preset
                .values
                .iter()
                .find(|(id, _)| *id == s.id)
                .map_or(*d, |(_, x)| *x)
        })
        .collect();
    #[allow(clippy::cast_precision_loss)]
    let machine = rng
        .chance(MACHINE_KIT_CHANCE)
        .then(|| rng.below(YEARS.len()) as f32);
    for (i, spec) in specs.iter().enumerate() {
        let index = u32::try_from(i).expect("fewer than 2³² parameters");
        let Some(param) = Param::from_index(ParamIndex(index)) else {
            continue;
        };
        let x = &mut values[i];
        match rule(param) {
            Rule::Keep => *x = before[i],
            Rule::Preset => {
                if param == Param::Global(Global::Master) {
                    *x = spec.clamp(*x - HEADROOM_DB);
                }
            }
            Rule::Kit => {
                if let Some(year) = machine {
                    *x = year;
                }
                if matches!(param, Param::Voice(..)) && rng.chance(VOICE_KIT_CHANCE) {
                    #[allow(clippy::cast_precision_loss)]
                    let year = rng.below(YEARS.len()) as f32;
                    *x = year;
                }
            }
            Rule::Vary => {
                let positions = spec.position_labels().len();
                if positions > 0 {
                    if rng.chance(STEP_CHANCE) {
                        #[allow(clippy::cast_precision_loss)]
                        let step = spec.min + rng.below(positions) as f32;
                        *x = spec.clamp(step);
                    }
                } else {
                    let n = spec.normalize(*x) + (rng.unit() * 2.0 - 1.0) * NUDGE;
                    *x = spec.denormalize(n.clamp(0.0, 1.0));
                }
            }
        }
    }
    RandomSound {
        values,
        name: format!("{} Varied", base.name),
        folder: Some(base.category.to_owned()),
        comment: Some(format!("{} varied", base.name)),
    }
}
