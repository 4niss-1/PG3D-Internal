//! Scoped input/movement calculations, verified against GameAssembly SHA-256
//! 3810927108fa5ea4904be67753d527723e32916c2060eaa94896c1f0816d1dd4.
//! Runtime metadata names bind methods; RVAs below are evidence, never addresses to call.
use crate::il2cpp::{Il2CppApi, Image, Method, Object};
use crate::memory;
use std::ffi::c_void;

pub struct ScopeSdk {
    /// BaseCamera::与万丄上丛丏丆东业() -> System.Single; instance, RVA 0x9728D0.
    pub sensitivity_ptr: Option<*mut c_void>,
    /// BaseCamera::丅丈丘丅丞下三丒与() -> System.Single; instance, RVA 0x972200.
    sensitivity_factor: Option<Method>,
    /// BaseCamera::丙一丌七丙不三丄丑 : FirstPersonControlSharp, metadata offset 0x90.
    camera_control: Option<usize>,
    /// FirstPersonControlSharp::_moveC : Player_move_c, metadata offset 0x128.
    control_player: Option<usize>,
}
// Immutable handles; managed calls and field reads only occur on Unity's main thread.
unsafe impl Send for ScopeSdk {}
unsafe impl Sync for ScopeSdk {}
impl ScopeSdk {
    pub fn resolve(api: &Il2CppApi, image: Image) -> Option<Self> {
        let camera = api.class_from_name(image, "", "BaseCamera")?;
        let control = api.class_from_name(image, "", "FirstPersonControlSharp")?;
        Some(Self {
            sensitivity_ptr: api
                .method_with_signature_and_kind(
                    camera,
                    "与万丄上丛丏丆东业",
                    &[],
                    "System.Single",
                    false,
                )
                .and_then(|m| api.method_pointer(m)),
            sensitivity_factor: api.method_with_signature_and_kind(
                camera,
                "丅丈丘丅丞下三丒与",
                &[],
                "System.Single",
                false,
            ),
            camera_control: api.field_offset(camera, "丙一丌七丙不三丄丑"),
            control_player: api.field_offset(control, "_moveC"),
        })
    }
    /// Read the owner from the live control object; no stale cached-player dereference.
    pub fn control_player(&self, control: Object) -> Option<Object> {
        if control.is_null() {
            return None;
        }
        let owner = unsafe { memory::read::<Object>(control as usize + self.control_player?) };
        (!owner.is_null()).then_some(owner)
    }
    pub fn camera_player(&self, camera: Object) -> Option<Object> {
        if camera.is_null() {
            return None;
        }
        let control = unsafe { memory::read::<Object>(camera as usize + self.camera_control?) };
        self.control_player(control)
    }
    /// The game's own factor includes per-weapon overrides, not a hardcoded 0.2.
    pub fn sensitivity_factor(&self, api: &Il2CppApi, camera: Object) -> Option<f32> {
        let factor =
            unsafe { api.unbox::<f32>(api.invoke(self.sensitivity_factor?, camera, &mut [])) }?;
        (factor.is_finite() && factor > 0.0).then_some(factor)
    }
}
