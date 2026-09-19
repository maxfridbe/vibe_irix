use crate::widgets::{FACE, INK, SHADOW, bevel};
use bevy_egui::egui::*;

pub(super) fn tool(ui: &mut Ui, symbol: &str, label: &str, color: Color32, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        vec2(57., 44.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    if enabled && (response.hovered() || response.is_pointer_button_down_on()) {
        bevel(
            ui.painter(),
            rect,
            FACE,
            response.is_pointer_button_down_on(),
        );
    }
    let painter = ui.painter();
    let color = if enabled { color } else { SHADOW };
    let center = pos2(rect.center().x, rect.top() + 14.);
    let stroke = Stroke::new(1.5_f32, color);
    match label {
        "Back" | "Forward" => {
            let direction = if label == "Back" { -1. } else { 1. };
            let points = [
                (10., -4.),
                (-1., -4.),
                (-1., -9.),
                (-11., 0.),
                (-1., 9.),
                (-1., 4.),
                (10., 4.),
            ];
            let points: Vec<_> = points
                .into_iter()
                .map(|(x, y)| center + vec2(x * -direction, y))
                .collect();
            if let Some(mesh) = crate::vector::fill_path(&points, color) {
                painter.add(mesh);
            }
            for pair in points.windows(2) {
                painter.line_segment(
                    [pair[0], pair[1]],
                    Stroke::new(1.0_f32, Color32::from_gray(235)),
                );
            }
            painter.line_segment([points[6], points[0]], Stroke::new(1.0_f32, SHADOW));
        }
        "Home" => {
            painter.rect_filled(
                Rect::from_center_size(center + vec2(0., 3.), vec2(15., 14.)),
                0.,
                color,
            );
            painter.add(Shape::convex_polygon(
                vec![
                    center + vec2(-12., -2.),
                    center + vec2(0., -12.),
                    center + vec2(12., -2.),
                ],
                color,
                Stroke::NONE,
            ));
            painter.rect_filled(
                Rect::from_center_size(center + vec2(0., 6.), vec2(4., 8.)),
                0.,
                FACE,
            );
        }
        "Stop" => {
            painter.rect_filled(Rect::from_center_size(center, vec2(16., 16.)), 2., color);
        }
        "Reload" => {
            let points: Vec<_> = (0..20)
                .map(|i| {
                    let t = i as f32 / 19. * 5.;
                    center + vec2(t.cos(), t.sin()) * 9.
                })
                .collect();
            painter.add(Shape::line(points, Stroke::new(2.5_f32, color)));
            painter.add(Shape::convex_polygon(
                vec![
                    center + vec2(9., 0.),
                    center + vec2(4., -3.),
                    center + vec2(12., -5.),
                ],
                color,
                Stroke::NONE,
            ));
        }
        "Search" | "Smaller" | "Larger" => {
            painter.circle_stroke(center - vec2(2., 2.), 8., stroke);
            painter.line_segment(
                [center + vec2(4., 4.), center + vec2(12., 12.)],
                Stroke::new(3.0_f32, color),
            );
            painter.line_segment([center + vec2(-6., -2.), center + vec2(2., -2.)], stroke);
            if label == "Larger" {
                painter.line_segment([center + vec2(-2., -6.), center + vec2(-2., 2.)], stroke);
            }
        }
        "Guide" => {
            let paper = Rect::from_center_size(center, vec2(16., 20.));
            bevel(painter, paper, Color32::from_rgb(233, 220, 200), false);
            painter.line_segment(
                [
                    paper.left_top() + vec2(3., 4.),
                    paper.right_top() + vec2(-3., 4.),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    paper.left_top() + vec2(3., 8.),
                    paper.right_top() + vec2(-3., 8.),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    paper.left_top() + vec2(3., 12.),
                    paper.right_top() + vec2(-5., 12.),
                ],
                stroke,
            );
        }
        _ => {
            painter.text(
                center,
                Align2::CENTER_CENTER,
                symbol,
                FontId::proportional(22.),
                color,
            );
        }
    }
    painter.text(
        pos2(rect.center().x, rect.bottom() - 9.),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.),
        if enabled { INK } else { SHADOW },
    );
    response.clicked()
}
