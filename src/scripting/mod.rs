//! Virtual-desktop scripting: isolated engine workers and a typed UI protocol.
pub const EXAMPLE_PATH: &str = "/usr/people/guest/Documents/Fluent-demo.ts";
pub mod checker;
pub mod compiler;
pub mod drawing;
pub mod engine;
pub mod highlight;
mod jobs;
mod modules;
pub mod protocol;
mod resources;
mod settings;
mod wasm;
pub mod windows;
mod worker;
use crate::model::{AppKind, Desktop};
use protocol::{Event, Snapshot, View};
use std::{
    collections::{BTreeMap, HashSet},
    sync::{Mutex, mpsc},
};
struct Run {
    editor: u64,
    application: Option<AppKind>,
    sender: mpsc::Sender<Option<Event>>,
    receiver: Mutex<mpsc::Receiver<worker::Update>>,
    started: web_time::Instant,
    ready: bool,
    stage: String,
    windows: BTreeMap<u64, u64>,
    closed: HashSet<u64>,
    states: BTreeMap<u64, serde_json::Value>,
}
impl Drop for Run {
    fn drop(&mut self) {
        let _ = self.sender.send(None);
    }
}
#[derive(Default)]
pub struct Scripts {
    next: u64,
    runs: BTreeMap<u64, Run>,
}
impl Scripts {
    pub fn start(&mut self, editor: u64, source: String, desktop: &mut Desktop) {
        self.stop(editor, desktop);
        if let Some(window) = desktop.windows.iter_mut().find(|w| w.id == editor) {
            window.output.clear();
        }
        self.next += 1;
        let id = self.next;
        let (sender, input) = mpsc::channel();
        let (output, receiver) = mpsc::channel();
        let files = desktop.system.clone();
        let base = desktop
            .windows
            .iter()
            .find(|w| w.id == editor)
            .map(|w| crate::system::normalize(&w.path, ".."))
            .unwrap_or_else(|| files.cwd.clone());
        let name = desktop
            .windows
            .iter()
            .find(|w| w.id == editor)
            .map(|w| w.path.clone())
            .unwrap_or_else(|| "script.ts".into());
        let result = worker::start(id, files, base, name, source, input, output);
        match result {
            Ok(_) => {
                self.runs.insert(
                    id,
                    Run {
                        editor,
                        application: None,
                        sender,
                        receiver: Mutex::new(receiver),
                        started: web_time::Instant::now(),
                        ready: false,
                        stage: "Creating worker thread".into(),
                        windows: Default::default(),
                        closed: Default::default(),
                        states: Default::default(),
                    },
                );
            }
            Err(e) => report_error(
                desktop,
                editor,
                format!("Cannot start TypeScript worker: {e}"),
            ),
        }
    }
    pub fn start_application(
        &mut self,
        kind: AppKind,
        path: &str,
        source: &str,
        desktop: &mut Desktop,
    ) {
        if let Some(run) = self.runs.values().find(|run| run.application == Some(kind)) {
            if let Some(id) = run.windows.values().next() {
                desktop.focus(*id);
            }
            return;
        }
        let editor = desktop.launch(AppKind::Editor);
        desktop.window(editor).path = path.into();
        self.start(editor, source.into(), desktop);
        if let Some(run) = self.runs.get_mut(&self.next) {
            run.application = Some(kind);
        }
        desktop.windows.retain(|w| w.id != editor);
    }
    pub fn stop(&mut self, editor: u64, desktop: &mut Desktop) {
        let ids: Vec<_> = self
            .runs
            .iter()
            .filter(|(_, r)| r.editor == editor)
            .map(|(id, _)| *id)
            .collect();
        for id in ids {
            self.remove(id, desktop);
        }
    }
    fn remove(&mut self, id: u64, desktop: &mut Desktop) {
        self.runs.remove(&id);
        desktop
            .windows
            .retain(|w| w.script.as_ref().is_none_or(|s| s.run != id));
    }
    pub fn event(&self, run: u64, event: Event) {
        if let Some(runtime) = self.runs.get(&run) {
            let _ = runtime.sender.send(Some(event));
        }
    }
    pub fn poll(&mut self, desktop: &mut Desktop, ctx: &bevy_egui::egui::Context) {
        let mut finished = Vec::new();
        for (&id, run) in &mut self.runs {
            if run.application.is_none()
                && !desktop
                    .windows
                    .iter()
                    .any(|w| w.id == run.editor && w.kind == AppKind::Editor)
            {
                finished.push(id);
                continue;
            }
            for (&key, &window) in &run.windows {
                if !desktop.windows.iter().any(|w| w.id == window) && run.closed.insert(key) {
                    let _ = run.sender.send(Some(Event::close(key)));
                }
            }
            for (&key, &window) in &run.windows {
                if let Some(state) = windows::state(desktop, window)
                    && run.states.get(&key) != Some(&state)
                {
                    run.states.insert(key, state.clone());
                    let _ = run.sender.send(Some(Event {
                        kind: "windowstate".into(),
                        value: state,
                        ..Event::resize(key, [0.; 2])
                    }));
                }
            }
            let mut disconnected = false;
            let mut messages = Vec::new();
            if let Ok(receiver) = run.receiver.lock() {
                loop {
                    match receiver.try_recv() {
                        Ok(update) => messages.push(update),
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
            } else {
                disconnected = true;
            }
            for update in messages {
                match update {
                    worker::Update::Progress(stage) => {
                        run.stage = stage;
                        if let Some(editor) =
                            desktop.windows.iter_mut().find(|w| w.id == run.editor)
                        {
                            editor.status = run.stage.clone();
                            editor.output.push(run.stage.clone());
                        }
                    }
                    worker::Update::Result(Ok(snapshot)) => {
                        if !run.ready
                            && let Some(editor) =
                                desktop.windows.iter_mut().find(|w| w.id == run.editor)
                        {
                            editor.output.push("TypeScript running".into());
                        }
                        run.ready = true;
                        let complete = snapshot.windows.is_empty()
                            && (snapshot.pending == 0 || !run.windows.is_empty());
                        apply_snapshot(desktop, id, run, snapshot, ctx);
                        if complete {
                            if let Some(editor) =
                                desktop.windows.iter_mut().find(|w| w.id == run.editor)
                            {
                                editor.status = "TypeScript finished — no open windows".into();
                                editor.output.push(editor.status.clone());
                            }
                            finished.push(id);
                        }
                    }
                    worker::Update::Result(Err(error)) => {
                        report_error(desktop, run.editor, format!("TypeScript: {error}"));
                        finished.push(id);
                    }
                }
                ctx.request_repaint();
            }
            if !finished.contains(&id) {
                if disconnected {
                    report_error(
                        desktop,
                        run.editor,
                        format!("TypeScript worker exited during {}", run.stage),
                    );
                    finished.push(id);
                } else if !run.ready && run.started.elapsed() > std::time::Duration::from_secs(30) {
                    report_error(
                        desktop,
                        run.editor,
                        format!(
                            "TypeScript startup timed out during {}. Stop and retry; see crash logs if this repeats.",
                            run.stage
                        ),
                    );
                    finished.push(id);
                }
            }
        }
        for id in finished {
            self.remove(id, desktop);
        }
        if !self.runs.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(25));
        }
    }
}
fn report_error(desktop: &mut Desktop, id: u64, error: String) {
    desktop.notice = error.clone();
    if let Some(editor) = desktop.windows.iter_mut().find(|w| w.id == id) {
        editor.status = error.clone();
        editor.output.push(error);
    }
}
fn apply_snapshot(
    desktop: &mut Desktop,
    id: u64,
    run: &mut Run,
    snapshot: Snapshot,
    ctx: &bevy_egui::egui::Context,
) {
    let current: HashSet<_> = snapshot.windows.iter().map(|w| w.id).collect();
    desktop.windows.retain(|w| {
        w.script
            .as_ref()
            .is_none_or(|s| s.run != id || current.contains(&s.spec.id))
    });
    run.windows.retain(|key, _| current.contains(key));
    for spec in snapshot.windows {
        if run.closed.contains(&spec.id) {
            continue;
        }
        let window = if let Some(window) = run.windows.get(&spec.id) {
            *window
        } else {
            let window = desktop.launch(run.application.unwrap_or(AppKind::Script));
            let w = desktop.window(window);
            w.size = [spec.width, spec.height];
            run.windows.insert(spec.id, window);
            window
        };
        if let Some(w) = desktop.windows.iter_mut().find(|w| w.id == window) {
            let last_size = w.script.as_ref().map_or([0., 0.], |s| s.last_size);
            if let Some((width_revision, height_revision)) = w
                .script
                .as_ref()
                .map(|previous| (previous.spec.width_revision, previous.spec.height_revision))
            {
                if width_revision != spec.width_revision {
                    w.commit_geometry();
                    w.size[0] = spec.width;
                    w.restore = None;
                }
                if height_revision != spec.height_revision {
                    w.commit_geometry();
                    w.size[1] = spec.height;
                    w.restore = None;
                }
            }
            w.script = Some(View {
                run: id,
                spec,
                last_size,
            });
        }
    }
    windows::apply(desktop, snapshot.commands, &run.windows, ctx);
    if let Some(editor) = desktop.windows.iter_mut().find(|w| w.id == run.editor) {
        editor.output.extend(snapshot.logs);
        if editor.output.len() > 100 {
            editor.output.drain(..editor.output.len() - 100);
        }
        editor.status = "TypeScript running".into();
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    #[test]
    fn final_window_snapshot_finishes_runtime_and_editor_status() {
        let mut desktop = Desktop::default();
        let editor = desktop.launch(AppKind::Editor);
        let (sender, _input) = mpsc::channel();
        let (output, receiver) = mpsc::channel();
        let mut scripts = Scripts::default();
        scripts.runs.insert(
            1,
            Run {
                editor,
                application: None,
                sender,
                receiver: Mutex::new(receiver),
                started: web_time::Instant::now(),
                ready: true,
                stage: "Running".into(),
                windows: Default::default(),
                closed: Default::default(),
                states: Default::default(),
            },
        );
        output
            .send(worker::Update::Result(Ok(Snapshot {
                commands: vec![],
                pending: 0,
                windows: vec![],
                logs: vec!["Closed".into()],
            })))
            .unwrap();
        scripts.poll(&mut desktop, &bevy_egui::egui::Context::default());
        assert!(scripts.runs.is_empty());
        assert_eq!(
            desktop.window(editor).status,
            "TypeScript finished — no open windows"
        );
        assert!(
            desktop
                .window(editor)
                .output
                .iter()
                .any(|line| line == "Closed")
        );
    }
    #[test]
    fn disconnected_or_timed_out_worker_never_leaves_starting_status() {
        for disconnected in [true, false] {
            let mut desktop = Desktop::default();
            let editor = desktop.launch(AppKind::Editor);
            desktop.window(editor).status = "Starting TypeScript…".into();
            let (sender, _input) = mpsc::channel();
            let (output, receiver) = mpsc::channel();
            let mut scripts = Scripts::default();
            scripts.runs.insert(
                1,
                Run {
                    editor,
                    application: None,
                    sender,
                    receiver: Mutex::new(receiver),
                    started: web_time::Instant::now() - std::time::Duration::from_secs(31),
                    ready: false,
                    stage: "Initializing runtime".into(),
                    windows: Default::default(),
                    closed: Default::default(),
                    states: Default::default(),
                },
            );
            let output = if disconnected {
                drop(output);
                None
            } else {
                Some(output)
            };
            scripts.poll(&mut desktop, &bevy_egui::egui::Context::default());
            assert!(scripts.runs.is_empty());
            assert!(!desktop.window(editor).status.contains("Starting"));
            assert!(desktop.window(editor).status.contains(if disconnected {
                "exited"
            } else {
                "timed out"
            }));
            drop(output);
        }
    }
}
