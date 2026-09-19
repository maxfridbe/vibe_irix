//! Render the real UI without a display server or GPU. No substitute mockup.
#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::model::AppKind;
fn main() {
    std::fs::create_dir_all("screenshots").expect("screenshot directory");
    let mut h = support::Harness::default();
    h.capture("screenshots/desktop.png");
    let files = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.kind == AppKind::Files)
        .unwrap()
        .id;
    h.shell.desktop.window(files).view_icon_size = 100.;
    h.capture("screenshots/independent-icon-zoom.png");
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Settings);
    h.shell.desktop.window(id).pos = [225., 40.];
    h.shell.desktop.window(id).size = [650., 665.];
    h.capture("screenshots/vector-settings.png");
    h.shell.desktop.icon_size = 112.;
    h.shell.desktop.ui_scale = 1.5;
    h.capture("screenshots/scaled-ui.png");
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.large_controls = true;
    let id = h.shell.desktop.launch(AppKind::Settings);
    h.shell.desktop.window(id).pos = [265., 30.];
    h.shell.desktop.window(id).size = [680., 690.];
    h.capture("screenshots/touch-pen-controls.png");
    let mut h = support::Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Catalog);
    h.shell.desktop.window(id).pos = [245., 80.];
    h.shell.desktop.window(id).size = [450., 380.];
    h.shell.desktop.window(id).view_icon_size = 112.;
    h.capture("screenshots/catalog-controls.png");
    let mut h = support::Harness::default();
    h.shell.desktop.horizontal_toolchest = true;
    h.capture("screenshots/horizontal-toolchest.png");
    h.shell.desktop.large_controls = true;
    h.capture("screenshots/horizontal-touch-controls.png");
    let mut h = support::Harness::default();
    let id = h.shell.desktop.active.unwrap();
    h.shell.desktop.window(id).sticky = true;
    h.shell.desktop.desk = 1;
    h.settle();
    let w = h.shell.desktop.window(id).clone();
    h.click(bevy_egui::egui::pos2(w.pos[0] + 16., w.pos[1] + 16.));
    h.capture("screenshots/sticky-window.png");
    println!(
        "Saved desktop, zoom, settings, touch/pen, catalog and horizontal Toolchest screenshots."
    );
}
