use super::*;

pub(super) fn desks(ui: &mut Ui, d: &mut Desktop, actions: &mut Vec<Action>) {
    ui.label("Choose a desk. Each desk keeps its own windows.");
    ui.horizontal_wrapped(|ui| {
        for desk in 0..4 {
            let (r, response) = ui.allocate_exact_size(vec2(175., 83.), Sense::click());
            bevel(
                ui.painter(),
                r,
                if desk == d.desk {
                    Color32::from_rgb(132, 126, 158)
                } else {
                    Color32::from_rgb(78, 111, 149)
                },
                false,
            );
            for w in d.windows.iter().filter(|w| w.on_desk(desk) && !w.minimized) {
                let mini = Rect::from_min_size(
                    r.min + vec2(w.pos[0] / 10., w.pos[1] / 14.),
                    vec2(w.size[0] / 10., w.size[1] / 14.),
                )
                .intersect(r.shrink(3.));
                ui.painter().rect_filled(mini, 0., FACE);
                ui.painter()
                    .rect_stroke(mini, 0., Stroke::new(1.0_f32, SHADOW));
            }
            ui.painter().text(
                r.left_bottom() + vec2(8., -7.),
                Align2::LEFT_BOTTOM,
                format!("Desk {}", desk + 1),
                FontId::proportional(13.),
                Color32::WHITE,
            );
            if response.clicked() {
                actions.push(Action::SwitchDesk(desk));
            }
        }
    });
    ui.horizontal(|ui| {
        if button(ui, "Tile windows").clicked() {
            actions.push(Action::Tile);
        }
        if button(ui, "Cascade").clicked() {
            actions.push(Action::Cascade);
        }
    });
}
