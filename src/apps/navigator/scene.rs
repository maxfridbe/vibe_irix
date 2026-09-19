//! Vector perspective projection and picking, independent of filesystem access.
use super::*;

struct Block<'a> {
    entry: &'a Entry,
    center: [f32; 3],
}
fn project(rect: Rect, camera: &Camera, point: [f32; 3]) -> Pos2 {
    let [x, y, z] = point;
    let x = x - camera.pan[0];
    let z = z - camera.pan[1];
    let (sin, cos) = camera.yaw.sin_cos();
    let across = x * cos - z * sin;
    let depth = x * sin + z * cos;
    let distance = 12. - depth * camera.tilt.cos() - y * camera.tilt.sin();
    let scale = rect.width().min(rect.height() * 1.6) * camera.zoom / distance.max(2.);
    pos2(
        rect.center().x + across * scale,
        rect.top()
            + rect.height() * 0.58
            + (depth * camera.tilt.sin() - y * camera.tilt.cos()) * scale,
    )
}

pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    entries: &[Entry],
    w: &mut ShellWindow,
    state: &mut ViewState,
    actions: &mut Vec<Action>,
) {
    let response = ui.interact(rect, ui.id().with("ground"), Sense::click_and_drag());
    let camera = &mut state.camera;
    let now = ui.input(|i| i.time);
    if ui.input(|i| {
        i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p))
    }) {
        state.freeze_until = now + 0.4;
    }
    if state.path != w.path {
        state.path = w.path.clone();
        state.freeze_until = 0.;
        camera.pan = [0., 0.];
        state.displayed.pan = [0., 3.];
        state.displayed.zoom = camera.zoom * 0.72;
    }
    if response.dragged() {
        state.freeze_until = 0.;
        let delta = response.drag_delta();
        if state.orbit || ui.input(|i| i.modifiers.shift) {
            camera.yaw += delta.x * 0.008;
            camera.tilt = (camera.tilt - delta.y * 0.005).clamp(0.25, 1.4);
        } else {
            let unit = 12. / (rect.width().min(rect.height() * 1.6) * camera.zoom).max(1.);
            let (sin, cos) = camera.yaw.sin_cos();
            camera.pan[0] -= (delta.x * cos + delta.y * sin / camera.tilt.sin().max(0.25)) * unit;
            camera.pan[1] -= (-delta.x * sin + delta.y * cos / camera.tilt.sin().max(0.25)) * unit;
        }
        response.request_focus();
    }
    if ui.rect_contains_pointer(rect) {
        let wheel = ui.input_mut(|i| {
            let delta = i.raw_scroll_delta.y;
            i.raw_scroll_delta = Vec2::ZERO;
            i.smooth_scroll_delta = Vec2::ZERO;
            delta
        });
        camera.zoom = (camera.zoom + wheel * 0.005).clamp(0.02, 2.);
        if !ui.ctx().wants_keyboard_input() {
            let movement = ui.input(|i| {
                vec2(
                    i.key_down(Key::ArrowRight) as u8 as f32
                        - i.key_down(Key::ArrowLeft) as u8 as f32,
                    i.key_down(Key::ArrowDown) as u8 as f32 - i.key_down(Key::ArrowUp) as u8 as f32,
                )
            });
            let step = crate::animation::clock(ui.ctx()).delta * 5.;
            camera.pan[0] += movement.x * step;
            camera.pan[1] += movement.y * step;
            if movement != Vec2::ZERO {
                ui.ctx().request_repaint();
            }
        }
    }
    for value in &mut camera.pan {
        *value = value.clamp(-100., 100.);
    }
    let blend = if now < state.freeze_until && !response.dragged() {
        0.
    } else {
        1. - (-crate::animation::clock(ui.ctx()).delta * 12.).exp()
    };
    let mut moving = false;
    for (value, target) in [
        (&mut state.displayed.yaw, camera.yaw),
        (&mut state.displayed.tilt, camera.tilt),
        (&mut state.displayed.zoom, camera.zoom),
    ] {
        *value += (target - *value) * blend;
        moving |= (target - *value).abs() > 0.001;
    }
    for axis in 0..2 {
        state.displayed.pan[axis] += (camera.pan[axis] - state.displayed.pan[axis]) * blend;
        moving |= (camera.pan[axis] - state.displayed.pan[axis]).abs() > 0.001;
    }
    if moving {
        ui.ctx().request_repaint();
    }
    let camera = &state.displayed;
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    background(&painter, rect);
    let columns = (entries.len() as f32).sqrt().ceil().max(1.) as usize;
    let rows = entries.len().div_ceil(columns);
    let half_width = columns as f32 * 1.25;
    let half_depth = rows.max(1) as f32 * 1.6;
    // The file array sits on an extended board, so walking/panning reveals space
    // around the directory instead of rotating a small isolated pedestal.
    let board_width = half_width.max(12.) + 4.;
    let board_depth = half_depth.max(16.) + 4.;
    let platform = [
        [-board_width, 0., -board_depth],
        [board_width, 0., -board_depth],
        [board_width, 0., board_depth],
        [-board_width, 0., board_depth],
    ]
    .map(|point| project(rect, camera, point));
    painter.add(Shape::convex_polygon(
        platform.to_vec(),
        Color32::from_rgb(105, 147, 123),
        Stroke::new(1.0_f32, LIGHT),
    ));
    for line in -14..=14 {
        let x = line as f32 * 2.5;
        let z = line as f32 * 3.2;
        for points in [
            [[x, 0.01, -board_depth], [x, 0.01, board_depth]],
            [[-board_width, 0.01, z], [board_width, 0.01, z]],
        ] {
            painter.line_segment(
                points.map(|point| project(rect, camera, point)),
                Stroke::new(1.0_f32, Color32::from_rgb(141, 181, 147)),
            );
        }
    }
    for row in 0..rows.max(1) {
        let z = row as f32 * 3.2 - half_depth + 1.6;
        let points = [
            [-half_width - 1., 0.02, z],
            [half_width + 1., 0.02, z],
            [half_width + 1., 0.02, z + 0.7],
        ];
        painter.add(Shape::line(
            points.map(|p| project(rect, camera, p)).to_vec(),
            Stroke::new(2.0_f32, Color32::from_rgb(192, 196, 153)),
        ));
    }
    let mut blocks: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(i, entry)| Block {
            entry,
            center: [
                (i % columns) as f32 * 2.5 - half_width + 1.25,
                0.,
                (i / columns) as f32 * 3.2 - half_depth + 1.6,
            ],
        })
        .collect();
    if state.fit && !blocks.is_empty() {
        let mut target = Camera {
            tilt: 1.2,
            ..Camera::default()
        };
        let anchor = pos2(rect.center().x, rect.top() + rect.height() * 0.58);
        let extent = blocks
            .iter()
            .flat_map(|b| {
                [
                    [b.center[0] - 1.2, 0., b.center[2] - 1.2],
                    [b.center[0] + 1.2, 0., b.center[2] + 1.6],
                ]
            })
            .map(|p| project(rect, &target, p) - anchor)
            .fold(vec2(1., 1.), |m, p| {
                vec2(m.x.max(p.x.abs()), m.y.max(p.y.abs()))
            });
        target.zoom = (rect.width() * 0.43 / extent.x)
            .min(rect.height() * 0.32 / extent.y)
            .clamp(0.02, 2.);
        state.camera = target;
        state.freeze_until = 0.;
        state.fit = false;
        ui.ctx().request_repaint();
    }
    if state.fly {
        if let Some(block) = blocks
            .iter()
            .find(|b| w.selected.as_deref() == Some(&b.entry.path))
        {
            state.camera.pan = [block.center[0], block.center[2]];
            state.camera.zoom = 1.5;
            state.freeze_until = 0.;
            ui.ctx().request_repaint();
        }
        state.fly = false;
    }
    if w.fsn.recursive {
        let centers: std::collections::HashMap<_, _> = blocks
            .iter()
            .map(|b| (b.entry.path.as_str(), b.center))
            .collect();
        for block in &blocks {
            let parent = normalize(&block.entry.path, "..");
            if let Some(center) = centers.get(parent.as_str()) {
                painter.line_segment(
                    [
                        project(rect, camera, *center),
                        project(rect, camera, block.center),
                    ],
                    Stroke::new(2.0_f32, Color32::from_rgb(223, 214, 148)),
                );
            }
        }
    }
    blocks.sort_by(|a, b| {
        let depth = |block: &Block<'_>| {
            block.center[0] * camera.yaw.sin() + block.center[2] * camera.yaw.cos()
        };
        depth(a).total_cmp(&depth(b))
    });
    let mut destination = None;
    for block in &blocks {
        let selected = w.selected.as_deref() == Some(&block.entry.path);
        let bounds = paint_block(&painter, rect, camera, block, selected);
        let hit = ui.interact(
            bounds.intersect(rect),
            Id::new(("fsn-entry", w.id, &block.entry.path)),
            Sense::click(),
        );
        let hit = hit.on_hover_text(&block.entry.path);
        hit.widget_info(|| {
            WidgetInfo::selected(
                WidgetType::SelectableLabel,
                true,
                selected,
                block.entry.name(),
            )
        });
        let mut open = false;
        if hit.clicked() {
            w.selected = Some(block.entry.path.clone());
            let click_id = hit.id.with("last-click");
            let now = ui.input(|i| i.time);
            let previous = ui.data(|data| data.get_temp::<f64>(click_id));
            let delay = ui
                .ctx()
                .options(|options| options.input_options.max_double_click_delay);
            open = previous.is_some_and(|previous| now - previous < delay);
            ui.data_mut(|data| {
                if open {
                    data.remove::<f64>(click_id);
                } else {
                    data.insert_temp(click_id, now);
                }
            });
        }
        if hit.secondary_clicked() {
            w.selected = Some(block.entry.path.clone());
        }
        hit.context_menu(|ui| {
            if !block.entry.directory && button(ui, "Send…").clicked() {
                actions.push(Action::ShareFile(block.entry.path.clone()));
                ui.close_menu();
            }

            ui.label(block.entry.name());
            if button(ui, "Open").clicked() {
                open = true;
                ui.close_menu();
            }
            if !block.entry.directory {
                ui.label(format!("{} bytes", block.entry.bytes));
            }
        });
        if open {
            if block.entry.directory {
                destination = Some(block.entry.path.clone());
            } else {
                actions.push(Action::OpenFile(block.entry.path.clone()));
            }
        }
    }
    if let Some(path) = destination {
        navigate(w, path);
    }
    overview(ui, &painter, rect, &blocks, w, state);
    if entries.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "No matching files",
            FontId::proportional(16.),
            LIGHT,
        );
    }
}
fn background(painter: &Painter, rect: Rect) {
    let horizon = rect.top() + rect.height() * 0.34;
    let mut sky = Mesh::default();
    for (pos, color) in [
        (rect.left_top(), Color32::from_rgb(18, 125, 210)),
        (rect.right_top(), Color32::from_rgb(18, 125, 210)),
        (pos2(rect.right(), horizon), Color32::from_rgb(18, 225, 210)),
        (pos2(rect.left(), horizon), Color32::from_rgb(18, 225, 210)),
    ] {
        sky.colored_vertex(pos, color);
    }
    sky.add_triangle(0, 1, 2);
    sky.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(sky));
    painter.rect_filled(
        Rect::from_min_max(pos2(rect.left(), horizon), rect.max),
        0.,
        Color32::from_rgb(48, 117, 66),
    );
    painter.rect_stroke(rect.shrink(1.), 0., Stroke::new(1.0_f32, SHADOW));
}
fn paint_block(
    painter: &Painter,
    rect: Rect,
    camera: &Camera,
    block: &Block<'_>,
    selected: bool,
) -> Rect {
    let [x, _, z] = block.center;
    let height = if block.entry.directory {
        0.55
    } else {
        0.16 + (block.entry.bytes as f32 + 1.).ln() * 0.035
    };
    let top = [
        [x - 0.8, height, z - 0.65],
        [x + 0.8, height, z - 0.65],
        [x + 0.8, height, z + 0.65],
        [x - 0.8, height, z + 0.65],
    ]
    .map(|point| project(rect, camera, point));
    let bottom = [
        [x - 0.8, 0., z - 0.65],
        [x + 0.8, 0., z - 0.65],
        [x + 0.8, 0., z + 0.65],
        [x - 0.8, 0., z + 0.65],
    ]
    .map(|point| project(rect, camera, point));
    let color = if block.entry.directory {
        Color32::from_rgb(156, 146, 92)
    } else {
        let hash = block.entry.path.bytes().fold(0_usize, |hash, b| {
            hash.wrapping_mul(31).wrapping_add(b as usize)
        });
        [
            Color32::from_rgb(112, 47, 83),
            Color32::from_rgb(44, 107, 93),
            Color32::from_rgb(91, 34, 128),
            Color32::from_rgb(137, 62, 38),
        ][hash % 4]
    };
    if selected {
        let glow = (0..32)
            .map(|i| {
                let angle = i as f32 * std::f32::consts::TAU / 32.;
                project(rect, camera, [x + angle.cos() * 1.2, 0., z + angle.sin()])
            })
            .collect();
        painter.add(Shape::convex_polygon(
            glow,
            Color32::from_rgb(250, 250, 195),
            Stroke::NONE,
        ));
        painter.add(Shape::convex_polygon(
            vec![
                top[0],
                top[1],
                pos2((top[0].x + top[1].x) * 0.5 + 18., rect.top() + 20.),
                pos2((top[0].x + top[1].x) * 0.5 - 18., rect.top() + 20.),
            ],
            Color32::from_white_alpha(32),
            Stroke::new(1.0_f32, Color32::from_white_alpha(130)),
        ));
    }
    for face in [
        [top[0], top[1], bottom[1], bottom[0]],
        [top[1], top[2], bottom[2], bottom[1]],
        [top[2], top[3], bottom[3], bottom[2]],
        [top[3], top[0], bottom[0], bottom[3]],
    ] {
        painter.add(Shape::convex_polygon(
            face.to_vec(),
            shade(color, 0.6),
            Stroke::NONE,
        ));
    }
    painter.add(Shape::convex_polygon(
        top.to_vec(),
        if selected { shade(color, 1.3) } else { color },
        Stroke::new(1.0_f32, shade(color, 0.7)),
    ));
    // Engraved document lines follow the projected top surface.
    for line in 0..3 {
        let z_line = z - 0.25 + line as f32 * 0.18;
        painter.line_segment(
            [
                project(rect, camera, [x - 0.4, height + 0.01, z_line]),
                project(rect, camera, [x + 0.4, height + 0.01, z_line]),
            ],
            Stroke::new(1.0_f32, LIGHT),
        );
    }
    let label = project(rect, camera, [x, 0., z + 0.95]);
    let projected_width = (top[1].x - top[0].x).abs().max(24.);
    let max_chars = (projected_width / 7.).max(3.) as usize;
    let name = block.entry.name();
    let label_text = if name.chars().count() > max_chars {
        format!(
            "{}…",
            name.chars()
                .take(max_chars.saturating_sub(1))
                .collect::<String>()
        )
    } else {
        name.to_owned()
    };
    painter.text(
        label,
        Align2::CENTER_TOP,
        label_text,
        FontId::proportional(13.),
        INK,
    );
    Rect::from_points(&top).union(Rect::from_points(&bottom))
}
fn overview(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    blocks: &[Block<'_>],
    w: &mut ShellWindow,
    state: &mut ViewState,
) {
    let overview = Rect::from_min_size(
        rect.min + vec2(6., 6.),
        vec2((rect.width() - 12.).clamp(20., 190.), 100.),
    );
    painter.rect_filled(overview, 0., Color32::from_rgb(45, 106, 61));
    painter.rect_stroke(overview, 0., Stroke::new(1.0_f32, LIGHT));
    painter.text(
        overview.min + vec2(4., 2.),
        Align2::LEFT_TOP,
        "overview • click to fly",
        FontId::proportional(11.),
        LIGHT,
    );
    let extent = blocks.iter().fold([1_f32; 2], |m, b| {
        [
            m[0].max(b.center[0].abs() + 1.),
            m[1].max(b.center[2].abs() + 1.),
        ]
    });
    let map = |point: [f32; 3]| {
        pos2(
            overview.center().x + point[0] / extent[0] * (overview.width() - 12.) * 0.5,
            overview.center().y + 10. + point[2] / extent[1] * 32.,
        )
    };
    let mut destination = None;
    for block in blocks {
        let p = map(block.center);
        if let Some(parent) = blocks
            .iter()
            .find(|b| b.entry.path == normalize(&block.entry.path, ".."))
        {
            painter.line_segment(
                [map(parent.center), p],
                Stroke::new(1.0_f32, Color32::from_rgb(100, 160, 110)),
            );
        }
        let target = Rect::from_center_size(p, vec2(7., 7.));
        painter.rect_filled(
            target,
            0.,
            if w.selected.as_deref() == Some(&block.entry.path) {
                Color32::YELLOW
            } else if block.entry.directory {
                Color32::from_rgb(205, 184, 117)
            } else {
                LIGHT
            },
        );
        let hit = ui
            .interact(
                target.expand(2.),
                Id::new(("fsn-map", w.id, &block.entry.path)),
                Sense::click(),
            )
            .on_hover_text(&block.entry.path);
        if hit.clicked() {
            w.selected = Some(block.entry.path.clone());
            state.fly = true;
        }
        if hit.double_clicked() && block.entry.directory {
            destination = Some(block.entry.path.clone());
        }
    }
    if let Some(path) = destination {
        navigate(w, path);
    }
}

fn shade(color: Color32, factor: f32) -> Color32 {
    Color32::from_rgb(
        (color.r() as f32 * factor).min(255.) as u8,
        (color.g() as f32 * factor).min(255.) as u8,
        (color.b() as f32 * factor).min(255.) as u8,
    )
}
