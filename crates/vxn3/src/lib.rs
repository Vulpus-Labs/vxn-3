//! vxn-3: its parameters, faceplate and editor (ADR 0001 §9, §10).
//!
//! `vxn3.svg` is the visual design. `build.rs` renders it to PNGs and
//! generates the `faceplate` module; this file declares the parameters
//! binds each control to a parameter. The parameter table is generated
//! from `vxn3-params`' declaration (ADR 0001 §10); the faceplate is a
//! placeholder until ticket 0026.

use silkscreen::model::Taper;
use silkscreen::{Binding, Editor, EditorState, EngineLink, ParamKnob, ParamSpec, PluginUi};
pub use vxn3_params::{Global, Param, Voice, VoiceParam};

/// Generated from `vxn3.svg` by `silkscreen-build`.
#[allow(missing_docs, clippy::pedantic)]
pub mod faceplate {
    include!(concat!(env!("OUT_DIR"), "/vxn3.rs"));
}

#[allow(clippy::unreadable_literal)]
mod table {
    use super::{ParamSpec, Taper};
    include!(concat!(env!("OUT_DIR"), "/params.rs"));
}
pub use table::PARAMS;

/// The editor's long-lived state, bound to the engine through `link`.
#[must_use]
pub fn state(link: Box<dyn EngineLink>) -> EditorState {
    let controls = faceplate::Controls::<Box<dyn Binding>> {
        level: Box::new(ParamKnob::new(Param::Global(Global::Master).index())),
    };
    EditorState::new(&faceplate::LAYOUT, &PARAMS, controls.into_array(), link)
}

/// What every host needs to know about the editor.
pub const UI: PluginUi = PluginUi {
    vendor: "Vulpus Labs",
    product: "vxn-3",
    version: env!("CARGO_PKG_VERSION"),
    web_prefix: "vxn-3",
    specs: &PARAMS,
    factory: &[],
    faceplate: &faceplate::FACEPLATE,
    frame: 0,
    state,
};

/// A whole editor, state and view, for hosts that own both.
#[must_use]
pub fn editor(link: Box<dyn EngineLink>) -> Editor {
    Editor::new(state(link), UI.raster())
}
