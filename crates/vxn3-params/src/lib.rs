//! vxn-3's parameters, declared once ([`def`]) and generated into what
//! each side needs (ADR 0001 §10):
//!
//! - here, typed enums: [`Param`] (a [`Global`], or a [`Voice`] and a
//!   [`VoiceParam`]), converted from a host's [`ParamIndex`] by
//!   arithmetic, so the engine matches exhaustively and never looks a
//!   name up;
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

/// Beats per Gate Division step: 1/32 … 1/1, triplets at a third and
/// two thirds of a beat. The engine's gate and the editor's hold knob
/// share it.
pub const DIVISION_BEATS: [f64; 8] = [0.125, 0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 1.0, 2.0, 4.0];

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
    /// The bus's input: the voices' sum and the return, before the
    /// clipper.
    pub const BUS_IN: usize = RETURN + 1;
    /// The bus's gain reduction, as `1 / gain` (1 or more, so the
    /// largest is the deepest): the clipper's on the left, the glue's on
    /// the right.
    pub const GAIN_REDUCTION: usize = BUS_IN + 1;
    /// How many.
    pub const COUNT: usize = GAIN_REDUCTION + 1;

    /// A voice's meter.
    #[must_use]
    pub const fn voice(voice: Voice) -> usize {
        VOICE + voice.position()
    }
}

include!(concat!(env!("OUT_DIR"), "/typed.rs"));
