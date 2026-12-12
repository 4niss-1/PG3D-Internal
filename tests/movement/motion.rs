use super::*;
use std::time::Duration;
#[test]
fn constant_motion_does_not_create_acceleration_from_velocity_smoothing() {
    let start = Instant::now();
    let mut motion = Motion::default();
    for frame in 0..10 {
        motion.observe(
            Vec3 {
                x: frame as f32 * 0.1,
                y: 0.0,
                z: 0.0,
            },
            start + Duration::from_millis(frame * 20),
        );
        assert!(
            motion.acceleration.len() < 0.001,
            "constant speed produced acceleration: {:?}",
            motion.acceleration
        );
    }
}
#[test]
fn acceleration_uses_measured_velocity_and_resets_after_a_gap() {
    let start = Instant::now();
    let mut motion = Motion::default();
    for (millis, x) in [(0, 0.0), (100, 0.1), (200, 0.3)] {
        motion.observe(
            Vec3 { x, y: 0.0, z: 0.0 },
            start + Duration::from_millis(millis),
        );
    }
    // Measured speeds are 1 and 2 m/s: acceleration is 10 m/s²,
    // followed by the existing 0.2 acceleration smoothing.
    assert!((motion.acceleration.x - 2.0).abs() < 0.001);
    for (millis, x) in [(1000, 1.0), (1100, 1.4)] {
        motion.observe(
            Vec3 { x, y: 0.0, z: 0.0 },
            start + Duration::from_millis(millis),
        );
        assert_eq!(motion.acceleration.len_sq(), 0.0);
    }
}

#[test]
fn fast_callbacks_accumulate_time_instead_of_freezing_npc_velocity() {
    let start = Instant::now();
    let mut motion = Motion::default();
    for frame in 0..20 {
        let time = frame as f32 * 0.008;
        motion.observe(
            Vec3 {
                x: time * 5.0,
                y: 0.0,
                z: 0.0,
            },
            start + Duration::from_millis(frame * 8),
        );
    }
    assert!(motion.velocity.x > 4.0 && motion.velocity.x <= 5.0);
}
#[test]
fn teleports_and_missing_samples_clear_stale_prediction() {
    let start = Instant::now();
    let mut motion = Motion::default();
    motion.observe(Vec3::default(), start);
    motion.observe(
        Vec3 {
            x: 0.1,
            y: 0.0,
            z: 0.0,
        },
        start + Duration::from_millis(20),
    );
    assert!(motion.velocity.x > 0.0);
    motion.observe(
        Vec3 {
            x: 50.0,
            y: 0.0,
            z: 0.0,
        },
        start + Duration::from_millis(40),
    );
    assert_eq!(motion.velocity.len_sq(), 0.0);
    assert_eq!(motion.acceleration.len_sq(), 0.0);
    motion.observe(
        Vec3 {
            x: 50.1,
            y: 0.0,
            z: 0.0,
        },
        start + Duration::from_secs(1),
    );
    assert_eq!(motion.velocity.len_sq(), 0.0);
}
