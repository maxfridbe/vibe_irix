mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::{
    model::AppKind,
    scripting::{engine::Engine, protocol::View},
};
#[test]
fn fluent_scroll_clips_moves_and_keeps_edited_control_state() {
    let mut engine = Engine::new().unwrap();
    let snapshot = engine
        .run(include_str!("../demos/Scroll-layout.ts"))
        .unwrap();
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Script);
    let w = h.shell.desktop.window(id);
    w.pos = [240., 40.];
    w.size = [540., 440.];
    w.script = Some(View {
        run: 999,
        spec: snapshot.windows[0].clone(),
        last_size: [0.; 2],
    });
    h.settle();
    let key = Id::new(("js-control", id, "entry-1"));
    let first = h.ctx.read_response(key).unwrap().rect;
    h.click(first.center());
    h.frame(vec![Event::Text(" edited".into())]);
    let before = h.ctx.read_response(key).unwrap().rect;
    h.frame(vec![
        Event::PointerMoved(first.center()),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., -250.),
            modifiers: Modifiers::NONE,
        },
    ]);
    h.settle();
    let after = h.ctx.read_response(key).unwrap().rect;
    assert!(
        after.top() < before.top() - 20.,
        "before={before:?}, after={after:?}"
    );
    assert_eq!(h.shell.desktop.window(id).size, [540., 440.]);
    h.frame(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0., 1000.),
        modifiers: Modifiers::NONE,
    }]);
    h.settle();
    assert!(h.text_position("Editable value 1 edited").is_some());
    let updated = engine
        .run("app.modifyScroll('list').setHeight(180).setPadding(4).endModify();")
        .unwrap();
    assert_eq!(updated.windows[0].content.children[1].padding, 4.);
}
#[test]
fn fsn_camera_and_marks_survive_session_restore() {
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Navigator);
    h.shell.desktop.window(id).fsn.recursive = true;
    h.shell.desktop.window(id).fsn.camera.pan = [4., 6.];
    h.shell
        .desktop
        .window(id)
        .fsn
        .marks
        .push("/usr/people/guest/demos".into());
    let mut restored =
        vibe_irix::model::Desktop::from_snapshot(&h.shell.desktop.snapshot().unwrap()).unwrap();
    let view = &restored.window(id).fsn;
    assert!(view.recursive);
    assert_eq!(view.camera.pan, [4., 6.]);
    assert_eq!(view.marks, vec!["/usr/people/guest/demos"]);
}

#[test]
fn two_axis_script_pane_pans_with_touch() {
    let mut engine = Engine::new().unwrap();
    let mut snapshot=engine.run("app.startWindow('wide').startScroll({id:'pane',horizontal:true,height:'grow'});for(let i=0;i<30;i++)app.label('Wide row '+i,{width:1200,height:44});app.endScroll().endWindow();").unwrap();
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Script);
    let w = h.shell.desktop.window(id);
    w.pos = [240., 40.];
    w.size = [600., 500.];
    w.script = Some(View {
        run: 999,
        spec: snapshot.windows.remove(0),
        last_size: [0.; 2],
    });
    h.settle();
    let pane = Id::new(("js-control", id, "pane"));
    let rail = h
        .ctx
        .read_response(pane.with("horizontal").with("thumb"))
        .unwrap()
        .rect;
    let point = pos2(rail.left() + 220., rail.top() - 100.);
    h.touch(1, TouchPhase::Start, point);
    for step in 1..=5 {
        h.touch(
            1,
            TouchPhase::Move,
            point - vec2(step as f32 * 20., step as f32 * 15.),
        );
    }
    h.touch(1, TouchPhase::End, point - vec2(100., 75.));
    h.settle();
    let offset = h
        .ctx
        .data(|data| data.get_temp::<Vec2>(pane.with("offset")))
        .unwrap();
    assert!(
        offset.x > 50. && offset.y > 30.,
        "offset={offset:?} rail={rail:?} point={point:?}"
    );
}
