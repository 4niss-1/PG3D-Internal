#![allow(dead_code)]
use std::{cell::RefCell, ffi::c_void};
type Object = *mut c_void;
type Class = usize;
type Image = usize;
type Method = usize;
struct Il2CppApi {
    ngui: Object,
    handler: Object,
    enabled: bool,
    calls: RefCell<Vec<(Method, Object)>>,
}
impl Il2CppApi {
    fn class_from_name(&self, _: Image, _: &str, name: &str) -> Option<Class> {
        match name {
            "UIButton" => Some(1),
            "ButtonHandler" => Some(2),
            "GameObject" => Some(3),
            _ => None,
        }
    }
    fn reflection_type(&self, class: Class) -> Option<Object> {
        Some(class as Object)
    }
    fn method_with_signature(&self, _: Class, name: &str, _: &[&str]) -> Option<Method> {
        match name {
            "GetComponent" => Some(100),
            "get_isEnabled" => Some(101),
            "OnClick" => Some(102),
            "DoClick" => Some(103),
            _ => None,
        }
    }
    fn method_with_signature_and_kind(
        &self,
        class: Class,
        name: &str,
        parameters: &[&str],
        _: &str,
        _: bool,
    ) -> Option<Method> {
        self.method_with_signature(class, name, parameters)
    }
    fn field_offset(&self, _: Class, name: &str) -> Option<usize> {
        (name == "isEnable").then_some(16)
    }
    unsafe fn invoke(&self, method: Method, _: Object, args: &mut [Object]) -> Object {
        match method {
            100 if args[0] as usize == 1 => self.ngui,
            100 => self.handler,
            101 => (&self.enabled as *const bool).cast_mut().cast(),
            _ => std::ptr::null_mut(),
        }
    }
    unsafe fn unbox<T: Copy>(&self, object: Object) -> Option<T> {
        if object.is_null() {
            None
        } else {
            Some(unsafe { *object.cast::<T>() })
        }
    }
    unsafe fn invoke_checked(&self, method: Method, object: Object, _: &mut [Object]) -> bool {
        self.calls.borrow_mut().push((method, object));
        true
    }
}
struct UnitySdk(Option<bool>);
impl UnitySdk {
    fn game_object_active_in_hierarchy(&self, _: &Il2CppApi, _: Object) -> Option<bool> {
        self.0
    }
}
mod memory {
    pub unsafe fn read<T: Copy>(address: usize) -> T {
        unsafe { *(address as *const T) }
    }
}
#[path = "../../src/sdk/automation/buttons.rs"]
mod buttons;
fn api(ngui: Object, handler: Object, enabled: bool) -> Il2CppApi {
    Il2CppApi {
        ngui,
        handler,
        enabled,
        calls: RefCell::new(Vec::new()),
    }
}
#[test]
fn button_handler_uses_its_native_click_after_reading_enabled() {
    let mut object = [0_u64, 0, 1];
    let handler = object.as_mut_ptr().cast();
    let api = api(std::ptr::null_mut(), handler, false);
    let sdk = buttons::ButtonSdk::resolve(&api, 1, 1).unwrap();
    let go = std::ptr::dangling_mut::<c_void>();
    assert_eq!(sdk.ready(&api, &UnitySdk(Some(true)), go), Some(true));
    assert!(sdk.click(&api, &UnitySdk(Some(true)), go));
    assert_eq!(&*api.calls.borrow(), &[(103, handler)]);
    object[2] = 0;
    assert_eq!(object[2], 0);
    assert!(!sdk.click(&api, &UnitySdk(Some(true)), go));
    assert_eq!(api.calls.borrow().len(), 1);
}
#[test]
fn disabled_ngui_and_inactive_ui_never_click() {
    let api = api(
        std::ptr::dangling_mut::<c_void>(),
        std::ptr::null_mut(),
        false,
    );
    let sdk = buttons::ButtonSdk::resolve(&api, 1, 1).unwrap();
    let go = std::ptr::dangling_mut::<c_void>();
    for active in [Some(true), Some(false), None] {
        assert!(!sdk.click(&api, &UnitySdk(active), go));
    }
    assert!(api.calls.borrow().is_empty());
}
#[test]
fn ngui_uses_original_callback_and_unknown_button_fails_closed() {
    let api = api(
        std::ptr::dangling_mut::<c_void>(),
        std::ptr::null_mut(),
        true,
    );
    let sdk = buttons::ButtonSdk::resolve(&api, 1, 1).unwrap();
    let go = std::ptr::dangling_mut::<c_void>();
    assert!(sdk.click(&api, &UnitySdk(Some(true)), go));
    assert_eq!(api.calls.borrow()[0].0, 102);
    let missing = self::api(std::ptr::null_mut(), std::ptr::null_mut(), true);
    assert_eq!(sdk.ready(&missing, &UnitySdk(Some(true)), go), None);
    assert!(!sdk.click(&missing, &UnitySdk(Some(true)), go));
}
