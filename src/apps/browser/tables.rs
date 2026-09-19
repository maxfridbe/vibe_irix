//! Responsive Markdown grids, retaining links and images inside each cell.
use super::{
    document::{Block, show_block},
    images::Images,
};
use bevy_egui::egui::*;
#[derive(Clone)]
pub(super) struct Table {
    pub layout: bool,
    pub legacy: bool,
    pub weights: Vec<f32>,
    pub alignment: Vec<pulldown_cmark::Alignment>,
    pub rows: Vec<Vec<Block>>,
}
impl Table {
    pub fn show(
        &self,
        ui: &mut Ui,
        id: impl std::hash::Hash,
        url: &str,
        zoom: f32,
        images: &mut Images,
    ) -> Option<String> {
        let columns = self.alignment.len();
        if columns == 0 {
            return None;
        }
        let narrowest = if self.weights.len() == columns {
            ui.available_width() * self.weights.iter().copied().fold(f32::INFINITY, f32::min)
                / self.weights.iter().sum::<f32>()
        } else {
            ui.available_width() / columns as f32
        };
        if self.layout && !self.legacy && narrowest < 140. * zoom {
            let mut clicked = None;
            for cell in self.rows.iter().flatten() {
                if let Some(link) = show_block(ui, cell, url, zoom, images) {
                    clicked = Some(link);
                }
                if !cell.spans.is_empty() {
                    ui.add_space(8. * zoom);
                }
            }
            return clicked;
        }
        let preferred: Vec<f32> = (0..columns)
            .map(|col| {
                self.rows
                    .iter()
                    .filter_map(|r| r.get(col))
                    .map(|c| c.preferred_width(zoom))
                    .fold(80. * zoom, f32::max)
            })
            .collect();
        let available = (ui.available_width() - 2.).max(1.);
        let widths = if self.layout && self.weights.len() == columns {
            if self.legacy {
                legacy_widths(&self.weights, available, zoom)
            } else {
                let total: f32 = self.weights.iter().sum();
                self.weights.iter().map(|v| available * v / total).collect()
            }
        } else {
            widths(&preferred, available, zoom)
        };
        let total: f32 = widths.iter().sum();
        let mut clicked = None;
        ScrollArea::horizontal()
            .id_salt(id)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_min_width(total);
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                for (index, row) in self.rows.iter().enumerate() {
                    if index == 0 && row.iter().all(|cell| cell.spans.is_empty()) {
                        continue;
                    }
                    let background = ui.painter().add(Shape::Noop);
                    let response = ui.horizontal_top(|ui| {
                        for (col, width) in widths.iter().enumerate() {
                            ui.allocate_ui_with_layout(
                                vec2(*width, 0.),
                                Layout::top_down(Align::Min),
                                |ui| {
                                    ui.set_width(*width);
                                    Frame::none()
                                        .inner_margin(if self.legacy {
                                            2. * zoom
                                        } else {
                                            6. * zoom
                                        })
                                        .show(ui, |ui| {
                                            ui.set_width(
                                                (*width
                                                    - if self.legacy { 4. } else { 12. } * zoom)
                                                    .max(1.),
                                            );
                                            if let Some(cell) = row.get(col) {
                                                let mut cell = cell.clone();
                                                cell.strong |= index == 0;
                                                cell.alignment = Some(match self.alignment[col] {
                                                    pulldown_cmark::Alignment::Center => {
                                                        Align::Center
                                                    }
                                                    pulldown_cmark::Alignment::Right => Align::Max,
                                                    _ => Align::Min,
                                                });
                                                if let Some(link) =
                                                    show_block(ui, &cell, url, zoom, images)
                                                {
                                                    clicked = Some(link);
                                                }
                                            }
                                        });
                                },
                            );
                        }
                    });
                    let rect = response.response.rect;
                    if self.layout {
                        continue;
                    }
                    ui.painter().set(
                        background,
                        Shape::rect_filled(
                            rect,
                            0.,
                            if index == 0 {
                                Color32::from_gray(230)
                            } else {
                                Color32::WHITE
                            },
                        ),
                    );
                    ui.painter().rect_stroke(
                        rect,
                        0.,
                        Stroke::new(1.0_f32, Color32::from_gray(155)),
                    );
                    let mut x = rect.left();
                    for width in &widths {
                        x += width;
                        ui.painter().line_segment(
                            [pos2(x, rect.top()), pos2(x, rect.bottom())],
                            Stroke::new(1.0_f32, Color32::from_gray(155)),
                        );
                    }
                }
            });
        clicked
    }
}
fn legacy_widths(preferred: &[f32], available: f32, zoom: f32) -> Vec<f32> {
    let fixed: f32 = preferred.iter().filter(|v| **v <= 80.).sum::<f32>() * zoom;
    let flexible: f32 = preferred.iter().filter(|v| **v > 80.).sum();
    let total: f32 = preferred.iter().sum();
    preferred
        .iter()
        .map(|v| {
            if flexible == 0. {
                return available * v / total;
            }
            if *v <= 80. {
                return v * zoom;
            }
            (available - fixed).max(80. * zoom) * v / flexible
        })
        .collect()
}

fn widths(preferred: &[f32], available: f32, zoom: f32) -> Vec<f32> {
    let minimum = 80. * zoom;
    let free = (available - minimum * preferred.len() as f32).max(0.);
    let weights: Vec<f32> = preferred.iter().map(|p| (p - minimum).max(1.)).collect();
    let total: f32 = weights.iter().sum();
    weights
        .iter()
        .map(|w| minimum + free * w / total.max(1.))
        .collect()
}
#[cfg(test)]
mod tests {
    #[test]
    fn columns_fit_or_scroll_without_collapsing() {
        assert_eq!(super::widths(&[200.; 3], 600., 1.), vec![200.; 3]);
        assert_eq!(super::widths(&[200.; 3], 150., 1.), vec![80.; 3]);
        let widths = super::widths(&[80., 320.], 600., 1.);
        assert!(widths[1] > widths[0] * 2.);
        assert!((widths.iter().sum::<f32>() - 600.).abs() < 0.01);
    }
}
