//! Android's scoped-folder and clipboard bridge; no broad filesystem permission.
use android_activity::AndroidApp;
use jni::{
    JavaVM,
    objects::{JObject, JString, JValue},
};
use serde_json::{Value, json};
use std::sync::Mutex;

static ACTIVITY: Mutex<Option<AndroidApp>> = Mutex::new(None);

pub(super) fn activity() -> Option<AndroidApp> {
    ACTIVITY.lock().ok()?.clone()
}

pub(crate) fn set_activity(app: Option<AndroidApp>) {
    *ACTIVITY.lock().expect("activity lock poisoned") = app;
}

fn call(method: &str, signature: &str, argument: Option<&str>) -> Result<Value, String> {
    let app = activity().ok_or("Android activity is unavailable")?;
    // SAFETY: android-activity owns the process VM and a global Activity reference.
    // The app handle remains alive throughout this attached-thread JNI call.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let result = env.with_local_frame(16, |env| -> jni::errors::Result<Value> {
        // SAFETY: this global reference is owned by android-activity and remains
        // valid for this call. The wrapper never deletes the global reference.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let text = argument.map(|s| env.new_string(s)).transpose()?;
        let object = text.map(JObject::from);
        let args: Vec<_> = object
            .as_ref()
            .map(|o| vec![JValue::Object(o)])
            .unwrap_or_default();
        let result = env.call_method(&activity, method, signature, &args)?;
        if signature.ends_with('Z') {
            return result.z().map(Value::Bool);
        }
        let object = result.l()?;
        if object.is_null() {
            return Ok(Value::String(String::new()));
        }
        let string = JString::from(object);
        let text: String = env.get_string(&string)?.into();
        Ok(Value::String(text))
    });
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    result.map_err(|error| format!("Android {method}: {error}"))
}

pub fn request(request: Value) -> Result<Value, String> {
    let reply = call(
        "storageRequest",
        "(Ljava/lang/String;)Ljava/lang/String;",
        Some(&request.to_string()),
    )?;
    let reply: Value = serde_json::from_str(reply.as_str().ok_or("Invalid Android response")?)
        .map_err(|e| e.to_string())?;
    if let Some(error) = reply.get("error") {
        return Err(error.as_str().unwrap_or("Storage error").into());
    }
    reply
        .get("ok")
        .cloned()
        .ok_or_else(|| "Missing Android result".into())
}
pub fn mounted() -> bool {
    request(json!({"op":"mounted"}))
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}
pub fn compatibility_graphics() -> bool {
    call("compatibilityGraphics", "()Z", None)
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}
pub fn hardware_audio() -> bool {
    call("hardwareAudio", "()Z", None)
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}
pub fn clipboard() -> Result<String, String> {
    call("clipboardText", "()Ljava/lang/String;", None).and_then(|v| {
        v.as_str()
            .map(str::to_owned)
            .ok_or("Clipboard is not text".into())
    })
}

pub fn install_panic_reporter() {
    let directory = activity().and_then(|app| app.internal_data_path());
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(directory) = &directory {
            let time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis());
            let report = format!(
                "Vibe IRIX {}\n{info}\n{}",
                crate::branding::VERSION.trim(),
                std::backtrace::Backtrace::force_capture()
            );
            let _ = std::fs::write(directory.join(format!("panic-rust-{time}.txt")), report);
        }
        previous(info);
    }));
}

pub fn share(path: &str, bytes: &[u8]) -> Result<(), String> {
    use base64::Engine as _;
    let mounted_path = crate::system::mount::android_path(path);
    let response = call(
        "shareRequest",
        "(Ljava/lang/String;)Ljava/lang/String;",
        Some(
            &json!({"path":path,"mountedPath":mounted_path,"bytes":base64::engine::general_purpose::STANDARD.encode(bytes)})
                .to_string(),
        ),
    )?;
    let error = response.as_str().ok_or("Invalid sharing response")?;
    if error.is_empty() {
        Ok(())
    } else {
        Err(error.into())
    }
}

pub fn open_recovery() -> Result<(), String> {
    call("openRecovery", "()Ljava/lang/String;", None).map(|_| ())
}

pub fn keyboard_state(state: &str) -> Result<(), String> {
    call(
        "keyboardState",
        "(Ljava/lang/String;)Ljava/lang/String;",
        Some(state),
    )
    .map(|_| ())
}

pub fn keyboard_events() -> Result<String, String> {
    call("keyboardEvents", "()Ljava/lang/String;", None).and_then(|value| {
        value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "Invalid keyboard events".into())
    })
}

pub fn system_time() -> Result<String, String> {
    call("systemTime", "()Ljava/lang/String;", None).and_then(|value| {
        value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| "Invalid device time".into())
    })
}
