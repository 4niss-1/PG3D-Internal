#![allow(dead_code)]
use std::ffi::c_void;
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
            if self.missing == Some(name) {
                return None;
            }
            Some(match (ns, name) {
                ("", "BallisticBullet") => 1,
                ("PGCompany.Gui", "丅丝丂丑丄丈世丂丌") => 2,
                ("", "WeaponSounds") => 3,
                _ => panic!("unexpected class"),
            })
        }
        pub fn method_with_signature(
            &self,
            class: usize,
            name: &str,
            args: &[&str],
        ) -> Option<usize> {
            assert_eq!(class, 1);
            let id = match name {
                "FixedUpdate" => {
                    assert!(args.is_empty());
                    1
                }
                "StartBullet" => {
                    assert_eq!(
                        args,
                        &[
                            "PGCompany.Gui.丅丝丂丑丄丈世丂丌",
                            "UnityEngine.Vector3",
                            "UnityEngine.Vector3",
                            "UnityEngine.Vector3",
                            "System.Boolean",
                            "UnityEngine.RaycastHit"
                        ]
                    );
                    2
                }
                _ => panic!("unexpected method"),
            };
            (self.missing != Some(name)).then_some(id)
        }
        pub fn method_with_signature_and_kind(
            &self,
            class: usize,
            name: &str,
            args: &[&str],
            _: &str,
            _: bool,
        ) -> Option<usize> {
            self.method_with_signature(class, name, args)
        }
        pub fn method_pointer(&self, method: usize) -> Option<*mut c_void> {
            match self.missing {
                Some("pointer") => None,
                Some("null_pointer") => Some(std::ptr::null_mut()),
                _ => Some(method as *mut c_void),
            }
        }
        pub fn field_offset(&self, class: usize, name: &str) -> Option<usize> {
            if self.missing == Some(name) {
                return None;
            }
            Some(match (class, name) {
                (1, "世丄专上丛丐丝专丅") => 0,
                (1, "丐丌七丂丁丙丑丑不") => 8,
                (2, "丒丌丟丏三一丕世上") => 0,
                (3, "丒丁丆万丌丑世丂丝") => 0,
                _ => panic!("unexpected field"),
            })
        }
    }
}
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read() }
    }
}
#[path = "../../src/sdk/weapon/wallbang_ballistic.rs"]
mod ballistic;

#[test]
fn missing_metadata_or_entrypoints_disable_ballistic_bindings() {
    for missing in [
        "BallisticBullet",
        "丅丝丂丑丄丈世丂丌",
        "WeaponSounds",
        "FixedUpdate",
        "StartBullet",
        "pointer",
        "null_pointer",
        "世丄专上丛丐丝专丅",
        "丐丌七丂丁丙丑丑不",
        "丒丌丟丏三一丕世上",
        "丒丁丆万丌丑世丂丝",
    ] {
        assert!(
            ballistic::WallbangBallisticBindings::resolve(
                &il2cpp::Il2CppApi {
                    missing: Some(missing)
                },
                1
            )
            .is_none()
        );
    }
}

#[test]
fn fixed_update_requires_matching_weapon_and_context_and_never_caches_owner() {
    let b = ballistic::WallbangBallisticBindings::resolve(&Default::default(), 1).unwrap();
    let mut player = 0usize;
    let mut remote = 0usize;
    let mut weapon = [&mut player as *mut usize as usize];
    let mut context = [weapon.as_mut_ptr() as usize];
    let mut bullet = [weapon.as_mut_ptr() as usize, context.as_mut_ptr() as usize];
    let receiver = bullet.as_mut_ptr().cast();
    assert_eq!(b.owner(receiver), Some((&mut player as *mut usize).cast()));
    weapon[0] = &mut remote as *mut usize as usize;
    assert_eq!(b.owner(receiver), Some((&mut remote as *mut usize).cast()));
    weapon[0] = 0;
    assert_eq!(weapon[0], 0);
    assert!(b.owner(receiver).is_none());
    bullet[0] = 0;
    assert!(b.owner(receiver).is_none());
    bullet[1] = 0;
    assert!(b.owner(receiver).is_none());
    assert!(b.owner(std::ptr::null_mut()).is_none());
    context[0] = 0;
    bullet[1] = context.as_mut_ptr() as usize;
    assert_eq!(bullet[1], context.as_mut_ptr() as usize);
    assert!(b.owner(receiver).is_none());
}

#[test]
fn start_uses_incoming_context_instead_of_stale_pooled_bullet_fields() {
    let b = ballistic::WallbangBallisticBindings::resolve(&Default::default(), 1).unwrap();
    let mut player = 0usize;
    let mut weapon = [&mut player as *mut usize as usize];
    let mut context = [weapon.as_mut_ptr() as usize];
    let mut bullet = [0usize; 2];
    let receiver = bullet.as_mut_ptr().cast();
    let incoming = context.as_mut_ptr().cast();
    assert!(b.owner(receiver).is_none());
    assert_eq!(
        b.start_owner(receiver, incoming),
        Some((&mut player as *mut usize).cast())
    );
    assert!(b.start_owner(std::ptr::null_mut(), incoming).is_none());
    assert!(b.start_owner(receiver, std::ptr::null_mut()).is_none());
    assert_eq!(bullet, [0; 2]);
}

use il2cpp::Object;
use pg3d_math::Vec3;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
mod core {
    pub mod wallbang {
        use std::cell::Cell;
        thread_local! { static ACTIVE: Cell<bool> = const { Cell::new(false) }; }
        pub struct AttackScope(bool);
        impl AttackScope {
            pub fn enter(enabled: bool) -> Self {
                Self(ACTIVE.replace(enabled))
            }
            pub fn active() -> bool {
                ACTIVE.get()
            }
        }
        impl Drop for AttackScope {
            fn drop(&mut self) {
                ACTIVE.set(self.0);
            }
        }
    }
}
static INSTALLED: AtomicBool = AtomicBool::new(true);
static MENU: AtomicBool = AtomicBool::new(false);
static REQUESTED: AtomicBool = AtomicBool::new(true);
static LOCAL: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static EXPECT_ENABLED: AtomicBool = AtomicBool::new(false);
static EXPECT_RECEIVER: AtomicUsize = AtomicUsize::new(0);
static EXPECT_CONTEXT: AtomicUsize = AtomicUsize::new(0);
static EXPECT_METHOD: AtomicUsize = AtomicUsize::new(0);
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
    wallbang_ballistic: Option<ballistic::WallbangBallisticBindings>,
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
        Some(&self.api)
    }
    fn sdk(&self) -> Option<&Sdk> {
        Some(&self.sdk)
    }
}
struct HookState {
    runtime: Runtime,
    action_cleanup_requested: AtomicBool,
    wallbang_ballistic_fixed_update_original: Option<wallbang_ballistic::FnBallisticFixedUpdate>,
    wallbang_ballistic_start_bullet_original: Option<wallbang_ballistic::FnBallisticStartBullet>,
}
unsafe impl Send for HookState {}
unsafe impl Sync for HookState {}
static HOOKS: OnceLock<HookState> = OnceLock::new();
struct CallGuard;
impl CallGuard {
    fn enter() -> Self {
        Self
    }
}
#[path = "../../src/hook/gameplay/wallbang_ballistic.rs"]
mod wallbang_ballistic;
unsafe extern "C" fn fixed_original(receiver: Object, method: *const c_void) {
    assert_eq!(receiver as usize, EXPECT_RECEIVER.load(Ordering::Relaxed));
    assert_eq!(method as usize, EXPECT_METHOD.load(Ordering::Relaxed));
    assert_eq!(
        core::wallbang::AttackScope::active(),
        EXPECT_ENABLED.load(Ordering::Relaxed)
    );
    CALLS.fetch_add(1, Ordering::Relaxed);
}
unsafe extern "C" fn start_original(
    receiver: Object,
    context: Object,
    a: *const Vec3,
    b: *const Vec3,
    c: *const Vec3,
    hit: bool,
    ray_hit: *const c_void,
    method: *const c_void,
) {
    assert_eq!(context as usize, EXPECT_CONTEXT.load(Ordering::Relaxed));
    assert_eq!(a.cast::<c_void>(), method);
    assert_eq!(b.cast::<c_void>(), method);
    assert_eq!(c.cast::<c_void>(), method);
    assert_eq!(ray_hit, method);
    assert!(hit);
    unsafe { fixed_original(receiver, method) };
}

#[test]
fn detours_scope_local_attacks_mask_remote_nested_calls_and_forward_all_arguments() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = ballistic::WallbangBallisticBindings::resolve(&api, 1);
    assert!(
        HOOKS
            .set(HookState {
                runtime: Runtime {
                    api,
                    sdk: Sdk {
                        player: Player,
                        weapon: Weapon {
                            wallbang_ballistic: bindings
                        }
                    }
                },
                action_cleanup_requested: AtomicBool::new(false),
                wallbang_ballistic_fixed_update_original: Some(fixed_original),
                wallbang_ballistic_start_bullet_original: Some(start_original),
            })
            .is_ok()
    );
    let mut player = 0usize;
    let mut weapon = [&mut player as *mut usize as usize];
    let mut context = [weapon.as_mut_ptr() as usize];
    let mut bullet = [weapon.as_mut_ptr() as usize, context.as_mut_ptr() as usize];
    let receiver = bullet.as_mut_ptr().cast();
    let method = &player as *const usize as *const c_void;
    LOCAL.store(&mut player as *mut usize as usize, Ordering::Relaxed);
    EXPECT_RECEIVER.store(receiver as usize, Ordering::Relaxed);
    EXPECT_CONTEXT.store(context.as_mut_ptr() as usize, Ordering::Relaxed);
    EXPECT_METHOD.store(method as usize, Ordering::Relaxed);
    EXPECT_ENABLED.store(true, Ordering::Relaxed);
    unsafe { wallbang_ballistic::fixed_update(receiver, method) };
    assert!(!core::wallbang::AttackScope::active());
    bullet[0] = 0; // Start must use incoming context even on an uninitialized pool entry.
    assert_eq!(bullet[0], 0);
    unsafe {
        wallbang_ballistic::start_bullet(
            receiver,
            context.as_mut_ptr().cast(),
            method.cast(),
            method.cast(),
            method.cast(),
            true,
            method,
            method,
        )
    };
    assert!(!core::wallbang::AttackScope::active());
    bullet[0] = weapon.as_mut_ptr() as usize;
    assert_eq!(bullet[0], weapon.as_mut_ptr() as usize);
    let outer = core::wallbang::AttackScope::enter(true);
    EXPECT_ENABLED.store(false, Ordering::Relaxed);
    LOCAL.store(0, Ordering::Relaxed);
    unsafe { wallbang_ballistic::fixed_update(receiver, method) };
    assert!(core::wallbang::AttackScope::active());
    LOCAL.store(&mut player as *mut usize as usize, Ordering::Relaxed);
    for (flag, disabled) in [
        (&INSTALLED, false),
        (&REQUESTED, false),
        (&MENU, true),
        (&HOOKS.get().unwrap().action_cleanup_requested, true),
    ] {
        let previous = flag.swap(disabled, Ordering::Relaxed);
        unsafe { wallbang_ballistic::fixed_update(receiver, method) };
        assert!(core::wallbang::AttackScope::active());
        flag.store(previous, Ordering::Relaxed);
    }
    drop(outer);
    assert!(!core::wallbang::AttackScope::active());
    assert_eq!(CALLS.load(Ordering::Relaxed), 7);
}
