//! Shared graphics clock. Slow mode affects animation, never input or wall time.
use bevy_egui::egui::{Context, Id};

#[derive(Clone, Copy, Debug)]
pub struct GraphicsTime {
    pub elapsed: f64,
    pub delta: f32,
    pub scale: f32,
}
impl Default for GraphicsTime {
    fn default() -> Self {
        Self {
            elapsed: 0.,
            delta: 1. / 60.,
            scale: 1.,
        }
    }
}
impl GraphicsTime {
    pub fn advance(&mut self, seconds: f32, slow: bool, speed: f32) {
        self.scale = if slow && speed.is_finite() {
            speed.clamp(0.05, 1.)
        } else {
            1.
        };
        self.delta = if seconds.is_finite() {
            seconds.clamp(0., 0.1) * self.scale
        } else {
            0.
        };
        self.elapsed += f64::from(self.delta);
    }
}
pub fn tick(ctx: &Context, slow: bool, speed: f32) {
    let delta = ctx.input(|i| i.stable_dt);
    ctx.data_mut(|data| {
        data.get_temp_mut_or_default::<GraphicsTime>(Id::new("graphics-clock"))
            .advance(delta, slow, speed)
    });
}
/// Use this for 3D camera easing, fly-throughs and animated scene objects.
pub fn clock(ctx: &Context) -> GraphicsTime {
    ctx.data(|data| data.get_temp(Id::new("graphics-clock")))
        .unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slow_clock_is_continuous_and_scales_motion() {
        let mut time = GraphicsTime::default();
        time.advance(0.02, true, 0.1);
        assert!((time.delta - 0.002).abs() < 0.00001);
        let before = time.elapsed;
        time.advance(0.02, false, 0.1);
        assert!((time.elapsed - before - 0.02).abs() < 0.00001);
        time.advance(f32::NAN, true, f32::NAN);
        assert!(time.elapsed.is_finite());
    }
}
