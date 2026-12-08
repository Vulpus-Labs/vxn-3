//! The rubber knob (ticket 0048): rendered in Blender
//! (`blender/faceplate.py --bake`), its pointer turning over a still
//! body, and its LED arc drawn live into the black ring round it.
//!
//! The knob's marker reaches [`KNOB_RING`] past the knob, over the ring,
//! so the arc is inside the control and repaints with it. The ring's
//! channel, from `faceplate.py`'s `knob()`: the LEDs from 0.65 mm to
//! 1.25 mm past the knob, at 0.4 mm a unit.

use std::cell::RefCell;

use silkscreen::core::tiny_skia::{
    Color, LineCap, Paint, PathBuilder, PixmapMut, Stroke, Transform,
};
use silkscreen::core::{Point, Rect, Skin, SkinCache, SpriteKnob, Widget, WidgetState};
use silkscreen::{EditorState, EditorWidget};

/// How far a knob's marker reaches past the knob, over its ring
/// (`layout.rs`'s `KNOB_RING`).
pub const KNOB_RING: f32 = 4.5;
/// The LEDs' channel in the ring, from the knob's edge (logical units).
const LED_INNER: f32 = 0.65 / 0.4;
const LED_OUTER: f32 = 1.25 / 0.4;
/// A lit LED (`faceplate.py`'s `RING`).
pub const LIT: [u8; 3] = [255, 150, 50];
/// The knob's travel, centred on 12 o'clock (silkscreen's).
const SWEEP_DEG: f32 = 270.0;

thread_local! {
    /// The knobs' frames, decoded once a scale for every knob on the
    /// thread.
    static SKINS: RefCell<SkinCache> = RefCell::default();
}

/// A knob drawn from its skin, with its LED arc lit from its origin to
/// its value.
pub struct RubberKnob {
    sprite: SpriteKnob,
}

impl RubberKnob {
    /// A knob from `skin`: cycled, its pointer then its body (`build.rs`).
    #[must_use]
    pub fn new(skin: &'static Skin) -> Self {
        Self {
            sprite: SKINS.with(|skins| SpriteKnob::new(skins.borrow_mut().get(skin))),
        }
    }
}

/// The arc, `from` to `to` degrees clockwise from 12 o'clock, at
/// `radius` round `c`; `scale` sets its segments.
fn arc(
    c: Point,
    radius: f32,
    from: f32,
    to: f32,
    scale: f32,
) -> Option<silkscreen::core::tiny_skia::Path> {
    let polar = |deg: f32| {
        let (s, co) = deg.to_radians().sin_cos();
        (c.x + radius * s, c.y - radius * co)
    };
    let length = radius * scale * (to - from).abs().to_radians();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let segments = (length / 2.0).ceil().clamp(2.0, 512.0) as usize;
    let mut pb = PathBuilder::new();
    let (x, y) = polar(from);
    pb.move_to(x, y);
    for i in 1..=segments {
        #[allow(clippy::cast_precision_loss)]
        let (x, y) = polar(from + (to - from) * (i as f32 / segments as f32));
        pb.line_to(x, y);
    }
    pb.finish()
}

/// The arc's span, degrees clockwise from 12 o'clock, for `state`: from
/// its origin to its value, or none.
#[must_use]
pub fn span(state: &WidgetState) -> Option<(f32, f32)> {
    let deg = |v: f32| SWEEP_DEG * (v.clamp(0.0, 1.0) - 0.5);
    let (a, b) = (deg(state.origin), deg(state.value));
    let (from, to) = if a < b { (a, b) } else { (b, a) };
    (to - from > 0.5).then_some((from, to))
}

impl EditorWidget for RubberKnob {
    fn update(&mut self, _: &EditorState) -> bool {
        false
    }

    fn draw(
        &self,
        canvas: &mut PixmapMut<'_>,
        rect: Rect,
        transform: Transform,
        state: &WidgetState,
    ) {
        self.sprite.draw(canvas, rect, transform, state);
        let Some((from, to)) = span(state) else {
            return;
        };
        let knob = rect.w.min(rect.h) / 2.0 - KNOB_RING;
        let (inner, outer) = (knob + LED_INNER, knob + LED_OUTER);
        let Some(path) = arc(
            rect.center(),
            f32::midpoint(inner, outer),
            from,
            to,
            transform.get_scale().0,
        ) else {
            return;
        };
        let [r, g, b] = LIT;
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        // A glow over the black either side, then the LEDs.
        for (width, alpha) in [(outer - inner + 1.6, 70), (outer - inner, 255)] {
            paint.set_color(Color::from_rgba8(r, g, b, alpha));
            let stroke = Stroke {
                width,
                line_cap: LineCap::Butt,
                ..Stroke::default()
            };
            canvas.stroke_path(&path, &paint, &stroke, transform, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arc_runs_from_the_origin_to_the_value() {
        assert_eq!(span(&WidgetState::value(0.0)), None);
        assert_eq!(span(&WidgetState::value(1.0)), Some((-135.0, 135.0)));
        assert_eq!(
            span(&WidgetState::from_origin(0.25, 0.5)),
            Some((-67.5, 0.0))
        );
        assert_eq!(span(&WidgetState::from_origin(0.5, 0.5)), None);
    }
}
