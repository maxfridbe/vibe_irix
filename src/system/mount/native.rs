//! Explicit directory exports, configured in ~/.config/vibeirix.yml.
use base64::Engine;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub mounts: Vec<Mount>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mount {
    pub name: String,
    pub path: PathBuf,
    #[serde(default = "read_only")]
    pub read_only: bool,
}
fn read_only() -> bool {
    true
}
static CONFIG: OnceLock<Result<Config, String>> = OnceLock::new();
pub fn config() -> Result<&'static Config, String> {
    CONFIG.get_or_init(load).as_ref().map_err(Clone::clone)
}
fn load() -> Result<Config, String> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or("HOME is not set")?;
    let directory = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"));
    let file = directory.join("vibeirix.yml");
    if !file.exists() {
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"))
            .join("vibeirix/files");
        fs::create_dir_all(&data).map_err(|e| e.to_string())?;
        fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let yaml = format!(
            "# Host folders appear under /mnt/{}/<name>. Restart after editing.\nmounts:\n  - name: files\n    path: {}\n    read_only: false\n",
            super::NAME,
            serde_json::to_string(&data).map_err(|e| e.to_string())?
        );
        use std::io::Write;
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
        {
            Ok(mut out) => out.write_all(yaml.as_bytes()).map_err(|e| e.to_string())?,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Config::parse(
        &fs::read_to_string(&file).map_err(|e| e.to_string())?,
        &home,
    )
}
impl Config {
    fn parse(text: &str, home: &Path) -> Result<Self, String> {
        let mut config: Self =
            serde_yaml::from_str(text).map_err(|e| format!("vibeirix.yml: {e}"))?;
        let mut names = std::collections::HashSet::new();
        for mount in &mut config.mounts {
            if mount.name.is_empty()
                || !mount
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
                || !names.insert(mount.name.clone())
            {
                return Err("Mount names must be unique letters, digits, '-' or '_'".into());
            }
            if mount.path == Path::new("~") {
                mount.path = home.into();
            } else if let Ok(tail) = mount.path.strip_prefix("~/") {
                mount.path = home.join(tail);
            }
            if !mount.path.is_absolute() {
                return Err("Mount paths must be absolute or start with ~/".into());
            }
        }
        Ok(config)
    }
    fn resolve(&self, path: &str, writing: bool) -> Result<(&Mount, PathBuf), String> {
        let tail = path.trim_start_matches('/');
        let (name, rest) = tail.split_once('/').unwrap_or((tail, ""));
        let mount = self
            .mounts
            .iter()
            .find(|m| m.name == name)
            .ok_or("Unknown host mount")?;
        if writing && mount.read_only {
            return Err("Host mount is read-only".into());
        }
        let root = mount
            .path
            .canonicalize()
            .map_err(|e| format!("{}: {e}", mount.path.display()))?;
        if !root.is_dir() {
            return Err("Host mount is not a directory".into());
        }
        let target = root.join(rest);
        let resolved = if target.symlink_metadata().is_ok() {
            target.canonicalize().map_err(|e| e.to_string())?
        } else {
            target
                .parent()
                .ok_or("Invalid path")?
                .canonicalize()
                .map_err(|e| e.to_string())?
                .join(target.file_name().ok_or("Invalid filename")?)
        };
        if !resolved.starts_with(&root) {
            return Err("Path escapes host mount".into());
        }
        Ok((mount, resolved))
    }
    pub fn request(&self, op: &str, path: &str, text: Option<&str>) -> Result<Value, String> {
        if path == "/" {
            return match op {
                "list" => Ok(json!(
                    self.mounts
                        .iter()
                        .map(|m| (format!("/{}", m.name), true))
                        .collect::<Vec<_>>()
                )),
                "stat" => Ok(json!({"bytes":0,"modified":null})),
                _ => Err("Platform mount directory is read-only".into()),
            };
        }
        let (_, target) = self.resolve(path, matches!(op, "write" | "writeBytes" | "mkdir"))?;
        let result: Result<Value, std::io::Error> = (|| {
            Ok(match op {
                "list" => {
                    let mut entries = Vec::new();
                    for entry in fs::read_dir(&target)? {
                        let entry = entry?;
                        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                            continue;
                        };
                        let local = format!("{}/{name}", path.trim_end_matches('/'));
                        if let Ok((_, resolved)) = self.resolve(&local, false) {
                            entries.push((local, resolved.is_dir()));
                        }
                    }
                    entries.sort();
                    json!(entries)
                }
                "stat" => {
                    let m = fs::metadata(target)?;
                    json!({"bytes":m.len(),"modified":m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d|d.as_secs())})
                }
                "read" => json!(fs::read_to_string(target)?),
                "readBytes" => {
                    json!(base64::engine::general_purpose::STANDARD.encode(fs::read(target)?))
                }
                "writeBytes" => {
                    let data = base64::engine::general_purpose::STANDARD
                        .decode(text.unwrap_or_default())
                        .map_err(std::io::Error::other)?;
                    fs::write(target, data)?;
                    Value::Null
                }
                "write" => {
                    fs::write(target, text.unwrap_or_default())?;
                    Value::Null
                }
                "mkdir" => {
                    fs::create_dir(target)?;
                    Value::Null
                }
                _ => return Err(std::io::Error::other("Unsupported mount operation")),
            })
        })();
        result.map_err(|e| e.to_string())
    }
    pub fn is_read_only(&self, path: &str) -> bool {
        self.resolve(path, true).is_err()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configuration_rejects_ambiguous_mounts() {
        for yaml in [
            "mounts: [{name: ../escape, path: /tmp}]",
            "mounts: [{name: a, path: relative}]",
            "mounts: [{name: a, path: /tmp}, {name: a, path: /tmp}]",
        ] {
            assert!(Config::parse(yaml, Path::new("/home/test")).is_err());
        }
        let c = Config::parse(
            "mounts: [{name: docs, path: ~/Documents}]",
            Path::new("/home/test"),
        )
        .unwrap();
        assert_eq!(c.mounts[0].path, Path::new("/home/test/Documents"));
        assert!(c.mounts[0].read_only);
    }
    #[test]
    fn host_roundtrip_and_mount_boundary() {
        let root = std::env::temp_dir().join(format!("vibe-mount-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let mut c = Config {
            mounts: vec![Mount {
                name: "files".into(),
                path: root.clone(),
                read_only: false,
            }],
        };
        c.request("write", "/files/a.ts", Some("hello")).unwrap();
        c.request("writeBytes", "/files/test.wav", Some("AP+A"))
            .unwrap();
        assert_eq!(
            c.request("readBytes", "/files/test.wav", None).unwrap(),
            json!("AP+A")
        );
        assert_eq!(
            c.request("read", "/files/a.ts", None).unwrap(),
            json!("hello")
        );
        assert!(c.request("write", "/files/../escape", Some("no")).is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc", root.join("escape")).unwrap();
            assert!(c.request("read", "/files/escape/passwd", None).is_err());
        }
        c.mounts[0].read_only = true;
        assert!(
            c.request("writeBytes", "/files/test.wav", Some("AP+A"))
                .is_err()
        );
        assert!(c.request("write", "/files/a.ts", Some("no")).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
