#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::{model::AppKind, system::VirtualSystem};
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.system = VirtualSystem::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Files);
    h.shell.desktop.window(id).path = "/mnt".into();
    h.shell.desktop.window(id).pos = [240., 35.];
    h.shell.desktop.window(id).size = [720., 310.];
    h.shell.desktop.open_file("/usr/people/guest/Welcome.txt");
    let editor = h.shell.desktop.active.unwrap();
    h.shell.desktop.window(editor).pos = [275., 360.];
    h.shell.desktop.window(editor).size = [800., 360.];
    h.settle();
    h.capture("screenshots/readonly-storage.png");
}
