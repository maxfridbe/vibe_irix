//! User-supplied SVG is canonical; its PNG export preserves gradients and glow in egui.
use bevy_egui::egui::*;

pub const VERSION: &str = include_str!("../version.txt");

pub fn draw(painter: &Painter, rect: Rect) {
    let ctx = painter.ctx();
    let id = Id::new("vibe-irix-logo-texture");
    let cached = ctx.data(|data| data.get_temp::<TextureHandle>(id));
    let texture = cached.unwrap_or_else(|| {
        let image = image::load_from_memory_with_format(
            include_bytes!("../assets/branding/logo.png"),
            image::ImageFormat::Png,
        )
        .expect("bundled logo PNG is valid")
        .into_rgba8();
        let pixels = ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        );
        let texture = ctx.load_texture("Vibe IRIX logo", pixels, TextureOptions::LINEAR);
        ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
        texture
    });
    let size = rect.width().min(rect.height());
    painter.image(
        texture.id(),
        Rect::from_center_size(rect.center(), Vec2::splat(size)),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
}

/// Render the canonical SVG at display density, caching a bounded set of sizes.
pub fn draw_svg(painter: &Painter, rect: Rect) {
    draw_asset(
        painter,
        rect,
        "vibe-irix-svg-logo",
        include_str!("../assets/branding/logo.svg"),
    );
}

pub fn draw_asset(painter: &Painter, rect: Rect, name: &'static str, source: &str) {
    let pixels = (rect.width().min(rect.height()) * painter.ctx().pixels_per_point())
        .ceil()
        .clamp(32., 2048.) as u32;
    let resolution = pixels.next_power_of_two().min(2048);
    let key = Id::new((name, resolution));
    let texture = painter
        .ctx()
        .data(|data| data.get_temp::<TextureHandle>(key))
        .unwrap_or_else(|| {
            let tree_key = Id::new((name, "tree"));
            let tree = painter
                .ctx()
                .data(|data| data.get_temp::<std::sync::Arc<resvg::usvg::Tree>>(tree_key))
                .unwrap_or_else(|| {
                    let tree = std::sync::Arc::new(
                        crate::svg::parse(source).expect("bundled SVG is valid"),
                    );
                    painter
                        .ctx()
                        .data_mut(|data| data.insert_temp(tree_key, tree.clone()));
                    tree
                });
            let pixmap = crate::svg::rasterize(&tree, resolution as f32 / tree.size().width())
                .expect("bounded logo raster");
            let image = ColorImage::from_rgba_premultiplied(
                [pixmap.width() as usize, pixmap.height() as usize],
                pixmap.data(),
            );
            let texture = painter.ctx().load_texture(
                format!("{name} {resolution}"),
                image,
                TextureOptions::LINEAR,
            );
            painter
                .ctx()
                .data_mut(|data| data.insert_temp(key, texture.clone()));
            texture
        });
    painter.image(
        texture.id(),
        Rect::from_center_size(rect.center(), Vec2::splat(rect.width().min(rect.height()))),
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::WHITE,
    );
}
