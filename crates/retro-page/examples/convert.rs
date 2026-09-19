//! Dump the intermediate old-style HTML without running the desktop or networking.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("Usage: convert page.html [stylesheet.css ...]")?;
    let html = std::fs::read_to_string(path)?;
    let mut sheets: Vec<_> = retro_page::stylesheets(&html)
        .into_iter()
        .filter_map(|s| match s {
            retro_page::StyleSource::Inline(css) => Some(css),
            retro_page::StyleSource::External(_) => None,
        })
        .collect();
    for path in args {
        sheets.push(std::fs::read_to_string(path)?);
    }
    let page = retro_page::convert(&html, &sheets);
    eprintln!(
        "Body {:?}; text {:?}; font {}; {} layout tables",
        page.appearance.background,
        page.appearance.foreground,
        page.appearance.font,
        page.layout_tables
    );
    println!("{}", page.html);
    Ok(())
}
