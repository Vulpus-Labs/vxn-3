//! vxn-3 as a CLAP instrument: the editor of `vxn3` and the engine of
//! `vxn3-engine` behind `silkscreen-clap`. `cargo silkscreen bundle
//! vxn3-plugin --vst3 --install` builds the `.clap` and the `.vst3` and
//! puts them where hosts look.

use std::ffi::CStr;

use silkscreen::PluginUi;
use silkscreen_clap::{SilkscreenPlugin, export_clap, features};
use vxn3_engine::Drums;

/// The plugin.
#[derive(Debug)]
pub struct Vxn3Plugin;

impl SilkscreenPlugin for Vxn3Plugin {
    /// Reverse-DNS, never changed once released: hosts save projects
    /// under it.
    const ID: &'static str = "labs.vulpus.vxn3";
    const NAME: &'static str = "vxn-3";
    const VERSION: &'static str = vxn3::UI.version;
    const FEATURES: &'static [&'static CStr] = &[
        features::INSTRUMENT,
        features::DRUM_MACHINE,
        features::STEREO,
    ];
    const AUDIO_INPUT: bool = false;
    const LATENCY: u32 = vxn3_engine::LATENCY;
    const NOTE_INPUT: bool = true;
    const USER_PRESETS: bool = true;
    const UI: PluginUi = vxn3::UI;

    type Engine = Drums;

    fn engine(sample_rate: f32, _max_frames: u32) -> Drums {
        Drums::new(sample_rate)
    }
}

export_clap!(Vxn3Plugin);
