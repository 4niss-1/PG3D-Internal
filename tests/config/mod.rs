#![allow(dead_code)]
#[path = "../../src/core/target_kind.rs"]
pub mod target_kind;
mod config {
    pub use crate::misc::HitSoundKind;
}
mod core {
    pub use crate::target_kind;
    pub mod constants {
        pub mod colors {
            pub const ENEMY: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
            pub const TEAMMATE: [f32; 4] = [0.0, 1.0, 0.0, 1.0];
        }
    }
}
#[path = "../../src/config/aim/mod.rs"]
mod aim;
pub use aim::{
    AimConfig, AimKey, AimMode, AimProfile, HitboxKind, HitboxWeights, ResolvedAim, WeaponCategory,
};
#[path = "../../src/config/anti_aim.rs"]
mod anti_aim;
#[cfg(test)]
#[path = "automation.rs"]
mod automation_tests;
#[path = "../../src/config/esp.rs"]
mod esp;
#[cfg(test)]
#[path = "esp.rs"]
mod esp_tests;
#[path = "../../src/core/hit_sound.rs"]
mod hit_sound;
#[cfg(test)]
#[path = "hit_sound.rs"]
mod hit_sound_tests;
#[path = "../../src/config/misc.rs"]
mod misc;
#[path = "../../src/config/player.rs"]
mod player;
#[cfg(test)]
#[path = "player.rs"]
mod player_tests;
#[path = "../../src/config/weapon.rs"]
mod weapon;
#[cfg(test)]
#[path = "weapon.rs"]
mod weapon_tests;
