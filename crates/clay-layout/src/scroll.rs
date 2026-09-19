//! Host-neutral bounded scroll physics, with explicit gesture lifecycle.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrollState {
    pub offset: [f32; 2],
    velocity: [f32; 2],
    dragging: bool,
}
impl ScrollState {
    pub fn begin_drag(&mut self) {
        self.dragging = true;
        self.velocity = [0.; 2];
    }
    pub fn drag(&mut self, delta: [f32; 2], seconds: f32, limit: [f32; 2]) {
        if !seconds.is_finite() || seconds <= 0. || !delta.iter().all(|v| v.is_finite()) {
            return;
        }
        for (axis, delta) in delta.into_iter().enumerate() {
            self.offset[axis] -= delta;
            self.velocity[axis] = (-delta / seconds).clamp(-4000., 4000.);
        }
        self.clamp(limit);
    }
    pub fn end_drag(&mut self) {
        self.dragging = false;
    }
    pub fn stop(&mut self) {
        self.velocity = [0.; 2];
        self.dragging = false;
    }
    pub fn wheel(&mut self, delta: [f32; 2], limit: [f32; 2]) {
        self.stop();
        for (axis, delta) in delta.into_iter().enumerate() {
            if delta.is_finite() {
                self.offset[axis] -= delta;
            }
        }
        self.clamp(limit);
    }
    /// Returns whether another frame is needed. Exponential decay is time-based.
    pub fn tick(&mut self, seconds: f32, limit: [f32; 2]) -> bool {
        if !seconds.is_finite() || seconds <= 0. {
            return false;
        }
        if !self.dragging {
            let decay = (-8. * seconds.min(0.25)).exp();
            for axis in 0..2 {
                self.offset[axis] += self.velocity[axis] * (1. - decay) / 8.;
                self.velocity[axis] *= decay;
                if self.velocity[axis].abs() < 1. {
                    self.velocity[axis] = 0.;
                }
            }
        }
        self.clamp(limit);
        !self.dragging && self.velocity != [0.; 2]
    }
    fn clamp(&mut self, limit: [f32; 2]) {
        for (axis, limit) in limit.into_iter().enumerate() {
            let limit = if limit.is_finite() { limit.max(0.) } else { 0. };
            let before = self.offset[axis];
            self.offset[axis] = if before.is_finite() {
                before.clamp(0., limit)
            } else {
                0.
            };
            if before != self.offset[axis] {
                self.velocity[axis] = 0.;
            }
        }
    }
}
