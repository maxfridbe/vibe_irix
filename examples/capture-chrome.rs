#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let files = h.shell.desktop.launch(AppKind::Files);
    h.shell.desktop.window(files).pos = [210., 55.];
    h.shell.desktop.window(files).size = [480., 400.];
    h.shell.desktop.open_file(vibe_irix::system::LOGO_PATH);
    let viewer = h.shell.desktop.active.unwrap();
    h.shell.desktop.window(viewer).pos = [690., 100.];
    h.shell.desktop.window(viewer).size = [550., 610.];
    h.capture("screenshots/warm-window-chrome.png");
    h.shell.desktop.large_controls = true;
    h.shell.desktop.ui_scale = 1.5;
    h.capture("screenshots/warm-window-chrome-touch.png");
}
