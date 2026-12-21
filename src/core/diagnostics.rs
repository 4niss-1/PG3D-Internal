use crate::core::constants::{DIAGNOSTICS_LOG_FILE, LOGS_SUBDIR, SETTINGS_DIR};
use parking_lot::Mutex;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const MAX_LOG_BYTES: u64 = 256 * 1024;
const RATE_LIMIT: Duration = Duration::from_secs(2);

#[derive(Clone, Copy)]
#[repr(usize)]
pub enum DiagChannel {
    ThirdPerson = 0,
    WeaponVisual = 1,
    ShotTrace = 2,
    Respawn = 3,
    NativeAnimation = 4,
    ResultFlow = 5,
    ResultWindow = 6,
    AimSnapshot = 7,
    AimRender = 8,
    AimSelection = 9,
    AimView = 10,
}

const CHANNEL_COUNT: usize = 11;

pub fn record(channel: DiagChannel, message: impl FnOnce() -> String) {
    static CLOCKS: OnceLock<Mutex<[Option<Instant>; CHANNEL_COUNT]>> = OnceLock::new();
    let idx = channel as usize;
    let mut clocks = CLOCKS
        .get_or_init(|| Mutex::new([None; CHANNEL_COUNT]))
        .lock();
    let now = Instant::now();
    if clocks[idx].is_some_and(|previous| now.duration_since(previous) < RATE_LIMIT) {
        return;
    }
    clocks[idx] = Some(now);
    drop(clocks);
    record_event(message);
}

/// Sparse state-transition events must not be lost to the per-frame rate limiter.
pub fn record_event(message: impl FnOnce() -> String) {
    let Ok(appdata) = std::env::var("APPDATA") else {
        return;
    };
    let directory = std::path::PathBuf::from(appdata)
        .join(SETTINGS_DIR)
        .join(LOGS_SUBDIR);
    if fs::create_dir_all(&directory).is_err() {
        return;
    }
    let path = directory.join(DIAGNOSTICS_LOG_FILE);
    let truncate = fs::metadata(&path).is_ok_and(|meta| meta.len() >= MAX_LOG_BYTES);
    let mut options = OpenOptions::new();
    options.create(true).write(true);
    if truncate {
        options.truncate(true);
    } else {
        options.append(true);
    }
    if let Ok(mut file) = options.open(&path) {
        let _ = writeln!(file, "{}", message());
    }
}
