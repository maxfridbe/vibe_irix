//! Procedural interpretations of SGI's graphical desktop savers.
use super::*;
use bevy::math::{Quat, Vec3};

pub(super) fn octahedra(p: &Painter, r: Rect, t: f32) {
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    let unit = r.size().min_elem();
    for i in 1..=16 {
        let k = hash(i);
        let s = t * (0.5 + 0.5 * k) + i as f32;
        let radius = unit * (0.038 + 0.06 * k);
        let phase = (s * 0.66).fract() * 2. - 1.;
        let center = r.min
            + Vec2::splat(radius)
            + (r.size() - Vec2::splat(2. * radius))
                * vec2(
                    0.5 + 0.5 * (s * 0.5 + hash(i + 71) * TAU).sin(),
                    phase * phase,
                );
        let spin = Quat::from_rotation_y(s * 1.52) * Quat::from_rotation_x(s);
        for face in 0..8 {
            let mut normal = Vec3::ZERO;
            let mut vertices = Vec::with_capacity(3);
            for (j, axis) in axes.iter().enumerate() {
                let v = spin * *axis * if face & (1 << j) == 0 { 1. } else { -1. };
                normal += v;
                vertices.push(center + vec2(v.x, v.y) * radius * (3.5 / (3.5 - v.z)));
            }
            if normal.z > 1. / 3.5 {
                let n = normal.normalize();
                let light = 0.12 + 0.88 * n.dot(Vec3::new(-0.4, -0.6, 0.69)).max(0.);
                p.add(Shape::convex_polygon(
                    vertices,
                    color(k + t * 0.04, light),
                    Stroke::NONE,
                ));
            }
        }
    }
}

pub(super) fn electro(p: &Painter, r: Rect, t: f32) {
    let radius = r.size().min_elem() * 0.46;
    for i in (0..180).rev() {
        let s = t - i as f32 * 0.014;
        let angle = s * 1.7 + 0.9 * (0.54 * s).cos();
        let axis = Vec2::angled(angle);
        let a = axis * (0.43 + 0.36 * (s * 1.09).sin());
        let b = axis.rot90() * (0.47 + 0.29 * (s * 1.91).cos());
        let c = Vec2::angled(-s * 2.1) * 0.84;
        let hue = s * 0.075;
        let fade = (1. - i as f32 / 180.).powi(2);
        for signs in [vec2(1., 1.), vec2(-1., 1.), vec2(-1., -1.), vec2(1., -1.)] {
            let points = [a, b, c].map(|v| r.center() + v * signs * radius);
            p.add(Shape::closed_line(
                points.to_vec(),
                Stroke::new(1.0_f32, color(hue, fade).gamma_multiply(0.6)),
            ));
        }
    }
}

pub(super) fn diatoms(p: &Painter, r: Rect, t: f32) {
    let unit = r.size().min_elem();
    for i in 0..8 {
        let phase = t * 0.38 + i as f32 * 2.4;
        let center = r.center() + r.size() * vec2(phase.sin(), (phase * 1.27).cos()) * 0.34;
        let radius = unit * (0.075 + 0.09 * hash(i + 1));
        let petals = (5 + i % 6) as f32;
        for layer in 0..8 {
            let k = layer as f32 / 8.;
            let points = (0..120)
                .map(|j| {
                    let angle = TAU * j as f32 / 120.;
                    let wave = 0.76 + 0.24 * (petals * angle).cos();
                    center
                        + Vec2::angled(angle + phase + k * 0.61) * radius * (1. - k * 0.85) * wave
                })
                .collect();
            p.add(Shape::closed_line(
                points,
                Stroke::new(1.4_f32, color(phase * 0.17 + k * 0.28, 0.29 + 0.7 * k)),
            ));
        }
    }
}

pub(super) fn falls(p: &Painter, r: Rect, t: f32) {
    let unit = r.size().min_elem();
    let pool = r.top() + r.height() * 0.85;
    for i in 1..=1350 {
        let x = hash(i);
        let z = hash(i + 1571);
        let age = (hash(i + 3059) + t * (0.54 + z * 0.28)).fract();
        let origin = r.center().x + (x - 0.5) * r.width() * 0.58;
        let drop = |a: f32| {
            let drift = (x * 15. + t * 0.8).sin() * 0.045 + (z - 0.5) * 0.14;
            let y = if a < 0.82 {
                (a / 0.82).powi(2)
            } else {
                let q = (a - 0.82) / 0.18;
                1. - q * (1. - q) * 0.43 * z
            };
            pos2(
                origin + unit * drift * a,
                pool + (y - 1.) * r.height() * 0.77 + unit * (z - 0.5) * 0.1,
            )
        };
        let ink = color(0.55 + 0.055 * z, 0.06 + 0.74 * z * z);
        p.line_segment(
            [drop(age), drop((age - 0.018).max(0.))],
            Stroke::new(1.3_f32, ink),
        );
        if age > 0.82 {
            p.circle_filled(drop(age), 1.7, Color32::from_gray((z * 240.) as u8));
        }
    }
}

// Branches share their parent's moving tip so each plant bends as a unit.
pub(super) fn plants(p: &Painter, r: Rect, t: f32) {
    for i in 0..7 {
        let phase = t * 0.37 + i as f32 * 1.67;
        let base = r.center() + r.size() * vec2(0.37 * (phase * 0.74).sin(), 0.31 * phase.cos());
        let length = r.size().min_elem() * 0.07;
        let mut branches = vec![(base, phase)];
        for level in 0..7 {
            let d = level as f32;
            let mut children = Vec::with_capacity(branches.len() * 2);
            for (start, angle) in branches {
                let end = start + Vec2::angled(angle) * length * 0.82_f32.powi(level);
                let hue = phase * 0.08 + d * 0.032;
                p.line_segment(
                    [start, end],
                    Stroke::new(3. - 0.35 * d, color(hue, 0.23 + d * 0.11)),
                );
                if level == 6 {
                    p.circle_filled(end, 1.8, color(hue + 0.14, 1.));
                } else {
                    let sway = 0.24 * (t * 1.1 + angle + d).sin();
                    children.extend([(end, angle + sway - 0.54), (end, angle + sway + 0.54)]);
                }
            }
            branches = children;
        }
    }
}
