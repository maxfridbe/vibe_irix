mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::{model::AppKind, system::FileSystem};
#[test]
fn title_drag_resize_maximize_and_restore() {
    let mut h = Harness::default();
    let id = h.shell.desktop.active.unwrap();
    let w = h.shell.desktop.window(id).clone();
    h.drag(
        pos2(w.pos[0] + 90., w.pos[1] + 18.),
        pos2(w.pos[0] + 40., w.pos[1] + 65.),
    );
    let moved = h.shell.desktop.window(id).clone();
    assert!(moved.pos[0] < w.pos[0] - 30.);
    assert!(moved.pos[1] > w.pos[1] + 30.);
    let corner = pos2(
        moved.pos[0] + moved.size[0] - 5.,
        moved.pos[1] + moved.size[1] - 5.,
    );
    h.drag(corner, corner + vec2(30., 40.));
    let resized = h.shell.desktop.window(id).clone();
    assert!(resized.size[0] > moved.size[0] + 20.);
    assert!(resized.size[1] > moved.size[1] + 30.);
    h.double_click(pos2(resized.pos[0] + 90., resized.pos[1] + 18.));
    assert!(h.shell.desktop.window(id).restore.is_some());
    h.time += 0.6;
    h.double_click(pos2(90., 18.));
    assert!(h.shell.desktop.window(id).restore.is_none());
}
#[test]
fn toolchest_opens_settings_and_scale_shortcut_changes_layout() {
    let mut h = Harness::default();
    h.click_text("Desktop");
    h.click_text("Customize Desktop...");
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Settings)
    );
    h.key(Key::Plus, Modifiers::CTRL);
    assert!(h.shell.desktop.ui_scale > 1.);
    h.key(Key::Num0, Modifiers::CTRL);
    assert_eq!(h.shell.desktop.ui_scale, 1.);
}
#[test]
fn desktop_double_click_launches_and_drag_moves_icon() {
    let mut h = Harness::default();
    let before = h.shell.desktop.icon_positions[4];
    let p = pos2(before[0] + 40., before[1] + 28.);
    h.double_click(p);
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Settings)
    );
    h.shell.desktop.windows.clear();
    h.settle();
    h.drag(p, p + vec2(75., 20.));
    assert!(h.shell.desktop.icon_positions[4][0] > before[0] + 50.);
}
#[test]
fn editor_save_and_dirty_close_cancel() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Editor);
    let w = h.shell.desktop.window(id);
    w.buffer = "shared document".into();
    w.dirty = true;
    w.pos = [260., 100.];
    h.settle();
    h.click_text("Save");
    assert_eq!(
        h.shell
            .desktop
            .system
            .read("/usr/people/guest/Documents/Untitled.txt")
            .unwrap(),
        "shared document"
    );
    h.shell.desktop.window(id).dirty = true;
    h.key(Key::F4, Modifiers::ALT);
    h.click_text("Cancel");
    assert!(h.shell.desktop.windows.iter().any(|w| w.id == id));
    h.key(Key::F4, Modifiers::ALT);
    h.click_text("Discard");
    assert!(h.shell.desktop.windows.is_empty());
}
#[test]
fn all_apps_layout_at_small_viewport_and_large_scale() {
    let mut h = Harness {
        size: vec2(800., 600.),
        ..Harness::default()
    };
    h.shell.desktop.ui_scale = 2.;
    h.shell.desktop.icon_size = 128.;
    for kind in AppKind::ALL {
        h.shell.desktop.windows.clear();
        h.shell.desktop.launch(kind);
        h.settle();
        let w = &h.shell.desktop.windows[0];
        assert!(w.pos[0] >= 0. && w.pos[1] >= 0.);
        assert!(w.pos[0] + w.size[0] <= h.ctx.screen_rect().width() + 0.1);
        assert!(w.pos[1] + w.size[1] <= h.ctx.screen_rect().height() + 0.1);
        assert!(!h.output.shapes.is_empty());
    }
}

#[test]
fn console_keyboard_commands_update_directory_and_history() {
    let mut h = Harness::default();
    let prompt = h.text_position("indigo% ").expect("console prompt");
    h.click(prompt + vec2(100., 0.));
    h.frame(vec![Event::Text(
        "echo through keyboard > Documents/keyboard.txt".into(),
    )]);
    h.key(Key::Enter, Modifiers::NONE);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while h.shell.desktop.windows.iter().any(|w| w.terminal.busy()) {
        assert!(
            std::time::Instant::now() < deadline,
            "Winterm worker did not complete"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    assert_eq!(
        h.shell
            .desktop
            .system
            .read("/usr/people/guest/Documents/keyboard.txt")
            .unwrap(),
        "through keyboard\n"
    );
    h.key(Key::ArrowUp, Modifiers::NONE);
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.kind == AppKind::Console)
            .unwrap()
            .input
            .starts_with("echo through")
    );
}

#[test]
fn minimize_restore_and_move_window_to_another_desk() {
    let mut h = Harness::default();
    let id = h.shell.desktop.active.unwrap();
    let w = h.shell.desktop.window(id).clone();
    h.click(pos2(w.pos[0] + w.size[0] - 43., w.pos[1] + 19.));
    assert!(h.shell.desktop.window(id).minimized);
    h.double_click(pos2(1214., 675.));
    assert!(!h.shell.desktop.window(id).minimized);
    let w = h.shell.desktop.window(id).clone();
    h.click(pos2(w.pos[0] + 18., w.pos[1] + 19.));
    h.click_text("Move to next desk");
    assert_eq!(h.shell.desktop.window(id).desk, 1);
    h.click_text("2");
    assert_eq!(h.shell.desktop.desk, 1);
}

#[test]
fn file_double_click_opens_shared_document() {
    let mut h = Harness::default();
    let p = h.text_position("Welcome.txt").unwrap();
    h.double_click(p);
    let editor = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.kind == AppKind::Editor)
        .unwrap();
    assert!(editor.buffer.starts_with("Welcome to Indigo Magic"));
}

#[test]
fn settings_scroll_keeps_controls_reachable_at_large_scale() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.ui_scale = 1.5;
    h.shell.desktop.launch(AppKind::Settings);
    h.settle();
    assert!(h.text_position("Reset appearance").is_none());
    h.frame(vec![
        Event::PointerMoved(pos2(400., 260.)),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., -900.),
            modifiers: Modifiers::NONE,
        },
    ]);
    for _ in 0..25 {
        h.frame(vec![]);
    }
    h.click_text("Reset appearance");
    assert_eq!(h.shell.desktop.ui_scale, 1.);
}

#[test]
fn thumbwheel_hover_is_stable_and_scroll_is_local() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.launch(AppKind::Settings);
    h.settle();
    let p = h.text_position("px 50").unwrap() - vec2(120., 0.);
    h.frame(vec![Event::PointerMoved(p)]);
    for _ in 0..40 {
        h.frame(vec![]);
    }
    assert_eq!(
        h.shell.desktop.icon_size, 50.,
        "hover must not resize icons"
    );
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0., 80.),
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    assert_eq!(h.shell.desktop.icon_size, 52.);
    assert!(
        h.text_position("px 52").is_some(),
        "wheel must not also scroll the settings panel"
    );
    for _ in 0..40 {
        h.frame(vec![]);
    }
    assert_eq!(h.shell.desktop.icon_size, 52.);
}

#[test]
fn directory_zoom_is_independent_and_persists() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let files = h.shell.desktop.launch(AppKind::Files);
    h.settle();
    let p = h.text_position("Icon size 50").unwrap() - vec2(140., 0.);
    h.drag(p, p + vec2(75., 0.));
    assert!(h.shell.desktop.window(files).view_icon_size > 70.);
    assert_eq!(h.shell.desktop.icon_size, 50.);
    let catalog = h.shell.desktop.launch(AppKind::Catalog);
    assert_eq!(h.shell.desktop.window(catalog).view_icon_size, 50.);
    let session =
        vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
    assert!(
        session
            .windows
            .iter()
            .find(|w| w.id == files)
            .unwrap()
            .view_icon_size
            > 70.
    );
}

#[test]
fn toolchest_menu_dismisses_when_clicking_outside() {
    let mut h = Harness::default();
    h.click_text("Desktop");
    assert_eq!(h.shell.desktop.tool_menu, Some(0));
    h.click(pos2(1150., 600.));
    assert_eq!(h.shell.desktop.tool_menu, None);
}

#[test]
fn dropping_a_document_on_jot_opens_it_without_changing_the_source() {
    let mut h = Harness::default();
    let from = h.text_position("Welcome.txt").unwrap();
    let to = h.text_position("Jot").unwrap();
    h.drag(from, to);
    let editor = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.kind == AppKind::Editor)
        .expect("Jot opened by drop");
    assert_eq!(editor.path, "/usr/people/guest/Welcome.txt");
    assert_eq!(
        editor.buffer,
        h.shell.desktop.system.read(&editor.path).unwrap()
    );
}

#[test]
fn incompatible_drop_reports_error_without_launching_or_losing_data() {
    let mut h = Harness::default();
    let before = h.shell.desktop.windows.len();
    let from = h.text_position("Documents").unwrap();
    let to = h.text_position("Jot").unwrap();
    h.drag(from, to);
    assert_eq!(h.shell.desktop.windows.len(), before);
    assert!(h.shell.desktop.notice.contains("cannot open folders"));
    assert!(
        h.shell
            .desktop
            .system
            .list("/usr/people/guest/Documents")
            .is_ok()
    );
}

#[test]
fn touch_hold_opens_context_menu_without_launching_on_release() {
    let mut h = Harness::default();
    let start = h.shell.desktop.icon_positions[4];
    let p = pos2(start[0] + 45., start[1] + 25.);
    h.touch(1, TouchPhase::Start, p);
    h.touch(1, TouchPhase::Move, p + vec2(5., 2.));
    for _ in 0..42 {
        h.frame(vec![]);
    }
    assert!(
        h.text_position("Open").is_some(),
        "hold must open icon context menu"
    );
    assert!(
        !h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Settings)
    );
    h.touch(1, TouchPhase::End, p + vec2(5., 2.));
    h.settle();
    assert!(
        !h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Settings)
    );
    let open = h.text_position("Open").unwrap();
    h.touch(1, TouchPhase::Start, open);
    h.touch(1, TouchPhase::End, open);
    h.settle();
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Settings)
    );
}

#[test]
fn touch_drag_moves_window_instead_of_opening_a_hold_menu() {
    let mut h = Harness::default();
    let id = h.shell.desktop.active.unwrap();
    let w = h.shell.desktop.window(id).clone();
    let p = pos2(w.pos[0] + 100., w.pos[1] + 18.);
    h.touch(1, TouchPhase::Start, p);
    h.touch(1, TouchPhase::Move, p + vec2(-50., 30.));
    for _ in 0..42 {
        h.frame(vec![]);
    }
    h.touch(1, TouchPhase::End, p + vec2(-50., 30.));
    h.settle();
    assert!(h.shell.desktop.window(id).pos[0] < w.pos[0] - 35.);
    assert!(h.text_position("Move to next desk").is_none());
}

#[test]
fn canceled_or_multiple_contacts_do_not_click_or_leave_pointer_pressed() {
    let mut h = Harness::default();
    let p = h.text_position("Desktop").unwrap();
    h.touch(1, TouchPhase::Start, p);
    h.touch(1, TouchPhase::Cancel, p);
    h.settle();
    assert!(!h.ctx.input(|i| i.pointer.primary_down()));
    assert!(h.shell.desktop.tool_menu.is_none());
    h.touch(1, TouchPhase::Start, p);
    h.touch(2, TouchPhase::Start, p + vec2(35., 0.));
    for _ in 0..42 {
        h.frame(vec![]);
    }
    h.touch(1, TouchPhase::End, p);
    h.touch(2, TouchPhase::End, p + vec2(35., 0.));
    h.settle();
    assert!(h.shell.desktop.tool_menu.is_none());
    assert!(!h.ctx.input(|i| i.pointer.primary_down()));
}

#[test]
fn pointer_only_pen_hold_works_in_large_control_mode() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.large_controls = true;
    h.settle();
    let p = h.text_position("Home").unwrap();
    h.frame(vec![
        Event::PointerMoved(p),
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    for _ in 0..42 {
        h.frame(vec![]);
    }
    assert!(h.text_position("Open").is_some());
    h.frame(vec![Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    assert!(!h.ctx.input(|i| i.pointer.primary_down()));
}

#[test]
fn touch_controls_and_window_resize_use_larger_targets() {
    let mut h = Harness::default();
    h.shell.desktop.large_controls = true;
    h.settle();
    assert!(h.ctx.style().spacing.interact_size.y >= 44.);
    let id = h.shell.desktop.active.unwrap();
    let w = h.shell.desktop.window(id).clone();
    let corner = pos2(w.pos[0] + w.size[0] - 23., w.pos[1] + w.size[1] - 23.);
    h.touch(1, TouchPhase::Start, corner);
    h.touch(1, TouchPhase::Move, corner + vec2(25., 35.));
    h.touch(1, TouchPhase::End, corner + vec2(25., 35.));
    h.settle();
    assert!(h.shell.desktop.window(id).size[1] > w.size[1] + 20.);
}

#[test]
fn pointer_only_pen_cancel_does_not_activate_control() {
    let mut h = Harness::default();
    h.shell.desktop.large_controls = true;
    h.settle();
    let p = h.text_position("Desktop").unwrap();
    h.frame(vec![
        Event::PointerMoved(p),
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.frame(vec![Event::PointerGone]);
    h.settle();
    assert!(!h.ctx.input(|i| i.pointer.primary_down()));
    assert!(h.shell.desktop.tool_menu.is_none());
}

#[test]
fn touch_swipe_scrolls_settings_and_title_hold_opens_window_menu() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.large_controls = true;
    let id = h.shell.desktop.launch(AppKind::Settings);
    h.shell.desktop.window(id).pos = [250., 30.];
    h.shell.desktop.window(id).size = [650., 580.];
    h.settle();
    assert!(h.text_position("Reset appearance").is_none());
    let start = pos2(850., 535.);
    for _ in 0..4 {
        h.touch(1, TouchPhase::Start, start);
        for step in 1..=10 {
            h.touch(1, TouchPhase::Move, start - vec2(0., step as f32 * 40.));
        }
        h.touch(1, TouchPhase::End, start - vec2(0., 400.));
        h.settle();
        if h.text_position("Reset appearance").is_some() {
            break;
        }
    }
    assert!(h.text_position("Reset appearance").is_some());
    let title = pos2(410., 53.);
    h.touch(1, TouchPhase::Start, title);
    for _ in 0..42 {
        h.frame(vec![]);
    }
    assert!(h.text_position("Move to next desk").is_some());
    h.touch(1, TouchPhase::End, title);
    assert_eq!(h.shell.desktop.windows.len(), 1);
}

#[test]
fn global_zoom_accepts_shifted_plus_numpad_and_repeats_while_editing() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Editor);
    h.shell.desktop.window(id).buffer = "Keep this document unchanged".into();
    h.settle();
    h.click_text("Keep this document unchanged");
    for (key, modifiers) in [
        (Key::Equals, Modifiers::CTRL | Modifiers::SHIFT),
        (Key::Plus, Modifiers::CTRL),
        (Key::Equals, Modifiers::CTRL),
    ] {
        h.key(key, modifiers);
    }
    assert_eq!(h.shell.desktop.ui_scale, 1.3);
    h.key(Key::Minus, Modifiers::CTRL);
    assert_eq!(h.shell.desktop.ui_scale, 1.2);
    let press = Event::Key {
        key: Key::Plus,
        physical_key: None,
        pressed: true,
        repeat: true,
        modifiers: Modifiers::CTRL,
    };
    h.frame(vec![press.clone(), press]);
    assert_eq!(h.shell.desktop.ui_scale, 1.4);
    for _ in 0..20 {
        h.key(Key::Plus, Modifiers::CTRL);
    }
    assert_eq!(h.shell.desktop.ui_scale, 2.);
    for _ in 0..20 {
        h.key(Key::Minus, Modifiers::CTRL);
    }
    assert_eq!(h.shell.desktop.ui_scale, 0.3);
    h.key(Key::Num0, Modifiers::CTRL);
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    assert_eq!(
        h.shell.desktop.window(id).buffer,
        "Keep this document unchanged"
    );
}

#[test]
fn chrome_controls_remain_aligned_across_resolutions_and_scales() {
    for (size, scale) in [
        (vec2(640., 480.), 0.3),
        (vec2(640., 480.), 0.75),
        (vec2(960., 600.), 1.25),
        (vec2(1280., 800.), 2.),
        (vec2(1920., 1080.), 1.5),
        (vec2(3840., 2160.), 2.),
    ] {
        for touch in [false, true] {
            let mut h = Harness {
                size,
                ..Harness::default()
            };
            h.shell.desktop.ui_scale = scale;
            h.shell.desktop.large_controls = touch;
            h.shell.desktop.windows.clear();
            let id = h.shell.desktop.launch(AppKind::Files);
            h.settle();
            let w = h.shell.desktop.window(id).clone();
            let logical = size / scale;
            assert!(w.pos[0] + w.size[0] <= logical.x + 0.1);
            assert!(w.pos[1] + w.size[1] <= logical.y + 0.1);
            let height = if touch { 44. } else { 22. };
            let max = pos2(
                w.pos[0] + w.size[0] - 6. - height / 2.,
                w.pos[1] + 6. + height / 2.,
            );
            h.click(max);
            assert!(
                h.shell.desktop.window(id).restore.is_some(),
                "maximize: {size:?} at {scale}"
            );
            // Resize the host while maximized, then restore using its new coordinates.
            h.size *= 0.8;
            h.settle();
            let w = h.shell.desktop.window(id).clone();
            assert!((w.size[0] - h.size.x / scale).abs() < 0.1);
            h.click(pos2(w.size[0] - 6. - height / 2., 6. + height / 2.));
            assert!(h.shell.desktop.window(id).restore.is_none());
            let w = h.shell.desktop.window(id).clone();
            h.click(pos2(
                w.pos[0] + 6. + height / 2.,
                w.pos[1] + 6. + height / 2.,
            ));
            assert!(h.text_position("Move to next desk").is_some());
        }
    }
}

#[test]
fn ctrl_wheel_zooms_shell_without_turning_the_icon_thumbwheel() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Files);
    h.settle();
    let p = h.text_position("Icon size 50").unwrap() - vec2(140., 0.);
    h.frame(vec![
        Event::PointerMoved(p),
        Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0., 2.),
            modifiers: Modifiers::CTRL,
        },
    ]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 1.2);
    assert_eq!(h.shell.desktop.window(id).view_icon_size, 50.);
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., -2.),
        modifiers: Modifiers::CTRL,
    }]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0., 2.),
        modifiers: Modifiers::CTRL,
    }]);
    assert!((h.shell.desktop.ui_scale - 1.005).abs() < 0.0001);
    h.key(Key::Num0, Modifiers::CTRL);
    h.settle();
    let p = h.text_position("Icon size 50").unwrap() - vec2(140., 0.);
    h.frame(vec![
        Event::PointerMoved(p),
        Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0., 1.),
            modifiers: Modifiers::NONE,
        },
    ]);
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    assert!(h.shell.desktop.window(id).view_icon_size > 50.);
    h.shell.desktop.launch(AppKind::Settings);
    h.settle();
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0., 2.),
        modifiers: Modifiers::CTRL,
    }]);
    h.settle();
    assert!(
        (h.shell.desktop.ui_scale - 1.005).abs() < 0.0001,
        "Settings must preserve fine wheel zoom without quantizing it"
    );
}

#[test]
fn zoom_and_viewport_roundtrips_preserve_layout_including_saved_sessions() {
    let mut h = Harness::default();
    let original: Vec<_> = h
        .shell
        .desktop
        .windows
        .iter()
        .map(|w| (w.id, w.pos, w.size))
        .collect();
    h.shell.desktop.ui_scale = 2.;
    h.settle();
    h.size = vec2(800., 600.);
    h.settle();
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.constrained_from.is_some())
    );
    h.shell.desktop =
        vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
    h.size = vec2(1280., 800.);
    h.key(Key::Num0, Modifiers::CTRL);
    h.settle();
    for (id, pos, size) in original {
        let w = h.shell.desktop.window(id);
        assert_eq!(w.pos, pos);
        assert_eq!(w.size, size);
        assert!(w.constrained_from.is_none());
    }
}

#[test]
fn intentional_drag_commits_layout_while_zoomed() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Files);
    h.shell.desktop.window(id).pos = [700., 300.];
    h.shell.desktop.ui_scale = 1.5;
    h.settle();
    let w = h.shell.desktop.window(id).clone();
    assert!(w.constrained_from.is_some());
    let p = pos2(w.pos[0] + 100., w.pos[1] + 17.);
    h.drag(p, p - vec2(50., 30.));
    let moved = h.shell.desktop.window(id).clone();
    assert!(
        moved.constrained_from.is_none(),
        "before {:?}, after {:?}, preferred {:?}",
        w.pos,
        moved.pos,
        moved.constrained_from
    );
    h.key(Key::Num0, Modifiers::CTRL);
    h.settle();
    assert_eq!(h.shell.desktop.window(id).pos, moved.pos);
    assert_eq!(h.shell.desktop.window(id).size, moved.size);
}

#[test]
fn catalog_bottom_tabs_and_directory_status_remain_reachable() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Catalog);
    h.settle();
    let pane_item = h.text_position("Jot").unwrap();
    let tab = h.text_position("Control Panels").unwrap();
    assert!(tab.y > pane_item.y);
    h.click(tab);
    assert_eq!(h.shell.desktop.window(id).tab, 2);
    assert!(h.text_position("System Manager").is_some());
    assert!(
        h.text_position("4 applications • double-click to open")
            .is_some()
    );
    h.shell.desktop.windows.clear();
    h.shell.desktop.launch(AppKind::Files);
    h.settle();
    assert!(h.text_position("6 items").is_some());
}

#[test]
fn catalog_vertical_zoom_wheel_drag_scroll_reset_and_global_zoom_are_independent() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Catalog);
    h.shell.desktop.window(id).pos = [240., 70.];
    h.shell.desktop.window(id).size = [450., 380.];
    h.settle();
    let rail_id = Id::new((id, "catalog-scroll"));
    let up = h.ctx.read_response(rail_id.with("Scroll up")).unwrap().rect;
    let down = h
        .ctx
        .read_response(rail_id.with("Scroll down"))
        .unwrap()
        .rect;
    // Guidebook chrome: 8px client inset plus the 2px pane frame.
    let wheel = pos2(240. + 8. + 2. + 12.5, up.top() + 60.);
    h.drag(wheel, wheel - vec2(0., 50.));
    assert!(h.shell.desktop.window(id).view_icon_size >= 74.);
    let size = h.shell.desktop.window(id).view_icon_size;
    h.frame(vec![
        Event::PointerMoved(wheel),
        Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0., 1.),
            modifiers: Modifiers::NONE,
        },
    ]);
    assert!(h.shell.desktop.window(id).view_icon_size > size);
    let size = h.shell.desktop.window(id).view_icon_size;
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., 1.),
        modifiers: Modifiers::CTRL,
    }]);
    assert_eq!(h.shell.desktop.window(id).view_icon_size, size);
    assert_eq!(h.shell.desktop.ui_scale, 1.1);
    h.key(Key::Num0, Modifiers::CTRL);
    h.settle();
    h.click(pos2(wheel.x, down.bottom() - 12.5));
    assert_eq!(h.shell.desktop.window(id).view_icon_size, 50.);
}

#[test]
fn motif_scrollbar_arrows_page_and_thumb_move_the_catalog_content() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Catalog);
    h.shell.desktop.window(id).pos = [240., 70.];
    h.shell.desktop.window(id).size = [350., 390.];
    h.shell.desktop.window(id).view_icon_size = 128.;
    h.settle();
    let rail_id = Id::new((id, "catalog-scroll"));
    let thumb = |h: &Harness| h.ctx.read_response(rail_id.with("thumb")).unwrap().rect;
    let initial = thumb(&h);
    let down = h
        .ctx
        .read_response(rail_id.with("Scroll down"))
        .unwrap()
        .rect
        .center();
    h.click(down);
    assert!(thumb(&h).top() > initial.top());
    let after_arrow = thumb(&h);
    h.click(pos2(down.x, down.y - 25.));
    assert!(thumb(&h).top() > after_arrow.top());
    let start = thumb(&h).center();
    h.drag(start, pos2(start.x, initial.center().y));
    assert!(thumb(&h).top() < after_arrow.top() + 1.);
    assert!(h.text_position("Directory View").is_some());
}

#[test]
fn registered_application_renders_inside_managed_windows_and_dispatches_commands() {
    use vibe_irix::application::{AppContext, Application};
    struct TestApp;
    impl Application for TestApp {
        fn show(
            &mut self,
            ui: &mut Ui,
            window: &mut vibe_irix::model::ShellWindow,
            context: AppContext<'_>,
        ) {
            ui.label("Registered application");
            if ui.button("Launch a clock").clicked() {
                window.buffer = "Command dispatched".into();
                context
                    .actions
                    .push(vibe_irix::commands::Action::Launch(AppKind::Clock));
            }
        }
    }
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.applications.register(AppKind::Files, TestApp);
    let id = h.shell.desktop.launch(AppKind::Files);
    h.settle();
    assert!(h.text_position("Registered application").is_some());
    h.click_text("Launch a clock");
    assert_eq!(h.shell.desktop.window(id).buffer, "Command dispatched");
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Clock)
    );
}

#[test]
fn horizontal_toolchest_launches_and_falls_back_when_space_is_tight() {
    for touch in [false, true] {
        let mut h = Harness::default();
        h.shell.desktop.horizontal_toolchest = true;
        h.shell.desktop.large_controls = touch;
        h.settle();
        let desktop = h.text_position("Desktop").unwrap();
        let system = h.text_position("System").unwrap();
        assert!((desktop.y - system.y).abs() < 1.);
        assert!(system.x > desktop.x + 200.);
        let files = h
            .shell
            .desktop
            .windows
            .iter()
            .find(|w| w.kind == AppKind::Files)
            .unwrap();
        assert!(files.pos[1] > desktop.y + if touch { 22. } else { 15.5 });
        h.click(desktop);
        h.click_text("Customize Desktop...");
        assert!(
            h.shell
                .desktop
                .windows
                .iter()
                .any(|w| w.kind == AppKind::Settings)
        );
        let snapshot =
            vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
        assert!(snapshot.horizontal_toolchest);
        h.size = vec2(480., 800.);
        h.shell.desktop.windows.clear();
        h.settle();
        let desktop = h.text_position("Desktop").unwrap();
        let help = h.text_position("Help").unwrap();
        assert!(help.y > desktop.y + 100.);
        h.click(desktop);
        h.click_text("Customize Desktop...");
        assert!(
            h.shell
                .desktop
                .windows
                .iter()
                .any(|w| w.kind == AppKind::Settings)
        );
        h.size = vec2(1280., 800.);
        h.settle();
        assert!(
            (h.text_position("Help").unwrap().y - h.text_position("Desktop").unwrap().y).abs() < 1.
        );
    }
}

#[test]
fn injected_session_backend_handles_save_load_and_errors_without_host_files() {
    use std::sync::{Arc, Mutex};
    use vibe_irix::{
        application::{AppContext, Application},
        platform::{SessionBackend, SessionStore},
    };
    #[derive(Clone, Default)]
    struct MemoryStore(Arc<Mutex<String>>);
    impl SessionStore for MemoryStore {
        fn save(&self, data: &str) -> Result<(), String> {
            *self.0.lock().unwrap() = data.to_owned();
            Ok(())
        }
        fn load(&self) -> Result<String, String> {
            Ok(self.0.lock().unwrap().clone())
        }
    }
    struct StoragePanel;
    impl Application for StoragePanel {
        fn show(
            &mut self,
            ui: &mut Ui,
            _: &mut vibe_irix::model::ShellWindow,
            context: AppContext<'_>,
        ) {
            if ui.button("Save through backend").clicked() {
                context
                    .actions
                    .push(vibe_irix::commands::Action::SaveSession);
            }
            if ui.button("Load through backend").clicked() {
                context
                    .actions
                    .push(vibe_irix::commands::Action::LoadSession);
            }
        }
    }
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.applications.register(AppKind::Files, StoragePanel);
    h.shell.desktop.launch(AppKind::Files);
    let store = MemoryStore::default();
    h.shell.session_store = SessionBackend::new(store.clone());
    h.shell.desktop.background = 1;
    h.settle();
    h.click_text("Save through backend");
    assert!(!store.0.lock().unwrap().is_empty());
    h.shell.desktop.background = 2;
    h.click_text("Load through backend");
    h.click_text("Load");
    assert_eq!(h.shell.desktop.background, 1);
    *store.0.lock().unwrap() = "invalid session".into();
    h.click_text("Load through backend");
    h.click_text("Load");
    assert_eq!(h.shell.desktop.background, 1);
    assert!(h.shell.desktop.notice.starts_with("Load failed:"));
}

#[test]
fn sticky_window_menu_desks_and_session_roundtrip() {
    let mut h = Harness::default();
    let id = h.shell.desktop.active.unwrap();
    let w = h.shell.desktop.window(id).clone();
    h.click(pos2(w.pos[0] + 16., w.pos[1] + 16.));
    h.click_text("On all desks");
    assert!(h.shell.desktop.window(id).sticky);
    h.shell.desktop.desk = 2;
    h.settle();
    assert_eq!(h.shell.desktop.active, Some(id));
    let saved = h.shell.desktop.snapshot().unwrap();
    let restored = vibe_irix::model::Desktop::from_snapshot(&saved).unwrap();
    assert!(
        restored
            .windows
            .iter()
            .find(|w| w.id == id)
            .unwrap()
            .on_desk(3)
    );
    h.click(pos2(w.pos[0] + 16., w.pos[1] + 16.));
    h.click_text("Only on this desk");
    assert!(!h.shell.desktop.window(id).sticky);
    assert_eq!(h.shell.desktop.window(id).desk, 2);
    h.shell.desktop.desk = 0;
    h.settle();
    assert_ne!(h.shell.desktop.active, Some(id));
}

#[test]
fn pointer_focus_is_optional_and_does_not_raise_windows() {
    let mut h = Harness::default();
    let first = h.shell.desktop.windows[0].id;
    let active = h.shell.desktop.active;
    h.frame(vec![Event::PointerMoved(pos2(250., 90.))]);
    assert_eq!(h.shell.desktop.active, active);
    h.shell.desktop.focus_follows_pointer = true;
    h.frame(vec![Event::PointerMoved(pos2(255., 90.))]);
    assert_eq!(h.shell.desktop.active, Some(first));
    assert_eq!(h.shell.desktop.windows.last().map(|w| w.id), active);
    // A stationary pointer must not override an explicit activation.
    h.shell.desktop.active = active;
    h.settle();
    assert_eq!(h.shell.desktop.active, active);
    // Hover over the desktop does not clear the active window.
    h.frame(vec![Event::PointerMoved(pos2(1240., 700.))]);
    assert_eq!(h.shell.desktop.active, active);
    let restored =
        vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
    assert!(restored.focus_follows_pointer);
}

#[test]
fn scrollbar_hold_repeats_and_stops_on_release() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Catalog);
    h.shell.desktop.window(id).pos = [240., 70.];
    h.shell.desktop.window(id).size = [350., 390.];
    h.shell.desktop.window(id).view_icon_size = 128.;
    h.settle();
    let rail = Id::new((id, "catalog-scroll"));
    let down = h
        .ctx
        .read_response(rail.with("Scroll down"))
        .unwrap()
        .rect
        .center();
    let thumb_top = |h: &Harness| h.ctx.read_response(rail.with("thumb")).unwrap().rect.top();
    h.frame(vec![
        Event::PointerMoved(down),
        Event::PointerButton {
            pos: down,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    h.settle();
    let pressed = thumb_top(&h);
    for _ in 0..30 {
        h.frame(vec![]);
    }
    assert!(thumb_top(&h) > pressed + 1.);
    h.frame(vec![Event::PointerButton {
        pos: down,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    let released = thumb_top(&h);
    for _ in 0..30 {
        h.frame(vec![]);
    }
    assert_eq!(thumb_top(&h), released);
}

#[test]
fn fsn_navigates_virtual_directories_and_opens_shared_files() {
    let mut h = Harness::default();
    h.click_text("Desktop");
    h.click_text("File System Navigator");
    let id = h.shell.desktop.active.unwrap();
    assert_eq!(h.shell.desktop.window(id).kind, AppKind::Navigator);
    let entry = |h: &Harness, path: &str| {
        h.ctx
            .read_response(Id::new(("fsn-entry", id, path)))
            .unwrap()
            .rect
            .center()
    };
    let documents = "/usr/people/guest/Documents";
    h.double_click(entry(&h, documents));
    assert_eq!(h.shell.desktop.window(id).path, documents);
    h.double_click(entry(&h, "/usr/people/guest/Documents/Notes.txt"));
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Editor && w.buffer.contains("Indigo Magic notes"))
    );
    h.shell
        .desktop
        .windows
        .retain(|w| w.kind != AppKind::Editor);
    h.shell.desktop.focus(id);
    h.settle();
    h.click_text("Back");
    assert_eq!(h.shell.desktop.window(id).path, "/usr/people/guest");
    h.click_text("Up");
    assert_eq!(h.shell.desktop.window(id).path, "/usr/people");
    h.click_text("Root");
    assert_eq!(h.shell.desktop.window(id).path, "/");
    let saved = h.shell.desktop.snapshot().unwrap();
    let restored = vibe_irix::model::Desktop::from_snapshot(&saved).unwrap();
    assert!(
        restored
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Navigator && w.path == "/")
    );
}

#[test]
fn fsn_search_camera_and_narrow_layout_keep_entries_interactive() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Navigator);
    h.shell.desktop.window(id).pos = [220., 40.];
    h.settle();
    let entry_id = Id::new(("fsn-entry", id, "/usr/people/guest/Welcome.txt"));
    let before = h.ctx.read_response(entry_id).unwrap().rect;
    h.click_text("Bird's eye");
    h.settle();
    assert_ne!(h.ctx.read_response(entry_id).unwrap().rect, before);
    h.shell.desktop.window(id).input = "Welcome".into();
    h.settle();
    assert!(h.ctx.read_response(entry_id).is_some());
    assert!(
        h.ctx
            .read_response(Id::new(("fsn-entry", id, "/usr/people/guest/Documents")))
            .is_none()
    );
    h.shell.desktop.window(id).input.clear();
    h.shell.desktop.large_controls = true;
    h.shell.desktop.window(id).size = [400., 450.];
    h.settle();
    let rect = h.ctx.read_response(entry_id).unwrap().rect;
    assert!(rect.is_positive());
    assert!(h.ctx.screen_rect().contains(rect.center()));
    h.touch(1, TouchPhase::Start, rect.center());
    h.touch(1, TouchPhase::End, rect.center());
    h.settle();
    assert_eq!(
        h.shell.desktop.window(id).selected.as_deref(),
        Some("/usr/people/guest/Welcome.txt")
    );
    let rect = h.ctx.read_response(entry_id).unwrap().rect;
    h.touch(1, TouchPhase::Start, rect.center());
    for _ in 0..42 {
        h.frame(vec![]);
    }
    h.touch(1, TouchPhase::End, rect.center());
    h.settle();
    assert!(h.text_position("Open").is_some());
}

#[test]
fn desktop_scale_drag_uses_screen_distance_without_feedback() {
    let mut h = Harness::default();
    h.settle();
    let id = Id::new("desktop-scale");
    let start = h.ctx.read_response(id).unwrap().rect.center();
    h.click(start);
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    h.frame(vec![
        Event::PointerMoved(start),
        Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    let right = start + vec2(100., 0.);
    h.frame(vec![Event::PointerMoved(right)]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 1.5);
    for _ in 0..12 {
        h.frame(vec![]);
    }
    assert_eq!(
        h.shell.desktop.ui_scale, 1.5,
        "stationary pointer must not change scale"
    );
    h.frame(vec![Event::PointerMoved(start / h.ctx.pixels_per_point())]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    let left = start - vec2(160., 0.);
    h.frame(vec![Event::PointerMoved(left)]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 0.3);
    h.frame(vec![Event::PointerButton {
        pos: left / h.ctx.pixels_per_point(),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 0.3);
    h.key(Key::Num0, Modifiers::CTRL);
    assert_eq!(h.shell.desktop.ui_scale, 1.);
}

#[test]
fn thirty_percent_zoom_roundtrips_in_sessions_and_wheel_clamps() {
    let mut h = Harness::default();
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., -20.),
        modifiers: Modifiers::CTRL,
    }]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 0.3);
    let restored =
        vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
    assert_eq!(restored.ui_scale, 0.3);
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., 1.),
        modifiers: Modifiers::CTRL,
    }]);
    assert_eq!(h.shell.desktop.ui_scale, 0.4);
}

#[test]
fn svg_file_opens_viewer_and_wheel_zoom_stays_local() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.open_file(vibe_irix::system::LOGO_PATH);
    assert_eq!(h.shell.desktop.windows[0].kind, AppKind::Viewer);
    h.settle();
    h.click_text("1:1");
    h.frame(vec![
        Event::PointerMoved(pos2(450., 400.)),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., 100.),
            modifiers: Modifiers::NONE,
        },
    ]);
    h.settle();
    assert!(h.text_position("135%").is_some());
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    h.click_text("Fit");
    assert!(h.text_position("135%").is_none());
}

#[test]
fn touch_title_moves_promptly_at_each_desktop_scale() {
    for scale in [1., 2.] {
        let mut h = Harness::default();
        h.shell.desktop.windows.clear();
        h.shell.desktop.ui_scale = scale;
        let id = h.shell.desktop.launch(AppKind::Console);
        h.settle();
        let before = h.shell.desktop.window(id).pos;
        let press = pos2(before[0] + 100., before[1] + 18.);
        h.touch(1, TouchPhase::Start, press);
        h.touch(1, TouchPhase::Move, press - vec2(10. / scale, 0.));
        h.frame(vec![]);
        let after = h.shell.desktop.window(id).pos;
        assert!(
            (after[0] - before[0] + 10. / scale).abs() < 0.1,
            "scale {scale}: {before:?} -> {after:?}"
        );
        h.touch(1, TouchPhase::End, press - vec2(10. / scale, 0.));
        assert!(h.text_position("Move to next desk").is_none());
    }
}

#[test]
fn settings_diamond_groups_change_one_choice_at_a_time() {
    let mut h = Harness {
        size: vec2(1000., 1600.),
        ..Harness::default()
    };
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Settings);
    h.shell.desktop.window(id).pos = [260., 30.];
    h.shell.desktop.window(id).size = [620., 1500.];
    h.settle();
    h.click_text("Horizontal Toolchest");
    assert!(h.shell.desktop.horizontal_toolchest);
    h.click_text("Vertical Toolchest");
    assert!(!h.shell.desktop.horizontal_toolchest);
    h.click_text("Liberation Serif");
    assert_eq!(
        h.shell.desktop.desktop_font,
        vibe_irix::fonts::DesktopFont::Serif
    );
    let restored =
        vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
    assert_eq!(restored.desktop_font, vibe_irix::fonts::DesktopFont::Serif);
    h.click_text("Teal");
    assert_eq!(h.shell.desktop.background, 1);
    h.click_text("Graphite");
    assert_eq!(h.shell.desktop.background, 2);
    h.click_text("Point to type");
    assert!(h.shell.desktop.focus_follows_pointer);
    h.click_text("Click to type");
    assert!(!h.shell.desktop.focus_follows_pointer);
}

#[test]
fn svg_thumbwheel_drag_scroll_reset_and_hover_are_independent() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.open_file(vibe_irix::system::LOGO_PATH);
    h.settle();
    h.click_text("1:1");
    let window_id = h.shell.desktop.active.unwrap();
    let id = Id::new(("svg-viewer", window_id)).with("zoom-wheel");
    let center = h.ctx.read_response(id).unwrap().rect.center();
    h.frame(vec![Event::PointerMoved(center)]);
    h.settle();
    assert!(h.text_position("100%").is_some());
    h.drag(center, center - vec2(0., 100.));
    assert!(h.text_position("200%").is_some());
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    let reset = h.ctx.read_response(id.with("reset")).unwrap().rect.center();
    h.click(reset);
    assert!(h.text_position("100%").is_some());
    h.frame(vec![
        Event::PointerMoved(center),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., 30.),
            modifiers: Modifiers::NONE,
        },
    ]);
    h.settle();
    assert!(h.text_position("107%").is_some());
    assert_eq!(h.shell.desktop.ui_scale, 1.);
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0., 1.),
        modifiers: Modifiers::CTRL,
    }]);
    h.settle();
    assert_eq!(h.shell.desktop.ui_scale, 1.1);
    assert!(h.text_position("107%").is_some());
}

#[test]
fn all_l_shaped_corner_arms_resize_and_keep_opposite_corner_fixed() {
    for (direction, arm) in [
        ([-1., -1.], 0),
        ([-1., -1.], 1),
        ([1., -1.], 0),
        ([1., -1.], 1),
        ([-1., 1.], 0),
        ([-1., 1.], 1),
        ([1., 1.], 0),
        ([1., 1.], 1),
    ] {
        let mut h = Harness::default();
        h.shell.desktop.windows.clear();
        let id = h.shell.desktop.launch(AppKind::Console);
        h.shell.desktop.window(id).pos = [300., 200.];
        h.shell.desktop.window(id).size = [400., 280.];
        h.settle();
        let before = h.shell.desktop.window(id).clone();
        let corner = pos2(
            before.pos[0]
                + if direction[0] > 0. {
                    before.size[0]
                } else {
                    0.
                },
            before.pos[1]
                + if direction[1] > 0. {
                    before.size[1]
                } else {
                    0.
                },
        );
        let inset = if arm == 0 {
            vec2(20., 3.)
        } else {
            vec2(3., 20.)
        };
        let press = corner - vec2(inset.x * direction[0], inset.y * direction[1]);
        h.drag(press, press + vec2(direction[0] * 20., direction[1] * 16.));
        let after = h.shell.desktop.window(id);
        assert!(
            (after.size[0] - 420.).abs() < 0.1,
            "{direction:?} arm {arm}: width {}",
            after.size[0]
        );
        assert!(
            (after.size[1] - 296.).abs() < 0.1,
            "{direction:?} arm {arm}: height {}",
            after.size[1]
        );
        for (axis, direction) in direction.into_iter().enumerate() {
            let far_before = before.pos[axis]
                + if direction < 0. {
                    before.size[axis]
                } else {
                    0.
                };
            let far_after = after.pos[axis] + if direction < 0. { after.size[axis] } else { 0. };
            assert!((far_before - far_after).abs() < 0.1);
        }
    }
}

#[test]
fn winterm_prompt_follows_output_and_clear_resets_scrollback() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Console);
    h.shell.desktop.window(id).output = (0..200).map(|i| format!("output line {i}")).collect();
    h.settle();
    assert!(h.text_position("winterm").is_some());
    let prompt = h
        .text_position("indigo% ")
        .expect("prompt visible after scrollback fills");
    h.click(prompt + vec2(80., 0.));
    h.frame(vec![Event::Text("clear".into())]);
    h.key(Key::Enter, Modifiers::NONE);
    h.settle();
    let window = h.shell.desktop.window(id).clone();
    assert!(window.output.is_empty());
    assert_eq!(window.history.last().unwrap(), "clear");
    assert!(h.text_position("indigo% ").unwrap().y < window.pos[1] + 90.);
}

#[test]
fn audio_panel_controls_virtual_stereo_and_session_does_not_restart_tone() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.launch(AppKind::Audio);
    h.settle();
    h.click_text("Test tone");
    assert!(h.shell.desktop.audio.test_tone);
    let fader = h
        .ctx
        .read_response(Id::new(("audio-fader", "Analog Out", 0)))
        .unwrap()
        .rect;
    h.click(pos2(fader.center().x, fader.top() + 15.));
    assert!(h.shell.desktop.audio.output[0] > 0.95);
    assert_eq!(h.shell.desktop.audio.output[1], 0.65);
    h.click_text("Mute");
    assert_eq!(h.shell.desktop.audio.gain(0), 0.);
    let session = h.shell.desktop.snapshot().unwrap();
    let restored = vibe_irix::model::Desktop::from_snapshot(&session).unwrap();
    assert!(restored.audio.mute);
    assert!(!restored.audio.test_tone);
}

#[test]
fn showcase_draw_save_export_and_undo_share_the_virtual_filesystem() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Showcase);
    h.shell.desktop.window(id).pos = [230., 30.];
    h.settle();
    h.click(
        h.ctx
            .read_response(Id::new(("showcase-tool", id, "Rectangle")))
            .unwrap()
            .rect
            .center(),
    );
    h.drag(pos2(500., 250.), pos2(600., 330.));
    assert_eq!(
        h.shell.desktop.window(id).showcase.as_ref().unwrap().pages[0]
            .items
            .len(),
        1
    );
    h.click_text("Save");
    assert!(!h.shell.desktop.window(id).dirty);
    let saved = h
        .shell
        .desktop
        .system
        .read("/usr/people/guest/Documents/Untitled.showcase")
        .unwrap();
    assert!(vibe_irix::showcase::Document::from_json(&saved).is_ok());
    h.click_text("Export SVG");
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Viewer)
    );
    let svg = h
        .shell
        .desktop
        .system
        .read("/usr/people/guest/Documents/Showcase-page-1.svg")
        .unwrap();
    assert!(vibe_irix::svg::parse(&svg).is_ok());
    h.shell
        .desktop
        .windows
        .retain(|w| w.kind != AppKind::Viewer);
    h.shell.desktop.active = Some(id);
    h.settle();
    h.click_text("Undo");
    assert!(
        h.shell.desktop.window(id).showcase.as_ref().unwrap().pages[0]
            .items
            .is_empty()
    );
}

#[test]
fn chess_board_select_move_and_undo_work_with_pointer_input() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Chess);
    h.settle();
    let board = h
        .ctx
        .read_response(Id::new(("chess", id)).with("board"))
        .unwrap()
        .rect;
    let _ = board;
    let pawn = h
        .ctx
        .read_response(Id::new(("chess-square", id, "e2".to_string())))
        .unwrap()
        .rect
        .center();
    let target = h
        .ctx
        .read_response(Id::new(("chess-square", id, "e4".to_string())))
        .unwrap()
        .rect
        .center();
    h.click(pawn);
    h.click(target);
    assert_eq!(
        h.shell.desktop.window(id).chess.as_ref().unwrap().moves,
        vec!["e2e4"]
    );
    h.click_text("Undo");
    assert!(
        h.shell
            .desktop
            .window(id)
            .chess
            .as_ref()
            .unwrap()
            .moves
            .is_empty()
    );
}

#[test]
fn fsn_panning_animates_then_settles_without_navigating() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Navigator);
    h.shell.desktop.window(id).pos = [220., 40.];
    h.settle();
    for _ in 0..80 {
        h.frame(vec![]);
    }
    let entry = Id::new(("fsn-entry", id, "/usr/people/guest/Documents"));
    let before = h.ctx.read_response(entry).unwrap().rect.center();
    h.drag(pos2(950., 480.), pos2(900., 450.));
    for _ in 0..80 {
        h.frame(vec![]);
    }
    let after = h.ctx.read_response(entry).unwrap().rect.center();
    assert!(before.distance(after) > 5.);
    for _ in 0..30 {
        h.frame(vec![]);
    }
    assert!(after.distance(h.ctx.read_response(entry).unwrap().rect.center()) < 1.);
    assert_eq!(h.shell.desktop.window(id).path, "/usr/people/guest");
}

#[test]
fn showcase_gizmo_is_a_movable_owned_window_and_survives_session_save() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let owner = h.shell.desktop.launch(AppKind::Showcase);
    h.settle();
    let tool = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.owner == Some(owner))
        .unwrap()
        .clone();
    assert_eq!(tool.kind, AppKind::ShowcaseTools);
    let parent_pos = h.shell.desktop.window(owner).pos;
    let start = pos2(tool.pos[0] + 100., tool.pos[1] + 18.);
    h.drag(start, start + vec2(40., -60.));
    assert!(h.shell.desktop.window(tool.id).pos[0] > tool.pos[0] + 30.);
    assert_eq!(h.shell.desktop.window(owner).pos, parent_pos);
    let saved = h.shell.desktop.snapshot().unwrap();
    let restored = vibe_irix::model::Desktop::from_snapshot(&saved).unwrap();
    assert!(
        restored
            .windows
            .iter()
            .any(|w| w.id == tool.id && w.owner == Some(owner))
    );
    h.shell.desktop.window(owner).minimized = true;
    h.settle();
    assert!(h.text_position("Showcase Master Gizmo").is_none());
}

#[test]
fn chess_camera_orbit_and_wheel_preserve_the_game() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Chess);
    h.settle();
    let key = Id::new(("chess-square", id, "a1".to_string()));
    let before = h.ctx.read_response(key).unwrap().rect.center();
    h.click_text("Orbit camera");
    let board = h
        .ctx
        .read_response(Id::new(("chess", id)).with("board"))
        .unwrap()
        .rect;
    let start = board.center_top() + vec2(0., 20.);
    h.drag(start, start + vec2(75., 20.));
    let rotated = h.ctx.read_response(key).unwrap().rect.center();
    assert!(before.distance(rotated) > 20.);
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0., -120.),
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    let zoomed = h.ctx.read_response(key).unwrap().rect.center();
    assert!(zoomed.distance(board.center()) < rotated.distance(board.center()));
    assert!(
        h.shell
            .desktop
            .window(id)
            .chess
            .as_ref()
            .unwrap()
            .moves
            .is_empty()
    );
    h.click_text("Reset view");
    let reset = h.ctx.read_response(key).unwrap().rect.center();
    assert!(before.distance(reset) < 1.);
}

fn wait_for_script(h: &mut Harness, condition: impl Fn(&Harness) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !condition(h) {
        assert!(
            std::time::Instant::now() < deadline,
            "TypeScript worker did not reach expected state"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    h.settle();
}
#[test]
fn javascript_editor_runs_callbacks_resizes_and_stops_windows() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell
        .desktop
        .open_file(vibe_irix::scripting::EXAMPLE_PATH);
    let editor = h.shell.desktop.active.unwrap();
    h.shell.desktop.window(editor).pos = [220., 25.];
    h.shell.desktop.window(editor).size = [800., 650.];
    h.settle();
    h.click_text("Run TS");
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Script)
    });
    let window = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.kind == AppKind::Script)
        .unwrap()
        .id;
    h.click_text("Count +1");
    wait_for_script(&mut h, |h| {
        h.text_position("Hello IRIX: 1 clicks").is_some()
    });
    let field = h
        .ctx
        .read_response(Id::new(("js-control", window, "name")))
        .unwrap()
        .rect
        .center();
    h.click(field);
    h.key(Key::A, Modifiers::CTRL);
    h.frame(vec![Event::Text("Workbench".into())]);
    wait_for_script(&mut h, |h| {
        h.text_position("Hello Workbench: 1 clicks").is_some()
    });
    h.click_text("Enable counter");
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == window)
            .unwrap()
            .script
            .as_ref()
            .unwrap()
            .spec
            .content
            .children[3]
            .value
            == serde_json::Value::Bool(false)
    });
    h.click_text("Count +1");
    assert!(h.text_position("Hello Workbench: 1 clicks").is_some());
    let slider = h
        .ctx
        .read_response(Id::new(("js-control", window, "level")))
        .unwrap()
        .rect;
    h.click(pos2(slider.left() + 5., slider.center().y));
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == window)
            .unwrap()
            .script
            .as_ref()
            .unwrap()
            .spec
            .content
            .children[4]
            .value
            .as_f64()
            .is_some_and(|v| v < 1.)
    });
    let before = h.shell.desktop.window(window).clone();
    let corner = pos2(
        before.pos[0] + before.size[0] - 5.,
        before.pos[1] + before.size[1] - 5.,
    );
    h.drag(corner, corner + vec2(80., 50.));
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == window)
            .unwrap()
            .script
            .as_ref()
            .is_some_and(|s| s.spec.width > 580.)
    });
    h.click_text("Another window");
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .filter(|w| w.kind == AppKind::Script)
            .count()
            == 2
    });
    h.shell.desktop.focus(editor);
    h.settle();
    h.click_text("Stop TS");
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .all(|w| w.kind != AppKind::Script)
    });
}

#[test]
fn outline_drag_keeps_contents_stationary_until_release() {
    let mut h = Harness::default();
    h.shell.desktop.show_contents_while_dragging = false;
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Files);
    h.shell.desktop.window(id).pos = [240., 80.];
    h.settle();
    let before = h.shell.desktop.window(id).pos;
    let start = pos2(before[0] + 100., before[1] + 18.);
    h.frame(vec![
        Event::PointerMoved(start),
        Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]);
    let end = start + vec2(80., 65.);
    h.frame(vec![Event::PointerMoved(end)]);
    h.frame(vec![Event::PointerMoved(end)]);
    assert_eq!(h.shell.desktop.window(id).pos, before);
    h.frame(vec![Event::PointerButton {
        pos: end,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    let after = h.shell.desktop.window(id).pos;
    assert!(
        (after[0] - before[0] - 80.).abs() < 1.,
        "before={before:?} after={after:?}"
    );
    assert!((after[1] - before[1] - 65.).abs() < 1.);
    assert!(
        !vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap())
            .unwrap()
            .show_contents_while_dragging
    );
}

#[test]
fn database_demo_accepts_input_and_queries_sqlite_through_controls() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell
        .desktop
        .open_file("/usr/people/guest/demos/Database.ts");
    h.settle();
    h.click_text("Run TS");
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Script)
    });
    let window = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.kind == AppKind::Script)
        .unwrap()
        .id;
    h.shell.desktop.window(window).pos = [300., 40.];
    h.settle();
    let field = h
        .ctx
        .read_response(Id::new(("js-control", window, "item-name")))
        .unwrap()
        .rect
        .center();
    h.click(field);
    h.frame(vec![Event::Text("Fuel workstation".into())]);
    wait_for_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == window)
            .unwrap()
            .script
            .as_ref()
            .unwrap()
            .spec
            .content
            .children[3]
            .children[0]
            .value
            .as_str()
            == Some("Fuel workstation")
    });
    h.click_text("Add item");
    wait_for_script(&mut h, |h| {
        h.text_position("8 rows; 1 changes from last write")
            .is_some()
    });
    h.click_text("Totals");
    wait_for_script(&mut h, |h| {
        h.text_position("models").is_some() && h.text_position("30").is_some()
    });
}

#[test]
fn legacy_android_script_opens_as_js_and_wasm_does_not_open_as_text() {
    use vibe_irix::system::FileSystem;
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell
        .desktop
        .system
        .write(
            "/usr/people/guest/demos/Database.ts.txt",
            "console.log('test');",
        )
        .unwrap();
    h.shell
        .desktop
        .open_file("/usr/people/guest/demos/Database.ts.txt");
    h.settle();
    assert!(h.text_position("Run TS").is_some());
    let count = h.shell.desktop.windows.len();
    h.shell
        .desktop
        .open_file("/usr/people/guest/demos/sqlite.wasm.txt");
    assert_eq!(h.shell.desktop.windows.len(), count);
    assert!(h.shell.desktop.notice.contains("WebAssembly module"));
}

#[test]
fn jot_has_two_scrollbars_and_focused_touch_pans_both_axes() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Editor);
    let window = h.shell.desktop.window(id);
    window.pos = [220., 30.];
    window.size = [850., 690.];
    window.path = "/tmp/long.ts".into();
    window.buffer = (0..100)
        .map(|i| format!("// line {i}: {}", "abcdefghijklmnopqrstuvwxyz".repeat(20)))
        .collect::<Vec<_>>()
        .join("\n");
    h.settle();
    let pane = Id::new((id, "editor"));
    let horizontal = h
        .ctx
        .read_response(pane.with("horizontal").with("thumb"))
        .unwrap()
        .rect;
    let vertical = h
        .ctx
        .read_response(pane.with("vertical").with("thumb"))
        .unwrap()
        .rect;
    assert!(horizontal.width() > 0. && vertical.height() > 0.);
    h.drag(horizontal.center(), horizontal.center() + vec2(50., 0.));
    h.settle();
    let offset = h
        .ctx
        .data(|data| data.get_temp::<Vec2>(pane.with("offset")))
        .unwrap();
    assert!(offset.x > 0.);
    let point = pos2(horizontal.left() + 250., horizontal.top() - 80.);
    h.touch(1, TouchPhase::Start, point);
    h.touch(1, TouchPhase::End, point);
    h.settle();
    let before = h
        .ctx
        .data(|data| data.get_temp::<Vec2>(pane.with("offset")))
        .unwrap();
    let source = h.shell.desktop.window(id).buffer.clone();
    h.touch(1, TouchPhase::Start, point);
    for step in 1..=5 {
        h.touch(
            1,
            TouchPhase::Move,
            point - vec2(step as f32 * 24., step as f32 * 16.),
        );
    }
    h.touch(1, TouchPhase::End, point - vec2(120., 80.));
    h.settle();
    let after = h
        .ctx
        .data(|data| data.get_temp::<Vec2>(pane.with("offset")))
        .unwrap();
    assert!(
        after.x > before.x + 50.,
        "Horizontal touch pan: {before:?} -> {after:?}"
    );
    assert!(
        after.y > before.y + 40.,
        "Vertical touch pan: {before:?} -> {after:?}"
    );
    assert_eq!(h.shell.desktop.window(id).buffer, source);
}

#[test]
fn desktop_scale_buttons_and_shared_slow_clock() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.settle();
    h.click_text("+");
    assert!((h.shell.desktop.ui_scale - 1.05).abs() < 0.001);
    h.click_text("−");
    assert!((h.shell.desktop.ui_scale - 1.).abs() < 0.001);
    h.shell.desktop.slow_mode = true;
    h.shell.desktop.animation_speed = 0.1;
    h.settle();
    let slow = vibe_irix::animation::clock(&h.ctx);
    assert_eq!(slow.scale, 0.1);
    h.shell.desktop.slow_mode = false;
    h.settle();
    assert!(vibe_irix::animation::clock(&h.ctx).delta > slow.delta * 5.);
}

#[test]
fn informational_status_band_stays_compact_with_touch_controls() {
    let ctx = Context::default();
    let mut sizes = Vec::new();
    for target in [25., 44.] {
        let _ = ctx.run(RawInput::default(), |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = target;
                let response = vibe_irix::widgets::status_line(ui, "Saved");
                let font_height = ui.text_style_height(&TextStyle::Body);
                assert!((1.1..=1.2).contains(&(response.rect.height() / font_height)));
                sizes.push(response.rect.height());
            });
        });
    }
    assert!((sizes[0] - sizes[1]).abs() < 0.01);
}

#[test]
fn text_entry_brightens_on_focus_and_keeps_keyboard_editing() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Editor);
    h.shell.desktop.window(id).pos = [240., 60.];
    h.shell.desktop.window(id).size = [800., 620.];
    for _ in 0..30 {
        h.frame(vec![]);
    }
    let field = Id::new((id, "editor-text"));
    let mut fills = Vec::new();
    fn colors(shape: &Shape, collected: &mut Vec<Color32>) {
        match shape {
            Shape::Rect(rect) => collected.push(rect.fill),
            Shape::Vec(shapes) => {
                for shape in shapes {
                    colors(shape, collected);
                }
            }
            _ => {}
        }
    }
    for shape in &h.output.shapes {
        colors(&shape.shape, &mut fills);
    }
    assert!(fills.contains(&vibe_irix::widgets::ENTRY_BACKGROUND));
    let point = h.ctx.read_response(field).unwrap().rect.center();
    h.click(point);
    h.frame(vec![Event::Text("hello".into())]);
    h.settle();
    assert_eq!(h.shell.desktop.window(id).buffer, "hello");
    fills.clear();
    for shape in &h.output.shapes {
        colors(&shape.shape, &mut fills);
    }
    assert!(fills.contains(&vibe_irix::widgets::ENTRY_FOCUSED));
    h.capture("screenshots/text-entry-focus.png");
}
