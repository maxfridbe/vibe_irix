#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    h.shell
        .desktop
        .open_file("/usr/people/guest/demos/Database.ts");
    let editor = h.shell.desktop.active.unwrap();
    h.shell.desktop.window(editor).pos = [210., 35.];
    h.shell.desktop.window(editor).size = [810., 690.];
    h.settle();
    h.click_text("Run TS");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !h
        .shell
        .desktop
        .windows
        .iter()
        .any(|w| w.kind == AppKind::Script)
    {
        assert!(
            std::time::Instant::now() < deadline,
            "Script failed: {}",
            h.shell.desktop.window(editor).status
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame(vec![]);
    }
    let window = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.kind == AppKind::Script)
        .unwrap()
        .id;
    h.shell.desktop.window(window).pos = [520., 165.];
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame(vec![]);
    }
    h.capture("screenshots/database.png");
    h.click_text("Next");
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.frame(vec![]);
    }
    assert!(h.text_position("Page 2 of 2").is_some());
    h.capture("screenshots/database-page2.png");
}
