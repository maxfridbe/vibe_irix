//! Browser fetch. Redirects are rejected so browser auto-follow cannot bypass policy.
use super::*;
use crate::platform::web::error;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

pub(crate) async fn execute(
    driver: &Driver,
    id: u64,
    request: Request,
    cancel: &AtomicBool,
) -> Result<Response, String> {
    let url = address(&request.url)?;
    driver.allowed(&url)?;
    let controller = web_sys::AbortController::new().map_err(error)?;
    let init = web_sys::RequestInit::new();
    init.set_method(&request.method);
    init.set_redirect(web_sys::RequestRedirect::Error);
    init.set_credentials(web_sys::RequestCredentials::Omit);
    init.set_signal(Some(&controller.signal()));
    if !request.body.is_empty() {
        init.set_body(&js_sys::Uint8Array::from(request.body.as_slice()));
    }
    let outgoing = web_sys::Request::new_with_str_and_init(&request.url, &init).map_err(error)?;
    for (key, value) in &request.headers {
        if !key.eq_ignore_ascii_case("user-agent") {
            outgoing.headers().set(key, value).map_err(error)?;
        }
    }
    let window = web_sys::window().ok_or("Browser window unavailable")?;
    driver.transferred(id, request.body.len() as u64, 0);
    let start = Instant::now();
    let response = monitored(
        window.fetch_with_request(&outgoing),
        &controller,
        cancel,
        start,
    )
    .await?
    .dyn_into::<web_sys::Response>()
    .map_err(error)?;
    let status = response.status();
    driver.edit(id, |r| r.code = Some(status));
    let mut headers = BTreeMap::new();
    if let Some(iter) = js_sys::try_iter(&response.headers()).map_err(error)? {
        for entry in iter {
            let pair = js_sys::Array::from(&entry.map_err(error)?);
            if let (Some(k), Some(v)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
                headers.insert(k, v);
            }
        }
    }
    let mut body = Vec::new();
    if let Some(stream) = response.body() {
        let reader = stream
            .get_reader()
            .dyn_into::<web_sys::ReadableStreamDefaultReader>()
            .map_err(|e| error(e.into()))?;
        loop {
            driver.allowed(&url).inspect_err(|_| controller.abort())?;
            let chunk = monitored(reader.read(), &controller, cancel, start).await?;
            if js_sys::Reflect::get(&chunk, &JsValue::from_str("done"))
                .map_err(error)?
                .as_bool()
                == Some(true)
            {
                break;
            }
            let value = js_sys::Reflect::get(&chunk, &JsValue::from_str("value")).map_err(error)?;
            let bytes = js_sys::Uint8Array::new(&value);
            driver.transferred(id, 0, u64::from(bytes.length()));
            if body.len() + bytes.length() as usize > request.limit {
                controller.abort();
                return Err("Response exceeds byte limit".into());
            }
            body.extend(bytes.to_vec());
        }
    }
    Ok(Response {
        status,
        url: response.url(),
        headers,
        body,
    })
}
async fn monitored(
    promise: js_sys::Promise,
    controller: &web_sys::AbortController,
    cancel: &AtomicBool,
    start: Instant,
) -> Result<JsValue, String> {
    // Keep polling cancellation while fetch or stream reads are awaiting network data.
    use std::{cell::RefCell, rc::Rc};
    let result = Rc::new(RefCell::new(None));
    let output = result.clone();
    wasm_bindgen_futures::spawn_local(async move {
        *output.borrow_mut() = Some(JsFuture::from(promise).await);
    });
    loop {
        if cancel.load(Ordering::Acquire) || start.elapsed() > Duration::from_secs(25) {
            controller.abort();
            return Err(if cancel.load(Ordering::Acquire) {
                "Request cancelled"
            } else {
                "Request timed out"
            }
            .into());
        }
        if let Some(value) = result.borrow_mut().take() {
            return value.map_err(|e| {
                format!(
                    "Browser fetch: {} (CORS and redirects are restricted)",
                    error(e)
                )
            });
        }
        crate::platform::web::pause(10).await;
    }
}
