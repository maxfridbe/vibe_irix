//! Clay-laid-out script controls rendered with the shell's native widgets.
use super::*;
mod canvas;
mod controls;
use crate::{
    clay,
    scripting::protocol::{Event, Kind, Node},
};
pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow, d: &Desktop, actions: &mut Vec<Action>) {
    let Some(view) = w.script.as_mut() else {
        ui.label("Script stopped. Run its source in Jot to recreate this window.");
        return;
    };
    fn has_image(node: &Node) -> bool {
        matches!(node.kind, Kind::Image | Kind::Canvas) || node.children.iter().any(has_image)
    }
    if has_image(&view.spec.content) {
        let key = Id::new(("js-images", w.id));
        ui.data_mut(|data| {
            if data
                .get_temp::<std::sync::Arc<std::sync::Mutex<crate::image_resources::Images>>>(key)
                .is_none()
            {
                data.get_temp_mut_or_default::<Vec<u64>>(Id::new("script-image-owners"))
                    .push(w.id);
                data.insert_temp(
                    key,
                    std::sync::Arc::new(std::sync::Mutex::new(
                        crate::image_resources::Images::with_files(
                            d.system.clone(),
                            format!("TypeScript window {}", w.id),
                        ),
                    )),
                );
            }
        });
    }
    let size = [ui.available_width(), ui.available_height()];
    if view.last_size != size {
        view.last_size = size;
        actions.push(Action::ScriptEvent(
            view.run,
            Event::resize(view.spec.id, size),
        ));
    }
    render(
        ui,
        &view.spec.content,
        size,
        w.id,
        view.run,
        view.spec.id,
        actions,
    );
}
fn render(
    ui: &mut Ui,
    root: &Node,
    size: [f32; 2],
    window: u64,
    run: u64,
    script_window: u64,
    actions: &mut Vec<Action>,
) {
    if !root.visible {
        return;
    }
    let mut layout = clay::Layout::new();
    let mut nodes = Vec::new();
    if let Err(error) = build(&mut layout, root, None, &mut nodes, control_height(ui), ui) {
        ui.label(error);
        return;
    }
    if let Err(error) = layout.compute_with(
        clay::Rect {
            position: [ui.cursor().min.x, ui.cursor().min.y],
            size,
        },
        |id, width| {
            let node = nodes[id.0 as usize];
            if node.kind != Kind::Label {
                return None;
            }
            let measured = ui
                .painter()
                .layout(
                    node.text.clone(),
                    FontId::proportional(14.),
                    INK,
                    width.max(1.),
                )
                .size();
            Some(clay::Measure {
                preferred: [measured.x, measured.y.max(control_height(ui))],
                minimum: [0.; 2],
            })
        },
    ) {
        ui.label(error.to_string());
        return;
    }
    if let Some(bounds) = layout.rect(clay::Id(0)) {
        ui.set_min_size(vec2(bounds.size[0], bounds.size[1]));
    }
    for (index, node) in nodes.iter().enumerate() {
        if matches!(node.kind, Kind::Row | Kind::Column | Kind::Spacer) {
            continue;
        }
        let Some(bounds) = layout.rect(clay::Id(index as u64)) else {
            continue;
        };
        let rect = Rect::from_min_size(
            pos2(bounds.position[0], bounds.position[1]),
            vec2(bounds.size[0], bounds.size[1]),
        );
        let widget_id = Id::new(("js-control", window, &node.id));
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(widget_id)
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        if !node.enabled {
            child.disable();
        }
        let callback = match node.kind {
            Kind::Menubar | Kind::Menu => {
                controls::menus(&mut child, node, run, script_window, actions);
                None
            }
            Kind::Scrollwheel => controls::scrollwheel(&mut child, rect, widget_id, node)
                .map(|value| (node.on_change.clone(), value.into())),
            Kind::Filebar => {
                controls::filebar(
                    &mut child,
                    rect,
                    widget_id,
                    node,
                    run,
                    script_window,
                    actions,
                );
                None
            }
            Kind::Canvas => {
                for value in canvas::show(&mut child, rect, widget_id, node, window) {
                    if let Some(callback) = &node.on_input {
                        actions.push(Action::ScriptEvent(
                            run,
                            Event {
                                kind: "control".into(),
                                callback: Some(callback.clone()),
                                value,
                                ..Event::resize(script_window, [0.; 2])
                            },
                        ));
                    }
                }
                None
            }
            Kind::Image => {
                let cache=ui.data(|data|data.get_temp::<std::sync::Arc<std::sync::Mutex<crate::image_resources::Images>>>(Id::new(("js-images",window))));
                if let Some(cache) = cache
                    && let Ok(mut images) = cache.lock()
                {
                    images.set_height_limit(rect.height());
                    images.show(
                        &mut child,
                        "about:home",
                        &node.source,
                        &node.text,
                        1.,
                        false,
                    );
                }
                None
            }
            Kind::Scroll => {
                let mut content = (*node).clone();
                content.kind = Kind::Column;
                content.width = Some(crate::scripting::protocol::Length::Rule(
                    if node.horizontal { "fit" } else { "grow" }.into(),
                ));
                content.height = Some(crate::scripting::protocol::Length::Rule("fit".into()));
                if node.horizontal {
                    crate::scroll::both_pane(
                        &mut child,
                        widget_id,
                        rect.height(),
                        FACE,
                        |ui, viewport, panning| {
                            if panning {
                                ui.disable();
                            }
                            render(
                                ui,
                                &content,
                                [viewport.x, viewport.y],
                                window,
                                run,
                                script_window,
                                actions,
                            );
                        },
                    );
                } else {
                    crate::scroll::vertical_pane(
                        &mut child,
                        widget_id,
                        rect.height(),
                        FACE,
                        |ui| {
                            render(
                                ui,
                                &content,
                                [ui.available_width(), rect.height()],
                                window,
                                run,
                                script_window,
                                actions,
                            );
                        },
                    );
                }
                None
            }
            Kind::Label => {
                child.label(&node.text);
                None
            }
            Kind::Button => {
                let response = child.interact(rect, widget_id, Sense::click());
                bevel(
                    child.painter(),
                    rect.shrink(0.5),
                    FACE,
                    response.is_pointer_button_down_on(),
                );
                child.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    &node.text,
                    FontId::proportional(14.),
                    INK,
                );
                response.widget_info(|| {
                    WidgetInfo::labeled(WidgetType::Button, node.enabled, &node.text)
                });
                response
                    .clicked()
                    .then(|| (node.on_click.clone(), serde_json::Value::Null))
            }
            Kind::Checkbox => {
                let mut value = node.value.as_bool().unwrap_or(false);
                checkbox(&mut child, &mut value, &node.text)
                    .changed()
                    .then(|| (node.on_change.clone(), value.into()))
            }
            Kind::Slider => controls::slider(&mut child, rect, widget_id, node)
                .map(|value| (node.on_change.clone(), value.into())),
            Kind::Textfield => {
                let cache = widget_id.with("edit-value");
                let focused = child.memory(|m| m.has_focus(widget_id));
                let cached = child.data(|d| d.get_temp::<(String, u64, u64)>(cache));
                let mut value = cached
                    .filter(|(_, revision, instance)| {
                        focused && *revision == node.value_revision && *instance == node.instance
                    })
                    .map(|(value, _, _)| value)
                    .unwrap_or_else(|| node.value.as_str().unwrap_or_default().to_owned());
                let changed = child
                    .add_sized(
                        rect.size(),
                        crate::widgets::text_box(TextEdit::singleline(&mut value).id(widget_id)),
                    )
                    .changed();
                child.data_mut(|d| {
                    d.insert_temp(cache, (value.clone(), node.value_revision, node.instance))
                });
                changed.then(|| (node.on_change.clone(), value.into()))
            }
            _ => None,
        };
        if let Some((Some(callback), value)) = callback {
            actions.push(Action::ScriptEvent(
                run,
                Event {
                    kind: "control".into(),
                    callback: Some(callback),
                    value,
                    ..Event::resize(script_window, [0., 0.])
                },
            ));
        }
    }
}
fn build<'a>(
    layout: &mut clay::Layout,
    node: &'a Node,
    parent: Option<clay::Id>,
    nodes: &mut Vec<&'a Node>,
    height: f32,
    ui: &Ui,
) -> Result<(), String> {
    if !node.visible {
        return Ok(());
    }
    let id = clay::Id(nodes.len() as u64);
    nodes.push(node);
    let container = matches!(node.kind, Kind::Row | Kind::Column | Kind::Scroll);
    let sizing = [
        node.width
            .as_ref()
            .map(|v| v.sizing())
            .transpose()?
            .unwrap_or(clay::Sizing::GROW),
        node.height
            .as_ref()
            .map(|v| v.sizing())
            .transpose()?
            .unwrap_or(if parent.is_none() {
                clay::Sizing::GROW
            } else if container || node.kind == Kind::Label {
                clay::Sizing::FIT
            } else {
                clay::Sizing::Fixed(if matches!(node.kind, Kind::Image | Kind::Canvas) {
                    160.
                } else {
                    height
                })
            }),
    ];
    layout
        .add(
            id,
            parent,
            clay::Style {
                sizing,
                direction: if node.kind == Kind::Row {
                    clay::Direction::Row
                } else {
                    clay::Direction::Column
                },
                padding: clay::Padding::all(node.padding),
                gap: node.gap,
                aspect_ratio: node.aspect_ratio,
                ..Default::default()
            },
            clay::Measure {
                preferred: if container {
                    [0., 0.]
                } else {
                    [
                        ui.painter()
                            .layout_no_wrap(node.text.clone(), FontId::proportional(14.), INK)
                            .size()
                            .x
                            + 24.,
                        height,
                    ]
                },
                minimum: [0., 0.],
            },
        )
        .map_err(|e| e.to_string())?;
    if matches!(node.kind, Kind::Scroll | Kind::Menubar | Kind::Menu) {
        return Ok(());
    }
    for child in &node.children {
        build(layout, child, Some(id), nodes, height, ui)?;
    }
    Ok(())
}
