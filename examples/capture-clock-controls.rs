#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let clock = h.shell.desktop.launch(AppKind::Clock);
    h.shell.desktop.window(clock).pos = [870., 60.];
    h.shell.desktop.window(clock).size = [370., 410.];
    h.shell
        .desktop
        .open_file("/usr/people/guest/demos/Controls-by-id.ts");
    h.settle();
    h.click_text("Run TS");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !h
        .shell
        .desktop
        .windows
        .iter()
        .any(|w| w.kind == AppKind::Script)
    {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    for w in &mut h.shell.desktop.windows {
        if w.kind == AppKind::Editor {
            w.minimized = true;
        }
        if w.kind == AppKind::Script {
            w.pos = [320., 60.];
            w.size = [500., 350.];
        }
    }
    h.settle();
    h.click_text("Greet");
    for _ in 0..12 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    h.capture("screenshots/clock-controls.png");
}
