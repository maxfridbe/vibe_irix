//! Portable Showcase document model and SVG export; no host filesystem access.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Rectangle,
    RectangleOutline,
    EllipseOutline,
    RoundedRectangle,
    Triangle,
    Diamond,
    Ellipse,
    Line,
    Text,
    Logo,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub bounds: [f32; 4],
    pub fill: [u8; 3],
    pub text: String,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Page {
    pub items: Vec<Item>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Document {
    pub pages: Vec<Page>,
    pub current: usize,
}
impl Default for Document {
    fn default() -> Self {
        Self {
            pages: vec![Page::default()],
            current: 0,
        }
    }
}
impl Document {
    pub fn valid(&self) -> bool {
        !self.pages.is_empty()
            && self.pages.len() <= 100
            && self.current < self.pages.len()
            && self.pages.iter().all(|page| {
                page.items.len() <= 2000
                    && page.items.iter().all(|item| {
                        item.bounds
                            .iter()
                            .all(|v| v.is_finite() && v.abs() <= 10_000.)
                            && item.bounds[2] >= 1.
                            && item.bounds[3] >= 1.
                            && item.text.len() <= 65_536
                    })
            })
    }
    pub fn from_json(text: &str) -> Result<Self, String> {
        let document: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if !document.valid() {
            return Err("Invalid Showcase document".into());
        }
        Ok(document)
    }
    pub fn svg(&self) -> String {
        use std::fmt::Write;
        let mut svg = String::from(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 1000"><rect width="800" height="1000" fill="white"/>"#,
        );
        for item in &self.pages[self.current].items {
            let [x, y, w, h] = item.bounds;
            let [r, g, b] = item.fill;
            let color = format!("rgb({r},{g},{b})");
            match item.kind {
                Kind::RectangleOutline => {
                    let _ = write!(
                        svg,
                        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="none" stroke="{color}" stroke-width="3"/>"#
                    );
                }
                Kind::EllipseOutline => {
                    let _ = write!(
                        svg,
                        r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="{color}" stroke-width="3"/>"#,
                        x + w / 2.,
                        y + h / 2.,
                        w / 2.,
                        h / 2.
                    );
                }
                Kind::RoundedRectangle => {
                    let _ = write!(
                        svg,
                        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{}" fill="{color}"/>"#,
                        w.min(h) * 0.2
                    );
                }
                Kind::Triangle | Kind::Diamond => {
                    let points = polygon_points(item.kind, item.bounds)
                        .iter()
                        .map(|[x, y]| format!("{x},{y}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    let _ = write!(svg, r#"<polygon points="{points}" fill="{color}"/>"#);
                }
                Kind::Rectangle => {
                    let _ = write!(
                        svg,
                        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{color}"/>"#
                    );
                }
                Kind::Ellipse => {
                    let _ = write!(
                        svg,
                        r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{color}"/>"#,
                        x + w / 2.,
                        y + h / 2.,
                        w / 2.,
                        h / 2.
                    );
                }
                Kind::Line => {
                    let _ = write!(
                        svg,
                        r#"<path d="M {x} {y} L {} {}" fill="none" stroke="{color}" stroke-width="3"/>"#,
                        x + w,
                        y + h
                    );
                }
                Kind::Text => {
                    let _ = write!(
                        svg,
                        r#"<text x="{x}" y="{}" font-family="Liberation Sans" font-size="24" fill="{color}">{}</text>"#,
                        y + 24.,
                        escape(&item.text)
                    );
                }
                Kind::Logo => {
                    let source = include_str!("../assets/branding/logo.svg");
                    if let (Some(start), Some(end)) =
                        (source.find("<defs>"), source.rfind("</svg>"))
                    {
                        let _ = write!(
                            svg,
                            r#"<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="0 0 500 500">{}</svg>"#,
                            &source[start..end]
                        );
                    }
                }
            }
        }
        svg.push_str("</svg>");
        svg
    }
}
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
/// Shared polygon vertices for canvas rendering, tool icons and SVG export.
pub fn polygon_points(kind: Kind, [x, y, w, h]: [f32; 4]) -> Vec<[f32; 2]> {
    if kind == Kind::Triangle {
        vec![[x + w / 2., y], [x + w, y + h], [x, y + h]]
    } else {
        vec![
            [x + w / 2., y],
            [x + w, y + h / 2.],
            [x + w / 2., y + h],
            [x, y + h / 2.],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn documents_roundtrip_and_export_valid_svg() {
        let mut doc = Document::default();
        doc.pages[0].items.push(Item {
            kind: Kind::Text,
            bounds: [20., 20., 100., 40.],
            fill: [0, 0, 0],
            text: "A < B & C".into(),
        });
        doc.pages[0].items.push(Item {
            kind: Kind::Logo,
            bounds: [50., 100., 300., 300.],
            fill: [0, 0, 0],
            text: String::new(),
        });
        let copy = Document::from_json(&serde_json::to_string(&doc).unwrap()).unwrap();
        assert!(copy.svg().contains("A &lt; B &amp; C"));
        assert!(crate::svg::parse(&copy.svg()).is_ok());
        assert!(Document::from_json(r#"{"pages":[],"current":0}"#).is_err());
    }
}
