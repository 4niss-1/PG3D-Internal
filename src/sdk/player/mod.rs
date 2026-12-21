use std::ffi::c_void;

use crate::il2cpp::{Class, Field, Il2CppApi, Image, Method};

pub struct PlayerSdk {
    pub update_ptr: *mut c_void,
    pub fixed_update_ptr: Option<*mut c_void>,
    pub shoot_rocket_ptr: Option<*mut c_void>,
    pub synch_serialize_ptr: Option<*mut c_void>,
    synch_player_off: Option<usize>,
    synch_transform_off: Option<usize>,
    stream_writing_off: Option<usize>,
    bullet_mask_method: Option<Method>,
    pending_rockets_off: Option<usize>,
    is_immortal_method: Option<Method>,
    temp_invuln_off: Option<usize>,

    gui_instance_field: Option<Field>,
    weapon_manager_field: Option<Field>,
    weapon_manager_player_off: Option<usize>,
    fire_button_type: Option<usize>,
    right_fire_button_off: Option<usize>,
    get_component: Option<Method>,
    set_fire_pressed: Option<Method>,
    get_fire_pressed: Option<Method>,
    can_fire_press: Option<Method>,
    animation_parameters: [Option<usize>; 4],
    model_renderer_offsets: [Option<usize>; 4],
    fps_renderer_off: Option<usize>,
    skin_name_off: Option<usize>,
    nick_label_off: Option<usize>,
    head_collider_off: Option<usize>,
    head_transform_off: Option<usize>,
    cam_rot_broadcast_off: Option<usize>,
    weapon_sounds_off: Option<usize>,
    damageable_off: Option<usize>,
    health_bar_off: Option<usize>,
    mech_health_bar_off: Option<usize>,
    is_mech_off: Option<usize>,
    hb_max_health_off: usize,
    hb_max_armor_off: usize,
    hb_cur_health_off: usize,
    hb_cur_armor_off: usize,

    control_off: Option<usize>,
    character_off: Option<usize>,
    camera_off: Option<usize>,
    jump_up_mult_off: Option<usize>,
    fall_mult_off: Option<usize>,
    max_neg_vy_off: Option<usize>,
    max_pos_vy_off: Option<usize>,
    pub skin_late_update_ptr: Option<*mut c_void>,
    pub animation_tps_mode_ptr: Option<*mut c_void>,
    pub animation_fps_mode_ptr: Option<*mut c_void>,
    pub animation_late_ptr: Option<*mut c_void>,
    skin_player_off: Option<usize>,
    player_animation_off: Option<usize>,
    model_head_off: Option<usize>,
    model_root_off: Option<usize>,
    weapon_points_off: [Option<usize>; 2],
    held_rig_off: Option<usize>,
    equipped_weapon: Option<Method>,
    player_animator_off: Option<usize>,
    third_animation_off: Option<usize>,
    third_renderers_off: Option<usize>,
    third_animator_off: Option<usize>,
    rotate_view: Option<Method>,
    pitch_view: Option<Method>,

    skin_is_mine_off: Option<usize>,
    skin_fps_obj_off: Option<usize>,
    skin_arms_off: Option<usize>,
    skin_body_layer_off: Option<usize>,
    skin_head_obj_off: Option<usize>,

    pub hitmarker_2_ptr: Option<*mut c_void>,
    pub hitmarker_3_ptr: Option<*mut c_void>,
    damageable_is_dead: Option<Method>,
    damageable_is_enemy_to: Option<Method>,
    damageable_get_max_health: Option<Method>,
    damageable_absorption_scale: Option<Method>,
}

mod animation;
mod bindings;
mod entity;
mod input;
mod model;
mod network;

// Resolved metadata is immutable. Engine invocations remain on the game thread.
unsafe impl Send for PlayerSdk {}
unsafe impl Sync for PlayerSdk {}

impl PlayerSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image) -> Option<Self> {
        let field = |cls: Option<Class>, name| cls.and_then(|c| api.field_offset(c, name));
        let method =
            |cls: Option<Class>, name, args| cls.and_then(|c| api.method_from_name(c, name, args));
        let method_ptr = |cls: Option<Class>, name, args| {
            method(cls, name, args).and_then(|m| api.method_pointer(m))
        };
        let game_cls = |ns, name| api.class_from_name(game_image, ns, name);

        let player_cls = game_cls("", "Player_move_c")?;
        let update_ptr = api.method_pointer(api.method_from_name(player_cls, "Update", 0)?)?;

        let synch_cls = game_cls("", "PlayerSynchStream");
        let stream_cls = game_cls("", "丛不丞丟丙丗且丗下");
        let hb_cls = game_cls("PGCompany.Gui", "HealthBarByMeshRenderer");
        let skin_cls = game_cls("", "SkinName");
        let gui_cls = game_cls("", "InGameGUI");
        let button_cls = game_cls("", "FireTouchButton");
        let touch_cls = game_cls("", "TouchButton");
        let control_cls = game_cls("", "FirstPersonControlSharp");
        let camera_cls = game_cls("", "FirstPersonCamera");
        let anim_cls = game_cls("", "PlayerAnimationWrapper");
        let third_anim_cls = game_cls("", "ThirdPersonAnimationWrapper");
        let dmg_cls = game_cls("", "PlayerDamageable");
        let crosshair_cls = game_cls("", "AimCrosshairController");
        let weapon_mgr_cls = game_cls("", "WeaponManager");
        let game_object_cls = api
            .find_image(api.domain_get(), "UnityEngine.CoreModule")
            .and_then(|img| api.class_from_name(img, "UnityEngine", "GameObject"));

        let sdk = Self {
            update_ptr,
            fixed_update_ptr: method_ptr(Some(player_cls), "FixedUpdate", 0),
            shoot_rocket_ptr: method_ptr(Some(player_cls), "一丕万丈业三丙专丐", 4),
            synch_serialize_ptr: method_ptr(synch_cls, "OnPhotonSerializeView", 2),
            synch_player_off: field(synch_cls, "playerMovec"),
            synch_transform_off: field(synch_cls, "上专七万丂丅丑七丙"),
            stream_writing_off: field(stream_cls, "丙七七丛丏下丟丙丏"),
            bullet_mask_method: api.method_from_name(player_cls, "下丝丁丐丂下丛东万", 0),
            pending_rockets_off: api.field_offset(player_cls, "丞世丒丆上与东丘丞"),
            is_immortal_method: api.method_from_name(player_cls, "业不丏丞丟丑不万丁", 0),
            temp_invuln_off: api.field_offset(player_cls, "丈三丙世丟丄丈专丏"),
            gui_instance_field: gui_cls.and_then(|c| api.field_from_name(c, "丟丑丒且三丁业丞丕")),
            weapon_manager_field: weapon_mgr_cls
                .and_then(|c| api.field_from_name(c, "丂七丂专丆丅丅丝丆")),
            weapon_manager_player_off: field(weapon_mgr_cls, "myPlayerMoveC"),
            fire_button_type: button_cls
                .and_then(|c| api.reflection_type(c))
                .map(|obj| obj as usize),
            right_fire_button_off: field(gui_cls, "rightFireButton"),
            get_component: game_object_cls
                .and_then(|c| api.method_with_signature(c, "GetComponent", &["System.Type"])),
            can_fire_press: method(button_cls, "CanPress", 0),
            get_fire_pressed: method(touch_cls, "get_isPressed", 0),
            set_fire_pressed: method(button_cls, "SetPressed", 1),
            animation_parameters: [
                "丘丝丂专丏上上东丙",
                "丗且世丏丕上丈丟丏",
                "七业丞丟丙丝丝丌丟",
                "丕丅丕世丈丒三上丛",
            ]
            .map(|name| field(anim_cls, name)),
            model_renderer_offsets: [
                "playerBodyRenderer",
                "playerHeadRenderer",
                "playerArmsRenderer",
                "playerLegsRenderer",
            ]
            .map(|name| api.field_offset(player_cls, name)),
            fps_renderer_off: api.field_offset(player_cls, "defaultArmsMeshRenderer"),
            skin_name_off: api.field_offset(player_cls, "mySkinName"),
            nick_label_off: api.field_offset(player_cls, "nickLabel"),
            head_collider_off: api.field_offset(player_cls, "headCollider"),
            head_transform_off: api
                .field_offset(player_cls, "PlayerHeadTransform")
                .or_else(|| api.field_offset(player_cls, "headColliderPivot")),
            cam_rot_broadcast_off: api.field_offset(player_cls, "cameraRotationBroadcast"),
            weapon_sounds_off: api.field_offset_by_type(player_cls, "WeaponSounds"),
            damageable_off: api.field_offset_by_type(player_cls, "PlayerDamageable"),
            health_bar_off: api.field_offset(player_cls, "HealthBarByMeshRendererPlayerBody"),
            mech_health_bar_off: api.field_offset(player_cls, "HealthBarByMeshRendererMechBody"),
            is_mech_off: api.field_offset(player_cls, "三丄丅丁丗三与三丄"),
            hb_max_health_off: field(hb_cls, "下丌一丕三丐业丈丂").unwrap_or(0x50),
            hb_max_armor_off: field(hb_cls, "丛专且丅一不且东丏").unwrap_or(0x54),
            hb_cur_health_off: field(hb_cls, "不丅不丁与丛与丗丕").unwrap_or(0x58),
            hb_cur_armor_off: field(hb_cls, "七与丆丕业世七业与").unwrap_or(0x5C),
            control_off: field(skin_cls, "firstPersonControl"),
            character_off: field(skin_cls, "character"),
            camera_off: field(control_cls, "playerCamera"),
            jump_up_mult_off: field(control_cls, "jumpUpMultiplier"),
            fall_mult_off: field(control_cls, "velocityDownFallMultiplier"),
            max_neg_vy_off: field(control_cls, "maxNegativeVelocityYPerFrame"),
            max_pos_vy_off: field(control_cls, "maxPositiveVelocityYPerFrame"),
            skin_late_update_ptr: method_ptr(skin_cls, "LateUpdate", 0),
            animation_tps_mode_ptr: method_ptr(control_cls, "丄丝丈丆丌丑丟东丂", 0),
            animation_fps_mode_ptr: method_ptr(control_cls, "一且丕丞丟丌上且丁", 0),
            animation_late_ptr: method_ptr(anim_cls, "LateUpdate", 0),
            skin_player_off: field(skin_cls, "playerMoveC"),
            player_animation_off: field(skin_cls, "playerAnimation"),
            model_head_off: field(anim_cls, "headBone"),
            model_root_off: field(anim_cls, "rootBone"),
            weapon_points_off: ["weaponPoint", "weaponPointNotMine"]
                .map(|name| field(anim_cls, name)),
            held_rig_off: field(control_cls, "playerGameObject"),
            equipped_weapon: api.method_from_name(player_cls, "丝丘丞丏丗丞丞丁下", 0),
            player_animator_off: field(anim_cls, "animator"),
            third_animation_off: skin_cls
                .and_then(|c| api.field_offset_by_type(c, "ThirdPersonAnimationWrapper")),
            third_renderers_off: field(third_anim_cls, "playerRenderers"),
            third_animator_off: field(third_anim_cls, "animator"),
            rotate_view: method(control_cls, "丅专不上七且丐丁丞", 4),
            pitch_view: method(camera_cls, "丒世专丏业七丗与丏", 5),
            skin_is_mine_off: field(skin_cls, "isMine"),
            skin_fps_obj_off: field(skin_cls, "FPSplayerObject"),
            skin_arms_off: field(skin_cls, "armsRoot"),
            skin_body_layer_off: field(skin_cls, "bodyLayer"),
            skin_head_obj_off: field(skin_cls, "headObj"),
            hitmarker_2_ptr: method_ptr(crosshair_cls, "丅丄一业三丙丅丛下", 2),
            hitmarker_3_ptr: method_ptr(crosshair_cls, "东丆丆万丄下丂东不", 3),
            damageable_is_dead: method(dmg_cls, "IsDead", 0),
            damageable_is_enemy_to: method(dmg_cls, "IsEnemyTo", 1),
            damageable_get_max_health: method(dmg_cls, "get_maxHealth", 0),
            damageable_absorption_scale: dmg_cls.and_then(|c| {
                api.method_with_signature(
                    c,
                    "下万上丗丘丆丟世专",
                    &["System.Single", "丟下丆三丈三丞丆三", "System.Boolean"],
                )
            }),
        };
        sdk.record_bindings();
        Some(sdk)
    }
}
