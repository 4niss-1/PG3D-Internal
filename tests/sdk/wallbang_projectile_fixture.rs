#![allow(dead_code)]
use std::cell::Cell;
use std::ffi::c_void;

mod il2cpp {
    use super::*;
    pub type Object = *mut c_void;
    pub type Image = usize;
    pub type GcHandle = usize;
    #[derive(Default)]
    pub struct Il2CppApi {
        pub fail_retain: bool,
        pub missing: bool,
        pub retained: Cell<usize>,
    }
    impl Il2CppApi {
        pub fn class_from_name(&self, _: Image, _: &str, name: &str) -> Option<usize> {
            if self.missing {
                return None;
            }
            match name {
                "Rocket" => Some(1),
                "RocketSettings" => Some(2),
                _ => None,
            }
        }
        pub fn method_with_signature(
            &self,
            class: usize,
            name: &str,
            args: &[&str],
        ) -> Option<usize> {
            assert_eq!(class, 1);
            let names = [
                "OnCollisionEnter",
                "OnTriggerEnter",
                "OnTriggerStay",
                "OnTriggerExit",
            ];
            let index = names.iter().position(|candidate| *candidate == name)?;
            assert_eq!(
                args,
                [if index == 0 {
                    "UnityEngine.Collision"
                } else {
                    "UnityEngine.Collider"
                }]
            );
            Some(index + 1)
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
        pub fn method_pointer(&self, _: usize) -> Option<*mut c_void> {
            Some(std::ptr::dangling_mut())
        }
        pub fn field_offset(&self, class: usize, name: &str) -> Option<usize> {
            match (class, name) {
                (1, "与不丏且丞丗七丌不") | (2, "throughWalls") => Some(0),
                _ => None,
            }
        }
        pub fn field_offset_by_type(&self, class: usize, name: &str) -> Option<usize> {
            assert_eq!((class, name), (1, "RocketSettings"));
            Some(std::mem::size_of::<usize>())
        }
        pub fn retain_object(&self, object: Object) -> Option<GcHandle> {
            if self.fail_retain || object.is_null() {
                return None;
            }
            self.retained.set(self.retained.get() + 1);
            Some(object as usize)
        }
        pub fn retained_object(&self, handle: GcHandle) -> Option<Object> {
            Some(handle as Object)
        }
        pub fn release_object(&self, _: GcHandle) {
            self.retained.set(self.retained.get() - 1);
        }
    }
}
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read() }
    }
    pub unsafe fn write<T>(address: usize, value: T) {
        unsafe { (address as *mut T).write(value) };
    }
}
#[path = "../../src/sdk/weapon/wallbang_projectile.rs"]
mod projectile;
use il2cpp::Object;

#[test]
fn restores_exact_component_after_settings_replacement_and_pool_reset() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = projectile::RocketWallbangBindings::resolve(&api, 1).unwrap();
    assert!(bindings.callback_ptrs.iter().all(Option::is_some));
    let mut old = 0_u8;
    let mut replacement = 0_u8;
    let mut rocket = [1_usize, (&mut old as *mut u8) as usize];
    let ptr = rocket.as_mut_ptr().cast();
    let scope = bindings.begin(&api, ptr, 1 as Object).unwrap();
    assert_eq!(old, 1);
    rocket[1] = (&mut replacement as *mut u8) as usize;
    rocket[0] = 0;
    assert_eq!(rocket[0], 0);
    assert_eq!(rocket[1], (&mut replacement as *mut u8) as usize);
    drop(scope);
    assert_eq!((old, replacement, api.retained.get()), (0, 0, 0));
}

#[test]
fn nested_scopes_restore_both_native_flag_values_and_release_handles() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = projectile::RocketWallbangBindings::resolve(&api, 1).unwrap();
    for native in [0_u8, 1] {
        let mut settings = native;
        let mut rocket = [1_usize, (&mut settings as *mut u8) as usize];
        let ptr = rocket.as_mut_ptr().cast();
        let outer = bindings.begin(&api, ptr, 1 as Object).unwrap();
        let inner = bindings.begin(&api, ptr, 1 as Object).unwrap();
        drop(inner);
        assert_eq!(settings, 1);
        drop(outer);
        assert_eq!((settings, api.retained.get()), (native, 0));
    }
}

#[test]
fn null_remote_missing_settings_and_retention_failure_never_mutate() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = projectile::RocketWallbangBindings::resolve(&api, 1).unwrap();
    let mut settings = 0_u8;
    let mut rocket = [2_usize, (&mut settings as *mut u8) as usize];
    let ptr = rocket.as_mut_ptr().cast();
    assert!(bindings.begin(&api, ptr, 1 as Object).is_none());
    assert!(bindings.begin(&api, ptr, std::ptr::null_mut()).is_none());
    assert!(
        bindings
            .begin(&api, std::ptr::null_mut(), 1 as Object)
            .is_none()
    );
    let failed = il2cpp::Il2CppApi {
        fail_retain: true,
        ..Default::default()
    };
    assert!(bindings.begin(&failed, ptr, 2 as Object).is_none());
    rocket[1] = 0;
    assert_eq!(rocket[1], 0);
    assert!(bindings.begin(&api, ptr, 2 as Object).is_none());
    assert_eq!(
        (settings, api.retained.get(), failed.retained.get()),
        (0, 0, 0)
    );
    assert!(
        projectile::RocketWallbangBindings::resolve(
            &il2cpp::Il2CppApi {
                missing: true,
                ..Default::default()
            },
            1
        )
        .is_none()
    );
}

#[test]
fn unwinding_releases_the_scope_and_restores_settings() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = projectile::RocketWallbangBindings::resolve(&api, 1).unwrap();
    let mut settings = 0_u8;
    let mut rocket = [1_usize, (&mut settings as *mut u8) as usize];
    let ptr = rocket.as_mut_ptr().cast();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _scope = bindings.begin(&api, ptr, 1 as Object).unwrap();
        panic!("scope cleanup");
    }));
    assert!(result.is_err());
    assert_eq!((settings, api.retained.get()), (0, 0));
}
