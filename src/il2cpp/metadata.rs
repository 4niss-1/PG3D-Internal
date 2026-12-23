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

    /// Resolve a field only when its declaring type, exact managed type, and
    /// static/instance classification match the expected contract.
    pub fn field_with_type_and_kind(
        &self,
        klass: Class,
        name: &str,
        type_name: &str,
        is_static: bool,
    ) -> Option<Field> {
        if klass.is_null() {
            return None;
        }
        let field = self.field_from_name(klass, name)?;
        if unsafe { (self.field_get_parent?)(field) } != klass {
            return None;
        }
        let flags = unsafe { (self.field_get_flags?)(field) };
        if (flags & 0x0010 != 0) != is_static {
            return None;
        }
        let ty = unsafe { (self.field_get_type)(field) };
        self.type_name_matches(ty, type_name).then_some(field)
    }

    pub fn field_offset_with_type_and_kind(
        &self,
        klass: Class,
        name: &str,
        type_name: &str,
        is_static: bool,
    ) -> Option<usize> {
        let field = self.field_with_type_and_kind(klass, name, type_name, is_static)?;
        Some(unsafe { (self.field_get_offset)(field) })
    }

    /// Finds the byte offset of the first field on `klass` whose IL2CPP type name matches `type_name`.
    /// Useful when field names are obfuscated but the field's type name is not.
    pub fn field_offset_by_type(&self, klass: Class, type_name: &str) -> Option<usize> {
        // il2cpp_type_get_name allocates; require the matching deallocator to avoid leaking.
        let free = self.free?;
        let mut iter: *mut c_void = ptr::null_mut();
        let mut candidate = None;
        loop {
            let field = unsafe { (self.class_get_fields)(klass, &mut iter) };
            if field.is_null() {
                return candidate;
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
                // Do not guess when multiple fields share the same runtime type.
                if candidate.is_some() {
                    return None;
                }
                candidate = Some(unsafe { (self.field_get_offset)(field) });
            }
        }
    }

    pub fn method_from_name(&self, klass: Class, name: &str, args_count: i32) -> Option<Method> {
        let c_name = CString::new(name).ok()?;
        let method =
            unsafe { (self.class_get_method_from_name)(klass, c_name.as_ptr(), args_count) };
        if method.is_null() { None } else { Some(method) }
    }

    /// Reads the native entrypoint slot from the pinned x64 MethodInfo layout.
    ///
    /// This is not a stable exported IL2CPP API. The slot offset is therefore an
    /// explicit ABI dependency and must remain guarded by the repository's exact
    /// GameAssembly/global-metadata revision allowlist.
    pub fn method_pointer(&self, method: Method) -> Option<*mut c_void> {
        if method.is_null() || cfg!(not(target_pointer_width = "64")) {
            return None;
        }
        const METHOD_INFO_METHOD_POINTER_OFFSET_X64: usize = 0;
        let slot = unsafe {
            (method as *const u8)
                .add(METHOD_INFO_METHOD_POINTER_OFFSET_X64)
                .cast::<*mut c_void>()
        };
        let ptr = unsafe { slot.read() };
        (!ptr.is_null()).then_some(ptr)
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

    /// Returns the runtime discriminator for an IL2CPP metadata type.
    #[allow(dead_code)]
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
