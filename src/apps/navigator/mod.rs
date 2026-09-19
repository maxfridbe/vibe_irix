//! FSN-style navigation over the shared virtual filesystem.
use super::*;
mod scene;

use crate::fsn::Camera;
mod scan;
#[derive(Clone, Default)]
struct ViewState {
    camera: Camera,
    displayed: Camera,
    path: String,
    orbit: bool,
    freeze_until: f64,
    fly: bool,
    fit: bool,
}
#[derive(Clone)]
struct Entry {
    path: String,
    directory: bool,
    bytes: usize,
    modified: Option<u64>,
}
impl Entry {
    fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }
}

pub(super) fn show(ui: &mut Ui, w: &mut ShellWindow, d: &mut Desktop, actions: &mut Vec<Action>) {
    let state_id = ui.id().with("fsn-state");
    let state = ui.data_mut(|data| data.get_temp::<ViewState>(state_id).unwrap_or_default());
    w.fsn.sanitize();
    let mut state = state;
    if state.path.is_empty() {
        state.camera = w.fsn.camera.clone();
        state.orbit = w.fsn.orbit;
        state.displayed = state.camera.clone();
        state.path = w.path.clone();
    }
    let mut refresh = false;
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Refresh").clicked() {
            refresh = true;
        }
        if button(ui, "Root").clicked() {
            navigate(w, "/".into());
        }
        if button(ui, "Up").clicked() {
            navigate(w, normalize(&w.path, ".."));
        }
        if button(ui, "Back").clicked()
            && let Some(path) = w.history.pop()
        {
            w.path = path;
            w.selected = None;
            w.input.clear();
        }
        if button(ui, "Open in Directory View").clicked() {
            actions.push(Action::OpenDir(w.path.clone()));
        }
    });
    ui.label(RichText::new("Fsn: a 3D File System Navigator").strong());
    ui.label(&w.path);
    let wide = ui.available_width() >= 560.;
    if !wide {
        ui.collapsing("View and search", |ui| {
            ScrollArea::vertical()
                .max_height(140.)
                .show(ui, |ui| controls(ui, w, &mut state));
        });
    }
    let shared = ui.data_mut(|data| {
        data.get_temp_mut_or_default::<scan::Shared>(state_id.with("scan"))
            .clone()
    });
    let (entries, scan_status) = {
        let mut scan = shared.lock().unwrap_or_else(|e| e.into_inner());
        scan.update(&d.system, &w.path, w.fsn.recursive, refresh, ui.ctx());
        let cutoff = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
            .saturating_sub(w.fsn.recent_days as u64 * 86400);
        let query = w.input.to_lowercase();
        let entries = scan
            .entries
            .iter()
            .filter(|entry| {
                entry.path.to_lowercase().contains(&query)
                    && (!w.fsn.directories_only || entry.directory)
                    && (entry.directory || entry.bytes as u64 >= w.fsn.minimum_bytes)
                    && (w.fsn.recent_days == 0 || entry.modified.is_none_or(|time| time >= cutoff))
            })
            .cloned()
            .collect::<Vec<_>>();
        (entries, scan.status.clone())
    };
    let height =
        (ui.available_height() - 2. * status_height(ui) - 2. * ui.spacing().item_spacing.y).max(1.);
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let sidebar = if wide { 205. } else { 0. };
    if wide {
        let rect = Rect::from_min_size(outer.min, vec2(sidebar - 6., height));
        let mut child = ui.new_child(UiBuilder::new().id_salt("fsn-controls").max_rect(rect));
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        ScrollArea::vertical().show(&mut child, |ui| controls(ui, w, &mut state));
    }
    let rect = Rect::from_min_max(outer.min + vec2(sidebar, 0.), outer.max);
    let mut view = ui.new_child(UiBuilder::new().id_salt("fsn-view").max_rect(rect));
    view.set_clip_rect(rect.intersect(ui.clip_rect()));
    scene::show(&mut view, rect, &entries, w, &mut state, actions);
    w.fsn.camera = state.camera.clone();
    w.fsn.orbit = state.orbit;
    status_line(ui, scan_status);
    status_line(
        ui,
        w.selected
            .as_deref()
            .unwrap_or("Drag ground to pan • Shift-drag to orbit • wheel to move closer"),
    );
    ui.data_mut(|data| data.insert_temp(state_id, state));
}

fn controls(ui: &mut Ui, w: &mut ShellWindow, state: &mut ViewState) {
    ui.horizontal_wrapped(|ui| {
        if button(ui, "Reset view").clicked() {
            state.camera = Camera::default();
        }
        if button(ui, "Fit all").clicked() {
            state.fit = true;
        }
        if button(ui, "Bird's eye").clicked() {
            state.camera.tilt = 1.35;
        }
        if button(ui, "Front view").clicked() {
            state.camera.tilt = 0.3;
        }
    });
    ui.horizontal(|ui| {
        camera_axis(ui, "Tilt", &mut state.camera.tilt, 0.25..=1.4);
        camera_axis(ui, "Height", &mut state.camera.zoom, 0.02..=2.);
    });
    checkbox(ui, &mut state.orbit, "Orbit drag");
    ui.label("Arrow keys walk the plane");
    ui.label("Search name:");
    ui.add(crate::widgets::text_box(
        TextEdit::singleline(&mut w.input).desired_width(ui.available_width()),
    ));
    if button(ui, "Clear search").clicked() {
        w.input.clear();
    }
    if checkbox(ui, &mut w.fsn.recursive, "Recursive overview").changed() && w.fsn.recursive {
        state.fit = true;
    }
    checkbox(ui, &mut w.fsn.directories_only, "Directories only");
    ui.horizontal(|ui| {
        ui.label("Min bytes");
        ui.add(DragValue::new(&mut w.fsn.minimum_bytes).range(0..=u64::MAX));
    });
    ui.label("Last days (0 = all)");
    ui.add(DragValue::new(&mut w.fsn.recent_days).range(0..=36500));
    ui.small("Unknown file ages remain visible.");
    if button(ui, "Fly to selection").clicked() {
        state.fly = true;
    }
    ui.separator();
    ui.label("Marks");
    if button(ui, "Mark directory").clicked()
        && w.fsn.marks.len() < 32
        && !w.fsn.marks.contains(&w.path)
    {
        w.fsn.marks.push(w.path.clone());
    }
    if button(ui, "Remove current mark").clicked() {
        w.fsn.marks.retain(|path| path != &w.path);
    }
    let mut destination = None;
    for path in &w.fsn.marks {
        if button(
            ui,
            path.rsplit('/')
                .next()
                .filter(|s| !s.is_empty())
                .unwrap_or("/"),
        )
        .on_hover_text(path)
        .clicked()
        {
            destination = Some(path.clone());
        }
    }
    if let Some(path) = destination {
        navigate(w, path);
    }
}
fn navigate(w: &mut ShellWindow, path: String) {
    if w.path == path {
        return;
    }
    w.history.push(std::mem::replace(&mut w.path, path));
    w.selected = None;
    w.input.clear();
}

fn camera_axis(ui: &mut Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) {
    ui.vertical(|ui| {
        ui.set_width(60.);
        ui.label(label);
        let width = if control_height(ui) >= 44. { 44. } else { 25. };
        let (rect, response) = ui.allocate_exact_size(vec2(width, 90.), Sense::click_and_drag());
        let low = *range.start();
        let high = *range.end();
        let travel = rect.shrink2(vec2(0., 10.));
        if (response.clicked() || response.dragged())
            && let Some(p) = response.interact_pointer_pos()
        {
            *value =
                (high - (p.y - travel.top()) / travel.height() * (high - low)).clamp(low, high);
        }
        if response.has_focus() {
            let step = ui.input(|i| {
                i.key_pressed(Key::ArrowUp) as u8 as f32
                    - i.key_pressed(Key::ArrowDown) as u8 as f32
            });
            *value = (*value + step * 0.05).clamp(low, high);
        }
        response.widget_info(|| WidgetInfo::slider(true, *value as f64, label));
        bevel(ui.painter(), rect, SHADOW, true);
        let y = travel.bottom() - (*value - low) / (high - low) * travel.height();
        let grip = Rect::from_center_size(pos2(rect.center().x, y), vec2(width - 4., 18.));
        bevel(
            ui.painter(),
            grip,
            FACE,
            response.is_pointer_button_down_on(),
        );
    });
}
