//! Worker lifecycle: bounded stack, progress updates, and visible panic reporting.
use super::{
    engine::Engine,
    protocol::{Event, Snapshot},
};
use crate::system::VirtualSystem;
use std::sync::mpsc::{Receiver, Sender};
pub(super) enum Update {
    Progress(String),
    Result(Result<Snapshot, String>),
}
#[allow(clippy::too_many_arguments)]
pub(super) fn start(
    id: u64,
    files: VirtualSystem,
    base: String,
    name: String,
    source: String,
    input: Receiver<Option<Event>>,
    output: Sender<Update>,
) -> std::io::Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::Builder::new()
            .name(format!("irix-ts-{id}"))
            .stack_size(8 * 1024 * 1024)
            .spawn(move || run(files, base, name, source, input, output))
            .map(|_| ())
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::platform::tasks::spawn(format!("irix-ts-{id}"), async move {
            let mut engine = match Engine::with_progress(files, base, Some(output.clone())) {
                Ok(engine) => engine,
                Err(error) => {
                    let _ = output.send(Update::Result(Err(error)));
                    return;
                }
            };
            if !send(&output, engine.run_named(&source, &name)) {
                return;
            }
            loop {
                let mut events = Vec::new();
                for _ in 0..16 {
                    match input.try_recv() {
                        Ok(Some(event)) => events.push(event),
                        Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => return,
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    }
                }
                if (!events.is_empty() || engine.pending() > 0)
                    && !send(&output, engine.advance(&events, true))
                {
                    return;
                }
                crate::platform::web::pause(20).await;
            }
        })
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn run(
    files: VirtualSystem,
    base: String,
    name: String,
    source: String,
    input: Receiver<Option<Event>>,
    output: Sender<Update>,
) {
    guard(&output, || {
        let _ = output.send(Update::Progress("Initializing TypeScript runtime".into()));
        let mut engine = match Engine::with_progress(files, base, Some(output.clone())) {
            Ok(engine) => engine,
            Err(error) => {
                let _ = output.send(Update::Result(Err(error)));
                return;
            }
        };
        let _ = output.send(Update::Progress("Compiling TypeScript with Oxc".into()));
        if !send(&output, engine.run_named(&source, &name)) {
            return;
        }
        let interval = std::time::Duration::from_millis(33);
        let mut deadline = std::time::Instant::now() + interval;
        loop {
            let mut events = Vec::new();
            let timeout = deadline.saturating_duration_since(std::time::Instant::now());
            match input.recv_timeout(timeout) {
                Ok(Some(event)) => events.push(event),
                Ok(None) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            }
            // Bound each batch so continuous pointer traffic cannot postpone timers.
            for _ in 0..63 {
                match input.try_recv() {
                    Ok(Some(event)) => events.push(event),
                    Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => return,
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                }
            }
            let due = std::time::Instant::now() >= deadline;
            if (!events.is_empty() || (due && engine.pending() > 0))
                && !send(&output, engine.advance(&events, due))
            {
                return;
            }
            if due {
                // Do not try to catch up missed frames after an expensive paint.
                deadline = std::time::Instant::now() + interval;
            }
        }
    });
}
#[cfg(any(not(target_arch = "wasm32"), test))]
fn guard(output: &Sender<Update>, action: impl FnOnce()) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(action));
    if let Err(panic) = result {
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("Unknown runtime panic");
        let _ = output.send(Update::Result(Err(format!("Worker panicked: {message}"))));
    }
}
fn send(output: &Sender<Update>, result: Result<Snapshot, String>) -> bool {
    let ok = result.is_ok();
    output.send(Update::Result(result)).is_ok() && ok
}

#[cfg(test)]
mod tests {
    #[test]
    fn continuous_input_does_not_starve_animation() {
        use super::*;
        use std::{
            sync::mpsc,
            time::{Duration, Instant},
        };
        let (sender, input) = mpsc::channel();
        let (output, receiver) = mpsc::channel();
        start(999, VirtualSystem::default(), "/".into(), "animation.ts".into(),
            "let ticks=0;const w=irix.createWindow({content:{type:'label',text:'0'}});function frame(){w.content.text=String(++ticks);app.requestFrame(frame);}app.requestFrame(frame);".into(), input, output).unwrap();
        // Wait until startup, then keep the input queue nonempty during every paint.
        loop {
            if let Update::Result(result) = receiver.recv_timeout(Duration::from_secs(10)).unwrap()
            {
                result.unwrap();
                break;
            }
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut animated = false;
        while Instant::now() < deadline {
            for _ in 0..64 {
                sender.send(Some(Event::resize(1, [400., 300.]))).unwrap();
            }
            if let Ok(Update::Result(result)) = receiver.recv_timeout(Duration::from_millis(5)) {
                let snapshot = result.unwrap();
                if snapshot.windows[0].content.text != "0" {
                    animated = true;
                    break;
                }
            }
        }
        sender.send(None).unwrap();
        assert!(
            animated,
            "animation deadline must run even when input never becomes idle"
        );
    }

    #[test]
    fn worker_panics_are_reported_to_the_editor() {
        let (sender, receiver) = std::sync::mpsc::channel();
        super::guard(&sender, || panic!("test runtime panic"));
        match receiver.try_recv().unwrap() {
            super::Update::Result(Err(error)) => assert!(error.contains("test runtime panic")),
            _ => panic!("Panic was not reported"),
        }
    }
}
