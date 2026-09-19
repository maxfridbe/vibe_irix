mod support;
use support::Harness;
use vibe_irix::{
    model::AppKind,
    scripting::{checker::Checker, compiler, engine::Engine},
    system::{FileSystem, VirtualSystem},
};
#[test]
fn types_annotations_generics_enums_and_namespaces_execute() {
    let mut e = Engine::new().unwrap();
    let result=e.run("interface State {n:number}; type Name=string; enum Step {First=3,Next}; namespace Values { export const n:number=Step.Next; } function identity<T>(x:T):T{return x;} const state:State={n:identity<number>(Values.n)}; app.startWindow('ts').label(String(state.n)).endWindow();").unwrap();
    assert_eq!(result.windows[0].content.children[0].text, "4");
    let typed = e
        .run("const typed:number='Oxc does not check assignability';console.log(typed)")
        .unwrap();
    assert_eq!(typed.logs[0], "Oxc does not check assignability");
    let erased = compiler::compile(
        "import type {Name} from './types.ts'; const name:Name='IRIX';",
        "test.ts",
    )
    .unwrap();
    assert!(!erased.contains("import"));
    assert!(
        compiler::compile("import {x} from './x.ts'", "test.ts")
            .unwrap_err()
            .contains("require")
    );
}
#[test]
fn local_typescript_modules_compile_sync_and_async() {
    let mut files = VirtualSystem::writable();
    files.write("/tmp/typed.ts","interface Pair {a:number;b:number}; module.exports={sum(p:Pair):number{return p.a+p.b}};").unwrap();
    let mut e = Engine::with_files(files, "/tmp".into()).unwrap();
    e.run("(async()=>{const m=await require.async('./typed.ts');console.log(m.sum({a:20,b:22}));console.log(require('./typed').sum({a:1,b:2}));})().catch(e=>console.log(e));").unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let s = e.tick().unwrap();
        if s.pending == 0 {
            assert_eq!(s.logs, vec!["42", "3"]);
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}
#[test]
fn background_checks_debounce_and_report_original_source_locations() {
    let mut checker = Checker::default();
    checker.update("const x: number = ;", "bad.ts", 0.);
    checker.update("const x: number = ;", "bad.ts", 0.2);
    assert!(checker.message.contains("waiting"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        checker.update("// Ω\nconst x: number = ;", "bad.ts", 1.);
        checker.update("// Ω\nconst x: number = ;", "bad.ts", 2.);
        if checker.message.contains("bad.ts:2:") {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{}", checker.message);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    checker.update("const x: number = 1;", "good.ts", 3.);
    assert!(!checker.message.contains("bad.ts"));
}
#[test]
fn builtins_and_editor_expose_typescript_without_emitted_files() {
    let files = VirtualSystem::default();
    assert!(
        !files.nodes.keys().any(|path| path.ends_with(".js")),
        "No bundled JS in VFS"
    );
    assert!(
        files
            .read("/usr/people/guest/demos/Typed-controls.ts")
            .unwrap()
            .contains("interface CounterState")
    );
    let mut h = Harness::default();
    h.shell.desktop.windows.clear();
    let id = h.shell.desktop.launch(AppKind::Editor);
    let w = h.shell.desktop.window(id);
    w.path = "/usr/people/guest/demos/Typed-controls.ts".into();
    w.buffer = include_str!("../demos/Typed-controls.ts").into();
    w.output.clear();
    w.pos = [210., 40.];
    w.size = [1020., 700.];
    h.settle();
    assert!(h.text_position("Run TS").is_some());
    assert!(h.text_position("New TS").is_some());
    assert!(h.text_position("Run JS").is_none());
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while h.text_position("TypeScript syntax OK").is_none() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    h.capture("screenshots/typescript-jot.png");
    h.click_text("Run TS");
    while h.text_position("Hello IRIX: 0 clicks").is_none() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    h.click_text("Count");
    while h.text_position("Hello IRIX: 1 clicks").is_none() {
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(std::time::Duration::from_millis(5));
        h.frame(vec![]);
    }
    h.capture("screenshots/typescript-running.png");
}

#[test]
fn session_migration_updates_unchanged_bundles_and_keeps_custom_sources() {
    let mut files = VirtualSystem::writable();
    let old = include_str!("../assets/scripts/migrations/Hello-v26.js");
    files
        .write("/usr/people/guest/demos/Hello.js", old)
        .unwrap();
    files
        .write("/usr/people/guest/demos/Custom.js", "// my script")
        .unwrap();
    vibe_irix::demos::install(&mut files);
    assert!(files.read("/usr/people/guest/demos/Hello.js").is_err());
    assert!(files.read("/usr/people/guest/demos/Hello.ts").is_ok());
    assert_eq!(
        files.read("/usr/people/guest/demos/Custom.js").unwrap(),
        "// my script"
    );
    assert_eq!(
        vibe_irix::demos::migrated_path("/usr/people/guest/demos/Hello.js", old).as_deref(),
        Some("/usr/people/guest/demos/Hello.ts")
    );
}
