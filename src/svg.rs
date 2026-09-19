//! SVG decoding/rasterization boundary: reads supplied virtual file contents only.
use resvg::{tiny_skia, usvg};
pub fn parse(source: &str) -> Result<usvg::Tree, String> {
    if source.len() > 8 * 1024 * 1024 {
        return Err("SVG exceeds 8 MiB".into());
    }
    let mut options = usvg::Options::default();
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    options.font_family = "Liberation Sans".into();
    let fonts = options.fontdb_mut();
    for (_, bytes) in crate::fonts::FACES {
        fonts.load_font_data(bytes.to_vec());
    }
    fonts.set_sans_serif_family("Liberation Sans");
    fonts.set_serif_family("Liberation Serif");
    fonts.set_monospace_family("Liberation Mono");
    usvg::Tree::from_str(source, &options).map_err(|error| error.to_string())
}
/// Rasterize at display density with a bounded texture; SVG remains the source.
pub fn rasterize(tree: &usvg::Tree, scale: f32) -> Result<tiny_skia::Pixmap, String> {
    if !scale.is_finite() || scale <= 0. {
        return Err("Invalid SVG scale".into());
    }
    let size = tree.size();
    let scale = scale.min(2048. / size.width().max(size.height()));
    let width = (size.width() * scale).ceil().max(1.) as u32;
    let height = (size.height() * scale).ceil().max(1.) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or("Cannot allocate SVG image")?;
    resvg::render(
        tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supplied_logo_renders_at_multiple_resolutions() {
        let tree = parse(include_str!("../assets/branding/logo.svg")).unwrap();
        for scale in [0.3, 1., 2., 20.] {
            let pixmap = rasterize(&tree, scale).unwrap();
            assert!(pixmap.width() <= 2048);
            assert!(pixmap.pixels().iter().any(|p| p.alpha() > 200));
            assert_eq!(pixmap.pixels()[0].alpha(), 0);
        }
    }
    #[test]
    fn rejects_invalid_svg_and_nonfinite_scale() {
        assert!(parse("not an svg").is_err());
        let tree =
            parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#).unwrap();
        assert!(rasterize(&tree, f32::NAN).is_err());
    }
    #[test]
    fn does_not_resolve_host_files() {
        let tree = parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><image href="assets/branding/logo.png" width="10" height="10"/></svg>"#).unwrap();
        assert!(
            rasterize(&tree, 1.)
                .unwrap()
                .pixels()
                .iter()
                .all(|p| p.alpha() == 0)
        );
    }
}
