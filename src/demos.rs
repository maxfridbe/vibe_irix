//! Embedded demo installation shared by fresh filesystems and session upgrades.
use crate::system::VirtualSystem;
pub const DIRECTORY: &str = "/usr/people/guest/demos";
pub const SCRIPTS: &[(&str, &str)] = &[
    ("GLTeapot.ts", include_str!("../demos/GLTeapot.ts")),
    (
        "GL-workstation.ts",
        include_str!("../demos/GL-workstation.ts"),
    ),
    (
        "Canvas-animation.ts",
        include_str!("../demos/Canvas-animation.ts"),
    ),
    (
        "Window-manager.ts",
        include_str!("../demos/Window-manager.ts"),
    ),
    (
        "Canvas-controls.ts",
        include_str!("../demos/Canvas-controls.ts"),
    ),
    (
        "Typed-controls.ts",
        include_str!("../demos/Typed-controls.ts"),
    ),
    (
        "Controls-bars.ts",
        include_str!("../demos/Controls-bars.ts"),
    ),
    (
        "Network-fetch.ts",
        include_str!("../demos/Network-fetch.ts"),
    ),
    (
        "Dynamic-widgets.ts",
        include_str!("../demos/Dynamic-widgets.ts"),
    ),
    (
        "Scroll-layout.ts",
        include_str!("../demos/Scroll-layout.ts"),
    ),
    ("Wasm-basics.ts", include_str!("../demos/Wasm-basics.ts")),
    (
        "Controls-by-id.ts",
        include_str!("../demos/Controls-by-id.ts"),
    ),
    ("Hello.ts", include_str!("../demos/Hello.ts")),
    ("Calculator.ts", include_str!("../demos/Calculator.ts")),
    ("Todo.ts", include_str!("../demos/Todo.ts")),
    ("Database.ts", include_str!("../demos/Database.ts")),
];
pub const MODULES: &[(&str, &str)] = &[
    ("teapot-mesh.ts", include_str!("../demos/teapot-mesh.ts")),
    ("sqlite.ts", include_str!("../demos/sqlite.ts")),
    ("math.ts", include_str!("../demos/math.ts")),
];
pub const DOCUMENTS: &[(&str, &str)] = &[
    (
        "/usr/people/guest/Documents/vibe-irix.d.ts",
        include_str!("../docs/vibe-irix.d.ts"),
    ),
    (
        "/usr/people/guest/Documents/Fluent-demo.ts",
        include_str!("../assets/scripts/Fluent-demo.ts"),
    ),
    (
        "/usr/people/guest/Documents/Window-demo.ts",
        include_str!("../assets/scripts/Window-demo.ts"),
    ),
    (
        "/usr/people/guest/Documents/LLM-SCRIPTING.md",
        include_str!("../docs/LLM-SCRIPTING.md"),
    ),
];
pub fn previous(path: &str) -> Option<&'static str> {
    match path {
        "/usr/people/guest/demos/Database.ts" => {
            Some(include_str!("../assets/scripts/migrations/Database-v16.js"))
        }
        "/usr/people/guest/demos/Controls-by-id.ts" => Some(include_str!(
            "../assets/scripts/migrations/Controls-by-id-v16.js"
        )),
        "/usr/people/guest/demos/Hello.ts" => {
            Some(include_str!("../assets/scripts/migrations/Hello-v17.js"))
        }
        "/usr/people/guest/demos/Calculator.ts" => Some(include_str!(
            "../assets/scripts/migrations/Calculator-v17.js"
        )),
        "/usr/people/guest/demos/Todo.ts" => {
            Some(include_str!("../assets/scripts/migrations/Todo-v17.js"))
        }
        "/usr/people/guest/Documents/Fluent-demo.ts" => Some(include_str!(
            "../assets/scripts/migrations/Fluent-demo-v17.js"
        )),
        "/usr/people/guest/Documents/Window-demo.ts" => Some(include_str!(
            "../assets/scripts/migrations/Window-demo-v17.js"
        )),
        "/usr/people/guest/Documents/LLM-SCRIPTING.md" => Some(include_str!(
            "../assets/scripts/migrations/LLM-SCRIPTING-v17.md"
        )),
        _ => None,
    }
}

const LEGACY: &[(&str, &str)] = &[
    (
        "/usr/people/guest/demos/Database.js",
        include_str!("../assets/scripts/migrations/Database-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Hello.js",
        include_str!("../assets/scripts/migrations/Hello-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Calculator.js",
        include_str!("../assets/scripts/migrations/Calculator-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Todo.js",
        include_str!("../assets/scripts/migrations/Todo-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Controls-by-id.js",
        include_str!("../assets/scripts/migrations/Controls-by-id-v26.js"),
    ),
    (
        "/usr/people/guest/demos/sqlite.js",
        include_str!("../assets/scripts/migrations/sqlite-v26.js"),
    ),
    (
        "/usr/people/guest/demos/math.js",
        include_str!("../assets/scripts/migrations/math-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Wasm-basics.js",
        include_str!("../assets/scripts/migrations/Wasm-basics-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Scroll-layout.js",
        include_str!("../assets/scripts/migrations/Scroll-layout-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Dynamic-widgets.js",
        include_str!("../assets/scripts/migrations/Dynamic-widgets-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Controls-bars.js",
        include_str!("../assets/scripts/migrations/Controls-bars-v26.js"),
    ),
    (
        "/usr/people/guest/demos/Network-fetch.js",
        include_str!("../assets/scripts/migrations/Network-fetch-v26.js"),
    ),
    (
        "/usr/people/guest/Documents/Window-demo.js",
        include_str!("../assets/scripts/migrations/Window-demo-v26.js"),
    ),
    (
        "/usr/people/guest/Documents/Fluent-demo.js",
        include_str!("../assets/scripts/migrations/Fluent-demo-v26.js"),
    ),
];
pub fn migrated_path(path: &str, source: &str) -> Option<String> {
    let stem = path.strip_suffix(".js")?;
    let target = format!("{stem}.ts");
    (LEGACY
        .iter()
        .any(|(name, old)| *name == path && *old == source)
        || previous(&target) == Some(source))
    .then_some(target)
}
pub fn embedded_binary(path: &str) -> Option<&'static [u8]> {
    match path {
        "/usr/people/guest/demos/sqlite.wasm" => Some(include_bytes!("../demos/sqlite.wasm")),
        "/usr/people/guest/demos/math.wasm" => Some(include_bytes!("../demos/math.wasm")),
        _ => None,
    }
}
pub fn install(files: &mut VirtualSystem) {
    if files.nodes.get("/usr/people/guest") != Some(&None) {
        return;
    }
    for (path, old) in LEGACY {
        if files
            .nodes
            .get(*path)
            .and_then(Option::as_deref)
            .is_some_and(|source| source == *old || migrated_path(path, source).is_some())
        {
            files.nodes.remove(*path);
        }
    }
    files.nodes.entry(DIRECTORY.into()).or_insert(None);
    if files.nodes.get(DIRECTORY) != Some(&None) {
        return;
    }
    let examples = SCRIPTS
        .iter()
        .chain(MODULES)
        .map(|(name, source)| (format!("{DIRECTORY}/{name}"), *source));
    let documents = DOCUMENTS
        .iter()
        .map(|(path, source)| ((*path).to_owned(), *source));
    for (path, source) in examples.chain(documents) {
        if let Some(old) = previous(&path)
            && files.nodes.get(&path).and_then(Option::as_deref) == Some(old)
        {
            files.nodes.insert(path.clone(), Some(source.into()));
        }
        files
            .nodes
            .entry(path)
            .or_insert_with(|| Some(source.into()));
    }
    for (name, bytes) in [
        (
            "sqlite.wasm",
            include_bytes!("../demos/sqlite.wasm").as_slice(),
        ),
        ("math.wasm", include_bytes!("../demos/math.wasm").as_slice()),
    ] {
        let path = format!("{DIRECTORY}/{name}");
        if !files.nodes.contains_key(&path) {
            files.nodes.insert(path.clone(), Some(String::new()));
            files.binary_files.insert(path, bytes.to_vec());
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn document_examples_build_once_and_update_size_labels() {
        use crate::scripting::{engine::Engine, protocol::Event};
        for (path, source) in super::DOCUMENTS
            .iter()
            .filter(|(path, _)| path.ends_with(".ts") && !path.ends_with(".d.ts"))
        {
            let mut engine = Engine::new().unwrap();
            let initial = engine.run(source).unwrap_or_else(|e| panic!("{path}: {e}"));
            let id = initial.windows[0].id;
            let resized = engine.event(&Event::resize(id, [620., 380.])).unwrap();
            assert_eq!(resized.windows.len(), 1);
            assert_eq!(resized.windows[0].id, id);
            assert!(
                resized.windows[0]
                    .content
                    .children
                    .iter()
                    .any(|node| node.text.contains("620 × 380"))
            );
        }
    }
    #[test]
    fn checklist_add_check_remove_updates_only_its_controls() {
        use crate::scripting::{engine::Engine, protocol::Event};
        let mut engine = Engine::new().unwrap();
        engine.run(include_str!("../demos/Todo.ts")).unwrap();
        let snapshot = engine
            .run("app.modifyTextBox('entry').setValue('New task').endModify();")
            .unwrap();
        let added = engine
            .event(&Event {
                kind: "control".into(),
                callback: snapshot.windows[0].content.children[1].children[1]
                    .on_click
                    .clone(),
                value: serde_json::Value::Null,
                ..Event::resize(1, [0., 0.])
            })
            .unwrap();
        let items = &added.windows[0].content.children[2].children;
        assert_eq!(items.len(), 3);
        let checked = engine
            .event(&Event {
                kind: "control".into(),
                callback: items[2].children[0].on_change.clone(),
                value: serde_json::json!(true),
                ..Event::resize(1, [0., 0.])
            })
            .unwrap();
        assert!(
            checked.windows[0]
                .content
                .children
                .iter()
                .any(|n| n.text.starts_with("1 of 3 complete"))
        );
        let removed = engine
            .event(&Event {
                kind: "control".into(),
                callback: checked.windows[0].content.children[2].children[2].children[1]
                    .on_click
                    .clone(),
                value: serde_json::Value::Null,
                ..Event::resize(1, [0., 0.])
            })
            .unwrap();
        assert_eq!(removed.windows[0].content.children[2].children.len(), 2);
        assert_eq!(removed.windows[0].content.children[1].children[0].value, "");
    }
    #[test]
    fn all_unchanged_old_examples_and_guide_upgrade() {
        let mut files = crate::system::VirtualSystem::default();
        let paths: Vec<_> = files
            .nodes
            .keys()
            .filter(|path| super::previous(path).is_some())
            .cloned()
            .collect();
        for path in &paths {
            files
                .nodes
                .insert(path.clone(), Some(super::previous(path).unwrap().into()));
        }
        super::install(&mut files);
        for path in paths {
            assert_ne!(
                files.nodes[&path].as_deref(),
                super::previous(&path),
                "{path}"
            );
        }
    }
    #[test]
    fn upgrade_changes_only_unmodified_examples_and_restored_editor_buffers() {
        use crate::model::{AppKind, Desktop};
        let mut desktop = Desktop::default();
        let path = format!("{}/Database.ts", super::DIRECTORY);
        let old = super::previous(&path).unwrap();
        desktop.system.nodes.insert(path.clone(), Some(old.into()));
        let custom_path = format!("{}/Controls-by-id.ts", super::DIRECTORY);
        let custom = format!("{}\n// My changes", super::previous(&custom_path).unwrap());
        desktop
            .system
            .nodes
            .insert(custom_path.clone(), Some(custom.clone()));
        let id = desktop.launch(AppKind::Editor);
        desktop.window(id).path = path.clone();
        desktop.window(id).buffer = old.into();
        let mut restored = Desktop::from_snapshot(&desktop.snapshot().unwrap()).unwrap();
        assert_eq!(
            restored.system.nodes[&path].as_deref(),
            Some(include_str!("../demos/Database.ts"))
        );
        assert_eq!(
            restored.window(id).buffer,
            include_str!("../demos/Database.ts")
        );
        assert_eq!(
            restored.system.nodes[&custom_path].as_deref(),
            Some(custom.as_str())
        );
    }
    #[test]
    fn all_embedded_demos_create_working_windows() {
        for (name, source) in super::SCRIPTS {
            let mut engine = crate::scripting::engine::Engine::with_files(
                crate::system::VirtualSystem::default(),
                super::DIRECTORY.into(),
            )
            .unwrap();
            let snapshot = engine
                .run(source)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(
                snapshot.windows.len(),
                if *name == "Window-manager.ts" { 2 } else { 1 },
                "{name}"
            );
            if *name == "Calculator.ts" {
                let result = engine.run("calculate('*')").unwrap();
                assert!(
                    result.windows[0]
                        .content
                        .children
                        .iter()
                        .any(|node| node.text == "Result: 36")
                );
            }
        }
    }
}
