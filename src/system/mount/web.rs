//! Origin-local browser files. Built-ins never enter this persistent store.
use base64::Engine;
use serde_json::{Value, json};
use std::collections::BTreeMap;
const KEY: &str = "vibeirix.files.v1";
pub fn request(op: &str, path: &str, text: Option<&str>) -> Result<Value, String> {
    if let Some(reply) = crate::platform::web::directory_request(op, path, text) {
        let value: Value = serde_json::from_str(&reply).map_err(|e| e.to_string())?;
        if let Some(error) = value.get("error") {
            return Err(error.as_str().unwrap_or("Directory error").into());
        }
        return Ok(value.get("ok").cloned().unwrap_or(Value::Null));
    }
    let storage = crate::platform::web::storage()?;
    let raw = storage.get_item(KEY).map_err(crate::platform::web::error)?;
    let mut files: BTreeMap<String, Option<String>> = match raw {
        Some(raw) => serde_json::from_str(&raw).map_err(|e| format!("Browser files: {e}"))?,
        None => BTreeMap::from([("/".into(), None)]),
    };
    let result = match op {
        "list" => {
            if files.get(path) != Some(&None) {
                return Err("Not a directory".into());
            }
            json!(
                files
                    .iter()
                    .filter(|(p, _)| p.as_str() != path && super::super::parent(p) == path)
                    .map(|(p, v)| (p, v.is_none()))
                    .collect::<Vec<_>>()
            )
        }
        "read" | "readBytes" | "stat" => {
            let entry = files.get(path).ok_or("No such file")?;
            if op == "stat" {
                json!({"bytes":entry.as_ref().map_or(0,String::len),"modified":null})
            } else {
                let contents = entry.as_ref().ok_or("Is a directory")?;
                if op == "read" {
                    json!(contents)
                } else {
                    json!(base64::engine::general_purpose::STANDARD.encode(contents.as_bytes()))
                }
            }
        }
        "write" | "mkdir" => {
            if path == "/" || files.get(super::super::parent(path)) != Some(&None) {
                return Err("Parent directory does not exist".into());
            }
            if op == "mkdir" && files.contains_key(path) {
                return Err("File already exists".into());
            }
            if op == "write" && files.get(path) == Some(&None) {
                return Err("Is a directory".into());
            }
            files.insert(
                path.into(),
                if op == "mkdir" {
                    None
                } else {
                    Some(text.unwrap_or_default().into())
                },
            );
            let data = serde_json::to_string(&files).map_err(|e| e.to_string())?;
            storage
                .set_item(KEY, &data)
                .map_err(crate::platform::web::error)?;
            Value::Null
        }
        _ => return Err("Unsupported browser file operation".into()),
    };
    Ok(result)
}
