//! Minimal WASI process boundary. Guest programs only reach the supplied filesystem.
//! The embedded BusyBox program is independently licensed GPL-2.0; see vendor/busybox.
use std::{collections::BTreeMap, sync::OnceLock};
use wasmi::{
    Config, Engine, ExternType, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Val,
};
mod wasi;

pub const BUSYBOX: &[u8] = include_bytes!("../assets/busybox.wasm");
pub const TRANSFER_LIMIT: usize = 1024 * 1024;
#[derive(Clone, Copy, Debug)]
pub enum FsError {
    NotFound,
    Denied,
    ReadOnly,
    NotDirectory,
    IsDirectory,
    Exists,
    Unsupported,
    Io,
}
impl FsError {
    fn errno(self) -> i32 {
        match self {
            Self::NotFound => 44,
            Self::Denied => 2,
            Self::ReadOnly => 69,
            Self::NotDirectory => 54,
            Self::IsDirectory => 31,
            Self::Exists => 20,
            Self::Unsupported => 52,
            Self::Io => 29,
        }
    }
}
pub trait FileSystem: 'static {
    fn read(&self, path: &str) -> Result<Vec<u8>, FsError>;
    fn list(&self, path: &str) -> Result<Vec<(String, bool)>, FsError>;
    fn write(&mut self, path: &str, bytes: &[u8]) -> Result<(), FsError>;
    fn mkdir(&mut self, path: &str) -> Result<(), FsError>;
}
pub struct Output<F> {
    pub files: F,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
}
#[derive(Clone)]
struct Descriptor {
    path: String,
    cursor: usize,
    bytes: Option<Vec<u8>>,
    writable: bool,
    append: bool,
}
struct Process<F> {
    files: F,
    args: Vec<String>,
    env: Vec<String>,
    descriptors: BTreeMap<u32, Descriptor>,
    stdin: Vec<u8>,
    input_at: usize,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
    next_fd: u32,
    limits: StoreLimits,
}
static MODULE: OnceLock<Result<(Engine, Module), String>> = OnceLock::new();
fn module() -> Result<&'static (Engine, Module), String> {
    MODULE
        .get_or_init(|| {
            let mut config = Config::default();
            config.consume_fuel(true);
            let engine = Engine::new(&config);
            let module = Module::new(&engine, BUSYBOX).map_err(|e| e.to_string())?;
            Ok((engine, module))
        })
        .as_ref()
        .map_err(Clone::clone)
}
/// One bounded applet invocation; no host processes, sockets, threads or ambient files.
pub fn run<F: FileSystem>(
    files: F,
    args: &[String],
    stdin: &[u8],
    cwd: &str,
) -> Result<Output<F>, String> {
    if args.is_empty()
        || args.len() > 256
        || args.iter().map(String::len).sum::<usize>() > 65536
        || stdin.len() > TRANSFER_LIMIT
    {
        return Err("command exceeds process limits".into());
    }
    let (engine, module) = module()?;
    let directory = |path: String| Descriptor {
        path,
        cursor: 0,
        bytes: None,
        writable: false,
        append: false,
    };
    let process = Process {
        files,
        args: args.to_vec(),
        env: vec![
            "USER=guest".into(),
            "HOME=/usr/people/guest".into(),
            "TERM=dumb".into(),
            format!("PWD={cwd}"),
            "PATH=/bin:/usr/bin".into(),
        ],
        descriptors: BTreeMap::from([(3, directory(cwd.into())), (4, directory("/".into()))]),
        stdin: stdin.to_vec(),
        input_at: 0,
        stdout: vec![],
        stderr: vec![],
        next_fd: 5,
        limits: StoreLimitsBuilder::new()
            .memory_size(64 * 1024 * 1024)
            .memories(1)
            .tables(2)
            .table_elements(16384)
            .instances(1)
            .build(),
    };
    let mut store = Store::new(engine, process);
    store.limiter(|p| &mut p.limits);
    store.set_fuel(20_000_000).map_err(|e| e.to_string())?;
    let mut linker = Linker::new(engine);
    for import in module.imports() {
        if import.module() != "wasi_snapshot_preview1" {
            return Err(format!("unsupported ABI {}", import.module()));
        }
        let ExternType::Func(ty) = import.ty() else {
            return Err("non-function WASI import".into());
        };
        let name = import.name().to_owned();
        linker
            .func_new(
                import.module(),
                import.name(),
                ty.clone(),
                move |mut caller, params, results| {
                    let errno = wasi::call(&name, &mut caller, params)?;
                    if let Some(result) = results.first_mut() {
                        *result = Val::I32(errno);
                    }
                    Ok(())
                },
            )
            .map_err(|e| e.to_string())?;
    }
    let instance = linker
        .instantiate_and_start(&mut store, module)
        .map_err(|e| e.to_string())?;
    let start = instance
        .get_typed_func::<(), ()>(&store, "_start")
        .map_err(|e| e.to_string())?;
    let result = start.call(&mut store, ());
    let mut process = store.into_data();
    let exit_code = match result {
        Ok(()) => 0,
        Err(error) => match error.i32_exit_status() {
            Some(code) => code,
            None => {
                process
                    .stderr
                    .extend_from_slice(format!("\nBusyBox stopped: {error}\n").as_bytes());
                125
            }
        },
    };
    Ok(Output {
        files: process.files,
        stdout: String::from_utf8_lossy(&process.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&process.stderr).into_owned(),
        exit_code,
    })
}
/// Resolve inside the virtual root; the filesystem adapter enforces mount permissions.
pub fn resolve(base: &str, path: &str) -> String {
    let full = if path.starts_with('/') {
        path.to_owned()
    } else {
        format!("{base}/{path}")
    };
    let mut parts = Vec::new();
    for part in full.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    format!("/{}", parts.join("/"))
}
