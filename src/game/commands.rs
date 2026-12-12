//! The render thread publishes intent; game-thread hooks read it. No engine calls.
use crate::core::multi_shot;
use crate::game::prediction;
use crate::unity::Vec3;
use parking_lot::RwLock;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const SILENT_TTL: Duration = Duration::from_millis(120);
const MAX_SUBFRAME_COMP_SECS: f32 = 0.05;

#[derive(Debug, Clone, Copy)]
pub struct AimPoint {
    /// Predicted aim point (with lead/arc from snapshot ballistics) for hitscan & camera aim.
    pub target: Vec3,
    /// Unpredicted raw world hitbox point so rocket/lob launches solve exact muzzle ballistics.
    pub raw_target: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub struct SilentTarget {
    pub shot_origin: Vec3,
    pub primary: AimPoint,
    /// Optional second target used during the second bullet of a multi-shot when the
    /// primary target is already a guaranteed one-bullet kill.
    pub followup: Option<AimPoint>,
    pub prediction_enabled: bool,
    pub updated_at: Instant,
}

impl SilentTarget {
    pub fn new(
        shot_origin: Vec3,
        primary: AimPoint,
        followup: Option<AimPoint>,
        prediction_enabled: bool,
    ) -> Self {
        Self {
            shot_origin,
            primary,
            followup,
            prediction_enabled,
            updated_at: Instant::now(),
        }
    }

    fn active_point(&self) -> AimPoint {
        if multi_shot::is_repeated_shot()
            && let Some(followup) = self.followup
        {
            followup
        } else {
            self.primary
        }
    }

    fn compensate(&self, point: Vec3, active: AimPoint) -> Option<Vec3> {
        let elapsed = self.updated_at.elapsed();
        if elapsed > SILENT_TTL {
            return None;
        }
        let dt = elapsed.as_secs_f32().min(MAX_SUBFRAME_COMP_SECS);
        Some(prediction::extrapolate_accelerated(
            point,
            active.velocity,
            active.acceleration,
            dt,
        ))
    }

    pub fn active_velocity(&self) -> Vec3 {
        self.active_point().velocity
    }

    pub fn active_acceleration(&self) -> Vec3 {
        self.active_point().acceleration
    }

    /// Returns the target position compensated for elapsed time since publication.
    pub fn live_target(&self) -> Option<Vec3> {
        let active = self.active_point();
        self.compensate(active.target, active)
    }

    /// Returns the unpredicted hitbox position compensated for sub-frame elapsed time.
    pub fn live_raw_target(&self) -> Option<Vec3> {
        let active = self.active_point();
        self.compensate(active.raw_target, active)
    }
}

static FIRE_TARGET: OnceLock<RwLock<Option<Instant>>> = OnceLock::new();
static VIEW_TARGET: OnceLock<RwLock<Option<(Vec3, f32, Instant)>>> = OnceLock::new();
static SILENT_TARGET: OnceLock<RwLock<Option<SilentTarget>>> = OnceLock::new();
static BURST_COUNT: AtomicUsize = AtomicUsize::new(1);

pub fn set_burst_count(count: usize) {
    BURST_COUNT.store(count.clamp(1, 10), Ordering::Release);
}

pub fn burst_count() -> usize {
    BURST_COUNT.load(Ordering::Acquire)
}

pub fn set_fire_target(active: bool) {
    set_fire_target_from_snapshot(active, Instant::now());
}

pub fn set_fire_target_from_snapshot(active: bool, snapshot_time: Instant) {
    *FIRE_TARGET.get_or_init(|| RwLock::new(None)).write() = active.then_some(snapshot_time);
}

pub fn fire_target_recent() -> bool {
    FIRE_TARGET
        .get_or_init(|| RwLock::new(None))
        .read()
        .is_some_and(|updated| updated.elapsed() < Duration::from_millis(100))
}

pub fn set_view_target(target: Option<(Vec3, f32)>) {
    *VIEW_TARGET.get_or_init(|| RwLock::new(None)).write() =
        target.map(|(position, factor)| (position, factor, Instant::now()));
}

pub fn view_target() -> Option<(Vec3, f32, Instant)> {
    *VIEW_TARGET.get_or_init(|| RwLock::new(None)).read()
}

pub fn set_silent_target(target: Option<SilentTarget>) {
    *SILENT_TARGET.get_or_init(|| RwLock::new(None)).write() = target;
}

pub fn silent_target() -> Option<SilentTarget> {
    *SILENT_TARGET.get_or_init(|| RwLock::new(None)).read()
}

static MULTI_SHOT_AVAILABLE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_multi_shot_available(available: bool) {
    MULTI_SHOT_AVAILABLE.store(available, std::sync::atomic::Ordering::Release);
}

pub fn multi_shot_available() -> bool {
    MULTI_SHOT_AVAILABLE.load(std::sync::atomic::Ordering::Acquire)
}

static MULTI_SHOT_ROCKETS_AVAILABLE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_multi_shot_rockets_available(available: bool) {
    MULTI_SHOT_ROCKETS_AVAILABLE.store(available, std::sync::atomic::Ordering::Release);
}

pub fn multi_shot_rockets_available() -> bool {
    MULTI_SHOT_ROCKETS_AVAILABLE.load(std::sync::atomic::Ordering::Acquire)
}

static WALLBANG_AVAILABLE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
pub fn set_wallbang_available(available: bool) {
    WALLBANG_AVAILABLE.store(available, std::sync::atomic::Ordering::Release);
}
pub fn wallbang_available() -> bool {
    WALLBANG_AVAILABLE.load(std::sync::atomic::Ordering::Acquire)
}
