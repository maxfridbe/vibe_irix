mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::{model::AppKind, system::FileSystem};

fn directory() -> (Harness, u64, Pos2) {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Files);
    h.shell.desktop.window(id).pos = [220., 30.];
    h.shell.desktop.window(id).size = [700., 610.];
    h.settle();
    let point = h.text_position("Welcome.txt").unwrap() - vec2(0., 35.);
    (h, id, point)
}
fn send(h: &mut Harness, id: u64) {
    assert!(h.text_position("Send…").is_some());
    assert_eq!(
        h.shell.desktop.window(id).selected.as_deref(),
        Some("/usr/people/guest/Welcome.txt")
    );
    let original = h
        .shell
        .desktop
        .system
        .read("/usr/people/guest/Welcome.txt")
        .unwrap();
    h.click_text("Send…");
    assert_eq!(
        h.shell.desktop.windows.len(),
        1,
        "Send must not open the file"
    );
    // Native desktop reports its missing share adapter; Android uses ACTION_SEND.
    assert_eq!(
        h.shell.desktop.notice,
        "File sharing is available in the Android build"
    );
    assert_eq!(
        h.shell
            .desktop
            .system
            .read("/usr/people/guest/Welcome.txt")
            .unwrap(),
        original
    );
}
#[test]
fn right_click_selects_file_and_dispatches_send() {
    let (mut h, id, pos) = directory();
    h.frame(vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: PointerButton::Secondary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.frame(vec![Event::PointerButton {
        pos,
        button: PointerButton::Secondary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    send(&mut h, id);
}
#[test]
fn touch_hold_opens_send_without_opening_file_on_release() {
    let (mut h, id, pos) = directory();
    h.touch(1, TouchPhase::Start, pos);
    for _ in 0..45 {
        h.frame(vec![]);
    }
    assert!(h.text_position("Send…").is_some());
    h.touch(1, TouchPhase::End, pos);
    h.settle();
    send(&mut h, id);
}
