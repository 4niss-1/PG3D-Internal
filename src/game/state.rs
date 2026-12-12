mod sampling;
use sampling::SnapshotCtx;

use std::ptr;
use std::time::{Duration, Instant};

use crate::config::{AimProfile, Config, HitboxKind, ResolvedAim};
use crate::core::damage::{ShotPath, WallPenetration, WeaponDamageProfile};
use crate::core::diagnostics::{self, DiagChannel};
use crate::game::entities::{EspSnapshot, HitboxPoint, PlayerEntity};
use crate::game::prediction;
use crate::game::runtime::GameRuntime;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;
use crate::sdk::unity::{ShotQuery, TraceOptions};
use crate::unity::Vec3;

const PLAYER_TTL: Duration = Duration::from_millis(300);
const NAME_REFRESH: Duration = Duration::from_secs(1);
const DEFAULT_ROCKET_SPEED: f32 = 45.0;
const DEFAULT_BULLET_SPEED: f32 = f32::INFINITY;

/// Vertical offsets relative to the exact `headCollider.bounds.center` in best-to-worst order.
const HITBOX_Y_OFFSETS: [f32; 4] = [0.0, -0.48, -0.88, -1.32];

struct TrackedPlayer {
    ptr: usize,
    last_seen: Instant,
    motion: crate::game::motion::Motion,
    name: String,
    name_updated_at: Option<Instant>,
}

impl TrackedPlayer {
    fn refresh_name(&mut self, api: &Il2CppApi, sdk: &Pg3dSdk, obj: Object, now: Instant) {
        let stale = self
            .name_updated_at
            .is_none_or(|t| now.duration_since(t) >= NAME_REFRESH);
        if stale {
            self.name = sdk.player.name(api, &sdk.unity, obj).unwrap_or_default();
            self.name_updated_at = Some(now);
        }
    }
}

/// Player identities observed from Player_move_c::Update; no scene scans.
pub struct PlayerRegistry {
    players: Vec<TrackedPlayer>,
    active_rocket_num: i32,
    active_is_bazooka: bool,
    rocket_ballistics: Vec<(i32, f32, f32)>,
}

impl Default for PlayerRegistry {
    fn default() -> Self {
        Self {
            players: Vec::with_capacity(32),
            active_rocket_num: -1,
            active_is_bazooka: false,
            rocket_ballistics: Vec::with_capacity(16),
        }
    }
}

impl PlayerRegistry {
    pub fn observe_weapon(&mut self, rocket_num: i32, is_bazooka: bool) {
        self.active_rocket_num = rocket_num;
        self.active_is_bazooka = is_bazooka;
    }

    pub fn record_rocket_ballistics(&mut self, num: i32, speed: f32, gravity: f32) {
        if let Some(entry) = self.rocket_ballistics.iter_mut().find(|e| e.0 == num) {
            entry.1 = speed;
            entry.2 = gravity;
        } else if self.rocket_ballistics.len() < 32 {
            self.rocket_ballistics.push((num, speed, gravity));
        }
    }

    fn current_ballistics(&self) -> (f32, f32) {
        if let Some(entry) = self
            .rocket_ballistics
            .iter()
            .find(|e| e.0 == self.active_rocket_num)
        {
            return (entry.1, entry.2);
        }
        if self.active_is_bazooka {
            (DEFAULT_ROCKET_SPEED, 0.0)
        } else {
            (DEFAULT_BULLET_SPEED, 0.0)
        }
    }

    pub fn observe(&mut self, player: Object, now: Instant) {
        let addr = player as usize;
        if addr == 0 {
            return;
        }
        if let Some(entry) = self.players.iter_mut().find(|p| p.ptr == addr) {
            entry.last_seen = now;
        } else if self.players.len() < 128 {
            self.players.push(TrackedPlayer {
                ptr: addr,
                last_seen: now,
                motion: crate::game::motion::Motion::default(),
                name: String::new(),
                name_updated_at: None,
            });
        }
    }

    pub fn build_snapshot(
        &mut self,
        runtime: &GameRuntime,
        cfg: &Config,
        now: Instant,
        out: &mut EspSnapshot,
    ) {
        self.players
            .retain(|p| now.duration_since(p.last_seen) <= PLAYER_TTL);
        out.players.clear();
        out.items.clear();

        let need_esp = cfg.esp.any_active();
        let need_aim = cfg.aim.enabled;
        if !need_esp && !need_aim {
            out.updated_at = Some(now);
            return;
        }

        let (Some(api), Some(sdk)) = (runtime.api(), runtime.sdk()) else {
            return;
        };
        let Some(cam) = sdk.camera.main_camera(api) else {
            return;
        };
        let Some(cam_tr) = sdk.unity.component_transform(api, cam) else {
            return;
        };
        let Some(cam_pos) = sdk.unity.transform_position(api, cam_tr) else {
            return;
        };

        out.cam_pos = cam_pos;
        out.cam_forward = sdk
            .unity
            .transform_rotation(api, cam_tr)
            .map(|q| q.forward())
            .unwrap_or(Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            });
        out.cam_fov_deg = sdk.camera.field_of_view(api, cam);
        let screen_h = sdk.unity.screen_height(api);

        let local_ptr = self
            .players
            .iter()
            .find(|p| sdk.player.is_local_with(api, p.ptr as Object))
            .map(|p| p.ptr)
            .or_else(|| sdk.player.local_player(api).map(|p| p as usize))
            .unwrap_or(0);
        let local_obj = if local_ptr == 0 {
            ptr::null_mut()
        } else {
            local_ptr as Object
        };

        let shot_origin = resolve_shot_origin(api, sdk, local_obj, cam_pos);
        out.shot_origin = shot_origin;

        let active_weapon = (!local_obj.is_null())
            .then(|| sdk.player.current_weapon(local_obj))
            .flatten();
        let weapon_category = active_weapon.and_then(|w| sdk.weapon.category(w));
        out.weapon_category = weapon_category;
        out.multi_shot_available = cfg.weapon.multi_shot_count > 1
            && active_weapon.is_some_and(|weapon| {
                if sdk.weapon.is_bazooka(weapon) {
                    crate::game::commands::multi_shot_rockets_available()
                } else {
                    crate::game::commands::multi_shot_available()
                }
            });

        let aim_resolved = cfg.aim.resolve(weapon_category);
        let aim_profile = aim_resolved.profile;
        out.weapon_damage = if need_aim {
            active_weapon
                .map(|w| {
                    let mut profile = sdk.weapon.damage_profile(api, w);
                    if cfg.weapon.wallbang && crate::game::commands::wallbang_available() {
                        sdk.weapon.wallbang_profile(w, &mut profile);
                    }
                    profile
                })
                .unwrap_or_default()
        } else {
            Default::default()
        };

        let (proj_speed, proj_gravity) = self.current_ballistics();
        out.projectile_speed = proj_speed;
        out.projectile_gravity = proj_gravity;
        let ctx = SnapshotCtx {
            api,
            sdk,
            cfg,
            cam,
            cam_pos,
            shot_origin,
            screen_h,
            local_ptr,
            local_obj,
            local_root: (!local_obj.is_null())
                .then(|| sdk.unity.component_transform(api, local_obj))
                .flatten(),
            aim_resolved,
            weapon_damage: out.weapon_damage,
            proj_speed,
            proj_gravity,
            bullet_mask: sdk.player.bullet_raycast_mask(api),
            trace_opts: TraceOptions {
                allow_wallbang: aim_profile.allows_wallbang()
                    && out.weapon_damage.penetration != WallPenetration::None,
                ignores_barriers: out.weapon_damage.ignores_barriers,
                ignores_charge_shields: out.weapon_damage.ignores_charge_shields,
            },
            need_esp,
            need_vis: aim_profile.effective_vis_check() || aim_profile.uses_min_damage(),
            any_hitbox_selected: aim_profile.hitboxes.any_enabled(),
        };

        for tracked in &mut self.players {
            if let Some(entity) = ctx.build_player(tracked, now) {
                out.players.push(entity);
            }
        }
        crate::game::world::append(api, sdk, cfg, out);
        out.updated_at = Some(now);
    }
}

/// Third-person camera rays pass through the local character, so visibility and
/// projectile flight time originate from the local head/muzzle instead.
fn resolve_shot_origin(api: &Il2CppApi, sdk: &Pg3dSdk, local_obj: Object, cam_pos: Vec3) -> Vec3 {
    if local_obj.is_null() {
        return cam_pos;
    }
    sdk.player
        .head_position(api, &sdk.unity, local_obj)
        .or_else(|| {
            sdk.unity
                .component_position(api, local_obj)
                .map(|p| p.add_y(1.5))
        })
        .unwrap_or(cam_pos)
}
