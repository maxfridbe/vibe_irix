//! Perspective triangle renderer with world-space lighting and surface picking.
use super::geometry::{self, Triangle};
use bevy::math::Vec3;
use bevy_egui::egui::*;
use chess::{Board, ChessMove, Color, File, Piece, Rank, Square};
use std::sync::OnceLock;
#[derive(Clone)]
pub(super) struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: 0.72,
            distance: 12.5,
        }
    }
}
struct Projection {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    rect: Rect,
}
impl Projection {
    fn new(rect: Rect, camera: &Camera, flipped: bool) -> Self {
        let yaw = camera.yaw + if flipped { std::f32::consts::PI } else { 0. };
        let eye = Vec3::new(
            yaw.sin() * camera.pitch.cos(),
            camera.pitch.sin(),
            yaw.cos() * camera.pitch.cos(),
        ) * camera.distance;
        let forward = -eye.normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        Self {
            eye,
            right,
            up,
            forward,
            rect,
        }
    }
    fn point(&self, p: Vec3) -> (Pos2, f32) {
        let delta = p - self.eye;
        let depth = delta.dot(self.forward);
        let scale = self.rect.width().min(self.rect.height()) * 1.35 / depth.max(0.1);
        (
            self.rect.center() + vec2(delta.dot(self.right), -delta.dot(self.up)) * scale,
            depth,
        )
    }
}
struct Face {
    layer: u8,
    points: [Pos2; 3],
    depth: [f32; 3],
    color: Color32,
    square: Option<Square>,
}
pub(super) struct Scene {
    faces: Vec<Face>,
    pub centers: Vec<(Square, Pos2)>,
}
fn templates() -> &'static [Vec<Triangle>; 6] {
    static MESHES: OnceLock<[Vec<Triangle>; 6]> = OnceLock::new();
    MESHES.get_or_init(|| {
        [
            Piece::Pawn,
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
            Piece::King,
        ]
        .map(geometry::piece)
    })
}
impl Scene {
    pub fn new(
        rect: Rect,
        board: &Board,
        flipped: bool,
        selected: Option<Square>,
        legal: &[ChessMove],
        camera: &Camera,
    ) -> Self {
        let projection = Projection::new(rect, camera, flipped);
        let mut scene = Self {
            faces: Vec::with_capacity(30000),
            centers: Vec::with_capacity(64),
        };
        let mut base = Vec::new();
        geometry::cuboid(
            &mut base,
            Vec3::new(-4.2, -0.28, -4.2),
            Vec3::new(4.2, -0.03, 4.2),
        );
        scene.add(
            &projection,
            &base,
            Vec3::ZERO,
            Color32::from_rgb(87, 63, 34),
            None,
            0,
        );
        for row in 0..8 {
            for file in 0..8 {
                let square = Square::make_square(Rank::from_index(7 - row), File::from_index(file));
                let center = Vec3::new(file as f32 - 3.5, 0., row as f32 - 3.5);
                scene.centers.push((
                    square,
                    projection
                        .point(
                            center
                                + Vec3::Y
                                    * if board.piece_on(square).is_some() {
                                        0.35
                                    } else {
                                        0.01
                                    },
                        )
                        .0,
                ));
                let color = if Some(square) == selected {
                    Color32::from_rgb(192, 158, 44)
                } else if legal.iter().any(|mv| mv.get_dest() == square) {
                    Color32::from_rgb(68, 135, 100)
                } else if (file + row) % 2 == 0 {
                    Color32::from_gray(242)
                } else {
                    Color32::from_gray(30)
                };
                let a = center + Vec3::new(-0.5, 0., -0.5);
                let b = center + Vec3::new(-0.5, 0., 0.5);
                let c = center + Vec3::new(0.5, 0., 0.5);
                let d = center + Vec3::new(0.5, 0., -0.5);
                scene.add(
                    &projection,
                    &[Triangle([a, b, c]), Triangle([a, c, d])],
                    Vec3::ZERO,
                    color,
                    Some(square),
                    1,
                );
                if let Some(kind) = board.piece_on(square) {
                    let color = if board.color_on(square) == Some(Color::White) {
                        Color32::from_rgb(230, 166, 32)
                    } else {
                        Color32::from_rgb(145, 47, 176)
                    };
                    scene.add(
                        &projection,
                        &templates()[kind.to_index()],
                        center,
                        color,
                        Some(square),
                        2,
                    );
                }
            }
        }
        scene.faces.sort_by(|a, b| {
            a.layer.cmp(&b.layer).then_with(|| {
                b.depth
                    .iter()
                    .sum::<f32>()
                    .total_cmp(&a.depth.iter().sum::<f32>())
            })
        });
        scene
    }
    fn add(
        &mut self,
        projection: &Projection,
        triangles: &[Triangle],
        offset: Vec3,
        color: Color32,
        square: Option<Square>,
        layer: u8,
    ) {
        let light = Vec3::new(-0.5, 1., 0.6).normalize();
        for triangle in triangles {
            let vertices = triangle.0.map(|v| v + offset);
            let normal = (vertices[1] - vertices[0])
                .cross(vertices[2] - vertices[0])
                .normalize_or_zero();
            if normal == Vec3::ZERO {
                continue;
            }
            let center = (vertices[0] + vertices[1] + vertices[2]) / 3.;
            let view = (projection.eye - center).normalize();
            // Meshes are closed; orient lighting toward the visible surface.
            let normal = if normal.dot(view) < 0. {
                -normal
            } else {
                normal
            };
            let specular = (light + view).normalize().dot(normal).max(0.).powi(30) * 0.38;
            let illumination = 0.28 + 0.72 * normal.dot(light).max(0.);
            let shade = |v: u8| ((v as f32 * illumination + 255. * specular).min(255.)) as u8;
            let projected = vertices.map(|v| projection.point(v));
            if projected.iter().any(|(_, depth)| *depth <= 0.1) {
                continue;
            }
            self.faces.push(Face {
                layer,
                points: projected.map(|(p, _)| p),
                depth: projected.map(|(_, d)| d),
                color: Color32::from_rgb(shade(color.r()), shade(color.g()), shade(color.b())),
                square,
            });
        }
    }
    pub fn paint(&self, painter: &Painter, rect: Rect) {
        let painter = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        painter.rect_filled(rect, 0., Color32::from_rgb(0, 82, 123));
        let mut mesh = Mesh::default();
        for face in &self.faces {
            let index = mesh.vertices.len() as u32;
            for point in face.points {
                mesh.colored_vertex(point, face.color);
            }
            mesh.add_triangle(index, index + 1, index + 2);
        }
        painter.add(Shape::mesh(mesh));
    }
    pub fn pick(&self, point: Pos2) -> Option<Square> {
        let mut nearest = f32::INFINITY;
        let mut square = None;
        for face in &self.faces {
            let [a, b, c] = face.points;
            let ab = b - a;
            let ac = c - a;
            let ap = point - a;
            let determinant = ab.x * ac.y - ab.y * ac.x;
            if determinant.abs() < 0.00001 {
                continue;
            }
            let u = (ap.x * ac.y - ap.y * ac.x) / determinant;
            let v = (ab.x * ap.y - ab.y * ap.x) / determinant;
            if u < 0. || v < 0. || u + v > 1. {
                continue;
            }
            let depth = 1. / ((1. - u - v) / face.depth[0] + u / face.depth[1] + v / face.depth[2]);
            if depth < nearest {
                nearest = depth;
                square = face.square;
            }
        }
        square
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn board_picking_tracks_orbit_and_piece_surfaces() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(900., 600.));
        for yaw in [0., 0.6, 2.2] {
            let camera = Camera {
                yaw,
                ..Default::default()
            };
            let board = Board::default();
            let scene = Scene::new(rect, &board, false, None, &[], &camera);
            let projection = Projection::new(rect, &camera, false);
            let center = projection.point(Vec3::new(0.5, 0., 0.5)).0;
            assert_eq!(scene.pick(center), Some(Square::E4));
            let pawn = projection.point(Vec3::new(0.5, 0.76, 2.5)).0;
            assert_eq!(scene.pick(pawn), Some(Square::E2));
        }
    }
}
