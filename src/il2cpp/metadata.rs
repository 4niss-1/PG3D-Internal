use super::*;

impl Il2CppApi {
    pub fn virtual_method(&self, object: Object, method: Method) -> Option<Method> {
        if object.is_null() || method.is_null() {
            return None;
        }
        let resolved = unsafe { (self.object_get_virtual_method?)(object, method) };
        (!resolved.is_null()).then_some(resolved)
    }

    pub fn class_from_name(&self, image: Image, namespace: &str, name: &str) -> Option<Class> {
        let c_ns = CString::new(namespace).ok()?;
        let c_name = CString::new(name).ok()?;
        let klass = unsafe { (self.class_from_name)(image, c_ns.as_ptr(), c_name.as_ptr()) };
        if klass.is_null() { None } else { Some(klass) }
    }

    pub fn field_offset(&self, klass: Class, name: &str) -> Option<usize> {
        let c_name = CString::new(name).ok()?;
        let field = unsafe { (self.class_get_field_from_name)(klass, c_name.as_ptr()) };
        if field.is_null() {
            return None;
        }
        Some(unsafe { (self.field_get_offset)(field) })
    }

    /// Finds the byte offset of the first field on `klass` whose IL2CPP type name matches `type_name`.
    /// Useful when field names are obfuscated but the field's type name is not.
    pub fn field_offset_by_type(&self, klass: Class, type_name: &str) -> Option<usize> {
        // il2cpp_type_get_name allocates; require the matching deallocator to avoid leaking.
        let free = self.free?;
        let mut iter: *mut c_void = ptr::null_mut();
        loop {
            let field = unsafe { (self.class_get_fields)(klass, &mut iter) };
            if field.is_null() {
                return None;
            }
            let ty = unsafe { (self.field_get_type)(field) };
            if ty.is_null() {
                continue;
            }
            let name_ptr = unsafe { (self.type_get_name)(ty) };
            let matched = if name_ptr.is_null() {
                false
            } else {
                let is_match = unsafe { memory::read_cstr(name_ptr) }.is_some_and(|name| {
                    name == type_name
                        || name
                            .strip_suffix(type_name)
                            .is_some_and(|prefix| prefix.ends_with('.'))
                });
                unsafe { free(name_ptr.cast_mut().cast()) };
                is_match
            };
            if matched {
                return Some(unsafe { (self.field_get_offset)(field) });
            }
        }
    }

    pub fn method_from_name(&self, klass: Class, name: &str, args_count: i32) -> Option<Method> {
        let c_name = CString::new(name).ok()?;
        let method =
            unsafe { (self.class_get_method_from_name)(klass, c_name.as_ptr(), args_count) };
        if method.is_null() { None } else { Some(method) }
    }

    /// Reads `MethodInfo::methodPointer` (offset 0x0 in IL2CPP).
    pub fn method_pointer(&self, method: Method) -> Option<*mut c_void> {
        if method.is_null() {
            return None;
        }
        let ptr = unsafe { *(method as *const *mut c_void) };
        if ptr.is_null() { None } else { Some(ptr) }
    }
}

impl Il2CppApi {
    pub fn method_return_type(&self, method: Method) -> Option<Il2CppType> {
        if method.is_null() {
            return None;
        }
        let ty = unsafe { (self.method_get_return_type?)(method) };
        (!ty.is_null()).then_some(ty)
    }

    pub fn type_kind(&self, ty: Il2CppType) -> Option<i32> {
        if ty.is_null() {
            return None;
        }
        Some(unsafe { (self.type_get_type?)(ty) })
    }

    pub fn array_byte_len(&self, array: Object) -> Option<usize> {
        if array.is_null() {
            return None;
        }
        Some(unsafe { (self.array_get_byte_length?)(array) as usize })
    }

    pub fn nested_class(&self, parent: Class, name: &str) -> Option<Class> {
        let next = self.class_get_nested_types?;
        let class_name = self.class_get_name?;
        let mut iter = ptr::null_mut();
        loop {
            let class = unsafe { next(parent, &mut iter) };
            if class.is_null() {
                return None;
            }
            if unsafe { memory::read_cstr(class_name(class)) }.as_deref() == Some(name) {
                return Some(class);
            }
        }
    }
}
