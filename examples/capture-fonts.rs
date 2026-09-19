#[path = "../tests/support/mod.rs"]
mod support;
use bevy_egui::egui::vec2;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness {
        size: vec2(1280., 1100.),
        ..Default::default()
    };
    h.shell.desktop.windows.clear();
    h.shell.desktop.active_window_color = [164, 188, 212];
    h.shell.desktop.desktop_font = vibe_irix::fonts::DesktopFont::Serif;
    let id = h.shell.desktop.launch(AppKind::Settings);
    h.shell.desktop.window(id).pos = [230., 30.];
    h.shell.desktop.window(id).size = [650., 1000.];
    h.settle();
    h.capture("screenshots/embedded-fonts.png");
}
