use super::*;
#[cfg(any(target_os = "android", test))]
mod mobile_keys;

const BACKGROUND: Color32 = Color32::from_rgb(0, 0, 112);
const TEXT: Color32 = Color32::from_rgb(230, 230, 230);
const CURSOR: Color32 = Color32::from_rgb(0, 255, 255);

pub(super) fn console(ui: &mut Ui, w: &mut ShellWindow, d: &mut Desktop) {
    if let Some(output) = w.terminal.poll(&mut d.system, &mut w.path) {
        w.output.extend(output.lines().map(str::to_owned));
        if w.output.len() > 1000 {
            w.output.drain(..w.output.len() - 1000);
        }
    }
    if w.terminal.busy() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(25));
    }
    #[cfg(target_os = "android")]
    mobile_keys::show(ui, w);
    let area = ui.available_rect_before_wrap();
    let over = ui.rect_contains_pointer(area);
    let tap = over
        && ui.input(|i| {
            i.pointer.any_released() && i.pointer.interact_pos().is_some_and(|p| area.contains(p))
        });
    let input_id = Id::new(("winterm-input", w.id));
    let active = d.active == Some(w.id);
    let active_id = input_id.with("was-active");
    let was_active = ui
        .data(|data| data.get_temp::<bool>(active_id))
        .unwrap_or(false);
    ui.data_mut(|data| data.insert_temp(active_id, active));
    if active && (!was_active || tap || !ui.ctx().wants_keyboard_input()) {
        ui.memory_mut(|memory| memory.request_focus(input_id));
    }
    crate::scroll::styled_pane(
        ui,
        Id::new((w.id, "console")),
        ui.available_height(),
        BACKGROUND,
        crate::scroll::PaneStyle {
            rail: crate::scroll::RailSide::Left,
            content_padding: 2.,
            stick_to_bottom: true,
        },
        |ui| {
            ui.spacing_mut().item_spacing = vec2(0., 0.);
            ui.visuals_mut().override_text_color = Some(TEXT);
            ui.visuals_mut().text_cursor.stroke = Stroke::new(1.5_f32, CURSOR);
            ui.visuals_mut().selection.bg_fill = Color32::from_rgb(52, 75, 160);
            for line in &w.output {
                ui.label(RichText::new(line).monospace().size(13.).color(TEXT));
            }
            prompt(ui, w, d);
        },
    );
}

fn prompt(ui: &mut Ui, w: &mut ShellWindow, d: &mut Desktop) {
    terminal_keys(ui, w);
    ui.horizontal(|ui| {
        ui.label(RichText::new("indigo% ").monospace().size(13.).color(TEXT));
        let response = ui.add_enabled(
            !w.terminal.busy(),
            TextEdit::singleline(&mut w.input)
                .id(Id::new(("winterm-input", w.id)))
                .font(FontId::monospace(13.))
                .text_color(TEXT)
                .frame(false)
                .desired_width(ui.available_width()),
        );
        if response.has_focus()
            && ui.input(|i| i.key_pressed(Key::ArrowUp))
            && !w.history.is_empty()
        {
            w.history_cursor = w.history_cursor.saturating_sub(1);
            w.input = w.history[w.history_cursor].clone();
        }
        if response.has_focus() && ui.input(|i| i.key_pressed(Key::ArrowDown)) {
            w.history_cursor = (w.history_cursor + 1).min(w.history.len());
            w.input = w.history.get(w.history_cursor).cloned().unwrap_or_default();
        }
        if !w.terminal.busy()
            && (response.has_focus() || response.lost_focus())
            && ui.input(|i| i.key_pressed(Key::Enter))
        {
            let line = std::mem::take(&mut w.input);
            if line.trim().is_empty() {
                response.request_focus();
                return;
            }
            if line.trim() == "clear" {
                w.output.clear();
            } else {
                w.output.push(format!("indigo% {line}"));
                if let Err(error) = w
                    .terminal
                    .start(line.clone(), d.system.clone(), w.path.clone())
                {
                    w.output.push(error);
                }
            }
            if !line.is_empty() {
                w.history.push(line);
                w.history_cursor = w.history.len();
            }
            if w.output.len() > 1000 {
                w.output.drain(..w.output.len() - 1000);
            }
            response.request_focus();
        }
    });
}

// Shared terminal editing semantics for hardware keys and the Android strip.
fn terminal_keys(ui: &mut Ui, w: &mut ShellWindow) {
    let id = Id::new(("winterm-input", w.id));
    if !ui.memory(|m| m.has_focus(id)) {
        return;
    }
    let escape = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    let cancel = ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::C));
    if escape || cancel {
        if w.terminal.busy() {
            w.output
                .push("Command is running; interactive signals are not supported yet.".into());
        } else {
            if cancel {
                w.output.push(format!("indigo% {}^C", w.input));
            }
            w.input.clear();
        }
    }
    if ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::L)) {
        w.output.clear();
    }
    if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
        w.output.extend([
            "Winterm: cd, pwd, clear, irixfetch, help; BusyBox commands and pipelines.",
            "Arrows: cursor/history. Ctrl+A/E: start/end. Ctrl+U/K/W: erase line/word.",
            "Ctrl+L: clear screen. Esc/Ctrl+C: discard command. No interactive TTY/signals yet.",
        ].map(str::to_owned));
    }
    ui.input_mut(|i| {
        for event in &mut i.events {
            if let Event::Key {
                key,
                modifiers,
                pressed: true,
                ..
            } = event
            {
                if modifiers.ctrl && matches!(key, Key::A | Key::E) {
                    *key = if *key == Key::A { Key::Home } else { Key::End };
                    *modifiers = Modifiers::NONE;
                } else if *key == Key::Tab && modifiers.is_none() {
                    // A literal tab is command whitespace; it must not move UI focus.
                    *event = Event::Text("\t".into());
                }
            }
        }
    });
}
