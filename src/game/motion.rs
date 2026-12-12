//! Shared motion sampling for players and NPCs, independent of callback frequency.
use crate::unity::Vec3;
use std::time::Instant;

const MIN_SAMPLE_INTERVAL: f32 = 0.016;
const MAX_SAMPLE_INTERVAL: f32 = 0.1;
const MAX_TARGET_SPEED: f32 = 25.0;
const MAX_TARGET_ACCELERATION: f32 = 20.0;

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
            if dt < MIN_SAMPLE_INTERVAL {
                return;
            }
            let measured = position.sub(previous).scale(1.0 / dt);
            if dt <= MAX_SAMPLE_INTERVAL
                && measured.len().is_finite()
                && measured.len() <= MAX_TARGET_SPEED
            {
                self.velocity = self.velocity.lerp(measured, 0.35);
                // Differentiating smoothed velocity invents acceleration while the
                // filter catches up, even when measured speed is constant.
                let acceleration = self.measured_velocity.map_or(Vec3::default(), |previous| {
                    measured.sub(previous).scale(1.0 / dt)
                });
                self.measured_velocity = Some(measured);
                self.acceleration = if acceleration.len() <= MAX_TARGET_ACCELERATION {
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
