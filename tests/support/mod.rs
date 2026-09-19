//! Display-independent harness: the same egui UI and tessellated meshes as Bevy.
#![allow(dead_code)]
use bevy_egui::egui::{self, *};
use std::collections::HashMap;
use vibe_irix::shell::Shell;
pub struct Harness {
    pub ctx: Context,
    pub shell: Shell,
    pub output: FullOutput,
    pub time: f64,
    pub size: Vec2,
    pub renderer: CpuRenderer,
    pub contacts: vibe_irix::input::ContactInput,
}
impl Default for Harness {
    fn default() -> Self {
        let mut h = Self {
            ctx: Context::default(),
            shell: Shell::default(),
            output: FullOutput::default(),
            time: 0.,
            size: vec2(1280., 800.),
            renderer: CpuRenderer::default(),
            contacts: vibe_irix::input::ContactInput::default(),
        };
        h.shell.desktop.system = vibe_irix::system::VirtualSystem::writable();
        h.settle();
        h
    }
}
impl Harness {
    pub fn frame(&mut self, events: Vec<Event>) {
        self.time += 1. / 60.;
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                self.size / self.ctx.zoom_factor(),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        self.contacts
            .prepare(&mut raw, &self.ctx, self.shell.desktop.large_controls);
        self.output = self.ctx.run(raw, |ctx| self.shell.show(ctx, self.time));
        self.renderer.update(&self.output.textures_delta);
    }
    /// Feed the same Touch + pointer sequence that bevy_egui emits.
    pub fn touch(&mut self, id: u64, phase: TouchPhase, pos: Pos2) {
        let mut events = vec![Event::Touch {
            device_id: TouchDeviceId(7),
            id: TouchId(id),
            phase,
            pos,
            force: Some(0.5),
        }];
        if id == 1 {
            match phase {
                TouchPhase::Start => events.extend([
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: true,
                        modifiers: Modifiers::NONE,
                    },
                ]),
                TouchPhase::Move => events.push(Event::PointerMoved(pos)),
                TouchPhase::End => events.extend([
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed: false,
                        modifiers: Modifiers::NONE,
                    },
                    Event::PointerGone,
                ]),
                TouchPhase::Cancel => events.push(Event::PointerGone),
            }
        }
        self.frame(events);
    }
    pub fn settle(&mut self) {
        for _ in 0..3 {
            self.frame(vec![]);
        }
    }
    pub fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        self.settle();
    }
    pub fn double_click(&mut self, p: Pos2) {
        self.click(p);
        self.click(p);
    }
    pub fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![Event::PointerButton {
            pos: from,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![Event::PointerMoved(to)]);
        self.frame(vec![Event::PointerButton {
            pos: to,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
        self.settle();
    }
    pub fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.time += 0.02;
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                self.size / self.ctx.zoom_factor(),
            )),
            time: Some(self.time),
            modifiers,
            events: vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        self.output = self.ctx.run(raw, |ctx| self.shell.show(ctx, self.time));
        self.renderer.update(&self.output.textures_delta);
        self.frame(vec![Event::Key {
            key,
            physical_key: Some(key),
            pressed: false,
            repeat: false,
            modifiers,
        }]);
        self.settle();
    }
    pub fn text_position(&self, text: &str) -> Option<Pos2> {
        self.output
            .shapes
            .iter()
            .rev()
            .find_map(|s| text_in_shape(&s.shape, text).filter(|p| s.clip_rect.contains(*p)))
    }
    pub fn click_text(&mut self, text: &str) {
        let p = self
            .text_position(text)
            .unwrap_or_else(|| panic!("No visible text: {text}"));
        self.click(p);
    }
    pub fn capture(&mut self, path: &str) {
        self.settle();
        self.capture_frame(path);
    }
    pub fn capture_frame(&mut self, path: &str) {
        let jobs = self
            .ctx
            .tessellate(self.output.shapes.clone(), self.output.pixels_per_point);
        self.renderer
            .render(
                &jobs,
                self.output.pixels_per_point,
                self.ctx.screen_rect().size(),
            )
            .save(path)
            .expect("save screenshot");
    }
}
fn text_in_shape(shape: &egui::Shape, text: &str) -> Option<Pos2> {
    match shape {
        Shape::Text(t) if t.galley.text() == text => Some(t.pos + t.galley.size() * 0.5),
        Shape::Vec(shapes) => shapes.iter().rev().find_map(|s| text_in_shape(s, text)),
        _ => None,
    }
}
#[derive(Default)]
pub struct CpuRenderer {
    textures: HashMap<TextureId, (usize, usize, Vec<Color32>)>,
}
impl CpuRenderer {
    fn update(&mut self, delta: &TexturesDelta) {
        for (id, d) in &delta.set {
            let (w, h) = (d.image.width(), d.image.height());
            let pixels = match &d.image {
                ImageData::Color(i) => i.pixels.clone(),
                ImageData::Font(i) => i.srgba_pixels(None).collect(),
            };
            if let Some([x, y]) = d.pos {
                let (tw, _, texture) = self
                    .textures
                    .get_mut(id)
                    .expect("partial update has texture");
                for row in 0..h {
                    texture[(y + row) * *tw + x..(y + row) * *tw + x + w]
                        .copy_from_slice(&pixels[row * w..(row + 1) * w]);
                }
            } else {
                self.textures.insert(*id, (w, h, pixels));
            }
        }
    }
    fn render(&self, jobs: &[ClippedPrimitive], ppp: f32, size: Vec2) -> image::RgbaImage {
        let width = (size.x * ppp).round() as u32;
        let height = (size.y * ppp).round() as u32;
        let mut out = image::RgbaImage::from_pixel(width, height, image::Rgba([0, 0, 0, 255]));
        for job in jobs {
            let egui::epaint::Primitive::Mesh(mesh) = &job.primitive else {
                continue;
            };
            let texture = self.textures.get(&mesh.texture_id);
            let clip = job.clip_rect;
            for triangle in mesh.indices.chunks_exact(3) {
                let v = [
                    mesh.vertices[triangle[0] as usize],
                    mesh.vertices[triangle[1] as usize],
                    mesh.vertices[triangle[2] as usize],
                ];
                let pts = v.map(|v| v.pos * ppp);
                let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
                let area = cross(pts[1] - pts[0], pts[2] - pts[0]);
                if area.abs() < 0.001 {
                    continue;
                }
                let minx = pts
                    .iter()
                    .map(|p| p.x)
                    .fold(f32::INFINITY, f32::min)
                    .max(clip.left() * ppp)
                    .max(0.)
                    .floor() as u32;
                let miny = pts
                    .iter()
                    .map(|p| p.y)
                    .fold(f32::INFINITY, f32::min)
                    .max(clip.top() * ppp)
                    .max(0.)
                    .floor() as u32;
                let maxx = pts
                    .iter()
                    .map(|p| p.x)
                    .fold(0., f32::max)
                    .min(clip.right() * ppp)
                    .min(width as f32)
                    .ceil() as u32;
                let maxy = pts
                    .iter()
                    .map(|p| p.y)
                    .fold(0., f32::max)
                    .min(clip.bottom() * ppp)
                    .min(height as f32)
                    .ceil() as u32;
                for y in miny..maxy {
                    for x in minx..maxx {
                        let p = pos2(x as f32 + 0.5, y as f32 + 0.5);
                        let a = cross(pts[1] - p, pts[2] - p) / area;
                        let b = cross(pts[2] - p, pts[0] - p) / area;
                        let c = 1. - a - b;
                        if a < -0.00001 || b < -0.00001 || c < -0.00001 {
                            continue;
                        }
                        let uv =
                            v[0].uv.to_vec2() * a + v[1].uv.to_vec2() * b + v[2].uv.to_vec2() * c;
                        let tex = if let Some((tw, th, pixels)) = texture {
                            let tx = (uv.x * *tw as f32 - 0.5).clamp(0., (*tw - 1) as f32);
                            let ty = (uv.y * *th as f32 - 0.5).clamp(0., (*th - 1) as f32);
                            let ix = tx.floor() as usize;
                            let iy = ty.floor() as usize;
                            let fx = tx - ix as f32;
                            let fy = ty - iy as f32;
                            let colors = [
                                pixels[iy * tw + ix],
                                pixels[iy * tw + (ix + 1).min(tw - 1)],
                                pixels[(iy + 1).min(th - 1) * tw + ix],
                                pixels[(iy + 1).min(th - 1) * tw + (ix + 1).min(tw - 1)],
                            ];
                            std::array::from_fn::<_, 4, _>(|ch| {
                                colors[0][ch] as f32 * (1. - fx) * (1. - fy)
                                    + colors[1][ch] as f32 * fx * (1. - fy)
                                    + colors[2][ch] as f32 * (1. - fx) * fy
                                    + colors[3][ch] as f32 * fx * fy
                            })
                        } else {
                            [255.; 4]
                        };
                        let src = std::array::from_fn::<_, 4, _>(|ch| {
                            (v[0].color[ch] as f32 * a
                                + v[1].color[ch] as f32 * b
                                + v[2].color[ch] as f32 * c)
                                * tex[ch]
                                / 255.
                        });
                        let dest = out.get_pixel_mut(x, y);
                        for ch in 0..3 {
                            dest[ch] = (src[ch] + dest[ch] as f32 * (1. - src[3] / 255.))
                                .clamp(0., 255.) as u8;
                        }
                    }
                }
            }
        }
        out
    }
}
