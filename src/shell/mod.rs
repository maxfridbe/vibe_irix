//! Custom 4Dwm-style frames and desktop composition; egui owns input and layout.
use crate::{
    apps::{self, Action},
    icons::{self, Icon},
    model::{AppKind, Desktop},
    platform::{SessionBackend, SessionStore},
    widgets::*,
};
use bevy_egui::egui::*;
mod scale;

#[derive(Default)]
pub struct Shell {
    scripts: crate::scripting::Scripts,
    pub desktop: Desktop,
    pub session_store: SessionBackend,
    window_manager: crate::window_manager::WindowManager,
    pub applications: crate::application::ApplicationRegistry,
    pending_close: Option<u64>,
    pending_load: bool,
    pending_shutdown: bool,
    osk: osk::OnScreenKeyboard,
    styled: bool,
    saver: crate::saver::Controller,
    preferences: crate::preferences::Autosave,
    last_icon_size: Option<f32>,
    last_viewport: Option<Vec2>,
    last_large_controls: bool,
    last_horizontal_toolchest: bool,
    last_toolchest_preference: bool,
}
const DESKTOP_ICONS: [(&str, Icon, AppKind); 6] = [
    ("System", Icon::Workstation, AppKind::System),
    ("Home", Icon::Folder, AppKind::Files),
    (
        "Icon Catalog",
        Icon::App(AppKind::Catalog),
        AppKind::Catalog,
    ),
    ("Console", Icon::App(AppKind::Console), AppKind::Console),
    (
        "Desktop Settings",
        Icon::App(AppKind::Settings),
        AppKind::Settings,
    ),
    ("Quick Answers", Icon::App(AppKind::Help), AppKind::Help),
];
impl Shell {
    /// Drains synthetic keyboard events produced by the in-app on-screen keyboard.
    pub fn take_osk_events(&mut self) -> Vec<Event> {
        self.osk.take_events()
    }

    /// Standalone egui host used by the display-independent test harness.
    pub fn show(&mut self, ctx: &Context, time: f64) {
        self.show_inner(ctx, time, true);
    }
    /// Bevy owns DPI and input scaling through EguiSettings.
    pub fn show_host(&mut self, ctx: &Context, time: f64) {
        self.show_inner(ctx, time, false);
    }
    fn show_inner(&mut self, ctx: &Context, time: f64, standalone: bool) {
        crate::platform::sound::reap();
        self.desktop.audio.editor_peak = [0.; 2];
        for w in &mut self.desktop.windows {
            let Some(editor) = &mut w.sound else { continue };
            if editor.capture.is_some()
                && (w.minimized
                    || !w.sticky && w.desk != self.desktop.desk
                    || self.pending_close == Some(w.id))
            {
                w.dirty |= editor.finish_capture(time, &self.desktop.audio);
            }
            if let Some(player) = &editor.transport {
                player.update(&self.desktop.audio, editor.repeat);
                if !player.recording() && !player.finished() {
                    let pos = player.cursor();
                    let end = (pos + 256).min(editor.frames.len());
                    for frame in &editor.frames[pos..end] {
                        for (peak, sample) in self.desktop.audio.editor_peak.iter_mut().zip(frame) {
                            *peak = peak.max(sample.unsigned_abs() as f32 / 32768.);
                        }
                    }
                }
            }
        }
        if !self.styled {
            style(ctx);
            self.styled = true;
            ctx.request_repaint();
            return;
        }
        if !standalone {
            let size = ctx.screen_rect().size() * self.desktop.ui_scale;
            self.preferences
                .update(&mut self.desktop, [size.x, size.y], time);
        }
        if self.saver.cover(ctx, time, self.desktop.saver) {
            return;
        }
        crate::animation::tick(ctx, self.desktop.slow_mode, self.desktop.animation_speed);
        crate::fonts::install(ctx, self.desktop.desktop_font);
        // Disable egui's independent keyboard zoom; the shell stores a single scale.
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let large = self.desktop.large_controls;
        ctx.style_mut(|s| {
            s.spacing.interact_size.y = if large { 44. } else { 25. };
            s.spacing.scroll.bar_width = if large { 24. } else { 16. };
            s.spacing.scroll.handle_min_length = if large { 44. } else { 22. };
            s.interaction.interact_radius = if large { 10. } else { 5. };
        });
        self.scripts.poll(&mut self.desktop, ctx);
        self.update_toolchest_layout(ctx, large);
        self.dismiss_menus(ctx);
        self.shortcuts(ctx);
        if standalone {
            ctx.set_zoom_factor(self.desktop.ui_scale);
        }
        let screen = ctx.screen_rect();
        let viewport = [
            screen.width(),
            (screen.height()
                - if self.desktop.large_controls {
                    58.
                } else {
                    39.
                })
            .max(1.),
        ];
        let mut actions = Vec::new();
        #[cfg(target_arch = "wasm32")]
        if crate::platform::web::take_directory_open() {
            actions.push(Action::OpenDir(crate::system::mount::ROOT.into()));
        }
        self.background(ctx, screen, &mut actions);
        self.toolchest(ctx, &mut actions);
        actions.extend(self.window_manager.show(
            ctx,
            &mut self.desktop,
            &mut self.applications,
            time,
            viewport,
        ));
        self.drag_preview(ctx);

        self.desk_strip(ctx, screen, &mut actions);
        let previous_active = self.desktop.active;
        for action in actions {
            self.apply(action, viewport);
        }
        if self.desktop.active != previous_active
            && let Some(id) = self.desktop.active
        {
            ctx.move_to_top(LayerId::new(Order::Middle, Id::new(("irix-window", id))));
        }
        self.confirmations(ctx);
        self.saver.panel(ctx, time, &mut self.desktop.saver);
        let strip_h = if self.desktop.large_controls {
            58.
        } else {
            39.
        };
        self.osk.show(ctx, strip_h);
        crate::apps::reap_resources(ctx, &self.desktop.windows);
        if !self.desktop.windows.iter().any(|w| {
            Some(w.id) == self.desktop.active && !w.minimized && w.on_desk(self.desktop.desk)
        }) {
            self.desktop.active = self
                .desktop
                .windows
                .iter()
                .rev()
                .find(|w| !w.minimized && w.on_desk(self.desktop.desk))
                .map(|w| w.id);
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}

mod actions;
mod desktop;
mod input;
mod osk;
mod toolchest;
