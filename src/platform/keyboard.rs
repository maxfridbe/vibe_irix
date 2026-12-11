//! Android IME messages translated independently of the host's native key queue.
use bevy_egui::egui::{Event, ImeEvent, Key, Modifiers};

fn decode(batch: &str) -> Result<Vec<Event>, serde_json::Error> {
    let messages: Vec<(String, String)> = serde_json::from_str(batch)?;
    let mut events = Vec::new();
    for (kind, text) in messages {
        // Samsung/Gboard may commit a newline instead of sending a key event.
        // TextEdit::singleline discards text newlines, so normalize them to Enter.
        if matches!(kind.as_str(), "text" | "commit") && text.contains(['\r', '\n']) {
            let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
            let mut parts = normalized.split('\n').peekable();
            let mut composing = kind == "commit";
            while let Some(part) = parts.next() {
                if composing {
                    events.push(Event::Ime(ImeEvent::Commit(part.into())));
                    events.push(Event::Ime(ImeEvent::Disabled));
                    composing = false;
                } else if !part.is_empty() {
                    events.push(Event::Text(part.into()));
                }
                if parts.peek().is_some() {
                    for pressed in [true, false] {
                        events.push(Event::Key {
                            key: Key::Enter,
                            physical_key: None,
                            pressed,
                            repeat: false,
                            modifiers: Modifiers::NONE,
                        });
                    }
                }
            }
            continue;
        }
        let event = match kind.as_str() {
            "text" => Event::Text(text),
            "enabled" => Event::Ime(ImeEvent::Enabled),
            "disabled" => Event::Ime(ImeEvent::Disabled),
            "preedit" => Event::Ime(ImeEvent::Preedit(text)),
            "commit" => Event::Ime(ImeEvent::Commit(text)),
            "key" => {
                let key = match text.as_str() {
                    "Backspace" => Key::Backspace,
                    "Delete" => Key::Delete,
                    "Enter" => Key::Enter,
                    "Tab" => Key::Tab,
                    "ArrowLeft" => Key::ArrowLeft,
                    "ArrowRight" => Key::ArrowRight,
                    "ArrowUp" => Key::ArrowUp,
                    "ArrowDown" => Key::ArrowDown,
                    _ => continue,
                };
                for pressed in [true, false] {
                    events.push(Event::Key {
                        key,
                        physical_key: None,
                        pressed,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    });
                }
                continue;
            }
            _ => continue,
        };
        events.push(event);
    }
    Ok(events)
}

#[cfg(target_os = "android")]
pub fn poll_events(pending: &mut Vec<Event>) -> Vec<Event> {
    let result = super::android::keyboard_events()
        .and_then(|batch| decode(&batch).map_err(|error| error.to_string()));
    match result {
        Ok(events) => {
            pending.extend(events);
            next_frame(pending)
        }
        Err(error) => {
            bevy::log::warn!("Android keyboard: {error}");
            Vec::new()
        }
    }
}

#[cfg(target_os = "android")]
pub fn sync_ime(editing: bool, tapped: bool, was_editing: &mut bool) {
    if editing != *was_editing || tapped {
        let state = if tapped {
            "tap"
        } else if editing {
            "on"
        } else {
            "off"
        };
        match super::android::keyboard_state(state) {
            Ok(()) => *was_editing = editing,
            Err(error) => bevy::log::warn!("Android keyboard: {error}"),
        }
    }
}

#[cfg(target_os = "android")]
pub fn receive(
    mut inputs: bevy::prelude::Query<&mut bevy_egui::EguiInput>,
    mut pending: bevy::prelude::Local<Vec<Event>>,
) {
    let events = poll_events(&mut pending);
    if !events.is_empty() {
        if let Some(mut input) = inputs.iter_mut().next() {
            input.0.events.extend(events);
        }
    }
}

// egui suppresses deletion/cursor keys for a pass that starts in composition.
// Finish composition in one pass before delivering subsequent editing keys.
fn next_frame(pending: &mut Vec<Event>) -> Vec<Event> {
    let end = pending
        .iter()
        .position(|event| matches!(event, Event::Ime(ImeEvent::Disabled)))
        .map_or(pending.len(), |index| index + 1);
    pending.drain(..end).collect()
}

#[cfg(target_os = "android")]
pub fn sync(
    mut contexts: bevy::prelude::Query<(&mut bevy_egui::EguiContext, &bevy_egui::EguiOutput)>,
    mut was_editing: bevy::prelude::Local<bool>,
) {
    let Some((mut context, output)) = contexts.iter_mut().next() else {
        return;
    };
    let editing = output.platform_output.ime.is_some();
    // A fresh tap can reopen a keyboard dismissed with Android Back.
    let tapped = editing && context.get_mut().input(|i| i.pointer.any_released());
    sync_ime(editing, tapped, &mut was_editing);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_keyboard_newline_submits_singleline_and_edits_multiline() {
        use bevy_egui::egui::{CentralPanel, Context, Id, RawInput, TextEdit};
        for multiline in [false, true] {
            let ctx = Context::default();
            let id = Id::new("ime-enter");
            let mut text = String::new();
            ctx.memory_mut(|m| m.request_focus(id));
            let mut submitted = false;
            for batch in [r#"[["text","echo hello"]]"#, r#"[["text","\n"]]"#] {
                let _ = ctx.run(
                    RawInput {
                        events: decode(batch).unwrap(),
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().show(ctx, |ui| {
                            let edit = if multiline {
                                TextEdit::multiline(&mut text)
                            } else {
                                TextEdit::singleline(&mut text)
                            };
                            let response = ui.add(edit.id(id));
                            submitted |=
                                response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                        });
                    },
                );
            }
            assert_eq!(submitted, !multiline);
            assert_eq!(
                text,
                if multiline {
                    "echo hello\n"
                } else {
                    "echo hello"
                }
            );
        }
        let mut events = decode(r#"[["commit","hello\r\n"],["disabled",""]]"#).unwrap();
        assert!(matches!(
            next_frame(&mut events)[0],
            Event::Ime(ImeEvent::Commit(_))
        ));
        assert!(matches!(
            next_frame(&mut events)[0],
            Event::Key {
                key: Key::Enter,
                pressed: true,
                ..
            }
        ));
    }

    #[test]
    fn ime_messages_edit_a_focused_text_field() {
        use bevy_egui::egui::{CentralPanel, Context, Id, RawInput, TextEdit};
        let context = Context::default();
        let id = Id::new("android-keyboard-test");
        let mut text = String::new();
        context.memory_mut(|memory| memory.request_focus(id));
        for batch in [
            r#"[["text","abc"]]"#,
            r#"[["key","Backspace"]]"#,
            r#"[["enabled",""],["preedit","に"]]"#,
            r#"[["commit","日本🙂"],["disabled",""]]"#,
            r#"[["key","Enter"],["text","next"]]"#,
        ] {
            let input = RawInput {
                events: decode(batch).unwrap(),
                ..Default::default()
            };
            let _ = context.run(input, |ctx| {
                CentralPanel::default().show(ctx, |ui| {
                    ui.add(TextEdit::multiline(&mut text).id(id));
                });
            });
        }
        assert_eq!(text, "ab日本🙂\nnext");
    }

    #[test]
    fn unicode_composition_commits_once_and_keys_are_released() {
        let events = decode(r#"[["enabled",""],["preedit","に"],["commit","日本🙂"],["disabled",""],["key","Backspace"],["key","Enter"]]"#).unwrap();
        assert_eq!(events.len(), 8);
        assert!(matches!(&events[2], Event::Ime(ImeEvent::Commit(text)) if text == "日本🙂"));
        assert!(!events.iter().any(|event| matches!(event, Event::Text(_))));
        assert!(matches!(
            events[4],
            Event::Key {
                key: Key::Backspace,
                pressed: true,
                ..
            }
        ));
        assert!(matches!(
            events[5],
            Event::Key {
                key: Key::Backspace,
                pressed: false,
                ..
            }
        ));
    }

    #[test]
    fn direct_text_and_cursor_keys_preserve_order() {
        let events =
            decode(r#"[["text","let x = '🙂';"],["key","ArrowLeft"],["key","Delete"]]"#).unwrap();
        assert_eq!(events.len(), 5);
        assert!(matches!(&events[0], Event::Text(text) if text == "let x = '🙂';"));
        assert!(matches!(
            events[1],
            Event::Key {
                key: Key::ArrowLeft,
                pressed: true,
                ..
            }
        ));
        assert!(decode("invalid").is_err());
    }

    #[test]
    fn deletion_after_composition_is_deferred_to_the_next_pass() {
        let mut events = decode(r#"[["commit","a"],["disabled",""],["key","Backspace"]]"#).unwrap();
        assert_eq!(next_frame(&mut events).len(), 2);
        let keys = next_frame(&mut events);
        assert!(matches!(
            keys[0],
            Event::Key {
                key: Key::Backspace,
                pressed: true,
                ..
            }
        ));
        assert!(events.is_empty());
    }
}
