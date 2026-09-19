//! Settings capabilities are assigned by the executable's virtual path, not script input.
use boa_engine::{Context, JsData, JsNativeError, JsResult, JsValue, NativeFunction, js_string};
use boa_gc::{Finalize, Trace};
#[derive(Trace, Finalize, JsData)]
struct Identity {
    path: String,
}
pub fn install(context: &mut Context, path: String) -> Result<(), String> {
    context.insert_data(Identity { path });
    context
        .register_global_builtin_callable(
            js_string!("__settings"),
            3,
            NativeFunction::from_fn_ptr(access),
        )
        .map_err(|e| e.to_string())
}
fn access(_: &JsValue, args: &[JsValue], context: &mut Context) -> JsResult<JsValue> {
    let string = |i: usize, context: &mut Context| {
        args.get(i)
            .unwrap_or(&JsValue::undefined())
            .to_string(context)
            .map(|s| s.to_std_string_escaped())
    };
    let operation = string(0, context)?;
    let key = string(1, context)?;
    let json = string(2, context)?;
    let value = serde_json::from_str(&json)
        .map_err(|e| JsNativeError::error().with_message(e.to_string()))?;
    let identity = context
        .get_data::<Identity>()
        .ok_or_else(|| JsNativeError::error().with_message("Settings identity unavailable"))?;
    if operation == "identity" {
        return Ok(js_string!(
            serde_json::to_string(&crate::preferences::scripts::executable_key(&identity.path))
                .unwrap_or_default()
        )
        .into());
    }
    let result = crate::preferences::scripts::access(&identity.path, &operation, &key, value)
        .map_err(|e| JsNativeError::error().with_message(e))?;
    Ok(js_string!(result.to_string()).into())
}
