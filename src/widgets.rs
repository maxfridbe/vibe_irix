use bevy_egui::egui::*;
pub const FACE: Color32 = Color32::from_gray(192);
pub const LIGHT: Color32 = Color32::from_gray(232);
pub const SHADOW: Color32 = Color32::from_gray(96);
pub const INK: Color32 = Color32::from_rgb(20, 20, 24);
pub const DIRECTORY: Color32 = Color32::from_rgb(160, 187, 188);
pub const CATALOG: Color32 = Color32::from_rgb(132, 172, 190);
pub fn bevel(p: &Painter, r: Rect, fill: Color32, down: bool) {
    p.rect_filled(r, 0., fill);
    let (a, b) = if down {
        (SHADOW, LIGHT)
    } else {
        (LIGHT, SHADOW)
    };
    p.line_segment([r.left_bottom(), r.left_top()], Stroke::new(1.0_f32, a));
    p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0_f32, a));
    p.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1.0_f32, b));
    p.line_segment([r.right_bottom(), r.left_bottom()], Stroke::new(1.0_f32, b));
    let inner = r.shrink(1.);
    p.rect_stroke(
        inner,
        0.,
        Stroke::new(
            1.0_f32,
            if down {
                Color32::from_gray(140)
            } else {
                Color32::from_gray(201)
            },
        ),
    );
}
pub fn control_height(ui: &Ui) -> f32 {
    ui.spacing().interact_size.y.max(25.)
}
pub fn button(ui: &mut Ui, label: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(label.into(), FontId::proportional(14.), INK);
    let (r, response) = ui.allocate_exact_size(
        vec2(
            (galley.size().x + 20.).max(control_height(ui)),
            control_height(ui),
        ),
        Sense::click(),
    );
    bevel(
        ui.painter(),
        r,
        if response.hovered() {
            Color32::from_gray(202)
        } else {
            FACE
        },
        response.is_pointer_button_down_on(),
    );
    ui.painter()
        .galley(r.center() - galley.size() * 0.5, galley, INK);
    if response.has_focus() {
        ui.painter()
            .rect_stroke(r.shrink(3.), 0., Stroke::new(1.0_f32, INK));
    }
    response
}
/// A full-width menu row; hover/focus supplies the bevel, not a separate button box.
pub fn menu_item(ui: &mut Ui, label: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width().max(235.), control_height(ui)),
        Sense::click(),
    );
    if response.hovered() || response.has_focus() {
        bevel(
            ui.painter(),
            rect,
            FACE,
            response.is_pointer_button_down_on(),
        );
    }
    ui.painter().text(
        rect.left_center() + vec2(10., 0.),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.),
        INK,
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    response
}

/// Traditional engraved thumbwheel with a factory-size reset button.
/// Hover alone must not mutate the value; handled wheel events do not scroll parents.
pub fn thumbwheel(ui: &mut Ui, value: &mut f32, range: std::ops::RangeInclusive<f32>, label: &str) {
    ui.horizontal(|ui| {
        let (r, mut response) =
            ui.allocate_exact_size(vec2(132., control_height(ui)), Sense::click_and_drag());
        let before = *value;
        let low = *range.start();
        let high = *range.end();
        if response.dragged() {
            *value += response.drag_delta().x * (high - low) / 250.;
        }
        if response.hovered() {
            let scroll = ui.input_mut(|i| {
                let scroll = i.raw_scroll_delta.y;
                if scroll != 0. {
                    i.raw_scroll_delta = Vec2::ZERO;
                    i.smooth_scroll_delta = Vec2::ZERO;
                }
                scroll
            });
            if scroll != 0. {
                *value += scroll.signum() * (high - low) / 50.;
            }
        }
        if response.has_focus() {
            *value += arrow_step(ui, 1.);
        }
        *value = value.clamp(low, high);
        if *value != before {
            response.mark_changed();
        }
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *value as f64, label));
        let rotation = ui
            .ctx()
            .animate_value_with_time(response.id.with("rotation"), *value, 0.09);
        wheel::paint_horizontal(ui, r, rotation * 2.);
        focus_ring(ui, &response, r);
        response.on_hover_text("Drag, scroll, or use arrow keys to resize icons");
        let (reset, reset_response) =
            ui.allocate_exact_size(vec2(control_height(ui), control_height(ui)), Sense::click());
        wheel::paint_reset(ui, reset, reset_response.is_pointer_button_down_on());
        if reset_response.clicked() {
            *value = 50f32.clamp(low, high);
        }
        reset_response.on_hover_text("Reset to 50 pixels");
        ui.label(format!("{label} {:.0}", *value));
    });
}
fn focus_ring(ui: &Ui, response: &Response, rect: Rect) {
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect.shrink(3.), 0., Stroke::new(1.0_f32, INK));
    }
}
fn arrow_step(ui: &Ui, step: f32) -> f32 {
    ui.input_mut(|i| {
        let up = i.consume_key(Modifiers::NONE, Key::ArrowRight)
            || i.consume_key(Modifiers::NONE, Key::ArrowUp);
        let down = i.consume_key(Modifiers::NONE, Key::ArrowLeft)
            || i.consume_key(Modifiers::NONE, Key::ArrowDown);
        (i32::from(up) - i32::from(down)) as f32 * step
    })
}
/// A recessed track and sculpted rectangular thumb in logical coordinates.
pub fn slider(
    ui: &mut Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    label: &str,
) -> Response {
    ui.horizontal(|ui| {
        let before = *value;
        let low = *range.start();
        let high = *range.end();
        let (r, mut response) =
            ui.allocate_exact_size(vec2(175., control_height(ui)), Sense::click_and_drag());
        let travel = r.shrink2(vec2(10., 0.));
        if (response.clicked() || response.dragged())
            && let Some(p) = response.interact_pointer_pos()
        {
            *value = low + (p.x - travel.left()) / travel.width() * (high - low);
        }
        if response.has_focus() {
            *value += arrow_step(ui, step);
        }
        // Displaying the slider must not quantize keyboard/trackpad zoom.
        // Snap only changes made through this control itself.
        if *value != before {
            *value = (low + ((*value - low) / step).round() * step).clamp(low, high);
        }
        if *value != before {
            response.mark_changed();
        }
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), *value as f64, label));
        let track = Rect::from_center_size(r.center(), vec2(r.width(), 7.));
        bevel(ui.painter(), track, Color32::from_gray(136), true);
        let x = travel.left() + (*value - low) / (high - low) * travel.width();
        let thumb = Rect::from_center_size(
            pos2(x, r.center().y),
            vec2(control_height(ui) - 6., control_height(ui) - 2.),
        );
        bevel(
            ui.painter(),
            thumb,
            FACE,
            response.is_pointer_button_down_on(),
        );
        ui.painter().line_segment(
            [
                thumb.center_top() + vec2(0., 5.),
                thumb.center_bottom() - vec2(0., 5.),
            ],
            Stroke::new(1.0_f32, SHADOW),
        );
        focus_ring(ui, &response, thumb);
        ui.label(format!("{label} {:.0}%", *value * 100.));
        response
    })
    .inner
}
pub fn checkbox(ui: &mut Ui, value: &mut bool, label: &str) -> Response {
    let text = ui
        .painter()
        .layout_no_wrap(label.into(), FontId::proportional(14.), INK);
    let (r, mut response) = ui.allocate_exact_size(
        vec2(text.size().x + 27., control_height(ui)),
        Sense::click(),
    );
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response
        .widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), *value, label));
    let box_rect = Rect::from_min_size(pos2(r.left(), r.center().y - 8.), vec2(16., 16.));
    bevel(ui.painter(), box_rect, FACE, true);
    if *value {
        ui.painter().add(Shape::line(
            vec![
                box_rect.min + vec2(3., 8.),
                box_rect.min + vec2(7., 12.),
                box_rect.min + vec2(14., 2.),
            ],
            Stroke::new(2.0_f32, Color32::from_rgb(195, 34, 41)),
        ));
    }
    ui.painter().galley(
        pos2(r.left() + 24., r.center().y - text.size().y / 2.),
        text,
        INK,
    );
    focus_ring(ui, &response, r);
    response
}
pub fn radio(ui: &mut Ui, selected: bool, label: &str) -> Response {
    let text = ui
        .painter()
        .layout_no_wrap(label.into(), FontId::proportional(14.), INK);
    let (r, response) = ui.allocate_exact_size(
        vec2(text.size().x + 26., control_height(ui)),
        Sense::click(),
    );
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::RadioButton, ui.is_enabled(), selected, label)
    });
    let c = pos2(r.left() + 9., r.center().y);
    let pressed = response.is_pointer_button_down_on();
    let points = |radius: f32| {
        vec![
            c + vec2(0., -radius),
            c + vec2(radius, 0.),
            c + vec2(0., radius),
            c + vec2(-radius, 0.),
        ]
    };
    ui.painter()
        .add(Shape::convex_polygon(points(7.), FACE, Stroke::NONE));
    let (upper, lower) = if selected || pressed {
        (SHADOW, LIGHT)
    } else {
        (LIGHT, SHADOW)
    };
    ui.painter().add(Shape::line(
        vec![c + vec2(-7., 0.), c + vec2(0., -7.), c + vec2(7., 0.)],
        Stroke::new(1.0_f32, upper),
    ));
    ui.painter().add(Shape::line(
        vec![c + vec2(-7., 0.), c + vec2(0., 7.), c + vec2(7., 0.)],
        Stroke::new(1.0_f32, lower),
    ));
    if selected {
        ui.painter().add(Shape::convex_polygon(
            points(3.),
            Color32::from_rgb(47, 42, 131),
            Stroke::NONE,
        ));
        ui.painter().line_segment(
            [c + vec2(-2., 0.), c + vec2(0., -2.)],
            Stroke::new(1.0_f32, Color32::from_rgb(130, 130, 205)),
        );
    }
    ui.painter().galley(
        pos2(r.left() + 25., r.center().y - text.size().y / 2.),
        text,
        INK,
    );
    focus_ring(ui, &response, r);
    response
}
/// Bottom folder tab with an open upper seam and rounded, sloping corners.
pub fn tab(ui: &mut Ui, selected: bool, label: &str) -> Response {
    let text = ui
        .painter()
        .layout_no_wrap(label.into(), FontId::proportional(14.), INK);
    let (r, response) = ui.allocate_exact_size(
        vec2(text.size().x + 26., control_height(ui).max(27.)),
        Sense::click(),
    );
    response.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    let pressed = ui.ctx().animate_bool_with_time(
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        0.08,
    );
    let points = vec![
        r.left_top(),
        r.right_top(),
        r.right_top() + vec2(-3., 3.),
        r.right_bottom() + vec2(-7., -5.),
        r.right_bottom() + vec2(-10., -1.),
        r.right_bottom() + vec2(-14., 0.),
        r.left_bottom() + vec2(14., 0.),
        r.left_bottom() + vec2(10., -1.),
        r.left_bottom() + vec2(7., -5.),
        r.left_top() + vec2(3., 3.),
    ];
    let fill = if selected {
        Color32::from_gray(214)
    } else {
        Color32::from_gray(181)
    };
    ui.painter()
        .add(Shape::convex_polygon(points.clone(), fill, Stroke::NONE));
    ui.painter()
        .add(Shape::line(points[1..].to_vec(), Stroke::new(1.0_f32, INK)));
    ui.painter().line_segment(
        [r.left_top() + vec2(2., 1.), r.left_bottom() + vec2(9., -5.)],
        Stroke::new(1.0_f32, LIGHT),
    );
    if !selected {
        ui.painter()
            .line_segment([r.left_top(), r.right_top()], Stroke::new(1.0_f32, SHADOW));
    }
    ui.painter().galley(
        r.center() + vec2(0., pressed) - text.size() * 0.5,
        text,
        INK,
    );
    focus_ring(ui, &response, r);
    response
}
/// Upright bold face for control-panel headings (distinct from italic titles).
pub fn label_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("irix-bold".into()))
}
pub fn section_label(ui: &mut Ui, text: &str) -> Response {
    ui.label(RichText::new(text).font(label_font(14.)))
}
/// Motif form row: right-aligned heading and stacked choices, collapsing on phones.
pub fn setting_group(ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui)) {
    if ui.available_width() < 340. {
        section_label(ui, label);
        ui.indent(label, content);
        return;
    }
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(160., control_height(ui)), Sense::hover());
        ui.painter().text(
            rect.right_center(),
            Align2::RIGHT_CENTER,
            label,
            label_font(14.),
            INK,
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.;
            content(ui);
        });
    });
}
pub fn title_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("irix-title".into()))
}
pub fn style(ctx: &Context) {
    crate::fonts::install(ctx, crate::fonts::DesktopFont::default());
    let mut s = Style {
        visuals: Visuals::light(),
        ..Style::default()
    };
    s.visuals.override_text_color = Some(INK);
    s.visuals.panel_fill = FACE;
    s.visuals.window_fill = FACE;
    s.visuals.extreme_bg_color = ENTRY_BACKGROUND;
    s.visuals.selection.bg_fill = Color32::from_rgb(62, 60, 112);
    s.visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    s.spacing.scroll = style::ScrollStyle::solid();
    s.spacing.item_spacing = vec2(7., 7.);
    s.spacing.button_padding = vec2(8., 4.);
    for w in [
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
        &mut s.visuals.widgets.noninteractive,
    ] {
        w.rounding = Rounding::ZERO;
        w.bg_stroke = Stroke::new(1.0_f32, SHADOW);
        w.fg_stroke = Stroke::new(1.0_f32, INK);
    }
    s.text_styles
        .insert(TextStyle::Body, FontId::proportional(14.));
    s.text_styles
        .insert(TextStyle::Button, FontId::proportional(14.));
    ctx.set_style(s);
}

mod wheel;
pub(crate) use wheel::paint_horizontal;
pub use wheel::{vertical_thumbwheel, zoom_wheel};

/// Informational bands follow font metrics, independent of touch target sizing.
pub fn status_height(ui: &Ui) -> f32 {
    ui.text_style_height(&TextStyle::Body) * 1.15
}
pub fn status_line(ui: &mut Ui, text: impl Into<String>) -> Response {
    let text = text.into().trim_end().to_owned();
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width().max(1.), status_height(ui)),
        Sense::hover(),
    );
    let font = TextStyle::Body.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text.clone(), font, INK);
    ui.painter()
        .with_clip_rect(rect.intersect(ui.clip_rect()))
        .galley(
            pos2(rect.left() + 2., rect.center().y - galley.size().y * 0.5),
            galley,
            INK,
        );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &text));
    response.on_hover_text(text)
}

/// SGI-style blue text fields; keyboard focus brightens the recessed surface.
pub const ENTRY_BACKGROUND: Color32 = Color32::from_rgb(142, 142, 185);
pub const ENTRY_FOCUSED: Color32 = Color32::from_rgb(160, 160, 199);
pub fn text_box(edit: TextEdit<'_>) -> impl Widget + '_ {
    move |ui: &mut Ui| text_edit(ui, edit).response
}
pub fn text_edit(ui: &mut Ui, edit: TextEdit<'_>) -> text_edit::TextEditOutput {
    let background = ui.painter().add(Shape::Noop);
    let output = edit.frame(false).margin(vec2(4., 2.)).show(ui);
    let focused = output.response.has_focus();
    let rect = output.response.rect.expand2(vec2(4., 2.));
    ui.painter().set(
        background,
        epaint::RectShape::new(
            rect,
            Rounding::ZERO,
            if focused {
                ENTRY_FOCUSED
            } else {
                ENTRY_BACKGROUND
            },
            Stroke::new(1.0_f32, SHADOW),
        ),
    );
    output
}
