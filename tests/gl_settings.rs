use vibe_irix::{
    scripting::{drawing::Draw, engine::Engine},
    system::VirtualSystem,
};
#[test]
fn gl_projects_interpolated_triangles_and_clips_geometry() {
    let mut engine = Engine::new().unwrap();
    let result = engine.run("app.startWindow('w').canvas('c',(c,s)=>{const g=c.getContext('gl');g.begin(g.TRIANGLES);g.color3f(1,0,0);g.vertex2f(-1,-1);g.color3f(0,1,0);g.vertex2f(1,-1);g.color3f(0,0,1);g.vertex2f(0,1);g.end();},{width:200,height:100}).endWindow();").unwrap();
    let drawing = &result.windows[0].content.children[0].drawing;
    match &drawing[0] {
        Draw::Mesh { points, colors } => {
            assert_eq!(points, &vec![[0., 100.], [200., 100.], [100., 0.]]);
            assert_eq!(
                colors,
                &vec![[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]]
            );
        }
        _ => panic!("Expected colored mesh"),
    }
    let clipped = engine.run("app.modifyCanvas('c').setOnPaint((c,s)=>{const g=gl.createContext(c,s);g.translatef(1,0,0);g.begin(g.TRIANGLES);g.vertex2f(-1,-1);g.vertex2f(1,-1);g.vertex2f(0,1);g.end();}).endModify();").unwrap();
    let meshes = &clipped.windows[0].content.children[0].drawing;
    assert_eq!(meshes.len(), 2);
    for draw in meshes {
        if let Draw::Mesh { points, .. } = draw {
            assert!(
                points
                    .iter()
                    .all(|p| p[0] >= 0. && p[0] <= 200. && p[1] >= 0. && p[1] <= 100.)
            );
        }
    }
    assert!(
        engine
            .run("gl.createContext({}, {width:10,height:10}).popMatrix()")
            .is_err()
    );
    assert!(
        engine
            .run("gl.createContext({}, {width:10,height:10}).vertex2f(0,0)")
            .is_err()
    );
}
#[test]
fn settings_namespace_is_host_assigned_and_resources_round_trip() {
    let files = VirtualSystem::writable();
    let mut a = Engine::with_files(files.clone(), "/tmp".into()).unwrap();
    let mut b = Engine::with_files(files, "/tmp".into()).unwrap();
    a.run_named("const settings=require('irix:settings');settings.set('angle',35);settings.set('uiScale',99);if(settings.getOS('uiScale')===99)throw Error('OS write');", "one.ts").unwrap();
    b.run_named("const settings=require('irix:settings');if(settings.get('angle')!==null)throw Error('cross-executable read');settings.set('angle',72);", "two.ts").unwrap();
    a.run("if(settings.get('angle')!==35)throw Error('cross-executable write');if(!settings.executableKey)throw Error('identity');").unwrap();
    assert!(a.run("settings.set('../two*angle',0)").is_err());
    assert!(a.run("settings.set('large','x'.repeat(17000))").is_err());
    let mut encoded = vibe_irix::preferences::Preferences::default().encode();
    vibe_irix::preferences::scripts::append(&mut encoded);
    assert!(encoded.contains("VibeIrixApp*"));
    vibe_irix::preferences::scripts::load(&encoded);
    a.run("if(settings.get('angle')!==35)throw Error('reload');settings.delete('angle');if(settings.get('angle',7)!==7)throw Error('delete');").unwrap();
    b.run("if(settings.get('angle')!==72)throw Error('other executable lost');")
        .unwrap();
    let mut demo = Engine::new().unwrap();
    let snapshot = demo
        .run_named(
            include_str!("../demos/GL-workstation.ts"),
            "GL-workstation.ts",
        )
        .unwrap();
    assert_eq!(snapshot.windows.len(), 1);
    assert!(snapshot.windows[0].content.children[1].drawing.len() > 3);
}

#[test]
fn teapot_runs_solid_wireframe_and_animation_with_public_api() {
    let mut e =
        Engine::with_files(VirtualSystem::default(), "/usr/people/guest/demos".into()).unwrap();
    let solid = e
        .run_named(include_str!("../demos/GLTeapot.ts"), "GLTeapot.ts")
        .unwrap();
    assert_eq!(solid.windows[0].title, "glteapot");
    assert!(solid.windows[0].content.children[1].drawing.len() > 500);
    assert!(solid.pending > 0);
    let wire = e.run("wire=true;redraw();").unwrap();
    assert!(wire.windows[0].content.children[1].drawing.len() > 1500);
    e.tick().unwrap();
}
