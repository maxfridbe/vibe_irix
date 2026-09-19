use super::*;

pub(super) fn files(ui: &mut Ui, w: &mut ShellWindow, d: &mut Desktop, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        if button(ui, "Up").clicked() {
            w.path = normalize(&w.path, "..");
            w.selected = None;
        }
        if let Some(path) = &w.selected
            && button(ui, "Open selected").clicked()
        {
            if d.system.list(path).is_ok() {
                actions.push(Action::OpenDir(path.clone()));
            } else {
                actions.push(Action::OpenFile(path.clone()));
            }
        }
        if button(ui, "Home").clicked() {
            w.path = "/usr/people/guest".into();
        }
        if button(ui, crate::system::mount::NAME).clicked() {
            w.path = crate::system::mount::ROOT.into();
            w.selected = None;
        }
        if button(ui, "New folder").clicked() {
            let name = if w.input.trim().is_empty() {
                "NewFolder"
            } else {
                w.input.trim()
            };
            let path = normalize(&w.path, name);
            w.status = d
                .system
                .mkdir(&path)
                .map(|_| "Folder created".into())
                .unwrap_or_else(|e| e);
        }
        if button(ui, "Help").clicked() {
            actions.push(Action::Launch(AppKind::Help));
        }
    });
    ui.horizontal(|ui| {
        ui.label("Path:");
        let r = ui.add(crate::widgets::text_box(
            TextEdit::singleline(&mut w.path).desired_width(ui.available_width()),
        ));
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            w.path = normalize("/", &w.path);
        }
    });
    ui.horizontal(|ui| {
        ui.label("New folder name:");
        ui.add(crate::widgets::text_box(
            TextEdit::singleline(&mut w.input).desired_width(155.),
        ));
    });
    thumbwheel(ui, &mut w.view_icon_size, 28. ..=128., "Icon size");
    let entries = d.system.list(&w.path);
    let footer = status_height(ui) + ui.spacing().item_spacing.y;
    let border = 2. * (crate::scroll::PANE_MARGIN + crate::scroll::PANE_STROKE);
    let height = (ui.available_height() - footer - border).max(1.);
    Frame::none()
        .fill(DIRECTORY)
        .inner_margin(crate::scroll::PANE_MARGIN)
        .stroke(Stroke::new(crate::scroll::PANE_STROKE, SHADOW))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            crate::scroll::vertical_pane(
                ui,
                Id::new((w.id, "files-scroll")),
                height,
                DIRECTORY,
                |ui| {
                    if let Ok(entries) = &entries {
                        let selection_id = Id::new((w.id, "file-selection", &w.path));
                        let background =
                            ui.interact(ui.clip_rect(), selection_id, Sense::click_and_drag());
                        let selection = crate::selection::Selection::load(ui, selection_id);
                        let mut responses = Vec::new();
                        let primary = entries
                            .iter()
                            .position(|(path, _)| w.selected.as_ref() == Some(path));
                        ui.horizontal_wrapped(|ui| {
                            for (index, (path, is_dir)) in entries.iter().enumerate() {
                                let name = path.rsplit('/').next().unwrap_or(path);
                                let selected = selection.selected(index, primary);
                                let response = icon_button(
                                    ui,
                                    if *is_dir {
                                        Icon::Folder
                                    } else {
                                        match crate::file_types::classify(path) {
                                            crate::file_types::FileType::TypeScript => {
                                                Icon::TypeScript
                                            }
                                            crate::file_types::FileType::Wasm => Icon::Wasm,
                                            _ => Icon::File,
                                        }
                                    },
                                    name,
                                    w.view_icon_size,
                                    selected,
                                    false,
                                );
                                response.dnd_set_drag_payload(FileDrag {
                                    path: path.clone(),
                                    is_directory: *is_dir,
                                });
                                if response.clicked() || response.drag_started() {
                                    w.selected = Some(path.clone());
                                }
                                if response.double_clicked() {
                                    if *is_dir {
                                        w.path = path.clone();
                                        w.selected = None;
                                    } else {
                                        actions.push(Action::OpenFile(path.clone()));
                                    }
                                }
                                responses.push((index, response.clone()));
                                response.context_menu(|ui| {
                                    ui.label(name);
                                    if !*is_dir && button(ui, "Send…").clicked() {
                                        actions.push(Action::ShareFile(path.clone()));
                                        ui.close_menu();
                                    }

                                    if button(ui, "Open").clicked() {
                                        if *is_dir {
                                            w.path = path.clone();
                                        } else {
                                            actions.push(Action::OpenFile(path.clone()));
                                        }
                                        ui.close_menu();
                                    }
                                });
                            }
                        });
                        let selection =
                            crate::selection::interact(ui, &background, &responses, selection);
                        w.selected = selection
                            .primary
                            .and_then(|i| entries.get(i))
                            .map(|(path, _)| path.clone());
                        if background.has_focus()
                            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter))
                            && let Some((path, directory)) =
                                selection.primary.and_then(|i| entries.get(i))
                        {
                            if *directory {
                                w.path = path.clone();
                                w.selected = None;
                            } else {
                                actions.push(Action::OpenFile(path.clone()));
                            }
                        }
                    } else if let Err(e) = &entries {
                        ui.label(e);
                    }
                },
            );
        });
    status_line(
        ui,
        format!(
            "{} items  {}  {}",
            entries.as_ref().map_or(0, |e| e.len()),
            if d.system.is_read_only(&w.path) {
                "Read-only"
            } else {
                ""
            },
            w.status
        ),
    );
}
