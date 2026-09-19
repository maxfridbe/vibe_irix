//! Read local TypeScript modules through the virtual filesystem, never through host paths.
use crate::system::{FileSystem, VirtualSystem, normalize};
use boa_engine::{Context, JsData, JsNativeError, JsResult, JsValue, NativeFunction, js_string};
use boa_gc::{Finalize, Trace};

#[derive(Trace, Finalize, JsData)]
struct ModuleFiles {
    #[unsafe_ignore_trace]
    files: VirtualSystem,
    #[unsafe_ignore_trace]
    base: String,
}

pub fn install(context: &mut Context, files: VirtualSystem, base: String) -> Result<(), String> {
    context.insert_data(ModuleFiles { files, base });
    context
        .register_global_builtin_callable(
            js_string!("__compileTypeScript"),
            2,
            NativeFunction::from_fn_ptr(compile),
        )
        .map_err(|e| e.to_string())?;
    context
        .register_global_builtin_callable(
            js_string!("__readModule"),
            3,
            NativeFunction::from_fn_ptr(read),
        )
        .map_err(|e| e.to_string())
}
fn read(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let error = |message| JsNativeError::error().with_message(message);
    let requested = args
        .first()
        .ok_or_else(|| error("Missing module path"))?
        .to_string(context)?
        .to_std_string_escaped();
    if requested.len() > 4096
        || !(requested.starts_with("./") || requested.starts_with("../"))
        || requested.contains('\0')
    {
        return Err(error("require expects a relative local path such as './helper.ts'").into());
    }
    let parent = args
        .get(1)
        .filter(|value| !value.is_undefined())
        .map(|value| {
            value
                .to_string(context)
                .map(|value| value.to_std_string_escaped())
        })
        .transpose()?;
    let host = context
        .get_data::<ModuleFiles>()
        .ok_or_else(|| error("Module filesystem unavailable"))?;
    let base = parent.as_deref().unwrap_or(&host.base);
    let mut path = normalize(base, &requested);
    if !path.ends_with(".ts") && !path.ends_with(".js") {
        path.push_str(".ts");
    }
    let source = if args.get(2).and_then(JsValue::as_boolean) == Some(false) {
        None
    } else {
        let source = host.files.read(&path).map_err(|message| {
            JsNativeError::error().with_message(format!("Module {path}: {message}"))
        })?;
        if source.len() > 1_000_000 {
            return Err(error("Module source exceeds 1 MB").into());
        }
        Some(
            super::compiler::compile(&source, &path)
                .map_err(|message| JsNativeError::error().with_message(message))?,
        )
    };
    let directory = path.rsplit_once('/').map_or(
        "/",
        |(parent, _)| if parent.is_empty() { "/" } else { parent },
    );
    let bytes = source.as_ref().map_or(0, String::len);
    let json =
        serde_json::json!({"filename":path,"directory":directory,"source":source,"bytes":bytes});
    Ok(js_string!(json.to_string()).into())
}

fn compile(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let source = args
        .first()
        .ok_or_else(|| JsNativeError::error().with_message("Missing source"))?
        .to_string(context)?
        .to_std_string_escaped();
    let name = args
        .get(1)
        .unwrap_or(&JsValue::undefined())
        .to_string(context)?
        .to_std_string_escaped();
    super::compiler::compile(&source, &name)
        .map(|code| js_string!(code).into())
        .map_err(|error| JsNativeError::error().with_message(error).into())
}

#[cfg(test)]
mod tests {
    use crate::{scripting::engine::Engine, system::VirtualSystem};
    #[test]
    fn modules_are_relative_cached_isolated_and_support_cycles() {
        let mut files = VirtualSystem::writable();
        for (path, source) in [
            (
                "/tmp/lib/a.ts",
                "const secret=1; globalThis.loads=(globalThis.loads||0)+1; exports.name='a'; exports.other=require('./b').name;",
            ),
            (
                "/tmp/lib/b.ts",
                "exports.name='b'; exports.other=require('./a.ts').name;",
            ),
            (
                "/tmp/retry.ts",
                "globalThis.tries=(globalThis.tries||0)+1;if(globalThis.tries===1)throw Error('retry');module.exports=42;",
            ),
        ] {
            files.nodes.insert(path.into(), Some(source.into()));
        }
        let mut engine = Engine::with_files(files, "/tmp".into()).unwrap();
        engine.run("const a=require('./lib/a');if(a.name!=='a'||a.other!=='b'||require('./lib/../lib/a.ts')!==a||loads!==1||typeof secret!=='undefined')throw Error('module semantics');").unwrap();
        assert!(
            engine
                .run("require('./retry')")
                .err()
                .expect("expected module error")
                .contains("/tmp/retry.ts")
        );
        engine
            .run("if(require('./retry')!==42)throw Error('retry result');")
            .unwrap();
        assert!(engine.run("require('https://example.com/a.ts')").is_err());
        assert!(
            engine
                .run("require('./missing')")
                .err()
                .expect("expected module error")
                .contains("/tmp/missing.ts")
        );
    }
    #[test]
    fn sqlite_is_only_a_user_module_and_wasm_paths_are_explicit() {
        let mut files = VirtualSystem::writable();
        files.nodes.insert(
            "/usr/people/guest/demos/sqlite.ts".into(),
            Some("module.exports={custom:true};".into()),
        );
        let mut engine = Engine::with_files(files, crate::demos::DIRECTORY.into()).unwrap();
        engine.run("if('sqlite' in irix || !require('./sqlite.ts').custom)throw Error('built-in SQLite');").unwrap();
        assert!(engine.run("irix.wasm.load('sqlite')").is_err());
    }
    #[test]
    fn module_source_size_is_bounded() {
        let mut files = VirtualSystem::writable();
        files
            .nodes
            .insert("/tmp/large.ts".into(), Some(" ".repeat(1_000_001)));
        let mut engine = Engine::with_files(files, "/tmp".into()).unwrap();
        assert!(
            engine
                .run("require('./large')")
                .err()
                .expect("expected module error")
                .contains("exceeds 1 MB")
        );
    }
}
