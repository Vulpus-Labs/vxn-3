//! The voice tabs as audition pads (ADR 0001 §9): a press shows the
//! voice's page, as any tab, and plays the voice through the engine
//! (`UiRequest::Action`, `vxn3_params::actions`). Shift plays it
//! accented. Its lamp flashes on every hit the engine plays
//! ([`PadLamp`]).

use silkscreen::core::tiny_skia::{PixmapMut, Transform};
use silkscreen::core::{ControlEvent, ControlSpec, Layout, Rect, Tab, Widget, WidgetState};
use silkscreen::model::{Edit, Model, UiRequest};
use silkscreen::{Binding, EditorState, EditorWidget, ParamIndex, ParamSpec, TabButton};
use vxn3_params::{Voice, actions, def};

/// A pad's velocity: below full, so accent (Shift) is heard.
pub const VELOCITY: f32 = 0.7;
/// A Shift-press's velocity: full, so the voice plays as set.
pub const ACCENTED: f32 = 1.0;

/// A voice's tab that auditions it.
pub struct Pad {
    tab: TabButton,
    voice: Voice,
}

impl Pad {
    /// The pad for `voice`, bound to its tab.
    #[must_use]
    pub fn new(voice: Voice) -> Self {
        Self {
            tab: TabButton::new(),
            voice,
        }
    }
}

impl Binding for Pad {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        self.tab.on_event(event, edit);
        if let ControlEvent::Press { mods, .. } = event {
            let value = if mods.shift { ACCENTED } else { VELOCITY };
            edit.request(UiRequest::Action {
                id: actions::audition(self.voice),
                value,
            });
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        self.tab.display(model)
    }

    fn params(&self) -> &[ParamIndex] {
        self.tab.params()
    }

    fn describe(&self, _: &Model) -> Option<String> {
        let name = def::VOICES[self.voice.position()].name;
        Some(format!("{name}: click to play, Shift-click accented"))
    }

    fn attach(
        &mut self,
        control: &ControlSpec,
        specs: &[ParamSpec],
        layout: &Layout,
    ) -> Result<(), String> {
        self.tab.attach(control, specs, layout)
    }
}

/// How long a hit lights its tab's lamp, in ms.
pub const FLASH_MS: f64 = 120.0;

// Every voice's hit count fits in silkscreen's engine values.
const _: () = assert!(
    vxn3_params::hits_value(Voice::ALL[Voice::ALL.len() - 1])
        < silkscreen::bridge::telemetry::ENGINE_VALUES
);

/// A voice tab's widget: silkscreen's tab, its lamp lit for
/// [`FLASH_MS`] after each hit the engine reports (`hits_value`), from
/// a note, the pad or the host alike.
pub struct PadLamp {
    voice: Voice,
    tab: Tab,
    /// The hit count last seen; none before the first look.
    seen: Option<f32>,
    /// Until when the lamp is lit (the view's clock, ms).
    lit_until: f64,
    lit: bool,
}

impl PadLamp {
    /// The lamp for `voice`'s tab.
    #[must_use]
    pub fn new(voice: Voice) -> Self {
        Self {
            voice,
            tab: Tab::default(),
            seen: None,
            lit_until: f64::NEG_INFINITY,
            lit: false,
        }
    }
}

impl EditorWidget for PadLamp {
    fn update(&mut self, state: &EditorState) -> bool {
        let now = state.now_ms();
        let hits = state.engine_values().0[vxn3_params::hits_value(self.voice)];
        // A change since the last look is a hit; the first look only
        // learns the count.
        if self
            .seen
            .is_some_and(|seen| seen.to_bits() != hits.to_bits())
        {
            self.lit_until = now + FLASH_MS;
        }
        self.seen = Some(hits);
        let lit = now < self.lit_until;
        std::mem::replace(&mut self.lit, lit) != lit
    }

    fn draw(
        &self,
        canvas: &mut PixmapMut<'_>,
        rect: Rect,
        transform: Transform,
        state: &WidgetState,
    ) {
        let mut state = *state;
        state.value = if self.lit { 1.0 } else { 0.0 };
        self.tab.draw(canvas, rect, transform, &state);
    }
}
