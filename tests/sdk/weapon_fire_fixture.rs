#![allow(dead_code)]

use std::ffi::c_void;

mod il2cpp {
    pub type Object = *mut std::ffi::c_void;
}

mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read() }
    }
}

struct WeaponSdk {
    is_charging: Option<usize>,
    charge_time: Option<usize>,
}

#[path = "../../src/sdk/weapon/fire.rs"]
mod fire;

#[repr(C)]
struct FakeWeapon {
    is_charging: bool,
    charge_time: f32,
}

impl FakeWeapon {
    fn object(&mut self) -> il2cpp::Object {
        std::ptr::from_mut(self).cast()
    }

    fn sdk() -> WeaponSdk {
        WeaponSdk {
            is_charging: Some(std::mem::offset_of!(FakeWeapon, is_charging)),
            charge_time: Some(std::mem::offset_of!(FakeWeapon, charge_time)),
        }
    }
}

#[test]
fn zero_charge_time_keeps_a_small_nonzero_release_window() {
    let mut weapon = FakeWeapon {
        is_charging: true,
        charge_time: 0.0,
    };
    assert_eq!(FakeWeapon::sdk().auto_fire_charge_time(weapon.object()), Some(0.02));
}

#[test]
fn positive_charge_time_is_preserved() {
    let mut weapon = FakeWeapon {
        is_charging: true,
        charge_time: 0.75,
    };
    assert_eq!(FakeWeapon::sdk().auto_fire_charge_time(weapon.object()), Some(0.75));
}

#[test]
fn non_charging_weapon_has_no_charge_deadline() {
    let mut weapon = FakeWeapon {
        is_charging: false,
        charge_time: 0.75,
    };
    assert_eq!(FakeWeapon::sdk().auto_fire_charge_time(weapon.object()), None);
}

#[test]
fn invalid_or_negative_charge_time_is_unavailable() {
    for charge_time in [-0.1, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut weapon = FakeWeapon {
            is_charging: true,
            charge_time,
        };
        assert_eq!(FakeWeapon::sdk().auto_fire_charge_time(weapon.object()), None);
    }
}

#[test]
fn missing_bindings_and_null_weapons_are_unavailable() {
    let mut weapon = FakeWeapon {
        is_charging: true,
        charge_time: 0.5,
    };
    let object = weapon.object();
    assert_eq!(WeaponSdk { is_charging: None, charge_time: Some(0) }
        .auto_fire_charge_time(object), None);
    assert_eq!(WeaponSdk { is_charging: Some(0), charge_time: None }
        .auto_fire_charge_time(object), None);
    assert_eq!(FakeWeapon::sdk().auto_fire_charge_time(std::ptr::null_mut()), None);
}

#[test]
fn normalization_rejects_non_finite_and_negative_values() {
    assert_eq!(fire::normalize_charge_time(0.0), Some(0.02));
    assert_eq!(fire::normalize_charge_time(1.25), Some(1.25));
    assert_eq!(fire::normalize_charge_time(-0.25), None);
    assert_eq!(fire::normalize_charge_time(f32::NAN), None);
    assert_eq!(fire::normalize_charge_time(f32::INFINITY), None);
    assert_eq!(fire::normalize_charge_time(f32::NEG_INFINITY), None);
}
