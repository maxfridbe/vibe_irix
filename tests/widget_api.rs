mod support;
use bevy_egui::egui::*;
use support::Harness;
use vibe_irix::{
    model::AppKind,
    scripting::{
        engine::Engine,
        protocol::{Event as ScriptEvent, Snapshot, View},
    },
};
fn ids(snapshot: &Snapshot) -> Vec<&str> {
    snapshot.windows[0]
        .content
        .children
        .iter()
        .map(|n| n.id.as_str())
        .collect()
}
#[test]
fn insert_move_delete_and_staged_modifiers_preserve_order_and_reject_invalid_trees() {
    let mut e = Engine::new().unwrap();
    e.run("app.startWindow('w',{layout:{id:'root'}}).addLabel('a','A').startColumn({id:'group'}).addLabel('child','Child').endColumn().addLabel('z','Z').endWindow();").unwrap();
    let pending = e
        .run(
            "app.insertAfter('a').addLabel('b','B').addButton('c','C',()=>console.log('clicked'));",
        )
        .unwrap();
    assert_eq!(ids(&pending), vec!["a", "group", "z"]);
    let inserted = e
        .run("app.endInsert().insertBefore('z',{type:'label',id:'y',text:'Y'});")
        .unwrap();
    assert_eq!(ids(&inserted), vec!["a", "b", "c", "group", "y", "z"]);
    let moved=e.run("app.moveBefore('z','a').modifyButton('c').moveAfter('group').endModify().deleteWidget('b');").unwrap();
    assert_eq!(ids(&moved), vec!["z", "a", "group", "c", "y"]);
    let appended=e.run("app.appendTo('group').addTextbox('edit','kept').endInsert().modifyColumn('group').prepend({type:'label',id:'first',text:'First'}).endModify();").unwrap();
    assert_eq!(
        appended.windows[0].content.children[2]
            .children
            .iter()
            .map(|n| n.id.as_str())
            .collect::<Vec<_>>(),
        vec!["first", "child", "edit"]
    );
    for code in [
        "app.modifyLabel('a').setText('must roll back').insertAfter({type:'label',id:'z'}).endModify()",
        "app.moveBefore('group','child')",
        "app.deleteWidget('root')",
        "app.appendTo('a',{type:'label',id:'bad'})",
    ] {
        assert!(e.run(code).is_err(), "{code}");
    }
    let unchanged = e.run("console.log('ok');").unwrap();
    assert_eq!(ids(&unchanged), vec!["z", "a", "group", "c", "y"]);
    assert_eq!(unchanged.windows[0].content.children[1].text, "A");
    let deleted = e
        .run("app.modifyColumn('group').delete().endModify();")
        .unwrap();
    assert_eq!(ids(&deleted), vec!["z", "a", "c", "y"]);
    assert!(
        e.run("app.modifyLabel('child').show().endModify()")
            .is_err()
    );
}
#[test]
fn hidden_subtrees_keep_values_but_ignore_callbacks_and_recreated_ids_reject_old_events() {
    let mut e = Engine::new().unwrap();
    let initial=e.run("app.startWindow('w').startColumn({id:'group'}).addTextbox('field','saved').addButton('go','Go',()=>console.log('old')).endColumn().endWindow();const change=app.modifyColumn('group').hide();").unwrap();
    assert!(initial.windows[0].content.children[0].visible);
    let callback = initial.windows[0].content.children[0].children[1]
        .on_click
        .clone();
    let event = ScriptEvent {
        kind: "control".into(),
        callback,
        ..ScriptEvent::resize(initial.windows[0].id, [0.; 2])
    };
    let hidden = e.run("change.endModify();").unwrap();
    assert!(!hidden.windows[0].content.children[0].visible);
    assert!(
        hidden.windows[0].content.children[0].children[1]
            .on_click
            .is_none()
    );
    assert!(e.event(&event).unwrap().logs.is_empty());
    let shown = e
        .run("app.show('group');if(app.getValue('field')!=='saved')throw Error('lost value');")
        .unwrap();
    assert!(shown.windows[0].content.children[0].visible);
    assert_eq!(e.event(&event).unwrap().logs, vec!["old"]);
    e.run("const stale=app.modifyButton('go');app.delete('go').appendTo('group').addButton('go','New',()=>console.log('new')).endInsert();").unwrap();
    assert!(e.run("stale.hide().endModify()").is_err());
    assert!(e.event(&event).unwrap().logs.is_empty());
}
#[test]
fn hiding_collapses_layout_and_recreated_textfields_do_not_reuse_focus_cache() {
    let mut e = Engine::new().unwrap();
    let mut s=e.run("app.startWindow('w').addLabel('a','Above',{height:80}).addTextbox('field','Original').addLabel('z','Below').endWindow();").unwrap();
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Script);
    let w = h.shell.desktop.window(id);
    w.pos = [240., 40.];
    w.size = [500., 400.];
    w.script = Some(View {
        run: 999,
        spec: s.windows.remove(0),
        last_size: [0.; 2],
    });
    h.settle();
    let key = Id::new(("js-control", id, "field"));
    let before = h.ctx.read_response(key).unwrap().rect;
    let mut s = e.run("app.hide('a');").unwrap();
    h.shell.desktop.window(id).script.as_mut().unwrap().spec = s.windows.remove(0);
    h.settle();
    assert!(h.text_position("Above").is_none());
    let after = h.ctx.read_response(key).unwrap().rect;
    assert!(before.top() - after.top() > 70.);
    h.click(after.center());
    h.frame(vec![Event::Text(" stale".into())]);
    let mut s=e.run("app.deleteWidget('field').insertBefore('z').addTextbox('field','Replacement').endInsert();").unwrap();
    h.shell.desktop.window(id).script.as_mut().unwrap().spec = s.windows.remove(0);
    h.settle();
    assert!(h.text_position("Replacement").is_some());
    assert!(h.text_position("Original stale").is_none());
}

#[test]
fn bars_and_wheels_retain_values_and_dispatch_callbacks() {
    let mut e = Engine::new().unwrap();
    let s = e.run(include_str!("../demos/Controls-bars.ts")).unwrap();
    let window = s.windows[0].id;
    let wheel = &s.windows[0].content.children[3];
    let changed = e
        .event(&ScriptEvent {
            kind: "control".into(),
            callback: wheel.on_change.clone(),
            value: 65.into(),
            ..ScriptEvent::resize(window, [0.; 2])
        })
        .unwrap();
    assert_eq!(changed.windows[0].content.children[2].text, "Scale: 65%");
    assert_eq!(changed.windows[0].content.children[3].value, 65);
    let path = &changed.windows[0].content.children[1];
    let opened = e
        .event(&ScriptEvent {
            kind: "control".into(),
            callback: path.on_click.clone(),
            value: "/mnt/android".into(),
            ..ScriptEvent::resize(window, [0.; 2])
        })
        .unwrap();
    assert_eq!(
        opened.windows[0].content.children[5].text,
        "Selected: /mnt/android"
    );
    let modified=e.run("app.modifyMenuItem('open').setText('Open file').endModify().modifyFileBar('path').setValue('/mnt/android').endModify().modifyScrollWheel('scale').setMin(10).setMax(300).setValue(42).endModify();").unwrap();
    assert_eq!(
        modified.windows[0].content.children[0].children[0].children[0].text,
        "Open file"
    );
    assert_eq!(
        modified.windows[0].content.children[1].value,
        "/mnt/android"
    );
}

#[test]
fn wheel_input_and_filebar_menu_render_in_native_ui() {
    let mut e = Engine::new().unwrap();
    let mut s = e.run(include_str!("../demos/Controls-bars.ts")).unwrap();
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Script);
    let w = h.shell.desktop.window(id);
    w.pos = [240., 40.];
    w.size = [640., 340.];
    w.script = Some(View {
        run: 999,
        spec: s.windows.remove(0),
        last_size: [0.; 2],
    });
    h.settle();
    let wheel = Id::new(("js-control", id, "scale"));
    let rect = h.ctx.read_response(wheel).unwrap().rect;
    h.frame(vec![
        Event::PointerMoved(rect.center()),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., 32.),
            modifiers: Modifiers::NONE,
        },
    ]);
    assert_eq!(h.ctx.input(|i| i.raw_scroll_delta), Vec2::ZERO);
    let path = Id::new(("js-control", id, "path"));
    h.click(h.ctx.read_response(path).unwrap().rect.center());
    h.frame(vec![Event::Text(" edited".into())]);
    let cache = h
        .ctx
        .data(|d| d.get_temp::<(String, u64, u64)>(path.with("edit-value")))
        .unwrap();
    assert!(cache.0.contains("edited"));
    h.capture("screenshots/js-bars-wheel.png");
    h.click(h.text_position("File").unwrap());
    h.settle();
    assert!(h.text_position("Open path").is_some());
}
