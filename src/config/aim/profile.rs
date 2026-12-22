use super::{AimKey, AimMode, HitboxMask, HitboxWeights};
use serde::{Deserialize, Serialize};

/// Per-weapon Aim settings shared between Global and weapon category overrides.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct AimProfile {
    pub mode: AimMode,
    pub silent_aim: bool,
    pub auto_fire: bool,
    pub auto_fire_delay_ms: f32,
    pub fov: f32,
    pub speed: f32,
    pub hitboxes: HitboxMask,
    pub hitbox_weights: HitboxWeights,
    pub key: AimKey,
    pub vis_check: bool,
    pub min_damage: f32,
    pub auto_wall: bool,
    pub prediction: bool,
    pub auto_scope: bool,
    pub targets: crate::core::target_kind::TargetMask,
}

impl Default for AimProfile {
    fn default() -> Self {
        Self {
            mode: AimMode::Legit,
            silent_aim: false,
            auto_fire: false,
            auto_fire_delay_ms: 40.0,
            fov: 20.0,
            speed: 25.0,
            hitboxes: HitboxMask::default(),
            hitbox_weights: HitboxWeights::default(),
            key: AimKey::Rmb,
            vis_check: true,
            min_damage: 20.0,
            auto_wall: true,
            prediction: true,
            auto_scope: false,
            targets: crate::core::target_kind::TargetMask::default(),
        }
    }
}

impl AimProfile {
    pub const fn is_rage(&self) -> bool {
        matches!(self.mode, AimMode::Rage)
    }

    pub const fn is_silent(&self) -> bool {
        self.is_rage() || self.silent_aim
    }

    pub const fn is_auto_fire(&self) -> bool {
        self.is_rage() || self.auto_fire
    }

    pub const fn uses_min_damage(&self) -> bool {
        self.is_rage()
    }

    pub const fn allows_wallbang(&self) -> bool {
        self.is_rage() && self.auto_wall
    }

    pub const fn effective_vis_check(&self) -> bool {
        if self.is_rage() {
            !self.auto_wall
        } else {
            self.vis_check
        }
    }
}
