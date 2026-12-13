use super::*;
use crate::{
    platform::sound::Transport,
    sound::{Edit, Editor, MAX_FRAMES, RATE},
};

pub(super) fn save(w: &mut ShellWindow, d: &mut Desktop) {
    let Some(editor) = &w.sound else { return };
    if !w.path.to_ascii_lowercase().ends_with(".wav") {
        w.status = "Enter a .wav filename".into();
        return;
    }
    let path = crate::system::normalize(&crate::system::mount::writable_directory(), &w.path);
    match editor
        .wav()
        .and_then(|bytes| d.system.write_bytes(&path, bytes))
    {
        Ok(()) => {
            w.dirty = false;
            w.path = path;
            w.status = "WAV saved".into();
        }
        Err(e) => w.status = e,
    }
}

pub(super) fn show(
    ui: &mut Ui,
    w: &mut ShellWindow,
    d: &mut Desktop,
    actions: &mut Vec<Action>,
    time: f64,
) {
    let mut editor = w.sound.take().unwrap_or_default();
    let mut save_requested = false;
    let mut edit = None;
    let recording = editor.capture.is_some();
    let playing = editor.transport.is_some() && !recording;
    let mut stop = editor.transport.as_ref().is_some_and(Transport::finished);
    if let Some((start, rate)) = editor.capture {
        stop |= time - start >= MAX_FRAMES as f64 / rate as f64;
    }
    crate::scroll::vertical(ui, Id::new(("sound", w.id)), ui.available_height(), |ui| {
        menus(
            ui,
            recording,
            &w.path,
            actions,
            &mut save_requested,
            &mut edit,
        );
        ui.horizontal(|ui| {
            ui.label("File");
            ui.add(crate::widgets::text_box(
                TextEdit::singleline(&mut w.path)
                    .desired_width((ui.available_width() - 70.).max(40.)),
            ));
            if !recording && button(ui, "Save").clicked() {
                save_requested = true;
            }
        });
        ui.horizontal_wrapped(|ui| {
            if radio(ui, recording, "Record").clicked() && !recording {
                editor.stop();
                #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
                if editor.mic {
                    match Transport::microphone(&d.audio) {
                        Ok((mic, rate)) => {
                            editor.capture = Some((time, rate));
                            editor.transport = Some(mic);
                        }
                        Err(e) => w.status = e,
                    }
                }
                if !editor.mic {
                    editor.capture = Some((time, RATE));
                }
            }
            if radio(ui, !playing && !recording, "Stop").clicked() {
                stop = true;
            }
            if radio(ui, playing, "Play").clicked() && !recording {
                editor.stop();
                match Transport::play(&editor, &d.audio) {
                    Ok(player) => {
                        editor.transport = Some(player);
                        w.status.clear();
                    }
                    Err(e) => w.status = e,
                }
            }
            checkbox(ui, &mut editor.repeat, "Repeat");
            #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
            if !recording {
                checkbox(ui, &mut editor.mic, "Microphone");
            }
            if !editor.mic {
                ui.label("Input: test tone");
            }
        });
        if let Some(player) = &editor.transport {
            player.update(&d.audio, editor.repeat);
            if let Some(error) = player.error() {
                w.status = error;
            }
        }
        if stop {
            if editor.finish_capture(time, &d.audio) {
                w.dirty = true;
                w.status = "Recorded • Undo restores the previous clip".into();
            }
            editor.stop();
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Zoom");
            if button(ui, "In").clicked() {
                editor.zoom(editor.view.len() / 2);
            }
            if button(ui, "Out").clicked() {
                editor.zoom(editor.view.len() * 2);
            }
            if button(ui, "Selection").clicked() {
                editor.view = editor.selection.clone();
            }
            if button(ui, "Select All").clicked() {
                editor.selection = 0..editor.frames.len();
                editor.view = editor.selection.clone();
            }
            if editor.capture.is_none() {
                if button(ui, "Trim").clicked() {
                    edit = Some(Edit::Trim);
                }
                if button(ui, "Undo").clicked() {
                    edit = Some(Edit::Undo);
                }
            }
        });
        if let Some(op) = edit
            && editor.capture.is_none()
        {
            if matches!(op, Edit::Undo) && editor.undo.is_none() {
                w.status = "Nothing to undo".into();
            } else {
                editor.change(op);
                w.dirty = true;
                w.status = "Edited • save to keep changes".into();
            }
        }
        if let Some((started, rate)) = editor.capture {
            ui.colored_label(
                Color32::DARK_RED,
                format!(
                    "Recording {:.2} s  •  Stop before {:.1} s",
                    time - started,
                    MAX_FRAMES as f64 / rate as f64
                ),
            );
        } else {
            ui.label(format!(
                "Selection {:.3}–{:.3} s   •   {:.1} kHz   2-ch   16-bit",
                editor.selection.start as f32 / editor.rate as f32,
                editor.selection.end as f32 / editor.rate as f32,
                editor.rate as f32 / 1000.
            ));
        }
        waveform(ui, &mut editor);
        let end = editor.frames.len() - editor.view.len();
        if end > 0 {
            let mut start = editor.view.start;
            if ui
                .add(
                    Slider::new(&mut start, 0..=end)
                        .show_value(false)
                        .text("Scroll"),
                )
                .changed()
            {
                editor.view = start..start + editor.view.len();
            }
        }
        if editor.capture.is_some() || editor.transport.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
        ui.label(&w.status);
    });
    w.sound = Some(editor);
    if save_requested && w.sound.as_ref().is_some_and(|e| e.capture.is_none()) {
        save(w, d);
    }
}

fn menus(
    ui: &mut Ui,
    recording: bool,
    path: &str,
    actions: &mut Vec<Action>,
    save_requested: &mut bool,
    edit: &mut Option<Edit>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled_ui(!recording, |ui| {
            ui.menu_button("File", |ui| {
                if button(ui, "Open WAV").clicked() {
                    actions.push(Action::OpenFile(path.to_owned()));
                    ui.close_menu();
                }
                if button(ui, "Save WAV").clicked() {
                    *save_requested = true;
                    ui.close_menu();
                }
            });
            for (label, items) in [
                (
                    "Edit",
                    &[
                        ("Undo", Edit::Undo),
                        ("Trim to selection", Edit::Trim),
                        ("Silence", Edit::Silence),
                    ][..],
                ),
                (
                    "Level",
                    &[
                        ("Normalize", Edit::Normalize),
                        ("Fade in", Edit::FadeIn),
                        ("Fade out", Edit::FadeOut),
                    ][..],
                ),
                ("Effects", &[("Reverse", Edit::Reverse)][..]),
            ] {
                ui.menu_button(label, |ui| {
                    for &(name, op) in items {
                        if button(ui, name).clicked() {
                            *edit = Some(op);
                            ui.close_menu();
                        }
                    }
                });
            }
        });
        if button(ui, "Audio Panel").clicked() {
            actions.push(Action::Launch(AppKind::Audio));
        }
        ui.menu_button("Help", |ui| {
            ui.set_max_width(270.);
            ui.label("Drag across either waveform to select time.");
            ui.label("Play auditions the selection. Trim keeps only the selection.");
            ui.label("Undo restores the previous edit or recording.");
            ui.label("Open a 16-bit PCM WAV from Directory View or enter its path below.");
            ui.label("Save writes stereo WAV. Record replaces the clip when you stop.");
        });
    });
}

fn waveform(ui: &mut Ui, editor: &mut Editor) {
    let size = vec2(
        ui.available_width().max(80.),
        (ui.available_height() - 72.).clamp(128., 340.),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let view = editor.view.clone();
    let pixel =
        |i: usize| rect.left() + rect.width() * (i as f32 - view.start as f32) / view.len() as f32;
    let index = |x: f32| {
        view.start + (((x - rect.left()) / rect.width()).clamp(0., 1.) * view.len() as f32) as usize
    };
    if editor.capture.is_none()
        && (response.dragged() || response.clicked() || response.drag_stopped())
        && let Some(pos) = response.interact_pointer_pos()
    {
        if response.drag_started() || response.clicked() {
            editor.anchor =
                index(ui.input(|i| i.pointer.press_origin()).unwrap_or(pos).x).min(view.end - 1);
            editor.stop();
        }
        let here = index(pos.x);
        let lo = editor.anchor.min(here);
        let hi = editor.anchor.max(here);
        editor.selection = if response.clicked() {
            lo..editor.frames.len()
        } else {
            lo..hi.max(lo + 1)
        };
    }
    let p = ui.painter_at(rect);
    bevel(&p, rect, FACE, true);
    let graph = Rect::from_min_max(rect.min + vec2(3., 24.), rect.max - vec2(3., 3.));
    let mut shade = graph;
    shade.min.x = pixel(editor.selection.start).max(graph.left());
    shade.max.x = pixel(editor.selection.end).min(graph.right());
    if shade.is_positive() {
        p.rect_filled(shade, 0., Color32::from_rgb(180, 184, 198));
    }
    let ticks = (rect.width() / 85.).max(1.) as usize;
    for i in 0..ticks {
        let x = rect.left() + i as f32 * rect.width() / ticks as f32;
        p.text(
            pos2(x + 5., rect.top() + 4.),
            Align2::LEFT_TOP,
            format!("{:.3}s", index(x) as f32 / editor.rate as f32),
            FontId::monospace(11.),
            INK,
        );
    }
    let cols = graph.width().ceil() as usize;
    for (ch, ink) in [Color32::from_rgb(0, 91, 14), Color32::from_rgb(0, 25, 118)]
        .into_iter()
        .enumerate()
    {
        let mid = graph.top() + graph.height() * (0.25 + ch as f32 * 0.5);
        p.hline(graph.x_range(), mid, Stroke::new(1.0_f32, ink));
        for (x, column) in editor.columns(cols).iter().enumerate() {
            let (min, max) = column[ch];
            let scale = graph.height() * 0.24 / 32768.;
            p.vline(
                graph.left() + x as f32,
                mid - max as f32 * scale..=mid - min as f32 * scale + 0.8,
                Stroke::new(1.0_f32, ink),
            );
        }
    }
    if let Some(t) = &editor.transport
        && !t.recording()
    {
        p.vline(
            pixel(t.cursor()),
            rect.y_range(),
            Stroke::new(1.5_f32, Color32::DARK_RED),
        );
    }
}
