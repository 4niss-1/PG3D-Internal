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
        pub missing: bool,
        pub fail_retain: bool,
        pub retained: Cell<usize>,
    }
    impl Il2CppApi {
        pub fn class_from_name(&self, _: Image, _: &str, name: &str) -> Option<usize> {
            match name {
                "Player_move_c" => Some(1),
                "WeaponSounds" => Some(3),
                _ => None,
            }
        }
        pub fn nested_class(&self, _: usize, _: &str) -> Option<usize> {
            Some(2)
        }
        pub fn method_with_signature(&self, _: usize, _: &str, _: &[&str]) -> Option<usize> {
            Some(1)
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
        pub fn method_pointer(&self, _: usize) -> Option<*mut c_void> {
            Some(std::ptr::dangling_mut())
        }
        pub fn field_offset(&self, _: usize, name: &str) -> Option<usize> {
            if self.missing {
                return None;
            }
            Some(match name {
                "<>4__this" => 8,
                "<>1__state" => 0,
                "<_curWeaponSounds>5__3" => 16,
                "countInSeriaBazooka" => 0,
                "stepTimeInSeriaBazooka" => 4,
                "bazookaDelay" => 8,
                _ => return None,
            })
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
        unsafe { (address as *mut T).write(value) }
    }
}
#[path = "../../src/sdk/weapon/rocket_multi_shot.rs"]
mod rocket_multi_shot;
#[repr(C)]
struct Weapon {
    count: i32,
    interval: f32,
    launch_delay: f32,
}
impl Weapon {
    fn object(&mut self) -> il2cpp::Object {
        std::ptr::from_mut(self).cast()
    }
}

#[test]
fn native_projectile_loop_gets_two_iterations_without_waits_and_restores_settings() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = rocket_multi_shot::RocketMultiShotBindings::resolve(&api, 1).unwrap();
    for count in [1, 3, 32] {
        let mut weapon = Weapon {
            count,
            interval: 0.1,
            launch_delay: 0.25,
        };
        let pair = bindings.begin(&api, weapon.object(), 1, 2).unwrap();
        assert_eq!(weapon.count, count * 2);
        assert_eq!(weapon.interval, 0.0);
        assert_eq!(weapon.launch_delay, 0.0);
        assert_eq!(api.retained.get(), 1);
        drop(pair);
        assert_eq!(weapon.count, count);
        assert_eq!(weapon.interval, 0.1);
        assert_eq!(weapon.launch_delay, 0.25);
        assert_eq!(api.retained.get(), 0);
    }
}

#[test]
fn malformed_counts_and_retain_failure_do_not_mutate_weapon() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = rocket_multi_shot::RocketMultiShotBindings::resolve(&api, 1).unwrap();
    for count in [i32::MIN, -1, 0, 33, i32::MAX] {
        let mut weapon = Weapon {
            count,
            interval: 0.1,
            launch_delay: 0.25,
        };
        assert!(bindings.begin(&api, weapon.object(), 1, 2).is_none());
        assert_eq!(weapon.count, count);
        assert_eq!(weapon.interval, 0.1);
        assert_eq!(api.retained.get(), 0);
    }
    let api = il2cpp::Il2CppApi {
        fail_retain: true,
        ..Default::default()
    };
    let mut weapon = Weapon {
        count: 1,
        interval: 0.1,
        launch_delay: 0.25,
    };
    assert!(bindings.begin(&api, weapon.object(), 1, 2).is_none());
    assert_eq!(weapon.count, 1);
}

#[test]
fn missing_metadata_and_null_iterator_are_unavailable() {
    let api = il2cpp::Il2CppApi {
        missing: true,
        ..Default::default()
    };
    assert!(rocket_multi_shot::RocketMultiShotBindings::resolve(&api, 1).is_none());
    let api = il2cpp::Il2CppApi::default();
    let bindings = rocket_multi_shot::RocketMultiShotBindings::resolve(&api, 1).unwrap();
    assert!(bindings.context(std::ptr::null_mut()).is_none());
}

#[test]
fn initial_native_prefire_wait_is_preserved_then_pair_is_synchronous() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = rocket_multi_shot::RocketMultiShotBindings::resolve(&api, 1).unwrap();
    let mut weapon = Weapon {
        count: 1,
        interval: 0.1,
        launch_delay: 0.25,
    };
    assert!(bindings.begin(&api, weapon.object(), 0, 2).is_none());
    assert_eq!(weapon.count, 1);
    assert_eq!(weapon.launch_delay, 0.25);
    let pair = bindings.begin(&api, weapon.object(), 1, 2).unwrap();
    assert_eq!(weapon.count, 2);
    assert_eq!(weapon.launch_delay, 0.0);
    assert_eq!(weapon.interval, 0.0);
    drop(pair);
    assert_eq!(weapon.launch_delay, 0.25);
}

#[test]
fn completed_iterator_never_restarts_a_pair() {
    let api = il2cpp::Il2CppApi::default();
    let bindings = rocket_multi_shot::RocketMultiShotBindings::resolve(&api, 1).unwrap();
    let mut weapon = Weapon {
        count: 1,
        interval: 0.1,
        launch_delay: 0.0,
    };
    for state in [-1, 3, i32::MAX] {
        assert!(bindings.begin(&api, weapon.object(), state, 2).is_none());
        assert_eq!(weapon.count, 1);
        assert_eq!(api.retained.get(), 0);
    }
    let pair = bindings.begin(&api, weapon.object(), 0, 2).unwrap();
    assert_eq!(weapon.count, 2);
    drop(pair);
    assert_eq!(weapon.count, 1);
}
