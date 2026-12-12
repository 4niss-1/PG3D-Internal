use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct PlayerConfig {
    pub air_strafe: bool,
    pub air_speed: f32,
    pub double_jump: bool,
    pub infinite_jump: bool,
    pub anti_headshot: bool,
    pub immunities: bool,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            air_strafe: false,
            air_speed: 40.0,
            double_jump: false,
            infinite_jump: false,
            anti_headshot: false,
            immunities: false,
        }
    }
}

impl PlayerConfig {
    pub const fn any_weapon_attr_active(&self) -> bool {
        self.double_jump || self.anti_headshot || self.immunities
    }
}
