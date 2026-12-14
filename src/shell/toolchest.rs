use super::*;
const LABELS: [&str; 6] = ["Desktop", "Selected", "Internet", "Find", "System", "Help"];

/// One geometry calculation drives drawing, popup placement and desktop exclusion.
pub(super) struct ToolchestLayout {
    pub bounds: Rect,
    pub horizontal: bool,
    header: Rect,
    rows: [Rect; 6],
}
impl ToolchestLayout {
    pub fn new(viewport: Vec2, large: bool, requested_horizontal: bool) -> Self {
        let row_h = if large { 44. } else { 31. };
        let header_h = if large { 36. } else { 26. };
        let widths = if large {
            [110., 110., 105., 80., 105., 85.]
        } else {
            [90., 90., 85., 60., 85., 65.]
        };
        let horizontal_width = widths.iter().sum::<f32>() + 6.;
        let horizontal = requested_horizontal && horizontal_width + 44. <= viewport.x;
        let width = if horizontal {
            horizontal_width
        } else if large {
            192.
        } else {
            167.
        };
        let height = header_h + 11. + row_h * if horizontal { 1. } else { 6. };
        let bounds = Rect::from_min_size(pos2(22., 14.), vec2(width, height));
        let header = Rect::from_min_size(bounds.min + vec2(3., 3.), vec2(width - 6., header_h));
        let mut x = bounds.left() + 3.;
        let rows = std::array::from_fn(|index| {
            if horizontal {
                let r = Rect::from_min_size(
                    pos2(x, bounds.top() + header_h + 5.),
                    vec2(widths[index], row_h),
                );
                x += widths[index];
                r
            } else {
                Rect::from_min_size(
                    bounds.min + vec2(3., header_h + 5. + index as f32 * row_h),
                    vec2(width - 6., row_h),
                )
            }
        });
        Self {
            bounds,
            horizontal,
            header,
            rows,
        }
    }
    fn popup_position(&self, index: usize) -> Pos2 {
        let row = self.rows[index];
        if self.horizontal {
            row.left_bottom()
        } else {
            pos2(self.bounds.right(), row.top())
        }
    }
}
impl Shell {
    pub(super) fn update_toolchest_layout(&mut self, ctx: &Context, large: bool) {
        let preference = self.desktop.horizontal_toolchest;
        let layout = ToolchestLayout::new(ctx.screen_rect().size(), large, preference);
        let controls_changed = large != self.last_large_controls;
        let orientation_changed = layout.horizontal != self.last_horizontal_toolchest;
        if self.desktop.grid && (controls_changed || orientation_changed) {
            self.desktop.icon_positions.clear();
        }
        // An explicit toolbar setting is a layout edit. Viewport/zoom changes only
        // switch orientation; they must not overwrite preferred window geometry.
        if layout.horizontal && (controls_changed || preference != self.last_toolchest_preference) {
            for window in &mut self.desktop.windows {
                let rect = Rect::from_min_size(
                    pos2(window.pos[0], window.pos[1]),
                    vec2(window.size[0], window.size[1]),
                );
                if window.restore.is_some() || !rect.intersects(layout.bounds) {
                    continue;
                }
                window.commit_geometry();
                window.pos[1] = layout.bounds.bottom() + 10.;
                let available =
                    ctx.screen_rect().height() - window.pos[1] - if large { 58. } else { 39. };
                window.size[1] = window.size[1].min(available.max(160.));
            }
        }
        if orientation_changed {
            ctx.move_to_top(LayerId::new(Order::Middle, Id::new("toolchest")));
        }
        self.last_large_controls = large;
        self.last_horizontal_toolchest = layout.horizontal;
        self.last_toolchest_preference = preference;
    }

    pub(super) fn toolchest(&mut self, ctx: &Context, actions: &mut Vec<Action>) {
        let layout = ToolchestLayout::new(
            ctx.screen_rect().size(),
            self.desktop.large_controls,
            self.desktop.horizontal_toolchest,
        );
        Area::new(Id::new("toolchest"))
            .fixed_pos(layout.bounds.min)
            .order(Order::Middle)
            .movable(false)
            .show(ctx, |ui| self.paint_toolchest(ui, &layout, actions));
        let Some(index) = self.desktop.tool_menu.filter(|i| *i < LABELS.len()) else {
            return;
        };
        Area::new(Id::new("toolchest-popup"))
            .fixed_pos(layout.popup_position(index))
            .order(Order::Foreground)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(FACE)
                    .inner_margin(5.)
                    .stroke(Stroke::new(2.0_f32, SHADOW))
                    .show(ui, |ui| self.paint_toolchest_menu(ui, index, actions));
            });
    }
    fn paint_toolchest(
        &mut self,
        ui: &mut Ui,
        layout: &ToolchestLayout,
        actions: &mut Vec<Action>,
    ) {
        ui.allocate_exact_size(layout.bounds.size(), Sense::hover());
        bevel(ui.painter(), layout.bounds, FACE, false);
        bevel(ui.painter(), layout.header, Color32::from_gray(146), false);
        ui.painter().text(
            layout.header.left_center() + vec2(9., 0.),
            Align2::LEFT_CENTER,
            "Toolchest",
            title_font(17.),
            INK,
        );
        // Quick 1-tap toggle for the in-app on-screen keyboard on the Toolchest header.
        let kbd_w = if self.desktop.large_controls {
            52.
        } else {
            42.
        };
        let kbd_rect = Rect::from_min_max(
            pos2(layout.header.right() - kbd_w - 3., layout.header.top() + 3.),
            pos2(layout.header.right() - 3., layout.header.bottom() - 3.),
        );
        let kbd_resp = ui.interact(kbd_rect, Id::new("toolchest-kbd-btn"), Sense::click());
        let kbd_active = self.osk.visible;
        bevel(
            ui.painter(),
            kbd_rect,
            if kbd_active {
                Color32::from_rgb(154, 151, 172)
            } else {
                FACE
            },
            kbd_active || kbd_resp.is_pointer_button_down_on(),
        );
        ui.painter().text(
            kbd_rect.center(),
            Align2::CENTER_CENTER,
            "Kbd",
            title_font(if self.desktop.large_controls {
                14.
            } else {
                12.
            }),
            INK,
        );
        if kbd_resp.clicked() {
            actions.push(Action::ToggleKeyboard);
        }
        for (index, label) in LABELS.iter().enumerate() {
            let row = layout.rows[index];
            let response = ui.interact(row, Id::new(("toolchest-row", index)), Sense::click());
            let selected = self.desktop.tool_menu == Some(index);
            if !layout.horizontal || selected || response.hovered() {
                bevel(
                    ui.painter(),
                    row,
                    if selected {
                        Color32::from_rgb(154, 151, 172)
                    } else {
                        FACE
                    },
                    selected,
                );
            }
            ui.painter().text(
                row.left_center() + vec2(10., 0.),
                Align2::LEFT_CENTER,
                label,
                title_font(15.),
                INK,
            );
            if !layout.horizontal {
                drawer_indicator(ui.painter(), row);
            }
            if response.clicked() || response.secondary_clicked() {
                self.desktop.tool_menu = if selected { None } else { Some(index) };
            }
        }
    }
    fn paint_toolchest_menu(&mut self, ui: &mut Ui, index: usize, actions: &mut Vec<Action>) {
        ui.set_width(235.);
        for (label, action) in entries(index) {
            if menu_item(ui, label).clicked() {
                let command = if index == 1 {
                    let kind = self
                        .desktop
                        .selected_icon
                        .and_then(|i| DESKTOP_ICONS.get(i))
                        .map_or(AppKind::Files, |entry| entry.2);
                    Action::Launch(kind)
                } else {
                    action.clone()
                };
                actions.push(command);
                self.desktop.tool_menu = None;
            }
        }
        if index == 4 {
            ui.separator();
            let kbd_lbl = if self.osk.visible {
                "Hide Keyboard"
            } else {
                "On-Screen Keyboard"
            };
            if menu_item(ui, kbd_lbl).clicked() {
                actions.push(Action::ToggleKeyboard);
                self.desktop.tool_menu = None;
            }
            if menu_item(ui, "Exit to Launcher").clicked() {
                actions.push(Action::ExitApp);
                self.desktop.tool_menu = None;
            }
            if menu_item(ui, "Shutdown...").clicked() {
                actions.push(Action::Shutdown);
                self.desktop.tool_menu = None;
            }
        }
    }
}
fn drawer_indicator(p: &Painter, row: Rect) {
    let r = Rect::from_center_size(row.right_center() - vec2(13., 0.), vec2(8., 10.));
    p.rect_stroke(r, 0., Stroke::new(1.0_f32, INK));
    p.line_segment(
        [r.left_top() + vec2(-1., -3.), r.right_top() + vec2(1., -3.)],
        Stroke::new(1.0_f32, INK),
    );
}
fn entries(index: usize) -> &'static [(&'static str, Action)] {
    use Action::Launch;
    match index {
        0 => &[
            ("Open Home Directory", Launch(AppKind::Files)),
            ("Icon Catalog", Launch(AppKind::Catalog)),
            ("Customize Desktop...", Launch(AppKind::Settings)),
            ("Screen Savers...", Action::ScreenSavers),
            ("Desk Overview", Launch(AppKind::Desks)),
            ("Unix Shell", Launch(AppKind::Console)),
            ("File System Navigator", Launch(AppKind::Navigator)),
            ("IRIS Showcase", Launch(AppKind::Showcase)),
            ("Chess", Launch(AppKind::Chess)),
            ("glteapot", Launch(AppKind::Teapot)),
        ],
        1 => &[("Open Selected", Launch(AppKind::Files))],
        2 => &[
            ("Markdown Navigator", Launch(AppKind::Browser)),
            ("Network Monitor", Launch(AppKind::Network)),
        ],
        3 => &[("Find an Icon", Launch(AppKind::Catalog))],
        4 => &[
            ("System Manager", Launch(AppKind::System)),
            ("Console", Launch(AppKind::Console)),
            ("Clock", Launch(AppKind::Clock)),
            ("Audio Panel", Launch(AppKind::Audio)),
            ("SoundEditor", Launch(AppKind::SoundEditor)),
            ("Calendar", Launch(AppKind::Calendar)),
            ("Network Monitor", Launch(AppKind::Network)),
        ],
        _ => &[("Quick Answers", Launch(AppKind::Help))],
    }
}
