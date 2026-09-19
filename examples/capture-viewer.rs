#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let files = h.shell.desktop.launch(AppKind::Files);
    h.shell.desktop.window(files).pos = [200., 55.];
    h.shell.desktop.window(files).size = [480., 320.];
    let settings = h.shell.desktop.launch(AppKind::Settings);
    h.shell.desktop.window(settings).pos = [200., 390.];
    h.shell.desktop.window(settings).size = [470., 350.];
    h.shell.desktop.open_file(vibe_irix::system::LOGO_PATH);
    let viewer = h.shell.desktop.active.unwrap();
    h.shell.desktop.window(viewer).pos = [690., 75.];
    h.shell.desktop.window(viewer).size = [570., 620.];
    h.capture("screenshots/svg-viewer-clay.png");
}
