//! Browser launch card and the permanent, reference-inspired welcome page.
use crate::{
    branding,
    widgets::{FACE, bevel},
};
use bevy_egui::egui::*;

pub(super) fn show(ui: &mut Ui, height: f32, progress: f32) -> bool {
    let (area, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(area, 0., Color32::from_rgb(30, 49, 68));
    let scale = (area.width() / 550.).min(area.height() / 330.).min(1.);
    let card = Rect::from_center_size(area.center(), vec2(520., 300.) * scale);
    bevel(painter, card, FACE, false);
    let logo = Rect::from_center_size(
        card.center() - vec2(0., 44.) * scale,
        Vec2::splat(145. * scale),
    );
    branding::draw_svg(painter, logo);
    for (text, y, size, color) in [
        (
            "Markdown Navigator",
            45.,
            30.,
            Color32::from_rgb(58, 42, 88),
        ),
        (branding::VERSION.trim(), 78., 15., Color32::BLACK),
        (
            "Vibe IRIX · A simpler view of the Web",
            102.,
            14.,
            Color32::from_gray(60),
        ),
        (
            "Click or tap to continue",
            130.,
            12.,
            Color32::from_gray(80),
        ),
    ] {
        painter.text(
            card.center() + vec2(0., y) * scale,
            Align2::CENTER_CENTER,
            text,
            FontId::proportional(size * scale),
            color,
        );
    }
    let track = Rect::from_min_size(
        card.left_bottom() + vec2(12., -8.) * scale,
        vec2(card.width() - 24. * scale, 3. * scale),
    );
    painter.rect_filled(track, 0., Color32::from_gray(120));
    painter.rect_filled(
        Rect::from_min_size(
            track.min,
            vec2(track.width() * progress.clamp(0., 1.), track.height()),
        ),
        0.,
        Color32::from_rgb(80, 144, 162),
    );
    response.clicked()
}

pub(super) fn welcome(ui: &mut Ui) {
    let width = ui.available_width();
    let scale = (width / 560.).min(1.);
    let (area, _) = ui.allocate_exact_size(vec2(width, 230. * scale), Sense::hover());
    let p = ui.painter();
    p.text(
        pos2(area.center().x, area.top() + 22. * scale),
        Align2::CENTER_CENTER,
        "w  e  l  c  o  m  e",
        FontId::new(32. * scale, FontFamily::Name("serif".into())),
        Color32::from_rgb(104, 30, 69),
    );
    branding::draw_svg(
        p,
        Rect::from_center_size(
            area.center() + vec2(0., 5. * scale),
            Vec2::splat(140. * scale),
        ),
    );
    p.text(
        pos2(area.center().x, area.bottom() - 20. * scale),
        Align2::CENTER_CENTER,
        "Markdown Navigator",
        FontId::new(25. * scale, FontFamily::Name("serif-bold".into())),
        Color32::from_rgb(58, 42, 88),
    );
}
