#[path = "../tests/support/mod.rs"]
mod support;
use bevy_egui::egui::vec2;
use vibe_irix::model::AppKind;
fn main() {
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Console);
    h.shell.desktop.window(id).pos = [230., 80.];
    h.shell.desktop.window(id).size = [800., 620.];
    for command in ["hinv", "uname", "pwd"] {
        let result = h.shell.desktop.system.command(command);
        let w = h.shell.desktop.window(id);
        w.output.push(format!("indigo% {command}"));
        w.output.extend(result.lines().map(str::to_owned));
    }
    h.settle();
    let prompt = h.text_position("indigo% ").unwrap();
    h.click(prompt + vec2(90., 0.));
    h.capture("screenshots/winterm-navy.png");
}
