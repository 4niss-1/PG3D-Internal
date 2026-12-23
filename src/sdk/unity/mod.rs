use std::ffi::c_void;

use crate::il2cpp::{Class, Domain, Il2CppApi, Image, Method};

pub struct UnitySdk {
    comp_get_transform: Method,
    comp_get_game_object: Option<Method>,
    game_object_get_layer: Option<Method>,
    game_object_set_active: Option<Method>,
    game_object_get_transform: Option<Method>,
    transform_get_position: Method,
    transform_get_rotation: Option<Method>,
    transform_set_rotation: Option<Method>,
    transform_set_local_pos: Option<Method>,
    transform_set_local_rot: Option<Method>,
    screen_get_height: Method,
    text_mesh_get_text: Option<Method>,
    shot_trace: Option<shot_trace::ShotTraceSdk>,
    pub wallbang_physics: Option<wallbang::WallbangPhysics>,
    collider_get_bounds: Option<Method>,
    character_is_grounded: Option<Method>,
    pub character_move_ptr: Option<*mut c_void>,
    rigidbody_get_mass: Option<Method>,
    rigidbody_get_use_gravity: Option<Method>,
    fixed_delta_time: Option<Method>,
    behaviour_get_enabled: Option<Method>,
    behaviour_set_enabled: Option<Method>,
    animator_culling: Option<Method>,
    animator_sample: Option<Method>,
    animator_parameters: Option<Method>,
    animator_controller: Option<Method>,
    parameter_name: Option<Method>,
    animator_hash: Option<Method>,
    object_name: Option<Method>,
    animator_get_float: Option<Method>,
    animator_get_bool: Option<Method>,
    animator_set_culling: Option<Method>,
    shared_materials: Option<Method>,
    main_texture: Option<Method>,
    renderer_type: Option<usize>,
    get_components: Option<Method>,
    renderer_enabled: Option<Method>,
    renderer_set_enabled: Option<Method>,
    renderer_shadow: Option<Method>,
    renderer_set_shadow: Option<Method>,
    game_object_active: Option<Method>,
    game_object_active_hierarchy: Option<Method>,
    transform_get_local_pos: Option<Method>,
    transform_get_local_rot: Option<Method>,
    transform_get_parent: Option<Method>,
    transform_set_position: Option<Method>,
    delta_time: Option<Method>,
    frame_count: Option<Method>,
    pub raycast_ptr: Option<*mut c_void>,
    pub raycast_all_ptr: Option<*mut c_void>,
    pub raycast_non_alloc_ptr: Option<*mut c_void>,
    pub input_hooks: InputHookTargets,
}

#[derive(Clone, Copy, Default)]
pub struct InputHookTargets {
    pub cursor_get_lock_state: Option<Method>,
    pub cursor_set_lock_state: Option<*mut c_void>,
    pub cursor_get_visible: Option<Method>,
    pub cursor_set_visible: Option<*mut c_void>,
    pub native_input_notify_update: Option<*mut c_void>,
    pub legacy_get_mouse_button: Option<*mut c_void>,
    pub legacy_get_mouse_button_down: Option<*mut c_void>,
    pub legacy_get_mouse_button_up: Option<*mut c_void>,
    pub legacy_get_key: Option<*mut c_void>,
    pub legacy_get_key_up: Option<*mut c_void>,
    pub legacy_get_key_int: Option<*mut c_void>,
    pub legacy_get_key_down_int: Option<*mut c_void>,
    pub legacy_get_key_up_int: Option<*mut c_void>,
    pub legacy_get_mouse_scroll_delta: Option<*mut c_void>,
    pub legacy_get_axis: Option<*mut c_void>,
    pub legacy_get_axis_raw: Option<*mut c_void>,
    pub legacy_get_button: Option<*mut c_void>,
    pub legacy_get_button_down: Option<*mut c_void>,
    pub legacy_get_key_down_string: Option<*mut c_void>,
}

mod animation;
mod physics;
mod rendering;
mod scene;
mod shot_trace;
pub mod wallbang;

pub use shot_trace::{ShotQuery, TraceOptions};

// Resolved metadata is immutable. Engine invocations remain on the game thread.
unsafe impl Send for UnitySdk {}
unsafe impl Sync for UnitySdk {}

impl UnitySdk {
    pub fn resolve(api: &Il2CppApi, domain: Domain, core_image: Image) -> Option<Self> {
        let method =
            |cls: Option<Class>, name, args| cls.and_then(|c| api.method_from_name(c, name, args));
        let method_sig =
            |cls: Option<Class>, name: &str, params: &[&str], ret: &str, is_static: bool| {
                cls.and_then(|class| {
                    api.method_with_signature_and_kind(class, name, params, ret, is_static)
                })
            };
        let method_ptr = |cls: Option<Class>, name, args| {
            method(cls, name, args).and_then(|m| api.method_pointer(m))
        };
        let method_ptr_sig =
            |cls: Option<Class>, name: &str, params: &[&str], ret: &str, is_static: bool| {
                method_sig(cls, name, params, ret, is_static).and_then(|m| api.method_pointer(m))
            };
        let class =
            |img: Option<Image>, ns, name| img.and_then(|i| api.class_from_name(i, ns, name));

        let component_cls = api.class_from_name(core_image, "UnityEngine", "Component")?;
        let transform_cls = api.class_from_name(core_image, "UnityEngine", "Transform")?;
        let screen_cls = api.class_from_name(core_image, "UnityEngine", "Screen")?;
        let game_object_cls = api.class_from_name(core_image, "UnityEngine", "GameObject");
        let renderer_cls = api.class_from_name(core_image, "UnityEngine", "Renderer");
        let material_cls = api.class_from_name(core_image, "UnityEngine", "Material");
        let behaviour_cls = api.class_from_name(core_image, "UnityEngine", "Behaviour");
        let time_cls = api.class_from_name(core_image, "UnityEngine", "Time");

        let text_img = api.find_image(domain, "UnityEngine.TextRenderingModule");
        let anim_img = api.find_image(domain, "UnityEngine.AnimationModule");
        let physics_img = api.find_image(domain, "UnityEngine.PhysicsModule");

        let animator_cls = class(anim_img, "UnityEngine", "Animator");
        let physics_cls = class(physics_img, "UnityEngine", "Physics");
        let physics_scene_cls = class(physics_img, "UnityEngine", "PhysicsScene");
        let character_cls = class(physics_img, "UnityEngine", "CharacterController");
        let collider_cls = class(physics_img, "UnityEngine", "Collider");
        let rigidbody_cls = class(physics_img, "UnityEngine", "Rigidbody");

        Some(Self {
            comp_get_transform: method_sig(
                Some(component_cls),
                "get_transform",
                &[],
                "UnityEngine.Transform",
                false,
            )?,
            comp_get_game_object: method_sig(
                Some(component_cls),
                "get_gameObject",
                &[],
                "UnityEngine.GameObject",
                false,
            ),
            game_object_get_layer: method(game_object_cls, "get_layer", 0),
            game_object_set_active: method_sig(
                game_object_cls,
                "SetActive",
                &["System.Boolean"],
                "System.Void",
                false,
            ),
            game_object_get_transform: method_sig(
                game_object_cls,
                "get_transform",
                &[],
                "UnityEngine.Transform",
                false,
            ),
            game_object_active: method_sig(
                game_object_cls,
                "get_activeSelf",
                &[],
                "System.Boolean",
                false,
            ),
            game_object_active_hierarchy: method_sig(
                game_object_cls,
                "get_activeInHierarchy",
                &[],
                "System.Boolean",
                false,
            ),
            get_components: method(game_object_cls, "GetComponentsInternal", 6),
            transform_get_position: method_sig(
                Some(transform_cls),
                "get_position",
                &[],
                "UnityEngine.Vector3",
                false,
            )?,
            transform_set_position: method_sig(
                Some(transform_cls),
                "set_position",
                &["UnityEngine.Vector3"],
                "System.Void",
                false,
            ),
            transform_get_rotation: method_sig(
                Some(transform_cls),
                "get_rotation",
                &[],
                "UnityEngine.Quaternion",
                false,
            ),
            transform_set_rotation: method_sig(
                Some(transform_cls),
                "set_rotation",
                &["UnityEngine.Quaternion"],
                "System.Void",
                false,
            ),
            transform_get_local_pos: api.method_from_name(transform_cls, "get_localPosition", 0),
            transform_set_local_pos: api.method_from_name(transform_cls, "set_localPosition", 1),
            transform_get_local_rot: api.method_from_name(transform_cls, "get_localRotation", 0),
            transform_set_local_rot: api.method_from_name(transform_cls, "set_localRotation", 1),
            transform_get_parent: api.method_from_name(transform_cls, "get_parent", 0),
            screen_get_height: method_sig(
                Some(screen_cls),
                "get_height",
                &[],
                "System.Int32",
                true,
            )?,
            text_mesh_get_text: method(class(text_img, "UnityEngine", "TextMesh"), "get_text", 0),
            shot_trace: physics_img
                .and_then(|img| shot_trace::ShotTraceSdk::resolve(api, img, core_image)),
            wallbang_physics: physics_img
                .and_then(|img| wallbang::WallbangPhysics::resolve(api, img, core_image)),
            collider_get_bounds: method_sig(
                collider_cls,
                "get_bounds",
                &[],
                "UnityEngine.Bounds",
                false,
            ),
            character_is_grounded: method_sig(
                character_cls,
                "get_isGrounded",
                &[],
                "System.Boolean",
                false,
            ),
            character_move_ptr: method_ptr_sig(
                character_cls,
                "Move",
                &["UnityEngine.Vector3"],
                "System.Void",
                false,
            ),
            rigidbody_get_mass: method_sig(rigidbody_cls, "get_mass", &[], "System.Single", false),
            rigidbody_get_use_gravity: method_sig(
                rigidbody_cls,
                "get_useGravity",
                &[],
                "System.Boolean",
                false,
            ),
            delta_time: method_sig(time_cls, "get_deltaTime", &[], "System.Single", true),
            fixed_delta_time: method_sig(
                time_cls,
                "get_fixedDeltaTime",
                &[],
                "System.Single",
                true,
            ),
            frame_count: method_sig(time_cls, "get_frameCount", &[], "System.Int32", true),
            behaviour_get_enabled: method(behaviour_cls, "get_enabled", 0),
            behaviour_set_enabled: method(behaviour_cls, "set_enabled", 1),
            animator_culling: method(animator_cls, "get_cullingMode", 0),
            animator_parameters: method(animator_cls, "get_parameters", 0),
            animator_controller: method(animator_cls, "get_runtimeAnimatorController", 0),
            parameter_name: method(
                class(anim_img, "UnityEngine", "AnimatorControllerParameter"),
                "get_name",
                0,
            ),
            animator_hash: method(animator_cls, "StringToHash", 1),
            object_name: method(
                api.class_from_name(core_image, "UnityEngine", "Object"),
                "get_name",
                0,
            ),
            animator_sample: animator_cls.and_then(|class| {
                api.method_with_signature(class, "GetCurrentAnimatorStateInfo", &["System.Int32"])
            }),
            animator_get_float: animator_cls.and_then(|class| {
                api.method_with_signature(class, "GetFloatID", &["System.Int32"])
            }),
            animator_get_bool: animator_cls
                .and_then(|class| api.method_with_signature(class, "GetBoolID", &["System.Int32"])),
            animator_set_culling: method(animator_cls, "set_cullingMode", 1),
            shared_materials: method(renderer_cls, "get_sharedMaterials", 0),
            main_texture: method(material_cls, "get_mainTexture", 0),
            renderer_type: renderer_cls
                .and_then(|cls| api.reflection_type(cls))
                .map(|obj| obj as usize),
            renderer_enabled: method(renderer_cls, "get_enabled", 0),
            renderer_set_enabled: method(renderer_cls, "set_enabled", 1),
            renderer_shadow: method(renderer_cls, "get_shadowCastingMode", 0),
            renderer_set_shadow: method(renderer_cls, "set_shadowCastingMode", 1),
            raycast_ptr: method_ptr(physics_scene_cls, "Internal_Raycast_Injected", 6),
            raycast_all_ptr: method_ptr(physics_cls, "Internal_RaycastAll_Injected", 6),
            raycast_non_alloc_ptr: method_ptr(
                physics_scene_cls,
                "Internal_RaycastNonAlloc_Injected",
                6,
            ),
            input_hooks: resolve_input_hook_targets(api, domain, core_image),
        })
    }
}

fn resolve_input_hook_targets(
    api: &Il2CppApi,
    domain: Domain,
    core_image: Image,
) -> InputHookTargets {
    let ptr = |cls: Option<Class>, name, args| {
        cls.and_then(|c| api.method_from_name(c, name, args))
            .and_then(|m| api.method_pointer(m))
    };

    let cursor_cls = api.class_from_name(core_image, "UnityEngine", "Cursor");
    let native_input_cls = api
        .find_image(domain, "UnityEngine.InputModule")
        .and_then(|img| api.class_from_name(img, "UnityEngineInternal.Input", "NativeInputSystem"));
    let legacy_img = api.find_image(domain, "UnityEngine.InputLegacyModule");
    let input_cls = legacy_img.and_then(|img| api.class_from_name(img, "UnityEngine", "Input"));
    let unsafe_input_cls = legacy_img
        .and_then(|img| api.class_from_name(img, "UnityEngine.Internal", "InputUnsafeUtility"));

    InputHookTargets {
        cursor_get_lock_state: cursor_cls.and_then(|c| api.method_from_name(c, "get_lockState", 0)),
        cursor_set_lock_state: ptr(cursor_cls, "set_lockState", 1),
        cursor_get_visible: cursor_cls.and_then(|c| api.method_from_name(c, "get_visible", 0)),
        cursor_set_visible: ptr(cursor_cls, "set_visible", 1),
        native_input_notify_update: ptr(native_input_cls, "NotifyUpdate", 2),
        legacy_get_mouse_button: ptr(input_cls, "GetMouseButton", 1),
        legacy_get_mouse_button_down: ptr(input_cls, "GetMouseButtonDown", 1),
        legacy_get_mouse_button_up: ptr(input_cls, "GetMouseButtonUp", 1),
        legacy_get_key: ptr(input_cls, "GetKey", 1),
        legacy_get_key_up: ptr(input_cls, "GetKeyUp", 1),
        legacy_get_key_int: ptr(input_cls, "GetKeyInt", 1),
        legacy_get_key_down_int: ptr(input_cls, "GetKeyDownInt", 1),
        legacy_get_key_up_int: ptr(input_cls, "GetKeyUpInt", 1),
        legacy_get_mouse_scroll_delta: ptr(input_cls, "get_mouseScrollDelta_Injected", 1),
        legacy_get_axis: ptr(unsafe_input_cls, "GetAxis", 1),
        legacy_get_axis_raw: ptr(unsafe_input_cls, "GetAxisRaw", 1),
        legacy_get_button: ptr(unsafe_input_cls, "GetButton", 1),
        legacy_get_button_down: ptr(unsafe_input_cls, "GetButtonDown", 1),
        legacy_get_key_down_string: ptr(unsafe_input_cls, "GetKeyDownString", 1),
    }
}
