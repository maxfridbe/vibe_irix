//! Browser event-loop and origin-local persistence adapters.
use wasm_bindgen::JsValue;
pub fn error(value: JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}
pub fn storage() -> Result<web_sys::Storage, String> {
    web_sys::window()
        .ok_or("Browser window unavailable")?
        .local_storage()
        .map_err(error)?
        .ok_or("Browser storage is disabled".into())
}
pub async fn pause(milliseconds: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window
                .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, milliseconds);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

// Browser APIs are async; the synchronous VFS sees the directory's hydrated cache.
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function directoryRequest(op, path, text) {
    return globalThis.vibeIrixDirectory?.request(op, path, text) ?? undefined;
}
export function directoryGeneration() { return globalThis.vibeIrixDirectory?.generation ?? 0; }
export function takeDirectoryOpen() {
    const mount = globalThis.vibeIrixDirectory;
    if (!mount?.openRequested) return false;
    mount.openRequested = false;
    return true;
}
export function directoryPrompt() { globalThis.vibeIrixDirectory?.prompt(); }
")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = directoryRequest)]
    pub fn directory_request(op: &str, path: &str, text: Option<&str>) -> Option<String>;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = directoryGeneration)]
    pub fn directory_generation() -> u32;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = takeDirectoryOpen)]
    pub fn take_directory_open() -> bool;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = directoryPrompt)]
    pub fn directory_prompt();
}
