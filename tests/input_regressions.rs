mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::model::AppKind;

#[test]
fn jot_touch_tap_activates_ime_and_accepts_text_and_arrows() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Editor);
    h.shell.desktop.window(id).buffer = "abc".into();
    h.settle();
    let p = h.text_position("abc").unwrap();
    h.touch(1, TouchPhase::Start, p);
    h.touch(1, TouchPhase::End, p);
    h.settle();
    assert!(h.output.platform_output.ime.is_some());
    h.key(Key::End, Modifiers::NONE);
    h.frame(vec![Event::Text("XYZ".into())]);
    assert_eq!(h.shell.desktop.window(id).buffer, "abcXYZ");
    h.key(Key::ArrowLeft, Modifiers::NONE);
    h.key(Key::Backspace, Modifiers::NONE);
    assert_eq!(h.shell.desktop.window(id).buffer, "abcXZ");
}

#[test]
fn winterm_focus_types_executes_and_recalls_command() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let editor = h.shell.desktop.launch(AppKind::Editor);
    h.shell.desktop.window(editor).buffer = "other editor".into();
    h.settle();
    h.click_text("other editor");
    let id = h.shell.desktop.launch(AppKind::Console);
    h.settle();
    assert!(h.output.platform_output.ime.is_some());
    h.frame(vec![Event::Text("echo hello".into())]);
    assert_eq!(h.shell.desktop.window(id).input, "echo hello");
    h.key(Key::Enter, Modifiers::NONE);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while h.shell.desktop.window(id).terminal.busy() {
        assert!(
            std::time::Instant::now() < deadline,
            "Winterm worker did not complete"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    assert!(
        h.shell
            .desktop
            .window(id)
            .output
            .iter()
            .any(|line| line == "hello")
    );
    h.key(Key::ArrowUp, Modifiers::NONE);
    assert_eq!(h.shell.desktop.window(id).input, "echo hello");
}

#[test]
fn double_tap_top_left_closes_window() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.large_controls = true;
    let id = h.shell.desktop.launch(AppKind::Help);
    let w = h.shell.desktop.window(id);
    let p = pos2(w.pos[0] + 25., w.pos[1] + 25.);
    h.settle();
    for _ in 0..2 {
        h.touch(1, TouchPhase::Start, p);
        h.touch(1, TouchPhase::End, p);
        h.settle();
    }
    assert!(!h.shell.desktop.windows.iter().any(|w| w.id == id));
}

#[test]
fn desktop_rectangle_selects_icons_and_arrows_navigate() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.settle();
    let a = h.shell.desktop.icon_positions[0];
    let b = h.shell.desktop.icon_positions[1];
    h.drag(pos2(a[0] - 5., a[1] - 5.), pos2(b[0] + 100., b[1] + 90.));
    let state = h
        .ctx
        .data(|d| d.get_temp::<vibe_irix::selection::Selection>(Id::new("desktop-context")))
        .unwrap();
    assert!(state.items.contains(&0) && state.items.contains(&1));
    h.key(Key::ArrowDown, Modifiers::NONE);
    assert_eq!(h.shell.desktop.selected_icon, Some(2));
    h.key(Key::Enter, Modifiers::NONE);
    assert!(
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Catalog)
    );
}

#[test]
fn date_command_reports_wall_clock() {
    let mut files = vibe_irix::system::VirtualSystem::writable();
    let date = files.command("date");
    assert!(date.contains("UTC"));
    assert!(
        date.contains(
            &vibe_irix::platform::clock::now()
                .format("%Y-%m-%d")
                .to_string()
        )
    );
    assert!(!date.contains("session"));
}

#[test]
fn directory_icons_accept_rectangle_selection_and_arrow_navigation() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    for (path, content) in [
        ("/tmp/selection", None),
        ("/tmp/selection/Calculator.ts", Some("".into())),
        ("/tmp/selection/Controls-by-id.ts", Some("".into())),
    ] {
        h.shell.desktop.system.nodes.insert(path.into(), content);
    }
    let id = h.shell.desktop.launch(AppKind::Files);
    h.shell.desktop.window(id).path = "/tmp/selection".into();
    h.shell.desktop.window(id).size = [950., 600.];
    h.shell.desktop.window(id).pos = [230., 60.];
    h.settle();
    let first = h.text_position("Calculator.ts").unwrap();
    let second = h.text_position("Controls-by-id.ts").unwrap();
    h.drag(second + vec2(45., 60.), first - vec2(42., 66.));
    let selection_id = Id::new((id, "file-selection", "/tmp/selection"));
    let selected = h
        .ctx
        .data(|d| d.get_temp::<vibe_irix::selection::Selection>(selection_id))
        .unwrap();
    assert!(selected.items.len() >= 2, "selected {:?}", selected.items);
    let before = h.shell.desktop.window(id).selected.clone();
    h.key(Key::ArrowRight, Modifiers::NONE);
    assert_ne!(h.shell.desktop.window(id).selected, before);
}

fn wait_script(h: &mut Harness, condition: impl Fn(&Harness) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !condition(h) {
        assert!(std::time::Instant::now() < deadline, "Script timeout");
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    h.settle();
}

#[test]
fn focused_script_textbox_accepts_programmatic_update_and_last_close_finishes() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let editor = h.shell.desktop.launch(AppKind::Editor);
    h.shell.desktop.window(editor).path = "/test.ts".into();
    h.shell.desktop.window(editor).buffer = "app.startWindow('w').addTextbox('name','',value=>app.modifyTextBox('name').setValue(value.toUpperCase()).endModify()).addButton('grow','Grow',()=>app.modifyWindow('w').setTitle('Resized').setWidth(640).setHeight(420).endModify()).endWindow();".into();
    h.settle();
    h.click_text("Run TS");
    wait_script(&mut h, |h| {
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
    let field = Id::new(("js-control", window, "name"));
    let center = h.ctx.read_response(field).unwrap().rect.center();
    h.click(center);
    h.frame(vec![Event::Text("ada".into())]);
    wait_script(&mut h, |h| h.text_position("ADA").is_some());
    assert!(h.ctx.memory(|m| m.has_focus(field)));
    h.click_text("Grow");
    wait_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == window)
            .unwrap()
            .size
            == [640., 420.]
    });
    assert_eq!(h.shell.desktop.window(window).size, [640., 420.]);
    let w = h.shell.desktop.window(window);
    let menu = pos2(w.pos[0] + 16., w.pos[1] + 17.);
    h.double_click(menu);
    wait_script(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == editor)
            .unwrap()
            .status
            .contains("finished")
    });
    assert!(
        !h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Script)
    );
}
