#[path = "../tests/support/mod.rs"]
mod support;
use bevy_egui::egui::vec2;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness {
        size: vec2(1000., 1100.),
        ..support::Harness::default()
    };
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Settings);
    h.shell.desktop.window(id).pos = [260., 30.];
    h.shell.desktop.window(id).size = [620., 1020.];
    h.capture("screenshots/control-panel-diamonds.png");
}
