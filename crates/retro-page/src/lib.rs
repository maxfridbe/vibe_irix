//! Bounded, renderer-independent CSS-to-HTML-table approximation. No scripts or I/O.
mod css;
use css::{Properties, Rule};
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use std::collections::BTreeMap;

pub const DEFAULT_BACKGROUND: [u8; 3] = [192, 192, 192];
#[derive(Clone, Debug)]
pub enum StyleSource {
    Inline(String),
    External(String),
}
#[derive(Clone, Debug)]
pub struct Appearance {
    pub background: [u8; 3],
    pub foreground: [u8; 3],
    pub font: &'static str,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            background: DEFAULT_BACKGROUND,
            foreground: [0, 0, 0],
            font: "serif",
        }
    }
}
pub struct Page {
    pub html: String,
    pub appearance: Appearance,
    pub layout_tables: usize,
}
fn tag(node: &Handle) -> &str {
    match &node.data {
        NodeData::Element { name, .. } => name.local.as_ref(),
        _ => "",
    }
}
fn attr(node: &Handle, key: &str) -> Option<String> {
    if let NodeData::Element { attrs, .. } = &node.data {
        attrs
            .borrow()
            .iter()
            .find(|a| a.name.local.as_ref() == key)
            .map(|a| a.value.to_string())
    } else {
        None
    }
}
fn text(node: &Handle) -> String {
    match &node.data {
        NodeData::Text { contents } => contents.borrow().to_string(),
        _ => node.children.borrow().iter().map(text).collect(),
    }
}
fn dom(html: &str) -> RcDom {
    parse_document(
        RcDom::default(),
        html5ever::ParseOpts {
            tree_builder: html5ever::tree_builder::TreeBuilderOpts {
                scripting_enabled: false,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .one(html)
}
pub fn stylesheets(html: &str) -> Vec<StyleSource> {
    fn walk(node: &Handle, out: &mut Vec<StyleSource>, depth: usize) {
        if depth > 64 || out.len() >= 32 {
            return;
        }
        let media = attr(node, "media").unwrap_or_default();
        let screen = media.is_empty() || media == "all" || media == "screen";
        if tag(node) == "style" && screen {
            out.push(StyleSource::Inline(text(node)));
        }
        if tag(node) == "link"
            && screen
            && attr(node, "rel").is_some_and(|s| {
                s.split_whitespace()
                    .any(|v| v.eq_ignore_ascii_case("stylesheet"))
            })
            && attr(node, "disabled").is_none()
            && let Some(href) = attr(node, "href")
        {
            out.push(StyleSource::External(href));
        }
        for child in node.children.borrow().iter() {
            walk(child, out, depth + 1);
        }
    }
    let mut out = Vec::new();
    walk(&dom(html).document, &mut out, 0);
    out
}
fn simple(selector: &str, node: &Handle) -> bool {
    if selector == ":root" {
        return tag(node) == "html";
    }
    if selector.is_empty() || selector.contains([':', '[', ']', '+', '~', '>']) {
        return false;
    }
    let start = selector.find(['.', '#']).unwrap_or(selector.len());
    let name = &selector[..start];
    if !name.is_empty() && name != "*" && !name.eq_ignore_ascii_case(tag(node)) {
        return false;
    }
    let mut tail = &selector[start..];
    while !tail.is_empty() {
        let kind = tail.as_bytes()[0];
        tail = &tail[1..];
        let end = tail.find(['.', '#']).unwrap_or(tail.len());
        let value = &tail[..end];
        if value.is_empty() {
            return false;
        }
        let matches = if kind == b'#' {
            attr(node, "id").as_deref() == Some(value)
        } else {
            attr(node, "class").is_some_and(|s| s.split_whitespace().any(|c| c == value))
        };
        if !matches {
            return false;
        }
        tail = &tail[end..];
    }
    true
}
fn matches(selector: &str, node: &Handle, ancestors: &[Handle]) -> bool {
    let mut parts = selector.split_whitespace().rev();
    if !parts.next().is_some_and(|s| simple(s, node)) {
        return false;
    }
    let mut parents = ancestors.iter().rev();
    for part in parts {
        if !parents.any(|p| simple(part, p)) {
            return false;
        }
    }
    true
}
fn properties(node: &Handle, ancestors: &[Handle], rules: &[Rule]) -> Properties {
    let mut values = BTreeMap::new();
    let mut apply = |decls: &[(String, String, bool)], specificity: usize| {
        for (key, value, important) in decls {
            let key = if key == "background" {
                "background-color"
            } else {
                key.as_str()
            };
            let value = if key == "background-color" {
                css::color(value)
                    .or_else(|| value.split_whitespace().find_map(css::color))
                    .map(|c| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]))
                    .unwrap_or_else(|| value.clone())
            } else {
                value.clone()
            };
            let rank = (*important, specificity);
            if values.get(key).is_none_or(|(old, _)| *old <= rank) {
                values.insert(key.to_owned(), (rank, value));
            }
        }
    };
    for rule in rules {
        if matches(&rule.selector, node, ancestors) {
            let ids = rule.selector.matches('#').count();
            let classes = rule.selector.matches('.').count() + rule.selector.matches(':').count();
            let tags = rule
                .selector
                .split_whitespace()
                .filter(|s| s.starts_with(|c: char| c.is_ascii_alphabetic()))
                .count();
            apply(&rule.declarations, ids * 10000 + classes * 100 + tags);
        }
    }
    if let Some(style) = attr(node, "style") {
        apply(&css::declarations(&style), 1_000_000);
    }
    values.into_iter().map(|(k, (_, v))| (k, v)).collect()
}
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn background(props: &Properties) -> Option<[u8; 3]> {
    props
        .get("background-color")
        .and_then(|s| css::color(s))
        .or_else(|| {
            props
                .get("background")
                .and_then(|s| css::color(s).or_else(|| s.split_whitespace().find_map(css::color)))
        })
}
pub fn convert(html: &str, styles: &[String]) -> Page {
    let rules: Vec<_> = styles
        .iter()
        .take(32)
        .flat_map(|s| css::rules(&s.chars().take(524288).collect::<String>()))
        .take(2048)
        .collect();
    let mut page = Page {
        html: String::new(),
        appearance: Appearance::default(),
        layout_tables: 0,
    };
    let mut budget = 20000;
    page.html = render(
        &dom(html).document,
        &mut Vec::new(),
        &rules,
        &mut page,
        &mut budget,
    );
    page
}
fn render(
    node: &Handle,
    ancestors: &mut Vec<Handle>,
    rules: &[Rule],
    page: &mut Page,
    budget: &mut usize,
) -> String {
    if ancestors.len() > 64 || *budget == 0 {
        return String::new();
    }
    *budget -= 1;
    if let NodeData::Text { contents } = &node.data {
        return escape(&contents.borrow());
    }
    let name = tag(node);
    if matches!(
        name,
        "script" | "style" | "head" | "iframe" | "object" | "embed"
    ) {
        return String::new();
    }
    let props = properties(node, ancestors, rules);
    if props.get("display").is_some_and(|s| s == "none") || attr(node, "hidden").is_some() {
        return String::new();
    }
    if name == "html" || name == "body" {
        if let Some(color) =
            background(&props).or_else(|| attr(node, "bgcolor").and_then(|s| css::color(&s)))
        {
            page.appearance.background = color;
        }
        if let Some(color) = props
            .get("color")
            .and_then(|s| css::color(s))
            .or_else(|| attr(node, "text").and_then(|s| css::color(&s)))
        {
            page.appearance.foreground = color;
        }
        if let Some(font) = props.get("font-family") {
            let font = font.to_ascii_lowercase();
            page.appearance.font = if font.contains("mono") || font.contains("courier") {
                "mono"
            } else if font.contains("sans") || font.contains("arial") || font.contains("helvetica")
            {
                "sans"
            } else {
                "serif"
            };
        }
    }
    ancestors.push(node.clone());
    let children = node.children.borrow();
    let elements: Vec<_> = children.iter().filter(|n| !tag(n).is_empty()).collect();
    let display = props.get("display").map(String::as_str).unwrap_or("");
    let row = matches!(display, "flex" | "inline-flex")
        && !props
            .get("flex-direction")
            .is_some_and(|s| s.starts_with("column"));
    let grid = matches!(display, "grid" | "inline-grid");
    let floats = elements.iter().any(|n| {
        properties(n, ancestors, rules)
            .get("float")
            .is_some_and(|s| s == "left" || s == "right")
    });
    let layout = (row || grid || floats)
        && elements.len() > 1
        && !matches!(name, "table" | "tr" | "thead" | "tbody" | "tfoot");
    let mut inner = String::new();
    if layout {
        page.layout_tables += 1;
        let columns = if grid {
            props
                .get("grid-template-columns")
                .map(|s| {
                    if let Some(s) = s.strip_prefix("repeat(") {
                        s.split(',')
                            .next()
                            .and_then(|v| v.trim().parse::<usize>().ok())
                            .unwrap_or(2)
                    } else {
                        s.split_whitespace().count()
                    }
                })
                .unwrap_or(2)
                .clamp(1, 4)
        } else {
            elements.len().clamp(1, 4)
        };
        let weights: Vec<f32> = if grid {
            props
                .get("grid-template-columns")
                .map(|s| {
                    s.split_whitespace()
                        .map(|part| {
                            part.strip_suffix("fr")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(1.)
                        })
                        .collect()
                })
                .filter(|v: &Vec<f32>| v.len() == columns)
                .unwrap_or_else(|| vec![1.; columns])
        } else {
            elements
                .iter()
                .take(columns)
                .map(|child| {
                    let style = properties(child, ancestors, rules);
                    style
                        .get("width")
                        .and_then(|s| s.strip_suffix('%'))
                        .and_then(|s| s.parse::<f32>().ok())
                        .map(|v| v / 25.)
                        .unwrap_or(if matches!(tag(child), "aside" | "nav") {
                            1.
                        } else {
                            3.
                        })
                })
                .collect()
        };
        let widths = weights
            .iter()
            .map(|v| {
                if v.is_finite() && *v > 0. {
                    v.to_string()
                } else {
                    "1".into()
                }
            })
            .collect::<Vec<_>>()
            .join(",");
        inner.push_str(&format!(
            "<table data-vibe-layout=\"true\" data-vibe-widths=\"{widths}\" border=\"0\"><tr>"
        ));
        let mut cell = 0;
        for child in children.iter() {
            if tag(child).is_empty() && text(child).trim().is_empty() {
                continue;
            }
            let content = render(child, ancestors, rules, page, budget);
            if content.trim().is_empty() {
                continue;
            }
            if cell > 0 && cell % columns == 0 {
                inner.push_str("</tr><tr>");
            }
            inner.push_str("<td>");
            inner.push_str(&content);
            inner.push_str("</td>");
            cell += 1;
        }
        inner.push_str("</tr></table>");
    } else {
        for child in children.iter() {
            inner.push_str(&render(child, ancestors, rules, page, budget));
        }
    }
    ancestors.pop();
    if name.is_empty() {
        return inner;
    }
    let mut out = format!("<{name}");
    if let NodeData::Element { attrs, .. } = &node.data {
        for a in attrs.borrow().iter() {
            let key = a.name.local.as_ref();
            if key == "style" || key.starts_with("on") {
                continue;
            }
            out.push_str(&format!(" {key}=\"{}\"", escape(&a.value)));
        }
    }
    out.push('>');
    out.push_str(&inner);
    if !matches!(
        name,
        "img"
            | "br"
            | "hr"
            | "meta"
            | "link"
            | "input"
            | "source"
            | "wbr"
            | "area"
            | "base"
            | "col"
            | "embed"
            | "param"
            | "track"
    ) {
        out.push_str(&format!("</{name}>"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noscript_is_parsed_as_markup_without_leaking_iframe_source() {
        let page = convert(
            "<body><noscript><iframe src='https://example.test/tracker'></iframe><p>Static fallback</p></noscript></body>",
            &[],
        );
        assert!(page.html.contains("Static fallback"));
        assert!(!page.html.contains("iframe"));
        assert!(!page.html.contains("tracker"));
    }
    #[test]
    fn defaults_and_css_cascade_preserve_body_appearance() {
        assert_eq!(
            convert("<p>plain</p>", &[]).appearance.background,
            DEFAULT_BACKGROUND
        );
        let html =
            "<body id='page' class='warm' bgcolor='red' style='background-color:#fff'>Text</body>";
        let page=convert(html,&["body {background:blue} #page {background:rgb(10, 20, 30) !important; color: white}".into()]);
        assert_eq!(page.appearance.background, [10, 20, 30]);
        assert_eq!(page.appearance.foreground, [255; 3]);
        let page = convert(
            "<body>hello</body>",
            &["body {background-color:red; background:#abc}".into()],
        );
        assert_eq!(page.appearance.background, [170, 187, 204]);
        assert_eq!(css::color("#éa"), None);
    }
    #[test]
    fn sheets_keep_document_order_and_skip_print_or_disabled() {
        let sources = stylesheets(
            "<link rel='stylesheet' href='one.css'><style>body{color:red}</style><link rel='stylesheet' media='print' href='print.css'><link rel='stylesheet' disabled href='off.css'>",
        );
        assert_eq!(sources.len(), 2);
        assert!(matches!(&sources[0],StyleSource::External(s) if s=="one.css"));
        assert!(matches!(&sources[1], StyleSource::Inline(_)));
    }
    #[test]
    fn nested_grid_flex_float_and_fallback_preserve_content() {
        let html = "<main class='row'><aside style='float:left'>Menu</aside><section class='grid'><article><a href='next'>One</a></article><article><img src='pic.png' alt='Photo'></article><article>Three</article></section></main><p hidden>secret</p><script>bad()</script>";
        let page = convert(
            html,
            &[".row{display:flex}.grid{display:grid;grid-template-columns:repeat(2,1fr)}".into()],
        );
        assert_eq!(page.layout_tables, 2);
        assert!(page.html.contains("href=\"next\""));
        assert!(page.html.contains("src=\"pic.png\""));
        assert!(!page.html.contains("secret"));
        assert!(!page.html.contains("bad()"));
        assert!(page.html.contains("Three"));
        let column = convert(
            "<div class='column'><p>First</p><p>Second</p></div>",
            &[".column{display:flex;flex-direction:column}".into()],
        );
        assert_eq!(column.layout_tables, 0);
        assert!(column.html.find("First") < column.html.find("Second"));
    }
    #[test]
    fn selectors_and_unsupported_at_rules_do_not_match_accidentally() {
        let page=convert("<body><main><div class='cards'><p>A</p><p>B</p></div></main></body>",&["body main .cards {display:flex} @media print {body{background:red}} body:hover {background:blue}".into()]);
        assert_eq!(page.layout_tables, 1);
        assert_eq!(page.appearance.background, DEFAULT_BACKGROUND);
    }
}
