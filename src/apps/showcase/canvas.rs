use super::*;
pub(super) fn show(ui: &mut Ui, doc: &mut Document, tools: &mut Tools, dirty: &mut bool) {
    ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let size = vec2(800., 1000.) * tools.zoom;
            let (outer, _) = ui.allocate_exact_size(size + vec2(24., 24.), Sense::hover());
            let page = Rect::from_min_size(outer.min + vec2(24., 24.), size);
            let response =
                ui.interact(page, ui.id().with("showcase-page"), Sense::click_and_drag());
            let position = response
                .interact_pointer_pos()
                .map(|p| (p - page.min) / tools.zoom);
            let to_point = |v: Vec2| pos2(v.x.clamp(0., 800.), v.y.clamp(0., 1000.));
            if response.clicked()
                && let Some(position) = position
            {
                let p = to_point(position);
                match tools.kind {
                    None => {
                        tools.selected = doc.pages[doc.current]
                            .items
                            .iter()
                            .rposition(|item| item_rect(item).contains(p))
                    }
                    Some(kind) => {
                        tools.remember(doc);
                        doc.pages[doc.current].items.push(Item {
                            kind,
                            bounds: [
                                p.x,
                                p.y,
                                if kind == Kind::Logo { 180. } else { 120. },
                                if kind == Kind::Logo { 180. } else { 50. },
                            ],
                            fill: tools.color,
                            text: tools.text.clone(),
                        });
                        *dirty = true;
                    }
                }
            }
            if response.drag_started() {
                let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(page.min);
                let start = to_point((origin - page.min) / tools.zoom);
                tools.remember(doc);
                if tools.kind.is_none() {
                    tools.selected = doc.pages[doc.current]
                        .items
                        .iter()
                        .rposition(|item| item_rect(item).contains(start));
                } else {
                    tools.start = Some(start);
                }
            }
            if response.dragged()
                && tools.kind.is_none()
                && let Some(index) = tools.selected
                && let Some(item) = doc.pages[doc.current].items.get_mut(index)
            {
                let delta = response.drag_delta() / tools.zoom;
                item.bounds[0] =
                    (item.bounds[0] + delta.x).clamp(0., 800. - item.bounds[2].min(800.));
                item.bounds[1] =
                    (item.bounds[1] + delta.y).clamp(0., 1000. - item.bounds[3].min(1000.));
                *dirty = true;
            }
            if response.drag_stopped()
                && let (Some(start), Some(end), Some(kind)) =
                    (tools.start.take(), position, tools.kind)
            {
                let rect = Rect::from_two_pos(start, to_point(end));
                doc.pages[doc.current].items.push(Item {
                    kind,
                    bounds: [
                        rect.left(),
                        rect.top(),
                        rect.width().max(1.),
                        rect.height().max(1.),
                    ],
                    fill: tools.color,
                    text: tools.text.clone(),
                });
                *dirty = true;
            }
            let p = ui.painter();
            p.rect_filled(outer, 0., FACE);
            p.rect_filled(page, 0., Color32::from_gray(244));
            for axis in 0..2 {
                for tick in 0..=if axis == 0 { 40 } else { 50 } {
                    let offset = tick as f32 * 20. * tools.zoom;
                    let length = if tick % 5 == 0 { 12. } else { 5. };
                    let (a, b) = if axis == 0 {
                        (
                            page.left_top() + vec2(offset, -length),
                            page.left_top() + vec2(offset, 0.),
                        )
                    } else {
                        (
                            page.left_top() + vec2(-length, offset),
                            page.left_top() + vec2(0., offset),
                        )
                    };
                    p.line_segment([a, b], Stroke::new(1.0_f32, SHADOW));
                    if tick % 5 == 0 {
                        p.text(
                            if axis == 0 {
                                a - vec2(0., 9.)
                            } else {
                                a - vec2(8., 0.)
                            },
                            Align2::CENTER_CENTER,
                            (tick / 5).to_string(),
                            FontId::proportional(10.),
                            INK,
                        );
                    }
                }
            }
            let painter = p.with_clip_rect(page.intersect(ui.clip_rect()));
            for (index, item) in doc.pages[doc.current].items.iter().enumerate() {
                let rect = item_rect(item);
                let rect = Rect::from_min_size(
                    page.min + rect.min.to_vec2() * tools.zoom,
                    rect.size() * tools.zoom,
                );
                let color = Color32::from_rgb(item.fill[0], item.fill[1], item.fill[2]);
                match item.kind {
                    Kind::RectangleOutline => {
                        painter.rect_stroke(rect, 0., Stroke::new(3. * tools.zoom, color));
                    }
                    Kind::EllipseOutline => {
                        painter.add(Shape::ellipse_stroke(
                            rect.center(),
                            rect.size() * 0.5,
                            Stroke::new(3. * tools.zoom, color),
                        ));
                    }
                    Kind::RoundedRectangle => {
                        painter.rect_filled(rect, rect.width().min(rect.height()) * 0.2, color);
                    }
                    Kind::Triangle | Kind::Diamond => {
                        let vertices = crate::showcase::polygon_points(
                            item.kind,
                            [rect.left(), rect.top(), rect.width(), rect.height()],
                        )
                        .into_iter()
                        .map(|[x, y]| pos2(x, y))
                        .collect();
                        painter.add(Shape::convex_polygon(vertices, color, Stroke::NONE));
                    }
                    Kind::Rectangle => {
                        painter.rect_filled(rect, 0., color);
                    }
                    Kind::Ellipse => {
                        painter.add(Shape::ellipse_filled(
                            rect.center(),
                            rect.size() * 0.5,
                            color,
                        ));
                    }
                    Kind::Line => {
                        painter.line_segment(
                            [rect.min, rect.max],
                            Stroke::new(3. * tools.zoom, color),
                        );
                    }
                    Kind::Text => {
                        painter.text(
                            rect.min,
                            Align2::LEFT_TOP,
                            &item.text,
                            FontId::proportional(24. * tools.zoom),
                            color,
                        );
                    }
                    Kind::Logo => crate::branding::draw(&painter, rect),
                }
                if Some(index) == tools.selected {
                    painter.rect_stroke(
                        rect,
                        0.,
                        Stroke::new(1.0_f32, Color32::from_rgb(40, 80, 200)),
                    );
                }
            }
            if let (Some(start), Some(end)) = (tools.start, position) {
                painter.rect_stroke(
                    Rect::from_two_pos(
                        page.min + start.to_vec2() * tools.zoom,
                        page.min + end * tools.zoom,
                    ),
                    0.,
                    Stroke::new(1.0_f32, INK),
                );
            }
        });
}
fn item_rect(item: &Item) -> Rect {
    Rect::from_min_size(
        pos2(item.bounds[0], item.bounds[1]),
        vec2(item.bounds[2], item.bounds[3]),
    )
}
