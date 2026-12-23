#![allow(dead_code, non_snake_case)]
extern crate self as hudhook;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
type Object = *mut c_void;
type Callback = unsafe extern "C" fn(Object, *const c_void);
static EVENTS: Mutex<Vec<(&str, usize)>> = Mutex::new(Vec::new());
static INSTALLED: AtomicBool = AtomicBool::new(true);
static HOOKS: OnceLock<HookState> = OnceLock::new();
pub mod windows {
    pub mod Win32 {
        pub mod UI {
            pub mod Input {
                pub mod KeyboardAndMouse {
                    pub unsafe fn GetAsyncKeyState(_: i32) -> i16 {
                        0
                    }
                }
            }
        }
    }
}
struct CallGuard;
impl CallGuard {
    fn enter() -> Self {
        Self
    }
}
#[derive(Clone, Copy)]
struct WeaponConfig;
impl WeaponConfig {
    fn any_active(self) -> bool {
        true
    }
}
#[derive(Clone, Copy)]
struct PlayerConfig {
    air_strafe: bool,
    double_jump: bool,
}
impl PlayerConfig {
    fn any_weapon_attr_active(self) -> bool {
        true
    }
}
struct Config {
    weapon: WeaponConfig,
    player: PlayerConfig,
    menu_open: bool,
}
mod config {
    use super::*;
    pub fn global() -> &'static Config {
        &Config {
            weapon: WeaponConfig,
            player: PlayerConfig {
                air_strafe: false,
                double_jump: false,
            },
            menu_open: false,
        }
    }
}
impl Config {
    fn read(&self) -> &Self {
        self
    }
}
struct Lock<T>(T);
impl<T> Lock<T> {
    fn lock(&self) -> &T {
        &self.0
    }
}
struct Registry;
impl Registry {
    fn observe_weapon(&self, _: i32, _: bool) {
        EVENTS.lock().unwrap().push(("observe", 0));
    }
    fn record_rocket_ballistics(&self, _: i32, _: f32, _: f32) {}
}
struct JumpGate;
impl JumpGate {
    fn allow_double_jump(&self, _: i32, _: bool) -> bool {
        false
    }
}
struct WeaponSdk;
impl WeaponSdk {
    fn rocket_num(&self, _: Object) -> i32 {
        0
    }
    fn is_bazooka(&self, _: Object) -> bool {
        false
    }
    fn apply_mods(&self, _: &(), weapon: Object, _: &WeaponConfig, _: &PlayerConfig) {
        EVENTS.lock().unwrap().push(("modify", weapon as usize));
    }
    fn set_double_jump(&self, _: Object, _: bool) {}
    fn rocket_launch_ballistics(&self, _: &(), _: &UnitySdk, _: Object) -> Option<(f32, f32)> {
        None
    }
    fn rocket_weapon_num(&self, _: Object) -> Option<i32> {
        None
    }
    fn rocket_has_pending_launch(&self, _: Object) -> bool {
        false
    }
    fn rocket_is_owned_by(&self, _: Object, _: Object) -> bool {
        false
    }
}
struct UnitySdk;
impl UnitySdk {
    fn frame_count(&self, _: &()) -> Option<i32> {
        None
    }
}
struct Sdk {
    weapon: WeaponSdk,
    unity: UnitySdk,
}
struct Runtime {
    sdk: Sdk,
}
impl Runtime {
    fn sdk(&self) -> Option<&Sdk> {
        Some(&self.sdk)
    }
    fn api(&self) -> Option<&()> {
        Some(&())
    }
}
struct HookState {
    runtime: Runtime,
    local_weapon: AtomicUsize,
    local_player: AtomicUsize,
    registry: Lock<Registry>,
    jump_gate: Lock<JumpGate>,
    weapon_update_orig: Option<Callback>,
    rocket_update_orig: Option<Callback>,
    rocket_fixed_update_orig: Option<Callback>,
}
fn begin_silent_cam(_: &HookState) -> Option<()> {
    None
}
fn end_silent_cam(_: &HookState, _: Option<()>) {}
fn aim_rocket_at_silent_target(_: &HookState, _: Object) {}
mod wallbang_projectile {
    pub fn begin(_: &super::HookState, _: super::Object) {}
}
#[path = "../../src/hook/gameplay/weapons.rs"]
mod weapons;
unsafe extern "C" fn original(weapon: Object, _: *const c_void) {
    EVENTS.lock().unwrap().push(("original", weapon as usize));
}
#[test]
fn weapon_modifiers_only_touch_local_weapon_and_preserve_original_updates() {
    let local = 1usize as Object;
    let remote = 2usize as Object;
    assert!(
        HOOKS
            .set(HookState {
                runtime: Runtime {
                    sdk: Sdk {
                        weapon: WeaponSdk,
                        unity: UnitySdk
                    }
                },
                local_weapon: AtomicUsize::new(local as usize),
                local_player: AtomicUsize::new(0),
                registry: Lock(Registry),
                jump_gate: Lock(JumpGate),
                weapon_update_orig: Some(original),
                rocket_update_orig: None,
                rocket_fixed_update_orig: None,
            })
            .is_ok()
    );
    unsafe {
        weapons::detour_weapon_update(remote, std::ptr::null());
    }
    assert_eq!(*EVENTS.lock().unwrap(), [("original", remote as usize)]);
    EVENTS.lock().unwrap().clear();
    unsafe {
        weapons::detour_weapon_update(local, std::ptr::null());
    }
    assert_eq!(
        *EVENTS.lock().unwrap(),
        [
            ("observe", 0),
            ("modify", local as usize),
            ("original", local as usize),
            ("modify", local as usize)
        ]
    );
    EVENTS.lock().unwrap().clear();
    INSTALLED.store(false, Ordering::Release);
    unsafe {
        weapons::detour_weapon_update(local, std::ptr::null());
    }
    assert_eq!(*EVENTS.lock().unwrap(), [("original", local as usize)]);
    EVENTS.lock().unwrap().clear();
    INSTALLED.store(true, Ordering::Release);
    HOOKS
        .get()
        .unwrap()
        .local_weapon
        .store(0, Ordering::Relaxed);
    unsafe {
        weapons::detour_weapon_update(std::ptr::null_mut(), std::ptr::null());
    }
    assert_eq!(*EVENTS.lock().unwrap(), [("original", 0)]);
}
