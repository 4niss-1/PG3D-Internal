use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MiscConfig {
    pub watermark: bool,
    pub automation: AutomationConfig,
    pub no_scope_sensitivity_reduction: bool,
    pub hit_sound: HitSoundConfig,
}

impl Default for MiscConfig {
    fn default() -> Self {
        Self {
            watermark: true,
            automation: AutomationConfig::default(),
            no_scope_sensitivity_reduction: false,
            hit_sound: HitSoundConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HitSoundKind {
    #[default]
    Cod,
    Bameware,
    Click,
    Bell,
    Bubble,
    Minecraft,
}

impl HitSoundKind {
    pub const ALL: [Self; 6] = [
        Self::Cod,
        Self::Bameware,
        Self::Click,
        Self::Bell,
        Self::Bubble,
        Self::Minecraft,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Cod => "COD",
            Self::Bameware => "Bameware",
            Self::Click => "Click",
            Self::Bell => "Bell",
            Self::Bubble => "Bubble",
            Self::Minecraft => "Minecraft",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct HitSoundConfig {
    pub enabled: bool,
    pub sound: HitSoundKind,
    pub volume: f32,
}

impl Default for HitSoundConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            sound: HitSoundKind::Cod,
            volume: 0.7,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AutomationConfig {
    pub auto_respawn: bool,
    pub auto_play: bool,
    pub play_mode: AutoPlayMode,
    pub play_map_name: String,
}

impl Default for AutomationConfig {
    fn default() -> Self {
        Self {
            auto_respawn: false,
            auto_play: false,
            play_mode: AutoPlayMode::BattleRoyale,
            play_map_name: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoPlayMode {
    #[serde(alias = "ranked")]
    Tournament,
    #[default]
    BattleRoyale,
    Deathmatch,
    TeamFight,
    Sniper,
    FreePlay,
}

impl AutoPlayMode {
    pub const ALL: [Self; 6] = [
        Self::Tournament,
        Self::BattleRoyale,
        Self::Deathmatch,
        Self::TeamFight,
        Self::Sniper,
        Self::FreePlay,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Tournament => "Tournament",
            Self::BattleRoyale => "Battle Royale",
            Self::Deathmatch => "Deathmatch",
            Self::TeamFight => "Team Fight",
            Self::Sniper => "Sniper",
            Self::FreePlay => "Free Play",
        }
    }

    pub const fn game_mode(self) -> i32 {
        match self {
            Self::Tournament => 35,
            Self::BattleRoyale => 20,
            Self::Deathmatch => 0,
            Self::TeamFight => 2,
            Self::Sniper => 19,
            Self::FreePlay => 31,
        }
    }

    pub const fn tournament(self) -> bool {
        matches!(self, Self::Tournament)
    }
}
