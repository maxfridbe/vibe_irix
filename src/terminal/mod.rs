//! Winterm command runner. BusyBox is a WASM guest; this adapter never spawns a host shell.
mod syntax;
use crate::system::{FileSystem, VirtualSystem, mount, normalize};
use irix_kernel::FsError;
use std::sync::{Arc, Mutex, mpsc};
type Pending = Arc<Mutex<mpsc::Receiver<Result<Completed, String>>>>;
#[derive(Clone, Default)]
pub struct Session {
    pending: Option<Pending>,
}
struct Completed {
    output: String,
    cwd: String,
    changes: Vec<(String, Option<String>)>,
}
struct Files {
    system: VirtualSystem,
    changes: Vec<(String, Option<String>)>,
}
impl irix_kernel::FileSystem for Files {
    fn read(&self, p: &str) -> Result<Vec<u8>, FsError> {
        self.system.read_bytes(p).map_err(|_| {
            if self.system.list(p).is_ok() {
                FsError::IsDirectory
            } else {
                FsError::NotFound
            }
        })
    }
    fn list(&self, p: &str) -> Result<Vec<(String, bool)>, FsError> {
        self.system.list(p).map_err(|_| FsError::NotDirectory)
    }
    fn write(&mut self, p: &str, b: &[u8]) -> Result<(), FsError> {
        if self.system.is_read_only(p) {
            return Err(FsError::ReadOnly);
        }
        let text = std::str::from_utf8(b).map_err(|_| FsError::Unsupported)?;
        self.system.write(p, text).map_err(|_| FsError::Io)?;
        if mount::local_path(p).is_none() {
            self.changes.push((p.into(), Some(text.into())));
        }
        Ok(())
    }
    fn mkdir(&mut self, p: &str) -> Result<(), FsError> {
        if self.system.is_read_only(p) {
            return Err(FsError::ReadOnly);
        }
        self.system.mkdir(p).map_err(|_| FsError::Io)?;
        if mount::local_path(p).is_none() {
            self.changes.push((p.into(), None));
        }
        Ok(())
    }
}
pub fn irixfetch() -> String {
    format!(
        "    /\\  /\\     guest@indigo\n   /  \\/  \\    Vibe IRIX {}\n   \\  /\\  /    Indigo Magic-inspired desktop\n    \\/  \\/     Rust virtual system / BusyBox WASM\n                 Host: {} · {}\n                 Storage: {}\nType help for commands and experiment limits.",
        crate::branding::VERSION.trim(),
        std::env::consts::OS,
        std::env::consts::ARCH,
        mount::writable_directory()
    )
}
impl Session {
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn start(&mut self, line: String, files: VirtualSystem, cwd: String) -> Result<(), String> {
        if self.busy() {
            return Err("A command is still running".into());
        }
        let (sender, receiver) = mpsc::channel();
        crate::platform::tasks::spawn("winterm-busybox", async move {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                execute(files, cwd, &line)
            }))
            .unwrap_or_else(|_| Err("BusyBox worker failed".into()));
            let _ = sender.send(result);
        })
        .map_err(|e| e.to_string())?;
        self.pending = Some(Arc::new(Mutex::new(receiver)));
        Ok(())
    }
    pub fn poll(&mut self, system: &mut VirtualSystem, cwd: &mut String) -> Option<String> {
        let result = self.pending.as_ref()?.lock().ok()?.try_recv();
        let result = match result {
            Ok(value) => value,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(_) => Err("BusyBox worker disconnected".into()),
        };
        self.pending = None;
        Some(match result {
            Ok(result) => {
                *cwd = result.cwd;
                for (path, value) in result.changes {
                    system.nodes.insert(path, value);
                }
                result.output
            }
            Err(error) => error,
        })
    }
}
fn execute(system: VirtualSystem, mut cwd: String, line: &str) -> Result<Completed, String> {
    let pipeline = syntax::parse(line)?;
    let mut files = Files {
        system,
        changes: vec![],
    };
    let mut output = String::new();
    let mut errors = String::new();
    for mut command in pipeline.commands {
        let name = command.first().cloned().ok_or("Empty command")?;
        match name.as_str(){
            "cd"=>{if command.len()>2{return Err("cd accepts one directory".into());}let path=normalize(&cwd,command.get(1).map(String::as_str).unwrap_or("/usr/people/guest"));files.system.list(&path)?;cwd=path;output.clear();}
            "pwd"=>output=format!("{cwd}\n"),
            "irixfetch"=>output=irixfetch(),
            "help"=>output="BusyBox WASM through Rust virtual system services\nBuiltins: cd, pwd, clear, irixfetch, help\nTry: ls /usr/people/guest/demos | head -n 5\nText pipelines, quotes, > and >> are supported.\nFiles: cat, ls, cp, mkdir, wc, head, tail, sort, grep.\nNo ash shell, job control, interactive TTY apps, sockets or host execution.\nOther BusyBox applets may need absolute paths or unsupported syscalls.\nBinary writes are not supported by this text filesystem adapter.\n".into(),
            _=>{
                syntax::absolute_operands(&mut command,&cwd);
                let result=irix_kernel::run(files,&command,output.as_bytes(),"/")?;
                output=result.stdout;errors.push_str(&result.stderr);files=result.files;
                if result.exit_code!=0 {errors.push_str(&format!("[exit {}]\n",result.exit_code));break;}
            }
        }
    }
    if let Some((path, append)) = pipeline.redirect {
        let path = normalize(&cwd, &path);
        let mut text = if append {
            files.system.read(&path).unwrap_or_default()
        } else {
            String::new()
        };
        text.push_str(&output);
        if text.len() > irix_kernel::TRANSFER_LIMIT {
            return Err("Redirect exceeds 1 MiB".into());
        }
        irix_kernel::FileSystem::write(&mut files, &path, text.as_bytes())
            .map_err(|e| format!("Cannot write {path}: {e:?}"))?;
        output.clear();
    }
    output.push_str(&errors);
    Ok(Completed {
        output,
        cwd,
        changes: files.changes,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pipelines_quotes_and_virtual_writes() {
        let files = VirtualSystem::writable();
        let done = execute(
            files,
            "/tmp".into(),
            "printf 'alpha\\nbeta\\n' | grep beta > result.txt",
        )
        .unwrap();
        assert_eq!(
            done.changes.last(),
            Some(&("/tmp/result.txt".into(), Some("beta\n".into())))
        );
        assert!(
            execute(
                VirtualSystem::default(),
                "/".into(),
                "echo blocked > /etc/test"
            )
            .is_err()
        );
        let done = execute(
            VirtualSystem::default(),
            "/usr/people/guest/demos".into(),
            "cat Hello.ts | head -n 1",
        )
        .unwrap();
        assert!(done.output.contains("runtime"), "{}", done.output);
    }
}
