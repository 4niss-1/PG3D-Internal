use std::ffi::c_void;

use super::WeaponSdk;
use crate::config::WeaponCategory;
use crate::core::damage::{WallPenetration, WeaponDamageProfile};
use crate::il2cpp::{Il2CppApi, Object};
use crate::memory;
use crate::sdk::unity::UnitySdk;

const UNITY_GRAVITY: f32 = 9.81;
const BASE_HEADSHOT_MULT: f32 = 1.4;

impl WeaponSdk {
    pub fn ammo_in_clip(&self, weapon: Object) -> Option<i32> {
        let value = unsafe { memory::read::<i32>(weapon as usize + self.ammo_in_clip?) };
        Some(value.max(0))
    }

    /// Reads `WeaponSounds.categoryNabor` (`1..=6`) and maps it to `WeaponCategory`.
    pub fn category(&self, weapon: Object) -> Option<WeaponCategory> {
        let off = self.category_nabor?;
        if weapon.is_null() {
            return None;
        }
        let nabor = unsafe { memory::read::<i32>(weapon as usize + off) };
        WeaponCategory::from_category_nabor(nabor)
    }

    pub fn is_bazooka(&self, weapon: Object) -> bool {
        let Some(off) = self.bazooka else {
            return false;
        };
        if weapon.is_null() {
            return false;
        }
        unsafe { memory::read::<u8>(weapon as usize + off) != 0 }
    }

    pub fn rocket_num(&self, weapon: Object) -> i32 {
        let Some(off) = self.rocket_num else {
            return -1;
        };
        if weapon.is_null() {
            return -1;
        }
        unsafe { memory::read::<i32>(weapon as usize + off) }
    }

    pub fn rocket_weapon_num(&self, rocket: Object) -> Option<i32> {
        let weapon =
            unsafe { memory::read::<usize>(rocket as usize + self.rocket_weapon_off?) } as Object;
        if weapon.is_null() {
            None
        } else {
            Some(self.rocket_num(weapon))
        }
    }

    pub fn rocket_is_owned_by(&self, rocket: Object, player: Object) -> bool {
        if rocket.is_null() || player.is_null() {
            return false;
        }
        let Some(off) = self.rocket_owner_off else {
            return false;
        };
        unsafe { memory::read::<usize>(rocket as usize + off) == player as usize }
    }

    pub fn rocket_has_pending_launch(&self, rocket: Object) -> bool {
        if rocket.is_null() {
            return false;
        }
        let Some(off) = self.rocket_pending_force_off else {
            return false;
        };
        unsafe { memory::read::<u8>(rocket as usize + off) != 0 }
    }

    /// Computes true physical launch `(speed_m_per_s, gravity_m_per_s2)` for a live `Rocket`
    /// using `RocketSettings::GetForce() / Rigidbody.mass * Time.fixedDeltaTime`.
    pub fn rocket_launch_ballistics(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        rocket: Object,
    ) -> Option<(f32, f32)> {
        if rocket.is_null() {
            return None;
        }
        let settings_ptr =
            unsafe { memory::read::<usize>(rocket as usize + self.rocket_settings_off?) };
        if settings_ptr == 0 {
            return None;
        }

        let force = self
            .rocket_settings_get_force
            .and_then(|method| {
                let res = unsafe { api.invoke(method, settings_ptr as Object, &mut []) };
                unsafe { api.unbox::<f32>(res) }
            })
            .filter(|v| v.is_finite() && *v > 0.0)
            .or_else(|| {
                let off = self.rocket_start_force_off?;
                let v = unsafe { memory::read::<f32>(settings_ptr + off) };
                (v.is_finite() && v > 0.0).then_some(v)
            })?;

        let rb = self
            .rocket_rigidbody_off
            .map(|offset| unsafe {
                memory::read::<usize>(rocket as usize + offset) as Object
            })
            .filter(|object| !object.is_null());
        let mass = rb.map_or(1.0, |r| unity.rigidbody_mass(api, r));
        let fixed_dt = unity.fixed_delta_time(api);

        // PG3D applies `Rigidbody.AddForce(transform.forward * force, ForceMode.Force)` once,
        // which produces initial velocity `v0 = (force / mass) * fixedDeltaTime`.
        let integrated_v0 = (force / mass) * fixed_dt;
        let speed = if (3.0..=300.0).contains(&integrated_v0) {
            integrated_v0
        } else if (3.0..=300.0).contains(&force) {
            force
        } else {
            return None;
        };

        let settings_gravity = self
            .rocket_use_gravity_off
            .is_some_and(|off| unsafe { memory::read::<u8>(settings_ptr + off) != 0 });
        let rb_gravity = rb
            .and_then(|r| unity.rigidbody_use_gravity(api, r))
            .unwrap_or(false);
        let gravity = if settings_gravity || rb_gravity {
            UNITY_GRAVITY
        } else {
            0.0
        };
        Some((speed, gravity))
    }

    pub fn ignores_barriers(&self, weapon: Object) -> bool {
        !weapon.is_null()
            && self
                .ignore_barrier
                .is_some_and(|off| unsafe { memory::read::<u8>(weapon as usize + off) != 0 })
    }
    pub fn target_headshot_scale(&self, weapon: Option<Object>) -> f32 {
        let Some(weapon) = weapon.filter(|object| !object.is_null()) else {
            return 1.0;
        };
        let (Some(flag), Some(mult)) = (self.is_reduced_hs_damage, self.reduced_hs_damage_mult)
        else {
            return 1.0;
        };
        if unsafe { memory::read::<u8>(weapon as usize + flag) } == 0 {
            return 1.0;
        }
        let scale = unsafe { memory::read::<f32>(weapon as usize + mult) };
        if scale.is_finite() {
            scale.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Reads the live weapon damage, headshot multiplier, and wall-penetration multiplier.
    pub fn damage_profile(&self, api: &Il2CppApi, weapon: Object) -> WeaponDamageProfile {
        if weapon.is_null() {
            return WeaponDamageProfile::default();
        }
        let base = weapon as usize;

        let base_damage = self
            .weapon_get_damage
            .and_then(|method| {
                let mut mult = 1.0_f32;
                let mut bonus = 0.0_f32;
                let mut use_alt = false;
                let mut args: [*mut c_void; 3] = [
                    (&mut mult as *mut f32).cast(),
                    (&mut bonus as *mut f32).cast(),
                    (&mut use_alt as *mut bool).cast(),
                ];
                let res = unsafe { api.invoke(method, weapon, &mut args) };
                unsafe { api.unbox::<f32>(res) }
            })
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);

        let mut headshot_mult = BASE_HEADSHOT_MULT;
        if let (Some(flag), Some(mult_off)) = (self.is_hs_increased_off, self.hs_increased_mult_off)
            && unsafe { memory::read::<u8>(base + flag) != 0 }
        {
            let m = unsafe { memory::read::<f32>(base + mult_off) };
            if m.is_finite() && m > 1.0 && m < 5.0 {
                headshot_mult *= m;
            }
        }
        let is_bazooka = self.is_bazooka(weapon);
        let super_breakout = self
            .bullet_super_breakout_off
            .is_some_and(|off| unsafe { memory::read::<u8>(base + off) != 0 });
        let breakout = self
            .bullet_breakout_off
            .is_some_and(|off| unsafe { memory::read::<u8>(base + off) != 0 });
        let railgun = self
            .railgun_off
            .is_some_and(|off| unsafe { memory::read::<u8>(base + off) != 0 });
        let railgun_stops = self
            .railgun_stop_at_wall_off
            .is_some_and(|off| unsafe { memory::read::<u8>(base + off) != 0 });

        let penetration = if is_bazooka {
            WallPenetration::None
        } else if super_breakout {
            WallPenetration::SuperBreakout
        } else if breakout || (railgun && !railgun_stops) {
            WallPenetration::Breakout
        } else {
            WallPenetration::None
        };

        WeaponDamageProfile {
            base_damage,
            headshot_mult,
            penetration,
            ignores_barriers: self.ignores_barriers(weapon),
            ignores_charge_shields: self
                .ignore_sly_wolf
                .is_some_and(|off| unsafe { memory::read::<u8>(base + off) != 0 }),
        }
    }
}
