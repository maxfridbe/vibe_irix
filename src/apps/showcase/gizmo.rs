//! Companion tool window. State is keyed by document ID, not window focus.
use super::*;
const TOOLS: [(&str, Option<Kind>); 11] = [
    ("Select", None),
    ("Text", Some(Kind::Text)),
    ("Logo", Some(Kind::Logo)),
    ("Line", Some(Kind::Line)),
    ("Rectangle outline", Some(Kind::RectangleOutline)),
    ("Rectangle", Some(Kind::Rectangle)),
    ("Ellipse outline", Some(Kind::EllipseOutline)),
    ("Ellipse", Some(Kind::Ellipse)),
    ("Rounded rectangle", Some(Kind::RoundedRectangle)),
    ("Triangle", Some(Kind::Triangle)),
    ("Diamond", Some(Kind::Diamond)),
];
pub(in crate::apps) fn show(ui: &mut Ui, w: &mut ShellWindow, d: &mut Desktop) {
    let Some(owner) = w.owner else {
        ui.label("Open Gizmos from an IRIS Showcase document.");
        return;
    };
    let Some(document_window) = d.windows.iter_mut().find(|window| window.id == owner) else {
        return;
    };
    let id = Id::new(("showcase", owner));
    let mut tools = ui
        .data(|data| data.get_temp::<Tools>(id))
        .unwrap_or_default();
    let mut document = document_window.showcase.take().unwrap_or_default();
    crate::scroll::styled_pane(
        ui,
        Id::new(("gizmo-scroll", w.id)),
        ui.available_height(),
        FACE,
        crate::scroll::PaneStyle::default(),
        |ui| {
            ui.label("Edit    Utilities");
            ui.separator();
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(158.);
                    section_label(ui, "Colors:");
                    ui.label("Fill Color");
                    let size = if control_height(ui) >= 40. { 44. } else { 19. };
                    let columns = if size > 30. { 3 } else { 8 };
                    egui_palette(ui, &mut tools, size, columns);
                });
                ui.vertical(|ui| {
                    section_label(ui, "Create:");
                    Grid::new(("gizmo-icons", owner))
                        .spacing(vec2(3., 3.))
                        .show(ui, |ui| {
                            for (i, (label, kind)) in TOOLS.iter().enumerate() {
                                let size = control_height(ui).max(32.);
                                let (_, rect) = ui.allocate_space(vec2(size, size));
                                let response = ui.interact(
                                    rect,
                                    Id::new(("showcase-tool", owner, *label)),
                                    Sense::click(),
                                );
                                bevel(ui.painter(), rect, FACE, tools.kind == *kind);
                                icon(ui.painter(), rect.shrink(6.), *kind);
                                response.widget_info(|| {
                                    WidgetInfo::labeled(WidgetType::Button, true, *label)
                                });
                                if response.clicked() {
                                    tools.kind = *kind;
                                }
                                response.on_hover_text(*label);
                                if i % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                });
            });
            ui.separator();
            let selected_label = TOOLS
                .iter()
                .find(|(_, kind)| *kind == tools.kind)
                .map_or("Select", |(name, _)| *name);
            ui.label(format!("Tool: {selected_label}"));
            ui.label("Text:");
            ui.add(crate::widgets::text_box(
                TextEdit::singleline(&mut tools.text).desired_width(ui.available_width()),
            ));
            ui.horizontal_wrapped(|ui| {
                if button(ui, "Apply color").clicked()
                    && let Some(index) = tools.selected
                {
                    tools.remember(&document);
                    if let Some(item) = document.pages[document.current].items.get_mut(index) {
                        item.fill = tools.color;
                        document_window.dirty = true;
                    }
                }
                if button(ui, "Duplicate").clicked()
                    && let Some(index) = tools.selected
                    && let Some(mut item) =
                        document.pages[document.current].items.get(index).cloned()
                {
                    tools.remember(&document);
                    item.bounds[0] = (item.bounds[0] + 16.).min(799.);
                    item.bounds[1] = (item.bounds[1] + 16.).min(999.);
                    document.pages[document.current].items.push(item);
                    tools.selected = Some(document.pages[document.current].items.len() - 1);
                    document_window.dirty = true;
                }
                for (label, front) in [("Raise", true), ("Lower", false)] {
                    if button(ui, label).clicked()
                        && let Some(index) = tools.selected
                        && index < document.pages[document.current].items.len()
                    {
                        tools.remember(&document);
                        let items = &mut document.pages[document.current].items;
                        let item = items.remove(index);
                        let dest = if front { items.len() } else { 0 };
                        items.insert(dest, item);
                        tools.selected = Some(dest);
                        document_window.dirty = true;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Page zoom:");
                if button(ui, "−").clicked() {
                    tools.zoom = (tools.zoom / 1.2).max(0.2);
                }
                if button(ui, "+").clicked() {
                    tools.zoom = (tools.zoom * 1.2).min(2.);
                }
            });
            ui.label("Select an icon, then draw on the page.");
        },
    );
    document_window.showcase = Some(document);
    ui.data_mut(|data| data.insert_temp(id, tools));
}
fn egui_palette(ui: &mut Ui, tools: &mut Tools, size: f32, columns: usize) {
    Grid::new("colors")
        .min_col_width(0.)
        .min_row_height(0.)
        .spacing(Vec2::ZERO)
        .show(ui, |ui| {
            for i in 0..64 {
                let hue = (i % 8) as f32 / 8.;
                let row = i / 8;
                let color: Color32 = if row == 7 {
                    Color32::from_gray(((i % 8) * 255 / 7) as u8)
                } else {
                    ecolor::Hsva::new(hue, 0.8 - row as f32 * 0.08, 0.35 + row as f32 * 0.10, 1.)
                        .into()
                };
                let (_, rect) = ui.allocate_space(vec2(size, size));
                let response = ui.interact(rect, ui.id().with(i), Sense::click());
                ui.painter().rect_filled(rect, 0., color);
                ui.painter()
                    .rect_stroke(rect, 0., Stroke::new(1.0_f32, SHADOW));
                let rgb = [color.r(), color.g(), color.b()];
                if tools.color == rgb {
                    ui.painter()
                        .rect_stroke(rect.shrink(2.), 0., Stroke::new(2.0_f32, LIGHT));
                }
                if response.clicked() {
                    tools.color = rgb;
                }
                if i % columns == columns - 1 {
                    ui.end_row();
                }
            }
        });
}
fn icon(p: &Painter, r: Rect, kind: Option<Kind>) {
    let stroke = Stroke::new(1.5_f32, INK);
    match kind {
        None => {
            p.add(Shape::convex_polygon(
                vec![r.min, r.left_bottom(), r.center(), r.right_center()],
                INK,
                Stroke::NONE,
            ));
        }
        Some(Kind::Text) => {
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                "T",
                FontId::proportional(r.height()),
                INK,
            );
        }
        Some(Kind::Logo) => crate::branding::draw(p, r),
        Some(Kind::Line) => {
            p.line_segment([r.left_bottom(), r.right_top()], stroke);
        }
        Some(Kind::Ellipse | Kind::EllipseOutline) => {
            p.add(if kind == Some(Kind::Ellipse) {
                Shape::ellipse_filled(r.center(), r.size() * 0.5, INK)
            } else {
                Shape::ellipse_stroke(r.center(), r.size() * 0.5, stroke)
            });
        }
        Some(Kind::Triangle | Kind::Diamond) => {
            p.add(Shape::convex_polygon(
                crate::showcase::polygon_points(
                    kind.unwrap_or(Kind::Triangle),
                    [r.left(), r.top(), r.width(), r.height()],
                )
                .into_iter()
                .map(|[x, y]| pos2(x, y))
                .collect(),
                INK,
                Stroke::NONE,
            ));
        }
        Some(Kind::RectangleOutline) => {
            p.rect_stroke(r, 0., stroke);
        }
        Some(Kind::Rectangle | Kind::RoundedRectangle) => {
            p.rect_filled(
                r,
                if kind == Some(Kind::RoundedRectangle) {
                    5.
                } else {
                    0.
                },
                INK,
            );
        }
    }
}
