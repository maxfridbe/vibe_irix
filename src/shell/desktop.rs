use super::*;

impl Shell {
    pub(super) fn drag_preview(&self, ctx: &Context) {
        if let Some(file) = DragAndDrop::payload::<apps::FileDrag>(ctx)
            && let Some(p) = ctx.pointer_interact_pos()
        {
            let painter =
                ctx.layer_painter(LayerId::new(Order::Tooltip, Id::new("file-drag-preview")));
            let rect = Rect::from_min_size(p + vec2(15., 15.), vec2(42., 42.));
            icons::draw(
                &painter,
                rect,
                if file.is_directory {
                    Icon::Folder
                } else {
                    Icon::File
                },
                true,
                false,
            );
            let name = file.path.rsplit('/').next().unwrap_or(&file.path);
            painter.text(
                rect.left_bottom() + vec2(0., 5.),
                Align2::LEFT_TOP,
                name,
                FontId::proportional(12.),
                LIGHT,
            );
        }
    }
    pub(super) fn background(&mut self, ctx: &Context, screen: Rect, actions: &mut Vec<Action>) {
        let bg = match self.desktop.background {
            1 => Color32::from_rgb(66, 119, 119),
            2 => Color32::from_rgb(66, 70, 82),
            _ => Color32::from_rgb(78, 111, 149),
        };
        CentralPanel::default()
            .frame(Frame::none().fill(bg))
            .show(ctx, |ui| {
                let desktop_response =
                    ui.interact(screen, Id::new("desktop-context"), Sense::click_and_drag());
                let p = ui.painter();
                // Subtle ruled pattern, disabled on embedded to save ~200 lines and CPU tessellation
                /*
                for y in (0..screen.height() as usize).step_by(4) {
                    p.line_segment(
                        [pos2(0., y as f32), pos2(screen.right(), y as f32)],
                        Stroke::new(0.4f32, Color32::from_white_alpha(5)),
                    );
                }
                */
                p.text(
                    pos2(screen.right() - 33., screen.bottom() - 75.),
                    Align2::RIGHT_BOTTOM,
                    "silicon graphics",
                    FontId::proportional(32.),
                    Color32::from_white_alpha(100),
                );
                p.text(
                    pos2(screen.right() - 34., screen.bottom() - 57.),
                    Align2::RIGHT_BOTTOM,
                    "I N D I G O   M A G I C",
                    FontId::proportional(11.),
                    Color32::from_white_alpha(95),
                );
                p.text(
                    pos2(screen.right() - 34., screen.bottom() - 39.),
                    Align2::RIGHT_BOTTOM,
                    format!("Vibe IRIX {}", crate::branding::VERSION.trim()),
                    FontId::proportional(13.),
                    Color32::from_white_alpha(150),
                );
                let side = self.desktop.icon_size;
                if self.desktop.grid
                    && self
                        .last_icon_size
                        .is_some_and(|old| (old - side).abs() > 0.1)
                {
                    self.desktop.icon_positions.clear();
                }
                if self.desktop.grid
                    && self.last_viewport.is_some_and(|v| v != screen.size())
                    && self.desktop.icon_positions.iter().any(|p| {
                        p[0] + side.max(75.) + 24. > screen.width()
                            || p[1] + side + 72. > screen.height()
                    })
                {
                    self.desktop.icon_positions.clear();
                }
                self.last_viewport = Some(screen.size());
                self.last_icon_size = Some(side);
                if self.desktop.icon_positions.is_empty() {
                    self.desktop.icon_positions = desktop_icon_layout(
                        screen.size(),
                        side,
                        self.desktop.large_controls,
                        self.desktop.horizontal_toolchest,
                    );
                }
                while self.desktop.icon_positions.len() < DESKTOP_ICONS.len() {
                    let i = self.desktop.icon_positions.len();
                    self.desktop
                        .icon_positions
                        .push([28. + (i % 2) as f32 * 103., 265. + (i / 2) as f32 * 115.]);
                }
                let selection = crate::selection::Selection::load(ui, desktop_response.id);
                let mut icon_responses = Vec::new();
                for (i, (label, icon, kind)) in DESKTOP_ICONS.iter().enumerate() {
                    let pos = &mut self.desktop.icon_positions[i];
                    pos[0] = pos[0].clamp(0., (screen.width() - side - 30.).max(0.));
                    pos[1] = pos[1].clamp(0., (screen.height() - side - 72.).max(0.));
                    let rect = Rect::from_min_size(
                        pos2(pos[0], pos[1]),
                        vec2(side.max(75.) + 24., side + 32.),
                    );
                    let r =
                        ui.interact(rect, Id::new(("desktop-icon", i)), Sense::click_and_drag());
                    apps::drop_target(ui, &r, *kind, actions);
                    if r.clicked() {
                        self.desktop.selected_icon = Some(i);
                    }
                    if r.double_clicked() {
                        actions.push(Action::Launch(*kind));
                    }
                    if r.dragged() {
                        pos[0] += r.drag_delta().x;
                        pos[1] += r.drag_delta().y;
                    }
                    if r.drag_stopped() && self.desktop.grid {
                        pos[0] = (pos[0] / 20.).round() * 20.;
                        pos[1] = (pos[1] / 20.).round() * 20.;
                    }
                    let selected = selection.selected(i, self.desktop.selected_icon);
                    icons::draw(
                        ui.painter(),
                        Rect::from_center_size(
                            pos2(rect.center().x, rect.top() + side / 2.),
                            vec2(side, side),
                        ),
                        *icon,
                        selected,
                        self.desktop.windows.iter().any(|w| w.kind == *kind),
                    );
                    let label_rect = Rect::from_min_max(
                        pos2(rect.left() - 10., rect.bottom() - 27.),
                        pos2(rect.right() + 10., rect.bottom()),
                    );
                    if selected {
                        ui.painter()
                            .rect_filled(label_rect, 0., Color32::from_rgb(65, 57, 103));
                    }
                    ui.painter().text(
                        label_rect.center(),
                        Align2::CENTER_CENTER,
                        label,
                        FontId::proportional(13.),
                        if selected {
                            Color32::from_rgb(255, 244, 126)
                        } else {
                            Color32::WHITE
                        },
                    );
                    icon_responses.push((i, r.clone()));
                    r.context_menu(|ui| {
                        if button(ui, "Open").clicked() {
                            actions.push(Action::Launch(*kind));
                            ui.close_menu();
                        }
                    });
                }
                let selection =
                    crate::selection::interact(ui, &desktop_response, &icon_responses, selection);
                self.desktop.selected_icon = selection.primary;
                if desktop_response.has_focus()
                    && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
                {
                    for index in selection.items {
                        actions.push(Action::Launch(DESKTOP_ICONS[index].2));
                    }
                }
                let minimized: Vec<_> = self
                    .desktop
                    .windows
                    .iter()
                    .filter(|w| w.on_desk(self.desktop.desk) && w.minimized)
                    .map(|w| (w.id, w.kind))
                    .collect();
                for (i, (id, kind)) in minimized.into_iter().enumerate() {
                    let rect = Rect::from_min_size(
                        pos2(
                            (screen.width() - 115. - i as f32 * 108.).max(0.),
                            screen.height() - 163.,
                        ),
                        vec2(98., 99.),
                    );
                    let response = ui.interact(rect, Id::new(("minimized", id)), Sense::click());
                    bevel(ui.painter(), rect, FACE, false);
                    icons::draw(
                        ui.painter(),
                        Rect::from_center_size(rect.center() - vec2(0., 10.), vec2(62., 62.)),
                        Icon::App(kind),
                        false,
                        true,
                    );
                    ui.painter().text(
                        rect.center_bottom() - vec2(0., 8.),
                        Align2::CENTER_BOTTOM,
                        kind.title(),
                        FontId::proportional(12.),
                        INK,
                    );
                    if response.double_clicked() {
                        if let Some(w) = self.desktop.windows.iter_mut().find(|w| w.id == id) {
                            w.minimized = false;
                        }
                        self.desktop.focus(id);
                        ctx.move_to_top(LayerId::new(Order::Middle, Id::new(("irix-window", id))));
                    }
                }
                if desktop_response.clicked() {
                    self.desktop.selected_icon = None;
                }
                if desktop_response.secondary_clicked() {
                    self.desktop.tool_menu = Some(0);
                }
            });
    }
    pub(super) fn desk_strip(&mut self, ctx: &Context, screen: Rect, actions: &mut Vec<Action>) {
        Area::new(Id::new("desk-strip"))
            .fixed_pos(pos2(
                10.,
                screen.bottom()
                    - if self.desktop.large_controls {
                        54.
                    } else {
                        35.
                    },
            ))
            .order(Order::Foreground)
            .show(ctx, |ui| {
                Frame::none().fill(FACE).inner_margin(3.).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for i in 0..4 {
                            let label = format!(
                                "{}{}",
                                if self.desktop.desk == i { "* " } else { "" },
                                i + 1
                            );
                            if button(ui, &label).clicked() {
                                actions.push(Action::SwitchDesk(i));
                            }
                        }
                        if button(ui, "Desks").clicked() {
                            actions.push(Action::Launch(AppKind::Desks));
                        }
                        super::scale::control(ui, &mut self.desktop.ui_scale);
                        if !self.desktop.notice.is_empty() {
                            ui.add(Label::new(&self.desktop.notice).truncate());
                        }
                    });
                });
            });
    }
}

/// Prefer the classic two-column desktop. At larger sizes, flow around Toolchest.
fn desktop_icon_layout(viewport: Vec2, size: f32, large: bool, horizontal: bool) -> Vec<[f32; 2]> {
    let cell = vec2(size.max(75.) + 30., size + 59.);
    let layout = super::toolchest::ToolchestLayout::new(viewport, large, horizontal);
    let top = if layout.horizontal {
        layout.bounds.bottom() + 25.
    } else if large {
        340.
    } else {
        265.
    };
    if top + cell.y * 3. < viewport.y - 35. {
        return (0..6)
            .map(|i| [24. + (i % 2) as f32 * cell.x, top + (i / 2) as f32 * cell.y])
            .collect();
    }
    let toolchest = layout.bounds.expand(9.);
    let mut positions = Vec::new();
    let columns = ((viewport.x - 20.) / cell.x).floor().max(1.) as usize;
    let rows = ((viewport.y - 45.) / cell.y).floor().max(1.) as usize;
    for row in 0..rows {
        for col in 0..columns {
            let p = pos2(15. + col as f32 * cell.x, 10. + row as f32 * cell.y);
            if !Rect::from_min_size(p, cell).intersects(toolchest) {
                positions.push([p.x, p.y]);
                if positions.len() == 6 {
                    return positions;
                }
            }
        }
    }
    // Very small viewports retain the remaining icons off-canvas until expanded.
    // Tools remain available through Toolchest; mobile navigation is a later adapter.
    while positions.len() < 6 {
        let i = positions.len();
        positions.push([
            15. + (i % columns) as f32 * cell.x,
            250. + (i / columns) as f32 * cell.y,
        ]);
    }
    positions
}
