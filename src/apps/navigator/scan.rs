//! Bounded recursive discovery. Mounted providers are queried on a worker thread.
use super::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
#[derive(Default)]
pub(super) struct Scan {
    key: Option<(String, bool)>,
    pending: Option<mpsc::Receiver<(Vec<Entry>, String)>>,
    pub entries: Vec<Entry>,
    pub status: String,
}
pub(super) type Shared = Arc<Mutex<Scan>>;
impl Scan {
    pub fn update(
        &mut self,
        system: &crate::system::VirtualSystem,
        path: &str,
        recursive: bool,
        refresh: bool,
        ctx: &Context,
    ) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((entries, status)) => {
                    self.entries = entries;
                    self.status = status;
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.status = "Scan worker ended".into();
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50))
                }
            }
        }
        let key = (path.to_owned(), recursive);
        if self.key.as_ref() != Some(&key) || refresh {
            // Do not multiply provider workers while one is still busy.
            if self.pending.is_some() {
                return;
            }
            self.key = Some(key.clone());
            self.entries.clear();
            self.status = "Scanning…".into();
            let files = system.clone();
            let (tx, rx) = mpsc::channel();
            let ctx = ctx.clone();
            match crate::platform::tasks::spawn("fsn-scan", async move {
                let result = collect(&files, &key.0, key.1);
                let _ = tx.send(result);
                ctx.request_repaint();
            }) {
                Ok(_) => self.pending = Some(rx),
                Err(e) => self.status = e.to_string(),
            }
        }
    }
}
pub(super) fn collect(
    files: &impl FileSystem,
    root: &str,
    recursive: bool,
) -> (Vec<Entry>, String) {
    let mut queue = VecDeque::from([(root.to_owned(), 0)]);
    let mut entries = Vec::new();
    let mut errors = 0;
    let mut truncated = false;
    while let Some((path, depth)) = queue.pop_front() {
        let children = match files.list(&path) {
            Ok(children) => children,
            Err(_) => {
                errors += 1;
                continue;
            }
        };
        for (path, directory) in children {
            if entries.len() == 512 {
                truncated = true;
                break;
            }
            let metadata = files.metadata(&path).unwrap_or_default();
            entries.push(Entry {
                path: path.clone(),
                directory,
                bytes: metadata.bytes as usize,
                modified: metadata.modified,
            });
            // Crossing the external mount must be explicit, not a side effect of viewing /.
            if recursive && directory && depth < 5 && path != crate::system::mount::ROOT {
                queue.push_back((path, depth + 1));
            } else if recursive && directory && depth >= 5 {
                truncated = true;
            }
        }
        if truncated && entries.len() == 512 {
            break;
        }
    }
    let status = format!(
        "{} entries{}{}",
        entries.len(),
        if truncated {
            " • overview limit reached"
        } else {
            ""
        },
        if errors > 0 {
            " • some directories unavailable"
        } else {
            ""
        }
    );
    (entries, status)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overview_finds_nested_binary_files_without_reading_contents() {
        let files = crate::system::VirtualSystem::default();
        let (flat, _) = collect(&files, "/usr/people/guest", false);
        let (tree, _) = collect(&files, "/usr/people/guest", true);
        assert!(tree.len() > flat.len());
        assert!(
            tree.iter()
                .any(|e| e.path.ends_with("/sqlite.wasm") && e.bytes > 1000)
        );
        assert!(tree.iter().all(|e| e.modified.is_none()));
    }
}
