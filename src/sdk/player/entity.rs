use super::PlayerSdk;
use crate::il2cpp::Il2CppApi;
use crate::il2cpp::Object;
use crate::memory;
use crate::sdk::unity::UnitySdk;
use crate::unity::Vec3;
use std::ffi::c_void;

impl PlayerSdk {
    pub fn equipped_weapon(&self, api: &Il2CppApi, player: Object) -> Option<Object> {
        let weapon = unsafe { api.invoke(self.equipped_weapon?, player, &mut []) };
        if weapon.is_null() { None } else { Some(weapon) }
    }

    pub fn current_weapon(&self, player: Object) -> Option<Object> {
        let off = self.weapon_sounds_off?;
        let ptr = unsafe { memory::read::<usize>(player as usize + off) };
        if ptr == 0 { None } else { Some(ptr as Object) }
    }

    pub fn camera_rotation_broadcast(&self, player: Object) -> Option<Object> {
        let off = self.cam_rot_broadcast_off?;
        let ptr = unsafe { memory::read::<usize>(player as usize + off) };
        if ptr == 0 { None } else { Some(ptr as Object) }
    }

    /// Returns the true geometric center of the player's head hitbox (`headCollider.bounds.center`),
    /// falling back to `PlayerHeadTransform.position + 0.22m` (above the neck pivot).
    pub fn head_position(&self, api: &Il2CppApi, unity: &UnitySdk, player: Object) -> Option<Vec3> {
        if let Some(off) = self.head_collider_off {
            let collider = unsafe { memory::read::<usize>(player as usize + off) };
            if collider != 0
                && let Some(center) = unity.collider_bounds_center(api, collider as Object)
            {
                return Some(center);
            }
        }
        let off = self.head_transform_off?;
        let tr = unsafe { memory::read::<usize>(player as usize + off) };
        if tr == 0 {
            return None;
        }
        unity
            .transform_position(api, tr as Object)
            .map(|p| p.add_y(0.22))
    }

    /// Reads `player.mySkinName.isMine` directly from memory (zero IL2CPP calls).
    pub fn is_local(&self, player: Object) -> bool {
        let (Some(skin_off), Some(mine_off)) = (self.skin_name_off, self.skin_is_mine_off) else {
            return false;
        };
        let skin = unsafe { memory::read::<usize>(player as usize + skin_off) };
        if skin == 0 {
            return false;
        }
        unsafe { memory::read::<u8>(skin + mine_off) != 0 }
    }

    /// Reads `WeaponManager.sharedManager.myPlayerMoveC`, which reliably identifies the
    /// local player across multiplayer, offline campaign, and raid modes.
    pub fn local_player(&self, api: &Il2CppApi) -> Option<Object> {
        let mgr = api.static_field_object(self.weapon_manager_field?)?;
        let ptr = unsafe { memory::read::<usize>(mgr as usize + self.weapon_manager_player_off?) };
        (ptr != 0).then_some(ptr as Object)
    }

    /// Checks whether `player` is the local player in both online (`SkinName.isMine`)
    /// and offline campaign/raid (`WeaponManager.myPlayerMoveC`) modes.
    pub fn is_local_with(&self, api: &Il2CppApi, player: Object) -> bool {
        !player.is_null() && (self.is_local(player) || self.local_player(api) == Some(player))
    }

    pub(crate) fn damageable(&self, player: Object) -> Option<Object> {
        let off = self.damageable_off?;
        let ptr = unsafe { memory::read::<usize>(player as usize + off) };
        if ptr == 0 { None } else { Some(ptr as Object) }
    }

    /// Confirm a live damageable state; missing metadata never counts as alive.
    pub fn is_alive(&self, api: &Il2CppApi, player: Object) -> bool {
        if player.is_null() {
            return false;
        }
        let (Some(damageable), Some(method)) = (self.damageable(player), self.damageable_is_dead)
        else {
            return false;
        };
        (unsafe { api.unbox::<bool>(api.invoke(method, damageable, &mut [])) }) == Some(false)
    }

    pub fn is_dead(&self, api: &Il2CppApi, player: Object) -> bool {
        let (Some(dmg), Some(method)) = (self.damageable(player), self.damageable_is_dead) else {
            return false;
        };
        let res = unsafe { api.invoke(method, dmg, &mut []) };
        unsafe { api.unbox::<bool>(res) }.unwrap_or(false)
    }

    /// Returns `true` when the player currently has spawn immortality, temporary invulnerability,
    /// Damage absorption is handled as a damage multiplier, not invulnerability.
    pub fn is_immune(&self, api: &Il2CppApi, player: Object) -> bool {
        if player.is_null() {
            return false;
        }
        if let Some(method) = self.is_immortal_method {
            let res = unsafe { api.invoke(method, player, &mut []) };
            if unsafe { api.unbox::<bool>(res) } == Some(true) {
                return true;
            }
        }
        if let Some(off) = self.temp_invuln_off
            && unsafe { memory::read::<u8>(player as usize + off) != 0 }
        {
            return true;
        }
        false
    }

    /// Calls the game's read-only absorption calculation with unit damage. Its
    /// companion boolean only detects an equipped module, not invulnerability.
    pub fn absorption_scale(
        &self,
        api: &Il2CppApi,
        player: Object,
        ignore_barrier: bool,
    ) -> Option<f32> {
        let damageable = self.damageable(player)?;
        let mut unit_damage = 1.0_f32;
        let mut cause = 0_i32; // ordinary bullet, not reflector damage
        let mut ignore = ignore_barrier;
        let value = unsafe {
            api.invoke(
                self.damageable_absorption_scale?,
                damageable,
                &mut [
                    (&mut unit_damage as *mut f32).cast(),
                    (&mut cause as *mut i32).cast(),
                    (&mut ignore as *mut bool).cast(),
                ],
            )
        };
        unsafe { api.unbox::<f32>(value) }
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(0.0, 1.0))
    }

    /// Reads the `List<Rocket>` queued on `Player_move_c` to receive launch impulse in `FixedUpdate`.
    pub fn pending_rockets(&self, api: &Il2CppApi, player: Object) -> Vec<Object> {
        let Some(off) = self.pending_rockets_off else {
            return Vec::new();
        };
        if player.is_null() {
            return Vec::new();
        }
        let list = unsafe { memory::read::<usize>(player as usize + off) };
        if list == 0 {
            return Vec::new();
        }
        // Standard IL2CPP `System.Collections.Generic.List<T>`: `_items` at +0x10, `_size` at +0x18.
        let items = unsafe { memory::read::<usize>(list + 0x10) } as Object;
        let size = unsafe { memory::read::<i32>(list + 0x18) };
        if items.is_null() || size <= 0 {
            return Vec::new();
        }
        let len = (size as usize).min(api.array_len(items)).min(16);
        let mut rockets = Vec::with_capacity(len);
        for i in 0..len {
            let rocket = unsafe { api.array_get_obj(items, i) };
            if !rocket.is_null() {
                rockets.push(rocket);
            }
        }
        rockets
    }

    /// Uses `PlayerDamageable::IsEnemyTo(local_player)`. Defaults to `true` if unavailable.
    pub fn is_enemy_to(&self, api: &Il2CppApi, player: Object, local_player: Object) -> bool {
        if local_player.is_null() {
            return true;
        }
        let (Some(dmg), Some(method)) = (self.damageable(player), self.damageable_is_enemy_to)
        else {
            return true;
        };
        let mut args: [*mut c_void; 1] = [local_player];
        let res = unsafe { api.invoke(method, dmg, &mut args) };
        unsafe { api.unbox::<bool>(res) }.unwrap_or(true)
    }

    /// Returns `(current_effective_hp, max_effective_hp, exact)` reading real `currentHealth`/`currentArmor`
    /// from `HealthBarByMeshRendererPlayerBody` (or mech health bar when in mech).
    pub fn health(&self, api: &Il2CppApi, player: Object) -> (f32, f32, bool) {
        let in_mech = self
            .is_mech_off
            .is_some_and(|off| unsafe { memory::read::<u8>(player as usize + off) != 0 });
        let primary_bar = if in_mech {
            self.mech_health_bar_off.or(self.health_bar_off)
        } else {
            self.health_bar_off
        };

        if let Some(hb_off) = primary_bar {
            let hb = unsafe { memory::read::<usize>(player as usize + hb_off) };
            if hb != 0 {
                let max_hp = unsafe { memory::read::<f32>(hb + self.hb_max_health_off) };
                let max_armor = unsafe { memory::read::<f32>(hb + self.hb_max_armor_off) };
                let cur_hp = unsafe { memory::read::<f32>(hb + self.hb_cur_health_off) };
                let cur_armor = unsafe { memory::read::<f32>(hb + self.hb_cur_armor_off) };

                if max_hp.is_finite() && max_hp > 0.0 && cur_hp.is_finite() {
                    let max_a = if max_armor.is_finite() && max_armor > 0.0 {
                        max_armor
                    } else {
                        0.0
                    };
                    let cur_a = if cur_armor.is_finite() && cur_armor > 0.0 {
                        cur_armor.min(max_a)
                    } else {
                        0.0
                    };
                    let total_max = max_hp + max_a;
                    let total_cur = (cur_hp.clamp(0.0, max_hp) + cur_a).clamp(0.0, total_max);
                    let exact = max_armor.is_finite() && max_armor >= 0.0 && cur_armor.is_finite();
                    return (total_cur, total_max, exact);
                }
            }
        }

        let max_hp = self
            .damageable(player)
            .and_then(|dmg| {
                let method = self.damageable_get_max_health?;
                let res = unsafe { api.invoke(method, dmg, &mut []) };
                unsafe { api.unbox::<f32>(res) }
            })
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(100.0);

        (max_hp, max_hp, false)
    }

    pub fn name(&self, api: &Il2CppApi, unity: &UnitySdk, player: Object) -> Option<String> {
        let off = self.nick_label_off?;
        let text_mesh = unsafe { memory::read::<usize>(player as usize + off) };
        if text_mesh == 0 {
            return None;
        }
        unity.text_mesh_text(api, text_mesh as Object)
    }

    /// Reads PG3D's native jump rise/fall multipliers and vertical velocity clamps
    /// from `FirstPersonControlSharp` for double-jump-accurate infinite jump physics.
    pub fn jump_physics(&self, player: Object) -> (f32, f32, f32, f32) {
        let Some(control) = self.control(player) else {
            return (1.0, 1.0, -35.0, 35.0);
        };
        let base = control as usize;
        let read_f32 = |off: Option<usize>, default: f32| {
            off.map(|o| unsafe { memory::read::<f32>(base + o) })
                .filter(|v| v.is_finite())
                .unwrap_or(default)
        };
        (
            read_f32(self.jump_up_mult_off, 1.0),
            read_f32(self.fall_mult_off, 1.0),
            read_f32(self.max_neg_vy_off, -35.0),
            read_f32(self.max_pos_vy_off, 35.0),
        )
    }
}
