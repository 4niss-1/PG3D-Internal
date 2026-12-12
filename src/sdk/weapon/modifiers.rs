use super::WeaponSdk;
use crate::config::{PlayerConfig, WeaponConfig};
use crate::il2cpp::Object;
use crate::memory;

fn write<T>(base: usize, offset: Option<usize>, val: T) {
    if let Some(off) = offset {
        unsafe { memory::write(base + off, val) };
    }
}

impl WeaponSdk {
    pub fn set_double_jump(&self, weapon: Object, enabled: bool) {
        write(weapon as usize, self.is_double_jump, enabled);
    }

    /// Applies enabled weapon and player-attribute modifiers to a live weapon.
    pub fn apply_mods(&self, weapon: Object, weapon_cfg: &WeaponConfig, player_cfg: &PlayerConfig) {
        if weapon.is_null() {
            return;
        }
        let base = weapon as usize;

        if weapon_cfg.no_spread {
            write(base, self.first_shot_scatter, false);
            write(base, self.first_shot_scatter_zoom, false);
            write(base, self.enable_rocket_scatter, false);
            write(base, self.move_scatter_coeff, 0.0_f32);
            write(base, self.move_scatter_coeff_zoom, 0.0_f32);
            write(base, self.tek_koof, 0.0_f32);
            write(base, self.up_koof_fire, 0.0_f32);
            write(base, self.up_koof_fire_zoom, 0.0_f32);
            write(base, self.max_koof_zoom, 0.0_f32);
        }
        if weapon_cfg.no_recoil {
            write(base, self.recoil_coeff_zoom, 0.0_f32);
        }
        if weapon_cfg.instant_charge {
            write(base, self.charge_time, 0.0_f32);
            write(base, self.slowdown_charge_time, 0.0_f32);
        }
        if weapon_cfg.infinite_reserve_ammo {
            write(base, self.is_unlimited_ammo, true);
        }
        if weapon_cfg.instant_reload_on_kill {
            // Native WeaponSounds instant-reload effect; arm it after one qualifying event.
            write(base, self.instant_reload, true);
            write(base, self.instant_reload_shot_count, 1_i32);
        }
        if weapon_cfg.criticals {
            write(base, self.first_kill_critical, true);
            write(base, self.critical_after_reload, true);
        }
        if weapon_cfg.anti_barrier {
            write(base, self.ignore_barrier, true);
            write(base, self.ignore_sly_wolf, true);
            write(base, self.ignore_reflector, true);
        }

        if player_cfg.double_jump {
            write(base, self.is_double_jump, true);
        }
        if player_cfg.anti_headshot {
            write(base, self.is_reduced_hs_damage, true);
            write(base, self.reduced_hs_damage_mult, 0.0_f32);
        }
        if player_cfg.immunities {
            write(base, self.fire_immunity, true);
            write(base, self.bleeding_immunity, true);
            write(base, self.toxic_immunity, true);
            write(base, self.is_stun_resist, true);
        }
    }
}
