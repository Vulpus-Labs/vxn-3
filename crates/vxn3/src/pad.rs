//! The pads (ADR 0001 §9): each is the tab of its voice's page in the
//! voice panel, so a press selects the voice, and plays it through the engine
//! (`UiRequest::Action`, `vxn3_params::actions`). Shift plays it
//! accented. Each sits in its voice's mixer strip, with two lamps
//! ([`PadLamp`]): selected, and every hit the engine plays.

use silkscreen::core::tiny_skia::{Color, FillRule, Paint, PixmapMut, Transform};
use silkscreen::core::widget::rounded_rect;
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
        Some(format!(
            "{name}: click to play and select, Shift-click accented"
        ))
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

/// A pad's lamps, off and lit: the selected voice's (red), and the
/// hit's (green, or amber for a hit the voice doesn't sound: muted, or
/// left out by solo).
pub const SELECTED: [u8; 3] = [226, 58, 46];
/// A heard hit's lamp.
pub const HIT: [u8; 3] = [92, 214, 92];
/// An unheard hit's lamp.
pub const UNHEARD: [u8; 3] = [240, 166, 40];
/// A lamp off.
pub const OFF: [u8; 3] = [56, 56, 62];

/// A pad's widget (in its strip, the tab of its voice's page): its body,
/// raised while selected, and two lamps at its right: red while the
/// voice is selected, and for [`FLASH_MS`] after each hit the engine
/// reports (`hits_value`), from a note, the pad or the host alike,
/// green, or amber while mute or solo keep the voice from being heard.
pub struct PadLamp {
    voice: Voice,
    tab: Tab,
    heard: bool,
    /// The hit count last seen; none before the first look.
    seen: Option<f32>,
    /// Until when the lamp is lit (the view's clock, ms).
    lit_until: f64,
    lit: bool,
}

impl PadLamp {
    /// The lamps for `voice`'s pad.
    #[must_use]
    pub fn new(voice: Voice) -> Self {
        Self {
            voice,
            tab: Tab::default(),
            heard: true,
            seen: None,
            lit_until: f64::NEG_INFINITY,
            lit: false,
        }
    }
}

fn color([r, g, b]: [u8; 3]) -> Color {
    Color::from_rgba8(r, g, b, 255)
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
        let model = state.model();
        let heard =
            vxn3_params::heard(|p| p.index().map_or(0.0, |i| model.get(i)))[self.voice.position()];
        let changed = (self.lit, self.heard) != (lit, heard);
        (self.lit, self.heard) = (lit, heard);
        changed
    }

    fn draw(
        &self,
        canvas: &mut PixmapMut<'_>,
        rect: Rect,
        transform: Transform,
        state: &WidgetState,
    ) {
        // The body as silkscreen's tab draws it, its own lamp hidden.
        let off = color(OFF);
        let body = Tab {
            lamp_off: if state.selected {
                self.tab.selected
            } else {
                self.tab.body
            },
            ..self.tab.clone()
        };
        let mut plain = *state;
        plain.value = 0.0;
        body.draw(canvas, rect, transform, &plain);
        let hit = if !self.lit {
            off
        } else if self.heard {
            color(HIT)
        } else {
            color(UNHEARD)
        };
        let selected = if state.selected { color(SELECTED) } else { off };
        let d = rect.h * 0.3;
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        for (n, lamp) in [selected, hit].into_iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let x = rect.right() - d * (3.6 - 1.6 * n as f32);
            let r = Rect::new(x, rect.center().y - d / 2.0, d, d);
            if let Some(path) = rounded_rect(r, d / 2.0) {
                paint.set_color(lamp);
                canvas.fill_path(&path, &paint, FillRule::Winding, transform, None);
            }
        }
    }
}
