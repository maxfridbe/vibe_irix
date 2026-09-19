mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::model::AppKind;
fn enter(h: &mut Harness, id: u64, text: &str) {
    h.settle();
    let r = h
        .ctx
        .read_response(Id::new(("winterm-input", id)))
        .unwrap()
        .rect;
    h.click(r.center());
    h.frame(vec![Event::Text(text.into())]);
    h.key(Key::Enter, Modifiers::NONE);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
    while h.shell.desktop.window(id).terminal.busy() {
        assert!(
            std::time::Instant::now() < deadline,
            "terminal worker timeout"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
}
#[test]
fn terminal_keyboard_busybox_pipeline_and_working_directory() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Console);
    h.settle();
    assert!(
        h.shell
            .desktop
            .window(id)
            .output
            .iter()
            .any(|s| s.contains("BusyBox WASM"))
    );
    enter(&mut h, id, "printf 'alpha\\nbeta\\n' | grep beta");
    assert!(
        h.shell
            .desktop
            .window(id)
            .output
            .iter()
            .any(|s| s == "beta")
    );
    enter(&mut h, id, "cd /tmp");
    enter(&mut h, id, "echo saved > winterm.txt");
    assert_eq!(
        h.shell.desktop.system.nodes.get("/tmp/winterm.txt"),
        Some(&Some("saved\n".into()))
    );
    enter(&mut h, id, "pwd");
    assert!(
        h.shell
            .desktop
            .window(id)
            .output
            .iter()
            .any(|s| s == "/tmp")
    );
    enter(&mut h, id, "cat winterm.txt");
    assert!(
        h.shell
            .desktop
            .window(id)
            .output
            .iter()
            .any(|s| s == "saved")
    );
    h.capture("screenshots/winterm-busybox.png");
}

#[test]
fn terminal_editing_keys_preserve_literal_text_and_clear_commands() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Console);
    h.settle();
    h.frame(vec![Event::Text("cd ..".into())]);
    assert_eq!(h.shell.desktop.window(id).input, "cd ..");
    h.key(Key::A, Modifiers::CTRL);
    h.frame(vec![Event::Text("x".into())]);
    assert_eq!(h.shell.desktop.window(id).input, "xcd ..");
    h.key(Key::E, Modifiers::CTRL);
    h.frame(vec![Event::Text("y".into())]);
    assert_eq!(h.shell.desktop.window(id).input, "xcd ..y");
    h.key(Key::U, Modifiers::CTRL);
    assert_eq!(h.shell.desktop.window(id).input, "");
    h.frame(vec![Event::Text("discard".into())]);
    h.key(Key::Escape, Modifiers::NONE);
    assert_eq!(h.shell.desktop.window(id).input, "");
    h.frame(vec![Event::Text("cancel".into())]);
    h.key(Key::C, Modifiers::CTRL);
    assert_eq!(h.shell.desktop.window(id).input, "");
    assert!(
        h.shell
            .desktop
            .window(id)
            .output
            .iter()
            .any(|s| s.ends_with("cancel^C"))
    );
    h.key(Key::L, Modifiers::CTRL);
    assert!(h.shell.desktop.window(id).output.is_empty());
}
