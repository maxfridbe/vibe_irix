//! Compact Navigator bands: menu, icon toolbar, location, bookmarks and status.
use super::{state::Browser, toolbar::tool};
use crate::{
    branding,
    widgets::{FACE, INK, LIGHT, SHADOW, bevel, control_height},
};
use bevy_egui::egui::*;

pub(super) fn show(ui: &mut Ui, key: Id, browser: &mut Browser) {
    band(ui, |ui| menu(ui, key, browser));
    band(ui, |ui| tools(ui, browser));
    band(ui, |ui| location(ui, key, browser));
    if browser.search_open {
        band(ui, |ui| search(ui, browser));
    }
    band(ui, |ui| bookmarks(ui, browser));
}
fn band(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    let width = ui.available_width();
    let response = Frame::none()
        .fill(FACE)
        .inner_margin(Margin::symmetric(3., 1.))
        .show(ui, |ui| {
            ui.set_min_width((width - 6.).max(1.));
            ui.spacing_mut().item_spacing = vec2(3., 1.);
            ui.spacing_mut().button_padding = vec2(4., 2.);
            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::NONE;
            content(ui);
        });
    let rect = response.response.rect;
    ui.painter().line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, SHADOW),
    );
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, LIGHT),
    );
}
fn menu(ui: &mut Ui, key: Id, browser: &mut Browser) {
    ui.horizontal(|ui| {
        ui.menu_button(RichText::new("File").italics(), |ui| {
            if ui.button("Open Location...").clicked() {
                ui.memory_mut(|m| m.request_focus(key.with("location")));
                ui.close_menu();
            }
        });
        ui.menu_button(RichText::new("Edit").italics(), |ui| {
            if ui.button("Copy address").clicked() {
                ui.output_mut(|o| o.copied_text = browser.location.clone());
                ui.close_menu();
            }
            if ui.button("Copy Markdown").clicked() {
                ui.output_mut(|o| o.copied_text = browser.page.markdown.clone());
                ui.close_menu();
            }
        });
        ui.menu_button(RichText::new("View").italics(), |ui| {
            ui.checkbox(&mut browser.source, "Markdown source");
            if ui.button("Smaller text").clicked() {
                browser.zoom = (browser.zoom - 0.1).max(0.6);
            }
            if ui.button("Larger text").clicked() {
                browser.zoom = (browser.zoom + 0.1).min(2.);
            }
            if ui.button("Actual size").clicked() {
                browser.zoom = 1.;
            }
        });
        ui.menu_button(RichText::new("Go").italics(), |ui| {
            if ui.button("Home").clicked() {
                browser.visit("about:home", None);
                ui.close_menu();
            }
            if ui
                .add_enabled(browser.position > 0, Button::new("Back"))
                .clicked()
            {
                browser.travel(-1);
                ui.close_menu();
            }
            if ui
                .add_enabled(
                    browser.position + 1 < browser.history.len(),
                    Button::new("Forward"),
                )
                .clicked()
            {
                browser.travel(1);
                ui.close_menu();
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.menu_button(RichText::new("Help").italics(), |ui| {
                if ui.button("About Markdown Navigator").clicked() {
                    browser.started = Some(ui.input(|i| i.time));
                    browser.splash_dismissed = false;
                    ui.close_menu();
                }
                if ui.button("Navigator Guide").clicked() {
                    browser.visit("about:home", None);
                    ui.close_menu();
                }
            });
        });
    });
}
fn tools(ui: &mut Ui, browser: &mut Browser) {
    let available = ui.available_width();
    ui.horizontal_top(|ui| {
        grip(ui, 44.);
        // Reserve the logo's slot; tools wrap as the window narrows.
        ui.allocate_ui_with_layout(
            vec2((available - 60.).max(60.), 44.),
            Layout::left_to_right(Align::Center).with_main_wrap(true),
            |ui| {
                ui.set_min_width((available - 60.).max(60.));
                ui.spacing_mut().item_spacing.x = 1.;
                if tool(
                    ui,
                    "◀",
                    "Back",
                    Color32::from_rgb(78, 145, 27),
                    browser.position > 0,
                ) {
                    browser.travel(-1);
                }
                if tool(
                    ui,
                    "▶",
                    "Forward",
                    Color32::from_rgb(78, 145, 27),
                    browser.position + 1 < browser.history.len(),
                ) {
                    browser.travel(1);
                }
                if tool(
                    ui,
                    "↻",
                    "Reload",
                    Color32::from_rgb(177, 65, 49),
                    browser.pending.is_none(),
                ) {
                    let url = browser.page.url.clone();
                    browser.visit(&url, None);
                }
                if tool(
                    ui,
                    "⌂",
                    "Home",
                    Color32::from_rgb(183, 83, 116),
                    browser.pending.is_none(),
                ) {
                    browser.visit("about:home", None);
                }
                if tool(ui, "?", "Search", Color32::from_rgb(53, 125, 148), true) {
                    browser.search_open = !browser.search_open;
                }
                if tool(ui, "?", "Guide", Color32::from_rgb(180, 75, 75), true) {
                    browser.visit("about:home", None);
                }
                if tool(
                    ui,
                    "■",
                    "Stop",
                    Color32::from_rgb(178, 65, 65),
                    browser.pending.is_some() || browser.images.is_loading(),
                ) {
                    browser.stop();
                }
            },
        );
        let (rect, response) = ui.allocate_exact_size(vec2(44., 44.), Sense::click());
        bevel(ui.painter(), rect, Color32::from_rgb(171, 173, 181), true);
        branding::draw_svg(ui.painter(), rect.shrink(4.));
        if response
            .on_hover_text("Markdown Navigator — Home")
            .clicked()
        {
            browser.visit("about:home", None);
        }
        if browser.pending.is_some() && !browser.stopped {
            let phase = ui.input(|i| i.time) as f32;
            let x = rect.left() + 3. + (phase * 2.).sin().abs() * (rect.width() - 15.);
            ui.painter().rect_filled(
                Rect::from_min_size(pos2(x, rect.bottom() - 4.), vec2(9., 2.)),
                0.,
                Color32::from_rgb(67, 239, 217),
            );
        }
    });
}
fn location(ui: &mut Ui, key: Id, browser: &mut Browser) {
    ui.horizontal(|ui| {
        grip(ui, 22.);
        if ui.available_width() > 430. {
            ui.menu_button("Bookmarks", |ui| bookmark_entries(ui, browser));
        }
        ui.label("Location:");
        let width = (ui.available_width() - 41.).max(20.);
        let response = ui
            .scope(|ui| {
                ui.visuals_mut().extreme_bg_color = Color32::from_rgb(155, 150, 183);
                ui.add(crate::widgets::text_box(
                    TextEdit::singleline(&mut browser.location)
                        .id(key.with("location"))
                        .font(TextStyle::Monospace)
                        .desired_width(width)
                        .margin(vec2(3., 2.)),
                ))
            })
            .inner;
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if flat(ui, "Go").clicked() || enter {
            let url = browser.location.clone();
            browser.visit(&url, None);
        }
    });
}
fn bookmark_entries(ui: &mut Ui, browser: &mut Browser) {
    for (label, url) in LINKS {
        if ui.button(label).clicked() {
            browser.visit(url, None);
            ui.close_menu();
        }
    }
}
const LINKS: [(&str, &str); 4] = [
    ("Welcome", "about:home"),
    ("Wikipedia", "https://en.wikipedia.org/wiki/IRIX"),
    ("SGI history", "http://www.sgistuff.net/"),
    ("Example", "https://example.com"),
];
fn bookmarks(ui: &mut Ui, browser: &mut Browser) {
    ui.horizontal_wrapped(|ui| {
        grip(ui, 20.);
        for (label, url) in LINKS {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(10., 14.), Sense::hover());
                ui.painter().add(Shape::convex_polygon(
                    vec![
                        r.left_bottom(),
                        r.right_top(),
                        r.right_top() + vec2(-4., 0.),
                        r.left_bottom() + vec2(0., -4.),
                    ],
                    Color32::from_rgb(131, 139, 33),
                    Stroke::new(1.0_f32, SHADOW),
                ));
                if flat(ui, label).clicked() {
                    browser.visit(url, None);
                }
            });
        }
    });
}
fn search(ui: &mut Ui, browser: &mut Browser) {
    ui.horizontal(|ui| {
        ui.label("Search the Web:");
        let response = ui.add(crate::widgets::text_box(
            TextEdit::singleline(&mut browser.search)
                .desired_width((ui.available_width() - 90.).max(30.)),
        ));
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        if flat(ui, "Search").clicked() || enter {
            let mut url =
                url::Url::parse("https://html.duckduckgo.com/html/").expect("fixed search URL");
            url.query_pairs_mut()
                .append_pair("q", browser.search.trim());
            browser.visit(url.as_str(), None);
        }
        if flat(ui, "×").clicked() {
            browser.search_open = false;
        }
    });
}
pub(super) fn status(ui: &mut Ui, browser: &mut Browser) {
    let height = crate::widgets::status_height(ui);
    Frame::none().fill(FACE).show(ui, |ui| {
        ui.spacing_mut().interact_size.y = height;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.;
            ui.spacing_mut().interact_size.y = height;
            let (r, _) = ui.allocate_exact_size(vec2(64., height), Sense::hover());
            bevel(ui.painter(), r, FACE, true);
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                format!("{:.0}%", browser.zoom * 100.),
                TextStyle::Body.resolve(ui.style()),
                INK,
            );
            let width = (ui.available_width() - 65.).max(20.);
            let (r, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            bevel(ui.painter(), r, FACE, true);
            let text = ui.painter().layout_no_wrap(
                browser.status.clone(),
                TextStyle::Body.resolve(ui.style()),
                INK,
            );
            ui.painter().with_clip_rect(r.shrink(3.)).galley(
                pos2(r.left() + 4., r.center().y - text.size().y * 0.5),
                text,
                INK,
            );
            if ui
                .add_sized([22., height], Button::new("−"))
                .on_hover_text("Smaller text")
                .clicked()
            {
                browser.zoom = (browser.zoom - 0.1).max(0.6);
            }
            if ui
                .add_sized([22., height], Button::new("+"))
                .on_hover_text("Larger text")
                .clicked()
            {
                browser.zoom = (browser.zoom + 0.1).min(2.);
            }
        });
    });
}
fn flat(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        Button::new(RichText::new(label).size(12.))
            .frame(false)
            .min_size(vec2(18., if control_height(ui) >= 44. { 44. } else { 20. })),
    )
}
fn grip(ui: &mut Ui, height: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(5., height), Sense::hover());
    bevel(
        ui.painter(),
        Rect::from_min_size(r.min + vec2(1., 2.), vec2(3., (height - 4.).max(1.))),
        FACE,
        false,
    );
}
