use super::*;
use std::sync::Arc;

#[derive(Clone)]
struct View {
    source: String,
    tree: Result<Arc<resvg::usvg::Tree>, String>,
    texture: Option<TextureHandle>,
    raster_scale: f32,
    zoom: f32,
    pan: Vec2,
    fit: bool,
}
impl View {
    fn new(source: String) -> Self {
        let tree = crate::svg::parse(&source).map(Arc::new);
        Self {
            source,
            tree,
            texture: None,
            raster_scale: 0.,
            zoom: 1.,
            pan: Vec2::ZERO,
            fit: true,
        }
    }
    fn zoom_at(&mut self, factor: f32, anchor: Vec2) {
        let old = self.zoom;
        self.zoom = (self.zoom * factor).clamp(0.05, 16.);
        self.pan = anchor - (anchor - self.pan) * (self.zoom / old);
        self.fit = false;
    }
}

pub(super) fn show(ui: &mut Ui, window: &mut ShellWindow, desktop: &mut Desktop) {
    let source = match desktop.system.read(&window.path) {
        Ok(source) => source,
        Err(error) => {
            ui.label(error);
            return;
        }
    };
    let id = Id::new(("svg-viewer", window.id));
    let mut view = ui
        .data(|data| data.get_temp::<View>(id))
        .filter(|state| state.source == source)
        .unwrap_or_else(|| View::new(source));
    ui.horizontal(|ui| {
        if button(ui, "Fit").clicked() {
            view.fit = true;
            view.pan = Vec2::ZERO;
        }
        if button(ui, "1:1").clicked() {
            view.zoom = 1.;
            view.fit = false;
            view.pan = Vec2::ZERO;
        }
        ui.label(format!("{:.0}%", view.zoom * 100.));
    });
    ui.label(&window.path);
    let available = ui.available_size().max(vec2(1., 1.));
    let (area, _) = ui.allocate_exact_size(available, Sense::hover());
    let gutter = control_height(ui) + 8.;
    let wheel_rect =
        Rect::from_min_size(area.min, vec2(control_height(ui), area.height().min(180.)));
    let mut wheel_ui = ui.new_child(
        UiBuilder::new()
            .id_salt(id.with("wheel-pane"))
            .max_rect(wheel_rect),
    );
    let mut zoom = view.zoom;
    let wheel_response = zoom_wheel(
        &mut wheel_ui,
        id.with("zoom-wheel"),
        &mut zoom,
        wheel_rect.height(),
    );
    if wheel_response.changed() {
        view.zoom_at(zoom / view.zoom, Vec2::ZERO);
    }
    let rect = Rect::from_min_max(
        pos2((area.left() + gutter).min(area.right() - 1.), area.top()),
        area.max,
    );
    let response = ui.interact(rect, id.with("canvas"), Sense::click_and_drag());
    bevel(ui.painter(), rect, Color32::from_gray(80), true);
    let canvas = rect.shrink(2.);
    match &view.tree {
        Err(error) => {
            ui.painter().text(
                canvas.left_top(),
                Align2::LEFT_TOP,
                error,
                FontId::proportional(14.),
                Color32::WHITE,
            );
        }
        Ok(tree) => {
            let tree = tree.clone();
            let size = vec2(tree.size().width(), tree.size().height());
            if view.fit {
                view.zoom = ((canvas.width() - 16.) / size.x)
                    .min((canvas.height() - 16.) / size.y)
                    .clamp(0.05, 16.);
            }
            if response.hovered() && !ui.input(|i| i.modifiers.ctrl || i.modifiers.command) {
                let delta = ui.input_mut(|i| {
                    let delta = i.raw_scroll_delta.y;
                    i.raw_scroll_delta = Vec2::ZERO;
                    i.smooth_scroll_delta = Vec2::ZERO;
                    delta
                });
                let pinch = ui.input(|i| i.zoom_delta());
                if delta != 0. || pinch != 1. {
                    let anchor = response.hover_pos().unwrap_or(canvas.center()) - canvas.center();
                    view.zoom_at((delta * 0.003).exp() * pinch, anchor);
                }
            }
            if response.dragged() {
                view.pan += response.drag_delta();
                view.fit = false;
            }
            let raster_scale =
                (view.zoom * ui.ctx().pixels_per_point()).min(2048. / size.max_elem());
            if view.texture.is_none() || (view.raster_scale - raster_scale).abs() > 0.01 {
                match crate::svg::rasterize(&tree, raster_scale) {
                    Ok(pixmap) => {
                        let image = ColorImage::from_rgba_premultiplied(
                            [pixmap.width() as usize, pixmap.height() as usize],
                            pixmap.data(),
                        );
                        view.texture = Some(ui.ctx().load_texture(
                            format!("svg-{}", window.id),
                            image,
                            TextureOptions::LINEAR,
                        ));
                        view.raster_scale = raster_scale;
                    }
                    Err(error) => {
                        window.status = error;
                    }
                }
            }
            if let Some(texture) = &view.texture {
                ui.painter()
                    .with_clip_rect(canvas.intersect(ui.clip_rect()))
                    .image(
                        texture.id(),
                        Rect::from_center_size(canvas.center() + view.pan, size * view.zoom),
                        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                        Color32::WHITE,
                    );
            }
        }
    }
    response.on_hover_cursor(CursorIcon::Grab);
    ui.data_mut(|data| data.insert_temp(id, view));
}
