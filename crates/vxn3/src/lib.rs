//! vxn-3: its parameters, faceplate and editor (ADR 0001 §9, §10).
//!
//! `vxn3.svg` is the visual design. `build.rs` renders it to PNGs and
//! generates the `faceplate` module; this file declares the parameters
//! and binds each control to one. Both are placeholders until tickets
//! 0002 (the parameter table) and 0026 (the faceplate).

use silkscreen::{
    Binding, Editor, EditorState, EngineLink, ParamIndex, ParamKnob, ParamSpec, PluginUi,
};

/// Generated from `vxn3.svg` by `silkscreen-build`.
#[allow(missing_docs, clippy::pedantic)]
pub mod faceplate {
    include!(concat!(env!("OUT_DIR"), "/vxn3.rs"));
}

/// The main output's level.
pub const LEVEL: ParamIndex = ParamIndex(0);

/// The parameter table: index `i` is `ParamIndex(i)`. Each `id` is what
/// presets and host projects store, so never change or reuse one once a
/// build is public.
pub static PARAMS: [ParamSpec; 1] = [ParamSpec::new("Level", -48.0, 6.0, 0.0)
    .unit("dB")
    .decimals(1)
    .id(1)];

/// The editor's long-lived state, bound to the engine through `link`.
#[must_use]
pub fn state(link: Box<dyn EngineLink>) -> EditorState {
    let controls = faceplate::Controls::<Box<dyn Binding>> {
        level: Box::new(ParamKnob::new(LEVEL)),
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
