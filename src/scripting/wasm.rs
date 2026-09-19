//! Per-script interpreted WebAssembly. No JIT, host files or arbitrary imports.
use boa_engine::{Context, JsData, JsNativeError, JsResult, JsValue, NativeFunction, js_string};
use boa_gc::{Finalize, Trace};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{cell::RefCell, collections::BTreeMap};
use wasmi::{
    Config, Engine, Extern, Instance, Linker, Module, Store, StoreLimits, StoreLimitsBuilder, Val,
    ValType,
};
const MEMORY_LIMIT: usize = 64 * 1024 * 1024;
const TRANSFER_LIMIT: usize = 1024 * 1024;
const FUEL: u64 = 20_000_000;
#[derive(Trace, Finalize, JsData)]
struct Host {
    // The interpreter owns only Rust/WASM data, never Boa GC values.
    #[unsafe_ignore_trace]
    runtime: RefCell<Runtime>,
}
struct Runtime {
    engine: Engine,
    next: u32,
    modules: BTreeMap<u32, Loaded>,
    files: crate::system::VirtualSystem,
    base: String,
    progress: Option<std::sync::mpsc::Sender<super::worker::Update>>,
}
struct Loaded {
    store: Store<StoreLimits>,
    instance: Instance,
}
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
enum Request {
    Load {
        source: Value,
    },
    Call {
        id: u32,
        name: String,
        args: Vec<Value>,
    },
    Read {
        id: u32,
        offset: usize,
        length: usize,
    },
    Write {
        id: u32,
        offset: usize,
        bytes: Vec<u8>,
    },
    ReadString {
        id: u32,
        offset: usize,
    },
    WriteString {
        id: u32,
        offset: usize,
        text: String,
    },
    Grow {
        id: u32,
        pages: u64,
    },
    Close {
        id: u32,
    },
}
pub fn install(
    context: &mut Context,
    files: crate::system::VirtualSystem,
    base: String,
    progress: Option<std::sync::mpsc::Sender<super::worker::Update>>,
) -> Result<(), String> {
    let mut config = Config::default();
    config.consume_fuel(true);
    context.insert_data(Host {
        runtime: RefCell::new(Runtime {
            engine: Engine::new(&config),
            next: 0,
            modules: BTreeMap::new(),
            files,
            base,
            progress,
        }),
    });
    context
        .register_global_builtin_callable(
            js_string!("__wasmRequest"),
            1,
            NativeFunction::from_fn_ptr(request),
        )
        .map_err(|e| e.to_string())
}
pub fn reset_budget(context: &Context) -> Result<(), String> {
    let host = context.get_data::<Host>().ok_or("WASM host unavailable")?;
    for loaded in host.runtime.borrow_mut().modules.values_mut() {
        loaded.store.set_fuel(FUEL).map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn request(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let error = |s: String| JsNativeError::error().with_message(s);
    let text = args
        .first()
        .ok_or_else(|| error("Missing WASM request".into()))?
        .to_string(context)?
        .to_std_string_escaped();
    if text.len() > 8 * TRANSFER_LIMIT {
        return Err(error("WASM request too large".into()).into());
    }
    let request = serde_json::from_str(&text).map_err(|e| error(e.to_string()))?;
    let host = context
        .get_data::<Host>()
        .ok_or_else(|| error("WASM host unavailable".into()))?;
    let result = host.runtime.borrow_mut().request(request).map_err(error)?;
    Ok(js_string!(result.to_string()).into())
}
impl Runtime {
    fn progress(&self, stage: &str) {
        if let Some(sender) = &self.progress {
            let _ = sender.send(super::worker::Update::Progress(stage.into()));
        }
    }
    fn request(&mut self, request: Request) -> Result<Value, String> {
        let id = match &request {
            Request::Load { .. } => return self.load(request),
            Request::Call { id, .. }
            | Request::Read { id, .. }
            | Request::Write { id, .. }
            | Request::ReadString { id, .. }
            | Request::WriteString { id, .. }
            | Request::Grow { id, .. }
            | Request::Close { id } => *id,
        };
        if matches!(request, Request::Close { .. }) {
            self.modules.remove(&id);
            return Ok(Value::Null);
        }
        let loaded = self
            .modules
            .get_mut(&id)
            .ok_or("WASM instance is closed or unknown")?;
        if let Request::Call { name, args, .. } = request {
            return loaded.call(&name, args);
        }
        let memory = loaded
            .instance
            .get_memory(&loaded.store, "memory")
            .ok_or("Module must export memory as 'memory'")?;
        let map_error = |e: wasmi::errors::MemoryError| e.to_string();
        match request {
            Request::Read { offset, length, .. } => {
                if length > TRANSFER_LIMIT {
                    return Err("Memory transfer exceeds 1 MiB".into());
                }
                let mut bytes = vec![0; length];
                memory
                    .read(&loaded.store, offset, &mut bytes)
                    .map_err(map_error)?;
                Ok(json!(bytes))
            }
            Request::Write { offset, bytes, .. } => {
                if bytes.len() > TRANSFER_LIMIT {
                    return Err("Memory transfer exceeds 1 MiB".into());
                }
                memory
                    .write(&mut loaded.store, offset, &bytes)
                    .map_err(map_error)?;
                Ok(Value::Null)
            }
            Request::ReadString { offset, .. } => {
                let data = memory
                    .data(&loaded.store)
                    .get(offset..)
                    .ok_or("Memory offset out of bounds")?;
                let end = data
                    .iter()
                    .take(TRANSFER_LIMIT)
                    .position(|b| *b == 0)
                    .ok_or("Unterminated or oversized UTF-8 string")?;
                Ok(json!(String::from_utf8_lossy(&data[..end])))
            }
            Request::WriteString { offset, text, .. } => {
                if text.len() >= TRANSFER_LIMIT {
                    return Err("String exceeds memory transfer limit".into());
                }
                let mut bytes = text.into_bytes();
                bytes.push(0);
                memory
                    .write(&mut loaded.store, offset, &bytes)
                    .map_err(map_error)?;
                Ok(json!(bytes.len()))
            }
            Request::Grow { pages, .. } => Ok(json!(
                memory.grow(&mut loaded.store, pages).map_err(map_error)?
            )),
            _ => unreachable!(),
        }
    }
    fn load(&mut self, request: Request) -> Result<Value, String> {
        if self.modules.len() >= 4 {
            return Err("At most 4 WASM instances per script".into());
        }
        let Request::Load { source } = request else {
            unreachable!()
        };
        self.progress(&format!(
            "Loading WASM: {}",
            source.as_str().unwrap_or("byte array")
        ));
        let bytes: Vec<u8> = if let Some(path) = source.as_str() {
            use crate::system::FileSystem;
            self.files
                .read_bytes(&crate::system::normalize(&self.base, path))?
        } else {
            serde_json::from_value(source)
                .map_err(|_| "WASM source must be a file path or a byte array")?
        };
        if bytes.len() > 4 * TRANSFER_LIMIT {
            return Err("WASM module exceeds 4 MiB".into());
        }
        self.progress("Compiling WebAssembly module");
        let module = Module::new(&self.engine, &bytes).map_err(|e| e.to_string())?;
        let imports: Vec<_> = module
            .imports()
            .map(|i| format!("{}::{}", i.module(), i.name()))
            .collect();
        if !imports.is_empty() {
            return Err(format!(
                "Unsupported WASM imports: {}. Use a standalone module.",
                imports.join(", ")
            ));
        }
        let limits = StoreLimitsBuilder::new()
            .memory_size(MEMORY_LIMIT)
            .memories(1)
            .table_elements(16_384)
            .tables(2)
            .instances(1)
            .build();
        let mut store = Store::new(&self.engine, limits);
        store.limiter(|s| s);
        store.set_fuel(FUEL).map_err(|e| e.to_string())?;
        let instance = Linker::new(&self.engine)
            .instantiate_and_start(&mut store, &module)
            .map_err(|e| e.to_string())?;
        self.next = self
            .next
            .checked_add(1)
            .ok_or("WASM instance ID exhausted")?;
        let exports: BTreeMap<_, _> = instance.exports(&store).filter_map(|e| {
            let name = e.name().to_owned();
            let Extern::Func(f) = e.into_extern() else { return None; };
            let ty = f.ty(&store);
            Some((name, json!({"params": ty.params().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>(), "results": ty.results().iter().map(|v| format!("{v:?}")).collect::<Vec<_>>()})))
        }).collect();
        self.modules.insert(self.next, Loaded { store, instance });
        self.progress("Executing TypeScript with WebAssembly");
        Ok(json!({"id":self.next,"exports":exports}))
    }
}
impl Loaded {
    fn call(&mut self, name: &str, args: Vec<Value>) -> Result<Value, String> {
        let func = self
            .instance
            .get_func(&self.store, name)
            .ok_or("Unknown WASM function")?;
        let ty = func.ty(&self.store);
        if ty.params().len() != args.len() {
            return Err("WASM argument count mismatch".into());
        }
        let inputs: Result<Vec<_>, String> = ty
            .params()
            .iter()
            .zip(args)
            .map(|(ty, value)| {
                Ok(match ty {
                    ValType::I32 => Val::I32(
                        value
                            .as_i64()
                            .and_then(|v| i32::try_from(v).ok())
                            .ok_or("Expected signed i32")?,
                    ),
                    ValType::I64 => Val::I64(
                        value
                            .as_str()
                            .ok_or("Use BigInt for i64")?
                            .parse()
                            .map_err(|_| "Invalid i64")?,
                    ),
                    ValType::F32 => {
                        let number = value.as_f64().ok_or("Expected finite number")? as f32;
                        if !number.is_finite() {
                            return Err("Number exceeds finite f32 range".into());
                        }
                        Val::F32(number.into())
                    }
                    ValType::F64 => {
                        Val::F64(value.as_f64().ok_or("Expected finite number")?.into())
                    }
                    _ => return Err("Only numeric WASM parameters are supported".into()),
                })
            })
            .collect();
        let mut outputs: Vec<_> = ty.results().iter().copied().map(Val::default).collect();
        func.call(&mut self.store, &inputs?, &mut outputs)
            .map_err(|e| e.to_string())?;
        outputs
            .into_iter()
            .map(|v| {
                Ok(match v {
                    Val::I32(v) => json!(v),
                    Val::I64(v) => json!(v.to_string()),
                    Val::F32(v) => finite_json(f64::from(f32::from(v)))?,
                    Val::F64(v) => finite_json(f64::from(v))?,
                    _ => return Err("Only numeric WASM results are supported".into()),
                })
            })
            .collect::<Result<Vec<_>, String>>()
            .map(|v| json!(v))
    }
}

fn finite_json(value: f64) -> Result<Value, String> {
    serde_json::Number::from_f64(value)
        .map(Value::Number)
        .ok_or_else(|| "Non-finite WASM results are not supported".into())
}
