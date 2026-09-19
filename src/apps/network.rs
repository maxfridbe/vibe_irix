//! Netstat/NetLook-inspired application view over the virtual network interface.
use super::*;
use crate::network::{Status, driver};
#[derive(Clone, Default)]
struct History {
    samples: std::collections::VecDeque<f32>,
    last: f64,
    bytes: u64,
}
pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow) {
    let snapshot = driver().snapshot();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Interface: vnet0").strong());
        let mut online = snapshot.online;
        if checkbox(ui, &mut online, "Online").changed() {
            driver().set_online(online);
        }
        if button(ui, "Clear completed").clicked() {
            driver().clear_completed();
        }
        ui.label(format!(
            "{} active / {} requests",
            snapshot.active, snapshot.total
        ));
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(format!("Submitted payload: {} B", snapshot.sent));
        ui.label(format!("Received payload: {} B", snapshot.received));
    });
    let key = Id::new(("network-history", w.id));
    let mut history = ui
        .data(|data| data.get_temp::<History>(key))
        .unwrap_or_default();
    let now = ui.input(|i| i.time);
    if now - history.last >= 0.5 {
        let rate = snapshot.received.saturating_sub(history.bytes) as f32
            / (now - history.last).max(0.001) as f32;
        history.samples.push_back(rate);
        if history.samples.len() > 120 {
            history.samples.pop_front();
        }
        history.last = now;
        history.bytes = snapshot.received;
    }
    graph(ui, &history.samples);
    ui.data_mut(|data| data.insert_temp(key, history));
    ui.horizontal_wrapped(|ui| {
        for (tab, title) in ["Connections", "Host access"].iter().enumerate() {
            if button(ui, title).clicked() {
                w.tab = tab;
            }
        }
    });
    if w.tab == 1 {
        ui.label(RichText::new("Outbound HTTP / HTTPS access").strong());
        ui.label("Allowed by default while online. Blocks include subdomains and redirects.");
        ui.horizontal_wrapped(|ui| {
            ui.add(crate::widgets::text_box(
                TextEdit::singleline(&mut w.input)
                    .hint_text("hostname")
                    .desired_width(240.),
            ));
            if button(ui, "Block host").clicked() {
                w.status = match driver().block(&w.input, true) {
                    Ok(()) => "Host blocked".into(),
                    Err(e) => e,
                };
            }
        });
        crate::scroll::vertical(
            ui,
            Id::new(("network-policy", w.id)),
            ui.available_height() - 45.,
            |ui| {
                for host in &snapshot.blocked {
                    ui.horizontal(|ui| {
                        ui.label(host);
                        if button(ui, "Allow").clicked() {
                            let _ = driver().block(host, false);
                        }
                    });
                }
                if snapshot.blocked.is_empty() {
                    ui.label("No host blocks.");
                }
            },
        );
    } else {
        ui.horizontal(|ui| {
            ui.label("Filter:");
            ui.add(crate::widgets::text_box(
                TextEdit::singleline(&mut w.input).desired_width(ui.available_width()),
            ));
        });
        let query = w.input.to_lowercase();
        crate::scroll::both_pane(
            ui,
            Id::new(("network-connections", w.id)),
            (ui.available_height() - 48.).max(80.),
            Color32::from_rgb(225, 225, 212),
            |ui, viewport, _| {
                ui.set_min_width(viewport.x.max(740.));
                Grid::new(("network-grid", w.id))
                    .striped(true)
                    .min_col_width(55.)
                    .max_col_width(240.)
                    .show(ui, |ui| {
                        for label in [
                            "ID",
                            "Application",
                            "Destination",
                            "State",
                            "HTTP",
                            "Rx bytes",
                            "ms",
                        ] {
                            ui.label(RichText::new(label).strong());
                        }
                        ui.end_row();
                        for r in snapshot.records.iter().rev().filter(|r| {
                            format!("{} {}", r.source, r.destination)
                                .to_lowercase()
                                .contains(&query)
                        }) {
                            ui.label(r.id.to_string());
                            ui.add_sized(
                                vec2(170., control_height(ui)),
                                Label::new(&r.source).truncate(),
                            )
                            .on_hover_text(&r.source);
                            let response = ui.add_sized(
                                vec2(240., control_height(ui)),
                                Label::new(&r.destination).truncate().sense(Sense::click()),
                            );
                            response.clone().on_hover_text(format!(
                                "{} {}\n{}\nRedirects: {}",
                                r.method,
                                r.destination,
                                r.error,
                                r.hops.join(" → ")
                            ));
                            response.context_menu(|ui| {
                                if !r.host.is_empty() && button(ui, "Block this host").clicked() {
                                    let _ = driver().block(&r.host, true);
                                    ui.close_menu();
                                }
                            });
                            ui.label(RichText::new(format!("{:?}", r.status)).color(
                                match r.status {
                                    Status::Running => Color32::from_rgb(25, 80, 150),
                                    Status::Complete => Color32::from_rgb(20, 95, 55),
                                    _ => Color32::from_rgb(150, 45, 25),
                                },
                            ));
                            ui.label(r.code.map_or_else(|| "—".into(), |v| v.to_string()));
                            ui.label(r.received.to_string());
                            ui.label(r.elapsed_ms.to_string());
                            ui.end_row();
                        }
                    });
            },
        );
    }
    status_line(
        ui,
        if w.status.is_empty() {
            "Application HTTP activity • bodies and headers are not logged"
        } else {
            &w.status
        },
    );
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(500));
}
fn graph(ui: &mut Ui, values: &std::collections::VecDeque<f32>) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 80.), Sense::hover());
    bevel(ui.painter(), rect, Color32::from_rgb(33, 45, 42), true);
    let graph = rect.shrink2(vec2(8., 12.));
    let max = values.iter().copied().fold(1024_f32, f32::max);
    for i in 1..4 {
        let y = graph.top() + graph.height() * i as f32 / 4.;
        ui.painter().line_segment(
            [pos2(graph.left(), y), pos2(graph.right(), y)],
            Stroke::new(1.0_f32, Color32::from_rgb(65, 82, 70)),
        );
    }
    let points: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            pos2(
                graph.right() - (values.len() - 1 - i) as f32 * graph.width() / 119.,
                graph.bottom() - v / max * graph.height(),
            )
        })
        .collect();
    if points.len() > 1 {
        ui.painter().add(Shape::line(
            points,
            Stroke::new(1.5_f32, Color32::from_rgb(150, 224, 141)),
        ));
    }
    ui.painter().text(
        rect.min + vec2(5., 3.),
        Align2::LEFT_TOP,
        format!("Receive traffic  {:.0} B/s peak", max),
        FontId::monospace(11.),
        Color32::LIGHT_GREEN,
    );
}
