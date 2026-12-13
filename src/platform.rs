//! Host persistence adapter. Application tools only see VirtualSystem.
//! Browser/mobile persistence can implement SessionStore without changing shell tools.
#[cfg(target_os = "android")]
pub mod android;
pub(crate) mod audio;
pub mod clock;
#[cfg(target_os = "android")]
pub mod gles2_runner;
#[cfg(any(target_os = "android", test))]
pub(crate) mod keyboard;
pub mod sound;
pub mod tasks;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub trait SessionStore: Send + Sync {
    fn save(&self, data: &str) -> Result<(), String>;
    fn load(&self) -> Result<String, String>;
}
pub struct LocalSessionStore;
impl SessionStore for LocalSessionStore {
    fn save(&self, data: &str) -> Result<(), String> {
        let path = format!(
            "{}/.vibe-irix-session.json",
            crate::system::mount::writable_directory()
        );
        crate::system::mount::request("write", &path, Some(data)).map(|_| ())
    }
    fn load(&self) -> Result<String, String> {
        let path = format!(
            "{}/.vibe-irix-session.json",
            crate::system::mount::writable_directory()
        );
        let value = crate::system::mount::request("read", &path, None)?;
        value
            .as_str()
            .map(str::to_owned)
            .ok_or("Invalid session data".into())
    }
}

/// Host-selected storage adapter. Replacing it does not change desktop UI code.
pub struct SessionBackend(Box<dyn SessionStore>);
impl Default for SessionBackend {
    fn default() -> Self {
        Self::new(LocalSessionStore)
    }
}
impl SessionBackend {
    pub fn new(store: impl SessionStore + 'static) -> Self {
        Self(Box::new(store))
    }
}
impl SessionStore for SessionBackend {
    fn save(&self, data: &str) -> Result<(), String> {
        self.0.save(data)
    }
    fn load(&self) -> Result<String, String> {
        self.0.load()
    }
}
