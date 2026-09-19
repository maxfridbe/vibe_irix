//! Serializable UI declarations crossing the TypeScript worker boundary.
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Row,
    Column,
    Scroll,
    Label,
    Image,
    Canvas,
    Button,
    Checkbox,
    Slider,
    Scrollwheel,
    Filebar,
    Menubar,
    Menu,
    Menuitem,
    Separator,
    Textfield,
    Spacer,
}
#[derive(Clone, Deserialize)]
#[serde(untagged)]
pub enum Length {
    Pixels(f32),
    Rule(String),
}
impl Length {
    pub fn sizing(&self) -> Result<crate::clay::Sizing, String> {
        use crate::clay::Sizing;
        match self {
            Self::Pixels(n) if n.is_finite() && (0. ..=10000.).contains(n) => Ok(Sizing::Fixed(*n)),
            Self::Rule(s) if s == "grow" => Ok(Sizing::GROW),
            Self::Rule(s) if s == "fit" => Ok(Sizing::FIT),
            Self::Rule(s) if s.ends_with('%') => s
                .trim_end_matches('%')
                .parse::<f32>()
                .ok()
                .filter(|n| (0. ..=100.).contains(n))
                .map(|n| Sizing::Percent(n / 100.))
                .ok_or("Invalid percentage".into()),
            _ => Err("Size must be pixels, grow, fit or a percentage".into()),
        }
    }
}
fn enabled() -> bool {
    true
}
fn gap() -> f32 {
    6.
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: Kind,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub drawing: Vec<super::drawing::Draw>,
    #[serde(default)]
    pub on_input: Option<String>,
    #[serde(default)]
    pub value: Value,
    #[serde(default)]
    pub value_revision: u64,
    #[serde(default)]
    pub instance: u64,
    #[serde(default = "enabled")]
    pub visible: bool,
    #[serde(default)]
    pub children: Vec<Node>,
    #[serde(default)]
    pub width: Option<Length>,
    #[serde(default)]
    pub height: Option<Length>,
    #[serde(default = "gap")]
    pub gap: f32,
    #[serde(default)]
    pub padding: f32,
    #[serde(default)]
    pub horizontal: bool,
    #[serde(default)]
    pub aspect_ratio: Option<f32>,
    #[serde(default = "enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub min: f64,
    #[serde(default = "hundred")]
    pub max: f64,
    #[serde(default)]
    pub on_click: Option<String>,
    #[serde(default)]
    pub on_change: Option<String>,
}
fn hundred() -> f64 {
    100.
}
impl Node {
    fn validate(
        &self,
        depth: usize,
        count: &mut usize,
        ids: &mut std::collections::HashSet<String>,
    ) -> Result<(), String> {
        *count += 1;
        if depth > 24
            || *count > 512
            || !ids.insert(self.id.clone())
            || self.text.len() > 65536
            || !self.gap.is_finite()
            || !(0. ..=1000.).contains(&self.gap)
            || !self.padding.is_finite()
            || !(0. ..=1000.).contains(&self.padding)
            || !self.min.is_finite()
            || !self.max.is_finite()
            || self.max <= self.min
        {
            return Err("Invalid layout: check IDs, size, nesting and slider range".into());
        }
        if self
            .aspect_ratio
            .is_some_and(|ratio| !ratio.is_finite() || ratio <= 0. || ratio > 1000.)
        {
            return Err("Aspect ratio must be positive and finite".into());
        }
        super::drawing::validate(&self.drawing)?;
        for length in [&self.width, &self.height].into_iter().flatten() {
            length.sizing()?;
        }
        for node in &self.children {
            node.validate(depth + 1, count, ids)?;
        }
        Ok(())
    }
}
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowSpec {
    pub id: u64,
    pub title: String,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub width_revision: u64,
    #[serde(default)]
    pub height_revision: u64,
    pub content: Node,
}
#[derive(Deserialize)]
pub struct Snapshot {
    #[serde(default)]
    pub commands: Vec<super::windows::Command>,
    #[serde(default)]
    pub pending: usize,
    pub windows: Vec<WindowSpec>,
    pub logs: Vec<String>,
}
impl Snapshot {
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > 2_000_000 {
            return Err("Script UI exceeds 2 MB".into());
        }
        let snapshot: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if snapshot.windows.len() > 16 {
            return Err("Too many windows".into());
        }
        if snapshot.commands.len() > 256 {
            return Err("Too many window commands".into());
        }
        for command in &snapshot.commands {
            command.validate()?;
        }
        let mut windows = std::collections::HashSet::new();
        for window in &snapshot.windows {
            if !windows.insert(window.id)
                || window.title.len() > 256
                || !window.width.is_finite()
                || !window.height.is_finite()
                || !(1. ..=4096.).contains(&window.width)
                || !(1. ..=4096.).contains(&window.height)
            {
                return Err("Invalid script window".into());
            }
            window
                .content
                .validate(0, &mut 0, &mut Default::default())?;
        }
        Ok(snapshot)
    }
}
#[derive(Clone, Serialize)]
pub struct Event {
    pub window: u64,
    #[serde(rename = "type")]
    pub kind: String,
    pub callback: Option<String>,
    pub value: Value,
    pub width: f32,
    pub height: f32,
}
impl Event {
    pub fn resize(window: u64, size: [f32; 2]) -> Self {
        Self {
            window,
            kind: "resize".into(),
            callback: None,
            value: Value::Null,
            width: size[0],
            height: size[1],
        }
    }
    pub fn close(window: u64) -> Self {
        Self {
            kind: "close".into(),
            ..Self::resize(window, [0., 0.])
        }
    }
}
#[derive(Clone)]
pub struct View {
    pub run: u64,
    pub spec: WindowSpec,
    pub last_size: [f32; 2],
}
