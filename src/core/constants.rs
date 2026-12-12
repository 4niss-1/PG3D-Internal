use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::{VK_DELETE, VK_END};

pub const PROJECT_NAME: &str = "opezdolsense";
pub const SETTINGS_DIR: &str = PROJECT_NAME;
pub const SETTINGS_FILE: &str = "settings.json";
pub const LEGACY_SETTINGS_FILE: &str = "config.json";
pub const LOGS_SUBDIR: &str = "logs";
pub const DIAGNOSTICS_LOG_FILE: &str = "diagnostics.log";

pub const KEY_MENU: u16 = VK_DELETE.0;
pub const KEY_EJECT: u16 = VK_END.0;

pub const FOV_MIN: f32 = 30.0;
pub const FOV_MAX: f32 = 150.0;

pub const AIM_FOV_MIN: f32 = 1.0;
pub const AIM_FOV_MAX: f32 = 180.0;

pub const AIM_SPEED_MIN: f32 = 1.0;
pub const AIM_SPEED_MAX: f32 = 100.0;

pub const AUTO_FIRE_DELAY_MIN: f32 = 0.0;
pub const AUTO_FIRE_DELAY_MAX: f32 = 250.0;

pub const RAGE_MIN_DAMAGE_MIN: f32 = 1.0;
pub const RAGE_MIN_DAMAGE_MAX: f32 = 200.0;

pub const AIR_SPEED_MIN: f32 = 1.0;
pub const AIR_SPEED_MAX: f32 = 40.0;
pub const MULTI_SHOT_MIN: u32 = 1;
pub const MULTI_SHOT_MAX: u32 = 10;

pub const THIRD_PERSON_MIN: f32 = 1.5;
pub const THIRD_PERSON_MAX: f32 = 8.0;

pub const SPIN_SPEED_MIN: f32 = 60.0;
pub const SPIN_SPEED_MAX: f32 = 1440.0;

pub const ESP_DIST_MIN: f32 = 25.0;
pub const ESP_DIST_MAX: f32 = 1000.0;

pub const MENU_SIZE: [f32; 2] = [440.0, 400.0];
pub const MENU_POS: [f32; 2] = [60.0, 60.0];
pub const WATERMARK_POS: [f32; 2] = [14.0, 14.0];

pub mod colors {
    pub const ENEMY: [f32; 4] = [0.95, 0.32, 0.32, 0.92];
    pub const TEAMMATE: [f32; 4] = [0.35, 0.78, 0.98, 0.92];
    pub const AIM_FOV: [f32; 4] = [1.0, 1.0, 1.0, 0.45];
    pub const LEAD_MARKER: [f32; 4] = [0.98, 0.80, 0.25, 0.95];
    pub const HEALTH_BG: [f32; 4] = [0.05, 0.05, 0.05, 0.75];
    pub const HEALTH_FG: [f32; 4] = [0.30, 0.90, 0.45, 0.95];
    pub const TEXT: [f32; 4] = [1.0, 1.0, 1.0, 0.95];
    pub const SHADOW: [f32; 4] = [0.0, 0.0, 0.0, 0.85];
}
