use std::collections::BTreeMap;
pub type Properties = BTreeMap<String, String>;
#[derive(Clone)]
pub struct Rule {
    pub selector: String,
    pub declarations: Vec<(String, String, bool)>,
}
pub fn declarations(text: &str) -> Vec<(String, String, bool)> {
    text.split(';')
        .filter_map(|item| {
            let (key, value) = item.split_once(':')?;
            let value = value.trim();
            let important = value.to_ascii_lowercase().ends_with("!important");
            Some((
                key.trim().to_ascii_lowercase(),
                if important {
                    value[..value.len() - 10].trim()
                } else {
                    value
                }
                .into(),
                important,
            ))
        })
        .collect()
}
pub fn rules(text: &str) -> Vec<Rule> {
    let mut clean = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        clean.push_str(&rest[..start]);
        let Some(end) = rest[start + 2..].find("*/") else {
            rest = "";
            break;
        };
        rest = &rest[start + 2 + end + 2..];
    }
    clean.push_str(rest);
    let mut result = Vec::new();
    let mut start = 0;
    let mut level = 0;
    let mut header = 0;
    let mut quote = None;
    let mut escaped = false;
    for (i, c) in clean.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        if c == '\'' || c == '"' {
            quote = Some(c);
            continue;
        }
        if c == '{' {
            if level == 0 {
                header = i;
            }
            level += 1;
        }
        if c == '}' && level > 0 {
            level -= 1;
            if level == 0 {
                let selector = clean[start..header].trim();
                if !selector.starts_with('@') && result.len() < 2048 {
                    for selector in selector.split(',').take(32) {
                        result.push(Rule {
                            selector: selector.trim().into(),
                            declarations: declarations(&clean[header + 1..i]),
                        });
                    }
                }
                start = i + 1;
            }
        }
        if c == ';' && level == 0 {
            start = i + 1;
        }
    }
    result
}
pub fn color(value: &str) -> Option<[u8; 3]> {
    let value = value.trim().to_ascii_lowercase();
    if let Some(hex) = value.strip_prefix('#') {
        return match hex.len() {
            3 if hex.is_ascii() => Some([
                u8::from_str_radix(&hex[0..1], 16).ok()? * 17,
                u8::from_str_radix(&hex[1..2], 16).ok()? * 17,
                u8::from_str_radix(&hex[2..3], 16).ok()? * 17,
            ]),
            6 if hex.is_ascii() => Some([
                u8::from_str_radix(&hex[0..2], 16).ok()?,
                u8::from_str_radix(&hex[2..4], 16).ok()?,
                u8::from_str_radix(&hex[4..6], 16).ok()?,
            ]),
            _ => None,
        };
    }
    if let Some(rgb) = value.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')')) {
        let parts: Vec<_> = rgb.split([',', ' ']).filter(|s| !s.is_empty()).collect();
        if parts.len() != 3 {
            return None;
        }
        let channel = |s: &str| -> Option<u8> {
            let n = if let Some(p) = s.strip_suffix('%') {
                p.parse::<f32>().ok()? * 2.55
            } else {
                s.parse::<f32>().ok()?
            };
            n.is_finite().then_some(n.clamp(0., 255.).round() as u8)
        };
        return Some([channel(parts[0])?, channel(parts[1])?, channel(parts[2])?]);
    }
    Some(match value.as_str() {
        "black" => [0, 0, 0],
        "white" => [255, 255, 255],
        "silver" => [192, 192, 192],
        "gray" | "grey" => [128, 128, 128],
        "red" => [255, 0, 0],
        "maroon" => [128, 0, 0],
        "yellow" => [255, 255, 0],
        "olive" => [128, 128, 0],
        "lime" => [0, 255, 0],
        "green" => [0, 128, 0],
        "aqua" | "cyan" => [0, 255, 255],
        "teal" => [0, 128, 128],
        "blue" => [0, 0, 255],
        "navy" => [0, 0, 128],
        "fuchsia" | "magenta" => [255, 0, 255],
        "purple" => [128, 0, 128],
        _ => return None,
    })
}
