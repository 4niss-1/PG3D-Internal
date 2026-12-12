//! Non-blocking Win32 `PlaySoundW` hitsound playback with volume scaling and safe buffer lifetime.

use crate::config::{self, HitSoundKind};
use crate::core::hit_sound::{raw_wav, scale_wav_volume};
use crate::memory;
use parking_lot::Mutex;
use std::ffi::c_void;
use std::ptr;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

const SND_ASYNC: u32 = 0x0001;
const SND_NODEFAULT: u32 = 0x0002;
const SND_MEMORY: u32 = 0x0004;
const HIT_DEBOUNCE: Duration = Duration::from_millis(25);

type FnPlaySoundW = unsafe extern "system" fn(*const u16, *mut c_void, u32) -> i32;

struct PlaybackState {
    buffer: Vec<u8>,
    last_hit: Option<Instant>,
}

fn state() -> &'static Mutex<PlaybackState> {
    static STATE: OnceLock<Mutex<PlaybackState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(PlaybackState {
            buffer: Vec::new(),
            last_hit: None,
        })
    })
}

fn resolve_play_sound() -> Option<FnPlaySoundW> {
    static FN: OnceLock<Option<FnPlaySoundW>> = OnceLock::new();
    *FN.get_or_init(|| {
        let module = memory::load_library("winmm.dll")?;
        let proc = memory::get_proc_address(module, "PlaySoundW")?;
        Some(unsafe { std::mem::transmute::<*const c_void, FnPlaySoundW>(proc) })
    })
}

fn play_buffer(play: FnPlaySoundW, kind: HitSoundKind, volume: f32, guard: &mut PlaybackState) {
    let Some(scaled) = scale_wav_volume(raw_wav(kind), volume) else {
        return;
    };
    // Stop any previous async playback before replacing the pinned memory buffer.
    unsafe { play(ptr::null(), ptr::null_mut(), 0) };
    guard.buffer = scaled;
    unsafe {
        play(
            guard.buffer.as_ptr().cast(),
            ptr::null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

/// Plays the configured hitsound on a real in-game hit (debounced so nested hitmarker
/// callbacks only trigger one sound).
pub fn play_on_hit() {
    let cfg = config::global().read().misc.hit_sound;
    if !cfg.enabled {
        return;
    }
    let Some(play) = resolve_play_sound() else {
        return;
    };
    let mut guard = state().lock();
    let now = Instant::now();
    if guard
        .last_hit
        .is_some_and(|prev| now.duration_since(prev) < HIT_DEBOUNCE)
    {
        return;
    }
    guard.last_hit = Some(now);
    play_buffer(play, cfg.sound, cfg.volume, &mut guard);
}

/// Plays a hitsound immediately when the user clicks the Test button in the menu.
pub fn play_test(kind: HitSoundKind, volume: f32) {
    let Some(play) = resolve_play_sound() else {
        return;
    };
    let mut guard = state().lock();
    play_buffer(play, kind, volume, &mut guard);
}

/// Stops any active async playback before DLL teardown so Windows never reads freed memory.
pub fn stop() {
    let mut guard = state().lock();
    if let Some(play) = resolve_play_sound() {
        unsafe { play(ptr::null(), ptr::null_mut(), 0) };
    }
    guard.buffer.clear();
}
