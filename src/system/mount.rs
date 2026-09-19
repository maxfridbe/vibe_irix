//! Host providers live under /mnt/<platform>; the built-in root remains virtual.
pub const ANDROID: &str = "/mnt/android";
pub fn android_path(path: &str) -> Option<String> {
    let path = super::normalize("/", path);
    if path == ANDROID {
        Some("/".into())
    } else {
        path.strip_prefix(&format!("{ANDROID}/"))
            .map(|tail| format!("/{tail}"))
    }
}
pub fn virtual_path(path: &str) -> String {
    format!("{ROOT}{}", if path == "/" { "" } else { path })
}
#[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub const NAME: &str = "web";
#[cfg(all(not(target_arch = "wasm32"), target_os = "linux"))]
pub const NAME: &str = "linux";
#[cfg(target_os = "android")]
pub const NAME: &str = "android";
#[cfg(target_os = "macos")]
pub const NAME: &str = "macos";
#[cfg(target_os = "windows")]
pub const NAME: &str = "windows";
pub const ROOT: &str = if cfg!(target_arch = "wasm32") {
    "/mnt/web"
} else if cfg!(target_os = "android") {
    ANDROID
} else if cfg!(target_os = "macos") {
    "/mnt/macos"
} else if cfg!(target_os = "windows") {
    "/mnt/windows"
} else {
    "/mnt/linux"
};
pub fn local_path(path: &str) -> Option<String> {
    let path = super::normalize("/", path);
    if path == ROOT {
        Some("/".into())
    } else {
        path.strip_prefix(&format!("{ROOT}/"))
            .map(|tail| format!("/{tail}"))
    }
}
pub fn available() -> bool {
    #[cfg(target_os = "android")]
    {
        crate::platform::android::mounted()
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::platform::web::storage().is_ok()
    }
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    {
        native::config().is_ok()
    }
}
pub fn is_read_only(path: &str) -> bool {
    let Some(local) = local_path(path) else {
        return true;
    };
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    {
        native::config().map_or(true, |c| c.is_read_only(&local))
    }
    #[cfg(any(target_os = "android", target_arch = "wasm32"))]
    {
        let _ = local;
        !available()
    }
}
pub fn writable_directory() -> String {
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    if let Ok(config) = native::config()
        && let Some(mount) = config.mounts.iter().find(|m| !m.read_only)
    {
        return format!("{ROOT}/{}", mount.name);
    }
    ROOT.into()
}
pub fn request(op: &str, path: &str, text: Option<&str>) -> Result<serde_json::Value, String> {
    let local = local_path(path).ok_or("Path is outside the platform mount")?;
    #[cfg(target_os = "android")]
    {
        crate::platform::android::request(serde_json::json!({"op":op,"path":local,"text":text}))
    }
    #[cfg(target_arch = "wasm32")]
    {
        web::request(op, &local, text)
    }
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    {
        native::config()?.request(op, &local, text)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routing_is_confined_to_the_mount_boundary() {
        assert_eq!(android_path("/mnt/android"), Some("/".into()));
        assert_eq!(
            android_path("/mnt/android/demos/a.ts"),
            Some("/demos/a.ts".into())
        );
        assert_eq!(android_path("/mnt/android/../private"), None);
        assert_eq!(android_path("/mnt/android-other/a"), None);
        assert_eq!(android_path("/usr/people/guest/a.ts"), None);
        assert_eq!(virtual_path("/demos/a.ts"), format!("{ROOT}/demos/a.ts"));
    }
}
