//! Virtual machine boundary: no host filesystem or process execution in applications.
pub mod mount;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const LOGO_PATH: &str = "/usr/people/guest/Vibe-IRIX.svg";

#[derive(Clone, Copy, Default, Deserialize)]
pub struct Metadata {
    pub bytes: u64,
    pub modified: Option<u64>,
}
pub trait FileSystem {
    fn metadata(&self, path: &str) -> Result<Metadata, String> {
        self.read_bytes(path).map(|b| Metadata {
            bytes: b.len() as u64,
            modified: None,
        })
    }
    fn list(&self, path: &str) -> Result<Vec<(String, bool)>, String>;
    fn read(&self, path: &str) -> Result<String, String>;
    fn read_bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        self.read(path).map(String::into_bytes)
    }
    fn write(&mut self, path: &str, text: &str) -> Result<(), String>;
    fn mkdir(&mut self, path: &str) -> Result<(), String>;
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(from = "StoredSystem", into = "StoredSystem")]
pub struct VirtualSystem {
    pub nodes: BTreeMap<String, Option<String>>,
    read_only: bool,
    pub cwd: String,
    pub binary_files: BTreeMap<String, Vec<u8>>,
}
/// Sessions reference unchanged bundled binaries; edited and user binaries stay inline.
#[derive(Serialize, Deserialize)]
struct StoredSystem {
    nodes: BTreeMap<String, Option<String>>,
    cwd: String,
    #[serde(default)]
    binary_files: BTreeMap<String, Vec<u8>>,
    #[serde(default)]
    bundled_binaries: Vec<String>,
}
impl From<VirtualSystem> for StoredSystem {
    fn from(system: VirtualSystem) -> Self {
        let mut bundled_binaries = Vec::new();
        let mut binary_files = BTreeMap::new();
        for (path, bytes) in system.binary_files {
            if crate::demos::embedded_binary(&path) == Some(bytes.as_slice()) {
                bundled_binaries.push(path);
            } else {
                binary_files.insert(path, bytes);
            }
        }
        Self {
            nodes: system.nodes,
            cwd: system.cwd,
            binary_files,
            bundled_binaries,
        }
    }
}
impl From<StoredSystem> for VirtualSystem {
    fn from(mut stored: StoredSystem) -> Self {
        for path in stored.bundled_binaries {
            if let Some(bytes) = crate::demos::embedded_binary(&path) {
                stored
                    .binary_files
                    .entry(path)
                    .or_insert_with(|| bytes.to_vec());
            }
        }
        Self {
            nodes: stored.nodes,
            cwd: stored.cwd,
            binary_files: stored.binary_files,
            read_only: true,
        }
    }
}
impl Default for VirtualSystem {
    fn default() -> Self {
        let mut nodes = BTreeMap::new();
        for p in [
            "/",
            "/mnt",
            mount::ROOT,
            "/usr",
            "/usr/people",
            "/usr/people/guest",
            "/usr/people/guest/Documents",
            "/usr/people/guest/demos",
            "/usr/people/guest/Projects",
            "/usr/people/guest/Pictures",
            "/tmp",
            "/etc",
            "/etc/config",
            "/lost+found",
            "/tmp_mnt",
            "/usr/bsd",
            "/usr/etc",
            "/usr/local",
            "/usr/relnotes",
            "/usr/share/Insight",
            "/var/inst",
            "/var/mail",
            "/var/preserve",
            "/var/yp",
            "/bin",
            "/sbin",
            "/dev",
            "/hw",
            "/proc",
            "/stand",
            "/opt",
            "/lib",
            "/lib32",
            "/lib64",
            "/var",
            "/var/adm",
            "/var/tmp",
            "/var/spool",
            "/var/spool/cron",
            "/var/spool/lp",
            "/var/X11",
            "/usr/bin",
            "/usr/sbin",
            "/usr/lib",
            "/usr/lib32",
            "/usr/lib64",
            "/usr/include",
            "/usr/share",
            "/usr/share/catman",
            "/usr/demos",
            "/usr/gfx",
            "/usr/sbin/desktop",
            "/usr/lib/X11",
            "/usr/lib/desktop",
        ] {
            nodes.insert(p.into(), None);
        }
        nodes.insert(
            "/usr/people/guest/Documents/Fluent-demo.ts".into(),
            Some(include_str!("../assets/scripts/Fluent-demo.ts").into()),
        );
        nodes.insert(
            "/usr/people/guest/Documents/LLM-SCRIPTING.md".into(),
            Some(include_str!("../docs/LLM-SCRIPTING.md").into()),
        );
        nodes.insert(
            "/usr/people/guest/Documents/Window-demo.ts".into(),
            Some(include_str!("../assets/scripts/Window-demo.ts").into()),
        );
        nodes.insert(
            LOGO_PATH.into(),
            Some(include_str!("../assets/branding/logo.svg").into()),
        );
        nodes.insert("/usr/people/guest/Welcome.txt".into(), Some("Welcome to Indigo Magic\n\nA working virtual desktop inspired by SGI IRIX 6.5.\n\nDouble-click icons to open them. Drag the title bar to move a window.\nUse its lower-right corner to resize it. The little square minimizes;\nthe large square maximizes. The upper-left menu closes a window.\n\nDesktop Settings controls icon size and the entire interface scale.\nUse the Desk Overview to keep different projects on different desks.\n\nThe console and Jot share the same virtual filesystem. Try:\n  ls\n  cat Welcome.txt\n  ls /mnt\n\nBuilt-in files are read-only. Platform storage is mounted under /mnt.\nLinux folders: ~/.config/vibeirix.yml. Browser files: /mnt/web.\nOn Android choose a folder in Desktop Settings: /mnt/android.\n\nSave Session in Desktop Settings to preserve window layout.\nThis is a shell recreation, not an IRIX kernel or a UNIX emulator.\n".into()));
        nodes.insert(
            "/usr/people/guest/Documents/Notes.txt".into(),
            Some("Indigo Magic notes\n\nVector icons stay sharp at every size.\n".into()),
        );
        nodes.insert(
            "/etc/motd".into(),
            Some("IRIX 6.5 • Indigo Magic virtual workstation\n".into()),
        );
        let mut system = Self {
            nodes,
            read_only: true,
            cwd: "/usr/people/guest".into(),
            binary_files: BTreeMap::new(),
        };
        crate::demos::install(&mut system);
        system
    }
}
pub fn normalize(base: &str, path: &str) -> String {
    let joined = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("{base}/{path}")
    };
    let mut parts = Vec::new();
    for p in joined.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(p),
        }
    }
    format!("/{}", parts.join("/"))
}
fn parent(path: &str) -> &str {
    path.rsplit_once('/')
        .map(|(p, _)| if p.is_empty() { "/" } else { p })
        .unwrap_or("/")
}
impl FileSystem for VirtualSystem {
    fn metadata(&self, path: &str) -> Result<Metadata, String> {
        let path = normalize("/", path);
        if mount::local_path(&path).is_some() {
            return serde_json::from_value(mount::request("stat", &path, None)?)
                .map_err(|e| e.to_string());
        }
        let node = self.nodes.get(&path).ok_or("No such file")?;
        let bytes = self
            .binary_files
            .get(&path)
            .map_or_else(|| node.as_ref().map_or(0, String::len), Vec::len);
        Ok(Metadata {
            bytes: bytes as u64,
            modified: None,
        })
    }
    fn list(&self, path: &str) -> Result<Vec<(String, bool)>, String> {
        let path = normalize("/", path);
        if mount::local_path(&path).is_some() {
            let entries: Vec<(String, bool)> =
                serde_json::from_value(mount::request("list", &path, None)?)
                    .map_err(|e| e.to_string())?;
            return Ok(entries
                .into_iter()
                .map(|(path, dir)| (mount::virtual_path(&path), dir))
                .collect());
        }
        if self.nodes.get(&path) != Some(&None) {
            return Err(format!("Not a directory: {path}"));
        }
        Ok(self
            .nodes
            .iter()
            .filter(|(p, _)| p.as_str() != path && parent(p) == path)
            .map(|(p, v)| (p.clone(), v.is_none()))
            .collect())
    }
    fn read(&self, path: &str) -> Result<String, String> {
        let path = normalize("/", path);
        if self.binary_files.contains_key(&path) || path.ends_with(".wasm") {
            return Err(format!("Binary file: {path}"));
        }
        if mount::local_path(&path).is_some() {
            return mount::request("read", &path, None)?
                .as_str()
                .map(str::to_owned)
                .ok_or("Invalid file contents".into());
        }
        self.nodes
            .get(&path)
            .ok_or_else(|| format!("No such file: {path}"))?
            .clone()
            .ok_or_else(|| format!("Is a directory: {path}"))
    }
    fn read_bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        let path = normalize("/", path);
        if mount::local_path(&path).is_some() {
            use base64::Engine as _;
            let data = mount::request("readBytes", &path, None)?;
            return base64::engine::general_purpose::STANDARD
                .decode(data.as_str().ok_or("Invalid binary response")?)
                .map_err(|e| e.to_string());
        }
        if let Some(bytes) = self.binary_files.get(&path) {
            return Ok(bytes.clone());
        }
        self.nodes
            .get(&path)
            .ok_or_else(|| format!("No such file: {path}"))?
            .as_ref()
            .map(|s| s.as_bytes().to_vec())
            .ok_or_else(|| format!("Is a directory: {path}"))
    }
    fn write(&mut self, path: &str, text: &str) -> Result<(), String> {
        let path = normalize("/", path);
        if mount::local_path(&path).is_some() {
            mount::request("write", &path, Some(text))?;
            return Ok(());
        }
        self.check_write(&path)?;
        if self.nodes.get(parent(&path)) != Some(&None) {
            return Err("Parent directory does not exist".into());
        }
        if self.nodes.get(&path) == Some(&None) {
            return Err("Cannot overwrite a directory".into());
        }
        self.binary_files.remove(&path);
        self.nodes.insert(path, Some(text.into()));
        Ok(())
    }
    fn mkdir(&mut self, path: &str) -> Result<(), String> {
        let path = normalize("/", path);
        if mount::local_path(&path).is_some() {
            mount::request("mkdir", &path, None)?;
            return Ok(());
        }
        self.check_write(&path)?;
        if self.nodes.contains_key(&path) {
            return Err("Already exists".into());
        }
        if self.nodes.get(parent(&path)) != Some(&None) {
            return Err("Parent directory does not exist".into());
        }
        self.nodes.insert(path, None);
        Ok(())
    }
}

impl VirtualSystem {
    /// Explicitly writable isolated disk for test harnesses and alternate adapters.
    /// Deserializing a session always restores read-only virtual storage.
    pub fn writable() -> Self {
        Self {
            read_only: false,
            ..Self::default()
        }
    }
    pub fn is_read_only(&self, path: &str) -> bool {
        if mount::local_path(path).is_some() {
            mount::is_read_only(path)
        } else {
            self.read_only
        }
    }
    fn check_write(&self, path: &str) -> Result<(), String> {
        if self.is_read_only(path) {
            Err(format!(
                "Read-only filesystem: {path}. Save under {}.",
                mount::writable_directory()
            ))
        } else {
            Ok(())
        }
    }
    pub fn write_bytes(&mut self, path: &str, bytes: Vec<u8>) -> Result<(), String> {
        use base64::Engine;
        let path = normalize("/", path);
        if mount::local_path(&path).is_some() {
            mount::request(
                "writeBytes",
                &path,
                Some(&base64::engine::general_purpose::STANDARD.encode(bytes)),
            )?;
        } else {
            self.write(&path, "")?;
            self.binary_files.insert(path, bytes);
        }
        Ok(())
    }
    pub fn new_document(&self, name: &str) -> String {
        let directory = if self.read_only {
            &mount::writable_directory()
        } else {
            "/usr/people/guest/Documents"
        };
        format!("{directory}/{name}")
    }
    /// Small documented command language; deliberately never invokes a host shell.
    pub fn command(&mut self, line: &str) -> String {
        let args: Vec<_> = line.split_whitespace().collect();
        let arg = args.get(1).copied().unwrap_or("");
        let path = normalize(&self.cwd, arg);
        let result: Result<String,String> = match args.first().copied().unwrap_or("") {
            "" => Ok(String::new()),
            "help" => Ok("help  uname  hinv  whoami  pwd  ls [path]  cd [path]\ncat <file>  mkdir <dir>  touch <file>  echo <text> [> file]\nclear  date\nPaths are virtual. Quoting, pipes and host programs are not supported.".into()),
            "uname" => Ok("IRIX indigo 6.5 07201613 IP22 (virtual)".into()),
            "hinv" => Ok("Virtual Indigo workstation\n1 simulated MIPS R4400 processor\n128 Mbytes simulated main memory\nGraphics: resolution-independent vector desktop\nStorage: read-only virtual filesystem; platform storage under /mnt".into()),
            "whoami" => Ok("guest".into()), "pwd" => Ok(self.cwd.clone()),
            "ls" => self.list(&path).map(|v| v.iter().map(|(p,d)| format!("{}{}",p.rsplit('/').next().unwrap_or(p),if *d { "/" } else { "" })).collect::<Vec<_>>().join("   ")),
            "cd" => { let p=if arg.is_empty() { "/usr/people/guest".to_owned() } else { path }; self.list(&p).map(|_| { self.cwd=p; String::new() }) },
            "cat" => self.read(&path),
            "mkdir" if !arg.is_empty() => self.mkdir(&path).map(|_|String::new()),
            "touch" if !arg.is_empty() => if self.read_bytes(&path).is_ok() || self.list(&path).is_ok() { Ok(String::new()) } else { self.write(&path, "").map(|_| String::new()) },
            "echo" => { if let Some((_,tail))=line.split_once(' ') { if let Some((body,dest))=tail.split_once('>') { self.write(&normalize(&self.cwd,dest.trim()),body.trim()).map(|_|String::new()) } else { Ok(tail.into()) } } else { Ok(String::new()) } },
            "date" => Ok(crate::platform::clock::now().format("%a %Y-%m-%d %H:%M:%S UTC%:z").to_string()),
            other => Err(format!("{other}: unsupported command. Type help.")),
        };
        result.unwrap_or_else(|e| format!("Error: {e}"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_storage_is_read_only_including_normalized_paths() {
        let mut system = VirtualSystem::default();
        let original = system.read("/etc/motd").unwrap();
        assert!(system.write("/etc/motd", "changed").is_err());
        assert!(system.mkdir("/tmp/new").is_err());
        assert!(
            system
                .write("/mnt/android/../../etc/motd", "changed")
                .is_err()
        );
        assert_eq!(system.read("/etc/motd").unwrap(), original);
        assert!(
            system
                .read_bytes("/usr/people/guest/demos/sqlite.wasm")
                .unwrap()
                .starts_with(b"\0asm")
        );
        assert!(
            system
                .list("/mnt")
                .unwrap()
                .iter()
                .any(|entry| entry.0 == mount::ROOT)
        );
    }
    #[test]
    fn sessions_cannot_enable_virtual_writes() {
        let mut json = serde_json::to_value(VirtualSystem::writable()).unwrap();
        json["read_only"] = serde_json::json!(false);
        let mut restored: VirtualSystem = serde_json::from_value(json).unwrap();
        assert!(restored.write("/etc/motd", "changed").is_err());
    }
    #[test]
    fn binary_sidecars_survive_sessions_and_touch() {
        let mut system = VirtualSystem::writable();
        let path = "/usr/people/guest/demos/sqlite.wasm";
        let original = system.read_bytes(path).unwrap();
        assert!(original.starts_with(b"\0asm"));
        assert!(system.read(path).is_err());
        assert_eq!(system.command(&format!("touch {path}")), "");
        let restored: VirtualSystem =
            serde_json::from_str(&serde_json::to_string(&system).unwrap()).unwrap();
        assert_eq!(restored.read_bytes(path).unwrap(), original);
        system.write(path, "replacement").unwrap();
        assert_eq!(system.read_bytes(path).unwrap(), b"replacement");
    }
    #[test]
    fn paths_cannot_escape_root() {
        assert_eq!(normalize("/tmp", "../../../etc/./motd"), "/etc/motd");
    }
    #[test]
    fn shell_and_editor_share_files() {
        let mut s = VirtualSystem::writable();
        assert_eq!(s.command("mkdir test"), "");
        s.command("echo hello > test/a.txt");
        assert_eq!(s.read("/usr/people/guest/test/a.txt").unwrap(), "hello");
        s.write("/usr/people/guest/test/a.txt", "edited").unwrap();
        assert_eq!(s.command("cat test/a.txt"), "edited");
    }
    #[test]
    fn invalid_operations_preserve_tree() {
        let mut s = VirtualSystem::writable();
        assert!(s.write("/missing/file", "x").is_err());
        assert!(s.write("/etc", "x").is_err());
        assert!(s.mkdir("/etc").is_err());
        assert_eq!(s.cwd, "/usr/people/guest");
        s.command("cd /missing");
        assert_eq!(s.cwd, "/usr/people/guest");
    }
}
