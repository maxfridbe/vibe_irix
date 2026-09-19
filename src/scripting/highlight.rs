//! Lightweight UTF-8-safe TypeScript lexical highlighting for the editable buffer.
use bevy_egui::egui::{Color32, FontId, TextFormat, text::LayoutJob};
pub fn typescript(source: &str) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut offset = 0;
    while offset < source.len() {
        let tail = &source[offset..];
        let mut length = tail.chars().next().map_or(1, char::len_utf8);
        let mut color = Color32::from_rgb(35, 35, 45);
        if tail.starts_with("//") {
            length = tail.find('\n').unwrap_or(tail.len());
            color = Color32::from_rgb(65, 120, 65);
        } else if let Some(comment) = tail.strip_prefix("/*") {
            length = comment.find("*/").map_or(tail.len(), |n| n + 4);
            color = Color32::from_rgb(65, 120, 65);
        } else if matches!(tail.as_bytes()[0], b'\'' | b'"' | b'`') {
            let quote = tail.as_bytes()[0];
            let mut escaped = false;
            length = tail.len();
            for (index, ch) in tail.char_indices().skip(1) {
                if !escaped && ch as u32 == quote as u32 {
                    length = index + ch.len_utf8();
                    break;
                }
                escaped = ch == '\\' && !escaped;
            }
            color = Color32::from_rgb(155, 65, 25);
        } else if tail.as_bytes()[0].is_ascii_digit() {
            length = tail
                .char_indices()
                .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '.' || *c == '_')
                .map(|(i, c)| i + c.len_utf8())
                .last()
                .unwrap_or(1);
            color = Color32::from_rgb(135, 55, 150);
        } else if tail
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_' || c == '$')
        {
            length = tail
                .char_indices()
                .take_while(|(_, c)| c.is_alphanumeric() || *c == '_' || *c == '$')
                .map(|(i, c)| i + c.len_utf8())
                .last()
                .unwrap_or(1);
            if matches!(
                &tail[..length],
                "const"
                    | "let"
                    | "var"
                    | "function"
                    | "return"
                    | "if"
                    | "else"
                    | "for"
                    | "while"
                    | "new"
                    | "class"
                    | "this"
                    | "throw"
                    | "try"
                    | "catch"
                    | "true"
                    | "false"
                    | "null"
                    | "undefined"
                    | "async"
                    | "await"
                    | "import"
                    | "export"
                    | "of"
                    | "in"
                    | "switch"
                    | "case"
                    | "break"
                    | "continue"
                    | "interface"
                    | "type"
                    | "enum"
                    | "namespace"
                    | "declare"
                    | "public"
                    | "private"
                    | "protected"
                    | "readonly"
                    | "as"
                    | "satisfies"
                    | "keyof"
                    | "infer"
                    | "implements"
                    | "number"
                    | "string"
                    | "boolean"
                    | "unknown"
                    | "never"
                    | "any"
            ) {
                color = Color32::from_rgb(35, 65, 175);
            }
        }
        job.append(
            &tail[..length],
            0.,
            TextFormat {
                font_id: FontId::monospace(14.),
                color,
                ..Default::default()
            },
        );
        offset += length;
    }
    job
}
#[cfg(test)]
mod tests {
    #[test]
    fn highlights_without_changing_unicode_or_unfinished_source() {
        for text in [
            "const greeting = '你好'; // comment\nlet n=42;",
            "/* open comment",
            "`unterminated é",
            "let $x = ",
        ] {
            let job = super::typescript(text);
            assert_eq!(job.text, text);
            assert_eq!(
                job.sections.last().map(|s| s.byte_range.end),
                Some(text.len())
            );
        }
    }
}
