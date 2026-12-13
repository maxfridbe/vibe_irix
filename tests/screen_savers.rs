mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::{
    model::Desktop,
    preferences::Preferences,
    saver::{Mode, Settings},
};

#[test]
fn choose_start_and_dismiss() {
    let mut h = Harness::default();
    h.click_text("Desktop");
    h.click_text("Screen Savers...");
    h.click_text("Diatoms");
    assert_eq!(h.shell.desktop.saver.mode, Mode::Diatoms);
    h.click_text("Off");
    h.click_text("5 min");
    assert_eq!(h.shell.desktop.saver.minutes, 5);
    h.click_text("Start now");
    assert_eq!(h.output.platform_output.cursor_icon, CursorIcon::None);
    h.key(Key::Escape, Modifiers::NONE);
    assert!(h.text_position("Start now").is_some());
}

#[test]
fn idle_interval_resets_and_wake_tap_is_consumed() {
    let mut h = Harness::default();
    h.time += 3600.;
    h.frame(vec![]);
    let pos = h.text_position("Desktop").unwrap();
    h.shell.desktop.saver = Settings {
        mode: Mode::Qix,
        minutes: 1,
    };
    h.frame(vec![Event::PointerMoved(pos)]);
    h.time += 58.;
    h.frame(vec![]);
    assert!(h.text_position("Desktop").is_some());
    h.time += 3.;
    h.frame(vec![]);
    assert_eq!(h.output.platform_output.cursor_icon, CursorIcon::None);
    h.touch(1, TouchPhase::Start, pos);
    h.touch(1, TouchPhase::End, pos);
    h.settle();
    assert!(h.text_position("Desktop").is_some());
    assert!(h.shell.desktop.tool_menu.is_none());
}

#[test]
fn all_modes_render_and_restore_preferences() {
    let mut h = Harness::default();
    h.size = vec2(390., 844.);
    for mode in [
        Mode::Random,
        Mode::Octahedra,
        Mode::Diatoms,
        Mode::ElectroPaint,
        Mode::Falls,
        Mode::SpacePlants,
        Mode::Rotor,
        Mode::Pyro,
        Mode::Pop,
        Mode::Hop,
        Mode::Flame,
        Mode::Qix,
        Mode::Image,
        Mode::Life,
        Mode::Swarm,
        Mode::Blank,
    ] {
        let settings = Settings { mode, minutes: 1 };
        h.shell.desktop.saver = settings;
        h.time += 61.;
        h.settle();
        assert_eq!(
            h.output.platform_output.cursor_icon,
            CursorIcon::None,
            "{mode:?}"
        );
        assert!(!h.output.shapes.is_empty());
        h.frame(vec![Event::PointerMoved(pos2(20., 20.))]);
        h.settle();
        let mut restored = Desktop::default();
        Preferences::decode(&Preferences::capture(&h.shell.desktop).encode())
            .unwrap()
            .apply(&mut restored);
        assert_eq!(restored.saver, settings);
        assert_eq!(
            Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap())
                .unwrap()
                .saver,
            settings
        );
    }
}

#[test]
fn small_landscape_touch_controls_are_reachable() {
    let mut h = Harness::default();
    h.size = vec2(640., 360.);
    h.shell.desktop.large_controls = true;
    h.settle();
    h.click_text("Desktop");
    h.click_text("Screen Savers...");
    assert!(h.text_position("Octahedra").unwrap().y > h.text_position("Random").unwrap().y);
    let start = h.text_position("Start now").unwrap();
    assert!(h.ctx.screen_rect().contains(start));
    h.click(start);
    assert_eq!(h.output.platform_output.cursor_icon, CursorIcon::None);
}
