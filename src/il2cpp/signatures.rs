use super::{Class, Il2CppApi, Il2CppType, Method};
use std::ffi::CStr;

impl Il2CppApi {
    pub(crate) fn type_name_matches(&self, ty: Il2CppType, expected: &str) -> bool {
        if ty.is_null() {
            return false;
        }
        let Some(free) = self.free else {
            return false;
        };
        let actual = unsafe { (self.type_get_name)(ty) };
        if actual.is_null() {
            return false;
        }
        let matches = unsafe { CStr::from_ptr(actual) }.to_bytes() == expected.as_bytes();
        unsafe { free(actual.cast_mut().cast()) };
        matches
    }

    /// Returns the IL2CPP MethodAttributes.Static flag for a resolved method.
    pub fn method_is_static(&self, method: Method) -> Option<bool> {
        if method.is_null() {
            return None;
        }
        let get_flags = self.method_get_flags?;
        let mut implementation_flags = 0_u32;
        let flags = unsafe { get_flags(method, &mut implementation_flags) };
        Some(flags & 0x0010 != 0)
    }

    pub fn method_is_generic(&self, method: Method) -> Option<bool> {
        if method.is_null() {
            return None;
        }
        Some(unsafe { (self.method_is_generic?)(method) })
    }

    pub fn method_is_inflated(&self, method: Method) -> Option<bool> {
        if method.is_null() {
            return None;
        }
        Some(unsafe { (self.method_is_inflated?)(method) })
    }

    /// Bind a unique overload by exact parameter type names.
    ///
    /// Search starts at the supplied class and walks its parents. More than one
    /// exact candidate on the same declaring class is ambiguous and fails closed.
    pub fn method_with_signature(
        &self,
        class: Class,
        name: &str,
        parameters: &[&str],
    ) -> Option<Method> {
        if class.is_null() {
            return None;
        }
        let methods = self.class_get_methods?;
        let parent = self.class_get_parent?;
        let method_name = self.method_get_name?;
        let count = self.method_get_param_count?;
        let parameter = self.method_get_param?;

        let mut current = class;
        while !current.is_null() {
            let mut iter = std::ptr::null_mut();
            let mut candidate = None;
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
                    self.type_name_matches(ty, expected)
                });
                if matches {
                    if candidate.is_some() {
                        return None;
                    }
                    candidate = Some(method);
                }
            }
            if candidate.is_some() {
                return candidate;
            }
            current = unsafe { parent(current) };
        }
        None
    }

    /// Bind by parameter types, return type, and static/instance classification.
    pub fn method_with_signature_and_kind(
        &self,
        class: Class,
        name: &str,
        parameters: &[&str],
        return_type: &str,
        is_static: bool,
    ) -> Option<Method> {
        let method = self.method_with_signature(class, name, parameters)?;
        if self.method_is_generic(method)? || self.method_is_inflated(method)? {
            return None;
        }
        let return_ty = self.method_return_type(method)?;
        if !self.type_name_matches(return_ty, return_type)
            || self.method_is_static(method)? != is_static
        {
            return None;
        }
        Some(method)
    }
}
