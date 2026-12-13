use super::*;

// Keep point clouds and the cellular grid bounded even on high-DPI displays.
pub(super) struct Field {
    mode: Mode,
    image: ColorImage,
    texture: Option<TextureHandle>,
    step: Option<u32>,
    point: Vec2,
    random: u32,
}

impl Field {
    pub(super) fn new(mode: Mode, rect: Rect) -> Self {
        let scale = if mode == Mode::Life { 8. } else { 1. };
        let w = (rect.width() / scale).clamp(42., if mode == Mode::Life { 180. } else { 900. })
            as usize;
        let h = (rect.height() / scale).clamp(32., if mode == Mode::Life { 120. } else { 640. })
            as usize;
        Self {
            mode,
            image: ColorImage::new([w, h], Color32::BLACK),
            texture: None,
            step: None,
            point: Vec2::ZERO,
            random: 7,
        }
    }

    pub(super) fn paint(&mut self, p: &Painter, r: Rect, t: f32) {
        let frame = (t * if self.mode == Mode::Life { 9. } else { 24. }) as u32;
        if self.step != Some(frame) {
            let period = if self.mode == Mode::Life { 220 } else { 240 };
            let epoch = frame / period;
            let reset = self.step.is_none_or(|old| old / period != epoch);
            self.step = Some(frame);
            if reset {
                self.image.pixels.fill(Color32::BLACK);
                self.point = Vec2::ZERO;
            }
            if self.mode == Mode::Life {
                self.life(reset, epoch);
            } else {
                self.fractal(epoch, reset);
            }
            if let Some(texture) = &mut self.texture {
                texture.set(self.image.clone(), TextureOptions::NEAREST);
            } else {
                self.texture = Some(p.ctx().load_texture(
                    "saver-field",
                    self.image.clone(),
                    TextureOptions::NEAREST,
                ));
            }
        }
        if let Some(tex) = &self.texture {
            p.image(
                tex.id(),
                r,
                Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                Color32::WHITE,
            );
        }
    }

    fn life(&mut self, reset: bool, epoch: u32) {
        let [w, h] = self.image.size;
        if reset {
            for (i, c) in self.image.pixels.iter_mut().enumerate() {
                if hash(i as u32 + epoch * 1234) < 0.27 {
                    *c = Color32::WHITE;
                }
            }
            return;
        }
        let old = self.image.pixels.clone();
        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                let mut count = 0;
                for row in [(y + h - 1) % h, y, (y + 1) % h] {
                    for col in [(x + w - 1) % w, x, (x + 1) % w] {
                        let n = row * w + col;
                        if n != idx && old[n] != Color32::BLACK {
                            count += 1;
                        }
                    }
                }
                self.image.pixels[idx] = match (count, old[idx]) {
                    (3, Color32::BLACK) => Color32::from_rgb(255, 220, 90),
                    (2 | 3, c) if c != Color32::BLACK => Color32::from_rgb(54, 185, 198),
                    _ => Color32::BLACK,
                };
            }
        }
    }

    fn fractal(&mut self, epoch: u32, reset: bool) {
        let [w, h] = self.image.size;
        let unit = w.min(h) as f32;
        let count = (w * h / 80).clamp(500, 6400) * if reset { 5 } else { 1 };
        let theme = hash(epoch + 21);
        let (a, b, c, span) =
            [(0.4, 1., 0., 6.), (2., 1., 0., 14.), (0.15, 0.8, 0.2, 6.)][epoch as usize % 3];
        let mut ink = theme;
        for _ in 0..count {
            let Vec2 { x, y } = self.point;
            if self.mode == Mode::Hop {
                self.point = vec2(y - x.signum() * (b * x - c).abs().sqrt(), a - x);
                ink = theme + self.point.length() * 0.08;
            } else {
                // Iterated affine contractions with sinusoidal and swirl variations.
                self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
                let branch = self.random >> 30;
                let q = self.point * 0.69 + Vec2::angled(branch as f32 * 1.57 + theme * TAU) * 0.63;
                self.point = match branch {
                    0 => vec2(q.x.sin(), q.y.sin()),
                    1 => q.rot90() * 0.85,
                    _ => {
                        let (sin, cos) = (q.length_sq() * 0.84).sin_cos();
                        vec2(q.x * sin - q.y * cos, q.x * cos + q.y * sin)
                    }
                };
                ink = ink * 0.7 + (theme + branch as f32 * 0.18) * 0.3;
            }
            let scale = unit / if self.mode == Mode::Hop { span } else { 3.8 };
            let pt = self.point * scale + vec2(w as f32, h as f32) * 0.5;
            if pt.x >= 0. && pt.y >= 0. && pt.x < w as f32 && pt.y < h as f32 {
                let pixel = &mut self.image.pixels[pt.y as usize * w + pt.x as usize];
                let rgb = color(ink, 0.065);
                *pixel = Color32::from_rgb(
                    pixel.r().saturating_add(rgb.r()),
                    pixel.g().saturating_add(rgb.g()),
                    pixel.b().saturating_add(rgb.b()),
                );
            }
        }
    }
}
