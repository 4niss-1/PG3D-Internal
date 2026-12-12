//! Shared motion sampling for players and NPCs, independent of callback frequency.
use crate::unity::Vec3;
use std::time::Instant;
#[derive(Default)]
pub struct Motion {
    position: Option<Vec3>,
    at: Option<Instant>,
    measured_velocity: Option<Vec3>,
    pub velocity: Vec3,
    pub acceleration: Vec3,
}
impl Motion {
    pub fn observe(&mut self, position: Vec3, now: Instant) {
        if let (Some(previous), Some(at)) = (self.position, self.at) {
            let Some(elapsed) = now.checked_duration_since(at) else {
                return;
            };
            let dt = elapsed.as_secs_f32();
            if dt < 0.016 {
                return;
            }
            let measured = position.sub(previous).scale(1.0 / dt);
            if dt <= 0.25 && measured.len().is_finite() && measured.len() <= 50.0 {
                self.velocity = self.velocity.lerp(measured, 0.35);
                // Differentiating smoothed velocity invents acceleration while the
                // filter catches up, even when measured speed is constant.
                let acceleration = self.measured_velocity.map_or(Vec3::default(), |previous| {
                    measured.sub(previous).scale(1.0 / dt)
                });
                self.measured_velocity = Some(measured);
                self.acceleration = if acceleration.len() <= 60.0 {
                    self.acceleration.lerp(acceleration, 0.2)
                } else {
                    Vec3::default()
                };
            } else {
                self.velocity = Vec3::default();
                self.acceleration = Vec3::default();
                self.measured_velocity = None;
            }
        }
        self.position = Some(position);
        self.at = Some(now);
    }
}
#[cfg(test)]
#[path = "../../tests/movement/motion.rs"]
mod tests;
