#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::{
    model::AppKind,
    scripting::{engine::Engine, protocol::View},
};
fn main() {
    let mut engine = Engine::new().unwrap();
    engine
        .run(include_str!("../demos/Dynamic-widgets.ts"))
        .unwrap();
    let mut snapshot = engine.run("insertNotice();addRow();").unwrap();
    let mut h = support::Harness::default();
    h.shell.desktop.system = vibe_irix::system::VirtualSystem::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Script);
    let w = h.shell.desktop.window(id);
    w.pos = [245., 45.];
    w.size = [720., 620.];
    w.script = Some(View {
        run: 999,
        spec: snapshot.windows.remove(0),
        last_size: [0.; 2],
    });
    h.settle();
    h.capture("screenshots/dynamic-widgets.png");
}
