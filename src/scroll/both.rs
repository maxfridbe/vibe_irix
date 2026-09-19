//! A finite, two-axis viewport with persistent Motif rails and touch panning.
use super::*;

pub fn both_pane<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    background: Color32,
    content: impl FnOnce(&mut Ui, Vec2, bool) -> R,
) -> R {
    let rail_width = if control_height(ui) >= 44. { 32. } else { 18. };
    let (outer, _) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.), height.max(40.)),
        Sense::hover(),
    );
    let body = Rect::from_min_max(outer.min, outer.max - Vec2::splat(rail_width + RAIL_GAP));
    bevel(ui.painter(), body, background, true);
    let viewport = body.shrink(2.);
    let pixels_per_point = ui.ctx().pixels_per_point();
    let panning = ui.input(|i| {
        i.has_touch_screen()
            && i.pointer.primary_down()
            && i.pointer.press_origin().is_some_and(|origin| {
                viewport.contains(origin)
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| p.distance(origin) * pixels_per_point > 8.)
            })
    });
    let mut child = ui.new_child(UiBuilder::new().id_salt(id).max_rect(viewport));
    child.set_clip_rect(viewport.intersect(ui.clip_rect()));
    let mut output = ScrollArea::both()
        .id_salt(id)
        .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .drag_to_scroll(false)
        .max_width(viewport.width().max(1.))
        .max_height(viewport.height().max(1.))
        .min_scrolled_height(viewport.height().max(1.))
        .show(&mut child, |ui| content(ui, viewport.size(), panning));
    let before = output.state.offset;
    let mut offset = before;
    // Register after the text widget: touch drags pan even when the caret has focus.
    // This response only takes drags; taps still position the caret underneath it.
    if ui.input(|i| i.has_touch_screen()) {
        let pan = ui.interact(viewport, id.with("pan"), Sense::drag());
        // The first touch can arrive before egui has registered the touch-only
        // drag response. Use the already thresholded gesture delta in that case.
        // A nested pane claims the frame first, preventing its parent from panning.
        let frame = ui.input(|i| i.time);
        let claim = Id::new("touch-scroll-frame-owner");
        let claimed = ui.data(|data| data.get_temp::<f64>(claim)) == Some(frame);
        if !claimed && panning && ui.rect_contains_pointer(viewport) {
            offset -= if pan.dragged() {
                pan.drag_delta()
            } else {
                ui.input(|i| i.pointer.delta())
            };
            ui.data_mut(|data| data.insert_temp(claim, frame));
        }
    }
    let vertical = Rect::from_min_max(
        pos2(body.right() + RAIL_GAP, outer.top()),
        pos2(outer.right(), body.bottom()),
    );
    let horizontal = Rect::from_min_max(
        pos2(outer.left(), body.bottom() + RAIL_GAP),
        pos2(body.right(), outer.bottom()),
    );
    offset.y = rail(
        ui,
        vertical,
        id.with("vertical"),
        1,
        offset.y,
        output.content_size.y,
        output.inner_rect.height(),
    );
    offset.x = rail(
        ui,
        horizontal,
        id.with("horizontal"),
        0,
        offset.x,
        output.content_size.x,
        output.inner_rect.width(),
    );
    if offset != before {
        output.state.offset = offset;
        output.state.store(ui.ctx(), output.id);
        ui.ctx().request_repaint();
    }
    // Stable diagnostic ID for interaction tests and accessibility tools.
    ui.data_mut(|data| data.insert_temp(id.with("offset"), offset));
    output.inner
}

fn rail(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    axis: usize,
    mut offset: f32,
    content: f32,
    visible: f32,
) -> f32 {
    let max_offset = (content - visible).max(0.);
    offset = offset.clamp(0., max_offset);
    let length = rect.size()[axis];
    let cross = rect.size()[1 - axis];
    let arrow = (if control_height(ui) >= 44. {
        44.
    } else {
        cross
    })
    .min(length / 3.);
    let point = |along: f32, across: f32| {
        if axis == 0 {
            rect.min + vec2(along, across)
        } else {
            rect.min + vec2(across, along)
        }
    };
    let segment = |start: f32, end: f32| Rect::from_min_max(point(start, 0.), point(end, cross));
    let track = segment(arrow, length - arrow);
    let extent = (track.size()[axis] * visible / content.max(1.)).clamp(
        control_height(ui).min(track.size()[axis]),
        track.size()[axis],
    );
    let travel = (track.size()[axis] - extent).max(0.);
    let at = if max_offset > 0. {
        offset / max_offset * travel
    } else {
        0.
    };
    let thumb = segment(arrow + at, arrow + at + extent).shrink2(if axis == 0 {
        vec2(0., 1.)
    } else {
        vec2(1., 0.)
    });
    bevel(ui.painter(), rect, Color32::from_gray(123), true);
    let page = ui.interact(track, id.with("track"), Sense::click());
    let drag = ui.interact(thumb, id.with("thumb"), Sense::click_and_drag());
    if max_offset > 0. {
        if drag.dragged() && travel > 0. {
            offset += drag.drag_delta()[axis] * max_offset / travel;
        }
        if let Some(pos) = page.interact_pointer_pos() {
            let direction = if pos[axis] < thumb.min[axis] {
                -1.
            } else if pos[axis] > thumb.max[axis] {
                1.
            } else {
                0.
            };
            offset += direction * visible * 0.9 * repeat_pulses(ui, &page) as f32;
        }
    }
    bevel(
        ui.painter(),
        thumb,
        Color32::from_gray(185),
        drag.is_pointer_button_down_on(),
    );
    for delta in [-3., 0., 3.] {
        let (a, b) = if axis == 0 {
            (vec2(delta, -5.), vec2(delta, 5.))
        } else {
            (vec2(-5., delta), vec2(5., delta))
        };
        ui.painter().line_segment(
            [thumb.center() + a, thumb.center() + b],
            Stroke::new(1_f32, SHADOW),
        );
    }
    for (button, direction, name) in [
        (segment(0., arrow), -1., "back"),
        (segment(length - arrow, length), 1., "forward"),
    ] {
        let response = ui.interact(
            button,
            id.with(name),
            if max_offset > 0. {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        bevel(
            ui.painter(),
            button,
            FACE,
            response.is_pointer_button_down_on(),
        );
        let center = button.center();
        let points = if axis == 0 {
            [
                center + vec2(direction * 5., 0.),
                center + vec2(-direction * 4., -5.),
                center + vec2(-direction * 4., 5.),
            ]
        } else {
            [
                center + vec2(0., direction * 5.),
                center + vec2(-5., -direction * 4.),
                center + vec2(5., -direction * 4.),
            ]
        };
        ui.painter().add(Shape::convex_polygon(
            points.to_vec(),
            if max_offset > 0. { SHADOW } else { FACE },
            Stroke::new(1_f32, LIGHT),
        ));
        offset += direction * 28. * repeat_pulses(ui, &response) as f32;
    }
    offset.clamp(0., max_offset)
}
