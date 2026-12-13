//! Window traversal, stacking, chrome interaction and resize policy.
use crate::{
    application::ApplicationRegistry,
    commands::Action,
    model::{AppKind, Desktop, ShellWindow},
    widgets::*,
};
use bevy_egui::egui::*;
#[derive(Default)]
pub struct WindowManager {
    pub(crate) menu: Option<u64>,
    outline: Option<(u64, [f32; 2])>,
    last_menu_click: Option<(u64, f64)>,
}
struct WindowEnvironment<'a> {
    desktop: &'a mut Desktop,
    applications: &'a mut ApplicationRegistry,
    actions: &'a mut Vec<Action>,
    time: f64,
    viewport: [f32; 2],
}
impl WindowManager {
    pub fn show(
        &mut self,
        ctx: &Context,
        desktop: &mut Desktop,
        applications: &mut ApplicationRegistry,
        time: f64,
        viewport: [f32; 2],
    ) -> Vec<Action> {
        if ctx.input(|i| i.pointer.any_pressed())
            && let Some((id, _)) = self.last_menu_click
        {
            let on_menu = desktop
                .windows
                .iter()
                .find(|w| w.id == id)
                .is_some_and(|w| {
                    let chrome = crate::chrome::Chrome::new(
                        Rect::from_min_size(pos2(w.pos[0], w.pos[1]), vec2(w.size[0], w.size[1])),
                        desktop.large_controls,
                    );
                    ctx.pointer_interact_pos()
                        .is_some_and(|p| chrome.menu.contains(p))
                });
            if !on_menu {
                self.last_menu_click = None;
            }
        }
        self.focus_from_pointer(ctx, desktop);
        let mut actions = Vec::new();
        let mut env = WindowEnvironment {
            desktop,
            applications,
            actions: &mut actions,
            time,
            viewport,
        };
        // Temporarily move each window out to allow app access to the shared system.
        // Keep remaining windows in the model so catalog/desks can inspect them.
        let ids: Vec<_> = env.desktop.windows.iter().map(|w| w.id).collect();
        let mut focus = None;
        for id in ids {
            let Some(index) = env.desktop.windows.iter().position(|w| w.id == id) else {
                continue;
            };
            let mut w = env.desktop.windows.remove(index);
            if let Some(owner) = w.owner
                && let Some(parent) = env.desktop.windows.iter().find(|parent| parent.id == owner)
            {
                w.desk = parent.desk;
                w.sticky = parent.sticky;
            }
            let owner_visible = env.desktop.owners_visible(w.owner);
            if w.on_desk(env.desktop.desk) && !w.minimized && owner_visible {
                if w.restore.is_some() {
                    w.pos = [0., 0.];
                    w.size = viewport;
                }
                w.constrain(viewport);
                if self.window(ctx, &mut w, &mut env) {
                    focus = Some(id);
                }
            }
            env.desktop.windows.insert(index, w);
        }
        if let Some(id) = focus {
            env.desktop.focus(id);
            ctx.move_to_top(LayerId::new(Order::Middle, Id::new(("irix-window", id))));
            for child in env.desktop.windows.iter().filter(|w| w.owner == Some(id)) {
                ctx.move_to_top(LayerId::new(
                    Order::Middle,
                    Id::new(("irix-window", child.id)),
                ));
            }
        }
        if let Some((id, position)) = self.outline
            && let Some(window) = env.desktop.windows.iter().find(|w| w.id == id)
        {
            let painter = ctx.layer_painter(LayerId::new(
                Order::Foreground,
                Id::new("window-drag-outline"),
            ));
            let rect = Rect::from_min_size(
                pos2(position[0], position[1]),
                vec2(window.size[0], window.size[1]),
            );
            painter.rect_stroke(rect, 0., Stroke::new(3.0_f32, Color32::BLACK));
            painter.rect_stroke(rect, 0., Stroke::new(1.0_f32, Color32::WHITE));
            let title = rect.top() + if env.desktop.large_controls { 52. } else { 30. };
            painter.line_segment(
                [pos2(rect.left(), title), pos2(rect.right(), title)],
                Stroke::new(1.0_f32, Color32::WHITE),
            );
        }
        self.window_popup(ctx, env.desktop, env.actions, viewport);
        actions
    }
    fn focus_from_pointer(&self, ctx: &Context, desktop: &mut Desktop) {
        if !desktop.focus_follows_pointer || self.menu.is_some() || desktop.tool_menu.is_some() {
            return;
        }
        let hovering = ctx.input(|i| {
            i.pointer.delta() != Vec2::ZERO && !i.pointer.any_down() && !i.any_touches()
        });
        if !hovering {
            return;
        }
        let Some(pointer) = ctx.pointer_hover_pos() else {
            return;
        };
        let layer = ctx.layer_id_at(pointer);
        let candidate = desktop.windows.iter().rev().find(|w| {
            w.on_desk(desktop.desk)
                && !w.minimized
                && layer == Some(LayerId::new(Order::Middle, Id::new(("irix-window", w.id))))
        });
        if let Some(w) = candidate
            && desktop.active != Some(w.id)
        {
            desktop.active = Some(desktop.modal_target(w.id));
            // Do not leave a text field in the old window receiving keyboard input.
            ctx.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
        }
    }
    fn window(
        &mut self,
        ctx: &Context,
        w: &mut ShellWindow,
        env: &mut WindowEnvironment<'_>,
    ) -> bool {
        let viewport = env.viewport;
        let id = Id::new(("irix-window", w.id));
        let layer = LayerId::new(Order::Middle, id);
        let outer = Rect::from_min_size(pos2(w.pos[0], w.pos[1]), vec2(w.size[0], w.size[1]));
        let focused = env.desktop.active == Some(w.id);
        let clicked = ctx.input(|i| i.pointer.any_pressed())
            && ctx
                .pointer_interact_pos()
                .is_some_and(|p| outer.contains(p) && ctx.layer_id_at(p) == Some(layer));
        Area::new(id)
            .fixed_pos(outer.min)
            .movable(false)
            .order(Order::Middle)
            .constrain(false)
            .show(ctx, |ui| {
                if env.desktop.windows.iter().any(|child| {
                    child.owner == Some(w.id)
                        && child.policy.modal
                        && child.on_desk(env.desktop.desk)
                        && !child.minimized
                }) {
                    ui.disable();
                }
                ui.set_min_size(outer.size());
                ui.set_max_size(outer.size());
                let r = Rect::from_min_size(ui.min_rect().min, outer.size());
                let chrome = crate::chrome::Chrome::new(r, env.desktop.large_controls)
                    .with_active_color(env.desktop.active_window_color);
                chrome.paint(ui.painter(), focused);
                for (kind, (rect, name)) in [
                    (chrome.menu, "menu"),
                    (chrome.minimize, "minimize"),
                    (chrome.maximize, "maximize"),
                ]
                .into_iter()
                .enumerate()
                {
                    let response = ui.interact(rect, id.with(name), Sense::click());
                    chrome.button(
                        ui.painter(),
                        rect,
                        kind,
                        response.is_pointer_button_down_on(),
                        focused,
                    );
                    match name {
                        "menu" => {
                            let double = response.double_clicked()
                                || (response.clicked()
                                    && self.last_menu_click.is_some_and(|(id, time)| {
                                        id == w.id && env.time - time < 0.45
                                    }));
                            if double {
                                self.menu = None;
                                self.last_menu_click = None;
                                env.actions.push(Action::Close(w.id));
                            } else if response.clicked() || response.secondary_clicked() {
                                if response.clicked() {
                                    self.last_menu_click = Some((w.id, env.time));
                                }
                                self.menu = if self.menu == Some(w.id) {
                                    None
                                } else {
                                    Some(w.id)
                                };
                            }
                        }
                        "minimize" => {
                            if response.clicked() {
                                w.minimized = true;
                            }
                        }
                        _ => {
                            if response.clicked() && w.policy.resizable {
                                w.maximize(viewport);
                            }
                        }
                    }
                }
                let drag_rect = chrome.drag;
                let title_text = if let Some(script) = &w.script {
                    script.spec.title.clone()
                } else if w.kind == AppKind::SoundEditor {
                    format!(
                        "SoundEditor: {}{}",
                        w.path.rsplit('/').next().unwrap_or("Untitled"),
                        if w.dirty { " *" } else { "" }
                    )
                } else if w.kind == AppKind::Editor {
                    format!(
                        "Jot — {}{}",
                        w.path.rsplit('/').next().unwrap_or("Untitled"),
                        if w.dirty { " *" } else { "" }
                    )
                } else {
                    w.kind.title().to_owned()
                };
                ui.painter().with_clip_rect(drag_rect).text(
                    drag_rect.left_center() + vec2(8., 0.),
                    Align2::LEFT_CENTER,
                    title_text,
                    title_font(14.),
                    chrome.title_ink(focused),
                );
                let response =
                    ui.interact(drag_rect, id.with("title-drag"), Sense::click_and_drag());
                if response.secondary_clicked() {
                    self.menu = Some(w.id);
                }
                if response.double_clicked() && w.policy.resizable {
                    w.maximize(viewport);
                }
                if response.dragged() && w.restore.is_none() {
                    w.commit_geometry();
                    let frame_delta = response.drag_delta();
                    let delta = if response.drag_started() {
                        ui.input(|i| {
                            i.pointer
                                .interact_pos()
                                .zip(i.pointer.press_origin())
                                .map_or(frame_delta, |(now, start)| now - start)
                        })
                    } else {
                        response.drag_delta()
                    };
                    if env.desktop.show_contents_while_dragging {
                        self.outline = None;
                        w.pos[0] += delta.x;
                        w.pos[1] += delta.y;
                    } else {
                        let (_, position) = self.outline.get_or_insert((w.id, w.pos));
                        position[0] += delta.x;
                        position[1] += delta.y;
                    }
                    ui.ctx().request_repaint();
                }
                if response.drag_stopped()
                    && let Some((id, position)) = self.outline.take()
                    && id == w.id
                {
                    w.commit_geometry();
                    w.pos = position;
                    w.constrain(viewport);
                    ui.ctx().request_repaint();
                }
                response.on_hover_cursor(CursorIcon::Move);
                let body = chrome.body;
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .id_salt(w.id)
                        .max_rect(body)
                        .layout(Layout::top_down(Align::Min)),
                );
                child.set_clip_rect(body.intersect(ui.clip_rect()));
                env.applications.show(
                    &mut child,
                    w,
                    crate::application::AppContext {
                        desktop: env.desktop,
                        actions: env.actions,
                        time: env.time,
                    },
                );
                if w.restore.is_none() && w.policy.resizable {
                    resize_handles(ui, w, r, id, env.desktop.large_controls);
                }
            });
        clicked
    }
    fn window_popup(
        &mut self,
        ctx: &Context,
        desktop: &mut Desktop,
        actions: &mut Vec<Action>,
        viewport: [f32; 2],
    ) {
        let Some(id) = self.menu else { return };
        let Some(w) = desktop.windows.iter_mut().find(|w| w.id == id) else {
            self.menu = None;
            return;
        };
        let chrome = crate::chrome::Chrome::new(
            Rect::from_min_size(pos2(w.pos[0], w.pos[1]), vec2(w.size[0], w.size[1])),
            desktop.large_controls,
        );
        Area::new(Id::new("window-menu"))
            .fixed_pos(chrome.menu.left_bottom())
            .order(Order::Foreground)
            .show(ctx, |ui| {
                Frame::none()
                    .fill(FACE)
                    .inner_margin(5.)
                    .stroke(Stroke::new(2.0_f32, SHADOW))
                    .show(ui, |ui| {
                        if button(ui, "Minimize").clicked() {
                            w.minimized = true;
                            self.menu = None;
                        }
                        if button(ui, "Maximize / Restore").clicked() && w.policy.resizable {
                            w.maximize(viewport);
                            self.menu = None;
                        }
                        let sticky_label = if w.sticky {
                            "Only on this desk"
                        } else {
                            "On all desks"
                        };
                        if button(ui, sticky_label).clicked() {
                            w.sticky = !w.sticky;
                            w.desk = desktop.desk;
                            self.menu = None;
                        }
                        if button(ui, "Move to next desk").clicked() {
                            w.sticky = false;
                            w.desk = (w.desk + 1) % 4;
                            self.menu = None;
                        }
                        ui.separator();
                        if button(ui, "Close    Alt+F4").clicked() {
                            actions.push(Action::Close(id));
                            self.menu = None;
                        }
                    });
            });
    }
}
fn resize_handles(ui: &mut Ui, w: &mut ShellWindow, r: Rect, id: Id, large: bool) {
    let edges = crate::chrome::resize_regions(r, large);
    for (index, (rect, direction, cursor)) in edges.into_iter().enumerate() {
        let response = ui
            .interact(rect, id.with(("resize", index)), Sense::drag())
            .on_hover_cursor(cursor);
        if response.dragged() {
            w.commit_geometry();
            let delta = response.drag_delta();
            for (axis, change) in [delta.x, delta.y].into_iter().enumerate() {
                if direction[axis] != 0. {
                    let min = w.policy.min_size[axis];
                    let old = w.size[axis];
                    w.size[axis] =
                        (old + change * direction[axis]).clamp(min, w.policy.max_size[axis]);
                    if direction[axis] < 0. {
                        w.pos[axis] -= w.size[axis] - old;
                    }
                }
            }
        }
    }
}
