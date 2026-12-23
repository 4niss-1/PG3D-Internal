#![allow(dead_code)]
use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

mod il2cpp {
    use super::*;
    pub type Object = *mut c_void;
    pub type Image = usize;
    #[derive(Default)]
    pub struct Il2CppApi {
        pub missing: Option<&'static str>,
    }
    impl Il2CppApi {
        pub fn class_from_name(&self, _: Image, ns: &str, name: &str) -> Option<usize> {
            assert_eq!(ns, "");
            if self.missing == Some(name) {
                return None;
            }
            match name {
                "Player_move_c" => Some(1),
                "下且且丒不且丈丗丐" => Some(2),
                _ => panic!("unexpected class"),
            }
        }
        pub fn method_with_signature(
            &self,
            class: usize,
            name: &str,
            parameters: &[&str],
        ) -> Option<usize> {
            assert_eq!(class, 2);
            assert_eq!(name, "下丙且东业丏丅三不");
            assert_eq!(parameters, &["丞丄丁丏下丒丕一一"]);
            (self.missing != Some("method")).then_some(3)
        }
        pub fn method_with_signature_and_kind(
            &self,
            class: usize,
            name: &str,
            parameters: &[&str],
            _: &str,
            _: bool,
        ) -> Option<usize> {
            self.method_with_signature(class, name, parameters)
        }
        pub fn method_pointer(&self, method: usize) -> Option<*mut c_void> {
            assert_eq!(method, 3);
            match self.missing {
                Some("pointer") => None,
                Some("null_pointer") => Some(std::ptr::null_mut()),
                _ => Some(original as *mut c_void),
            }
        }
        pub fn field_offset(&self, class: usize, name: &str) -> Option<usize> {
            if self.missing == Some(name) {
                return None;
            }
            match (class, name) {
                (2, "丗丄万丄丐丙丐丙丟") => Some(8),
                (1, "下丑下丌丝丕丑专丝") => Some(16),
                _ => panic!("unexpected field"),
            }
        }
    }
}
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read() }
    }
}
#[path = "../../src/sdk/weapon/wallbang_effect.rs"]
pub mod effect_bindings;
mod sdk {
    pub mod weapon {
        pub use crate::effect_bindings as wallbang_effect;
    }
}
use il2cpp::Object;

#[derive(Default)]
struct Objects {
    player: [usize; 3],
    effects: [usize; 2],
}
impl Objects {
    fn connect(&mut self) -> Object {
        self.effects[1] = self.player.as_mut_ptr() as usize;
        self.player[2] = self.effects.as_mut_ptr() as usize;
        self.effects.as_mut_ptr().cast()
    }
}

#[test]
fn resolution_requires_every_exact_metadata_binding() {
    for missing in [
        "Player_move_c",
        "下且且丒不且丈丗丐",
        "method",
        "pointer",
        "null_pointer",
        "丗丄万丄丐丙丐丙丟",
        "下丑下丌丝丕丑专丝",
    ] {
        let api = il2cpp::Il2CppApi {
            missing: Some(missing),
        };
        assert!(effect_bindings::WallbangEffectBindings::resolve(&api, 1).is_none());
    }
    let binding = effect_bindings::WallbangEffectBindings::resolve(&Default::default(), 1).unwrap();
    assert_eq!(binding.query_ptr, original as *mut c_void);
}

#[test]
fn owner_requires_nonnull_reciprocal_identity_and_tracks_replacement() {
    let binding = effect_bindings::WallbangEffectBindings::resolve(&Default::default(), 1).unwrap();
    let mut objects = Objects::default();
    let receiver = objects.effects.as_mut_ptr().cast();
    assert!(binding.owner(std::ptr::null_mut()).is_none());
    assert!(binding.owner(receiver).is_none());
    objects.effects[1] = objects.player.as_mut_ptr() as usize;
    assert!(binding.owner(receiver).is_none());
    objects.connect();
    assert_eq!(
        binding.owner(receiver),
        Some(objects.player.as_mut_ptr().cast())
    );
    let mut replacement = [0usize; 2];
    replacement[1] = objects.effects[1];
    objects.player[2] = replacement.as_mut_ptr() as usize;
    assert!(binding.owner(receiver).is_none());
    assert_eq!(
        binding.owner(replacement.as_mut_ptr().cast()),
        Some(objects.player.as_mut_ptr().cast())
    );
}

static INSTALLED: AtomicBool = AtomicBool::new(true);
static MENU: AtomicBool = AtomicBool::new(false);
static REQUESTED: AtomicBool = AtomicBool::new(true);
static AVAILABLE: AtomicBool = AtomicBool::new(true);
static LOCAL: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static LAST_RECEIVER: AtomicUsize = AtomicUsize::new(0);
static LAST_EFFECT: AtomicUsize = AtomicUsize::new(0);
static LAST_METHOD: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_RESULT: AtomicBool = AtomicBool::new(false);
fn is_menu_open() -> bool {
    MENU.load(Ordering::Relaxed)
}
mod config {
    pub struct Config {
        pub weapon: Weapon,
    }
    pub struct Weapon {
        pub wallbang: bool,
    }
    pub struct Global;
    pub fn global() -> Global {
        Global
    }
    impl Global {
        pub fn read(&self) -> Config {
            Config {
                weapon: Weapon {
                    wallbang: super::REQUESTED.load(super::Ordering::Relaxed),
                },
            }
        }
    }
}
struct Player;
impl Player {
    fn is_local_with(&self, _: &il2cpp::Il2CppApi, owner: Object) -> bool {
        owner as usize == LOCAL.load(Ordering::Relaxed)
    }
}
struct Weapon {
    wallbang_effect: Option<effect_bindings::WallbangEffectBindings>,
}
struct Sdk {
    weapon: Weapon,
    player: Player,
}
struct Runtime {
    api: il2cpp::Il2CppApi,
    sdk: Sdk,
}
impl Runtime {
    fn api(&self) -> Option<&il2cpp::Il2CppApi> {
        AVAILABLE.load(Ordering::Relaxed).then_some(&self.api)
    }
    fn sdk(&self) -> Option<&Sdk> {
        Some(&self.sdk)
    }
}
struct HookState {
    runtime: Runtime,
    action_cleanup_requested: AtomicBool,
    wallbang_effect_original: Option<wallbang_effect::FnEffectQuery>,
}
// Test runtime owns immutable bindings; fake native identities are only consumed
// synchronously by the single detour test below.
unsafe impl Send for HookState {}
unsafe impl Sync for HookState {}
static HOOKS: OnceLock<HookState> = OnceLock::new();
struct CallGuard;
impl CallGuard {
    fn enter() -> Self {
        Self
    }
}
#[path = "../../src/hook/gameplay/wallbang_effect.rs"]
mod wallbang_effect;
unsafe extern "C" fn original(receiver: Object, effect: i32, method: *const c_void) -> bool {
    CALLS.fetch_add(1, Ordering::Relaxed);
    LAST_RECEIVER.store(receiver as usize, Ordering::Relaxed);
    LAST_EFFECT.store(effect as usize, Ordering::Relaxed);
    LAST_METHOD.store(method as usize, Ordering::Relaxed);
    ORIGINAL_RESULT.load(Ordering::Relaxed)
}

#[test]
fn detour_overrides_only_requested_local_effect_and_delegates_every_other_case() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = effect_bindings::WallbangEffectBindings::resolve(&api, 1);
    assert!(
        HOOKS
            .set(HookState {
                runtime: Runtime {
                    api,
                    sdk: Sdk {
                        player: Player,
                        weapon: Weapon {
                            wallbang_effect: bindings
                        }
                    }
                },
                action_cleanup_requested: AtomicBool::new(false),
                wallbang_effect_original: Some(original),
            })
            .is_ok()
    );
    let mut objects = Objects::default();
    let receiver = objects.connect();
    let method = &objects as *const Objects as *const c_void;
    LOCAL.store(objects.player.as_mut_ptr() as usize, Ordering::Relaxed);
    assert!(unsafe { wallbang_effect::query(receiver, 33, method) });
    assert_eq!(CALLS.load(Ordering::Relaxed), 0);
    let before = (objects.player, objects.effects);

    for (flag, disabled) in [
        (&REQUESTED, false),
        (&INSTALLED, false),
        (&MENU, true),
        (&AVAILABLE, false),
        (&HOOKS.get().unwrap().action_cleanup_requested, true),
    ] {
        let saved = flag.swap(disabled, Ordering::Relaxed);
        assert!(!unsafe { wallbang_effect::query(receiver, 33, method) });
        flag.store(saved, Ordering::Relaxed);
    }
    LOCAL.store(0, Ordering::Relaxed);
    assert!(!unsafe { wallbang_effect::query(receiver, 33, method) });
    LOCAL.store(objects.player.as_mut_ptr() as usize, Ordering::Relaxed);
    objects.player[2] = 0;
    assert!(!unsafe { wallbang_effect::query(receiver, 33, method) });
    objects.connect();
    assert!(!unsafe { wallbang_effect::query(std::ptr::null_mut(), 33, method) });
    for effect in [i32::MIN, -1, 0, 14, 32, 34, i32::MAX] {
        for result in [false, true] {
            ORIGINAL_RESULT.store(result, Ordering::Relaxed);
            let calls = CALLS.load(Ordering::Relaxed);
            assert_eq!(
                unsafe { wallbang_effect::query(receiver, effect, method) },
                result
            );
            assert_eq!(CALLS.load(Ordering::Relaxed), calls + 1);
            assert_eq!(LAST_RECEIVER.load(Ordering::Relaxed), receiver as usize);
            assert_eq!(LAST_EFFECT.load(Ordering::Relaxed), effect as usize);
            assert_eq!(LAST_METHOD.load(Ordering::Relaxed), method as usize);
        }
    }
    assert_eq!((objects.player, objects.effects), before);
}
