use super::{Class, Il2CppApi, Il2CppType, Method};
use crate::memory;
use std::{
    ffi::{CStr, c_void},
    mem::transmute,
};

impl Il2CppApi {
    /// Resolves a method only when exactly one overload on this class has the requested
    /// parameter types. Obfuscated methods can therefore be identified without guessing
    /// their names; ambiguous matches fail closed.
    pub fn unique_method_with_signature(
        &self,
        class: Class,
        parameters: &[&str],
    ) -> Option<Method> {
        let module = memory::get_module_handle("GameAssembly.dll")?;
        let methods: unsafe extern "C" fn(Class, *mut *mut c_void) -> Method = unsafe {
            transmute(memory::get_proc_address(
                module,
                "il2cpp_class_get_methods",
            )?)
        };
        let count: unsafe extern "C" fn(Method) -> u32 = unsafe {
            transmute(memory::get_proc_address(
                module,
                "il2cpp_method_get_param_count",
            )?)
        };
        let parameter: unsafe extern "C" fn(Method, u32) -> Il2CppType =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_method_get_param")?) };
        let free: unsafe extern "C" fn(*mut c_void) =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_free")?) };

        let mut iter = std::ptr::null_mut();
        let mut matched = None;
        loop {
            let method = unsafe { methods(class, &mut iter) };
            if method.is_null() {
                break;
            }
            if unsafe { count(method) } as usize != parameters.len() {
                continue;
            }
            let mut exact = true;
            for (index, expected) in parameters.iter().enumerate() {
                let ty = unsafe { parameter(method, index as u32) };
                if ty.is_null() {
                    exact = false;
                    break;
                }
                let actual = unsafe { (self.type_get_name)(ty) };
                if actual.is_null() {
                    exact = false;
                    break;
                }
                let equal = unsafe { CStr::from_ptr(actual) }.to_bytes() == expected.as_bytes();
                unsafe { free(actual.cast_mut().cast()) };
                if !equal {
                    exact = false;
                    break;
                }
            }
            if exact {
                if matched.is_some() {
                    return None;
                }
                matched = Some(method);
            }
        }
        matched
    }

    /// Returns the IL2CPP MethodAttributes.Static flag for a resolved method.
    pub fn method_is_static(&self, method: Method) -> Option<bool> {
        if method.is_null() {
            return None;
        }
        let module = memory::get_module_handle("GameAssembly.dll")?;
        let get_flags: unsafe extern "C" fn(Method, *mut u32) -> u32 =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_method_get_flags")?) };
        let mut implementation_flags = 0_u32;
        let flags = unsafe { get_flags(method, &mut implementation_flags) };
        Some(flags & 0x0010 != 0)
    }
}

impl Il2CppApi {
    /// Bind only an overload whose runtime parameter types match the call ABI.
    /// In particular, generic GetComponentInParent(bool) is not the Type overload.
    pub fn method_with_signature(
        &self,
        class: Class,
        name: &str,
        parameters: &[&str],
    ) -> Option<Method> {
        let module = memory::get_module_handle("GameAssembly.dll")?;
        let methods: unsafe extern "C" fn(Class, *mut *mut c_void) -> Method = unsafe {
            transmute(memory::get_proc_address(
                module,
                "il2cpp_class_get_methods",
            )?)
        };
        let parent: unsafe extern "C" fn(Class) -> Class =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_class_get_parent")?) };
        let method_name: unsafe extern "C" fn(Method) -> *const i8 =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_method_get_name")?) };
        let count: unsafe extern "C" fn(Method) -> u32 = unsafe {
            transmute(memory::get_proc_address(
                module,
                "il2cpp_method_get_param_count",
            )?)
        };
        let parameter: unsafe extern "C" fn(Method, u32) -> Il2CppType =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_method_get_param")?) };
        let free: unsafe extern "C" fn(*mut c_void) =
            unsafe { transmute(memory::get_proc_address(module, "il2cpp_free")?) };
        let mut current = class;
        while !current.is_null() {
            let mut iter = std::ptr::null_mut();
            loop {
                let method = unsafe { methods(current, &mut iter) };
                if method.is_null() {
                    break;
                }
                let actual_name = unsafe { method_name(method) };
                if actual_name.is_null()
                    || unsafe { CStr::from_ptr(actual_name) }.to_bytes() != name.as_bytes()
                    || unsafe { count(method) } as usize != parameters.len()
                {
                    continue;
                }
                let matches = parameters.iter().enumerate().all(|(index, expected)| {
                    let ty = unsafe { parameter(method, index as u32) };
                    if ty.is_null() {
                        return false;
                    }
                    let actual = unsafe { (self.type_get_name)(ty) };
                    if actual.is_null() {
                        return false;
                    }
                    let matches =
                        unsafe { CStr::from_ptr(actual) }.to_bytes() == expected.as_bytes();
                    unsafe {
                        free(actual.cast_mut().cast());
                    }
                    matches
                });
                if matches {
                    return Some(method);
                }
            }
            current = unsafe { parent(current) };
        }
        None
    }
}
