//! vxn-3's parameters, declared once ([`def`]) and generated into what
//! each side needs (ADR 0001 §10):
//!
//! - here, typed enums: [`Param`] (a [`Global`], or a [`Voice`] and a
//!   [`VoiceParam`]), converted from a host's [`ParamIndex`] by
//!   arithmetic, so the engine matches exhaustively and never looks a
//!   name up. Some controls are set by a kit rather than a host (ADR
//!   0002 §3): they have a [`Param::slot`] but no [`Param::index`], and
//!   [`KIT_VALUES`] gives each kit's value for every slot;
//! - for the editor, the `ParamSpec` table ([`codegen::table`], which
//!   `vxn3`'s build script writes);
//! - `PARAMETERS.md`, and the id ledger `ids.ledger`, both checked by
//!   this crate's tests.
//!
//! The engine depends on this crate and `silkscreen-bridge` only.

pub mod codegen;
pub mod def;

pub use silkscreen_bridge::ParamIndex;

/// The engine value (`Engine::values`) the engine reports its latest
/// note-on in, as a `silkscreen_bridge::LastNote`: what the editor's
/// note learn reads (ADR 0001 §8).
pub const LAST_NOTE_VALUE: usize = 0;

/// The engine value each voice reports its hit count in, from 1 after
/// [`LAST_NOTE_VALUE`]: what its tab's lamp watches (ADR 0001 §9). The
/// count wraps at 2²⁴, so it stays exact in `f32`.
#[must_use]
pub const fn hits_value(voice: Voice) -> usize {
    LAST_NOTE_VALUE + 1 + voice.position()
}

/// Which voices mute and solo let be heard (ADR 0001 §9), given each
/// plain value by index: a voice is heard unless muted, and while any
/// voice is soloed only the soloed ones are. The engine's rule, and the
/// editor's for its lamps.
#[must_use]
pub fn heard(value: impl Fn(Param) -> f32) -> [bool; Voice::ALL.len()] {
    let on = |v: Voice, p: VoiceParam| value(Param::Voice(v, p)) >= 0.5;
    let soloing = Voice::ALL.iter().any(|&v| on(v, VoiceParam::Solo));
    Voice::ALL.map(|v| !on(v, VoiceParam::Mute) && (!soloing || on(v, VoiceParam::Solo)))
}

/// Where a hit count wraps.
pub const HITS_WRAP: u32 = 1 << 24;

/// Beats per Gate Division and Echo Division step: 1/32, then 1/16,
/// 1/8, 1/4 and 1/2 each triplet, straight and dotted, then 1/1. The
/// engine's gate and echo and the editor's synced knobs share it.
pub const DIVISION_BEATS: [f64; 14] = [
    0.125,
    1.0 / 6.0,
    0.25,
    0.375,
    1.0 / 3.0,
    0.5,
    0.75,
    2.0 / 3.0,
    1.0,
    1.5,
    4.0 / 3.0,
    2.0,
    3.0,
    4.0,
];

/// The editor's commands to the engine (`Engine::action`, ADR 0001 §9):
/// an audition pad's hit, whose id is its voice's position and whose
/// value is the velocity, `0..=1`.
pub mod actions {
    use super::Voice;

    /// The action that auditions `voice`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn audition(voice: Voice) -> u16 {
        voice.position() as u16
    }

    /// The voice action `id` auditions, if any.
    #[must_use]
    pub fn auditioned(id: u16) -> Option<Voice> {
        Voice::ALL.get(usize::from(id)).copied()
    }
}

/// The engine meters (`Engine::meters`) the engine reports and the
/// editor shows (ADR 0001 §7): each a stereo peak over the block, which
/// telemetry keeps until the editor takes it.
pub mod meters {
    use super::Voice;

    /// A voice's, after its level and pan (what it adds to the bus):
    /// meter `VOICE + voice.position()`.
    pub const VOICE: usize = 0;
    /// The reverb return's, after Return Level.
    pub const RETURN: usize = VOICE + Voice::ALL.len();
    /// The bus's input: the voices' sum and the returns, before the
    /// clipper.
    pub const BUS_IN: usize = RETURN + 1;
    /// The bus's gain reduction, as `1 / gain` (1 or more, so the
    /// largest is the deepest): the clipper's on the left, the glue's on
    /// the right.
    pub const GAIN_REDUCTION: usize = BUS_IN + 1;
    /// The echo's return, after Echo Level (mono: both sides alike).
    pub const ECHO: usize = GAIN_REDUCTION + 1;
    /// How many.
    pub const COUNT: usize = ECHO + 1;

    /// A voice's meter.
    #[must_use]
    pub const fn voice(voice: Voice) -> usize {
        VOICE + voice.position()
    }
}

include!(concat!(env!("OUT_DIR"), "/typed.rs"));
