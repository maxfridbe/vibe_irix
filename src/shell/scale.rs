//! Desktop scale scrubbing uses physical pointer coordinates so scaling the
//! control itself cannot feed back into its drag distance.
use crate::{
    model::{MAX_UI_SCALE, MIN_UI_SCALE},
    widgets::{FACE, INK, bevel, control_height},
};
use bevy_egui::egui::*;

pub(super) fn control(ui: &mut Ui, scale: &mut f32) {
    if step_button(ui, "−").clicked() {
        *scale = (*scale - 0.05).max(MIN_UI_SCALE);
    }
    let id = Id::new("desktop-scale");
    let state_id = id.with("drag-origin");
    let (_, rect) = ui.allocate_space(vec2(62., control_height(ui)));
    let response = ui.interact(rect, id, Sense::click_and_drag());
    // Only fresh pointer events represent motion. A cached logical position
    // multiplied by a new scale would invent movement while the pointer rests.
    let physical_pointer = ui.input(|input| {
        input.events.iter().rev().find_map(|event| match event {
            Event::PointerMoved(p) | Event::PointerButton { pos: p, .. } => {
                Some(p.x * input.pixels_per_point())
            }
            _ => None,
        })
    });
    let pressed_pointer = ui.input(|input| {
        input.events.iter().find_map(|event| match event {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                ..
            } => Some(pos.x * input.pixels_per_point()),
            _ => None,
        })
    });
    let mut origin = ui.data(|data| data.get_temp::<(f32, f32)>(state_id));
    if (response.is_pointer_button_down_on()
        || (response.contains_pointer() && ui.input(|i| i.pointer.primary_pressed())))
        && origin.is_none()
        && let Some(x) = pressed_pointer.or(physical_pointer)
    {
        origin = Some((x, *scale));
        ui.data_mut(|data| data.insert_temp(state_id, (x, *scale)));
    }
    if (response.dragged() || response.drag_stopped())
        && let (Some((start_x, start_scale)), Some(x)) = (origin, physical_pointer)
    {
        *scale = ((start_scale + (x - start_x) * 0.005).clamp(MIN_UI_SCALE, MAX_UI_SCALE) * 1000.)
            .round()
            / 1000.;
        ui.ctx().request_repaint();
    }
    if !ui.input(|input| input.pointer.primary_down()) {
        ui.data_mut(|data| data.remove::<(f32, f32)>(state_id));
    }
    response.widget_info(|| {
        WidgetInfo::slider(ui.is_enabled(), (*scale * 100.) as f64, "Desktop scale")
    });
    bevel(
        ui.painter(),
        rect,
        FACE,
        response.is_pointer_button_down_on(),
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        format!("{:.0}%", *scale * 100.),
        FontId::proportional(14.),
        INK,
    );
    response.on_hover_cursor(CursorIcon::ResizeHorizontal);
    if step_button(ui, "+").clicked() {
        *scale = (*scale + 0.05).min(MAX_UI_SCALE);
    }
}

fn step_button(ui: &mut Ui, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(24., control_height(ui)), Sense::click());
    bevel(
        ui.painter(),
        rect,
        FACE,
        response.is_pointer_button_down_on(),
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(14.),
        INK,
    );
    response.on_hover_text(if label == "+" {
        "Increase desktop scale"
    } else {
        "Decrease desktop scale"
    })
}
