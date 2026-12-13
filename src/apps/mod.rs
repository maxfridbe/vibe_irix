mod audio;
mod browser;
mod calendar;
mod chess;
mod network;
mod script;
mod showcase;
mod sound;
mod viewer;
pub use crate::commands::{Action, FileDrag};
use crate::{
    icons::{self, Icon},
    model::{AppKind, Desktop, ShellWindow},
    system::{FileSystem, normalize},
    widgets::*,
};
use bevy_egui::egui::*;
pub fn drop_target(ui: &Ui, response: &Response, kind: AppKind, actions: &mut Vec<Action>) {
    if let Some(file) = response.dnd_hover_payload::<FileDrag>() {
        let compatible = file.compatible_with(kind);
        ui.painter().rect_stroke(
            response.rect.shrink(2.),
            0.,
            Stroke::new(
                2.0_f32,
                if compatible {
                    Color32::from_rgb(255, 231, 74)
                } else {
                    Color32::from_rgb(176, 61, 60)
                },
            ),
        );
        ui.ctx().set_cursor_icon(if compatible {
            CursorIcon::Copy
        } else {
            CursorIcon::NotAllowed
        });
    }
    if let Some(file) = response.dnd_release_payload::<FileDrag>() {
        actions.push(Action::DropFile((*file).clone(), kind));
    }
}
fn content(
    ui: &mut Ui,
    w: &mut ShellWindow,
    d: &mut Desktop,
    actions: &mut Vec<Action>,
    time: f64,
) {
    match w.kind {
        AppKind::Browser => browser::show(ui, w),
        AppKind::Network => network::show(ui, w),
        AppKind::Files => files(ui, w, d, actions),
        AppKind::Catalog => catalog(ui, w, d, actions),
        AppKind::Navigator => navigator::show(ui, w, d, actions),
        AppKind::Console => console(ui, w, d),
        AppKind::Editor => editor(ui, w, d, actions),
        AppKind::Viewer => viewer::show(ui, w, d),
        AppKind::Script | AppKind::Teapot => script::show(ui, w, d, actions),
        AppKind::Calendar => calendar::show(ui, w),
        AppKind::SoundEditor => sound::show(ui, w, d, actions, time),
        AppKind::Audio => audio::show(ui, &mut d.audio),
        AppKind::Showcase => showcase::show(ui, w, d, actions),
        AppKind::ShowcaseTools => showcase::gizmo::show(ui, w, d),
        AppKind::Chess => chess::show(ui, w),
        AppKind::Settings => settings(ui, d, actions),
        AppKind::Desks => desks(ui, d, actions),
        AppKind::System => system(ui, d, actions),
        AppKind::Clock => clock(ui, time),
        AppKind::Help => help(ui),
    }
}
fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    size: f32,
    selected: bool,
    running: bool,
) -> Response {
    let (r, response) = ui.allocate_exact_size(
        vec2(size.max(78.) + 18., size + 29.),
        Sense::click_and_drag(),
    );
    if selected {
        ui.painter()
            .rect_filled(r, 0., Color32::from_black_alpha(30));
    }
    icons::draw(
        ui.painter(),
        Rect::from_center_size(pos2(r.center().x, r.top() + size / 2.), vec2(size, size)),
        icon,
        selected,
        running,
    );
    let text_rect = Rect::from_min_max(pos2(r.left(), r.bottom() - 26.), r.right_bottom());
    ui.painter()
        .with_clip_rect(text_rect.intersect(ui.clip_rect()))
        .text(
            text_rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(13.),
            if selected {
                Color32::from_rgb(255, 244, 140)
            } else {
                INK
            },
        );
    response.on_hover_text(label)
}
fn menu_row(ui: &mut Ui, labels: &[&str], actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        for label in labels {
            if button(ui, label).clicked() && *label == "Help" {
                actions.push(Action::Launch(AppKind::Help));
            }
        }
    });
    ui.separator();
}
mod files;
mod navigator;
use files::files;
mod catalog;
use catalog::catalog;
mod console;
use console::console;
mod editor;
use editor::editor;
pub use editor::save_editor;
mod settings;
use settings::settings;
mod desks;
use desks::desks;
mod system;
use system::system;
mod clock;
use clock::clock;
mod help;
use help::help;

pub(crate) struct BuiltinApplication;
impl crate::application::Application for BuiltinApplication {
    fn show(
        &mut self,
        ui: &mut Ui,
        window: &mut ShellWindow,
        context: crate::application::AppContext<'_>,
    ) {
        content(ui, window, context.desktop, context.actions, context.time);
    }
}

pub(crate) fn save_document(window: &mut ShellWindow, desktop: &mut Desktop) {
    if window.kind == AppKind::SoundEditor {
        sound::save(window, desktop);
    } else if window.kind == AppKind::Showcase {
        showcase::save(window, desktop);
    } else {
        save_editor(window, desktop);
    }
}

/// Release host work owned by a window, independently of its visible UI pass.
pub(crate) fn release_window(ctx: &Context, id: u64) {
    browser::release(ctx, id);
}

pub(crate) fn reap_resources(ctx: &Context, windows: &[ShellWindow]) {
    let key = Id::new("script-image-owners");
    let owners = ctx
        .data(|data| data.get_temp::<Vec<u64>>(key))
        .unwrap_or_default();
    for id in &owners {
        if !windows.iter().any(|w| w.id == *id) {
            ctx.data_mut(|data| {
                data.remove::<std::sync::Arc<std::sync::Mutex<crate::image_resources::Images>>>(
                    Id::new(("js-images", *id)),
                )
            });
        }
    }
    ctx.data_mut(|data| {
        data.insert_temp(
            key,
            owners
                .into_iter()
                .filter(|id| windows.iter().any(|w| w.id == *id))
                .collect::<Vec<_>>(),
        )
    });
}
