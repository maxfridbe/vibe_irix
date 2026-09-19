#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Browser);
    h.shell.desktop.window(id).pos = [250., 45.];
    h.shell.desktop.window(id).size = [850., 675.];
    h.settle();
    h.capture("screenshots/markdown-navigator-splash.png");
    h.time += 2.;
    h.settle();
    h.capture("screenshots/markdown-navigator-welcome.png");
    if let Some(url) = std::env::args().nth(1) {
        use bevy_egui::egui::{Event, Id, Key, Modifiers};
        h.ctx
            .memory_mut(|m| m.request_focus(Id::new(("netscape", id)).with("location")));
        h.key(
            Key::A,
            Modifiers {
                ctrl: true,
                command: true,
                ..Modifiers::NONE
            },
        );
        h.frame(vec![Event::Text(url)]);
        h.key(Key::Enter, Modifiers::NONE);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while h.text_position("Vibe IRIX Internet").is_some()
            || h.text_position("Example Domain").is_none()
        {
            assert!(std::time::Instant::now() < deadline, "Page did not load");
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.frame(vec![]);
        }
    }
    h.capture("screenshots/markdown-navigator.png");
}
