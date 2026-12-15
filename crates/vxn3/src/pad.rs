//! The pads (ADR 0001 §9): each is the tab of its voice's page in the
//! voice panel, so a press selects the voice, and plays it through the engine
//! (`UiRequest::Action`, `vxn3_params::actions`). Shift plays it
//! accented. Each sits in its voice's mixer strip, with two lamps
//! ([`PadLamp`]): selected, and every hit the engine plays.
//!
//! The pad itself is rendered on the plate (ticket 0048); its marker
//! reaches [`PAD_RING`] past it, over the red ring round it, so the
//! lamps draw inside the control.

use silkscreen::core::tiny_skia::{
    BlendMode, Color, FillRule, GradientStop, Paint, PathBuilder, PixmapMut, RadialGradient,
    SpreadMode, Transform,
};
use silkscreen::core::widget::rounded_rect;
use silkscreen::core::{ControlEvent, ControlSpec, Layout, Rect, WidgetState};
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

/// A key in the voice panel that plays its voice, as its pad does, but
/// leaves the panel where it is: for tuning a hit without reaching back
/// to the mixer. Shift plays it accented.
pub struct Audition {
    voice: Voice,
}

impl Audition {
    /// The key for `voice`.
    #[must_use]
    pub fn new(voice: Voice) -> Self {
        Self { voice }
    }
}

impl Binding for Audition {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        if let ControlEvent::Press { mods, .. } = event {
            let value = if mods.shift { ACCENTED } else { VELOCITY };
            edit.request(UiRequest::Action {
                id: actions::audition(self.voice),
                value,
            });
        }
    }

    fn display(&self, _: &Model) -> WidgetState {
        WidgetState::default()
    }

    fn params(&self) -> &[ParamIndex] {
        &[]
    }

    fn describe(&self, _: &Model) -> Option<String> {
        let name = def::VOICES[self.voice.position()].name;
        Some(format!("Play {name}; Shift-click accented"))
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

/// How far a pad's marker reaches past the pad, over its ring
/// (`layout.rs`'s `PAD_RING`).
pub const PAD_RING: f32 = 3.0;
/// The red ring, out from the pad's edge, and the corners' radii
/// (`faceplate.py`'s `pad()`: millimetres at 0.4 a unit).
const RING_INNER: f32 = 0.15 / 0.4;
const RING_OUTER: f32 = 1.0 / 0.4;
const RING_INNER_RADIUS: f32 = 1.5 / 0.4;
const RING_OUTER_RADIUS: f32 = 2.2 / 0.4;
const PAD_RADIUS: f32 = 1.4 / 0.4;

/// A pad's lamps (in its strip, the tab of its voice's page), over the
/// rendered pad: its red ring while the voice is selected, and for
/// [`FLASH_MS`] after each hit the engine reports (`hits_value`), from a
/// note, the pad or the host alike, the LED behind its face, green, or
/// amber while mute or solo keep the voice from being heard.
pub struct PadLamp {
    voice: Voice,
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
            heard: true,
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
        let pad = Rect::new(
            rect.x + PAD_RING,
            rect.y + PAD_RING,
            rect.w - 2.0 * PAD_RING,
            rect.h - 2.0 * PAD_RING,
        );
        let grown = |by: f32| Rect::new(pad.x - by, pad.y - by, pad.w + 2.0 * by, pad.h + 2.0 * by);
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        if self.lit {
            // The LED behind the face: brightest mid-pad, through the
            // translucent rubber, added to the render.
            let [r, g, b] = if self.heard { HIT } else { UNHEARD };
            let c = pad.center();
            let stops = vec![
                GradientStop::new(0.0, Color::from_rgba8(r, g, b, 255)),
                GradientStop::new(0.55, Color::from_rgba8(r, g, b, 200)),
                GradientStop::new(1.0, Color::from_rgba8(r, g, b, 70)),
            ];
            // Round, stretched to the pad.
            let shape = Transform::from_translate(c.x, c.y).pre_scale(1.0, pad.h / pad.w);
            if let (Some(shader), Some(face)) = (
                RadialGradient::new(
                    silkscreen::core::tiny_skia::Point::from_xy(0.0, 0.0),
                    0.0,
                    silkscreen::core::tiny_skia::Point::from_xy(0.0, 0.0),
                    pad.w * 0.55,
                    stops,
                    SpreadMode::Pad,
                    shape,
                ),
                rounded_rect(pad, PAD_RADIUS),
            ) {
                let glow = Paint {
                    shader,
                    anti_alias: true,
                    blend_mode: BlendMode::Screen,
                    ..Paint::default()
                };
                canvas.fill_path(&face, &glow, FillRule::Winding, transform, None);
            }
        }
        if state.selected {
            // The ring lit, and its glow on the plate round it.
            let [r, g, b] = SELECTED;
            let band = |inner: (f32, f32), outer: (f32, f32)| {
                let mut pb = PathBuilder::new();
                for (by, radius) in [outer, inner] {
                    pb.push_path(&rounded_rect(grown(by), radius)?);
                }
                pb.finish()
            };
            let ring = (RING_INNER, RING_INNER_RADIUS);
            let edge = (RING_OUTER, RING_OUTER_RADIUS);
            let halo = (PAD_RING, RING_OUTER_RADIUS + PAD_RING - RING_OUTER);
            if let Some(halo) = band(edge, halo) {
                paint.set_color(Color::from_rgba8(r, g, b, 70));
                canvas.fill_path(&halo, &paint, FillRule::EvenOdd, transform, None);
            }
            if let Some(ring) = band(ring, edge) {
                paint.set_color(Color::from_rgba8(r, g, b, 255));
                canvas.fill_path(&ring, &paint, FillRule::EvenOdd, transform, None);
            }
        }
    }
}
