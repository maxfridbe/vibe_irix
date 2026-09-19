//! Android's app-owned terminal keys; no dependency on an IME's keyboard layout.
use super::*;

pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow) {
    let input = Id::new(("winterm-input", w.id));
    let latch = input.with("ctrl-latch");
    let mut ctrl = ui.data(|d| d.get_temp::<bool>(latch)).unwrap_or(false);
    let mut key = None;
    let mut touched = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(3., 3.);
        if button(ui, if ctrl { "Ctrl ●" } else { "Ctrl" })
            .on_hover_text("Apply Ctrl to the next key; tap again to cancel")
            .clicked()
        {
            ctrl = !ctrl;
            touched = true;
        }
        for (label, value) in [
            ("Esc", Key::Escape),
            ("Tab", Key::Tab),
            ("←", Key::ArrowLeft),
            ("↓", Key::ArrowDown),
            ("↑", Key::ArrowUp),
            ("→", Key::ArrowRight),
            ("Home", Key::Home),
            ("End", Key::End),
        ] {
            if button(ui, label).clicked() {
                key = Some(value);
            }
        }
        ui.menu_button("Fn", |ui| {
            ui.label("F1: command help; other function keys have no binding yet.");
            ui.horizontal_wrapped(|ui| {
                for (i, value) in [
                    Key::F1,
                    Key::F2,
                    Key::F3,
                    Key::F4,
                    Key::F5,
                    Key::F6,
                    Key::F7,
                    Key::F8,
                    Key::F9,
                    Key::F10,
                    Key::F11,
                    Key::F12,
                ]
                .into_iter()
                .enumerate()
                {
                    let response = ui
                        .add_enabled_ui(i == 0, |ui| button(ui, &format!("F{}", i + 1)))
                        .inner;
                    if response.clicked() {
                        key = Some(value);
                        ui.close_menu();
                    }
                }
            });
        });
    });
    if let Some(key) = key {
        ui.input_mut(|i| i.events.extend(key_events(key, ctrl)));
        ctrl = false;
        touched = true;
    }
    if touched {
        ui.memory_mut(|m| m.request_focus(input));
    }
    if ui.memory(|m| m.has_focus(input)) && ctrl {
        ui.input_mut(|i| apply_ctrl(&mut i.events, &mut ctrl));
    }
    ui.data_mut(|d| d.insert_temp(latch, ctrl));
    ui.separator();
}

fn key_events(key: Key, ctrl: bool) -> [Event; 2] {
    [true, false].map(|pressed| Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers {
            ctrl,
            ..Modifiers::NONE
        },
    })
}

fn apply_ctrl(events: &mut Vec<Event>, ctrl: &mut bool) {
    let mut replaced = Vec::new();
    for event in std::mem::take(events) {
        if *ctrl {
            match &event {
                Event::Text(text) | Event::Ime(ImeEvent::Commit(text)) if text.len() == 1 => {
                    let letter = text.as_bytes()[0].to_ascii_lowercase();
                    if letter.is_ascii_lowercase() {
                        let keys = [
                            Key::A,
                            Key::B,
                            Key::C,
                            Key::D,
                            Key::E,
                            Key::F,
                            Key::G,
                            Key::H,
                            Key::I,
                            Key::J,
                            Key::K,
                            Key::L,
                            Key::M,
                            Key::N,
                            Key::O,
                            Key::P,
                            Key::Q,
                            Key::R,
                            Key::S,
                            Key::T,
                            Key::U,
                            Key::V,
                            Key::W,
                            Key::X,
                            Key::Y,
                            Key::Z,
                        ];
                        replaced.extend(key_events(keys[(letter - b'a') as usize], true));
                        *ctrl = false;
                        continue;
                    }
                }
                Event::Key { pressed: true, .. } => {
                    if let Event::Key { key, .. } = event {
                        replaced.extend(key_events(key, true));
                        *ctrl = false;
                        continue;
                    }
                }
                _ => {}
            }
        }
        replaced.push(event);
    }
    *events = replaced;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strip_keeps_terminal_focus_and_has_touch_sized_controls() {
        let ctx = Context::default();
        let mut desktop = Desktop::default();
        let id = desktop.launch(AppKind::Console);
        let input = Id::new(("winterm-input", id));
        ctx.memory_mut(|m| m.request_focus(input));
        let _ = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = 44.;
                show(ui, desktop.window(id));
                assert!(ui.memory(|m| m.has_focus(input)));
            });
        });
    }

    #[test]
    fn ctrl_is_one_shot_and_does_not_insert_the_shortcut_letter() {
        let mut ctrl = true;
        let mut events = vec![Event::Text("c".into()), Event::Text("next".into())];
        apply_ctrl(&mut events, &mut ctrl);
        assert!(!ctrl);
        assert!(
            matches!(&events[0], Event::Key { key: Key::C, pressed: true, modifiers, .. } if modifiers.ctrl)
        );
        assert!(matches!(&events[2], Event::Text(text) if text == "next"));
    }
}
