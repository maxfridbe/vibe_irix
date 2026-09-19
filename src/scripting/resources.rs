//! Promise resource bridge. Worker threads own only Rust values, never Boa objects.
use crate::system::{FileSystem, VirtualSystem};
use boa_engine::{Context, JsData, JsNativeError, JsResult, JsValue, NativeFunction, js_string};
use boa_gc::{Finalize, Trace};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
#[derive(Trace, Finalize, JsData)]
struct Host {
    #[unsafe_ignore_trace]
    runtime: RefCell<Runtime>,
}
struct Runtime {
    files: VirtualSystem,
    base: String,
    next: u64,
    pending: BTreeMap<u64, Pending>,
}
struct Pending {
    receiver: mpsc::Receiver<Result<Value, String>>,
    cancel: Arc<AtomicBool>,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
#[derive(Deserialize)]
#[serde(default)]
struct Request {
    kind: String,
    url: String,
    method: String,
    headers: BTreeMap<String, String>,
    body: Value,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            kind: "fetch".into(),
            url: String::new(),
            method: "GET".into(),
            headers: Default::default(),
            body: Value::Null,
        }
    }
}
pub fn install(context: &mut Context, files: VirtualSystem, base: String) -> Result<(), String> {
    context.insert_data(Host {
        runtime: RefCell::new(Runtime {
            files,
            base,
            next: 0,
            pending: Default::default(),
        }),
    });
    for (name, func) in [
        (
            "__resourceStart",
            start as fn(&JsValue, &[JsValue], &mut Context) -> JsResult<JsValue>,
        ),
        ("__resourceCancel", cancel),
    ] {
        context
            .register_global_builtin_callable(
                js_string!(name),
                1,
                NativeFunction::from_fn_ptr(func),
            )
            .map_err(|e| e.to_string())?;
    }
    context
        .eval(boa_engine::Source::from_bytes(include_str!("resources.js")))
        .map_err(|e| e.to_string())?;
    Ok(())
}
fn start(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let error = |s: String| JsNativeError::error().with_message(s);
    let input = args
        .first()
        .ok_or_else(|| error("Missing resource request".into()))?
        .to_string(context)?
        .to_std_string_escaped();
    if input.len() > 5 * 1024 * 1024 {
        return Err(error("Resource request too large".into()).into());
    }
    let request: Request = serde_json::from_str(&input).map_err(|e| error(e.to_string()))?;
    if !matches!(request.kind.as_str(), "fetch" | "text" | "bytes" | "image")
        || request.url.len() > 8192
    {
        return Err(error("Invalid resource request".into()).into());
    }
    let host = context
        .get_data::<Host>()
        .ok_or_else(|| error("Resource driver unavailable".into()))?;
    let mut runtime = host.runtime.borrow_mut();
    if runtime.pending.len() >= 8 {
        return Err(error("At most eight pending resources per script".into()).into());
    }
    runtime.next += 1;
    let id = runtime.next;
    let files = runtime.files.clone();
    let base = runtime.base.clone();
    let token = Arc::new(AtomicBool::new(false));
    let cancel = token.clone();
    let (tx, rx) = mpsc::channel();
    crate::platform::tasks::spawn(format!("js-resource-{id}"), async move {
        let result = load(request, &files, &base, &cancel).await;
        let _ = tx.send(result);
    })
    .map_err(|e| error(e.to_string()))?;
    runtime.pending.insert(
        id,
        Pending {
            receiver: rx,
            cancel: token,
        },
    );
    Ok((id as f64).into())
}
fn cancel(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let id = args.first().and_then(JsValue::as_number).unwrap_or(0.) as u64;
    if let Some(host) = context.get_data::<Host>() {
        host.runtime.borrow_mut().pending.remove(&id);
    }
    Ok(JsValue::undefined())
}
pub fn pending(context: &Context) -> usize {
    context
        .get_data::<Host>()
        .map_or(0, |h| h.runtime.borrow().pending.len())
}
pub fn cancel_all(context: &Context) {
    if let Some(h) = context.get_data::<Host>() {
        h.runtime.borrow_mut().pending.clear();
    }
}
pub fn poll(context: &Context) -> Value {
    let Some(host) = context.get_data::<Host>() else {
        return json!([]);
    };
    let mut r = host.runtime.borrow_mut();
    let mut done = Vec::new();
    r.pending.retain(|id, task| {
        let result = match task.receiver.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return true,
            Err(_) => Err("Resource worker ended".into()),
        };
        done.push(match result {
            Ok(value) => json!({"id":id,"ok":true,"value":value}),
            Err(error) => json!({"id":id,"ok":false,"error":error}),
        });
        false
    });
    json!(done)
}
async fn load(
    request: Request,
    files: &VirtualSystem,
    base: &str,
    cancel: &AtomicBool,
) -> Result<Value, String> {
    if cancel.load(Ordering::Acquire) {
        return Err("Resource cancelled".into());
    }
    let (bytes, response) = if request.kind == "fetch"
        || request.url.starts_with("http:")
        || request.url.starts_with("https:")
    {
        let body = match request.body {
            Value::Null => Vec::new(),
            Value::String(text) => text.into_bytes(),
            Value::Array(array) => array
                .into_iter()
                .map(|v| {
                    v.as_u64()
                        .filter(|n| *n <= 255)
                        .map(|n| n as u8)
                        .ok_or("Body must contain bytes".to_string())
                })
                .collect::<Result<Vec<_>, _>>()?,
            _ => return Err("Body must be text or bytes".into()),
        };
        let response = crate::network::driver()
            .request(
                crate::network::Request {
                    url: request.url.clone(),
                    method: request.method,
                    headers: request.headers,
                    body,
                    ..Default::default()
                },
                &format!("TypeScript / {base}"),
            )
            .wait_async(cancel)
            .await?;
        if request.kind != "fetch" && !(200..300).contains(&response.status) {
            return Err(format!("HTTP {}", response.status));
        }
        (response.body.clone(), Some(response))
    } else {
        if request.url.contains("://") {
            return Err("Unsupported resource scheme".into());
        }
        (
            files.read_bytes(&crate::system::normalize(base, &request.url))?,
            None,
        )
    };
    if bytes.len() > 1024 * 1024 {
        return Err("Script resource exceeds 1 MiB".into());
    }
    if cancel.load(Ordering::Acquire) {
        return Err("Resource cancelled".into());
    }
    match request.kind.as_str() {
        "fetch" => {
            let response = response.ok_or("Missing HTTP response")?;
            Ok(
                json!({"url":response.url,"status":response.status,"headers":response.headers,"body":bytes,"text":String::from_utf8_lossy(&bytes)}),
            )
        }
        "text" => Ok(json!(String::from_utf8_lossy(&bytes))),
        "bytes" => Ok(json!(bytes)),
        "image" => {
            use base64::Engine;
            // Decode on this worker to validate the image before resolving its promise.
            let image = crate::image_resources::decode(&bytes)?;
            let source = base64::engine::general_purpose::STANDARD.encode(&bytes);
            Ok(
                json!({"source":format!("data:image/octet-stream;base64,{source}"),"width":image.size[0],"height":image.size[1]}),
            )
        }
        _ => Err("Unknown resource operation".into()),
    }
}
