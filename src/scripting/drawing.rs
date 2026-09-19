//! Bounded canvas command protocol, independent of the painter backend.
use serde::Deserialize;
#[derive(Clone, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Draw {
    Mesh {
        points: Vec<[f32; 2]>,
        colors: Vec<[u8; 4]>,
    },
    Save,
    Restore,
    Path {
        points: Vec<[f32; 2]>,
        #[serde(default)]
        fill: Option<String>,
        #[serde(default)]
        stroke: Option<String>,
        #[serde(default = "one")]
        width: f32,
    },
    Clip {
        points: Vec<[f32; 2]>,
    },
    Text {
        position: [f32; 2],
        text: String,
        fill: String,
        #[serde(rename = "fontSize")]
        font_size: f32,
    },
    Image {
        source: String,
        points: Vec<[f32; 2]>,
    },
}
fn one() -> f32 {
    1.
}
pub fn validate(commands: &[Draw]) -> Result<(), String> {
    if commands.len() > 4096 {
        return Err("Canvas exceeds 4096 commands".into());
    }
    let mut vertices = 0;
    let mut depth = 0;
    for command in commands {
        let points: &[[f32; 2]] = match command {
            Draw::Mesh { points, colors } => {
                if points.len() != 3 || colors.len() != 3 {
                    return Err("GL mesh requires three colored vertices".into());
                }
                points
            }
            Draw::Save => {
                depth += 1;
                if depth > 32 {
                    return Err("Canvas stack limit".into());
                }
                &[]
            }
            Draw::Restore => {
                if depth == 0 {
                    return Err("Unbalanced canvas restore".into());
                }
                depth -= 1;
                &[]
            }
            Draw::Path { points, width, .. } => {
                if points.len() > 512 {
                    return Err("Canvas path exceeds 512 vertices".into());
                }
                if !width.is_finite() || !(0. ..=1000.).contains(width) {
                    return Err("Invalid canvas stroke".into());
                }
                points
            }
            Draw::Clip { points } | Draw::Image { points, .. } => {
                if points.len() != 4 {
                    return Err("Canvas image/clip needs four corners".into());
                }
                points
            }
            Draw::Text {
                position,
                text,
                font_size,
                ..
            } => {
                if text.len() > 65536 || !font_size.is_finite() || !(1. ..=512.).contains(font_size)
                {
                    return Err("Invalid canvas text".into());
                }
                std::slice::from_ref(position)
            }
        };
        vertices += points.len();
        if vertices > 8192
            || points
                .iter()
                .flatten()
                .any(|n| !n.is_finite() || n.abs() > 1_000_000.)
        {
            return Err("Canvas geometry limit".into());
        }
    }
    Ok(())
}
