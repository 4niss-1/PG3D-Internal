use super::WeaponVisualSdk;
use crate::il2cpp::{GcHandle, Il2CppApi, Method, Object};
use std::{collections::BTreeMap, ptr};

/// GC handles for one equipped weapon. Clear on the game thread before replacing
/// the owner; Drop cannot call Unity from an arbitrary DLL teardown thread.
#[derive(Default)]
pub struct VisualResources {
    baked: BTreeMap<usize, GcHandle>,
    properties: BTreeMap<usize, GcHandle>,
}
impl VisualResources {
    pub fn mesh_count(&self) -> usize {
        self.baked.len()
    }
    pub fn clear(&mut self, api: &Il2CppApi, sdk: &WeaponVisualSdk) {
        for (_, handle) in std::mem::take(&mut self.properties) {
            if let Some(block) = api.retained_object(handle) {
                unsafe { api.invoke_checked(sdk.property_dispose, block, &mut []) };
            }
            api.release_object(handle);
        }
        for (_, handle) in std::mem::take(&mut self.baked) {
            if let Some(mesh) = api.retained_object(handle) {
                unsafe { api.invoke_checked(sdk.destroy, ptr::null_mut(), &mut [mesh]) };
            }
            api.release_object(handle);
        }
    }
}

impl WeaponVisualSdk {
    pub(super) fn source_mesh(
        &self,
        api: &Il2CppApi,
        renderer: Object,
        camera: Object,
        effect: Option<(Method, bool)>,
        resources: &mut VisualResources,
    ) -> Option<Object> {
        let is_skinned = self.component(api, renderer, self.skinned_type) == Some(renderer);
        let mesh = if is_skinned || effect.is_some() {
            if let Some((_, is_particle)) = effect {
                if camera.is_null() {
                    return None;
                }
                if is_particle && !self.particle_ready(api, renderer) {
                    return None;
                }
            }
            let id = renderer as usize;
            let handle = if let Some(handle) = resources.baked.get(&id) {
                *handle
            } else {
                if resources.baked.len() >= 64 {
                    return None;
                }
                let mesh = api.new_object(self.mesh_class)?;
                if !unsafe { api.invoke_checked(self.mesh_ctor, mesh, &mut []) } {
                    return None;
                }
                let Some(handle) = api.retain_object(mesh) else {
                    unsafe { api.invoke_checked(self.destroy, ptr::null_mut(), &mut [mesh]) };
                    return None;
                };
                resources.baked.insert(id, handle);
                handle
            };
            let mesh = api.retained_object(handle)?;
            let success = if let Some((bake, is_particle)) = effect {
                if is_particle {
                    // ParticleSystemRenderer takes the Int32 options enum.
                    let mut options: i32 = 0;
                    unsafe {
                        api.invoke_checked(
                            bake,
                            renderer,
                            &mut [mesh, camera, (&mut options as *mut i32).cast()],
                        )
                    }
                } else {
                    // TrailRenderer and LineRenderer take a one-byte Boolean.
                    let mut use_transform = false;
                    unsafe {
                        api.invoke_checked(
                            bake,
                            renderer,
                            &mut [mesh, camera, (&mut use_transform as *mut bool).cast()],
                        )
                    }
                }
            } else {
                unsafe { api.invoke_checked(self.bake_mesh, renderer, &mut [mesh]) }
            };
            if !success {
                return None;
            }
            mesh
        } else {
            let filter = self.component(api, renderer, self.mesh_filter_type)?;
            let mesh = unsafe { api.invoke(self.shared_mesh, filter, &mut []) };
            if mesh.is_null() {
                return None;
            }
            mesh
        };
        Some(mesh)
    }

    fn particle_ready(&self, api: &Il2CppApi, renderer: Object) -> bool {
        let (Some(ps_ty), Some(count_m)) = (self.particle_system_type, self.particle_count) else {
            return false;
        };
        let Some(ps) = self.component(api, renderer, ps_ty) else {
            return false;
        };
        if let Some(mode_m) = self.particle_render_mode {
            let mode = unsafe { api.invoke(mode_m, renderer, &mut []) };
            // ParticleSystemRenderMode::None == 4
            if unsafe { api.unbox::<i32>(mode) } == Some(4) {
                return false;
            }
        }
        let count = unsafe { api.invoke(count_m, ps, &mut []) };
        unsafe { api.unbox::<i32>(count) }.unwrap_or(0) > 0
    }

    pub(super) fn source_properties(
        &self,
        api: &Il2CppApi,
        renderer: Object,
        resources: &mut VisualResources,
    ) -> Option<Object> {
        let id = renderer as usize;
        let handle = if let Some(handle) = resources.properties.get(&id) {
            *handle
        } else {
            if resources.properties.len() >= 128 {
                return None;
            }
            let block = api.new_object(self.property_class)?;
            if !unsafe { api.invoke_checked(self.property_ctor, block, &mut []) } {
                return None;
            }
            let Some(handle) = api.retain_object(block) else {
                unsafe { api.invoke_checked(self.property_dispose, block, &mut []) };
                return None;
            };
            resources.properties.insert(id, handle);
            handle
        };
        let block = api.retained_object(handle)?;
        if !unsafe { api.invoke_checked(self.get_properties, renderer, &mut [block]) } {
            return None;
        }
        Some(block)
    }
}
