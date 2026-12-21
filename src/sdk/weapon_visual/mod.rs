//! Visual-only weapon rendering. No weapon transforms, scripts, or colliders move.
use crate::il2cpp::{Class, Il2CppApi, Image, Method, Object};
use crate::unity::Mat4;

mod draw;
mod resources;
pub use resources::VisualResources;

#[derive(Clone, Copy)]
pub struct DrawContext {
    pub mapping: Mat4,
    pub camera: Object,
    pub probe_anchor: Object,
}

pub struct WeaponVisualSdk {
    mesh_class: Class,
    mesh_ctor: Method,
    mesh_filter_type: usize,
    skinned_type: usize,
    get_component: Method,
    shared_mesh: Method,
    bake_mesh: Method,
    materials: Method,
    submesh_count: Method,
    local_to_world: Method,
    world_to_local: Method,
    draw_mesh: Method,
    destroy: Method,
    property_class: Class,
    property_ctor: Method,
    property_dispose: Method,
    get_properties: Method,
    effect_bakers: Vec<(usize, Method, bool)>,
    particle_system_type: Option<usize>,
    particle_count: Option<Method>,
    particle_render_mode: Option<Method>,
    get_shader: Method,
    get_name: Method,
}
unsafe impl Send for WeaponVisualSdk {}
unsafe impl Sync for WeaponVisualSdk {}

impl WeaponVisualSdk {
    pub fn resolve(api: &Il2CppApi, core: Image) -> Option<Self> {
        let class = |name| api.class_from_name(core, "UnityEngine", name);
        let method = |name, member, n| api.method_from_name(class(name)?, member, n);
        let particle = api.find_image(api.domain_get(), "UnityEngine.ParticleSystemModule");
        let particle_renderer_cls = particle
            .and_then(|img| api.class_from_name(img, "UnityEngine", "ParticleSystemRenderer"));
        let particle_system_cls =
            particle.and_then(|img| api.class_from_name(img, "UnityEngine", "ParticleSystem"));
        let particle_system_type = particle_system_cls
            .and_then(|cls| api.reflection_type(cls))
            .map(|ty| ty as usize);
        let particle_count =
            particle_system_cls.and_then(|cls| api.method_from_name(cls, "get_particleCount", 0));
        let particle_render_mode =
            particle_renderer_cls.and_then(|cls| api.method_from_name(cls, "get_renderMode", 0));
        let effect_classes = [
            (
                particle_renderer_cls,
                true,
                "UnityEngine.ParticleSystemBakeMeshOptions",
            ),
            (class("TrailRenderer"), false, "System.Boolean"),
            (class("LineRenderer"), false, "System.Boolean"),
        ];
        let effect_bakers = effect_classes
            .into_iter()
            .filter_map(|(cls, is_particle, third_parameter)| {
                let cls = cls?;
                Some((
                    api.reflection_type(cls)? as usize,
                    api.method_with_signature(
                        cls,
                        "BakeMesh",
                        &[
                            "UnityEngine.Mesh",
                            "UnityEngine.Camera",
                            third_parameter,
                        ],
                    )?,
                    is_particle,
                ))
            })
            .collect();
        Some(Self {
            property_class: class("MaterialPropertyBlock")?,
            property_ctor: method("MaterialPropertyBlock", ".ctor", 0)?,
            property_dispose: method("MaterialPropertyBlock", "Dispose", 0)?,
            get_properties: method("Renderer", "GetPropertyBlock", 1)?,
            get_shader: method("Material", "get_shader", 0)?,
            get_name: method("Object", "get_name", 0)?,
            effect_bakers,
            particle_system_type,
            particle_count,
            particle_render_mode,
            mesh_class: class("Mesh")?,
            mesh_ctor: method("Mesh", ".ctor", 0)?,
            mesh_filter_type: api.reflection_type(class("MeshFilter")?)? as usize,
            skinned_type: api.reflection_type(class("SkinnedMeshRenderer")?)? as usize,
            get_component: method("Component", "GetComponent", 1)?,
            shared_mesh: method("MeshFilter", "get_sharedMesh", 0)?,
            bake_mesh: method("SkinnedMeshRenderer", "BakeMesh", 1)?,
            materials: method("Renderer", "get_sharedMaterials", 0)?,
            submesh_count: method("Mesh", "get_subMeshCount", 0)?,
            local_to_world: method("Transform", "get_localToWorldMatrix", 0)?,
            world_to_local: method("Transform", "get_worldToLocalMatrix", 0)?,
            draw_mesh: method("Graphics", "DrawMesh", 12)?,
            destroy: method("Object", "Destroy", 1)?,
        })
    }

    pub(crate) fn record_bindings(&self) {
        let particle_baker = self
            .effect_bakers
            .iter()
            .any(|(_, _, is_particle)| *is_particle);
        let trail_line_bakers = self
            .effect_bakers
            .iter()
            .filter(|(_, _, is_particle)| !*is_particle)
            .count();
        crate::core::diagnostics::record_event(|| {
            format!(
                "[sdk.weapon_visual] mesh_core=true skinned_renderer=true mesh_filter=true draw_mesh=true property_block=true effect_bakers={} particle_baker={} trail_line_bakers={} particle_system_type={} particle_count={} particle_render_mode={}",
                self.effect_bakers.len(),
                particle_baker,
                trail_line_bakers,
                self.particle_system_type.is_some(),
                self.particle_count.is_some(),
                self.particle_render_mode.is_some(),
            )
        });
    }

    pub fn socket_mapping(&self, api: &Il2CppApi, fps: Object, world: Object) -> Option<Mat4> {
        Some(
            self.matrix(api, world, false)?
                .multiply(self.matrix(api, fps, true)?),
        )
    }
    fn matrix(&self, api: &Il2CppApi, transform: Object, inverse: bool) -> Option<Mat4> {
        let method = if inverse {
            self.world_to_local
        } else {
            self.local_to_world
        };
        let result = unsafe { api.invoke(method, transform, &mut []) };
        unsafe { api.unbox::<Mat4>(result) }
    }
    fn component(&self, api: &Il2CppApi, renderer: Object, ty: usize) -> Option<Object> {
        let result = unsafe { api.invoke(self.get_component, renderer, &mut [ty as Object]) };
        if result.is_null() { None } else { Some(result) }
    }
}
