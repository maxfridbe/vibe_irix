//! Recessed Motif thumbwheels shared by icon sizing and SVG magnification.
use super::*;
struct WheelSpec<'a> {
    id: Id,
    reset_id: Id,
    range: std::ops::RangeInclusive<f32>,
    drag_step: f32,
    scroll_step: f32,
    reset: f32,
    label: &'a str,
}
/// Icon sizing retains its established linear scale and reset to 50 pixels.
pub fn vertical_thumbwheel(ui: &mut Ui, value: &mut f32, height: f32) {
    wheel(
        ui,
        value,
        height,
        WheelSpec {
            id: ui.id().with("vertical-icon-zoom"),
            reset_id: ui.id().with("vertical-icon-reset"),
            range: 28. ..=128.,
            drag_step: 0.5,
            scroll_step: 2.,
            reset: 50.,
            label: "Icon size",
        },
    );
}
/// Logarithmic image zoom: equal wheel travel gives equal magnification ratios.
/// Reset returns to 1:1. The returned response reports wheel and reset changes.
pub fn zoom_wheel(ui: &mut Ui, id: Id, zoom: &mut f32, height: f32) -> Response {
    let mut turns = zoom.clamp(0.05, 16.).log2();
    let response = wheel(
        ui,
        &mut turns,
        height,
        WheelSpec {
            id,
            reset_id: id.with("reset"),
            range: 0.05_f32.log2()..=4.,
            drag_step: 0.01,
            scroll_step: 0.1,
            reset: 0.,
            label: "Image zoom",
        },
    );
    if response.changed() {
        *zoom = turns.exp2();
    }
    response
}
fn wheel(ui: &mut Ui, value: &mut f32, height: f32, spec: WheelSpec<'_>) -> Response {
    let width = control_height(ui);
    let (outer, _) = ui.allocate_exact_size(vec2(width, height.max(1.)), Sense::hover());
    let reset_height = width.min(outer.height() / 3.);
    let wheel = Rect::from_min_max(
        outer.min,
        outer.right_bottom() - vec2(0., reset_height + 4.),
    );
    let reset = Rect::from_min_max(pos2(outer.left(), wheel.bottom() + 4.), outer.max);
    let mut response = ui.interact(wheel, spec.id, Sense::click_and_drag());
    let before = *value;
    if response.dragged() {
        *value -= response.drag_delta().y * spec.drag_step;
    }
    if response.hovered() && !ui.input(|i| i.modifiers.ctrl || i.modifiers.command) {
        let scroll = ui.input_mut(|i| {
            let delta = i.raw_scroll_delta.y;
            i.raw_scroll_delta = Vec2::ZERO;
            i.smooth_scroll_delta = Vec2::ZERO;
            delta
        });
        if scroll != 0. {
            *value += scroll.signum() * spec.scroll_step;
        }
    }
    if response.has_focus() {
        *value += arrow_step(ui, spec.scroll_step * 0.5);
    }
    *value = value.clamp(*spec.range.start(), *spec.range.end());
    let rotation =
        ui.ctx()
            .animate_value_with_time(spec.id.with("rotation"), *value / spec.drag_step, 0.09);
    paint(ui, wheel, rotation, false);
    focus_ring(ui, &response, wheel);
    let reset_response = ui.interact(reset, spec.reset_id, Sense::click());
    paint_reset(ui, reset, reset_response.is_pointer_button_down_on());
    if reset_response.clicked() {
        *value = spec.reset;
    }
    if *value != before {
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *value as f64, spec.label));
    reset_response.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::Button,
            ui.is_enabled(),
            format!("Reset {}", spec.label),
        )
    });
    reset_response.on_hover_text("Reset to the original size");
    response.on_hover_text("Drag up/down, scroll, or use arrow keys")
}
pub(super) fn paint_reset(ui: &Ui, rect: Rect, pressed: bool) {
    bevel(ui.painter(), rect, FACE, pressed);
    let mark = Rect::from_center_size(rect.center(), vec2(10., 10.));
    bevel(ui.painter(), mark, FACE, true);
    ui.painter()
        .rect_stroke(mark.shrink(3.), 0., Stroke::new(1.0_f32, INK));
}

pub(crate) fn paint_horizontal(ui: &Ui, frame: Rect, rotation: f32) {
    paint(ui, frame, rotation, true);
}
fn paint(ui: &Ui, frame: Rect, rotation: f32, horizontal: bool) {
    bevel(ui.painter(), frame, FACE, true);
    let thickness: f32 = if control_height(ui) >= 44. { 20. } else { 12. };
    let size = if horizontal {
        vec2((frame.width() - 6.).max(1.), thickness.min(frame.height()))
    } else {
        vec2(thickness.min(frame.width()), (frame.height() - 6.).max(1.))
    };
    let drum = Rect::from_center_size(frame.center(), size);
    ui.painter()
        .rect_filled(drum.expand(1.), 0., Color32::from_gray(40));
    let painter = ui.painter().with_clip_rect(drum.intersect(ui.clip_rect()));
    let (length, breadth) = if horizontal {
        (drum.width(), drum.height())
    } else {
        (drum.height(), drum.width())
    };
    let point = |along: f32, across: f32| {
        drum.min
            + if horizontal {
                vec2(along, across)
            } else {
                vec2(across, along)
            }
    };
    let radius = length * 0.5;
    for row in 0..length.ceil() as usize {
        let along = row as f32;
        let t = ((along - radius) / radius).clamp(-1., 1.);
        let shade = (64. + 120. * (1. - t * t).sqrt()) as u8;
        painter.line_segment(
            [point(along, 0.), point(along, breadth)],
            Stroke::new(1.0_f32, Color32::from_gray(shade)),
        );
    }
    let spacing = std::f32::consts::PI / 30.;
    let phase = (rotation * 0.025).rem_euclid(spacing);
    for rib in -16..=16 {
        let angle = rib as f32 * spacing + phase;
        if angle.abs() > std::f32::consts::FRAC_PI_2 {
            continue;
        }
        let along = radius + angle.sin() * radius;
        let brightness = angle.cos().max(0.);
        painter.line_segment(
            [point(along, 1.), point(along, breadth - 1.)],
            Stroke::new(1.0_f32, Color32::from_gray((76. + 156. * brightness) as u8)),
        );
        painter.line_segment(
            [point(along + 1., 1.), point(along + 1., breadth - 1.)],
            Stroke::new(1.0_f32, Color32::from_gray((48. + 50. * brightness) as u8)),
        );
    }
}
