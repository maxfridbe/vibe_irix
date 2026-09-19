#[path = "../tests/support/mod.rs"]
mod support;
use vibe_irix::{
    model::AppKind,
    showcase::{Item, Kind},
    system::FileSystem,
};
fn main() {
    for (kind, name) in [
        (AppKind::Audio, "audio-panel"),
        (AppKind::Showcase, "iris-showcase"),
        (AppKind::Chess, "chess"),
        (AppKind::Navigator, "fsn-plane"),
    ] {
        let mut h = support::Harness::default();
        h.shell.desktop.windows.clear();
        let id = h.shell.desktop.launch(kind);
        h.shell.desktop.window(id).pos = [230., 45.];
        h.shell.desktop.window(id).size = if kind == AppKind::Audio {
            [500., 640.]
        } else {
            [950., 680.]
        };
        if kind == AppKind::Audio {
            h.shell.desktop.audio.test_tone = true;
        }
        if kind == AppKind::Showcase {
            h.shell.desktop.window(id).pos = [350., 45.];
            h.shell.desktop.window(id).size = [830., 680.];
            let document = h.shell.desktop.window(id).showcase.as_mut().unwrap();
            document.pages[0].items = vec![
                Item {
                    kind: Kind::Text,
                    bounds: [60., 60., 500., 50.],
                    fill: [45, 40, 115],
                    text: "IRIS Showcase".into(),
                },
                Item {
                    kind: Kind::Rectangle,
                    bounds: [60., 120., 560., 12.],
                    fill: [50, 160, 175],
                    text: String::new(),
                },
                Item {
                    kind: Kind::Logo,
                    bounds: [150., 190., 340., 340.],
                    fill: [0, 0, 0],
                    text: String::new(),
                },
                Item {
                    kind: Kind::Text,
                    bounds: [60., 580., 600., 50.],
                    fill: [35, 35, 40],
                    text: "Create • arrange • present".into(),
                },
            ];
        }
        if kind == AppKind::Navigator {
            // Populate a clearly named virtual demo directory, never the host disk.
            h.shell.desktop.system.mkdir("/tmp/Plane-demo").unwrap();
            for index in 0..36 {
                h.shell
                    .desktop
                    .system
                    .write(
                        &format!("/tmp/Plane-demo/document-{index:02}.txt"),
                        &"IRIX virtual document\n".repeat(index + 1),
                    )
                    .unwrap();
            }
            h.shell.desktop.window(id).path = "/tmp/Plane-demo".into();
            h.shell.desktop.window(id).selected = Some("/tmp/Plane-demo/document-14.txt".into());
        }
        for _ in 0..90 {
            h.frame(vec![]);
        }
        h.capture(&format!("screenshots/{name}.png"));
        if kind == AppKind::Chess {
            h.click_text("Orbit camera");
            h.drag(
                bevy_egui::egui::pos2(700., 230.),
                bevy_egui::egui::pos2(815., 265.),
            );
            h.frame(vec![bevy_egui::egui::Event::MouseWheel {
                unit: bevy_egui::egui::MouseWheelUnit::Point,
                delta: bevy_egui::egui::vec2(0., -100.),
                modifiers: bevy_egui::egui::Modifiers::NONE,
            }]);
            h.capture("screenshots/chess-orbit.png");
        }
    }
}
