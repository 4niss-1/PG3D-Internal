mod aim;
mod anti_aim;
mod esp;
mod misc;
mod player;
mod storage;
mod visuals;
mod weapon;

pub use aim::{
    AimConfig, AimKey, AimMode, AimProfile, HitboxKind, HitboxMask, HitboxWeights, ResolvedAim,
    WeaponCategory,
};
pub use anti_aim::{AntiAimConfig, AntiAimPitch, AntiAimYaw};
pub use esp::{EspConfig, EspGroup};
pub use misc::{AutoPlayMode, AutomationConfig, HitSoundKind, MiscConfig};
pub use player::PlayerConfig;
use serde::{Deserialize, Serialize};
pub use storage::{global, reload_into, save};
pub use visuals::VisualsConfig;
pub use weapon::WeaponConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(skip)]
    pub menu_open: bool,
    pub aim: AimConfig,
    pub anti_aim: AntiAimConfig,
    pub weapon: WeaponConfig,
    pub player: PlayerConfig,
    pub visuals: VisualsConfig,
    pub esp: EspConfig,
    pub misc: MiscConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            menu_open: true,
            aim: AimConfig::default(),
            anti_aim: AntiAimConfig::default(),
            weapon: WeaponConfig::default(),
            player: PlayerConfig::default(),
            visuals: VisualsConfig::default(),
            esp: EspConfig::default(),
            misc: MiscConfig::default(),
        }
    }
}
