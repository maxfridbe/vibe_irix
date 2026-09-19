//! Render the navigator's actual vector meshes.
#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Navigator);
    h.shell.desktop.window(id).pos = [205., 35.];
    h.shell.desktop.window(id).size = [1050., 705.];
    h.shell.desktop.window(id).selected = Some("/usr/people/guest/Welcome.txt".into());
    for _ in 0..15 {
        h.frame(vec![]);
    }
    h.capture("screenshots/filesystem-navigator.png");
    h.shell.desktop.large_controls = true;
    h.shell.desktop.window(id).size = [480., 570.];
    h.capture("screenshots/filesystem-navigator-touch.png");
}
