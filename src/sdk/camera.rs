use std::ffi::c_void;
use std::ptr;

use crate::il2cpp::{Il2CppApi, Image, Method, Object};
use crate::unity::Vec3;

pub struct CameraSdk {
    get_main: Method,
    pub pre_cull_ptr: Option<*mut c_void>,
    get_mask: Option<Method>,
    set_mask: Option<Method>,
    get_all_cameras: Option<Method>,
    get_orthographic: Option<Method>,
    get_fov: Option<Method>,
    pub set_fov_ptr: *mut c_void,
    world_to_screen: Method,
}

unsafe impl Send for CameraSdk {}
unsafe impl Sync for CameraSdk {}

impl CameraSdk {
    pub fn resolve(api: &Il2CppApi, core_image: Image) -> Option<Self> {
        let camera_cls = api.class_from_name(core_image, "UnityEngine", "Camera")?;
        let get_main = api.method_with_signature_and_kind(
            camera_cls,
            "get_main",
            &[],
            "UnityEngine.Camera",
            true,
        )?;
        let get_all_cameras = api.method_from_name(camera_cls, "get_allCameras", 0);
        let get_orthographic = api.method_with_signature_and_kind(
            camera_cls,
            "get_orthographic",
            &[],
            "System.Boolean",
            false,
        );
        let get_fov = api.method_with_signature_and_kind(
            camera_cls,
            "get_fieldOfView",
            &[],
            "System.Single",
            false,
        );
        let set_fov = api.method_with_signature_and_kind(
            camera_cls,
            "set_fieldOfView",
            &["System.Single"],
            "System.Void",
            false,
        )?;
        let set_fov_ptr = api.method_pointer(set_fov)?;
        let world_to_screen = api.method_with_signature_and_kind(
            camera_cls,
            "WorldToScreenPoint",
            &["UnityEngine.Vector3"],
            "UnityEngine.Vector3",
            false,
        )?;

        Some(Self {
            get_main,
            pre_cull_ptr: api
                .method_from_name(camera_cls, "FireOnPreCull", 1)
                .and_then(|m| api.method_pointer(m)),
            get_mask: api.method_with_signature_and_kind(
                camera_cls,
                "get_cullingMask",
                &[],
                "System.Int32",
                false,
            ),
            set_mask: api.method_with_signature_and_kind(
                camera_cls,
                "set_cullingMask",
                &["System.Int32"],
                "System.Void",
                false,
            ),
            get_all_cameras,
            get_orthographic,
            get_fov,
            set_fov_ptr,
            world_to_screen,
        })
    }

    pub fn field_of_view(&self, api: &Il2CppApi, camera: Object) -> f32 {
        let Some(method) = self.get_fov else {
            return 60.0;
        };
        let res = unsafe { api.invoke(method, camera, &mut []) };
        unsafe { api.unbox::<f32>(res) }
            .filter(|v| v.is_finite() && *v > 5.0 && *v < 175.0)
            .unwrap_or(60.0)
    }

    pub fn mask(&self, api: &Il2CppApi, camera: Object) -> Option<i32> {
        let result = unsafe { api.invoke(self.get_mask?, camera, &mut []) };
        unsafe { api.unbox::<i32>(result) }
    }

    pub fn set_mask(&self, api: &Il2CppApi, camera: Object, mut mask: i32) {
        if let Some(method) = self.set_mask {
            unsafe { api.invoke(method, camera, &mut [(&mut mask as *mut i32).cast()]) };
        }
    }

    /// Returns `Camera.main`, falling back to the first perspective camera in `Camera.allCameras`
    /// (needed in modes like Battle Royale where the active camera isn't always tagged MainCamera).
    pub fn main_camera(&self, api: &Il2CppApi) -> Option<Object> {
        let obj = unsafe { api.invoke(self.get_main, ptr::null_mut(), &mut []) };
        if !obj.is_null() {
            return Some(obj);
        }
        let get_all = self.get_all_cameras?;
        let arr = unsafe { api.invoke(get_all, ptr::null_mut(), &mut []) };
        if arr.is_null() {
            return None;
        }
        let len = api.array_len(arr).min(16);
        for i in 0..len {
            let cam = unsafe { api.array_get_obj(arr, i) };
            if cam.is_null() {
                continue;
            }
            if let Some(get_ortho) = self.get_orthographic {
                let res = unsafe { api.invoke(get_ortho, cam, &mut []) };
                if unsafe { api.unbox::<bool>(res) }.unwrap_or(true) {
                    continue;
                }
            }
            return Some(cam);
        }
        None
    }

    pub fn world_to_screen(
        &self,
        api: &Il2CppApi,
        camera: Object,
        mut world: Vec3,
        screen_h: f32,
    ) -> Option<[f32; 2]> {
        let mut args: [*mut c_void; 1] = [(&mut world as *mut Vec3).cast()];
        let res = unsafe { api.invoke(self.world_to_screen, camera, &mut args) };
        let pt = unsafe { api.unbox::<Vec3>(res) }?;
        if !pt.x.is_finite() || !pt.y.is_finite() || !pt.z.is_finite() || pt.z <= 0.01 {
            return None;
        }
        Some([pt.x, screen_h - pt.y])
    }
}
