//! The machine's Kit (ADR 0002 §2): choosing a year sets the global Kit
//! and every voice's Kit to it, as one undo step, so the whole machine
//! moves to that year. A voice's own Kit can then be changed alone.

use silkscreen::core::{ControlEvent, ControlKind, ControlSpec, Layout, Rect, WidgetState};
use silkscreen::list::ROW_H;
use silkscreen::model::{Edit, Model, UiRequest};
use silkscreen::{Binding, ControlId, EditorState, List, Panel, ParamIndex, ParamSpec, Reply};
use vxn3_params::def::{DEFAULT_KIT, YEARS};
use vxn3_params::{Global, Param, Voice, VoiceParam};

/// The global Kit and each voice's, in that order.
fn kits() -> impl Iterator<Item = ParamIndex> {
    std::iter::once(Param::Global(Global::Kit))
        .chain(
            Voice::ALL
                .into_iter()
                .map(|v| Param::Voice(v, VoiceParam::Kit)),
        )
        .map(|p| p.index().expect("every Kit is a parameter"))
}

/// Set the machine and every voice to kit `position`, as one undo step.
pub fn set_all(edit: &mut Edit<'_>, position: usize) {
    #[allow(clippy::cast_precision_loss)]
    let value = position.min(YEARS.len() - 1) as f32;
    edit.group(|e| {
        for p in kits() {
            e.begin(p);
            e.set(p, value);
            e.end(p);
        }
    });
}

/// The machine Kit's drop-down: a press opens [`kit_list`] (registered
/// with `EditorState::set_panel`), the wheel steps the year, and
/// Cmd-click returns to the default kit; each sets every voice too.
#[derive(Debug)]
pub struct MachineKit {
    param: [ParamIndex; 1],
    control: Option<ControlId>,
}

impl MachineKit {
    /// The binding, on `param`: the global Kit's index.
    #[must_use]
    pub fn new(param: ParamIndex) -> Self {
        Self {
            param: [param],
            control: None,
        }
    }
}

impl Binding for MachineKit {
    fn on_event(&mut self, event: &ControlEvent, edit: &mut Edit<'_>) {
        let now = edit.get(self.param[0]);
        match event {
            ControlEvent::Click { mods, .. } if mods.cmd => set_all(edit, DEFAULT_KIT),
            ControlEvent::Click { .. } => {
                if let Some(control) = self.control {
                    edit.request(UiRequest::Panel { control });
                }
            }
            // Up is the previous year, as in the list.
            ControlEvent::Wheel { delta, .. } if delta.y != 0.0 => {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    clippy::cast_precision_loss
                )]
                let next = (now - delta.y.signum()).clamp(0.0, (YEARS.len() - 1) as f32) as usize;
                set_all(edit, next);
            }
            _ => {}
        }
    }

    fn display(&self, model: &Model) -> WidgetState {
        #[allow(clippy::cast_possible_truncation)]
        WidgetState::stepped(model.get_normalized(self.param[0]), YEARS.len() as u16)
    }

    fn params(&self) -> &[ParamIndex] {
        &self.param
    }

    fn describe(&self, model: &Model) -> Option<String> {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let year = YEARS[(model.get(self.param[0]).round() as usize).min(YEARS.len() - 1)];
        Some(format!("Kit: {year}, every voice (each can differ)"))
    }

    fn attach(&mut self, control: &ControlSpec, _: &[ParamSpec], _: &Layout) -> Result<(), String> {
        if control.kind == ControlKind::DropDown {
            self.control = Some(control.id);
            Ok(())
        } else {
            Err("uses MachineKit, which needs a dropdown.* control".into())
        }
    }
}

/// The list of years under the machine Kit's control, whose param is
/// `param`: a choice sets every Kit (`set_all`).
pub fn kit_list(control: ControlId, param: ParamIndex) -> impl Fn(&EditorState) -> Box<dyn Panel> {
    move |state| {
        let field = state.layout().control(control).rect;
        let window = state.layout().size;
        #[allow(clippy::cast_precision_loss)]
        let h = YEARS.len() as f32 * ROW_H + 6.0;
        let w = field.w.max(64.0);
        let x = field.x.min(window.w - 2.0 - w);
        // Under the field if it fits in the window, else above it.
        let below = field.bottom() + 2.0;
        let y = if below + h <= window.h - 2.0 {
            below
        } else {
            (field.y - 2.0 - h).max(2.0)
        };
        let rect = Rect::new(x, y, w, h);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let current = state.model().get(param) as usize;
        let items = YEARS.iter().map(|y| (*y).to_owned()).collect();
        Box::new(
            List::new(rect, items, |i, state| {
                state.edit(|e| set_all(e, i));
                Reply::Close
            })
            .with_selected(current),
        )
    }
}
