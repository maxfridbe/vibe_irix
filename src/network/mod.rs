//! Application-owned egress gateway. Every native HTTP request passes this driver.
mod transport;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};
use web_time::Instant;
#[derive(Clone, Deserialize)]
#[serde(default)]
pub struct Request {
    pub url: String,
    pub method: String,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
    pub limit: usize,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            url: String::new(),
            method: "GET".into(),
            headers: BTreeMap::new(),
            body: Vec::new(),
            limit: 1024 * 1024,
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Response {
    pub url: String,
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}
impl Response {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Running,
    Complete,
    Denied,
    Cancelled,
    Failed,
}
#[derive(Clone)]
pub struct Record {
    pub id: u64,
    pub source: String,
    pub method: String,
    pub destination: String,
    pub host: String,
    pub hops: Vec<String>,
    pub status: Status,
    pub code: Option<u16>,
    pub sent: u64,
    pub received: u64,
    pub elapsed_ms: u64,
    pub error: String,
}
#[derive(Clone)]
pub struct Snapshot {
    pub online: bool,
    pub blocked: Vec<String>,
    pub records: Vec<Record>,
    pub sent: u64,
    pub received: u64,
    pub total: u64,
    pub active: usize,
}
struct State {
    online: bool,
    blocked: BTreeSet<String>,
    next: u64,
    sent: u64,
    received: u64,
    records: VecDeque<Record>,
    active: BTreeMap<u64, Arc<AtomicBool>>,
}
#[derive(Clone)]
pub struct Driver(Arc<Mutex<State>>);
impl Default for Driver {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(State {
            online: true,
            blocked: Default::default(),
            next: 0,
            sent: 0,
            received: 0,
            records: Default::default(),
            active: Default::default(),
        })))
    }
}
static DRIVER: OnceLock<Driver> = OnceLock::new();
pub fn driver() -> &'static Driver {
    DRIVER.get_or_init(Driver::default)
}
pub struct Task {
    pub id: u64,
    receiver: mpsc::Receiver<Result<Response, String>>,
    cancel: Arc<AtomicBool>,
}
impl Task {
    pub fn poll(&self) -> Option<Result<Response, String>> {
        match self.receiver.try_recv() {
            Ok(v) => Some(v),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err("Network worker ended".into())),
            Err(mpsc::TryRecvError::Empty) => None,
        }
    }
    pub async fn wait_async(self, external: &AtomicBool) -> Result<Response, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.wait(external)
        }
        #[cfg(target_arch = "wasm32")]
        loop {
            if external.load(Ordering::Acquire) {
                self.cancel();
                return Err("Request cancelled".into());
            }
            if let Some(result) = self.poll() {
                return result;
            }
            crate::platform::web::pause(10).await;
        }
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    /// Worker-only convenience. Never call this from the UI or JS execution thread.
    pub fn wait(self, external: &AtomicBool) -> Result<Response, String> {
        loop {
            if external.load(Ordering::Acquire) {
                self.cancel();
                return Err("Request cancelled".into());
            }
            match self.receiver.recv_timeout(Duration::from_millis(25)) {
                Ok(result) => return result,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => return Err("Network worker ended".into()),
            }
        }
    }
}
impl Drop for Task {
    fn drop(&mut self) {
        self.cancel();
    }
}
impl Driver {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn snapshot(&self) -> Snapshot {
        let s = self.state();
        Snapshot {
            online: s.online,
            blocked: s.blocked.iter().cloned().collect(),
            records: s.records.iter().cloned().collect(),
            sent: s.sent,
            received: s.received,
            total: s.next,
            active: s.active.len(),
        }
    }
    pub fn set_online(&self, online: bool) {
        let mut s = self.state();
        s.online = online;
        if !online {
            for token in s.active.values() {
                token.store(true, Ordering::Release);
            }
        }
    }
    pub fn block(&self, host: &str, blocked: bool) -> Result<(), String> {
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let host = url::Host::parse(&host)
            .map_err(|_| "Enter a hostname without scheme or port")?
            .to_string();
        let mut s = self.state();
        if blocked {
            s.blocked.insert(host);
        } else {
            s.blocked.remove(&host);
        }
        Ok(())
    }
    pub fn clear_completed(&self) {
        self.state().records.retain(|r| r.status == Status::Running);
    }
    fn allowed(&self, url: &url::Url) -> Result<(), String> {
        let s = self.state();
        if !s.online {
            return Err("Network interface vnet0 is offline".into());
        }
        let host = url
            .host_str()
            .unwrap_or("")
            .trim_end_matches('.')
            .to_ascii_lowercase();
        if s.blocked
            .iter()
            .any(|rule| host == *rule || host.ends_with(&format!(".{rule}")))
        {
            return Err(format!("Host blocked: {host}"));
        }
        Ok(())
    }
    fn edit(&self, id: u64, change: impl FnOnce(&mut Record)) {
        if let Some(record) = self.state().records.iter_mut().find(|r| r.id == id) {
            change(record);
        }
    }
    fn transferred(&self, id: u64, sent: u64, received: u64) {
        let mut s = self.state();
        s.sent += sent;
        s.received += received;
        if let Some(r) = s.records.iter_mut().find(|r| r.id == id) {
            r.sent += sent;
            r.received += received;
        }
    }
    pub fn request(&self, mut request: Request, source: &str) -> Task {
        request.method = request.method.to_ascii_uppercase();
        let (sender, receiver) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let parsed = address(&request.url);
        let validation = parsed
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|url| self.allowed(url))
            .and_then(|_| validate(&request));
        let mut s = self.state();
        s.next += 1;
        let id = s.next;
        if s.records.len() >= 512
            && let Some(i) = s.records.iter().position(|r| r.status != Status::Running)
        {
            s.records.remove(i);
        }
        let error = validation
            .err()
            .or_else(|| (s.active.len() >= 8).then(|| "Network concurrency limit reached".into()));
        s.records.push_back(Record {
            id,
            source: source.chars().take(160).collect(),
            method: request.method.clone(),
            destination: parsed
                .as_ref()
                .map_or_else(|_| "[invalid URL]".into(), redacted),
            host: parsed
                .as_ref()
                .ok()
                .and_then(|u| u.host_str())
                .unwrap_or("")
                .into(),
            hops: Vec::new(),
            status: if error.is_some() {
                Status::Denied
            } else {
                Status::Running
            },
            code: None,
            sent: 0,
            received: 0,
            elapsed_ms: 0,
            error: error.clone().unwrap_or_default(),
        });
        if let Some(error) = error {
            let _ = sender.send(Err(error));
            return Task {
                id,
                receiver,
                cancel,
            };
        }
        s.active.insert(id, cancel.clone());
        drop(s);
        let driver = self.clone();
        let token = cancel.clone();
        let failed = sender.clone();
        let spawn = crate::platform::tasks::spawn(format!("vnet0-{id}"), async move {
            let start = Instant::now();
            #[cfg(not(target_arch = "wasm32"))]
            let result = transport::execute(&driver, id, request, &token);
            #[cfg(target_arch = "wasm32")]
            let result = transport::execute(&driver, id, request, &token).await;
            driver.edit(id, |r| {
                r.elapsed_ms = start.elapsed().as_millis() as u64;
                r.status = if token.load(Ordering::Acquire) {
                    Status::Cancelled
                } else if result.is_ok() {
                    Status::Complete
                } else if result.as_ref().err().is_some_and(|e| {
                    e.starts_with("Host blocked:") || e.contains("vnet0 is offline")
                }) {
                    Status::Denied
                } else {
                    Status::Failed
                };
                if let Err(error) = &result {
                    r.error = error.clone();
                }
            });
            driver.state().active.remove(&id);
            let _ = sender.send(result);
        });
        if let Err(error) = spawn {
            self.state().active.remove(&id);
            self.edit(id, |r| {
                r.status = Status::Failed;
                r.error = error.to_string();
            });
            let _ = failed.send(Err(error.to_string()));
        }
        Task {
            id,
            receiver,
            cancel,
        }
    }
}
pub fn address(value: &str) -> Result<url::Url, String> {
    let url = url::Url::parse(value).map_err(|_| "Invalid HTTP URL")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Only HTTP/HTTPS without embedded credentials is allowed".into());
    }
    Ok(url)
}
fn redacted(url: &url::Url) -> String {
    let mut url = url.clone();
    url.set_query(None);
    url.set_fragment(None);
    url.into()
}
fn validate(r: &Request) -> Result<(), String> {
    if !matches!(
        r.method.as_str(),
        "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE" | "OPTIONS"
    ) {
        return Err("Unsupported HTTP method".into());
    }
    if r.limit == 0
        || r.limit > 8 * 1024 * 1024
        || r.body.len() > 1024 * 1024
        || r.headers.len() > 64
        || r.url.len() > 8192
    {
        return Err("Request exceeds resource limits".into());
    }
    if r.headers.iter().any(|(k, v)| {
        k.len() > 256
            || v.len() > 8192
            || matches!(
                k.to_ascii_lowercase().as_str(),
                "host"
                    | "content-length"
                    | "connection"
                    | "transfer-encoding"
                    | "proxy-authorization"
            )
    }) {
        return Err("Unsupported request header".into());
    }
    if matches!(r.method.as_str(), "GET" | "HEAD") && !r.body.is_empty() {
        return Err("GET/HEAD requests cannot have a body".into());
    }
    Ok(())
}
