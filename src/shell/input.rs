use super::*;

impl Shell {
    pub(super) fn dismiss_menus(&mut self, ctx: &Context) {
        if !ctx.input(|i| i.pointer.any_pressed()) {
            return;
        }
        let Some(p) = ctx.pointer_interact_pos() else {
            return;
        };
        let layer = ctx.layer_id_at(p);
        if layer != Some(LayerId::new(Order::Middle, Id::new("toolchest")))
            && layer != Some(LayerId::new(Order::Foreground, Id::new("toolchest-popup")))
        {
            self.desktop.tool_menu = None;
        }
        if let Some(id) = self.window_manager.menu {
            let on_button = self
                .desktop
                .windows
                .iter()
                .find(|w| w.id == id)
                .is_some_and(|w| {
                    crate::chrome::Chrome::new(
                        Rect::from_min_size(pos2(w.pos[0], w.pos[1]), vec2(w.size[0], w.size[1])),
                        self.desktop.large_controls,
                    )
                    .menu
                    .contains(p)
                        && layer == Some(LayerId::new(Order::Middle, Id::new(("irix-window", id))))
                });
            if !on_button && layer != Some(LayerId::new(Order::Foreground, Id::new("window-menu")))
            {
                self.window_manager.menu = None;
            }
        }
    }
    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        ctx.input_mut(|i| {
            // Count repeats too: slow frames can contain multiple key presses.
            // egui matches Ctrl+Shift+= as Ctrl+=; Bevy maps numpad +/- to Plus/Minus.
            let increase = i.count_and_consume_key(Modifiers::CTRL, Key::Plus)
                + i.count_and_consume_key(Modifiers::CTRL, Key::Equals);
            let decrease = i.count_and_consume_key(Modifiers::CTRL, Key::Minus);
            let mut wheel_percent = 0.;
            let mut zoom_wheel = false;
            for event in &i.events {
                if let Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                } = event
                    && modifiers.ctrl
                {
                    zoom_wheel = true;
                    wheel_percent += delta.y
                        * match unit {
                            MouseWheelUnit::Line | MouseWheelUnit::Page => 10.,
                            MouseWheelUnit::Point => 0.25,
                        };
                }
            }
            if zoom_wheel {
                // egui includes Ctrl-wheel in raw_scroll_delta: keep it out of
                // icon thumbwheels and document scrolling when zooming the shell.
                i.raw_scroll_delta = Vec2::ZERO;
                i.smooth_scroll_delta = Vec2::ZERO;
            }
            if increase != decrease || zoom_wheel {
                let percent = self.desktop.ui_scale * 100.
                    + 10. * (increase as f32 - decrease as f32)
                    + wheel_percent;
                // Quantize below a visible pixel to prevent drift after wheel roundtrips.
                self.desktop.ui_scale = (percent.clamp(
                    crate::model::MIN_UI_SCALE * 100.,
                    crate::model::MAX_UI_SCALE * 100.,
                ) * 1000.)
                    .round()
                    / 100_000.;
            }
            if i.consume_key(Modifiers::CTRL, Key::Num0) {
                self.desktop.ui_scale = 1.;
            }
            if i.consume_key(Modifiers::ALT, Key::F4) {
                self.pending_close = self.desktop.active;
            }
            if i.consume_key(Modifiers::ALT, Key::Tab) {
                let id = self
                    .desktop
                    .windows
                    .iter()
                    .find(|w| w.on_desk(self.desktop.desk) && !w.minimized)
                    .map(|w| w.id);
                if let Some(id) = id {
                    self.desktop.focus(id);
                    ctx.move_to_top(LayerId::new(Order::Middle, Id::new(("irix-window", id))));
                }
            }
            if i.key_pressed(Key::Escape) {
                self.window_manager.menu = None;
                self.desktop.tool_menu = None;
            }
        });
    }
}
