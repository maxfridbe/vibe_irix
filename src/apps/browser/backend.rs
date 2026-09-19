//! Network and HTML conversion run outside the desktop UI thread.
use super::document::Document;
use url::Url;

pub fn address(input: &str, base: Option<&str>) -> Result<String, String> {
    let input = input.trim();
    if input == "about:home" {
        return Ok(input.into());
    }
    let url = if let Some(base) = base {
        Url::parse(base).and_then(|base| base.join(input))
    } else {
        Url::parse(input).or_else(|_| Url::parse(&format!("https://{input}")))
    }
    .map_err(|e| e.to_string())?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err("Only HTTP and HTTPS pages are supported.".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Enter an address without embedded credentials.".into());
    }
    Ok(url.into())
}

#[cfg(test)]
pub fn convert(url: String, html: &str) -> Result<Document, String> {
    let styles = retro_page::stylesheets(html)
        .into_iter()
        .filter_map(|source| match source {
            retro_page::StyleSource::Inline(css) => Some(css),
            _ => None,
        })
        .collect::<Vec<_>>();
    convert_styled(url, html, &styles)
}
fn convert_styled(url: String, html: &str, styles: &[String]) -> Result<Document, String> {
    let page = retro_page::convert(html, styles);
    let mut markdown = htmd::HtmlToMarkdown::builder()
        .scripting_enabled(false)
        .add_handler(vec!["table"], super::html_tables::convert)
        .skip_tags(vec![
            "script", "style", "head", "iframe", "object", "embed", "svg", "form",
        ])
        .build()
        .convert(&page.html)
        .map_err(|e| e.to_string())?;
    if markdown.trim().is_empty() {
        markdown = "# No readable page content\n\nThe server returned HTML, but it contains no text or images this reader can display. It may require JavaScript, a login, or an interactive challenge. Navigator does not execute page scripts.\n\nTry another page or a site's public text/RSS view if available.".into();
    } else if html.contains("<script") && markdown.chars().count() < 80 && !markdown.contains("![")
    {
        markdown.push_str("\n\n**Limited static content:** the server returned very little readable content. Additional content may require JavaScript or a login, which this reader cannot perform.");
    }
    let mut document = Document::new(url, markdown);
    document.appearance = page.appearance;
    Ok(document)
}

#[cfg(test)]
pub fn fetch(url: &str) -> Result<Document, String> {
    bevy::tasks::block_on(fetch_cancelled(
        url,
        &std::sync::atomic::AtomicBool::new(false),
    ))
}
pub async fn fetch_cancelled(
    url: &str,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Document, String> {
    let request = crate::network::Request {
        url: url.into(),
        limit: 2 * 1024 * 1024,
        headers: std::collections::BTreeMap::from([
            ("User-Agent".into(), "VibeIRIX-Navigator/1.0".into()),
            (
                "Accept".into(),
                "text/html, text/markdown, text/plain;q=0.8".into(),
            ),
        ]),
        ..Default::default()
    };
    let response = crate::network::driver()
        .request(request, "Markdown Navigator / page")
        .wait_async(cancel)
        .await?;
    if !(200..300).contains(&response.status) {
        return Err(format!("HTTP {}", response.status));
    }
    let kind = response
        .headers
        .get("content-type")
        .map(String::as_str)
        .unwrap_or("text/html")
        .split(';')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let body = response.text();
    match kind.as_str() {
        "text/html" | "application/xhtml+xml" => {
            let mut sources = Vec::new();
            let mut count = 0;
            for source in retro_page::stylesheets(&body) {
                match source {
                    retro_page::StyleSource::Inline(css) => sources.push((Some(css), None)),
                    retro_page::StyleSource::External(href) if count < 8 => {
                        let Ok(url) = address(&href, Some(&response.url)) else {
                            continue;
                        };
                        count += 1;
                        let task = crate::network::driver().request(
                            crate::network::Request {
                                url,
                                limit: 128 * 1024,
                                headers: std::collections::BTreeMap::from([(
                                    "Accept".into(),
                                    "text/css".into(),
                                )]),
                                ..Default::default()
                            },
                            "Markdown Navigator / stylesheet",
                        );
                        sources.push((None, Some(task)));
                    }
                    _ => {}
                }
            }
            let mut styles = Vec::new();
            let mut bytes = 0;
            for (inline, task) in sources {
                let css = if let Some(task) = task {
                    match task.wait_async(cancel).await {
                        Ok(response) if (200..300).contains(&response.status) => {
                            Some(response.text())
                        }
                        _ => None,
                    }
                } else {
                    inline
                };
                if cancel.load(std::sync::atomic::Ordering::Acquire) {
                    return Err("Request cancelled".into());
                }
                if let Some(css) = css
                    && bytes + css.len() <= 512 * 1024
                {
                    bytes += css.len();
                    styles.push(css);
                }
            }
            convert_styled(response.url, &body, &styles)
        }
        "text/markdown" => Ok(Document::new(response.url, body)),
        "text/plain" => Ok(Document::new(response.url, format!("````\n{body}\n````"))),
        _ => Err(format!(
            "Cannot display {kind}; Navigator reads text pages."
        )),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    #[test]
    fn fetch_follows_redirects_and_converts_response() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for response in [
                "HTTP/1.1 302 Found\r\nLocation: /docs/page\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                { let html = "<h1>Network page</h1><p><a href='next'>Continue</a></p><script>for(;;){}</script>";
                  format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len()) }
            ] {
                let (mut stream, _) = listener.accept().unwrap();
                stream.set_read_timeout(Some(std::time::Duration::from_secs(3))).unwrap();
                let mut buffer = [0; 4096];
                assert!(stream.read(&mut buffer).unwrap() > 0);
                stream.write_all(response.as_bytes()).unwrap();
            }
        });
        let page = fetch(&base).unwrap();
        server.join().unwrap();
        assert_eq!(page.url, format!("{base}/docs/page"));
        assert!(page.markdown.contains("# Network page"));
        assert!(!page.markdown.contains("for(;;)"));
        assert_eq!(
            address("next", Some(&page.url)).unwrap(),
            format!("{base}/docs/next")
        );
    }
}
