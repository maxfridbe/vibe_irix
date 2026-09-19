//! Native vector painter and input adapter for script-defined controls.
use super::*;
use crate::scripting::drawing::Draw;
use bevy_egui::egui::Event as Input;
#[derive(Clone, Default)]
struct InputState {
    instance: u64,
    size: [f32; 2],
    captured: bool,
    focused: bool,
    last: Option<Pos2>,
}
fn color(value: &str) -> Color32 {
    let named = match value {
        "black" => "000000",
        "white" => "ffffff",
        "red" => "ff0000",
        "green" => "008000",
        "blue" => "0000ff",
        "transparent" => "00000000",
        _ => value.trim_start_matches('#'),
    };
    if (named.len() == 6 || named.len() == 8)
        && let Ok(value) = u32::from_str_radix(named, 16)
    {
        return if named.len() == 8 {
            Color32::from_rgba_unmultiplied(
                (value >> 24) as u8,
                (value >> 16) as u8,
                (value >> 8) as u8,
                value as u8,
            )
        } else {
            Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
        };
    }
    Color32::BLACK
}
fn bounds(points: &[[f32; 2]], origin: Pos2) -> Rect {
    points.iter().fold(Rect::NOTHING, |r, p| {
        r.union(Rect::from_min_max(
            origin + vec2(p[0], p[1]),
            origin + vec2(p[0], p[1]),
        ))
    })
}
pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    node: &Node,
    window: u64,
) -> Vec<serde_json::Value> {
    let mut clip = rect.intersect(ui.clip_rect());
    let mut stack = Vec::new();
    for command in &node.drawing {
        let painter = ui.painter().with_clip_rect(clip);
        match command {
            Draw::Mesh { points, colors } => {
                let mut mesh = bevy_egui::egui::Mesh::default();
                for (p, c) in points.iter().zip(colors) {
                    mesh.colored_vertex(
                        rect.min + vec2(p[0], p[1]),
                        Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]),
                    );
                }
                mesh.add_triangle(0, 1, 2);
                painter.add(Shape::mesh(mesh));
            }
            Draw::Save => stack.push(clip),
            Draw::Restore => {
                if let Some(saved) = stack.pop() {
                    clip = saved;
                }
            }
            Draw::Clip { points } => clip = clip.intersect(bounds(points, rect.min)),
            Draw::Path {
                points,
                fill,
                stroke,
                width,
            } => {
                let mut points: Vec<_> =
                    points.iter().map(|p| rect.min + vec2(p[0], p[1])).collect();
                if points.len() > 1 && points.first() == points.last() {
                    points.pop();
                }
                if let Some(fill) = fill
                    && let Some(mesh) = crate::vector::fill_path(&points, color(fill))
                {
                    painter.add(Shape::mesh(mesh));
                }
                if let Some(stroke) = stroke {
                    let closed = matches!(command,Draw::Path{points,..} if points.len()>1 && points.first()==points.last());
                    painter.add(bevy_egui::egui::epaint::PathShape {
                        points,
                        closed,
                        fill: Color32::TRANSPARENT,
                        stroke: Stroke::new(*width, color(stroke)).into(),
                    });
                }
            }
            Draw::Text {
                position,
                text,
                fill,
                font_size,
            } => {
                painter.text(
                    rect.min + vec2(position[0], position[1]),
                    Align2::LEFT_TOP,
                    text,
                    FontId::proportional(*font_size),
                    color(fill),
                );
            }
            Draw::Image { source, points } => {
                let target = bounds(points, rect.min);
                let cache=ui.data(|data|data.get_temp::<std::sync::Arc<std::sync::Mutex<crate::image_resources::Images>>>(Id::new(("js-images",window))));
                if let Some(cache) = cache
                    && let Ok(mut images) = cache.lock()
                {
                    let mut child = ui.new_child(UiBuilder::new().max_rect(target));
                    child.set_clip_rect(clip.intersect(target));
                    images.set_height_limit(target.height());
                    images.show(&mut child, "about:home", source, "Canvas image", 1., false);
                }
            }
        }
    }
    let response = ui.interact(rect, id, Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, node.enabled, &node.text));
    let key = id.with("canvas-input");
    let mut state = ui
        .data(|d| d.get_temp::<InputState>(key))
        .unwrap_or_default();
    if state.instance != node.instance {
        state = InputState {
            instance: node.instance,
            ..Default::default()
        };
    }
    let mut result = Vec::new();
    let size = [rect.width(), rect.height()];
    if state.size != size {
        state.size = size;
        result.push(serde_json::json!({"type":"resize","width":size[0],"height":size[1]}));
    }
    let focused = response.has_focus();
    if state.focused != focused {
        state.focused = focused;
        result.push(serde_json::json!({"type":if focused {"focus"}else{"blur"}}));
    }
    if !ui.is_enabled() {
        state.captured = false;
        ui.data_mut(|d| d.insert_temp(key, state));
        return result;
    }
    let events = ui.input(|i| i.events.clone());
    let touch = events.iter().find_map(|e| {
        if let Input::Touch {
            device_id, force, ..
        } = e
        {
            Some((
                if device_id.0 == u64::MAX {
                    "pen"
                } else {
                    "touch"
                },
                force.unwrap_or(0.5),
            ))
        } else {
            None
        }
    });
    let (pointer_type, pressure) = touch.unwrap_or((
        "mouse",
        if ui.input(|i| i.pointer.primary_down()) {
            0.5
        } else {
            0.
        },
    ));
    let cancelled = events.iter().any(|event| {
        matches!(
            event,
            Input::Touch {
                phase: TouchPhase::Cancel,
                ..
            }
        )
    });
    if cancelled && state.captured {
        state.captured = false;
        result.push(serde_json::json!({"type":"pointerCancel"}));
    }
    for event in events {
        let event = match event {
            Input::PointerButton {
                pos,
                button,
                pressed,
                modifiers,
            } if (pressed && response.contains_pointer() && rect.contains(pos))
                || (!pressed && state.captured) =>
            {
                if pressed {
                    response.request_focus();
                    state.captured = true;
                } else {
                    state.captured = false;
                }
                state.last = Some(pos);
                Some(
                    serde_json::json!({"type":if pressed{"pointerDown"}else{"pointerUp"},"x":pos.x-rect.left(),"y":pos.y-rect.top(),"button":format!("{button:?}"),"pointerType":pointer_type,"pressure":pressure,"shift":modifiers.shift,"ctrl":modifiers.ctrl,"alt":modifiers.alt}),
                )
            }
            Input::PointerMoved(pos) if state.captured || response.hovered() => {
                let delta = state.last.map_or(Vec2::ZERO, |last| pos - last);
                state.last = Some(pos);
                Some(
                    serde_json::json!({"type":"pointerMove","x":pos.x-rect.left(),"y":pos.y-rect.top(),"dx":delta.x,"dy":delta.y,"dragging":state.captured,"pointerType":pointer_type,"pressure":pressure}),
                )
            }
            Input::PointerGone if state.captured => {
                state.captured = false;
                Some(serde_json::json!({"type":"pointerCancel"}))
            }
            Input::Key {
                key,
                pressed,
                repeat,
                modifiers,
                ..
            } if response.has_focus() && !modifiers.ctrl && !modifiers.command => {
                if pressed {
                    ui.input_mut(|i| i.consume_key(modifiers, key));
                }
                Some(
                    serde_json::json!({"type":if pressed{"keyDown"}else{"keyUp"},"key":format!("{key:?}"),"repeat":repeat,"shift":modifiers.shift,"alt":modifiers.alt}),
                )
            }
            Input::Text(text) if response.has_focus() => {
                Some(serde_json::json!({"type":"text","text":text}))
            }
            _ => None,
        };
        if let Some(event) = event {
            result.push(event);
        }
    }
    if response.hovered() && !ui.input(|i| i.modifiers.ctrl || i.modifiers.command) {
        let delta = ui.input_mut(|i| {
            let delta = i.raw_scroll_delta;
            i.raw_scroll_delta = Vec2::ZERO;
            i.smooth_scroll_delta = Vec2::ZERO;
            delta
        });
        if delta != Vec2::ZERO {
            result.push(serde_json::json!({"type":"wheel","dx":delta.x,"dy":delta.y}));
        }
    }
    if response.secondary_clicked() {
        let pos = response
            .interact_pointer_pos()
            .or(state.last)
            .unwrap_or(rect.min);
        result.push(
            serde_json::json!({"type":"contextMenu","x":pos.x-rect.left(),"y":pos.y-rect.top()}),
        );
    }
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect.shrink(1.), 0., Stroke::new(1.0_f32, INK));
    }
    ui.data_mut(|d| d.insert_temp(key, state));
    result.truncate(64);
    result
}
