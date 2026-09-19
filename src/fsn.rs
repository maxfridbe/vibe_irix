//! Serializable FSN view preferences, separate from rendering and scan workers.
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Camera {
    pub yaw: f32,
    pub tilt: f32,
    pub zoom: f32,
    pub pan: [f32; 2],
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.,
            tilt: 0.65,
            zoom: 1.,
            pan: [0.; 2],
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub camera: Camera,
    pub marks: Vec<String>,
    pub recursive: bool,
    pub orbit: bool,
    pub directories_only: bool,
    pub minimum_bytes: u64,
    /// Zero disables age filtering. Unknown ages stay visible.
    pub recent_days: u32,
}
impl Settings {
    pub fn sanitize(&mut self) {
        if ![
            self.camera.yaw,
            self.camera.tilt,
            self.camera.zoom,
            self.camera.pan[0],
            self.camera.pan[1],
        ]
        .iter()
        .all(|n| n.is_finite())
        {
            self.camera = Camera::default();
        }
        self.camera.yaw %= std::f32::consts::TAU;
        self.camera.tilt = self.camera.tilt.clamp(0.25, 1.4);
        self.camera.zoom = self.camera.zoom.clamp(0.02, 2.);
        self.camera.pan = self.camera.pan.map(|n| n.clamp(-100., 100.));
        self.marks.retain(|p| p.starts_with('/') && p.len() <= 4096);
        self.marks.truncate(32);
        self.recent_days = self.recent_days.min(36500);
    }
}
