//! vxn-3: its parameters, faceplate and editor (ADR 0001 §9, §10).
//!
//! `layout.rs` lays the faceplate out from `vxn3-params`' declaration:
//! `build.rs` runs it, renders its SVG to PNGs, generates the `faceplate`
//! module and writes every control's binding, so a control can't be
//! left unbound. The committed `vxn3.svg` is the layout's output, for
//! people and for rendering the faceplate's art; `tests/faceplate.rs`
//! keeps it so. The parameter table is generated from the same
//! declaration (ADR 0001 §10).

mod gr;
pub mod kit;
pub mod knob;
pub mod pad;
pub mod random;

use silkscreen::core::MeterStyle;
use silkscreen::core::tiny_skia::Color;
use silkscreen::model::Taper;
use silkscreen::theme::Theme;
use silkscreen::{
    Binding, ControlId, Editor, EditorState, EditorWidget, EngineLink, LearnButton, MeterSource,
    ParamDropDown, ParamFader, ParamKnob, ParamSelector, ParamSpec, ParamToggle, PluginUi,
    PresetButton, PresetCommand, SyncedKnob, TabButton, Unbound,
};
use vxn3_params::{DIVISION_BEATS, LAST_NOTE_VALUE, ParamIndex, meters};
pub use vxn3_params::{Global, Param, Voice, VoiceParam};

pub use gr::GainReduction;
pub use kit::MachineKit;
pub use knob::{KNOB_RING, RubberKnob};
pub use pad::{PAD_RING, Pad, PadLamp, audition};

/// Generated from the layout's SVG by `silkscreen-build`.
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

/// A faceplate control's parameter index. The layout binds only
/// parameters (a kit's control fails its build), so this never panics.
const fn host(param: Param) -> ParamIndex {
    match param.index() {
        Some(i) => i,
        None => panic!("a kit's control on the faceplate"),
    }
}

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

/// Makes a control's own widget, given the control.
type MakeWidget = fn(ControlId) -> Box<dyn EditorWidget>;

/// Gate Division's lengths, for the hold knob's travel synced.
#[allow(clippy::cast_possible_truncation)]
const DIVISION_LENGTHS: [f32; DIVISION_BEATS.len()] = {
    let mut lengths = [0.0; DIVISION_BEATS.len()];
    let mut i = 0;
    while i < lengths.len() {
        lengths[i] = DIVISION_BEATS[i] as f32;
        i += 1;
    }
    lengths
};

/// The editor's long-lived state, bound to the engine through `link`.
#[must_use]
pub fn state(link: Box<dyn EngineLink>) -> EditorState {
    let mut state = EditorState::new(&faceplate::LAYOUT, &PARAMS, controls().into_array(), link);
    for (control, source) in meter_sources() {
        state.set_meter_source(control, source);
    }
    for (control, make) in widgets() {
        state.set_widget(control, move |_| make(control));
    }
    state.set_meter_style(meter_style());
    state.set_theme(theme());
    // The machine's Kit sets every voice's (ADR 0002 §2).
    state.set_panel(
        faceplate::ids::KIT,
        kit::kit_list(faceplate::ids::KIT, host(Param::Global(Global::Kit))),
    );
    // The browser's Random: a factory kit, varied.
    state.set_randomiser(|rng, before, defaults| {
        random::vary(rng, FACTORY, &PARAMS, before, defaults)
    });
    state
}

/// The meters as the rendered faceplate's LED ladders (ticket 0048):
/// green, amber, red, as the pads' lamps, dark in the window unlit.
fn meter_style() -> MeterStyle {
    let rgb = |[r, g, b]: [u8; 3]| Color::from_rgba8(r, g, b, 255);
    MeterStyle {
        segments: 24,
        stops: [
            (-18.0, rgb(pad::HIT)),
            (-6.0, rgb(pad::UNHEARD)),
            (0.0, rgb(pad::SELECTED)),
        ],
        unlit: Color::from_rgba8(0x0d, 0x0e, 0x10, 0xff),
        unlit_tint: 0.14,
        ..MeterStyle::default()
    }
}

/// The displays as the rendered faceplate's windows (ticket 0048): dark
/// glass, lit cyan, and the overlays to match.
fn theme() -> Theme {
    Theme {
        background: [6, 7, 9, 255],
        border: [110, 240, 216, 60],
        ink: [110, 240, 216, 255],
        dim_ink: [110, 240, 216, 110],
        ..Theme::default()
    }
}

// The factory bank, `FACTORY`, from `presets/factory` (ticket 0064).
include!(concat!(env!("OUT_DIR"), "/factory_presets.rs"));

/// What every host needs to know about the editor.
pub const UI: PluginUi = PluginUi {
    vendor: "Vulpus Labs",
    product: "vxn-3",
    version: env!("CARGO_PKG_VERSION"),
    web_prefix: "vxn-3",
    specs: &PARAMS,
    factory: FACTORY,
    faceplate: &faceplate::FACEPLATE,
    frame: 0,
    state,
};

/// A whole editor, state and view, for hosts that own both.
#[must_use]
pub fn editor(link: Box<dyn EngineLink>) -> Editor {
    Editor::new(state(link), UI.raster())
}
