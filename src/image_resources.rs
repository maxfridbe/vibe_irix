//! Bounded, asynchronous page images. No network/decode work runs in the UI pass.
use bevy_egui::egui::*;
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    time::Duration,
};
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
const MAX_BYTES: u64 = 8 * 1024 * 1024;
const CACHE_BYTES: usize = 16 * 1024 * 1024;

enum Entry {
    Loading(mpsc::Receiver<Result<ColorImage, String>>),
    Ready(TextureHandle),
    Failed(String),
}
#[derive(Default)]
pub(crate) struct Images {
    revision: Option<u64>,
    entries: HashMap<String, Entry>,
    bytes: usize,
    cancel: Arc<AtomicBool>,
    stopped: bool,
    files: Option<crate::system::VirtualSystem>,
    owner: String,
    height_limit: Option<f32>,
}
impl Images {
    pub fn with_files(files: crate::system::VirtualSystem, owner: String) -> Self {
        let mut images = Self::default();
        images.files = Some(files);
        images.owner = owner;
        images
    }
    pub fn set_height_limit(&mut self, height: f32) {
        self.height_limit = Some(height.max(1.));
    }
    pub fn reset(&mut self, revision: u64) {
        if self.revision != Some(revision) {
            self.cancel.store(true, Ordering::Release);
            self.cancel = Arc::new(AtomicBool::new(false));
            self.stopped = false;
            self.entries.clear();
            self.bytes = 0;
            self.revision = Some(revision);
        }
    }
    pub fn is_loading(&self) -> bool {
        self.entries
            .values()
            .any(|e| matches!(e, Entry::Loading(_)))
    }
    pub fn stop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        self.stopped = true;
        for entry in self.entries.values_mut() {
            if matches!(entry, Entry::Loading(_)) {
                *entry = Entry::Failed("Image loading stopped".into());
            }
        }
    }
    pub fn show(
        &mut self,
        ui: &mut Ui,
        base: &str,
        source: &str,
        alt: &str,
        zoom: f32,
        linked: bool,
    ) -> Response {
        let url = if source.starts_with("data:image/")
            || (self.files.is_some() && source.starts_with('/'))
        {
            Ok(source.to_owned())
        } else {
            url::Url::parse(base)
                .and_then(|base| base.join(source))
                .map_err(|e| e.to_string())
                .and_then(|url| crate::network::address(url.as_str()).map(|url| url.into()))
        };
        let url = match url {
            Ok(url) => url,
            Err(error) => return placeholder(ui, alt, &error, linked),
        };
        if !self.stopped
            && !self.entries.contains_key(&url)
            && self.entries.len() < 32
            && self.bytes < CACHE_BYTES
            && ACTIVE
                .fetch_update(Ordering::AcqRel, Ordering::Relaxed, |n| {
                    (n < 4).then_some(n + 1)
                })
                .is_ok()
        {
            let (sender, receiver) = mpsc::channel();
            let target = url.clone();
            let files = self.files.clone();
            let owner = self.owner.clone();
            let cancel = self.cancel.clone();
            let context = ui.ctx().clone();
            match crate::platform::tasks::spawn("navigator-image", async move {
                struct Slot;
                impl Drop for Slot {
                    fn drop(&mut self) {
                        ACTIVE.fetch_sub(1, Ordering::AcqRel);
                    }
                }
                let _slot = Slot;
                let result = if target.starts_with('/') {
                    use crate::system::FileSystem;
                    files
                        .as_ref()
                        .ok_or("Virtual filesystem unavailable".to_string())
                        .and_then(|files| files.read_bytes(&target))
                        .and_then(|bytes| decode(&bytes))
                } else {
                    load_for(&target, &cancel, &owner).await
                };
                if !cancel.load(Ordering::Acquire) {
                    let _ = sender.send(result);
                }
                context.request_repaint();
            }) {
                Ok(_) => {
                    self.entries.insert(url.clone(), Entry::Loading(receiver));
                }
                Err(error) => {
                    ACTIVE.fetch_sub(1, Ordering::AcqRel);
                    self.entries
                        .insert(url.clone(), Entry::Failed(error.to_string()));
                }
            }
        }
        let result = match self.entries.get(&url) {
            Some(Entry::Loading(receiver)) => match receiver.try_recv() {
                Ok(result) => Some(result),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err("Image worker stopped".into())),
                Err(mpsc::TryRecvError::Empty) => None,
            },
            _ => None,
        };
        if let Some(result) = result {
            let entry = match result {
                Ok(image) if self.bytes + image.pixels.len() * 4 <= CACHE_BYTES => {
                    self.bytes += image.pixels.len() * 4;
                    Entry::Ready(ui.ctx().load_texture(
                        "Navigator image",
                        image,
                        TextureOptions::LINEAR,
                    ))
                }
                Ok(_) => Entry::Failed("Page image memory limit reached".into()),
                Err(error) => Entry::Failed(error),
            };
            self.entries.insert(url.clone(), entry);
        }
        match self.entries.get(&url) {
            Some(Entry::Ready(texture)) => {
                let mut size = fit(texture.size_vec2(), ui.available_width(), zoom);
                if let Some(height) = self.height_limit {
                    size *= (height / size.y.max(1.)).min(1.);
                }
                ui.add(Image::new((texture.id(), size)).sense(if linked {
                    Sense::click()
                } else {
                    Sense::hover()
                }))
                .on_hover_text(alt)
            }
            Some(Entry::Failed(error)) => placeholder(ui, alt, error, linked),
            None if self.stopped => placeholder(ui, alt, "Image loading stopped", linked),
            None if self.entries.len() >= 32 || self.bytes >= CACHE_BYTES => {
                placeholder(ui, alt, "Page image limit reached", linked)
            }
            _ => {
                ui.ctx().request_repaint_after(Duration::from_millis(100));
                placeholder(ui, alt, "Loading image…", linked)
            }
        }
    }
}
fn placeholder(ui: &mut Ui, alt: &str, message: &str, linked: bool) -> Response {
    let label = if alt.is_empty() { "Image" } else { alt };
    ui.add(
        Label::new(RichText::new(format!("[{label}] {message}")).color(Color32::from_gray(90)))
            .wrap()
            .sense(if linked {
                Sense::click()
            } else {
                Sense::hover()
            }),
    )
}
fn fit(size: Vec2, width: f32, zoom: f32) -> Vec2 {
    let desired = size * zoom;
    desired * (width.max(1.) / desired.x.max(1.)).min(1.)
}
async fn load_for(url: &str, cancel: &AtomicBool, owner: &str) -> Result<ColorImage, String> {
    check_cancel(cancel)?;
    let bytes = if url.starts_with("data:image/") {
        use base64::Engine;
        if url.len() > 12 * 1024 * 1024 {
            return Err("Image exceeds size limit".into());
        }
        let (header, data) = url.split_once(',').ok_or("Invalid image data URL")?;
        if !header.ends_with(";base64") {
            return Err("Image data URL must use base64".into());
        }
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| e.to_string())?
    } else {
        fetch(url, cancel, owner).await?
    };
    check_cancel(cancel)?;
    decode(&bytes)
}
async fn fetch(url: &str, cancel: &AtomicBool, owner: &str) -> Result<Vec<u8>, String> {
    let request = crate::network::Request {
        url: url.into(),
        limit: MAX_BYTES as usize,
        ..Default::default()
    };
    let response = crate::network::driver()
        .request(
            request,
            if owner.is_empty() {
                "Markdown Navigator / image"
            } else {
                owner
            },
        )
        .wait_async(cancel)
        .await?;
    if !(200..300).contains(&response.status) {
        return Err(format!("Image HTTP {}", response.status));
    }
    Ok(response.body)
}
impl Drop for Images {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
fn check_cancel(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) {
        Err("Image loading stopped".into())
    } else {
        Ok(())
    }
}
#[cfg(test)]
fn read_cancellable(
    mut reader: impl std::io::Read,
    cancel: &AtomicBool,
    limit: u64,
) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut chunk = [0; 16 * 1024];
    loop {
        check_cancel(cancel)?;
        let count = reader.read(&mut chunk).map_err(|e| e.to_string())?;
        check_cancel(cancel)?;
        if count == 0 {
            return Ok(bytes);
        }
        if bytes.len() as u64 + count as u64 > limit {
            return Err("Image exceeds size limit".into());
        }
        bytes.extend_from_slice(&chunk[..count]);
    }
}
pub(crate) fn decode(bytes: &[u8]) -> Result<ColorImage, String> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Image exceeds 8 MiB".into());
    }
    if std::str::from_utf8(bytes.get(..bytes.len().min(512)).unwrap_or(bytes))
        .is_ok_and(|s| s.contains("<svg"))
    {
        if bytes.len() > 2 * 1024 * 1024 {
            return Err("SVG exceeds 2 MiB".into());
        }
        let tree = crate::svg::parse(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)?;
        let scale = (1024. / tree.size().width().max(tree.size().height())).min(1.);
        let pixmap = crate::svg::rasterize(&tree, scale)?;
        return Ok(ColorImage::from_rgba_premultiplied(
            [pixmap.width() as usize, pixmap.height() as usize],
            pixmap.data(),
        ));
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(32 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().map_err(|e| e.to_string())?;
    let decoded = if decoded.width() > 1024 || decoded.height() > 1024 {
        decoded.thumbnail(1024, 1024)
    } else {
        decoded
    };
    let image = decoded.into_rgba8();
    Ok(ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}
#[cfg(test)]
fn load(url: &str, cancel: &AtomicBool) -> Result<ColorImage, String> {
    bevy::tasks::block_on(load_for(url, cancel, "Test image"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn images_decode_and_fit_without_distortion() {
        let image = decode(include_bytes!("../assets/branding/logo.png")).unwrap();
        assert!(image.size[0] <= 1024);
        assert_eq!(fit(vec2(800., 400.), 300., 2.), vec2(300., 150.));
        assert_eq!(fit(vec2(100., 50.), 300., 2.), vec2(200., 100.));
        assert!(decode(b"not an image").is_err());
        let mut encoded = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgba8(4, 2)
            .write_to(&mut encoded, image::ImageFormat::Png)
            .unwrap();
        assert_eq!(
            decode(encoded.get_ref()).unwrap().size,
            [4, 2],
            "Small images must retain their natural size"
        );
        let svg = decode(include_bytes!("../assets/branding/logo.svg")).unwrap();
        assert!(svg.pixels.iter().any(|p| p.a() > 0));
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod network_tests {
    use super::*;
    #[test]
    fn image_worker_loads_http_and_data_images() {
        use base64::Engine;
        use std::io::{Read, Write};
        let png = include_bytes!("../assets/branding/logo.png");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/image.png", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut request = [0; 4096];
            assert!(socket.read(&mut request).unwrap() > 0);
            write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",png.len()).unwrap();
            socket.write_all(png).unwrap();
        });
        let remote = load(&url, &AtomicBool::new(false)).unwrap();
        server.join().unwrap();
        let data = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png)
        );
        assert_eq!(
            load(&data, &AtomicBool::new(false)).unwrap().size,
            remote.size
        );
    }
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;
    #[test]
    fn cancellation_interrupts_between_reads_and_prevents_decode() {
        struct CancelOnRead<'a>(&'a AtomicBool);
        impl std::io::Read for CancelOnRead<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
                buffer[0] = 42;
                self.0.store(true, Ordering::Release);
                Ok(1)
            }
        }
        let cancel = AtomicBool::new(false);
        assert!(
            read_cancellable(CancelOnRead(&cancel), &cancel, 1024)
                .unwrap_err()
                .contains("stopped")
        );
        assert!(
            load("data:image/png;base64,invalid", &cancel)
                .unwrap_err()
                .contains("stopped")
        );
    }
    #[test]
    fn stop_preserves_ready_cache_but_drops_pending_results_and_reset_resumes() {
        let mut images = Images::default();
        images.reset(1);
        let (_, rx) = mpsc::channel();
        images.entries.insert("pending".into(), Entry::Loading(rx));
        let token = images.cancel.clone();
        images.stop();
        assert!(token.load(Ordering::Acquire));
        assert!(!images.is_loading());
        images.reset(1);
        assert!(images.stopped);
        images.reset(2);
        assert!(!images.stopped);
        assert!(!images.cancel.load(Ordering::Acquire));
    }
}
