use super::*;

pub(super) fn editor(ui: &mut Ui, w: &mut ShellWindow, d: &mut Desktop, actions: &mut Vec<Action>) {
    let typescript =
        crate::file_types::classify(&w.path) == crate::file_types::FileType::TypeScript;
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Save").clicked()
            || (d.active == Some(w.id) && ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::S)))
        {
            save_editor(w, d);
        }
        if d.system.is_read_only(&w.path) && button(ui, "Save As…").clicked() {
            if crate::system::mount::available() {
                let name = w.path.rsplit('/').next().unwrap_or("Untitled.txt");
                w.path = format!("{}/{name}", crate::system::mount::writable_directory());
                w.dirty = true;
                w.status = "Choose a destination in File, then Save".into();
            } else {
                w.status = "Configure platform storage before saving a copy".into();
            }
        }
        if button(ui, "New TS").clicked() {
            actions.push(Action::NewScript);
        }
        #[cfg(target_os = "android")]
        if button(ui, "Paste script").clicked() {
            match crate::platform::android::clipboard() {
                Ok(text) if !text.is_empty() => {
                    if w.buffer.is_empty() {
                        w.buffer = text;
                    } else {
                        w.buffer.push('\n');
                        w.buffer.push_str(&text);
                    }
                    if crate::file_types::classify(&w.path)
                        != crate::file_types::FileType::TypeScript
                    {
                        w.path = d.system.new_document("Pasted-script.ts");
                    }
                    w.dirty = true;
                    w.status = "Clipboard appended to editor".into();
                }
                Ok(_) => w.status = "Clipboard contains no text".into(),
                Err(error) => w.status = error,
            }
        }
        if button(ui, "Demos").clicked() {
            actions.push(Action::OpenDir(crate::demos::DIRECTORY.into()));
        }
        if button(ui, "TS example").clicked() {
            if d.system.read(crate::scripting::EXAMPLE_PATH).is_err() {
                let _ = d.system.write(
                    crate::scripting::EXAMPLE_PATH,
                    include_str!("../../assets/scripts/Fluent-demo.ts"),
                );
            }
            actions.push(Action::OpenFile(crate::scripting::EXAMPLE_PATH.into()));
        }
        if typescript
            && (button(ui, "Run TS").clicked()
                || (d.active == Some(w.id)
                    && ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Enter))))
        {
            w.status = "Starting TypeScript…".into();
            actions.push(Action::RunScript(w.id, w.buffer.clone()));
        }
        if typescript && button(ui, "Stop TS").clicked() {
            actions.push(Action::StopScript(w.id));
            w.status = "TypeScript stopped".into();
        }
        if button(ui, "Help").clicked() {
            actions.push(Action::Launch(AppKind::Help));
        }
        ui.label(if w.dirty { "Modified" } else { "Saved" });
    });
    ui.horizontal(|ui| {
        ui.label("File:");
        if ui
            .add(crate::widgets::text_box(
                TextEdit::singleline(&mut w.path).desired_width(ui.available_width()),
            ))
            .changed()
        {
            w.dirty = true;
        }
    });
    let height = (ui.available_height()
        - (status_height(ui) + ui.spacing().item_spacing.y + if typescript { 107. } else { 0. }))
    .max(30.);
    crate::scroll::both_pane(
        ui,
        Id::new((w.id, "editor")),
        height,
        ui.visuals().extreme_bg_color,
        |ui, viewport, panning| {
            let mut job = if typescript {
                crate::scripting::highlight::typescript(&w.buffer)
            } else {
                bevy_egui::egui::text::LayoutJob::simple(
                    w.buffer.clone(),
                    TextStyle::Monospace.resolve(ui.style()),
                    ui.visuals().text_color(),
                    f32::INFINITY,
                )
            };
            job.wrap.max_width = f32::INFINITY;
            let measured = ui.fonts(|fonts| fonts.layout_job(job)).size() + vec2(12., 12.);
            let extent = measured.max(viewport);
            let mut layouter = |ui: &Ui, text: &str, _wrap_width: f32| {
                ui.fonts(|fonts| fonts.layout_job(crate::scripting::highlight::typescript(text)))
            };
            let mut edit = TextEdit::multiline(&mut w.buffer)
                .id(Id::new((w.id, "editor-text")))
                .font(TextStyle::Monospace)
                .interactive(!panning)
                .desired_width(extent.x);
            if typescript {
                edit = edit.layouter(&mut layouter);
            }
            let mut output = crate::widgets::text_edit(ui, edit.min_size(extent));
            // The touch pan overlay owns drags; explicitly deliver stationary taps
            // to the editor so Android can activate its IME and place the caret.
            let pixels = ui.ctx().pixels_per_point();
            let over = ui.rect_contains_pointer(output.response.rect);
            let tap = ui.input(|i| {
                i.pointer
                    .any_released()
                    .then(|| i.pointer.interact_pos())
                    .flatten()
                    .filter(|p| {
                        over && ui.clip_rect().contains(*p)
                            && output.response.rect.contains(*p)
                            && i.pointer
                                .press_origin()
                                .is_some_and(|origin| origin.distance(*p) * pixels <= 8.)
                    })
            });
            if let Some(pos) = tap {
                output.response.request_focus();
                let cursor = output.galley.cursor_from_pos(pos - output.galley_pos);
                output
                    .state
                    .cursor
                    .set_char_range(Some(bevy_egui::egui::text::CCursorRange::one(
                        cursor.ccursor,
                    )));
                output.state.store(ui.ctx(), output.response.id);
            }
            if output.response.changed() {
                w.dirty = true;
            }
        },
    );
    if typescript {
        let checker = ui.data_mut(|data|data.get_temp_mut_or_default::<std::sync::Arc<std::sync::Mutex<crate::scripting::checker::Checker>>>(Id::new(("typescript-checker",w.id))).clone());
        if let Ok(mut checker) = checker.lock() {
            checker.update(&w.buffer, &w.path, ui.input(|i| i.time));
            ui.add(Label::new(&checker.message).truncate())
                .on_hover_text(&checker.message);
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(100));
        ui.separator();
        crate::scroll::styled_pane(
            ui,
            Id::new((w.id, "script-output")),
            65.,
            ui.visuals().extreme_bg_color,
            crate::scroll::PaneStyle {
                stick_to_bottom: true,
                ..Default::default()
            },
            |ui| {
                for line in &w.output {
                    ui.monospace(line);
                }
            },
        );
    }
    status_line(
        ui,
        format!(
            "{} lines    {} bytes    {}",
            w.buffer.lines().count(),
            w.buffer.len(),
            w.status
        ),
    );
}
pub fn save_editor(w: &mut ShellWindow, d: &mut Desktop) {
    let path = normalize(&crate::system::mount::writable_directory(), &w.path);
    match d.system.write(&path, &w.buffer) {
        Ok(()) => {
            w.path = path;
            w.dirty = false;
            w.status = if crate::system::mount::local_path(&w.path).is_some() {
                "Saved to platform storage"
            } else {
                "Saved to virtual disk"
            }
            .into();
        }
        Err(e) => w.status = e,
    }
}
