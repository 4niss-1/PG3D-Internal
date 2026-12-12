use super::Config;
use crate::core::constants::{LEGACY_SETTINGS_FILE, SETTINGS_DIR, SETTINGS_FILE};
use parking_lot::RwLock;
use std::{fs, path::PathBuf, sync::OnceLock};

static CONFIG: OnceLock<RwLock<Config>> = OnceLock::new();

pub fn global() -> &'static RwLock<Config> {
    CONFIG.get_or_init(|| RwLock::new(load_from_disk().unwrap_or_default()))
}

fn settings_dir() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .map(|appdata| PathBuf::from(appdata).join(SETTINGS_DIR))
}

fn settings_path() -> PathBuf {
    settings_dir().map_or_else(
        || PathBuf::from(SETTINGS_FILE),
        |dir| dir.join(SETTINGS_FILE),
    )
}

fn legacy_settings_path() -> Option<PathBuf> {
    settings_dir().map(|dir| dir.join(LEGACY_SETTINGS_FILE))
}

pub fn load_from_disk() -> Option<Config> {
    let raw = fs::read_to_string(settings_path())
        .or_else(|_| {
            legacy_settings_path()
                .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
                .and_then(fs::read_to_string)
        })
        .ok()?;
    let mut cfg: Config = serde_json::from_str(&raw).ok()?;
    cfg.menu_open = true;
    Some(cfg)
}

pub fn save(cfg: &Config) -> bool {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let Ok(json) = serde_json::to_string_pretty(cfg) else {
        return false;
    };
    fs::write(path, json).is_ok()
}

pub fn reload_into(cfg: &mut Config) -> bool {
    let Some(mut loaded) = load_from_disk() else {
        return false;
    };
    loaded.menu_open = cfg.menu_open;
    *cfg = loaded;
    true
}
