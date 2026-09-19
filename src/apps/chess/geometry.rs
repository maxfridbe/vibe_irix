//! Procedural solid chess pieces in board units. Independent of camera and UI.
use bevy::math::Vec3;
use chess::Piece;
#[derive(Clone, Copy)]
pub(super) struct Triangle(pub [Vec3; 3]);
pub(super) fn cuboid(out: &mut Vec<Triangle>, min: Vec3, max: Vec3) {
    let v = [
        Vec3::new(min.x, min.y, min.z),
        Vec3::new(max.x, min.y, min.z),
        Vec3::new(max.x, max.y, min.z),
        Vec3::new(min.x, max.y, min.z),
        Vec3::new(min.x, min.y, max.z),
        Vec3::new(max.x, min.y, max.z),
        Vec3::new(max.x, max.y, max.z),
        Vec3::new(min.x, max.y, max.z),
    ];
    for [a, b, c, d] in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
        [3, 7, 6, 2],
        [0, 1, 5, 4],
    ] {
        out.push(Triangle([v[a], v[b], v[c]]));
        out.push(Triangle([v[a], v[c], v[d]]));
    }
}
fn lathe(out: &mut Vec<Triangle>, profile: &[(f32, f32)]) {
    const SEGMENTS: usize = 24;
    for pair in profile.windows(2) {
        for i in 0..SEGMENTS {
            let point = |(radius, height): (f32, f32), index: usize| {
                let angle = index as f32 * std::f32::consts::TAU / SEGMENTS as f32;
                Vec3::new(radius * angle.cos(), height, radius * angle.sin())
            };
            let a = point(pair[0], i);
            let b = point(pair[1], i);
            let c = point(pair[1], i + 1);
            let d = point(pair[0], i + 1);
            out.push(Triangle([a, b, c]));
            out.push(Triangle([a, c, d]));
        }
    }
}
fn sphere(out: &mut Vec<Triangle>, height: f32, radius: f32) {
    let profile: Vec<_> = (0..=12)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::PI / 12.;
            (radius * angle.sin(), height - radius * angle.cos())
        })
        .collect();
    lathe(out, &profile);
}
pub(super) fn piece(kind: Piece) -> Vec<Triangle> {
    let mut out = Vec::new();
    lathe(
        &mut out,
        &[
            (0., 0.02),
            (0.29, 0.02),
            (0.31, 0.07),
            (0.30, 0.12),
            (0.25, 0.16),
            (0.25, 0.20),
            (0.19, 0.23),
            (0.12, 0.40),
            (0.10, 0.52),
            (0.18, 0.57),
            (0.18, 0.63),
            (0., 0.63),
        ],
    );
    match kind {
        Piece::Pawn => sphere(&mut out, 0.76, 0.18),
        Piece::Bishop => {
            lathe(
                &mut out,
                &[
                    (0., 0.62),
                    (0.10, 0.62),
                    (0.22, 0.83),
                    (0.17, 1.01),
                    (0., 1.20),
                ],
            );
            sphere(&mut out, 1.19, 0.055);
        }
        Piece::Rook => {
            lathe(
                &mut out,
                &[
                    (0.15, 0.60),
                    (0.20, 0.84),
                    (0.27, 0.86),
                    (0.27, 0.98),
                    (0., 0.98),
                ],
            );
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.;
                let c = Vec3::new(a.cos() * 0.21, 1.02, a.sin() * 0.21);
                cuboid(
                    &mut out,
                    c - Vec3::new(0.07, 0.08, 0.07),
                    c + Vec3::new(0.07, 0.08, 0.07),
                );
            }
        }
        Piece::Queen => {
            lathe(
                &mut out,
                &[
                    (0.13, 0.60),
                    (0.10, 0.88),
                    (0.22, 1.02),
                    (0.26, 1.12),
                    (0.12, 1.13),
                    (0., 1.13),
                ],
            );
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.;
                let mut ball = Vec::new();
                sphere(&mut ball, 1.16, 0.055);
                for triangle in &mut ball {
                    for v in &mut triangle.0 {
                        v.x += a.cos() * 0.23;
                        v.z += a.sin() * 0.23;
                    }
                }
                out.extend(ball);
            }
            sphere(&mut out, 1.24, 0.08);
        }
        Piece::King => {
            lathe(
                &mut out,
                &[
                    (0.13, 0.60),
                    (0.10, 0.94),
                    (0.22, 0.99),
                    (0.22, 1.06),
                    (0.12, 1.1),
                    (0., 1.1),
                ],
            );
            cuboid(
                &mut out,
                Vec3::new(-0.045, 1.08, -0.045),
                Vec3::new(0.045, 1.47, 0.045),
            );
            cuboid(
                &mut out,
                Vec3::new(-0.17, 1.29, -0.045),
                Vec3::new(0.17, 1.37, 0.045),
            );
        }
        Piece::Knight => {
            // Extruded horse neck/head profile, with a tapered muzzle and ears.
            let profile = [
                (-0.18, 0.59),
                (0.17, 0.59),
                (0.15, 1.13),
                (-0.01, 1.25),
                (-0.26, 1.10),
                (-0.33, 0.92),
                (-0.15, 0.90),
                (0.0, 1.01),
            ];
            // Side polygon triangulation uses the shared tessellator for the concave jaw.
            let points: Vec<_> = profile
                .iter()
                .map(|&(z, y)| bevy_egui::egui::pos2(z, y))
                .collect();
            if let Some(mesh) = crate::vector::fill_path(&points, bevy_egui::egui::Color32::WHITE) {
                for x in [-0.115, 0.115] {
                    for indices in mesh.indices.chunks_exact(3) {
                        let mut vertices = [Vec3::ZERO; 3];
                        for (vertex, index) in vertices.iter_mut().zip(indices) {
                            let p = mesh.vertices[*index as usize].pos;
                            *vertex = Vec3::new(x, p.y, p.x);
                        }
                        if x > 0. {
                            vertices.swap(0, 2);
                        }
                        out.push(Triangle(vertices));
                    }
                }
            }
            for i in 0..profile.len() {
                let (z, y) = profile[i];
                let (z2, y2) = profile[(i + 1) % profile.len()];
                let a = Vec3::new(-0.115, y, z);
                let b = Vec3::new(0.115, y, z);
                let c = Vec3::new(0.115, y2, z2);
                let d = Vec3::new(-0.115, y2, z2);
                out.extend([Triangle([a, b, c]), Triangle([a, c, d])]);
            }
            cuboid(
                &mut out,
                Vec3::new(-0.12, 1.18, 0.02),
                Vec3::new(-0.05, 1.35, 0.12),
            );
            cuboid(
                &mut out,
                Vec3::new(0.05, 1.18, 0.02),
                Vec3::new(0.12, 1.35, 0.12),
            );
        }
    }
    out
}
