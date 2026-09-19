//! Preserve HTML table geometry, including headerless tables used for old page layouts.
use htmd::{
    Element,
    element_handler::{HandlerResult, Handlers},
};
use markup5ever_rcdom::{Node, NodeData};
use std::rc::Rc;
fn tag(node: &Node) -> &str {
    match &node.data {
        NodeData::Element { name, .. } => name.local.as_ref(),
        _ => "",
    }
}
fn span(node: &Node, name: &str) -> usize {
    match &node.data {
        NodeData::Element { attrs, .. } => attrs
            .borrow()
            .iter()
            .find(|a| a.name.local.as_ref() == name)
            .and_then(|a| a.value.parse().ok())
            .unwrap_or(1)
            .clamp(1, 64),
        _ => 1,
    }
}
fn rows(node: &Rc<Node>, out: &mut Vec<Rc<Node>>) {
    for child in node.children.borrow().iter() {
        match tag(child) {
            "tr" => out.push(child.clone()),
            "thead" | "tbody" | "tfoot" => rows(child, out),
            _ => {}
        }
    }
}
pub(super) fn convert(handlers: &dyn Handlers, element: Element) -> Option<HandlerResult> {
    let nesting = table_depth(element.node);
    if nesting >= 8 {
        return Some("[Nested table depth limit]".into());
    }
    let mut source = Vec::new();
    rows(element.node, &mut source);
    if source.is_empty() {
        return handlers.fallback(element);
    }
    let legacy_layout = if let NodeData::Element { attrs, .. } = &element.node.data {
        let attrs = attrs.borrow();
        attrs
            .iter()
            .any(|a| a.name.local.as_ref() == "border" && a.value.as_ref() == "0")
            && !attrs
                .iter()
                .any(|a| a.name.local.as_ref() == "data-vibe-layout")
    } else {
        false
    };
    let mut preferred = [24_f32; 64];
    let mut output = Vec::<Vec<String>>::new();
    let mut occupied = [0usize; 64];
    let mut header = false;
    let mut alignment = [""; 64];
    for row in source.iter().take(512) {
        let mut cells = vec![String::new(); 64];
        let mut col = 0;
        for cell in row
            .children
            .borrow()
            .iter()
            .filter(|n| matches!(tag(n), "td" | "th"))
        {
            while col < 64 && occupied[col] > 0 {
                col += 1;
            }
            if col == 64 {
                break;
            }
            if output.is_empty() && tag(cell) == "th" {
                header = true;
            }
            let width = span(cell, "colspan").min(64 - col);
            // Find an unbroken free range: a colspan may straddle prior rowspans.
            while col + width <= 64 && occupied[col..col + width].iter().any(|n| *n > 0) {
                col += 1;
            }
            if col + width > 64 {
                break;
            }
            if let NodeData::Element { attrs, .. } = &cell.data {
                for attribute in attrs
                    .borrow()
                    .iter()
                    .filter(|a| a.name.local.as_ref() == "align")
                {
                    alignment[col] = match attribute.value.as_ref() {
                        "center" => ":---:",
                        "right" => "---:",
                        "left" => ":---",
                        _ => "",
                    };
                }
            }
            let text = handlers.walk_children(cell).content;
            if legacy_layout && width == 1 {
                preferred[col] = preferred[col]
                    .max((visible_characters(cell, 0) as f32 * 7. + 12.).clamp(24., 900.));
            }
            cells[col] = text
                .trim()
                .replace('|', "\\|")
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|line| {
                    if line.starts_with('#') {
                        format!("**{}**", line.trim_start_matches('#').trim())
                    } else {
                        line.to_owned()
                    }
                })
                .collect::<Vec<_>>()
                .join(" <br> ");

            for item in &mut occupied[col..col + width] {
                *item = span(cell, "rowspan");
            }
            col += width;
        }
        let width = occupied
            .iter()
            .rposition(|n| *n > 0)
            .map_or(col, |i| (i + 1).max(col));
        cells.truncate(width);
        output.push(cells);
        for item in &mut occupied {
            *item = item.saturating_sub(1);
        }
    }
    let mut columns = output.iter().map(Vec::len).max().unwrap_or(0);
    let mut legacy_widths = Vec::new();
    if legacy_layout {
        let keep: Vec<_> = (0..columns)
            .filter(|col| {
                output
                    .iter()
                    .any(|row| row.get(*col).is_some_and(|s| !s.trim().is_empty()))
            })
            .collect();
        for row in &mut output {
            *row = keep
                .iter()
                .map(|col| row.get(*col).cloned().unwrap_or_default())
                .collect();
        }
        let old_alignment = alignment;
        for (index, col) in keep.iter().enumerate() {
            alignment[index] = old_alignment[*col];
            legacy_widths.push(preferred[*col].to_string());
        }
        columns = keep.len();
    }
    if columns == 0 {
        return handlers.fallback(element);
    }
    let mut markdown = String::from("\n\n");
    for caption in element
        .node
        .children
        .borrow()
        .iter()
        .filter(|n| tag(n) == "caption")
    {
        markdown.push_str(&handlers.walk_children(caption).content);
        markdown.push_str("\n\n");
    }
    if !header {
        output.insert(0, vec![String::new(); columns]);
    }
    for (i, row) in output.iter().enumerate() {
        markdown.push('|');
        for col in 0..columns {
            markdown.push(' ');
            markdown.push_str(row.get(col).map(String::as_str).unwrap_or(""));
            markdown.push_str(" |");
        }
        markdown.push('\n');
        if i == 0 {
            markdown.push('|');
            for align in alignment.iter().take(columns) {
                markdown.push(' ');
                markdown.push_str(if align.is_empty() { "---" } else { align });
                markdown.push_str(" |");
            }
            markdown.push('\n');
        }
    }
    markdown.push('\n');
    if let NodeData::Element { attrs, .. } = &element.node.data
        && attrs
            .borrow()
            .iter()
            .any(|a| a.name.local.as_ref() == "data-vibe-layout")
    {
        let widths = attrs
            .borrow()
            .iter()
            .find(|a| a.name.local.as_ref() == "data-vibe-widths")
            .map(|a| a.value.to_string())
            .unwrap_or_default();
        markdown = format!("\n\n<!--vibe-layout:{widths}-->\n\n{markdown}");
    }
    if legacy_layout {
        markdown = format!(
            "\n\n<!--vibe-legacy:{}-->\n\n{markdown}",
            legacy_widths.join(",")
        );
    }
    if nesting > 0 {
        use base64::Engine;
        let encoded = base64::engine::general_purpose::STANDARD.encode(markdown);
        Some(format!(" <!--vibe-table:{encoded}--> ").into())
    } else {
        Some(markdown.into())
    }
}

// RcDom's parent link uses Cell; restore it immediately after upgrading.
fn table_depth(node: &Node) -> usize {
    let weak = node.parent.take();
    let mut parent = weak.as_ref().and_then(std::rc::Weak::upgrade);
    node.parent.set(weak);
    let mut count = 0;
    while let Some(node) = parent {
        if tag(&node) == "table" {
            count += 1;
        }
        let weak = node.parent.take();
        parent = weak.as_ref().and_then(std::rc::Weak::upgrade);
        node.parent.set(weak);
    }
    count
}

fn visible_characters(node: &Node, depth: usize) -> usize {
    if depth > 32 {
        return 0;
    }
    match &node.data {
        NodeData::Text { contents } => contents.borrow().trim().chars().count(),
        _ => node
            .children
            .borrow()
            .iter()
            .map(|child| visible_characters(child, depth + 1))
            .sum(),
    }
}
