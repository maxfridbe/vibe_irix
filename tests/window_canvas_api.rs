mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::{
    model::AppKind,
    scripting::{engine::Engine, protocol::Event as ScriptEvent},
};
fn wait(h: &mut Harness, ready: impl Fn(&Harness) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
    while !ready(h) {
        assert!(
            std::time::Instant::now() < deadline,
            "UI worker did not settle"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
}
fn launch(source: &str) -> Harness {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Editor);
    let w = h.shell.desktop.window(id);
    w.path = "/usr/people/guest/demos/Test.ts".into();
    w.buffer = source.into();
    w.output.clear();
    h.settle();
    h.click_text("Run TS");
    wait(&mut h, |h| {
        h.shell.desktop.windows.iter().any(|w| w.script.is_some())
    });
    h.settle();
    h
}
#[test]
fn window_modifiers_commands_state_and_close_veto() {
    let mut e = Engine::new().unwrap();
    let first=e.run("let allow=false;app.startWindow('w',{onBeforeClose:()=>allow,onClose:()=>console.log('closed'),onStateChange:s=>console.log(s.state)}).label('Window').endWindow();app.modifyWindow('w').setPosition(30,40).setMinSize(300,200).maximize().endModify();").unwrap();
    assert_eq!(first.commands.len(), 2);
    assert!(e.run("app.modifyWindow('w').setText('bad')").is_err());
    let id = first.windows[0].id;
    let veto = e
        .event(&ScriptEvent {
            kind: "closerequest".into(),
            ..ScriptEvent::close(id)
        })
        .unwrap();
    assert_eq!(veto.windows.len(), 1);
    let state = e
        .event(&ScriptEvent {
            kind: "windowstate".into(),
            value: serde_json::json!({"state":"minimized","x":20,"y":30,"focused":false}),
            ..ScriptEvent::resize(id, [0.; 2])
        })
        .unwrap();
    assert_eq!(state.logs, vec!["minimized"]);
    let closed = e.run("allow=true;app.closeWindow('w');").unwrap();
    assert!(closed.windows.is_empty());
    assert_eq!(closed.logs, vec!["closed"]);
}
#[test]
fn canvas_retained_paint_props_resize_and_frame_callbacks() {
    let mut e = Engine::new().unwrap();
    let s = e.run(include_str!("../demos/Canvas-controls.ts")).unwrap();
    assert!(!s.windows[0].content.children[1].drawing.is_empty());
    let input = s.windows[0].content.children[1].on_input.clone();
    let changed = e
        .event(&ScriptEvent {
            kind: "control".into(),
            callback: input,
            value: serde_json::json!({"type":"wheel","dy":1,"dx":0}),
            ..ScriptEvent::resize(s.windows[0].id, [0.; 2])
        })
        .unwrap();
    assert_eq!(changed.windows[0].content.children[0].text, "Level: 53");
    let scheduled=e.run("app.requestFrame(time=>app.modifyLabel('level').setText('Frame '+(time>=0)).endModify());").unwrap();
    assert!(scheduled.pending > 0);
    assert_eq!(
        e.tick().unwrap().windows[0].content.children[0].text,
        "Frame true"
    );
    assert!(e.run("app.modifyCanvas('dial').setOnPaint(c=>{c.lineWidth=NaN;c.beginPath();c.moveTo(0,0);c.lineTo(5,5);c.stroke();}).endModify();").is_err());
}
#[test]
fn native_canvas_drag_wheel_and_keyboard_change_custom_control() {
    let mut h = launch(include_str!("../demos/Canvas-controls.ts"));
    let id = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.script.is_some())
        .unwrap()
        .id;
    let key = Id::new(("js-control", id, "dial"));
    wait(&mut h, |h| h.ctx.read_response(key).is_some());
    let rect = h.ctx.read_response(key).unwrap().rect;
    h.frame(vec![
        Event::PointerMoved(rect.center()),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., 20.),
            modifiers: Modifiers::NONE,
        },
    ]);
    wait(&mut h, |h| h.text_position("Level: 53").is_some());
    h.click(rect.center());
    h.frame(vec![Event::Key {
        key: Key::ArrowRight,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    wait(&mut h, |h| h.text_position("Level: 54").is_some());
    h.drag(rect.center(), rect.center() + vec2(25., 0.));
    wait(&mut h, |h| h.text_position("Level: 79").is_some());
    h.capture("screenshots/typescript-canvas.png");
}
#[test]
fn native_window_commands_and_chrome_close_veto_roundtrip() {
    let mut h = launch(include_str!("../demos/Window-manager.ts"));
    wait(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .filter(|w| w.script.is_some())
            .count()
            == 2
    });
    let preview = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.script.as_ref().is_some_and(|s| s.spec.title == "Preview"))
        .unwrap()
        .id;
    h.click_text("Minimize");
    wait(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == preview)
            .unwrap()
            .minimized
    });
    h.click_text("Restore");
    wait(&mut h, |h| {
        !h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == preview)
            .unwrap()
            .minimized
    });
    h.click_text("Hide");
    wait(&mut h, |h| {
        !h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == preview)
            .unwrap()
            .policy
            .visible
    });
    h.click_text("Show");
    wait(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .find(|w| w.id == preview)
            .unwrap()
            .policy
            .visible
    });
    h.capture("screenshots/typescript-window-manager.png");
    h.click_text("Open modal tool");
    wait(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.owner == Some(preview) && w.policy.modal)
    });
    let modal = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.owner == Some(preview) && w.policy.modal)
        .unwrap()
        .id;
    h.shell.desktop.focus(preview);
    assert_eq!(h.shell.desktop.active, Some(modal));
    wait(&mut h, |h| {
        h.text_position("normal • 540, 80 • 480 × 300 • focused: false")
            .is_some()
    });
    h.capture("screenshots/typescript-modal-tool.png");
    h.click_text("Done");
    wait(&mut h, |h| {
        !h.shell.desktop.windows.iter().any(|w| w.id == modal)
    });
    h.click_text("Close Preview");
    h.settle();
    assert!(h.shell.desktop.windows.iter().any(|w| w.id == preview));
    h.click_text("Allow Preview to close");
    h.click_text("Close Preview");
    wait(&mut h, |h| {
        !h.shell.desktop.windows.iter().any(|w| w.id == preview)
    });
}

#[test]
fn touch_drag_and_cancel_reach_canvas_without_leaving_capture() {
    let mut h = launch(
        "app.startWindow('touch').addLabel('state','ready').canvas('pad',(c,s)=>{c.fillStyle='#334455';c.fillRect(0,0,s.width,s.height);},{height:200,onInput:e=>{if(e.type==='pointerDown'||e.type==='pointerCancel')app.modifyLabel('state').setText(e.type+(e.pointerType?' '+e.pointerType:'')).endModify();}}).endWindow();",
    );
    let id = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.script.is_some())
        .unwrap()
        .id;
    let key = Id::new(("js-control", id, "pad"));
    wait(&mut h, |h| h.ctx.read_response(key).is_some());
    let point = h.ctx.read_response(key).unwrap().rect.center();
    h.touch(1, TouchPhase::Start, point);
    wait(&mut h, |h| h.text_position("pointerDown touch").is_some());
    h.touch(1, TouchPhase::Move, point + vec2(12., 0.));
    h.touch(1, TouchPhase::Cancel, point + vec2(12., 0.));
    wait(&mut h, |h| h.text_position("pointerCancel").is_some());
}

#[test]
fn custom_controls_with_same_id_in_different_windows_keep_separate_props() {
    let mut e = Engine::new().unwrap();
    let initial=e.run("app.registerControl('same',{paint(c,s,p){c.fillText(String(p.n),0,0)},onInput(event,p,id,windowId){app.modifyCustomControl(id,windowId).setProps({n:p.n+1}).endModify();}});app.startWindow('a').customControl('same','shared',{n:1}).endWindow();app.startWindow('b').customControl('same','shared',{n:2}).endWindow();").unwrap();
    e.event(&ScriptEvent {
        kind: "control".into(),
        callback: initial.windows[1].content.children[0].on_input.clone(),
        value: serde_json::json!({"type":"wheel","dy":1,"dx":0}),
        ..ScriptEvent::resize(initial.windows[1].id, [0.; 2])
    })
    .unwrap();
    e.run("if(app.getWindow('a').content.children[0].props.n!==1 || app.getWindow('b').content.children[0].props.n!==3)throw Error('Shared props');").unwrap();
}

#[test]
fn teapot_application_launches_without_editor_and_closes_cleanly() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    h.shell.desktop.launch(AppKind::Catalog);
    h.settle();
    let p = h.text_position("glteapot").unwrap();
    h.double_click(p);
    wait(&mut h, |h| {
        h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Teapot && w.script.is_some())
    });
    for _ in 0..30 {
        h.frame(vec![]);
    }
    assert!(
        !h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Editor)
    );
    wait(&mut h, |h| {
        h.shell.desktop.windows.iter().filter_map(|w| w.script.as_ref()).any(|view|
        view.spec.content.children.iter().any(|node| node.drawing.iter().any(|d| matches!(d, vibe_irix::scripting::drawing::Draw::Path {points,..} if points.iter().any(|p| p[0]>500. && p[1]>300.)))))
    });
    h.click_text("Spin");
    h.capture("screenshots/glteapot.png");
    let w = h
        .shell
        .desktop
        .windows
        .iter()
        .find(|w| w.kind == AppKind::Teapot)
        .unwrap();
    let close = pos2(w.pos[0] + 16., w.pos[1] + 18.);
    h.double_click(close);
    wait(&mut h, |h| {
        !h.shell
            .desktop
            .windows
            .iter()
            .any(|w| w.kind == AppKind::Teapot)
    });
}
