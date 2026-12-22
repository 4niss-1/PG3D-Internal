mod profile;
mod types;
pub use profile::AimProfile;
use serde::{Deserialize, Serialize};
pub use types::{AimKey, AimMode, HitboxKind, HitboxMask, HitboxWeights, WeaponCategory};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WeaponAimOverride {
    pub override_enabled: bool,
    pub disable_aim: bool,
    pub profile: AimProfile,
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedAim {
    pub active: bool,
    pub draw_fov: bool,
    pub team_check: bool,
    pub ignore_immune: bool,
    pub profile: AimProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AimConfig {
    pub enabled: bool,
    pub draw_fov: bool,
    pub team_check: bool,
    pub ignore_immune: bool,
    #[serde(flatten)]
    pub global: AimProfile,
    pub weapon_profiles: [WeaponAimOverride; 6],
}

impl AimConfig {
    /// Resolves the effective Aim settings for the currently equipped weapon slot.
    /// Uses the slot's override when enabled, otherwise falls back to Global.
    pub fn resolve(&self, category: Option<WeaponCategory>) -> ResolvedAim {
        if let Some(cat) = category {
            let ov = self.weapon_profiles[cat.index()];
            if ov.override_enabled {
                return ResolvedAim {
                    active: self.enabled && !ov.disable_aim,
                    draw_fov: self.draw_fov,
                    team_check: self.team_check,
                    ignore_immune: self.ignore_immune,
                    profile: ov.profile,
                };
            }
        }
        ResolvedAim {
            active: self.enabled,
            draw_fov: self.draw_fov,
            team_check: self.team_check,
            ignore_immune: self.ignore_immune,
            profile: self.global,
        }
    }

    pub fn copy_global_to(&mut self, category: WeaponCategory) {
        self.weapon_profiles[category.index()].profile = self.global;
    }
}

impl Default for AimConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            draw_fov: true,
            team_check: true,
            ignore_immune: true,
            global: AimProfile::default(),
            weapon_profiles: [WeaponAimOverride::default(); 6],
        }
    }
}

#[cfg(test)]
#[path = "../../../tests/config/aim.rs"]
mod tests;
