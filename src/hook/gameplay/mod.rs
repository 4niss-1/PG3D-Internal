use std::ffi::c_void;
use std::ptr;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use hudhook::mh::{MH_CreateHook, MH_DisableHook, MH_EnableHook};
use parking_lot::{Mutex, RwLock};

use crate::config::{self, AntiAimPitch};
use crate::game::runtime::GameRuntime;
use crate::game::state::PlayerRegistry;
use crate::il2cpp::Object;
use crate::unity::{Quat, Ray, Vec3};

type FnConnectionFailure = unsafe extern "C" fn(Object, i32, *const c_void);
type FnJoinFailure = unsafe extern "C" fn(Object, bool, *const c_void);
type FnScopeValue = unsafe extern "C" fn(Object, *const c_void) -> f32;

type FnHitmarker2 = unsafe extern "C" fn(Object, bool, bool, *const c_void);
type FnHitmarker3 = unsafe extern "C" fn(Object, bool, bool, bool, *const c_void);
type FnCharacterMove = unsafe extern "C" fn(Object, Vec3, *const c_void) -> i32;
type FnSetFov = unsafe extern "C" fn(Object, f32, *const c_void);
type FnSynchSerialize = unsafe extern "C" fn(Object, Object, *const c_void, *const c_void);
type FnPlayerUpdate = unsafe extern "C" fn(Object, *const c_void);
type FnShootRocket = unsafe extern "C" fn(
    Object,
    Object,
    *const c_void,
    *const c_void,
    *const c_void,
    *const c_void,
);
type FnMoveNext = unsafe extern "C" fn(Object, *const c_void) -> bool;
type FnEmission = unsafe extern "C" fn(Object, Object, *const c_void);
const EMISSION_COUNT: usize = crate::sdk::weapon::EMISSION_COUNT;

type FnWeaponUpdate = unsafe extern "C" fn(Object, *const c_void);
type FnRocketUpdate = unsafe extern "C" fn(Object, *const c_void);

// PhysicsScene::Internal_Raycast_Injected(in PhysicsScene, in Ray, float maxDist, ref RaycastHit, int mask, QueryTriggerInteraction)
type FnRaycast = unsafe extern "C" fn(
    *const c_void,
    *const Ray,
    f32,
    *mut c_void,
    i32,
    i32,
    *const c_void,
) -> bool;

// Physics::Internal_RaycastAll_Injected(in PhysicsScene, in Ray, float maxDist, int mask, QueryTriggerInteraction, out BlittableArrayWrapper)
type FnRaycastAll =
    unsafe extern "C" fn(*const c_void, *const Ray, f32, i32, i32, *mut c_void, *const c_void);

// PhysicsScene::Internal_RaycastNonAlloc_Injected(in PhysicsScene, in Ray, ref ManagedSpanWrapper, float maxDist, int mask, QueryTriggerInteraction)
type FnRaycastNonAlloc = unsafe extern "C" fn(
    *const c_void,
    *const Ray,
    *mut c_void,
    f32,
    i32,
    i32,
    *const c_void,
) -> i32;

struct HookState {
    runtime: GameRuntime,
    world_originals: [Option<FnPlayerUpdate>; crate::sdk::world::CLASS_COUNT],
    hook_addrs: Vec<usize>,
    set_fov_orig: FnSetFov,
    player_update_orig: FnPlayerUpdate,
    sniper_shot_impulse_update_orig: Option<FnPlayerUpdate>,
    player_fixed_update_orig: Option<FnPlayerUpdate>,
    shoot_rocket_orig: Option<FnShootRocket>,
    rocket_wallbang_callback_originals:
        [Option<crate::sdk::weapon::wallbang_projectile::FnRocketWallbangCallback>; 4],
    rocket_multi_shot_original: Option<FnMoveNext>,
    continuous_emission_original: Option<FnPlayerUpdate>,
    emission_originals: [Option<FnEmission>; EMISSION_COUNT],
    wallbang_ballistic_fixed_update_original: Option<wallbang_ballistic::FnBallisticFixedUpdate>,
    wallbang_ballistic_start_bullet_original: Option<wallbang_ballistic::FnBallisticStartBullet>,
    wallbang_effect_original: Option<wallbang_effect::FnEffectQuery>,
    wallbang_obstruction_original: Option<crate::sdk::weapon::FnWallbangObstruction>,
    synch_serialize_orig: Option<FnSynchSerialize>,
    weapon_update_orig: Option<FnWeaponUpdate>,
    rocket_update_orig: Option<FnRocketUpdate>,
    rocket_fixed_update_orig: Option<FnRocketUpdate>,
    raycast_orig: Option<FnRaycast>,
    raycast_all_orig: Option<FnRaycastAll>,
    raycast_non_alloc_orig: Option<FnRaycastNonAlloc>,
    animation_tps_mode_orig: Option<unsafe extern "C" fn(Object, *const c_void) -> bool>,
    animation_fps_mode_orig: Option<unsafe extern "C" fn(Object, *const c_void) -> bool>,
    animation_late_orig: Option<FnPlayerUpdate>,
    pre_cull_orig: Option<FnPlayerUpdate>,
    skin_late_orig: Option<FnPlayerUpdate>,
    character_move_orig: Option<FnCharacterMove>,
    scope_sensitivity_orig: Option<FnScopeValue>,
    hitmarker_2_orig: Option<FnHitmarker2>,
    hitmarker_3_orig: Option<FnHitmarker3>,
    disconnected_orig: Option<FnPlayerUpdate>,
    connect_failed_orig: Option<FnConnectionFailure>,
    connection_failed_orig: Option<FnConnectionFailure>,
    join_failed_orig: Option<FnJoinFailure>,
    joined_orig: Option<FnPlayerUpdate>,
    failed_connection: AtomicUsize,
    registry: Mutex<PlayerRegistry>,
    snapshot_frame: AtomicI32,
    started_at: Instant,
    third_person_state: Mutex<crate::features::third_person::ThirdPerson>,
    local_player: AtomicUsize,
    local_player_frame: AtomicI32,
    local_character: AtomicUsize,
    local_weapon: AtomicUsize,
    auto_fire: Mutex<crate::features::auto_fire::AutoFire>,
    automation: Mutex<crate::features::automation::Automation>,
    infinite_jump: Mutex<crate::features::infinite_jump::InfiniteJump>,
    auto_scoped: AtomicBool,
    action_cleanup_requested: AtomicBool,
    action_cleanup_done: AtomicBool,
    air_strafer: Mutex<crate::features::air_strafer::AirStrafer>,
    aa_angles: RwLock<Option<(f32, f32)>>,
    jump_gate: Mutex<crate::features::air_strafer::JumpGate>,
    jitter_flip: AtomicBool,
    input: input_block::InputHooks,
}

static HOOKS: OnceLock<HookState> = OnceLock::new();
static INSTALLED: AtomicBool = AtomicBool::new(false);
static ACTIVE_CALLS: AtomicU32 = AtomicU32::new(0);

struct CallGuard;

impl CallGuard {
    fn enter() -> Self {
        ACTIVE_CALLS.fetch_add(1, Ordering::AcqRel);
        Self
    }
}

impl Drop for CallGuard {
    fn drop(&mut self) {
        ACTIVE_CALLS.fetch_sub(1, Ordering::AcqRel);
    }
}

mod actions;
mod automation;
mod connection;
mod input_block;
mod install;
mod movement;
mod multi_shot;
mod network;
mod player;
mod raycasts;
mod scope;
mod targets;
mod visuals;
mod wallbang;
mod wallbang_ballistic;
mod wallbang_effect;
mod wallbang_obstruction;
mod wallbang_projectile;
mod wallbang_queries;
mod weapons;
mod world;

use crate::game::commands;
pub use crate::game::commands::{set_fire_target, set_silent_target, set_view_target};
pub use crate::game::snapshots::snapshot_lock;
pub use input_block::{is_cursor_unlocked, is_menu_open, set_menu_open};
pub use install::{ensure_installed, uninstall};
use movement::detour_character_move;
use player::{
    detour_player_fixed_update, detour_player_update, detour_shoot_rocket,
    detour_sniper_shot_impulse_update,
};
use raycasts::{detour_raycast, detour_raycast_all, detour_raycast_non_alloc};
use targets::{
    aim_rocket_at_silent_target, auto_fire_active, begin_silent_cam, begin_silent_cam_for_target,
    end_silent_cam,
};
use visuals::{
    detour_animation_fps_mode, detour_animation_late, detour_animation_tps_mode,
    detour_hitmarker_2, detour_hitmarker_3, detour_pre_cull, detour_set_fov, detour_skin_late,
};
use weapons::{detour_rocket_fixed_update, detour_rocket_update, detour_weapon_update};
