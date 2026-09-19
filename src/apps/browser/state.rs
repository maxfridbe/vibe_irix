use super::{backend, document, document::Document};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

pub(super) struct Browser {
    pub(super) location: String,
    pub(super) images: super::images::Images,
    pub(super) page: Document,
    pub(super) history: Vec<Document>,
    pub(super) position: usize,
    pub(super) pending: Option<mpsc::Receiver<Result<Document, String>>>,
    pub(super) stopped: bool,
    cancel: Arc<AtomicBool>,
    pub(super) status: String,
    pub(super) zoom: f32,
    pub(super) revision: u64,
    pub(super) source: bool,
    pub(super) started: Option<f64>,
    pub(super) splash_dismissed: bool,
    pub(super) search_open: bool,
    pub(super) search: String,
}
impl Default for Browser {
    fn default() -> Self {
        let page = document::home();
        Self {
            location: page.url.clone(),
            images: Default::default(),
            history: vec![page.clone()],
            page,
            position: 0,
            pending: None,
            stopped: false,
            cancel: Arc::new(AtomicBool::new(false)),
            status: "Document: Done".into(),
            zoom: 1.,
            revision: 0,
            source: false,
            started: None,
            splash_dismissed: false,
            search_open: false,
            search: String::new(),
        }
    }
}
impl Browser {
    pub(super) fn visit(&mut self, address: &str, base: Option<&str>) {
        self.splash_dismissed = true;
        self.cancel.store(true, Ordering::Release);
        self.pending = None;
        self.cancel = Arc::new(AtomicBool::new(false));
        let url = match backend::address(address, base) {
            Ok(url) => url,
            Err(error) => {
                self.status = error;
                return;
            }
        };
        if url == "about:home" {
            self.accept(document::home());
            return;
        }
        self.images.stop();
        self.location = url.clone();
        self.status = format!("Loading {url} …");
        self.stopped = false;
        let (sender, receiver) = mpsc::channel();
        let cancel = self.cancel.clone();
        match crate::platform::tasks::spawn("navigator-fetch", async move {
            let _ = sender.send(backend::fetch_cancelled(&url, &cancel).await);
        }) {
            Ok(_) => self.pending = Some(receiver),
            Err(error) => self.status = format!("Could not start request: {error}"),
        }
    }
    pub(super) fn accept(&mut self, page: Document) {
        self.history.truncate(self.position + 1);
        self.history.push(page.clone());
        if self.history.len() > 16 {
            self.history.remove(0);
        }
        self.position = self.history.len() - 1;
        self.page = page;
        self.location = self.page.url.clone();
        self.revision += 1;
        self.status = "Document: Done".into();
    }
    pub(super) fn poll(&mut self) {
        let result = self.pending.as_ref().map(mpsc::Receiver::try_recv);
        match result {
            Some(Ok(result)) => {
                self.pending = None;
                if self.stopped {
                    return;
                }
                match result {
                    Ok(page) => self.accept(page),
                    Err(error) => self.status = format!("Unable to load page: {error}"),
                }
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.pending = None;
                self.status = "Request worker ended unexpectedly.".into();
            }
            _ => {}
        }
    }
    pub(super) fn stop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        self.pending = None;
        self.stopped = true;
        self.images.stop();
        self.status = "Stopped".into();
    }
    pub(super) fn travel(&mut self, delta: isize) {
        self.cancel.store(true, Ordering::Release);
        self.pending = None;
        self.splash_dismissed = true;
        self.stopped = true;
        self.position = self
            .position
            .saturating_add_signed(delta)
            .min(self.history.len() - 1);
        self.page = self.history[self.position].clone();
        self.location = self.page.url.clone();
        self.revision += 1;
        self.status = "Document: Done (history)".into();
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
