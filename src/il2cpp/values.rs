use super::*;

impl Il2CppApi {
    /// # Safety
    /// Caller must ensure `method`, `obj`, and `args` match the IL2CPP method signature.
    pub unsafe fn invoke(&self, method: Method, obj: Object, args: &mut [*mut c_void]) -> Object {
        unsafe { self.try_invoke(method, obj, args) }.unwrap_or(ptr::null_mut())
    }

    /// Unlike invoke, preserves the distinction between a successful null result
    /// and a managed exception, needed for optional component queries.
    /// # Safety
    /// Caller must ensure the object and arguments match the managed signature.
    pub unsafe fn try_invoke(
        &self,
        method: Method,
        obj: Object,
        args: &mut [*mut c_void],
    ) -> Option<Object> {
        let mut exc: Object = ptr::null_mut();
        let params = if args.is_empty() {
            ptr::null_mut()
        } else {
            args.as_mut_ptr()
        };
        let res = unsafe { (self.runtime_invoke)(method, obj, params, &mut exc) };
        if !exc.is_null() {
            return None;
        }
        Some(res)
    }

    /// # Safety
    /// Caller must ensure `obj` is a boxed value of type `T`.
    pub unsafe fn unbox<T: Copy>(&self, obj: Object) -> Option<T> {
        if obj.is_null() {
            return None;
        }
        let ptr = unsafe { (self.object_unbox)(obj) };
        if ptr.is_null() {
            return None;
        }
        Some(unsafe { *(ptr as *const T) })
    }

    /// Reads an `Il2CppString` (`System.String`) into a Rust `String`.
    /// Reads length and UTF-16 data through the active IL2CPP runtime exports.
    ///
    /// # Safety
    /// Caller must ensure `obj` is a valid `Il2CppString` pointer or null.
    pub unsafe fn read_string(&self, obj: Object) -> Option<String> {
        if obj.is_null() {
            return None;
        }
        let len = unsafe { (self.string_length?)(obj) };
        if len <= 0 || len > 128 {
            return None;
        }
        let chars_ptr = unsafe { (self.string_chars?)(obj) };
        if chars_ptr.is_null() {
            return None;
        }
        let slice = unsafe { std::slice::from_raw_parts(chars_ptr, len as usize) };
        Some(String::from_utf16_lossy(slice))
    }
}
