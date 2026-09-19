//! Spatial keyboard navigation and rectangle selection for icon collections.
use bevy_egui::egui::*;
use std::collections::BTreeSet;

#[derive(Clone, Default)]
pub struct Selection {
    pub items: BTreeSet<usize>,
    pub primary: Option<usize>,
    before_drag: BTreeSet<usize>,
}
impl Selection {
    pub fn load(ui: &Ui, id: Id) -> Self {
        ui.data(|data| data.get_temp(id)).unwrap_or_default()
    }
    pub fn selected(&self, index: usize, fallback: Option<usize>) -> bool {
        self.items.contains(&index) || self.primary.is_none() && fallback == Some(index)
    }
}

pub fn interact(
    ui: &mut Ui,
    background: &Response,
    icons: &[(usize, Response)],
    mut selection: Selection,
) -> Selection {
    let additive = ui.input(|i| i.modifiers.shift || i.modifiers.ctrl || i.modifiers.command);
    for (index, response) in icons {
        if response.clicked() || response.secondary_clicked() || response.drag_started() {
            if !additive && !selection.items.contains(index) {
                selection.items.clear();
            }
            if additive && response.clicked() && selection.items.contains(index) {
                selection.items.remove(index);
            } else {
                selection.items.insert(*index);
            }
            selection.primary = Some(*index);
            background.request_focus();
        }
    }
    if background.clicked() && ui.input(|i| i.pointer.any_released()) {
        if !additive {
            selection.items.clear();
            selection.primary = None;
        }
        background.request_focus();
    }
    if background.drag_started() {
        selection.before_drag = if additive {
            selection.items.clone()
        } else {
            BTreeSet::new()
        };
        background.request_focus();
    }
    if (background.dragged() || background.drag_stopped())
        && let Some((origin, end)) =
            ui.input(|i| i.pointer.press_origin().zip(i.pointer.interact_pos()))
    {
        let rect = Rect::from_two_pos(origin, end).intersect(background.rect);
        selection.items = selection.before_drag.clone();
        selection.items.extend(
            icons
                .iter()
                .filter(|(_, response)| response.rect.intersects(rect))
                .map(|(index, _)| *index),
        );
        selection.primary = selection.items.first().copied();
        if background.dragged() {
            ui.painter()
                .rect_filled(rect, 0., Color32::from_rgba_unmultiplied(120, 130, 200, 35));
            ui.painter().rect_stroke(
                rect,
                0.,
                Stroke::new(1_f32, Color32::from_rgb(235, 230, 160)),
            );
        }
        ui.ctx().request_repaint();
    }
    if background.has_focus() {
        for (key, direction) in [
            (Key::ArrowLeft, vec2(-1., 0.)),
            (Key::ArrowRight, vec2(1., 0.)),
            (Key::ArrowUp, vec2(0., -1.)),
            (Key::ArrowDown, vec2(0., 1.)),
        ] {
            if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                let positions: Vec<_> = icons
                    .iter()
                    .map(|(id, response)| (*id, response.rect.center()))
                    .collect();
                if let Some(next) = neighbor(&positions, selection.primary, direction) {
                    selection.primary = Some(next);
                    if !additive {
                        selection.items.clear();
                    }
                    selection.items.insert(next);
                    if let Some((_, response)) = icons.iter().find(|(id, _)| *id == next) {
                        ui.scroll_to_rect(response.rect, None);
                    }
                    ui.ctx().request_repaint();
                }
            }
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::A)) {
            selection.items = icons.iter().map(|(index, _)| *index).collect();
            selection.primary = selection.items.first().copied();
        }
    }
    ui.data_mut(|data| data.insert_temp(background.id, selection.clone()));
    selection
}

fn neighbor(positions: &[(usize, Pos2)], current: Option<usize>, direction: Vec2) -> Option<usize> {
    let Some((_, origin)) = positions.iter().find(|(id, _)| Some(*id) == current) else {
        return positions.first().map(|(id, _)| *id);
    };
    positions
        .iter()
        .filter_map(|(id, pos)| {
            let delta = *pos - *origin;
            let along = delta.dot(direction);
            (along > 1.).then_some((
                *id,
                along + 4. * (delta.x * direction.y - delta.y * direction.x).abs(),
            ))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}
