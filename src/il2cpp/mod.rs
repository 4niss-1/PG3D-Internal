mod metadata;
mod signatures;
mod values;

use std::ffi::{CString, c_void};
use std::mem::transmute;
use std::ptr;

use crate::memory;

pub type Domain = *mut c_void;
pub type Assembly = *mut c_void;
pub type Image = *mut c_void;
pub type Class = *mut c_void;
pub type Field = *mut c_void;
pub type Method = *mut c_void;
pub type Object = *mut c_void;
pub type Il2CppType = *const c_void;
/// Opaque Unity 6 IL2CPP GC-handle token (native `Il2CppGCHandle` is `void*`).
///
/// Handles are stored in the shared visual-resource cache, whose access is
/// serialized by the existing game-state mutex. The token itself is not a
/// Rust-owned allocation or a dereferenceable object pointer; all operations
/// go through IL2CPP on the Unity thread.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GcHandle(*mut c_void);

// SAFETY: moving the opaque token does not access the managed object. Its
// lifetime and all runtime operations remain controlled by the IL2CPP API.
unsafe impl Send for GcHandle {}

type FnDomainGet = unsafe extern "C" fn() -> Domain;
type FnThreadAttach = unsafe extern "C" fn(Domain) -> *mut c_void;
type FnDomainGetAssemblies = unsafe extern "C" fn(Domain, *mut usize) -> *const Assembly;
type FnAssemblyGetImage = unsafe extern "C" fn(Assembly) -> Image;
type FnImageGetName = unsafe extern "C" fn(Image) -> *const i8;
type FnClassFromName = unsafe extern "C" fn(Image, *const i8, *const i8) -> Class;
type FnClassGetFieldFromName = unsafe extern "C" fn(Class, *const i8) -> Field;
type FnClassGetFields = unsafe extern "C" fn(Class, *mut *mut c_void) -> Field;
type FnFieldGetOffset = unsafe extern "C" fn(Field) -> usize;
type FnFieldGetFlags = unsafe extern "C" fn(Field) -> u32;
type FnFieldGetParent = unsafe extern "C" fn(Field) -> Class;
type FnFieldGetType = unsafe extern "C" fn(Field) -> Il2CppType;
type FnTypeGetName = unsafe extern "C" fn(Il2CppType) -> *const i8;
type FnClassGetMethodFromName = unsafe extern "C" fn(Class, *const i8, i32) -> Method;
type FnRuntimeInvoke =
    unsafe extern "C" fn(Method, Object, *mut *mut c_void, *mut Object) -> Object;
type FnObjectUnbox = unsafe extern "C" fn(Object) -> *mut c_void;
type FnArrayLength = unsafe extern "C" fn(Object) -> u32;
type FnFieldStaticGetValue = unsafe extern "C" fn(Field, *mut Object);
type FnObjectNew = unsafe extern "C" fn(Class) -> Object;
type FnClassGetType = unsafe extern "C" fn(Class) -> Il2CppType;
type FnTypeGetObject = unsafe extern "C" fn(Il2CppType) -> Object;
type FnClassValueSize = unsafe extern "C" fn(Class, *mut u32) -> i32;
type FnFree = unsafe extern "C" fn(*mut c_void);
type FnStringNew = unsafe extern "C" fn(*const i8) -> Object;
type FnObjectGetClass = unsafe extern "C" fn(Object) -> Class;
type FnObjectGetVirtualMethod = unsafe extern "C" fn(Object, Method) -> Method;
type FnClassGetParent = unsafe extern "C" fn(Class) -> Class;
type FnClassGetMethods = unsafe extern "C" fn(Class, *mut *mut c_void) -> Method;
type FnMethodGetName = unsafe extern "C" fn(Method) -> *const i8;
type FnMethodGetParamCount = unsafe extern "C" fn(Method) -> u32;
type FnMethodGetParam = unsafe extern "C" fn(Method, u32) -> Il2CppType;
type FnMethodGetFlags = unsafe extern "C" fn(Method, *mut u32) -> u32;
type FnMethodGetReturnType = unsafe extern "C" fn(Method) -> Il2CppType;
type FnMethodIsGeneric = unsafe extern "C" fn(Method) -> bool;
type FnMethodIsInflated = unsafe extern "C" fn(Method) -> bool;
type FnTypeGetType = unsafe extern "C" fn(Il2CppType) -> i32;
type FnClassGetNestedTypes = unsafe extern "C" fn(Class, *mut *mut c_void) -> Class;
type FnClassGetName = unsafe extern "C" fn(Class) -> *const i8;
type FnStringLength = unsafe extern "C" fn(Object) -> i32;
type FnStringChars = unsafe extern "C" fn(Object) -> *const u16;
type FnArrayGetByteLength = unsafe extern "C" fn(Object) -> u32;

pub struct Il2CppApi {
    domain_get: FnDomainGet,
    thread_attach: FnThreadAttach,
    domain_get_assemblies: FnDomainGetAssemblies,
    assembly_get_image: FnAssemblyGetImage,
    image_get_name: FnImageGetName,
    class_from_name: FnClassFromName,
    class_get_field_from_name: FnClassGetFieldFromName,
    class_get_fields: FnClassGetFields,
    field_get_offset: FnFieldGetOffset,
    field_get_flags: Option<FnFieldGetFlags>,
    field_get_parent: Option<FnFieldGetParent>,
    field_get_type: FnFieldGetType,
    type_get_name: FnTypeGetName,
    class_get_method_from_name: FnClassGetMethodFromName,
    runtime_invoke: FnRuntimeInvoke,
    object_unbox: FnObjectUnbox,
    array_length: FnArrayLength,
    object_get_class: Option<FnObjectGetClass>,
    object_get_virtual_method: Option<FnObjectGetVirtualMethod>,
    class_get_parent: Option<FnClassGetParent>,
    class_get_methods: Option<FnClassGetMethods>,
    method_get_name: Option<FnMethodGetName>,
    method_get_param_count: Option<FnMethodGetParamCount>,
    method_get_param: Option<FnMethodGetParam>,
    method_get_flags: Option<FnMethodGetFlags>,
    method_get_return_type: Option<FnMethodGetReturnType>,
    method_is_generic: Option<FnMethodIsGeneric>,
    method_is_inflated: Option<FnMethodIsInflated>,
    // Optional runtime metadata capability retained for type inspection.
    #[allow(dead_code)]
    type_get_type: Option<FnTypeGetType>,
    class_get_nested_types: Option<FnClassGetNestedTypes>,
    class_get_name: Option<FnClassGetName>,
    string_length: Option<FnStringLength>,
    string_chars: Option<FnStringChars>,
    array_get_byte_length: Option<FnArrayGetByteLength>,
    gc_new: unsafe extern "C" fn(Object, bool) -> GcHandle,
    gc_target: unsafe extern "C" fn(GcHandle) -> Object,
    gc_free: unsafe extern "C" fn(GcHandle),
    field_static_get_value: Option<FnFieldStaticGetValue>,
    object_new: Option<FnObjectNew>,
    class_get_type: Option<FnClassGetType>,
    type_get_object: Option<FnTypeGetObject>,
    class_value_size: Option<FnClassValueSize>,
    free: Option<FnFree>,
    string_new: Option<FnStringNew>,
}

impl Il2CppApi {
    pub fn load() -> Option<Self> {
        let module = memory::get_module_handle("GameAssembly.dll")?;

        macro_rules! sym {
            ($name:literal, $ty:ty) => {{
                let ptr = memory::get_proc_address(module, $name)?;
                unsafe { transmute::<*const c_void, $ty>(ptr) }
            }};
        }

        macro_rules! opt_sym {
            ($name:literal, $ty:ty) => {{
                memory::get_proc_address(module, $name)
                    .map(|ptr| unsafe { transmute::<*const c_void, $ty>(ptr) })
            }};
        }

        Some(Self {
            domain_get: sym!("il2cpp_domain_get", FnDomainGet),
            thread_attach: sym!("il2cpp_thread_attach", FnThreadAttach),
            domain_get_assemblies: sym!("il2cpp_domain_get_assemblies", FnDomainGetAssemblies),
            assembly_get_image: sym!("il2cpp_assembly_get_image", FnAssemblyGetImage),
            image_get_name: sym!("il2cpp_image_get_name", FnImageGetName),
            class_from_name: sym!("il2cpp_class_from_name", FnClassFromName),
            class_get_field_from_name: sym!(
                "il2cpp_class_get_field_from_name",
                FnClassGetFieldFromName
            ),
            class_get_fields: sym!("il2cpp_class_get_fields", FnClassGetFields),
            field_get_offset: sym!("il2cpp_field_get_offset", FnFieldGetOffset),
            field_get_flags: opt_sym!("il2cpp_field_get_flags", FnFieldGetFlags),
            field_get_parent: opt_sym!("il2cpp_field_get_parent", FnFieldGetParent),
            field_get_type: sym!("il2cpp_field_get_type", FnFieldGetType),
            type_get_name: sym!("il2cpp_type_get_name", FnTypeGetName),
            class_get_method_from_name: sym!(
                "il2cpp_class_get_method_from_name",
                FnClassGetMethodFromName
            ),
            runtime_invoke: sym!("il2cpp_runtime_invoke", FnRuntimeInvoke),
            object_unbox: sym!("il2cpp_object_unbox", FnObjectUnbox),
            array_length: sym!("il2cpp_array_length", FnArrayLength),
            object_get_class: opt_sym!("il2cpp_object_get_class", FnObjectGetClass),
            object_get_virtual_method: opt_sym!(
                "il2cpp_object_get_virtual_method",
                FnObjectGetVirtualMethod
            ),
            class_get_parent: opt_sym!("il2cpp_class_get_parent", FnClassGetParent),
            class_get_methods: opt_sym!("il2cpp_class_get_methods", FnClassGetMethods),
            method_get_name: opt_sym!("il2cpp_method_get_name", FnMethodGetName),
            method_get_param_count: opt_sym!(
                "il2cpp_method_get_param_count",
                FnMethodGetParamCount
            ),
            method_get_param: opt_sym!("il2cpp_method_get_param", FnMethodGetParam),
            method_get_flags: opt_sym!("il2cpp_method_get_flags", FnMethodGetFlags),
            method_get_return_type: opt_sym!(
                "il2cpp_method_get_return_type",
                FnMethodGetReturnType
            ),
            method_is_generic: opt_sym!("il2cpp_method_is_generic", FnMethodIsGeneric),
            method_is_inflated: opt_sym!("il2cpp_method_is_inflated", FnMethodIsInflated),
            type_get_type: opt_sym!("il2cpp_type_get_type", FnTypeGetType),
            class_get_nested_types: opt_sym!(
                "il2cpp_class_get_nested_types",
                FnClassGetNestedTypes
            ),
            class_get_name: opt_sym!("il2cpp_class_get_name", FnClassGetName),
            string_length: opt_sym!("il2cpp_string_length", FnStringLength),
            string_chars: opt_sym!("il2cpp_string_chars", FnStringChars),
            array_get_byte_length: opt_sym!("il2cpp_array_get_byte_length", FnArrayGetByteLength),
            gc_new: sym!(
                "il2cpp_gchandle_new",
                unsafe extern "C" fn(Object, bool) -> GcHandle
            ),
            gc_target: sym!(
                "il2cpp_gchandle_get_target",
                unsafe extern "C" fn(GcHandle) -> Object
            ),
            gc_free: sym!("il2cpp_gchandle_free", unsafe extern "C" fn(GcHandle)),
            field_static_get_value: opt_sym!(
                "il2cpp_field_static_get_value",
                FnFieldStaticGetValue
            ),
            object_new: opt_sym!("il2cpp_object_new", FnObjectNew),
            class_get_type: opt_sym!("il2cpp_class_get_type", FnClassGetType),
            type_get_object: opt_sym!("il2cpp_type_get_object", FnTypeGetObject),
            class_value_size: opt_sym!("il2cpp_class_value_size", FnClassValueSize),
            free: opt_sym!("il2cpp_free", FnFree),
            string_new: opt_sym!("il2cpp_string_new", FnStringNew),
        })
    }

    /// Allocate a managed System.String using the runtime's UTF-8 string constructor.
    pub fn new_string(&self, value: &str) -> Option<Object> {
        let value = CString::new(value).ok()?;
        let create = self.string_new?;
        let object = unsafe { create(value.as_ptr()) };
        (!object.is_null()).then_some(object)
    }

    pub fn field_from_name(&self, class: Class, name: &str) -> Option<Field> {
        let name = CString::new(name).ok()?;
        let field = unsafe { (self.class_get_field_from_name)(class, name.as_ptr()) };
        if field.is_null() { None } else { Some(field) }
    }

    /// Reads a cached static reference field without per-call symbol lookup or string allocation.
    pub fn static_field_object(&self, field: Field) -> Option<Object> {
        if field.is_null() {
            return None;
        }
        let read = self.field_static_get_value?;
        let mut object = ptr::null_mut();
        unsafe { read(field, &mut object) };
        if object.is_null() { None } else { Some(object) }
    }

    pub fn static_field_bool(&self, field: Field) -> Option<bool> {
        if field.is_null() {
            return None;
        }
        let read = self.field_static_get_value?;
        let mut value = 0_u8;
        unsafe { read(field, (&mut value as *mut u8).cast()) };
        match value {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }

    pub fn retain_object(&self, object: Object) -> Option<GcHandle> {
        if object.is_null() {
            return None;
        }
        let handle = unsafe { (self.gc_new)(object, false) };
        if handle.0.is_null() {
            None
        } else {
            Some(handle)
        }
    }
    pub fn retained_object(&self, handle: GcHandle) -> Option<Object> {
        let object = unsafe { (self.gc_target)(handle) };
        if object.is_null() { None } else { Some(object) }
    }
    pub fn release_object(&self, handle: GcHandle) {
        unsafe { (self.gc_free)(handle) };
    }

    pub fn new_object(&self, class: Class) -> Option<Object> {
        let allocate = self.object_new?;
        let object = unsafe { allocate(class) };
        if object.is_null() { None } else { Some(object) }
    }

    /// Caller must supply arguments matching the managed method signature.
    pub unsafe fn invoke_checked(
        &self,
        method: Method,
        object: Object,
        args: &mut [*mut c_void],
    ) -> bool {
        let mut exception = ptr::null_mut();
        let params = if args.is_empty() {
            ptr::null_mut()
        } else {
            args.as_mut_ptr()
        };
        unsafe { (self.runtime_invoke)(method, object, params, &mut exception) };
        exception.is_null()
    }

    /// Runtime class of a live managed object. Never pass a stale scene pointer.
    pub fn object_class(&self, object: Object) -> Option<Class> {
        if object.is_null() {
            return None;
        }
        let class = unsafe { (self.object_get_class?)(object) };
        (!class.is_null()).then_some(class)
    }

    pub fn reflection_type(&self, class: Class) -> Option<Object> {
        let get_type = self.class_get_type?;
        let get_object = self.type_get_object?;
        let object = unsafe { get_object(get_type(class)) };
        if object.is_null() { None } else { Some(object) }
    }

    /// Value payload size from the current runtime, excluding the boxed-object header.
    pub fn value_size(&self, class: Class) -> Option<usize> {
        let get = self.class_value_size?;
        let mut alignment = 0_u32;
        let size = unsafe { get(class, &mut alignment) };
        (size > 0 && size <= 4096).then_some(size as usize)
    }

    pub fn array_len(&self, array: Object) -> usize {
        if array.is_null() {
            return 0;
        }
        unsafe { (self.array_length)(array) as usize }
    }

    /// # Safety
    /// Caller must ensure `array` is a valid IL2CPP reference array and `index < array_len(array)`.
    pub unsafe fn array_get_obj(&self, array: Object, index: usize) -> Object {
        debug_assert!(!array.is_null());
        debug_assert!(index < self.array_len(array));
        if let Some(byte_len) = self.array_byte_len(array) {
            let required = index
                .checked_add(1)
                .and_then(|count| count.checked_mul(std::mem::size_of::<Object>()));
            debug_assert!(required.is_some_and(|required| required <= byte_len));
        }
        // x64 IL2CPP array vector offset. Kept explicit as a revision-specific layout dependency.
        let data_ptr = (array as usize + 0x20) as *const Object;
        unsafe { *data_ptr.add(index) }
    }

    pub fn domain_get(&self) -> Domain {
        unsafe { (self.domain_get)() }
    }

    pub fn thread_attach(&self, domain: Domain) -> bool {
        if domain.is_null() {
            return false;
        }
        !unsafe { (self.thread_attach)(domain) }.is_null()
    }

    pub fn find_image(&self, domain: Domain, target_name: &str) -> Option<Image> {
        if domain.is_null() {
            return None;
        }
        let mut count: usize = 0;
        let assemblies = unsafe { (self.domain_get_assemblies)(domain, &mut count) };
        if assemblies.is_null() || count == 0 {
            return None;
        }

        for i in 0..count {
            let asm = unsafe { *assemblies.add(i) };
            if asm.is_null() {
                continue;
            }
            let image = unsafe { (self.assembly_get_image)(asm) };
            if image.is_null() {
                continue;
            }
            let name_ptr = unsafe { (self.image_get_name)(image) };
            if let Some(name) = unsafe { memory::read_cstr(name_ptr) }
                && (name == target_name || name.strip_suffix(".dll") == Some(target_name))
            {
                return Some(image);
            }
        }
        None
    }
}
