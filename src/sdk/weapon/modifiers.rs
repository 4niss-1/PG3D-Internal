use super::WeaponSdk;
use crate::config::{PlayerConfig, WeaponConfig};
use crate::il2cpp::{GcHandle, Il2CppApi, Object};
use crate::memory;

pub(super) struct WeaponModifierBaseline {
    handle: GcHandle,
    recoil_coeff_zoom: Option<f32>,
    charge_time: Option<f32>,
    recoil_applied: bool,
    charge_applied: bool,
}

fn write<T>(base: usize, offset: Option<usize>, val: T) {
    if let Some(off) = offset {
        unsafe { memory::write(base + off, val) };
    }
}

impl WeaponSdk {
    fn capture_modifier_baseline(
        &self,
        api: &Il2CppApi,
        weapon: Object,
    ) -> Option<WeaponModifierBaseline> {
        if self.recoil_coeff_zoom.is_none() && self.charge_time.is_none() {
            return None;
        }
        let handle = api.retain_object(weapon)?;
        let base = weapon as usize;
        Some(WeaponModifierBaseline {
            handle,
            recoil_coeff_zoom: self
                .recoil_coeff_zoom
                .map(|offset| unsafe { memory::read::<f32>(base + offset) }),
            charge_time: self
                .charge_time
                .map(|offset| unsafe { memory::read::<f32>(base + offset) }),
            recoil_applied: false,
            charge_applied: false,
        })
    }

    fn restore_modifier_baseline(&self, api: &Il2CppApi, baseline: WeaponModifierBaseline) {
        if let Some(weapon) = api.retained_object(baseline.handle) {
            let base = weapon as usize;
            if baseline.recoil_applied
                && let Some(value) = baseline.recoil_coeff_zoom
            {
                write(base, self.recoil_coeff_zoom, value);
            }
            if baseline.charge_applied
                && let Some(value) = baseline.charge_time
            {
                write(base, self.charge_time, value);
            }
        }
        api.release_object(baseline.handle);
    }

    /// Restores the captured recoil/charge values and releases the retained weapon.
    /// Call on Unity's main thread during feature teardown.
    pub fn restore_mods(&self, api: &Il2CppApi) {
        if let Some(baseline) = self.modifier_baseline.lock().take() {
            self.restore_modifier_baseline(api, baseline);
        }
    }

    pub fn set_double_jump(&self, weapon: Object, enabled: bool) {
        write(weapon as usize, self.is_double_jump, enabled);
    }

    /// Applies the current modifiers and restores recoil/charge fields when toggled off.
    /// A GC handle keeps the baseline object valid across weapon switches.
    pub fn apply_mods(
        &self,
        api: &Il2CppApi,
        weapon: Object,
        weapon_cfg: &WeaponConfig,
        player_cfg: &PlayerConfig,
    ) {
        let requested = weapon_cfg.no_recoil || weapon_cfg.instant_charge;
        let mut baseline_state = self.modifier_baseline.lock();

        if weapon.is_null() {
            if let Some(previous) = baseline_state.take() {
                self.restore_modifier_baseline(api, previous);
            }
            return;
        }

        if baseline_state
            .as_ref()
            .is_some_and(|previous| api.retained_object(previous.handle) != Some(weapon))
            && let Some(previous) = baseline_state.take()
        {
            self.restore_modifier_baseline(api, previous);
        }

        if requested && baseline_state.is_none() {
            *baseline_state = self.capture_modifier_baseline(api, weapon);
        }

        if requested {
            if let Some(baseline) = baseline_state.as_mut()
                && let Some(target) = api.retained_object(baseline.handle)
            {
                let base = target as usize;
                if weapon_cfg.no_recoil {
                    if baseline.recoil_coeff_zoom.is_some() {
                        write(base, self.recoil_coeff_zoom, 0.0_f32);
                        baseline.recoil_applied = true;
                    }
                } else if baseline.recoil_applied {
                    if let Some(value) = baseline.recoil_coeff_zoom {
                        write(base, self.recoil_coeff_zoom, value);
                    }
                    baseline.recoil_applied = false;
                }

                if weapon_cfg.instant_charge {
                    if baseline.charge_time.is_some() {
                        write(base, self.charge_time, 0.0_f32);
                        baseline.charge_applied = true;
                    }
                } else if baseline.charge_applied {
                    if let Some(value) = baseline.charge_time {
                        write(base, self.charge_time, value);
                    }
                    baseline.charge_applied = false;
                }
            }
        } else if let Some(previous) = baseline_state.take() {
            self.restore_modifier_baseline(api, previous);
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
            write(base, self.down_koof_first, 0.0_f32);
            write(base, self.down_koof, 0.0_f32);
            write(base, self.up_koof_fire_zoom, 0.0_f32);
            write(base, self.down_koof_first_zoom, 0.0_f32);
            write(base, self.down_koof_zoom, 0.0_f32);
            write(base, self.instant_horizontal_move_scatter, false);
            write(base, self.instant_vertical_move_scatter, false);
            write(base, self.scatter_inversion, false);
            write(base, self.instant_horizontal_move_scatter_zoom, false);
            write(base, self.instant_vertical_move_scatter_zoom, false);
            write(base, self.scatter_inversion_zoom, false);
            write(base, self.max_koof_zoom, 0.0_f32);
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
