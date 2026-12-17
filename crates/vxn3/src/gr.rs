//! The bus's gain-reduction meter (ADR 0001 §7, ticket 0032): two bars
//! hanging from the top, the clipper's on the left and the glue's on the
//! right, 0 to −24 dB.
//!
//! The engine reports reduction as `1 / gain` on an engine meter, so
//! silkscreen's ballistics give its depth in dB as a level (the bar jumps
//! to it and falls back at the meter's release); this draws it downward.

use silkscreen::core::telemetry::MeterReading;
use silkscreen::core::tiny_skia::{self, Color, Paint, PixmapMut, Transform};
use silkscreen::core::{ControlId, Rect, WidgetState};
use silkscreen::widget::GenerationTracker;
use silkscreen::{EditorState, EditorWidget};

/// The scale's depth, in dB.
pub const DEPTH_DB: f32 = 24.0;
/// Segments a bar, each 1 dB.
const SEGMENTS: u16 = 24;
const GAP: f32 = 1.0;

/// The widget: the reading it last saw.
pub struct GainReduction {
    control: ControlId,
    reading: MeterReading,
    seen: GenerationTracker,
}

impl GainReduction {
    /// For the meter control `control`, whose source is the engine's
    /// gain-reduction meter.
    #[must_use]
    pub fn new(control: ControlId) -> Self {
        Self {
            control,
            reading: MeterReading::default(),
            seen: GenerationTracker::new(),
        }
    }
}

/// How many segments `db` of reduction lights.
#[must_use]
pub fn lit(db: f32) -> u16 {
    if db.is_nan() || db <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = (db / DEPTH_DB * f32::from(SEGMENTS)).ceil() as u16;
    n.min(SEGMENTS)
}

impl EditorWidget for GainReduction {
    fn update(&mut self, state: &EditorState) -> bool {
        let Some((reading, generation)) = state.meter_reading(self.control) else {
            return false;
        };
        if !self.seen.is_new(generation) {
            return false;
        }
        self.reading = reading;
        true
    }

    fn draw(&self, canvas: &mut PixmapMut<'_>, rect: Rect, transform: Transform, _: &WidgetState) {
        // Amber, as the meters' and the pads' (ticket 0048).
        let [red, green, blue] = crate::pad::UNHEARD;
        let lit_colour = Color::from_rgba8(red, green, blue, 0xff);
        let unlit_colour = Color::from_rgba8(0x1c, 0x19, 0x12, 0xff);
        let bar_w = (rect.w - GAP) / 2.0;
        let seg_h = (rect.h - GAP * f32::from(SEGMENTS - 1)) / f32::from(SEGMENTS);
        let mut paint = Paint {
            anti_alias: true,
            ..Paint::default()
        };
        for bar in 0..2 {
            let depth = if bar < self.reading.channels {
                lit(self.reading.level_db[bar])
            } else {
                0
            };
            #[allow(clippy::cast_precision_loss)]
            let x = rect.x + bar as f32 * (bar_w + GAP);
            for i in 0..SEGMENTS {
                paint.set_color(if i < depth { lit_colour } else { unlit_colour });
                let y = rect.y + f32::from(i) * (seg_h + GAP);
                if let Some(seg) = tiny_skia::Rect::from_xywh(x, y, bar_w, seg_h) {
                    canvas.fill_rect(seg, &paint, transform, None);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_light_from_the_top_by_the_db() {
        assert_eq!(lit(f32::NEG_INFINITY), 0);
        assert_eq!(lit(0.0), 0);
        assert_eq!(lit(0.1), 1);
        assert_eq!(lit(3.0), 3);
        assert_eq!(lit(3.5), 4);
        assert_eq!(lit(30.0), SEGMENTS);
    }
}
