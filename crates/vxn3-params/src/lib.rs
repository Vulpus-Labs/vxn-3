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

include!(concat!(env!("OUT_DIR"), "/typed.rs"));
