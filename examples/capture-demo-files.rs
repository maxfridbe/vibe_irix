#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Files);
    let window = h.shell.desktop.window(id);
    window.path = "/usr/people/guest/demos".into();
    window.pos = [260., 110.];
    window.size = [750., 460.];
    window.view_icon_size = 100.;
    h.settle();
    h.capture("screenshots/demo-files.png");
}
