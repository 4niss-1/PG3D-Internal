use crate::unity::Vec3;

const MAX_FLIGHT_TIME: f32 = 3.0;
/// Bound motion lead when projectile flight time or sampled target motion is unreliable.
const MAX_TARGET_LEAD: f32 = 12.0;

pub fn extrapolate(position: Vec3, velocity: Vec3, seconds: f32) -> Vec3 {
    if !seconds.is_finite() || !velocity.len().is_finite() {
        return position;
    }
    position.add(velocity.scale(seconds.clamp(0.0, 0.2)))
}

pub fn extrapolate_accelerated(
    position: Vec3,
    velocity: Vec3,
    acceleration: Vec3,
    seconds: f32,
) -> Vec3 {
    let position = extrapolate(position, velocity, seconds);
    if !seconds.is_finite() || !acceleration.len().is_finite() || acceleration.len() > 60.0 {
        return position;
    }
    let time = seconds.clamp(0.0, 0.2);
    position.add(acceleration.scale(0.5 * time * time))
}

/// Solves exact projectile intercept time `t` for a linearly moving target (`|d + v*t| = s*t`)
/// and refines `t` for optional vertical gravity drop (`+0.5 * g * t^2`).
pub fn predict_intercept(
    origin: Vec3,
    target: Vec3,
    velocity: Vec3,
    speed: f32,
    gravity: f32,
) -> Vec3 {
    predict_intercept_accelerated(origin, target, velocity, Vec3::default(), speed, gravity)
}

/// Acceleration is extrapolated for a bounded horizon, then velocity is held.
/// Solve the earliest reachable ballistic arc, rather than iterating a distance guess.
pub fn predict_intercept_accelerated(
    origin: Vec3,
    target: Vec3,
    velocity: Vec3,
    acceleration: Vec3,
    speed: f32,
    gravity: f32,
) -> Vec3 {
    if !speed.is_finite() || speed <= 1e-3 || !velocity.len().is_finite() {
        return target;
    }
    let acceleration = if acceleration.len().is_finite() && acceleration.len() <= 60.0 {
        acceleration
    } else {
        Vec3::default()
    };
    let gravity = if gravity.is_finite() {
        gravity.max(0.0)
    } else {
        0.0
    };
    let aim_at = |time: f32| {
        let horizon = time.min(0.35);
        let displacement = horizon * (time - 0.5 * horizon);
        let target_motion = velocity.scale(time).add(acceleration.scale(displacement));
        let motion_len = target_motion.len();
        let target_motion = if !motion_len.is_finite() {
            Vec3::default()
        } else if motion_len > MAX_TARGET_LEAD {
            target_motion.scale(MAX_TARGET_LEAD / motion_len)
        } else {
            target_motion
        };
        target.add(target_motion).add_y(0.5 * gravity * time * time)
    };
    if gravity == 0.0 && acceleration.len_sq() < 1e-8 {
        return solve_linear_intercept_time(target.sub(origin), velocity, speed)
            .filter(|time| *time <= MAX_FLIGHT_TIME)
            .map_or(target, aim_at);
    }
    let mut lower = 0.0;
    for step in 1..=96 {
        let mut upper = MAX_FLIGHT_TIME * step as f32 / 96.0;
        if origin.distance(aim_at(upper)) <= speed * upper {
            for _ in 0..20 {
                let middle = (lower + upper) * 0.5;
                if origin.distance(aim_at(middle)) > speed * middle {
                    lower = middle;
                } else {
                    upper = middle;
                }
            }
            return aim_at((lower + upper) * 0.5);
        }
        lower = upper;
    }
    target
}

fn solve_linear_intercept_time(rel_pos: Vec3, vel: Vec3, speed: f32) -> Option<f32> {
    let a = vel.len_sq() - speed * speed;
    let b = 2.0 * rel_pos.dot(vel);
    let c = rel_pos.len_sq();

    if c <= 1e-8 {
        return Some(0.0);
    }

    if a.abs() < 1e-6 {
        return if b < -1e-6 { Some(-c / b) } else { None };
    }

    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }

    let sqrt_disc = disc.sqrt();
    let t1 = (-b - sqrt_disc) / (2.0 * a);
    let t2 = (-b + sqrt_disc) / (2.0 * a);

    match (t1 > 0.0, t2 > 0.0) {
        (true, true) => Some(t1.min(t2)),
        (true, false) => Some(t1),
        (false, true) => Some(t2),
        (false, false) => None,
    }
}

/// Maximum distance between a shot ray's initial origin (camera/muzzle) and local head.
const INITIAL_ORIGIN_RADIUS: f32 = 4.5;
/// Maximum perpendicular drift for wallbreak continuation rays along `shot_origin -> target`.
const WALLBREAK_CORRIDOR_RADIUS: f32 = 0.75;

/// Returns `true` if a game raycast at `ray_origin` belongs to the local player's shot:
/// either an initial camera/muzzle ray near `shot_origin`, or a wallbreak continuation
/// ray stepped forward along the `shot_origin -> target` segment.
pub fn should_redirect_ray(ray_origin: Vec3, shot_origin: Vec3, target: Vec3) -> bool {
    if ray_origin.distance(shot_origin) <= INITIAL_ORIGIN_RADIUS {
        return true;
    }
    let seg = target.sub(shot_origin);
    let seg_len = seg.len();
    if !seg_len.is_finite() || seg_len <= INITIAL_ORIGIN_RADIUS {
        return false;
    }
    let seg_dir = seg.scale(1.0 / seg_len);
    let rel = ray_origin.sub(shot_origin);
    let proj = rel.dot(seg_dir);
    if proj <= 0.0 || proj >= seg_len {
        return false;
    }
    let closest = shot_origin.add(seg_dir.scale(proj));
    ray_origin.distance(closest) <= WALLBREAK_CORRIDOR_RADIUS
}

#[cfg(test)]
#[path = "../../tests/aim/prediction.rs"]
mod tests;
