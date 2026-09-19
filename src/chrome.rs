//! Resolution-independent 4Dwm frame geometry, shared by painting and hit testing.
use crate::widgets::FACE;
use bevy_egui::egui::*;

const EDGE: Color32 = Color32::from_rgb(32, 31, 25);
const HIGH: Color32 = Color32::from_rgb(250, 250, 240);
const LOW: Color32 = Color32::from_rgb(103, 101, 85);
const FRAME: f32 = 7.;
const CORNER: f32 = 31.;

pub struct Chrome {
    active_color: Color32,
    pub outer: Rect,
    pub title: Rect,
    pub menu: Rect,
    pub minimize: Rect,
    pub maximize: Rect,
    pub drag: Rect,
    pub body: Rect,
}
impl Chrome {
    pub fn new(outer: Rect, touch: bool) -> Self {
        let height = if touch { 44. } else { 22. };
        let frame = FRAME;
        let client_inset = frame + 1.;
        let title = Rect::from_min_size(
            outer.min + Vec2::splat(frame),
            vec2((outer.width() - 2. * frame).max(0.), height),
        );
        let width = height.min(title.width() / 3.);
        let [menu, drag, minimize, maximize] = title_cells(title, width);
        let body_min = pos2(outer.left() + client_inset, title.bottom() + 2.);
        let body = Rect::from_min_max(
            body_min,
            (outer.max - Vec2::splat(client_inset)).max(body_min),
        );
        Self {
            active_color: Color32::from_rgb(196, 194, 172),
            outer,
            title,
            menu,
            minimize,
            maximize,
            drag,
            body,
        }
    }
    pub fn with_active_color(mut self, rgb: [u8; 3]) -> Self {
        self.active_color = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        self
    }
    pub fn title_ink(&self, focused: bool) -> Color32 {
        let [r, g, b, _] = self.active_color.to_array();
        let brightness = 299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b);
        if focused && brightness < 128_000 {
            Color32::WHITE
        } else {
            crate::widgets::INK
        }
    }
    pub fn paint(&self, p: &Painter, focused: bool) {
        let r = self.outer;
        p.rect_filled(
            r.translate(vec2(2., 2.)),
            0.,
            Color32::from_black_alpha(100),
        );
        let face = if focused { self.active_color } else { FACE };
        let high = if focused {
            HIGH
        } else {
            Color32::from_gray(232)
        };
        let low = if focused { LOW } else { Color32::from_gray(96) };
        p.rect_filled(r, 0., face);
        edge(p, r, high, EDGE);
        edge(p, r.shrink(1.), high, low);
        // Fine two-tone stippling follows the seven-pixel frame on all sides.
        let mut mesh = Mesh::default();
        for band in 2..6 {
            for x in 2..(r.width() as usize).saturating_sub(2) {
                let shade = if (x + band) % 2 == 0 {
                    high
                } else {
                    low.lerp_to_gamma(face, 0.45)
                };
                for y in [band as f32, r.height() - 1. - band as f32] {
                    mesh.add_colored_rect(
                        Rect::from_min_size(r.min + vec2(x as f32, y), vec2(1., 1.)),
                        shade,
                    );
                }
            }
            for y in 6..(r.height() as usize).saturating_sub(6) {
                let shade = if (y + band) % 2 == 0 {
                    high
                } else {
                    low.lerp_to_gamma(face, 0.45)
                };
                for x in [band as f32, r.width() - 1. - band as f32] {
                    mesh.add_colored_rect(
                        Rect::from_min_size(r.min + vec2(x, y as f32), vec2(1., 1.)),
                        shade,
                    );
                }
            }
        }
        p.add(Shape::mesh(mesh));
        edge(p, r.shrink(FRAME - 1.), EDGE, high);
        // Engraved transverse seams divide the frame into four L-shaped grips.
        for x in [r.left() + CORNER, r.right() - CORNER] {
            for y in [r.top() + 1., r.bottom() - FRAME] {
                p.line_segment(
                    [pos2(x, y), pos2(x, y + FRAME - 2.)],
                    Stroke::new(1.0_f32, low),
                );
                p.line_segment(
                    [pos2(x + 1., y), pos2(x + 1., y + FRAME - 2.)],
                    Stroke::new(1.0_f32, high),
                );
            }
        }
        for y in [r.top() + CORNER, r.bottom() - CORNER] {
            for x in [r.left() + 1., r.right() - FRAME] {
                p.line_segment(
                    [pos2(x, y), pos2(x + FRAME - 2., y)],
                    Stroke::new(1.0_f32, low),
                );
                p.line_segment(
                    [pos2(x, y + 1.), pos2(x + FRAME - 2., y + 1.)],
                    Stroke::new(1.0_f32, high),
                );
            }
        }
        p.rect_filled(self.body, 0., FACE);
        p.rect_filled(self.title, 0., face);
        edge(p, self.title, high, low);
        for x in [
            self.menu.right(),
            self.minimize.left(),
            self.maximize.left(),
        ] {
            p.line_segment(
                [pos2(x, self.title.top()), pos2(x, self.title.bottom())],
                Stroke::new(1.0_f32, low),
            );
            p.line_segment(
                [
                    pos2(x + 1., self.title.top()),
                    pos2(x + 1., self.title.bottom()),
                ],
                Stroke::new(1.0_f32, high),
            );
        }
    }
    pub fn button(&self, p: &Painter, rect: Rect, kind: usize, pressed: bool, focused: bool) {
        let high = if focused {
            HIGH
        } else {
            Color32::from_gray(232)
        };
        let low = if focused { LOW } else { Color32::from_gray(96) };
        let (high, low) = if pressed { (low, high) } else { (high, low) };
        edge(p, rect, high, low);
        let c = rect.center() + if pressed { vec2(1., 1.) } else { Vec2::ZERO };
        let glyph = match kind {
            0 => Rect::from_center_size(c, vec2(15., 4.)),
            1 => Rect::from_center_size(c, vec2(4., 4.)),
            _ => Rect::from_center_size(c, vec2(14., 15.)),
        };
        p.rect_filled(glyph, 0., if focused { self.active_color } else { FACE });
        edge(p, glyph, EDGE, high);
        if kind == 2 {
            edge(p, glyph.shrink(1.), high, low);
        }
    }
}
fn edge(p: &Painter, r: Rect, high: Color32, low: Color32) {
    p.line_segment([r.left_bottom(), r.left_top()], Stroke::new(1.0_f32, high));
    p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0_f32, high));
    p.line_segment([r.right_top(), r.right_bottom()], Stroke::new(1.0_f32, low));
    p.line_segment(
        [r.right_bottom(), r.left_bottom()],
        Stroke::new(1.0_f32, low),
    );
}

// The same native Clay rectangles drive painting and hit targets.
fn title_cells(title: Rect, width: f32) -> [Rect; 4] {
    use crate::clay::{Id, Measure, Sizing, Style};
    let mut layout = crate::clay::Layout::new();
    layout
        .add(
            Id(0),
            None,
            Style {
                sizing: [Sizing::Fixed(title.width()), Sizing::Fixed(title.height())],
                ..Style::default()
            },
            Measure::default(),
        )
        .expect("finite title geometry");
    for (index, sizing) in [
        Sizing::Fixed(width),
        Sizing::GROW,
        Sizing::Fixed(width),
        Sizing::Fixed(width),
    ]
    .into_iter()
    .enumerate()
    {
        layout
            .add(
                Id(index as u64 + 1),
                Some(Id(0)),
                Style {
                    sizing: [sizing, Sizing::GROW],
                    ..Style::default()
                },
                Measure::default(),
            )
            .expect("unique title cell");
    }
    layout
        .compute(crate::clay::Rect {
            position: [title.left(), title.top()],
            size: [title.width(), title.height()],
        })
        .expect("finite title viewport");
    std::array::from_fn(|index| {
        let rect = layout
            .rect(Id(index as u64 + 1))
            .expect("title cell exists");
        Rect::from_min_size(
            pos2(rect.position[0], rect.position[1]),
            vec2(rect.size[0], rect.size[1]),
        )
    })
}

/// Resize targets use the same corner span as the painted frame seams.
pub fn resize_regions(r: Rect, touch: bool) -> Vec<(Rect, [f32; 2], CursorIcon)> {
    let span = if touch { 44. } else { CORNER };
    let thickness = if touch { 14. } else { FRAME };
    let mut regions = vec![
        (
            Rect::from_min_max(
                r.min + vec2(0., span),
                r.left_bottom() + vec2(thickness, -span),
            ),
            [-1., 0.],
            CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(
                r.right_top() + vec2(-thickness, span),
                r.max - vec2(0., span),
            ),
            [1., 0.],
            CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(r.min + vec2(span, 0.), r.right_top() + vec2(-span, FRAME)),
            [0., -1.],
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                r.left_bottom() + vec2(span, -thickness),
                r.max - vec2(span, 0.),
            ),
            [0., 1.],
            CursorIcon::ResizeVertical,
        ),
    ];
    for (point, direction, cursor) in [
        (r.left_top(), [-1., -1.], CursorIcon::ResizeNwSe),
        (r.right_top(), [1., -1.], CursorIcon::ResizeNeSw),
        (r.left_bottom(), [-1., 1.], CursorIcon::ResizeNeSw),
        (r.right_bottom(), [1., 1.], CursorIcon::ResizeNwSe),
    ] {
        for size in [vec2(span, thickness), vec2(thickness, span)] {
            let origin = point
                - vec2(
                    if direction[0] > 0. { size.x } else { 0. },
                    if direction[1] > 0. { size.y } else { 0. },
                );
            regions.push((Rect::from_min_size(origin, size), direction, cursor));
        }
        // Lower corners have no title buttons: retain broad touch drag targets.
        if touch && direction[1] > 0. {
            let size = vec2(36., 36.);
            let origin = point - vec2(if direction[0] > 0. { size.x } else { 0. }, size.y);
            regions.push((Rect::from_min_size(origin, size), direction, cursor));
        }
    }
    regions
}
