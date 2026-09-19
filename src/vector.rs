//! Tessellation for simple closed icon paths, including concave folder tabs.
use bevy_egui::egui::{
    Color32, Pos2,
    epaint::{Mesh, Vertex, WHITE_UV},
};
fn cross(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}
/// Ear clipping keeps concave boundaries intact. Invalid/degenerate paths are rejected.
pub fn fill_path(points: &[Pos2], color: Color32) -> Option<Mesh> {
    if points.len() < 3 || points.iter().any(|p| !p.is_finite()) {
        return None;
    }
    let area: f32 = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - a.y * b.x)
        .sum();
    if area.abs() < 1e-6 {
        return None;
    }
    let winding = area.signum();
    let mut remaining: Vec<usize> = (0..points.len()).collect();
    let mut indices = Vec::with_capacity((points.len() - 2) * 3);
    while remaining.len() > 3 {
        let ear = (0..remaining.len()).find(|&i| {
            let a = remaining[(i + remaining.len() - 1) % remaining.len()];
            let b = remaining[i];
            let c = remaining[(i + 1) % remaining.len()];
            if cross(points[a], points[b], points[c]) * winding <= 1e-6 {
                return false;
            }
            !remaining
                .iter()
                .copied()
                .filter(|&v| v != a && v != b && v != c)
                .any(|v| {
                    cross(points[a], points[b], points[v]) * winding >= -1e-6
                        && cross(points[b], points[c], points[v]) * winding >= -1e-6
                        && cross(points[c], points[a], points[v]) * winding >= -1e-6
                })
        })?;
        indices.extend([
            remaining[(ear + remaining.len() - 1) % remaining.len()] as u32,
            remaining[ear] as u32,
            remaining[(ear + 1) % remaining.len()] as u32,
        ]);
        remaining.remove(ear);
    }
    indices.extend(remaining.into_iter().map(|i| i as u32));
    Some(Mesh {
        indices,
        vertices: points
            .iter()
            .map(|&pos| Vertex {
                pos,
                uv: WHITE_UV,
                color,
            })
            .collect(),
        ..Mesh::default()
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use bevy_egui::egui::pos2;
    #[test]
    fn concave_notch_is_not_filled_in_either_winding() {
        let mut points = vec![
            pos2(0., 0.),
            pos2(4., 0.),
            pos2(4., 4.),
            pos2(2., 2.),
            pos2(0., 4.),
        ];
        for _ in 0..2 {
            let mesh = fill_path(&points, Color32::WHITE).unwrap();
            let area: f32 = mesh
                .indices
                .chunks_exact(3)
                .map(|t| {
                    cross(
                        points[t[0] as usize],
                        points[t[1] as usize],
                        points[t[2] as usize],
                    )
                    .abs()
                        / 2.
                })
                .sum();
            assert!((area - 12.).abs() < 0.001);
            assert_eq!(mesh.indices.len(), 9);
            points.reverse();
        }
    }
    #[test]
    fn degenerate_path_is_rejected() {
        assert!(fill_path(&[pos2(0., 0.), pos2(1., 1.), pos2(2., 2.)], Color32::WHITE).is_none());
    }
}
