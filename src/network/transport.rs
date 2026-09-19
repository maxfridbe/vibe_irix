//! The only native HTTP transport. Redirects re-enter the same egress policy.
use super::*;
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn execute(
    driver: &Driver,
    id: u64,
    mut request: Request,
    cancel: &AtomicBool,
) -> Result<Response, String> {
    use std::io::Read;
    let start = Instant::now();
    let mut url = address(&request.url)?;
    for hop in 0..=8 {
        if cancel.load(Ordering::Acquire) {
            return Err("Request cancelled".into());
        }
        driver.allowed(&url)?;
        let remaining = Duration::from_secs(25)
            .checked_sub(start.elapsed())
            .ok_or("Request timed out")?;
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(remaining))
            .max_redirects(0)
            .http_status_as_error(false)
            .build()
            .new_agent();
        let mut builder = ureq::http::Request::builder()
            .method(request.method.as_str())
            .uri(url.as_str());
        for (key, value) in &request.headers {
            builder = builder.header(key, value);
        }
        let outgoing = builder
            .body(request.body.as_slice())
            .map_err(|e| e.to_string())?;
        driver.transferred(id, request.body.len() as u64, 0);
        let mut incoming = agent.run(outgoing).map_err(|e| e.to_string())?;
        let status = incoming.status().as_u16();
        driver.edit(id, |r| r.code = Some(status));
        if matches!(status, 301 | 302 | 303 | 307 | 308)
            && let Some(location) = incoming.headers().get("location")
        {
            if hop == 8 {
                return Err("Too many redirects".into());
            }
            let next = url
                .join(location.to_str().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            address(next.as_str())?;
            driver.edit(id, |r| r.hops.push(redacted(&next)));
            driver.allowed(&next)?;
            if next.origin() != url.origin() {
                request.headers.retain(|key, _| {
                    !matches!(
                        key.to_ascii_lowercase().as_str(),
                        "authorization" | "cookie"
                    )
                });
            }
            if (status == 303 && request.method != "HEAD")
                || (matches!(status, 301 | 302) && request.method == "POST")
            {
                request.method = "GET".into();
                request.body.clear();
                request.headers.retain(|k, _| {
                    !matches!(
                        k.to_ascii_lowercase().as_str(),
                        "content-type" | "content-encoding"
                    )
                });
            }
            url = next;
            continue;
        }
        let headers = incoming
            .headers()
            .iter()
            .filter_map(|(k, v)| v.to_str().ok().map(|v| (k.to_string(), v.to_owned())))
            .collect();
        let mut reader = incoming.body_mut().as_reader();
        let mut body = Vec::new();
        let mut chunk = [0; 16384];
        loop {
            if cancel.load(Ordering::Acquire) {
                return Err("Request cancelled".into());
            }
            driver.allowed(&url)?;
            let count = reader.read(&mut chunk).map_err(|e| e.to_string())?;
            driver.transferred(id, 0, count as u64);
            if cancel.load(Ordering::Acquire) {
                return Err("Request cancelled".into());
            }
            if count == 0 {
                break;
            }
            if body.len() + count > request.limit {
                return Err("Response exceeds byte limit".into());
            }
            body.extend_from_slice(&chunk[..count]);
        }
        return Ok(Response {
            url: url.into(),
            status,
            headers,
            body,
        });
    }
    Err("Too many redirects".into())
}
#[cfg(target_arch = "wasm32")]
#[path = "web_transport.rs"]
mod web;
#[cfg(target_arch = "wasm32")]
pub(super) use web::execute;
