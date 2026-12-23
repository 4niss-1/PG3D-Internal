//! Exercise the real signature binder against an in-memory IL2CPP metadata fixture.
//! The fixture reproduces Component's generic bool overload beside Type+bool.
use std::ffi::{CString, c_void};
type Class = *mut c_void;
type Method = *mut c_void;
type Il2CppType = *const c_void;
struct Il2CppApi {
    type_get_name: unsafe extern "C" fn(Il2CppType) -> *const i8,
    free: Option<unsafe extern "C" fn(*mut c_void)>,
    class_get_methods: Option<unsafe extern "C" fn(Class, *mut *mut c_void) -> Method>,
    class_get_parent: Option<unsafe extern "C" fn(Class) -> Class>,
    method_get_name: Option<unsafe extern "C" fn(Method) -> *const i8>,
    method_get_param_count: Option<unsafe extern "C" fn(Method) -> u32>,
    method_get_param: Option<unsafe extern "C" fn(Method, u32) -> Il2CppType>,
    method_get_flags: Option<unsafe extern "C" fn(Method, *mut u32) -> u32>,
    method_is_generic: Option<unsafe extern "C" fn(Method) -> bool>,
    method_is_inflated: Option<unsafe extern "C" fn(Method) -> bool>,
}
impl Il2CppApi {
    fn method_return_type(&self, method: Method) -> Option<Il2CppType> {
        (!method.is_null()).then_some(1 as Il2CppType)
    }

    fn method_from_name(&self, _class: Class, name: &str, count: i32) -> Option<Method> {
        match (name, count) {
            ("GetComponentInParent", 1) => Some(1 as Method), // T(bool), not Component(Type)
            ("GetComponentInParent", 2) => Some(2 as Method), // Component(Type, bool)
            ("FindObjectOfType", 1) => Some(5 as Method),
            ("BrokenMetadata", 2) => Some(3 as Method),
            _ => None,
        }
    }
}
unsafe extern "C" fn parameter(method: Method, index: u32) -> Il2CppType {
    let types: &[usize] = match method as usize {
        1 => &[1],
        2 => &[2, 1],
        4 => &[2],
        5 => &[1],
        _ => &[],
    };
    types.get(index as usize).copied().unwrap_or(0) as Il2CppType
}
unsafe extern "C" fn type_name(ty: Il2CppType) -> *const i8 {
    let name = match ty as usize {
        1 => "System.Boolean",
        2 => "System.Type",
        _ => return std::ptr::null(),
    };
    CString::new(name).unwrap().into_raw()
}
unsafe extern "C" fn free_name(pointer: *mut c_void) {
    drop(unsafe { CString::from_raw(pointer.cast()) });
}
unsafe extern "C" fn methods(_: Class, iter: *mut *mut c_void) -> Method {
    let index = unsafe { *iter } as usize;
    let ids = [1, 2, 3, 5, 4];
    if index >= ids.len() {
        return std::ptr::null_mut();
    }
    unsafe {
        *iter = (index + 1) as *mut c_void;
    }
    ids[index] as Method
}
unsafe extern "C" fn method_name(method: Method) -> *const i8 {
    match method as usize {
        1 | 2 => c"GetComponentInParent".as_ptr(),
        3 => c"BrokenMetadata".as_ptr(),
        _ => c"FindObjectOfType".as_ptr(),
    }
}
unsafe extern "C" fn count(method: Method) -> u32 {
    if matches!(method as usize, 2 | 3) {
        2
    } else {
        1
    }
}
unsafe extern "C" fn parent(_: Class) -> Class {
    std::ptr::null_mut()
}
unsafe extern "C" fn method_flags(_: Method, _: *mut u32) -> u32 {
    0
}
unsafe extern "C" fn method_is_generic(_: Method) -> bool {
    false
}
unsafe extern "C" fn method_is_inflated(_: Method) -> bool {
    false
}

fn fixture_api() -> Il2CppApi {
    Il2CppApi {
        type_get_name: type_name,
        free: Some(free_name),
        class_get_methods: Some(methods),
        class_get_parent: Some(parent),
        method_get_name: Some(method_name),
        method_get_param_count: Some(count),
        method_get_param: Some(parameter),
        method_get_flags: Some(method_flags),
        method_is_generic: Some(method_is_generic),
        method_is_inflated: Some(method_is_inflated),
    }
}
mod memory {
    use super::*;
    pub fn get_module_handle(_name: &str) -> Option<usize> {
        Some(1)
    }
    pub fn get_proc_address(_module: usize, name: &str) -> Option<*const c_void> {
        match name {
            "il2cpp_method_get_param" => Some(parameter as *const () as *const c_void),
            "il2cpp_class_get_methods" => Some(methods as *const () as *const c_void),
            "il2cpp_class_get_parent" => Some(parent as *const () as *const c_void),
            "il2cpp_method_get_name" => Some(method_name as *const () as *const c_void),
            "il2cpp_method_get_param_count" => Some(count as *const () as *const c_void),
            "il2cpp_free" => Some(free_name as *const () as *const c_void),
            _ => None,
        }
    }
}
#[path = "../../src/il2cpp/signatures.rs"]
mod signatures;

#[test]
fn selects_type_and_bool_overload_and_rejects_the_generic_bool_trap() {
    let api = fixture_api();
    let class = 1 as Class;
    // An arity-only lookup succeeds for the wrong generic overload, just as it
    // did in the failed native trace. A Type argument is not valid for it.
    assert!(
        api.method_from_name(class, "GetComponentInParent", 1)
            .is_some()
    );
    assert!(
        api.method_with_signature(class, "GetComponentInParent", &["System.Type"])
            .is_none()
    );
    assert_eq!(
        api.method_with_signature(
            class,
            "GetComponentInParent",
            &["System.Type", "System.Boolean"]
        ),
        Some(2 as Method)
    );
}
#[test]
fn same_arity_with_wrong_parameter_types_is_not_callable() {
    let api = fixture_api();
    assert!(
        api.method_with_signature(
            1 as Class,
            "GetComponentInParent",
            &["System.Type", "System.Int32"]
        )
        .is_none()
    );
}
#[test]
fn missing_methods_and_incomplete_metadata_fail_closed() {
    let api = fixture_api();
    for name in ["Missing", "BrokenMetadata"] {
        assert!(
            api.method_with_signature(1 as Class, name, &["System.Type", "System.Boolean"])
                .is_none()
        );
    }
}

#[test]
fn strict_binding_checks_parameter_return_type_and_instance_kind() {
    let api = fixture_api();
    assert_eq!(
        api.method_with_signature_and_kind(
            1 as Class,
            "FindObjectOfType",
            &["System.Boolean"],
            "System.Boolean",
            false,
        ),
        Some(5 as Method)
    );
    assert!(
        api.method_with_signature_and_kind(
            1 as Class,
            "FindObjectOfType",
            &["System.Boolean"],
            "System.Boolean",
            true,
        )
        .is_none()
    );
}

#[test]
fn finds_matching_type_overload_after_bool_overload() {
    let api = fixture_api();
    assert_eq!(
        api.method_with_signature(1 as Class, "FindObjectOfType", &["System.Type"]),
        Some(4 as Method)
    );
}
