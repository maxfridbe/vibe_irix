//! Motif arrow-ended scrollbars over egui's wheel/touch scrolling and clipping.
mod both;
use crate::widgets::{FACE, LIGHT, SHADOW, bevel, control_height};
use bevy_egui::egui::*;
pub use both::both_pane;

/// Pane metrics are logical pixels and scale with the rest of the shell.
pub const PANE_MARGIN: f32 = 1.;
pub const PANE_STROKE: f32 = 1.;
const CONTENT_PADDING: f32 = 6.;
const RAIL_GAP: f32 = 1.;

#[derive(Clone, Copy, Default)]
pub enum RailSide {
    Left,
    #[default]
    Right,
}
#[derive(Clone, Copy)]
pub struct PaneStyle {
    pub rail: RailSide,
    pub content_padding: f32,
    pub stick_to_bottom: bool,
}
impl Default for PaneStyle {
    fn default() -> Self {
        Self {
            rail: RailSide::Right,
            content_padding: CONTENT_PADDING,
            stick_to_bottom: false,
        }
    }
}

pub fn vertical<R>(ui: &mut Ui, id: Id, height: f32, content: impl FnOnce(&mut Ui) -> R) -> R {
    vertical_pane(ui, id, height, ui.visuals().extreme_bg_color, content)
}

pub fn vertical_pane<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    background: Color32,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    styled_pane(ui, id, height, background, PaneStyle::default(), content)
}

pub fn styled_pane<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    background: Color32,
    style: PaneStyle,
    content: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width().max(1.);
    let height = height.max(1.);
    let rail_width = if control_height(ui) >= 44. { 32. } else { 18. };
    let (outer, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let body = Rect::from_min_size(
        outer.min
            + vec2(
                if matches!(style.rail, RailSide::Left) {
                    rail_width + RAIL_GAP
                } else {
                    0.
                },
                0.,
            ),
        vec2((width - rail_width - RAIL_GAP).max(1.), height),
    );
    bevel(ui.painter(), body, background, true);
    let viewport = body.shrink2(vec2(
        2_f32.min(body.width() / 4.),
        2_f32.min(body.height() / 4.),
    ));
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(viewport));
    child.set_clip_rect(viewport.intersect(ui.clip_rect()));
    let mut output = ScrollArea::vertical()
        .id_salt(id)
        .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .stick_to_bottom(style.stick_to_bottom)
        .max_height(viewport.height().max(1.))
        .min_scrolled_height(viewport.height().max(1.))
        .show(&mut child, |ui| {
            Frame::none()
                .inner_margin(style.content_padding)
                .show(ui, content)
                .inner
        });
    let rail = match style.rail {
        RailSide::Left => Rect::from_min_size(outer.min, vec2(rail_width, height)),
        RailSide::Right => {
            Rect::from_min_max(pos2(body.right() + RAIL_GAP, outer.top()), outer.max)
        }
    };
    let arrow_height = if control_height(ui) >= 44. {
        44.
    } else {
        rail_width
    }
    .min(height / 3.);
    let up = Rect::from_min_size(rail.min, vec2(rail.width(), arrow_height));
    let down = Rect::from_min_size(rail.left_bottom() - vec2(0., arrow_height), up.size());
    let track = Rect::from_min_max(up.left_bottom(), down.right_top())
        .shrink2(vec2(0., (height / 12.).min(1.)));
    let max_offset = (output.content_size.y - output.inner_rect.height()).max(0.);
    let before = output.state.offset.y;
    let mut offset = before;
    bevel(ui.painter(), rail, Color32::from_gray(123), true);
    let track_click = ui.interact(track, id.with("track"), Sense::click());
    let thumb_height = (track.height() * output.inner_rect.height()
        / output.content_size.y.max(1.))
    .clamp(control_height(ui).min(track.height()), track.height());
    let travel = (track.height() - thumb_height).max(0.);
    let thumb = Rect::from_min_size(
        track.min
            + vec2(
                1.,
                if max_offset > 0. {
                    offset / max_offset * travel
                } else {
                    0.
                },
            ),
        vec2((track.width() - 2.).max(1.), thumb_height),
    );
    let drag = ui.interact(thumb, id.with("thumb"), Sense::click_and_drag());
    if max_offset > 0. {
        if drag.dragged() && travel > 0. {
            offset += drag.drag_delta().y * max_offset / travel;
        }
        let pages = repeat_pulses(ui, &track_click);
        if pages > 0
            && let Some(p) = track_click.interact_pointer_pos()
        {
            let direction = if p.y < thumb.top() {
                -1.
            } else if p.y > thumb.bottom() {
                1.
            } else {
                0.
            };
            offset += direction * output.inner_rect.height() * 0.9 * pages as f32;
        }
    }
    bevel(
        ui.painter(),
        thumb,
        Color32::from_gray(185),
        drag.is_pointer_button_down_on(),
    );
    for y in [-3., 0., 3.] {
        ui.painter().line_segment(
            [thumb.center() + vec2(-5., y), thumb.center() + vec2(5., y)],
            Stroke::new(1.0_f32, SHADOW),
        );
        ui.painter().line_segment(
            [
                thumb.center() + vec2(-5., y + 1.),
                thumb.center() + vec2(5., y + 1.),
            ],
            Stroke::new(1.0_f32, LIGHT),
        );
    }
    for (rect, direction, label) in [(up, -1., "Scroll up"), (down, 1., "Scroll down")] {
        let response = ui.interact(
            rect,
            id.with(label),
            if max_offset > 0. {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, max_offset > 0., label));
        bevel(
            ui.painter(),
            rect,
            FACE,
            response.is_pointer_button_down_on(),
        );
        paint_arrow(
            ui.painter(),
            rect,
            direction,
            response.is_pointer_button_down_on(),
            max_offset > 0.,
        );
        offset += direction * 28. * repeat_pulses(ui, &response) as f32;
    }
    offset = offset.clamp(0., max_offset);
    if offset != before {
        output.state.offset.y = offset;
        output.state.store(ui.ctx(), output.id);
        ui.ctx().request_repaint();
    }
    output.inner
}

/// Motif buttons act on press, then repeat after a short delay. State belongs to
/// the control ID, so release/cancel cannot leave a timer running in another pane.
fn repeat_pulses(ui: &Ui, response: &Response) -> usize {
    let id = response.id.with("repeat");
    let now = ui.input(|i| i.time);
    let deadline = ui.data(|d| d.get_temp::<f64>(id));
    if !response.is_pointer_button_down_on() {
        ui.data_mut(|d| d.remove::<f64>(id));
        return usize::from(deadline.is_none() && response.clicked());
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(16));
    let Some(deadline) = deadline else {
        ui.data_mut(|d| d.insert_temp(id, now + 0.35));
        return 1;
    };
    if now < deadline || !response.contains_pointer() {
        return 0;
    }
    let pulses = (1 + ((now - deadline) / 0.055) as usize).min(4);
    ui.data_mut(|d| d.insert_temp(id, now + 0.055));
    pulses
}

fn paint_arrow(painter: &Painter, rect: Rect, direction: f32, pressed: bool, enabled: bool) {
    let c = rect.center() + Vec2::splat(if pressed { 1. } else { 0. });
    let points = [
        c + vec2(0., direction * 5.),
        c + vec2(-5., -direction * 4.),
        c + vec2(5., -direction * 4.),
    ];
    painter.add(Shape::convex_polygon(
        points.to_vec(),
        if enabled {
            Color32::from_gray(145)
        } else {
            FACE
        },
        Stroke::NONE,
    ));
    let (light, shadow) = if pressed {
        (SHADOW, LIGHT)
    } else {
        (LIGHT, SHADOW)
    };
    painter.line_segment([points[0], points[1]], Stroke::new(1.0_f32, light));
    painter.line_segment([points[1], points[2]], Stroke::new(1.0_f32, shadow));
    painter.line_segment([points[2], points[0]], Stroke::new(1.0_f32, shadow));
}
