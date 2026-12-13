use super::*;

pub(super) fn settings(ui: &mut Ui, d: &mut Desktop, actions: &mut Vec<Action>) {
    crate::scroll::vertical_pane(
        ui,
        Id::new("settings-content"),
        ui.available_height(),
        FACE,
        |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(55., 55.), Sense::hover());
                icons::draw(ui.painter(), r, Icon::App(AppKind::Settings), false, true);
                ui.label(RichText::new("Desktop Settings").font(label_font(14.)));
            });
            #[cfg(target_os = "android")]
            if button(ui, "Android storage / recovery").clicked() {
                actions.push(Action::AndroidRecovery);
            }
            #[cfg(not(target_os = "android"))]
            {
                ui.label(format!("Platform storage: {}", crate::system::mount::ROOT));
                #[cfg(not(target_arch = "wasm32"))]
                ui.label("Folders: ~/.config/vibeirix.yml (restart after editing)");
                #[cfg(target_arch = "wasm32")]
                {
                    ui.label("Connect a folder for /mnt/web, or use browser-only storage.");
                    if button(ui, "Choose browser folder…").clicked() {
                        crate::platform::web::directory_prompt();
                    }
                }
                if button(ui, "Open platform storage").clicked() {
                    actions.push(Action::OpenDir(crate::system::mount::ROOT.into()));
                }
            }
            ui.separator();
            checkbox(ui, &mut d.large_controls, "Touch / pen controls");
            ui.label("Larger targets. Hold still for a context menu; move to drag.");
            setting_group(ui, "Toolchest Orientation:", |ui| {
                if radio(ui, d.horizontal_toolchest, "Horizontal Toolchest").clicked() {
                    d.horizontal_toolchest = true;
                }
                if radio(ui, !d.horizontal_toolchest, "Vertical Toolchest").clicked() {
                    d.horizontal_toolchest = false;
                }
            });
            ui.separator();
            section_label(ui, "Background Icon Size:");
            thumbwheel(ui, &mut d.icon_size, 28. ..=128., "px");
            ui.horizontal(|ui| {
                for size in [32., 50., 80., 112.] {
                    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
                    icons::draw(ui.painter(), r, Icon::Folder, false, false);
                }
            });
            checkbox(ui, &mut d.grid, "Align desktop icons to grid");
            checkbox(
                ui,
                &mut d.show_contents_while_dragging,
                "Show contents while dragging",
            );
            ui.separator();
            if button(ui, "Screen Savers...").clicked() {
                actions.push(Action::ScreenSavers);
            }
            checkbox(ui, &mut d.slow_mode, "Slow workstation animation");
            slider(
                ui,
                &mut d.animation_speed,
                0.05..=1.,
                0.05,
                "Animation speed",
            );
            ui.label(format!(
                "{:.0}% speed • FSN camera and shared 3D animation clock",
                d.animation_speed * 100.
            ));
            ui.separator();
            section_label(ui, "Interface Scale:");
            slider(
                ui,
                &mut d.ui_scale,
                crate::model::MIN_UI_SCALE..=crate::model::MAX_UI_SCALE,
                0.05,
                "Scale",
            );
            ui.label("Scales text, controls, borders and hit targets together.");
            ui.horizontal(|ui| {
                for scale in [1., 1.25, 1.5, 2.] {
                    if button(ui, &format!("{:.0}%", scale * 100.)).clicked() {
                        d.ui_scale = scale;
                    }
                }
            });
            ui.separator();
            setting_group(ui, "Desktop Font:", |ui| {
                for (font, label) in crate::fonts::DesktopFont::ALL {
                    if radio(ui, d.desktop_font == font, label).clicked() {
                        d.desktop_font = font;
                    }
                }
            });
            ui.label(
                "Embedded Helvetica / Times / Courier-style substitutes. Jot and Winterm use Mono.",
            );
            ui.separator();
            setting_group(ui, "Active Window Color:", |ui| {
                for (label, color) in [
                    ("Warm beige", crate::model::DEFAULT_ACTIVE_WINDOW_COLOR),
                    ("Neutral gray", [192, 192, 192]),
                    ("Soft blue", [164, 188, 212]),
                    ("Pale teal", [158, 198, 190]),
                    ("Lavender", [190, 178, 210]),
                ] {
                    if radio(ui, d.active_window_color == color, label).clicked() {
                        d.active_window_color = color;
                    }
                }
                ui.horizontal(|ui| {
                    ui.label("Custom:");
                    ui.color_edit_button_srgb(&mut d.active_window_color);
                });
            });
            ui.label("Changes the focused window's title bar and frame immediately.");
            ui.separator();
            setting_group(ui, "Desktop Background:", |ui| {
                for (i, label) in ["Indigo blue", "Teal", "Graphite"].iter().enumerate() {
                    if radio(ui, d.background == i, label).clicked() {
                        d.background = i;
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if button(ui, "Save Session").clicked() {
                    actions.push(Action::SaveSession);
                }
                if button(ui, "Load Session").clicked() {
                    actions.push(Action::LoadSession);
                }
            });
            ui.label(format!(
                "Appearance saves automatically in {}/{}.",
                crate::system::mount::writable_directory(),
                crate::preferences::FILE
            ));
            if !crate::system::mount::available() {
                ui.label("Choose a platform storage folder to save settings.");
            }
            ui.label("Save Session also preserves virtual files and window positions.");
            ui.horizontal(|ui| {
                if button(ui, "Reset appearance").clicked() {
                    d.icon_size = 50.;
                    d.ui_scale = 1.;
                    d.background = 0;
                    d.desktop_font = crate::fonts::DesktopFont::default();
                    d.active_window_color = crate::model::DEFAULT_ACTIVE_WINDOW_COLOR;
                    d.icon_positions.clear();
                }
                if button(ui, "Help").clicked() {
                    actions.push(Action::Launch(AppKind::Help));
                }
            });
            ui.separator();
            setting_group(ui, "Keyboard Focus:", |ui| {
                if radio(ui, !d.focus_follows_pointer, "Click to type").clicked() {
                    d.focus_follows_pointer = false;
                }
                if radio(ui, d.focus_follows_pointer, "Point to type").clicked() {
                    d.focus_follows_pointer = true;
                }
            });
            ui.label("Point to type activates on hover; click raises the window.");
            ui.label(&d.notice);
        },
    );
}
