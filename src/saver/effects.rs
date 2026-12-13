use super::*;
use std::f32::consts::TAU;
mod graphics;
mod pixels;

pub(super) struct Scene {
    mode: Mode,
    start: f64,
    pixels: Option<pixels::Field>,
}

fn color(hue: f32, value: f32) -> Color32 {
    ecolor::Hsva::new(hue.rem_euclid(1.), 0.77, value.clamp(0., 1.), 1.).into()
}

fn hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

impl Scene {
    pub(super) fn new(mode: Mode, start: f64) -> Self {
        Self {
            mode,
            start,
            pixels: None,
        }
    }
    pub(super) fn draw(&mut self, p: &Painter, r: Rect, now: f64) {
        p.rect_filled(r, 0., Color32::BLACK);
        if self.mode == Mode::Blank || !r.is_positive() {
            return;
        }
        let t = (now - self.start).max(0.) as f32;
        match self.mode {
            Mode::Octahedra => graphics::octahedra(p, r, t),
            Mode::ElectroPaint => graphics::electro(p, r, t),
            Mode::Diatoms => graphics::diatoms(p, r, t),
            Mode::Falls => graphics::falls(p, r, t),
            Mode::SpacePlants => graphics::plants(p, r, t),
            Mode::Qix | Mode::Rotor => trails(p, r, t, self.mode),
            Mode::Swarm => swarm(p, r, t),
            Mode::Pyro | Mode::Pop => fireworks(p, r, t, self.mode == Mode::Pop),
            Mode::Image => {
                let size = r.width().min(r.height()) * 0.21;
                for i in 0..5 {
                    let phase = t * 0.32 + i as f32 * 0.2;
                    let seed = i * 433 + phase.floor() as u32;
                    let pos = r.min
                        + (r.size() - Vec2::splat(size)) * vec2(hash(seed + 1), hash(seed + 77));
                    let scale = (phase.fract() * std::f32::consts::PI).sin().min(0.3) / 0.3;
                    crate::branding::draw(
                        p,
                        Rect::from_center_size(
                            pos + Vec2::splat(size * 0.5),
                            Vec2::splat(size * scale),
                        ),
                    );
                }
            }
            Mode::Hop | Mode::Flame | Mode::Life => {
                self.pixels
                    .get_or_insert_with(|| pixels::Field::new(self.mode, r))
                    .paint(p, r, t);
            }
            Mode::Blank | Mode::Random => unreachable!(),
        }
        p.ctx()
            .request_repaint_after(Duration::from_millis(if self.mode == Mode::Life {
                85
            } else {
                33
            }));
    }
}

fn trails(p: &Painter, r: Rect, t: f32, mode: Mode) {
    let bounce = |v: f32| (v.rem_euclid(2.) - 1.).abs();
    let radius = r.size().min_elem() * 0.48;
    let ends = |s: f32| {
        if mode == Mode::Qix {
            [
                r.min + r.size() * vec2(bounce(0.31 * s + 0.1), bounce(0.47 * s + 0.8)),
                r.min + r.size() * vec2(bounce(0.43 * s + 0.7), bounce(0.28 * s + 0.12)),
            ]
        } else {
            let arm = Vec2::angled(s * 0.72) * 0.46 + Vec2::angled(-s * 2.3) * 0.25;
            let tip = Vec2::angled(s * 5.12) * 0.28;
            [
                r.center() + (arm + tip) * radius,
                r.center() + (-arm + tip) * radius,
            ]
        }
    };
    for i in (0..96).rev() {
        let s = t - i as f32 * 0.013;
        let v = 1. - i as f32 / 96.;
        let hue = 0.56 + s * 0.09;
        p.line_segment(
            ends(s),
            Stroke::new(if i == 0 { 2.0_f32 } else { 1.0_f32 }, color(hue, v * v)),
        );
    }
}

fn swarm(p: &Painter, r: Rect, t: f32) {
    let leader = |s: f32| {
        r.center()
            + r.size()
                * vec2(
                    0.34 * (1.33 * s).sin() + 0.08 * (3.9 * s).sin(),
                    0.33 * (1.71 * s).cos() + 0.07 * (4.7 * s).sin(),
                )
    };
    let unit = r.size().min_elem();
    for i in 0..155 {
        let offset = hash(i + 1);
        let bee = |s: f32| {
            let lag = 0.07 + offset * 0.91;
            let phase = s * (4. + hash(i + 222) * 5.) + i as f32;
            leader(s - lag)
                + vec2(phase.sin(), (phase * 1.4).cos()) * unit * (0.015 + offset * 0.084)
        };
        p.line_segment(
            [bee(t - 0.032), bee(t)],
            Stroke::new(1.5_f32, color(0.48 + offset * 0.3, 1. - 0.67 * offset)),
        );
    }
    p.circle_filled(leader(t), (unit * 0.009).max(2.), Color32::GOLD);
}

fn fireworks(p: &Painter, r: Rect, t: f32, big: bool) {
    let count = if big { 1 } else { 8 };
    let rays = if big { 220 } else { 56 };
    let unit = r.size().min_elem();
    for n in 0..count {
        let cycle = t / if big { 3.2 } else { 2.4 } + 0.35 + n as f32 / count as f32;
        let seed = n * 697 + cycle.floor() as u32;
        let age = cycle.fract();
        let center = if big {
            r.center() - vec2(0., unit * 0.09)
        } else {
            r.min + r.size() * vec2(0.1 + 0.8 * hash(seed + 30), 0.14 + 0.58 * hash(seed + 67))
        };
        if age < 0.24 {
            let pos = center + vec2(0., (r.bottom() - center.y) * (1. - age / 0.24).powi(2));
            p.line_segment(
                [pos, pos + vec2(0., unit * 0.034)],
                Stroke::new(1.6_f32, Color32::GOLD),
            );
            continue;
        }
        let s = (age - 0.24) / 0.76;
        let radius = unit * if big { 0.46 } else { 0.18 };
        for i in 0..rays {
            let speed = hash(seed + i * 31);
            let velocity = Vec2::angled(i as f32 * 2.4 + hash(seed) * TAU) * (0.25 + 0.75 * speed);
            let point = |a: f32| {
                center + (velocity * (1. - (-4. * a).exp()) + vec2(0., 0.82 * a * a)) * radius
            };
            let end = point(s);
            let ink = color(hash(seed + 3) + speed * 0.13, (1. - s).powi(2));
            p.line_segment([point((s - 0.047).max(0.)), end], Stroke::new(1.4_f32, ink));
            p.circle_filled(
                end,
                if big { 1.6 } else { 1. },
                color(0.13, (1. - s).powi(3)),
            );
        }
    }
}
