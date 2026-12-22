//! The render thread publishes intent; game-thread hooks read it. No engine calls.
use crate::core::multi_shot;
use crate::game::prediction;
use crate::unity::Vec3;
use parking_lot::{Mutex, RwLock};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const SILENT_TTL: Duration = Duration::from_millis(120);
const MAX_SUBFRAME_COMP_SECS: f32 = 0.05;
const MAX_CUSTOM_SKIN_DATA_BYTES: usize = 24 * 1024 * 1024;
const MAX_CUSTOM_SKIN_NAME_CHARS: usize = 64;

#[derive(Debug, Clone)]
pub struct CustomSkinSyncRequest {
    pub id: i64,
    pub name: String,
    /// The existing base64-encoded PNG value from the game's local skin registry.
    pub skin: String,
}

impl CustomSkinSyncRequest {
    fn validate(&self) -> Result<(), String> {
        if self.id <= 0 {
            return Err("The selected skin has an invalid registry ID.".to_owned());
        }
        if self.name.trim().is_empty()
            || self.name.chars().count() > MAX_CUSTOM_SKIN_NAME_CHARS
            || self.name.contains('\0')
        {
            return Err("The selected skin name is empty, too long, or invalid.".to_owned());
        }
        if self.skin.is_empty()
            || self.skin.len() > MAX_CUSTOM_SKIN_DATA_BYTES
            || !self.skin.is_ascii()
            || self.skin.contains('\0')
            || !self
                .skin
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/' | b'='))
        {
            return Err(
                "The selected skin data is empty or is not a supported base64 PNG value."
                    .to_owned(),
            );
        }
        Ok(())
    }
}

#[derive(Default)]
struct CustomSkinSyncQueue {
    pending: Option<CustomSkinSyncRequest>,
    status: String,
}

static CUSTOM_SKIN_SYNC: OnceLock<Mutex<CustomSkinSyncQueue>> = OnceLock::new();

fn custom_skin_sync_queue() -> &'static Mutex<CustomSkinSyncQueue> {
    CUSTOM_SKIN_SYNC.get_or_init(|| {
        Mutex::new(CustomSkinSyncQueue {
            pending: None,
            status: "Cloud sync is idle.".to_owned(),
        })
    })
}

/// Publishes a single explicit cosmetic-sync request from the render/UI thread.
/// This function performs no Unity or IL2CPP calls.
pub fn queue_custom_skin_sync(request: CustomSkinSyncRequest) -> Result<(), String> {
    request.validate()?;
    let mut queue = custom_skin_sync_queue().lock();
    if queue.pending.is_some() {
        return Err(
            "A custom-skin sync request is already waiting for the game thread.".to_owned(),
        );
    }
    queue.pending = Some(request);
    queue.status = "Waiting for the game's main-thread progress updater.".to_owned();
    Ok(())
}

/// Consumed only by a Unity main-thread hook.
pub fn take_custom_skin_sync_request() -> Option<CustomSkinSyncRequest> {
    custom_skin_sync_queue().lock().pending.take()
}

pub fn set_custom_skin_sync_status(status: impl Into<String>) {
    let mut queue = custom_skin_sync_queue().lock();
    queue.status = status.into().chars().take(512).collect();
}

pub fn custom_skin_sync_status() -> String {
    custom_skin_sync_queue().lock().status.clone()
}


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

#[cfg(test)]
mod custom_skin_sync_request_tests {
    use super::CustomSkinSyncRequest;

    fn valid_request() -> CustomSkinSyncRequest {
        CustomSkinSyncRequest {
            id: 638_000_000_000_000_000,
            name: "Local test skin".to_owned(),
            skin: "iVBORw0KGgo=".to_owned(),
        }
    }

    #[test]
    fn accepts_a_well_formed_single_skin_request() {
        assert!(valid_request().validate().is_ok());
    }

    #[test]
    fn rejects_non_positive_skin_ids() {
        let mut request = valid_request();
        request.id = 0;
        assert!(request.validate().is_err());
    }

    #[test]
    fn rejects_empty_or_oversized_names() {
        let mut request = valid_request();
        request.name = "   ".to_owned();
        assert!(request.validate().is_err());

        request.name = "x".repeat(65);
        assert!(request.validate().is_err());
    }

    #[test]
    fn rejects_non_base64_skin_payloads() {
        let mut request = valid_request();
        request.skin = "not base64!".to_owned();
        assert!(request.validate().is_err());
    }

    #[test]
    fn rejects_nul_terminated_payloads() {
        let mut request = valid_request();
        request.name.push('\0');
        assert!(request.validate().is_err());

        request = valid_request();
        request.skin.push('\0');
        assert!(request.validate().is_err());
    }
}
