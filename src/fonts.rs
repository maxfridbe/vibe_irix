//! Embedded OFL fonts shared by UI and SVG rendering; no host font dependency.
use bevy_egui::egui::{Context, FontData, FontDefinitions, FontFamily, Id};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DesktopFont {
    #[default]
    Sans,
    Serif,
    Mono,
}
impl DesktopFont {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Sans, "Liberation Sans"),
        (Self::Serif, "Liberation Serif"),
        (Self::Mono, "Liberation Mono"),
    ];
    fn prefix(self) -> &'static str {
        match self {
            Self::Sans => "sans",
            Self::Serif => "serif",
            Self::Mono => "mono",
        }
    }
}

macro_rules! face {
    ($id:literal, $file:literal) => {
        (
            $id,
            include_bytes!(concat!("../assets/fonts/", $file, ".ttf")) as &'static [u8],
        )
    };
}
pub const FACES: [(&str, &[u8]); 12] = [
    face!("sans", "LiberationSans-Regular"),
    face!("sans-bold", "LiberationSans-Bold"),
    face!("sans-italic", "LiberationSans-Italic"),
    face!("sans-title", "LiberationSans-BoldItalic"),
    face!("serif", "LiberationSerif-Regular"),
    face!("serif-bold", "LiberationSerif-Bold"),
    face!("serif-italic", "LiberationSerif-Italic"),
    face!("serif-title", "LiberationSerif-BoldItalic"),
    face!("mono", "LiberationMono-Regular"),
    face!("mono-bold", "LiberationMono-Bold"),
    face!("mono-italic", "LiberationMono-Italic"),
    face!("mono-title", "LiberationMono-BoldItalic"),
];

pub fn install(ctx: &Context, choice: DesktopFont) {
    let id = Id::new("embedded-font-choice");
    if ctx.data(|data| data.get_temp::<DesktopFont>(id)) == Some(choice) {
        return;
    }
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (name, bytes) in FACES {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes));
        let mut family = vec![name.to_owned()];
        family.extend(fallback.clone());
        fonts.families.insert(FontFamily::Name(name.into()), family);
    }
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, choice.prefix().into());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "mono".into());
    for (alias, suffix) in [("irix-bold", "bold"), ("irix-title", "title")] {
        let mut family = vec![format!("{}-{suffix}", choice.prefix())];
        family.extend(fallback.clone());
        fonts
            .families
            .insert(FontFamily::Name(alias.into()), family);
    }
    ctx.set_fonts(fonts);
    ctx.data_mut(|data| data.insert_temp(id, choice));
}
