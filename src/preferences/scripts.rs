//! Shared script resources. Only the desktop thread persists this store.
use serde_json::Value;
use std::{
    collections::BTreeMap,
    sync::{Mutex, OnceLock},
};
#[derive(Default)]
struct Resources {
    os: Value,
    apps: BTreeMap<String, Value>,
}
fn store() -> &'static Mutex<Resources> {
    static STORE: OnceLock<Mutex<Resources>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(Resources::default()))
}
pub fn publish(settings: &super::Preferences) {
    if let Ok(mut state) = store().lock() {
        state.os = serde_json::to_value(settings).unwrap_or_default();
    }
}
pub fn load(text: &str) {
    if let Ok(mut state) = store().lock() {
        state.apps.clear();
        for line in text.lines() {
            if let Some((key, value)) = line
                .strip_prefix("VibeIrixApp*")
                .and_then(|s| s.split_once(':'))
                && let Ok(value) = serde_json::from_str(value.trim())
            {
                state.apps.insert(key.trim().into(), value);
            }
        }
    }
}
pub fn append(text: &mut String) {
    if let Ok(state) = store().lock() {
        for (key, value) in &state.apps {
            text.push_str(&format!("VibeIrixApp*{key}: {value}\n"));
        }
    }
}
/// Lossless encoding avoids basename collisions and resource syntax injection.
pub fn executable_key(path: &str) -> String {
    path.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}
pub fn access(executable: &str, operation: &str, key: &str, value: Value) -> Result<Value, String> {
    if key.is_empty()
        || key.len() > 80
        || !key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err("Settings keys use 1–80 letters, digits, underscores or hyphens".into());
    }
    let mut state = store().lock().map_err(|_| "Settings unavailable")?;
    let name = format!("{}*{key}", executable_key(executable));
    match operation {
        "os" => Ok(state.os.get(key).cloned().unwrap_or(Value::Null)),
        "get" => Ok(state.apps.get(&name).cloned().unwrap_or(Value::Null)),
        "delete" => Ok(Value::Bool(state.apps.remove(&name).is_some())),
        "set" => {
            if value.to_string().len() > 16384 {
                return Err("Setting exceeds 16 KiB".into());
            }
            let used: usize = state
                .apps
                .iter()
                .filter(|(k, _)| *k != &name)
                .map(|(k, v)| k.len() + v.to_string().len())
                .sum();
            if used + name.len() + value.to_string().len() > 262144 {
                return Err("Script settings exceed 256 KiB".into());
            }
            state.apps.insert(name, value.clone());
            Ok(value)
        }
        _ => Err("Unknown settings operation".into()),
    }
}
