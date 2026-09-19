//! Bounded token measurement cache; font identity is supplied by the host.
use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq)]
pub struct TextMetrics {
    pub lines: Vec<String>,
    pub size: [f32; 2],
    pub minimum_width: f32,
}
pub struct TextCache {
    tokens: HashMap<(u64, String), f32>,
    capacity: usize,
}
impl Default for TextCache {
    fn default() -> Self {
        Self::new(4096)
    }
}
impl TextCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            tokens: HashMap::new(),
            capacity,
        }
    }
    pub fn clear(&mut self) {
        self.tokens.clear();
    }
    pub fn len(&self) -> usize {
        self.tokens.len()
    }
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }
    /// Reflow at word boundaries, preserving explicit newlines. Oversized words overflow.
    /// Change font_key whenever face, size, shaping or font availability changes.
    pub fn wrap(
        &mut self,
        text: &str,
        font_key: u64,
        width: f32,
        line_height: f32,
        mut measure: impl FnMut(&str) -> f32,
    ) -> Result<TextMetrics, crate::Error> {
        if !width.is_finite() || width < 0. || !line_height.is_finite() || line_height <= 0. {
            return Err(crate::Error::InvalidGeometry);
        }
        let mut token_width = |token: &str| -> Result<f32, crate::Error> {
            let key = (font_key, token.to_owned());
            if let Some(value) = self.tokens.get(&key) {
                return Ok(*value);
            }
            let value = measure(token);
            if !value.is_finite() || value < 0. {
                return Err(crate::Error::InvalidGeometry);
            }
            if self.capacity > 0 && token.len() <= 4096 {
                if self.tokens.len() >= self.capacity {
                    self.tokens.clear();
                }
                self.tokens.insert(key, value);
            }
            Ok(value)
        };
        let space = token_width(" ")?;
        let mut lines = Vec::new();
        let mut widest = 0_f32;
        let mut minimum = 0_f32;
        for paragraph in text.split('\n') {
            let mut line = String::new();
            let mut used = 0.;
            for word in paragraph.split_whitespace() {
                let size = token_width(word)?;
                minimum = minimum.max(size);
                if !line.is_empty() && used + space + size > width {
                    widest = widest.max(used);
                    lines.push(std::mem::take(&mut line));
                    used = 0.;
                }
                if !line.is_empty() {
                    line.push(' ');
                    used += space;
                }
                line.push_str(word);
                used += size;
            }
            widest = widest.max(used);
            lines.push(line);
        }
        Ok(TextMetrics {
            size: [widest, lines.len() as f32 * line_height],
            lines,
            minimum_width: minimum,
        })
    }
}
