#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Help);
    h.shell.desktop.window(id).pos = [230., 60.];
    h.shell.desktop.window(id).size = [700., 630.];
    for _ in 0..15 {
        h.frame(vec![]);
    }
    h.capture("screenshots/app-branding.png");
}
