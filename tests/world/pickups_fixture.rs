//! Production WorldSdk with pooled managed-object and metadata fixtures.
#![allow(dead_code)]
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { (address as *const T).read_unaligned() }
    }
}
mod il2cpp {
    use std::ffi::c_void;
    pub type Object = *mut c_void;
    pub type Image = usize;
    pub type Method = usize;
    pub struct Il2CppApi {
        pub missing_field: Option<&'static str>,
    }
    impl Il2CppApi {
        pub fn class_from_name(&self, _: Image, _: &str, name: &str) -> Option<usize> {
            (name == "BonusItem").then_some(1)
        }
        pub fn method_with_signature_and_kind(
            &self,
            _: usize,
            _: &str,
            _: &[&str],
            _: &str,
            _: bool,
        ) -> Option<Method> {
            None
        }
        pub fn method_from_name(&self, _: usize, _: &str, _: i32) -> Option<Method> {
            None
        }
        pub fn method_pointer(&self, _: Method) -> Option<*mut c_void> {
            None
        }
        pub fn field_offset(&self, _: usize, name: &str) -> Option<usize> {
            if self.missing_field == Some(name) {
                return None;
            }
            match name {
                "isActive" => Some(0x20),
                "isPickedUp" => Some(0x21),
                "type" => Some(0x24),
                _ => None,
            }
        }
        pub fn field_offset_by_type(&self, _: usize, _: &str) -> Option<usize> {
            None
        }
        pub unsafe fn invoke(&self, _: Method, _: Object, _: &mut [Object]) -> Object {
            std::ptr::null_mut()
        }
        pub unsafe fn unbox<T: Copy>(&self, _: Object) -> Option<T> {
            None
        }
        pub unsafe fn read_string(&self, _: Object) -> Option<String> {
            None
        }
    }
}
#[path = "../../src/sdk/world.rs"]
mod world;
#[test]
fn inactive_and_collected_pool_entries_are_excluded() {
    let api = il2cpp::Il2CppApi {
        missing_field: None,
    };
    let class = world::WorldSdk::resolve(&api, 0).classes[5].unwrap();
    let mut object = [0_u8; 64];
    let ptr = object.as_mut_ptr().cast();
    assert!(!class.active(&api, ptr, false));
    object[0x20] = 1;
    assert!(class.active(&api, ptr, false));
    object[0x21] = 1;
    assert!(!class.active(&api, ptr, false));
    object[0x21] = 0;
    object[0x24] = 14;
    assert_eq!(
        class
            .bonus_kind(object.as_mut_ptr().cast())
            .and_then(world::bonus::classic_kind),
        Some(world::bonus::BonusKind::Armor)
    );
}
#[test]
fn missing_pool_metadata_disables_observer() {
    for field in ["isActive", "isPickedUp", "type"] {
        let api = il2cpp::Il2CppApi {
            missing_field: Some(field),
        };
        assert!(world::WorldSdk::resolve(&api, 0).classes[5].is_none());
    }
}
