//! Debounced editor diagnostics; one in-flight compile per editor, no execution.
use std::sync::mpsc::{self, Receiver};
type Checked = (String, String, Result<(), String>);
#[derive(Default)]
pub struct Checker {
    source: String,
    name: String,
    changed: f64,
    checked: bool,
    pending: Option<Receiver<Checked>>,
    pub message: String,
}
impl Checker {
    pub fn update(&mut self, source: &str, name: &str, now: f64) {
        if self.source != source || self.name != name {
            self.source = source.into();
            self.name = name.into();
            self.changed = now;
            self.checked = false;
            self.message = "TypeScript: waiting for typing…".into();
        }
        if let Some(receiver) = &self.pending {
            match receiver.try_recv() {
                Ok((source, name, result)) => {
                    self.pending = None;
                    if source == self.source && name == self.name {
                        self.checked = true;
                        self.message = result
                            .err()
                            .unwrap_or_else(|| "TypeScript syntax OK".into());
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.checked = true;
                    self.message = "TypeScript checker stopped".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.checked || self.pending.is_some() || now - self.changed < 0.35 {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        let source = self.source.clone();
        let name = self.name.clone();
        match crate::platform::tasks::spawn("typescript-check", async move {
            let result =
                std::panic::catch_unwind(|| super::compiler::compile(&source, &name).map(|_| ()))
                    .unwrap_or_else(|_| Err("TypeScript checker failed".into()));
            let _ = sender.send((source, name, result));
        }) {
            Ok(_) => {
                self.pending = Some(receiver);
                self.message = "Checking TypeScript…".into();
            }
            Err(error) => {
                self.checked = true;
                self.message = format!("Cannot start TypeScript checker: {error}");
            }
        }
    }
}
