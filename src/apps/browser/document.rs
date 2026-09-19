//! Parsed Markdown is retained; egui reflows it at the current window width.
use bevy_egui::egui::*;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Clone, Default)]
pub(super) struct Span {
    pub(super) text: String,
    link: Option<String>,
    strong: bool,
    italic: bool,
    code: bool,
    image: Option<String>,
    nested: Option<Box<Document>>,
}
#[derive(Clone, Default)]
pub(super) struct Block {
    pub(super) spans: Vec<Span>,
    pub(super) heading: bool,
    pub(super) strong: bool,
    pub(super) alignment: Option<Align>,
    table: Option<super::tables::Table>,
}
impl Block {
    pub(super) fn preferred_width(&self, zoom: f32) -> f32 {
        let chars: usize = self.spans.iter().map(|s| s.text.chars().count()).sum();
        let visual = self
            .spans
            .iter()
            .any(|s| s.image.is_some() || s.nested.is_some());
        (if visual {
            220_f32
        } else {
            (chars as f32).sqrt() * 24.
        })
        .clamp(80., 360.)
            * zoom
    }
}
#[derive(Clone)]
pub struct Document {
    pub url: String,
    pub markdown: String,
    pub appearance: retro_page::Appearance,
    blocks: Vec<Block>,
}
impl Document {
    pub fn new(url: String, markdown: String) -> Self {
        Self::parse(url, markdown, 0)
    }
    fn parse(url: String, markdown: String, depth: usize) -> Self {
        let mut blocks = Vec::new();
        let mut block = Block::default();
        let (mut strong, mut italic, mut code) = (false, false, false);
        let mut link = None;
        let mut image: Option<Span> = None;
        let mut table: Option<super::tables::Table> = None;
        let mut row = Vec::new();
        let mut layout = false;
        let mut legacy = false;
        let mut layout_widths = Vec::new();
        for event in Parser::new_ext(&markdown, Options::ENABLE_TABLES) {
            let inline_code = matches!(&event, Event::Code(_));
            match event {
                Event::Html(ref html) | Event::InlineHtml(ref html)
                    if html.trim().starts_with("<!--vibe-layout:")
                        || html.trim().starts_with("<!--vibe-legacy:") =>
                {
                    layout = true;
                    legacy = html.trim().starts_with("<!--vibe-legacy:");
                    layout_widths = html
                        .trim()
                        .strip_prefix(if legacy {
                            "<!--vibe-legacy:"
                        } else {
                            "<!--vibe-layout:"
                        })
                        .and_then(|s| s.strip_suffix("-->"))
                        .unwrap_or("")
                        .split(',')
                        .take(64)
                        .filter_map(|s| s.parse::<f32>().ok())
                        .filter(|v| v.is_finite() && *v > 0.)
                        .collect();
                }
                Event::Start(Tag::Table(alignment)) => {
                    if !block.spans.is_empty() {
                        blocks.push(std::mem::take(&mut block));
                    }
                    table = Some(super::tables::Table {
                        alignment,
                        layout: std::mem::take(&mut layout),
                        legacy: std::mem::take(&mut legacy),
                        weights: std::mem::take(&mut layout_widths),
                        rows: Vec::new(),
                    });
                }
                Event::End(TagEnd::TableCell) => row.push(std::mem::take(&mut block)),
                Event::End(TagEnd::TableHead | TagEnd::TableRow) => {
                    if let Some(table) = &mut table {
                        table.rows.push(std::mem::take(&mut row));
                    }
                }
                Event::End(TagEnd::Table) => blocks.push(Block {
                    table: table.take(),
                    ..Default::default()
                }),
                Event::InlineHtml(ref html) | Event::Html(ref html)
                    if html.trim().starts_with("<!--vibe-table:") =>
                {
                    use base64::Engine;
                    let encoded = html
                        .trim()
                        .strip_prefix("<!--vibe-table:")
                        .and_then(|s| s.strip_suffix("-->"));
                    if depth < 8
                        && let Some(encoded) = encoded
                        && encoded.len() <= 2_000_000
                        && let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(encoded)
                        && let Ok(markdown) = String::from_utf8(bytes)
                    {
                        block.spans.push(Span {
                            nested: Some(Box::new(Self::parse(url.clone(), markdown, depth + 1))),
                            ..Default::default()
                        });
                    }
                }
                Event::InlineHtml(ref html) if html.trim().starts_with("<br") => {
                    block.spans.push(Span {
                        text: "\n".into(),
                        ..Default::default()
                    })
                }
                Event::Start(Tag::Image { dest_url, .. }) => {
                    image = Some(Span {
                        image: Some(dest_url.into_string()),
                        link: link.clone(),
                        ..Default::default()
                    })
                }
                Event::End(TagEnd::Image) => {
                    if let Some(image) = image.take() {
                        block.spans.push(image);
                    }
                }
                Event::Text(text) | Event::Code(text) if image.is_some() => {
                    if let Some(image) = &mut image {
                        image.text.push_str(&text);
                    }
                }
                Event::Start(Tag::Strong) => strong = true,
                Event::End(TagEnd::Strong) => strong = false,
                Event::Start(Tag::Emphasis) => italic = true,
                Event::End(TagEnd::Emphasis) => italic = false,
                Event::Start(Tag::CodeBlock(_)) => code = true,
                Event::End(TagEnd::CodeBlock) => {
                    code = false;
                    blocks.push(std::mem::take(&mut block));
                }
                Event::Start(Tag::Heading { .. }) => block.heading = true,
                Event::Start(Tag::Link { dest_url, .. }) => link = Some(dest_url.into_string()),
                Event::End(TagEnd::Link) => link = None,
                Event::Start(Tag::Item) => block.spans.push(Span {
                    text: "• ".into(),
                    ..Default::default()
                }),
                Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item) => {
                    if !block.spans.is_empty() {
                        blocks.push(std::mem::take(&mut block));
                    }
                }
                Event::Text(text) | Event::Code(text) => block.spans.push(Span {
                    text: text.into_string(),
                    link: link.clone(),
                    strong,
                    italic,
                    code: code || inline_code,
                    image: None,
                    nested: None,
                }),
                Event::SoftBreak | Event::HardBreak => block.spans.push(Span {
                    text: " ".into(),
                    ..Default::default()
                }),
                Event::Rule => blocks.push(Block {
                    spans: vec![Span {
                        text: "────────────────".into(),
                        ..Default::default()
                    }],
                    heading: false,
                    strong: false,
                    alignment: None,
                    table: None,
                }),
                _ => {}
            }
        }
        if !block.spans.is_empty() {
            blocks.push(block);
        }
        Self {
            url,
            markdown,
            appearance: Default::default(),
            blocks,
        }
    }
    pub fn show(
        &self,
        ui: &mut Ui,
        zoom: f32,
        images: &mut super::images::Images,
    ) -> Option<String> {
        ui.visuals_mut().override_text_color = Some(Color32::from_rgb(
            self.appearance.foreground[0],
            self.appearance.foreground[1],
            self.appearance.foreground[2],
        ));
        ui.style_mut().override_font_id = Some(FontId::new(
            16. * zoom,
            FontFamily::Name(self.appearance.font.into()),
        ));
        self.show_inherited(ui, zoom, images)
    }
    fn show_inherited(
        &self,
        ui: &mut Ui,
        zoom: f32,
        images: &mut super::images::Images,
    ) -> Option<String> {
        let mut clicked = None;
        for (index, block) in self.blocks.iter().enumerate() {
            if let Some(table) = &block.table {
                if let Some(link) = table.show(
                    ui,
                    (&self.url, &self.markdown, index),
                    &self.url,
                    zoom,
                    images,
                ) {
                    clicked = Some(link);
                }
            } else if let Some(link) = show_block(ui, block, &self.url, zoom, images) {
                clicked = Some(link);
            }
            ui.add_space(8. * zoom);
        }
        clicked
    }
}

pub(super) fn show_block(
    ui: &mut Ui,
    block: &Block,
    url: &str,
    zoom: f32,
    images: &mut super::images::Images,
) -> Option<String> {
    let mut clicked = None;
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), ui.spacing().interact_size.y),
        Layout::left_to_right(Align::Min)
            .with_main_wrap(true)
            .with_main_align(block.alignment.unwrap_or(Align::Min)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.;
            for span in &block.spans {
                if let Some(nested) = &span.nested {
                    ui.allocate_ui_with_layout(
                        vec2(ui.available_width(), 0.),
                        Layout::top_down(Align::Min),
                        |ui| {
                            if let Some(link) = nested.show_inherited(ui, zoom, images) {
                                clicked = Some(link);
                            }
                        },
                    );
                    continue;
                }
                if let Some(source) = &span.image {
                    if images
                        .show(ui, url, source, &span.text, zoom, span.link.is_some())
                        .clicked()
                    {
                        clicked = span.link.clone();
                    }
                    continue;
                }
                let mut text = RichText::new(&span.text)
                    .size(if block.heading { 22. } else { 16. } * zoom)
                    .family(
                        ui.style()
                            .override_font_id
                            .as_ref()
                            .map(|font| font.family.clone())
                            .unwrap_or(FontFamily::Name("serif".into())),
                    )
                    .color(ui.visuals().override_text_color.unwrap_or(Color32::BLACK));
                if span.strong || block.heading || block.strong {
                    text = text.strong();
                }
                if span.italic {
                    text = text.italics();
                }
                if span.code {
                    text = text.family(FontFamily::Name("mono".into()));
                }
                if let Some(link) = &span.link {
                    let response = ui.add(
                        Label::new(text.color(Color32::from_rgb(0, 0, 238)).underline())
                            .wrap()
                            .sense(Sense::click()),
                    );
                    if response.clicked() {
                        clicked = Some(link.clone());
                    }
                    response.on_hover_text(link);
                } else {
                    ui.add(Label::new(text).wrap());
                }
            }
        },
    );
    clicked
}

pub fn home() -> Document {
    Document::new("about:home".into(), "# Vibe IRIX Internet\n\nEnter a web address in **Location** and press Enter. Navigator fetches the page and displays a readable Markdown version. Links open here.\n\n### Explore the Web\n\n- [Example Domain](https://example.com)\n- [Wikipedia](https://en.wikipedia.org/wiki/Silicon_Graphics)\n- [SGI history](http://www.sgistuff.net/)\n\n### Reading pages\n\nUse Back, Forward, Reload and Stop to navigate. Resize the window to reflow the page, or use View or the bottom −/+ controls to change text size. Touch-drag or use the scrollbar to read longer pages.\n\nScripts are never executed. Interactive forms, video and pages that need TypeScript are not supported.\n".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn html_images_keep_source_alt_and_enclosing_link() {
        let page = super::super::backend::convert(
            "https://example.com/docs/page".into(),
            "<p>Before <a href='/next'><img src='../photo.png' alt='A photo'></a> after</p>",
        )
        .unwrap();
        let spans: Vec<_> = page.blocks.iter().flat_map(|block| &block.spans).collect();
        let image = spans.iter().find(|span| span.image.is_some()).unwrap();
        assert_eq!(image.image.as_deref(), Some("../photo.png"));
        assert_eq!(image.text, "A photo");
        assert_eq!(image.link.as_deref(), Some("/next"));
        assert!(
            spans
                .iter()
                .any(|span| span.text.contains("after") && span.link.is_none())
        );
    }
}

#[cfg(test)]
mod table_tests {
    use super::*;
    #[test]
    fn headerless_layouts_keep_first_row_and_merged_cell_positions() {
        let page=super::super::backend::convert("https://example.com/".into(),"<table><tr><td rowspan='2'>Left</td><td><a href='/a'>Right</a></td></tr><tr><td>Below</td></tr></table>").unwrap();
        let table = page.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
        assert_eq!(table.alignment.len(), 2);
        assert_eq!(table.rows.len(), 3);
        assert!(table.rows[0].iter().all(|c| c.spans.is_empty()));
        assert_eq!(table.rows[1][0].spans[0].text, "Left");
        assert_eq!(table.rows[1][1].spans[0].link.as_deref(), Some("/a"));
        assert!(table.rows[2][0].spans.is_empty());
        assert_eq!(table.rows[2][1].spans[0].text, "Below");
    }
    #[test]
    fn markdown_tables_keep_alignment_and_cell_images() {
        let page = Document::new(
            "https://example.com".into(),
            "| Name | Picture |\n| :--- | ---: |\n| Test | ![logo](logo.png) |".into(),
        );
        let table = page.blocks[0].table.as_ref().unwrap();
        assert_eq!(table.alignment[1], pulldown_cmark::Alignment::Right);
        assert_eq!(table.rows[1][1].spans[0].image.as_deref(), Some("logo.png"));
    }
}

#[cfg(test)]
mod nested_tests {
    #[test]
    fn nested_tables_keep_links_images_and_column_alignment() {
        let page=super::super::backend::convert("https://example.com".into(),
            "<table><tr><td>Sidebar</td><td><table><tr><th align='right'>Value</th><th>Image</th></tr><tr><td><a href='/next'>42</a></td><td><img src='x.png' alt='X'></td></tr></table></td></tr></table>").unwrap();
        let outer = page.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
        let inner = outer.rows[1][1]
            .spans
            .iter()
            .find_map(|s| s.nested.as_ref())
            .unwrap();
        let table = inner.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
        assert_eq!(table.alignment[0], pulldown_cmark::Alignment::Right);
        assert_eq!(table.rows[1][0].spans[0].link.as_deref(), Some("/next"));
        assert_eq!(table.rows[1][1].spans[0].image.as_deref(), Some("x.png"));
    }
}

#[cfg(test)]
mod live_site_regressions {
    #[test]
    fn borderless_legacy_tables_drop_empty_decoration_columns() {
        let page=super::super::backend::convert("https://example.test".into(),
            "<table border='0'><tr><td>1.</td><td><div></div></td><td><a href='/story'>A sufficiently long story title</a></td></tr><tr><td colspan='2'></td><td>Discussion metadata</td></tr></table>").unwrap();
        let table = page.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
        assert!(table.layout && table.legacy);
        assert_eq!(table.alignment.len(), 2);
        assert!(table.weights[1] > table.weights[0] * 3.);
        assert_eq!(table.rows[1][1].spans[0].link.as_deref(), Some("/story"));
        assert_eq!(table.rows[2][1].spans[0].text, "Discussion metadata");
    }
    #[test]
    fn script_only_responses_explain_missing_content() {
        let page = super::super::backend::convert(
            "https://example.test".into(),
            "<html><body><script>loadFeed()</script><form><input></form></body></html>",
        )
        .unwrap();
        assert!(page.markdown.contains("No readable page content"));
        assert!(!page.markdown.contains("loadFeed"));
        let page = super::super::backend::convert(
            "https://example.test/login".into(),
            "<a href='#main'>Skip to main content</a><script>login()</script>",
        )
        .unwrap();
        assert!(page.markdown.contains("Limited static content"));
    }
}
