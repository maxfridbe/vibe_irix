#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::{
    model::AppKind,
    scripting::{engine::Engine, protocol::View},
};
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.system = vibe_irix::system::VirtualSystem::default();
    h.shell.desktop.windows.clear();
    let mut engine = Engine::new().unwrap();
    let spec = engine
        .run(include_str!("../demos/Scroll-layout.ts"))
        .unwrap()
        .windows
        .remove(0);
    let id = h.shell.desktop.launch(AppKind::Script);
    let w = h.shell.desktop.window(id);
    w.pos = [260., 45.];
    w.size = [680., 660.];
    w.script = Some(View {
        run: 999,
        spec,
        last_size: [0.; 2],
    });
    h.settle();
    h.capture("screenshots/js-scroll-layout.png");
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Navigator);
    let w = h.shell.desktop.window(id);
    w.pos = [225., 25.];
    w.size = [990., 710.];
    w.fsn.recursive = true;
    w.fsn.camera.zoom = 0.5;
    w.fsn.camera.tilt = 1.2;
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.frame(vec![]);
    }
    h.click_text("Fit all");
    for _ in 0..60 {
        h.frame(vec![]);
    }
    h.capture("screenshots/fsn-recursive.png");
}
