use super::*;
pub(super) fn show(ui: &mut Ui, mixer: &mut crate::audio::Mixer) {
    ui.horizontal_wrapped(|ui| {
        section_label(ui, "Audio Panel");
        if button(ui, "Default").clicked() {
            let available = mixer.output_available;
            *mixer = crate::audio::Mixer::default();
            mixer.output_available = available;
        }
        checkbox(ui, &mut mixer.test_tone, "Test tone");
    });
    crate::scroll::vertical(
        ui,
        Id::new("audio-panel-content"),
        ui.available_height(),
        |ui| {
            ui.horizontal_wrapped(|ui| {
                let input_levels = mixer
                    .meter
                    .then(|| [mixer.level_db(0, false), mixer.level_db(1, false)]);
                bank(
                    ui,
                    "Analog In",
                    "Virtual tone input",
                    &mut mixer.input,
                    input_levels,
                    false,
                );
                let levels = mixer
                    .meter
                    .then(|| [mixer.level_db(0, true), mixer.level_db(1, true)]);
                bank(
                    ui,
                    "Analog Out",
                    "Speaker / Line Out",
                    &mut mixer.output,
                    levels,
                    true,
                );
            });
            ui.horizontal_wrapped(|ui| {
                checkbox(ui, &mut mixer.meter, "Meter");
                checkbox(ui, &mut mixer.monitor, "Monitor");
                checkbox(ui, &mut mixer.mute, "Mute");
            });
            ui.label(if mixer.editor_peak != [0.; 2] {
                "SoundEditor • stereo playback"
            } else {
                "44.1 kHz • stereo test signal"
            });
            ui.label(if mixer.output_available || mixer.editor_peak != [0.; 2] {
                "Output connected"
            } else {
                "No audio output device; virtual meters remain available"
            });
            if mixer.test_tone && mixer.meter {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(33));
            }
        },
    );
}
fn bank(
    ui: &mut Ui,
    label: &str,
    source: &str,
    gains: &mut [f32; 2],
    levels: Option<[f32; 2]>,
    selected: bool,
) {
    Frame::none()
        .inner_margin(6.)
        .stroke(Stroke::new(
            1.0_f32,
            if selected {
                Color32::from_rgb(180, 35, 40)
            } else {
                SHADOW
            },
        ))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(140.);
                section_label(ui, label);
                ui.label(RichText::new(source).italics());
                ui.horizontal(|ui| {
                    for channel in 0..2 {
                        ui.vertical(|ui| {
                            ui.label(if channel == 0 { "L" } else { "R" });
                            fader(
                                ui,
                                Id::new(("audio-fader", label, channel)),
                                &mut gains[channel],
                                levels.map(|v| v[channel]),
                            );
                            ui.label(format!("{:.0}%", gains[channel] * 100.));
                            if let Some(db) = levels {
                                ui.label(format!("{:.0} dB", db[channel]));
                            }
                        });
                    }
                });
            });
        });
}
fn fader(ui: &mut Ui, id: Id, value: &mut f32, level: Option<f32>) {
    let width = control_height(ui).max(28.);
    let (_, rect) = ui.allocate_space(vec2(width + 15., 170.));
    let mut response = ui.interact(rect, id, Sense::click_and_drag());
    let track = Rect::from_min_size(rect.min, vec2(width, rect.height()));
    bevel(ui.painter(), track, Color32::from_gray(132), true);
    let travel = track.shrink2(vec2(0., 12.));
    let before = *value;
    if (response.clicked() || response.dragged())
        && let Some(p) = response.interact_pointer_pos()
    {
        *value = (1. - (p.y - travel.top()) / travel.height()).clamp(0., 1.);
    }
    if response.has_focus() {
        *value = (*value
            + ui.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    0.02
                } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    -0.02
                } else {
                    0.
                }
            }))
        .clamp(0., 1.);
    }
    if *value != before {
        response.mark_changed();
    }
    response
        .widget_info(|| WidgetInfo::slider(ui.is_enabled(), (*value * 100.) as f64, "Audio level"));
    let thumb = Rect::from_center_size(
        pos2(track.center().x, travel.bottom() - *value * travel.height()),
        vec2(width - 4., control_height(ui).min(40.)),
    );
    bevel(
        ui.painter(),
        thumb,
        FACE,
        response.is_pointer_button_down_on(),
    );
    ui.painter().line_segment(
        [
            thumb.left_center() + vec2(3., 0.),
            thumb.right_center() - vec2(3., 0.),
        ],
        Stroke::new(1.0_f32, SHADOW),
    );
    let meter = Rect::from_min_max(pos2(track.right() + 4., track.top()), rect.max);
    ui.painter().rect_filled(meter, 0., Color32::from_gray(38));
    if let Some(db) = level {
        let visible = ((db + 60.) / 60.).clamp(0., 1.);
        for segment in 0..24 {
            if segment as f32 / 24. >= visible {
                continue;
            }
            let y = meter.bottom() - (segment + 1) as f32 * meter.height() / 24.;
            let color = if segment > 21 {
                Color32::from_rgb(230, 50, 35)
            } else if segment > 17 {
                Color32::from_rgb(240, 200, 40)
            } else {
                Color32::from_rgb(35, 195, 55)
            };
            ui.painter().rect_filled(
                Rect::from_min_size(
                    pos2(meter.left() + 1., y),
                    vec2(meter.width() - 2., meter.height() / 24. - 1.),
                ),
                0.,
                color,
            );
        }
    }
}
