//! Controls with explicit geometry supplied by Clay.
use super::*;
pub(super) fn slider(ui: &mut Ui, rect: Rect, id: Id, node: &Node) -> Option<f64> {
    let mut response = ui.interact(rect, id, Sense::click_and_drag());
    let mut value = node
        .value
        .as_f64()
        .unwrap_or(node.min)
        .clamp(node.min, node.max);
    let track = Rect::from_min_max(
        rect.min,
        pos2(
            if rect.width() > 240. {
                rect.right() - 120.
            } else {
                rect.right()
            },
            rect.bottom(),
        ),
    )
    .shrink(1.);
    let thumb_width = control_height(ui).min(track.width());
    let travel = track.shrink2(vec2(thumb_width * 0.5, 0.));
    let before = value;
    if (response.clicked() || response.dragged())
        && let Some(p) = response.interact_pointer_pos()
    {
        value = node.min
            + ((p.x - travel.left()) / travel.width().max(1.)).clamp(0., 1.) as f64
                * (node.max - node.min);
        response.request_focus();
    }
    if response.has_focus() {
        value += ui.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                1.
            } else if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                -1.
            } else {
                0.
            }
        }) * (node.max - node.min)
            / 100.;
        value = value.clamp(node.min, node.max);
    }
    bevel(ui.painter(), track, Color32::from_gray(140), true);
    let x = travel.left() + ((value - node.min) / (node.max - node.min)) as f32 * travel.width();
    let thumb = Rect::from_center_size(
        pos2(x, track.center().y),
        vec2(thumb_width, track.height() - 4.),
    );
    bevel(
        ui.painter(),
        thumb,
        FACE,
        response.is_pointer_button_down_on(),
    );
    for offset in [-3., 0., 3.] {
        ui.painter().line_segment(
            [
                thumb.center() + vec2(offset, -5.),
                thumb.center() + vec2(offset, 5.),
            ],
            Stroke::new(1.0_f32, SHADOW),
        );
    }
    if rect.width() > 240. {
        ui.painter().text(
            pos2(track.right() + 8., track.center().y),
            Align2::LEFT_CENTER,
            format!("{}  {:.0}", node.text, value),
            FontId::proportional(14.),
            INK,
        );
    }
    if value != before {
        response.mark_changed();
    }
    response.widget_info(|| WidgetInfo::slider(node.enabled, value, &node.text));
    response.changed().then_some(value)
}

/// Relative movement preserves fine control regardless of the window width.
pub(super) fn scrollwheel(ui: &mut Ui, rect: Rect, id: Id, node: &Node) -> Option<f64> {
    let response = ui.interact(rect, id, Sense::click_and_drag());
    let mut value = node
        .value
        .as_f64()
        .unwrap_or(node.min)
        .clamp(node.min, node.max);
    let before = value;
    let step = (node.max - node.min) / 100.;
    if response.clicked() || response.drag_started() {
        response.request_focus();
    }
    if response.dragged() {
        value += f64::from(response.drag_delta().x) * step * 0.4;
    }
    if response.hovered() && !ui.input(|i| i.modifiers.ctrl || i.modifiers.command) {
        let delta = ui.input_mut(|i| {
            let delta = i.raw_scroll_delta.y + i.raw_scroll_delta.x;
            i.raw_scroll_delta = Vec2::ZERO;
            i.smooth_scroll_delta = Vec2::ZERO;
            delta
        });
        value += f64::from(delta.signum()) * step;
    }
    if response.has_focus() {
        value += ui.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::ArrowRight)
                || i.consume_key(Modifiers::NONE, Key::ArrowUp)
            {
                step
            } else if i.consume_key(Modifiers::NONE, Key::ArrowLeft)
                || i.consume_key(Modifiers::NONE, Key::ArrowDown)
            {
                -step
            } else {
                0.
            }
        });
    }
    value = value.clamp(node.min, node.max);
    let rotation = ui.ctx().animate_value_with_time(
        id.with("rotation"),
        ((value - node.min) / step) as f32,
        0.09,
    );
    crate::widgets::paint_horizontal(ui, rect.shrink(1.), rotation * 2.);
    response.widget_info(|| WidgetInfo::slider(node.enabled, value, &node.text));
    response.on_hover_text(format!(
        "{}: {value:.2} — drag, scroll or use arrow keys",
        node.text
    ));
    (value != before).then_some(value)
}
fn emit(
    actions: &mut Vec<Action>,
    run: u64,
    window: u64,
    callback: &Option<String>,
    value: serde_json::Value,
) {
    if let Some(callback) = callback {
        actions.push(Action::ScriptEvent(
            run,
            Event {
                kind: "control".into(),
                callback: Some(callback.clone()),
                value,
                ..Event::resize(window, [0.; 2])
            },
        ));
    }
}
pub(super) fn filebar(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    node: &Node,
    run: u64,
    window: u64,
    actions: &mut Vec<Action>,
) {
    let cache = id.with("edit-value");
    let focused = ui.memory(|m| m.has_focus(id));
    let mut value = ui
        .data(|d| d.get_temp::<(String, u64, u64)>(cache))
        .filter(|(_, revision, instance)| {
            focused && *revision == node.value_revision && *instance == node.instance
        })
        .map(|(value, _, _)| value)
        .unwrap_or_else(|| node.value.as_str().unwrap_or_default().to_owned());
    ui.horizontal(|ui| {
        ui.label(&node.text);
        let reserve = if node.on_click.is_some() { 64. } else { 0. };
        let response = ui.add_sized(
            vec2((ui.available_width() - reserve).max(1.), rect.height()),
            crate::widgets::text_box(TextEdit::singleline(&mut value).id(id)),
        );
        if response.changed() {
            emit(actions, run, window, &node.on_change, value.clone().into());
        }
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let open = node.on_click.is_some() && button(ui, "Open").clicked();
        if enter || open {
            emit(actions, run, window, &node.on_click, value.clone().into());
        }
    });
    ui.data_mut(|d| d.insert_temp(cache, (value, node.value_revision, node.instance)));
}
pub(super) fn menus(ui: &mut Ui, node: &Node, run: u64, window: u64, actions: &mut Vec<Action>) {
    fn items(ui: &mut Ui, nodes: &[Node], run: u64, window: u64, actions: &mut Vec<Action>) {
        for node in nodes.iter().filter(|n| n.visible) {
            ui.push_id((&node.id, node.instance), |ui| {
                ui.add_enabled_ui(node.enabled, |ui| match node.kind {
                    Kind::Menu => {
                        ui.menu_button(&node.text, |ui| {
                            items(ui, &node.children, run, window, actions)
                        });
                    }
                    Kind::Separator => {
                        ui.separator();
                    }
                    Kind::Menuitem if menu_item(ui, &node.text).clicked() => {
                        emit(
                            actions,
                            run,
                            window,
                            &node.on_click,
                            serde_json::Value::Null,
                        );
                        ui.close_menu();
                    }
                    _ => {}
                });
            });
        }
    }
    if node.kind == Kind::Menubar {
        bevy_egui::egui::menu::bar(ui, |ui| items(ui, &node.children, run, window, actions));
    } else {
        items(ui, std::slice::from_ref(node), run, window, actions);
    }
}
