use super::*;
use crate::showcase::{Document, Item, Kind, Page};
mod canvas;
pub(super) mod gizmo;
#[derive(Clone)]
struct Tools {
    kind: Option<Kind>,
    color: [u8; 3],
    text: String,
    selected: Option<usize>,
    start: Option<Pos2>,
    undo: Vec<Document>,
    zoom: f32,
}
impl Default for Tools {
    fn default() -> Self {
        Self {
            kind: None,
            color: [80, 70, 175],
            text: "Text".into(),
            selected: None,
            start: None,
            undo: Vec::new(),
            zoom: 0.65,
        }
    }
}
impl Tools {
    fn remember(&mut self, doc: &Document) {
        if self.undo.len() >= 32 {
            self.undo.remove(0);
        }
        self.undo.push(doc.clone());
    }
}
pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow, d: &mut Desktop, actions: &mut Vec<Action>) {
    let mut document = w.showcase.take().unwrap_or_default();
    let id = Id::new(("showcase", w.id));
    let mut tools = ui
        .data(|data| data.get_temp::<Tools>(id))
        .unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Gizmos").clicked() {
            actions.push(Action::ShowcaseTools(w.id));
        }
        if button(ui, "Save").clicked() {
            save_document(w, d, &document);
        }
        if button(ui, "Export SVG").clicked() {
            let path = d
                .system
                .new_document(&format!("Showcase-page-{}.svg", document.current + 1));
            match d.system.write(&path, &document.svg()) {
                Ok(()) => actions.push(Action::OpenFile(path)),
                Err(error) => w.status = error,
            }
        }
        if button(ui, "Undo").clicked()
            && let Some(previous) = tools.undo.pop()
        {
            document = previous;
            tools.selected = None;
            w.dirty = true;
        }
        if button(ui, "Delete").clicked()
            && let Some(index) = tools.selected.take()
            && index < document.pages[document.current].items.len()
        {
            tools.remember(&document);
            document.pages[document.current].items.remove(index);
            w.dirty = true;
        }
    });
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Previous").clicked() {
            document.current = document.current.saturating_sub(1);
            tools.selected = None;
        }
        if button(ui, "Next").clicked() {
            document.current = (document.current + 1).min(document.pages.len() - 1);
            tools.selected = None;
        }
        if button(ui, "Add page").clicked() && document.pages.len() < 100 {
            tools.remember(&document);
            document.pages.push(Page::default());
            document.current = document.pages.len() - 1;
            tools.selected = None;
            w.dirty = true;
        }
        ui.label(format!(
            "Page {} of {}",
            document.current + 1,
            document.pages.len()
        ));
    });
    ui.horizontal(|ui| {
        ui.label("File:");
        ui.add(crate::widgets::text_box(
            TextEdit::singleline(&mut w.path).desired_width(ui.available_width()),
        ));
    });
    let height = (ui.available_height() - status_height(ui) - ui.spacing().item_spacing.y).max(60.);
    let (page_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let mut page_ui = ui.new_child(UiBuilder::new().id_salt("page").max_rect(page_rect));
    page_ui.set_clip_rect(page_rect.intersect(ui.clip_rect()));
    canvas::show(&mut page_ui, &mut document, &mut tools, &mut w.dirty);
    status_line(ui, if w.dirty { "Modified" } else { &w.status });
    ui.data_mut(|data| data.insert_temp(id, tools));
    w.showcase = Some(document);
}
fn save_document(w: &mut ShellWindow, d: &mut Desktop, document: &Document) {
    let result = serde_json::to_string_pretty(document)
        .map_err(|e| e.to_string())
        .and_then(|json| d.system.write(&w.path, &json));
    match result {
        Ok(()) => {
            w.dirty = false;
            w.status = "Saved Showcase document".into();
        }
        Err(error) => w.status = error,
    }
}
pub(crate) fn save(w: &mut ShellWindow, d: &mut Desktop) {
    if let Some(document) = w.showcase.take() {
        save_document(w, d, &document);
        w.showcase = Some(document);
    }
}
