//! File associations shared by directory icons, the editor and open actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileType {
    Text,
    TypeScript,
    Wasm,
    Svg,
    Showcase,
}
pub fn classify(path: &str) -> FileType {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".d.ts") {
        return FileType::Text;
    }
    // Compatibility with documents created by the old Android text/plain adapter.
    let name = lower
        .strip_suffix(".txt")
        .filter(|name| {
            name.ends_with(".ts")
                || name.ends_with(".js")
                || name.ends_with(".mjs")
                || name.ends_with(".wasm")
        })
        .unwrap_or(&lower);
    match name.rsplit('.').next() {
        Some("ts" | "mts" | "cts" | "js" | "mjs") => FileType::TypeScript,
        Some("wasm") => FileType::Wasm,
        Some("svg") => FileType::Svg,
        Some("showcase") => FileType::Showcase,
        _ => FileType::Text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_and_wasm_associations_include_legacy_android_names() {
        for path in ["Database.ts", "Database.JS.TXT", "app.mjs"] {
            assert_eq!(classify(path), FileType::TypeScript);
        }
        for path in ["sqlite.wasm", "sqlite.wasm.txt"] {
            assert_eq!(classify(path), FileType::Wasm);
        }
        assert_eq!(classify("notes.txt"), FileType::Text);
    }
}
