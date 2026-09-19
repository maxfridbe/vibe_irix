#[path = "../tests/support/mod.rs"]
mod support;
use bevy_egui::egui::vec2;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness {
        size: vec2(1280., 1024.),
        ..Default::default()
    };
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Catalog);
    h.shell.desktop.window(id).pos = [492., 506.];
    h.shell.desktop.window(id).size = [632., 476.];
    for _ in 0..15 {
        h.frame(vec![]);
    }
    h.capture("screenshots/guidebook-chrome.png");
    h.shell.desktop.large_controls = true;
    h.shell.desktop.ui_scale = 1.5;
    h.capture("screenshots/guidebook-chrome-touch.png");
}
