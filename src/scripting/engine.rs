//! TypeScript execution core. Owned by one worker; file access stays in the virtual filesystem.
use super::protocol::{Event, Snapshot};
use boa_engine::{Context, Source};
pub struct Engine {
    context: Context,
    frames: usize,
    base: String,
    identity_set: bool,
    started: web_time::Instant,
    jobs: std::rc::Rc<super::jobs::Jobs>,
}
impl Engine {
    pub fn new() -> Result<Self, String> {
        Self::with_files(crate::system::VirtualSystem::default(), "/".into())
    }
    pub fn with_files(files: crate::system::VirtualSystem, base: String) -> Result<Self, String> {
        Self::with_progress(files, base, None)
    }
    pub(super) fn with_progress(
        files: crate::system::VirtualSystem,
        base: String,
        progress: Option<std::sync::mpsc::Sender<super::worker::Update>>,
    ) -> Result<Self, String> {
        let jobs = std::rc::Rc::new(super::jobs::Jobs::default());
        let mut context = Context::builder()
            .job_executor(jobs.clone())
            .build()
            .map_err(|e| e.to_string())?;
        super::resources::install(&mut context, files.clone(), base.clone())?;
        super::modules::install(&mut context, files.clone(), base.clone())?;
        super::wasm::install(&mut context, files, base.clone(), progress)?;
        context
            .eval(Source::from_bytes(include_str!("wasm.js")))
            .map_err(|e| e.to_string())?;

        context
            .runtime_limits_mut()
            .set_loop_iteration_limit(100_000);
        context.runtime_limits_mut().set_recursion_limit(128);
        context.runtime_limits_mut().set_stack_size_limit(16_384);
        context
            .eval(Source::from_bytes(include_str!("tree.js")))
            .map_err(|e| e.to_string())?;
        context
            .eval(Source::from_bytes(include_str!("gl.js")))
            .map_err(|e| e.to_string())?;
        context
            .eval(Source::from_bytes(include_str!("canvas.js")))
            .map_err(|e| e.to_string())?;
        context
            .eval(Source::from_bytes(include_str!("bootstrap.js")))
            .map_err(|e| e.to_string())?;
        context
            .eval(Source::from_bytes(include_str!("modules.js")))
            .map_err(|e| e.to_string())?;
        Ok(Self {
            context,
            jobs,
            frames: 0,
            base,
            identity_set: false,
            started: web_time::Instant::now(),
        })
    }
    pub fn run(&mut self, source: &str) -> Result<Snapshot, String> {
        self.run_named(source, "script.ts")
    }
    pub fn run_named(&mut self, source: &str, name: &str) -> Result<Snapshot, String> {
        if !self.identity_set {
            super::settings::install(
                &mut self.context,
                crate::system::normalize(&self.base, name),
            )?;
            self.identity_set = true;
        }
        super::wasm::reset_budget(&self.context)?;
        if source.len() > 1_000_000 {
            return Err("Script source exceeds 1 MB".into());
        }
        let compiled = super::compiler::compile(source, name)?;
        self.context
            .eval(Source::from_bytes(&compiled))
            .map_err(|e| e.to_string())?;
        self.snapshot()
    }
    pub fn event(&mut self, event: &Event) -> Result<Snapshot, String> {
        self.advance(std::slice::from_ref(event), false)
    }
    /// Dispatch a bounded input batch before painting once; timers cannot be starved by input.
    pub fn advance(&mut self, events: &[Event], tick: bool) -> Result<Snapshot, String> {
        super::wasm::reset_budget(&self.context)?;
        for event in events {
            let payload = serde_json::to_string(event).map_err(|e| e.to_string())?;
            self.context
                .eval(Source::from_bytes(&format!("__bridge.dispatch({payload})")))
                .map_err(|e| e.to_string())?;
        }
        if tick {
            return self.tick();
        }
        self.snapshot()
    }
    pub fn pending(&self) -> usize {
        super::resources::pending(&self.context) + self.jobs.pending() + self.frames
    }
    pub fn tick(&mut self) -> Result<Snapshot, String> {
        self.context
            .eval(Source::from_bytes(&format!(
                "__canvas.tick({})",
                self.started.elapsed().as_secs_f64() * 1000.
            )))
            .map_err(|e| e.to_string())?;
        let results = super::resources::poll(&self.context);
        self.context
            .eval(Source::from_bytes(&format!(
                "__resources.dispatch({results})"
            )))
            .map_err(|e| e.to_string())?;
        self.snapshot()
    }
    fn snapshot(&mut self) -> Result<Snapshot, String> {
        self.context.run_jobs().map_err(|e| e.to_string())?;
        let value = self
            .context
            .eval(Source::from_bytes("__bridge.snapshot()"))
            .map_err(|e| e.to_string())?;
        let text = value
            .to_string(&mut self.context)
            .map_err(|e| e.to_string())?
            .to_std_string_escaped();
        let mut snapshot = Snapshot::parse(&text)?;
        self.frames = snapshot.pending;
        snapshot.pending = self.pending();
        Ok(snapshot)
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        super::resources::cancel_all(&self.context);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wasm_sidecar_uses_script_directory_and_requires_actual_file() {
        let mut files = crate::system::VirtualSystem::writable();
        let bytes = files
            .binary_files
            .remove("/usr/people/guest/demos/sqlite.wasm")
            .unwrap();
        files.nodes.remove("/usr/people/guest/demos/sqlite.wasm");
        files
            .nodes
            .insert("/tmp/sqlite.wasm".into(), Some(String::new()));
        files.binary_files.insert("/tmp/sqlite.wasm".into(), bytes);
        let mut missing =
            Engine::with_files(files.clone(), "/usr/people/guest/demos".into()).unwrap();
        assert!(missing.run("require('./sqlite.ts').open()").is_err());
        files.nodes.insert(
            "/tmp/sqlite.ts".into(),
            Some(include_str!("../../demos/sqlite.ts").into()),
        );
        let mut relocated = Engine::with_files(files.clone(), "/tmp".into()).unwrap();
        relocated.run("const db=require('./sqlite.ts').open();if(db.query('SELECT 6*7').rows[0][0]!==42)throw Error('query');db.close();").unwrap();
        files
            .binary_files
            .insert("/tmp/sqlite.wasm".into(), vec![0, 1, 2]);
        let mut invalid = Engine::with_files(files, "/tmp".into()).unwrap();
        assert!(invalid.run("require('./sqlite.ts').open()").is_err());
    }
    #[test]
    fn sqlite_runs_inside_wasm() {
        let mut engine = Engine::with_files(
            crate::system::VirtualSystem::writable(),
            crate::demos::DIRECTORY.into(),
        )
        .unwrap();
        engine.run(r#"const db=require('./sqlite.ts').open(); db.query('create table notes(id integer primary key, title text)'); db.query('insert into notes(title) values (?)', ["Hello Ω"]); const r=db.query('select * from notes'); if(r.rows[0][1]!=="Hello Ω")throw Error(JSON.stringify(r)); db.close();"#).unwrap();
    }
    #[test]
    fn wasm_exports_memory_lifetime_and_fuel_are_checked() {
        let mut engine = Engine::new().unwrap();
        let bytes = serde_json::to_string(
            include_bytes!("../../tests/fixtures/wasm/probe.wasm").as_slice(),
        )
        .unwrap();
        engine.run(&format!("const m=irix.wasm.load({bytes}); if(m.exports.add(19,23)!==42)throw Error('add'); if(m.exports.identity(9223372036854775807n)!==9223372036854775807n)throw Error('i64'); m.memory.writeString(1024,'Hello Ω'); if(m.memory.readString(1024)!=='Hello Ω')throw Error('memory');")).unwrap();
        assert!(engine.run("m.memory.read(999999999,4)").is_err());
        assert!(engine.run("m.memory.grow(1025)").is_err());
        assert!(engine.run("m.exports.spin()").is_err());
        engine.run("m.close()").unwrap();
        assert!(engine.run("m.exports.add(1,2)").is_err());
        assert!(engine.run("irix.wasm.load([0,1,2])").is_err());
    }
    #[test]
    fn database_demo_runs_queries_and_survives_sql_errors() {
        let mut engine = Engine::with_files(
            crate::system::VirtualSystem::writable(),
            "/usr/people/guest/demos".into(),
        )
        .unwrap();
        let snapshot = engine.run(include_str!("../../demos/Database.ts")).unwrap();
        assert_eq!(snapshot.windows[0].title, "SQLite Database — WASM");
        engine.run("if(db.query('select count(*) from inventory').rows[0][0]!==7)throw Error('seed'); db.query('UPDATE inventory SET quantity=? WHERE id=?',[9,1]); if(db.query('select quantity from inventory where id=1').rows[0][0]!==9)throw Error('update'); db.query('DELETE FROM inventory WHERE id=?',[2]);").unwrap();
        assert!(
            engine
                .run("db.query('SELECT broken FROM inventory')")
                .is_err()
        );
        engine.run("db.query('SELECT * FROM inventory');").unwrap();
        let resized = engine.event(&Event::resize(1, [600., 480.])).unwrap();
        assert_eq!(resized.windows.len(), 1);
    }
    #[test]
    fn callbacks_resize_and_closure_state_roundtrip() {
        let mut engine = Engine::new().unwrap();
        let initial=engine.run("let count=0; const w=irix.createWindow({content:{type:'button',id:'counter',text:'0',onClick(){w.content.text=String(++count)}}}); w.onResize=s=>w.setTitle(String(s.width));").unwrap();
        let callback = initial.windows[0].content.on_click.clone();
        let result = engine
            .event(&Event {
                kind: "control".into(),
                callback,
                value: serde_json::Value::Null,
                ..Event::resize(1, [0., 0.])
            })
            .unwrap();
        assert_eq!(result.windows[0].content.text, "1");
        let result = engine.event(&Event::resize(1, [640., 400.])).unwrap();
        assert_eq!(result.windows[0].title, "640");
        assert!(engine.event(&Event::close(1)).unwrap().windows.is_empty());
    }
    #[test]
    fn fluent_modifications_commit_together_and_cover_windows_and_controls() {
        let mut engine = Engine::new().unwrap();
        engine.run("app.startWindow('w').addTextbox('field','before').addLabel('label','old').checkbox('Check',false,undefined,{id:'check'}).slider('Level',0,0,100,undefined,{id:'slider'}).startRow({id:'row'}).endRow().spacer({id:'space'}).endWindow(); const edit=app.modifyTextBox('field').setValue('after').setEnabled(false);if(app.getValue('field')!=='before')throw Error('early commit');").unwrap();
        let snapshot=engine.run("edit.endmodify().modifyLabel('label').setText('new').endModify().modifyCheckbox('check').setValue(true).endModify().modifySlider('slider').setMin(10).setMax(90).setValue(42).endModify().modifyRow('row').setGap(12).setPadding(3).endModify().modifySpacer('space').setHeight(8).endModify().modifyWindow('w').setTitle('Updated').setWidth(620).setHeight(420).endModify();").unwrap();
        let window = &snapshot.windows[0];
        assert_eq!(window.title, "Updated");
        assert_eq!((window.width, window.height), (620., 420.));
        assert_eq!((window.width_revision, window.height_revision), (1, 1));
        assert_eq!(window.content.children[0].value, "after");
        assert!(!window.content.children[0].enabled);
        assert_eq!(window.content.children[2].value, true);
        assert_eq!(window.content.children[3].value, 42);
        assert!(engine.run("edit.setValue('late')").is_err());
        assert!(engine.run("edit.endModify() ").is_err());
    }
    #[test]
    fn controls_update_by_id_and_retain_user_input_without_rerendering() {
        let mut engine = Engine::new().unwrap();
        let snapshot = engine
            .run(include_str!("../../demos/Controls-by-id.ts"))
            .unwrap();
        let field = &snapshot.windows[0].content.children[1];
        let typed = engine
            .event(&Event {
                kind: "control".into(),
                callback: field.on_change.clone(),
                value: serde_json::json!("Sam"),
                ..Event::resize(1, [0., 0.])
            })
            .unwrap();
        assert_eq!(typed.windows[0].content.children[1].value, "Sam");
        let clicked = engine
            .event(&Event {
                kind: "control".into(),
                callback: typed.windows[0].content.children[2].on_click.clone(),
                value: serde_json::Value::Null,
                ..Event::resize(1, [0., 0.])
            })
            .unwrap();
        assert_eq!(clicked.windows[0].content.children[0].text, "Hello, Sam!");
        let reset = engine
            .run("app.modifyTextBox('name').setValue('Ada').endModify();")
            .unwrap();
        assert_eq!(reset.windows[0].content.children[1].value, "Ada");
        assert!(
            engine
                .run("app.modifyTextBox('missing').setValue('x').endModify()")
                .is_err()
        );
        assert!(
            engine
                .run("app.modifyTextBox('heading').setValue('x').endModify()")
                .is_err()
        );
    }
    #[test]
    fn fluent_builder_rerenders_and_checks_balanced_containers() {
        let mut engine = Engine::new().unwrap();
        let initial = engine
            .run(include_str!("../../assets/scripts/Fluent-demo.ts"))
            .unwrap();
        assert_eq!(initial.windows.len(), 1);
        let callback = initial.windows[0].content.children[1].children[0]
            .on_click
            .clone();
        let result = engine
            .event(&Event {
                kind: "control".into(),
                callback,
                value: serde_json::Value::Null,
                ..Event::resize(1, [0., 0.])
            })
            .unwrap();
        assert_eq!(result.windows.len(), 1);
        assert_eq!(
            result.windows[0].content.children[0].text,
            "Hello IRIX: 1 clicks"
        );
        assert!(
            engine
                .run("app.startWindow('bad').startRow().endwindow()")
                .is_err()
        );
    }
    #[test]
    fn runtime_reports_errors_and_limits_runaway_loops() {
        let mut engine = Engine::new().unwrap();
        assert!(engine.run("while(true) {} ").is_err());
        let mut engine = Engine::new().unwrap();
        assert!(engine.run("let = ;").is_err());
        let mut engine = Engine::new().unwrap();
        assert!(
            engine
                .run("irix.createWindow({content:{type:'label',width:-2}})")
                .is_err()
        );
    }
}
