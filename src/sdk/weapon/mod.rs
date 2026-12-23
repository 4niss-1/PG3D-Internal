use std::ffi::c_void;

use parking_lot::Mutex;

use crate::il2cpp::{Il2CppApi, Image, Method};

pub struct WeaponSdk {
    pub update_ptr: Option<*mut c_void>,
    wallbang: Option<wallbang::WallbangBindings>,
    pub wallbang_ballistic: Option<wallbang_ballistic::WallbangBallisticBindings>,
    pub wallbang_effect: Option<wallbang_effect::WallbangEffectBindings>,
    pub wallbang_obstruction: Option<wallbang_obstruction::WallbangObstructionBindings>,
    pub rocket_wallbang: Option<wallbang_projectile::RocketWallbangBindings>,
    pub rocket_multi_shot: Option<rocket_multi_shot::RocketMultiShotBindings>,
    pub continuous_emission_ptr: Option<*mut c_void>,
    pub emission_ptrs: [Option<*mut c_void>; multi_shot::EMISSION_COUNT],
    category_nabor: Option<usize>,
    bazooka: Option<usize>,
    rocket_num: Option<usize>,

    pub rocket_update_ptr: Option<*mut c_void>,
    pub rocket_fixed_update_ptr: Option<*mut c_void>,
    rocket_settings_off: Option<usize>,
    rocket_weapon_off: Option<usize>,
    rocket_owner_off: Option<usize>,
    rocket_pending_force_off: Option<usize>,
    rocket_rigidbody_off: Option<usize>,
    rocket_settings_get_force: Option<Method>,
    rocket_start_force_off: Option<usize>,
    rocket_use_gravity_off: Option<usize>,

    // Damage & Wall Penetration
    weapon_get_damage: Option<Method>,
    bullet_breakout_off: Option<usize>,
    bullet_super_breakout_off: Option<usize>,
    railgun_off: Option<usize>,
    railgun_stop_at_wall_off: Option<usize>,
    is_hs_increased_off: Option<usize>,
    hs_increased_mult_off: Option<usize>,

    // Spread & Recoil
    first_shot_scatter: Option<usize>,
    first_shot_scatter_zoom: Option<usize>,
    enable_rocket_scatter: Option<usize>,
    move_scatter_coeff: Option<usize>,
    move_scatter_coeff_zoom: Option<usize>,
    tek_koof: Option<usize>,
    up_koof_fire: Option<usize>,
    down_koof_first: Option<usize>,
    down_koof: Option<usize>,
    up_koof_fire_zoom: Option<usize>,
    down_koof_first_zoom: Option<usize>,
    down_koof_zoom: Option<usize>,
    instant_horizontal_move_scatter: Option<usize>,
    instant_vertical_move_scatter: Option<usize>,
    scatter_inversion: Option<usize>,
    instant_horizontal_move_scatter_zoom: Option<usize>,
    instant_vertical_move_scatter_zoom: Option<usize>,
    scatter_inversion_zoom: Option<usize>,
    max_koof_zoom: Option<usize>,
    recoil_coeff_zoom: Option<usize>,
    modifier_baseline: Mutex<Option<modifiers::WeaponModifierBaseline>>,

    // Scope & Utility
    charge_time: Option<usize>,
    is_charging: Option<usize>,
    all_renderers: Option<Method>,
    is_unlimited_ammo: Option<usize>,
    ammo_in_clip: Option<usize>,
    instant_reload: Option<usize>,
    instant_reload_shot_count: Option<usize>,

    // Combat
    first_kill_critical: Option<usize>,
    critical_after_reload: Option<usize>,
    ignore_barrier: Option<usize>,
    ignore_sly_wolf: Option<usize>,
    ignore_reflector: Option<usize>,

    // Defense
    is_double_jump: Option<usize>,
    is_reduced_hs_damage: Option<usize>,
    reduced_hs_damage_mult: Option<usize>,
    fire_immunity: Option<usize>,
    bleeding_immunity: Option<usize>,
    toxic_immunity: Option<usize>,
    is_stun_resist: Option<usize>,
}

unsafe impl Send for WeaponSdk {}
unsafe impl Sync for WeaponSdk {}

mod ballistics;
mod bindings;
mod fire;
mod modifiers;
mod multi_shot;
mod wallbang;
pub mod wallbang_ballistic;
pub mod wallbang_effect;
pub mod wallbang_obstruction;
pub mod wallbang_projectile;
pub use wallbang::WallbangScope;
pub use wallbang_obstruction::FnWallbangObstruction;
mod rendering;
pub mod rocket_multi_shot;

pub use crate::core::damage::WeaponDamageProfile;
pub use multi_shot::EMISSION_COUNT;

impl WeaponSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image) -> Option<Self> {
        let cls = api.class_from_name(game_image, "", "WeaponSounds")?;
        let off = |name: &str| api.field_offset(cls, name);
        let method_sig = |class, name: &str, params: &[&str], ret: &str, is_static: bool| {
            api.method_with_signature_and_kind(class, name, params, ret, is_static)
        };
        let method_ptr_sig = |class, name: &str, params: &[&str], ret: &str, is_static: bool| {
            method_sig(class, name, params, ret, is_static)
                .and_then(|method| api.method_pointer(method))
        };
        let update_ptr = method_ptr_sig(cls, "Update", &[], "System.Void", false);

        let rocket_cls = api.class_from_name(game_image, "", "Rocket");
        let rocket_update_ptr =
            rocket_cls.and_then(|class| method_ptr_sig(class, "Update", &[], "System.Void", false));
        let rocket_fixed_update_ptr = rocket_cls
            .and_then(|class| method_ptr_sig(class, "FixedUpdate", &[], "System.Void", false));
        let rocket_settings_off =
            rocket_cls.and_then(|c| api.field_offset_by_type(c, "RocketSettings"));
        let rocket_owner_off = rocket_cls.and_then(|c| api.field_offset(c, "与不丏且丞丗七丌不"));
        let rocket_pending_force_off =
            rocket_cls.and_then(|c| api.field_offset(c, "下丄专下丐丂东丅下"));
        let rocket_rigidbody_off =
            rocket_cls.and_then(|c| api.field_offset(c, "丈丝专丁丘丝上且七"));

        let settings_cls = api.class_from_name(game_image, "", "RocketSettings");
        let rocket_settings_get_force = settings_cls
            .and_then(|class| method_sig(class, "不丌丝丌专丏三一丐", &[], "System.Single", false));
        let rocket_start_force_off = settings_cls.and_then(|c| api.field_offset(c, "startForce"));
        let rocket_use_gravity_off = settings_cls.and_then(|c| api.field_offset(c, "useGravity"));
        let weapon_get_damage = method_sig(
            cls,
            "专丑丑丞丗丑七丈丐",
            &["System.Single", "System.Single", "System.Boolean"],
            "System.Single",
            false,
        );

        let sdk = Self {
            wallbang: wallbang::WallbangBindings::resolve(api, cls),
            wallbang_ballistic: wallbang_ballistic::WallbangBallisticBindings::resolve(
                api, game_image,
            ),
            wallbang_effect: wallbang_effect::WallbangEffectBindings::resolve(api, game_image),
            wallbang_obstruction: wallbang_obstruction::WallbangObstructionBindings::resolve(
                api, game_image,
            ),
            continuous_emission_ptr: api
                .class_from_name(game_image, "", "Player_move_c")
                .and_then(|class| {
                    method_ptr_sig(class, "丏与丘丑丐专丅与丑", &[], "System.Void", false)
                }),
            rocket_wallbang: wallbang_projectile::RocketWallbangBindings::resolve(api, game_image),
            rocket_multi_shot: rocket_multi_shot::RocketMultiShotBindings::resolve(api, game_image),
            emission_ptrs: multi_shot::resolve_emissions(api, game_image),
            update_ptr,
            category_nabor: off("categoryNabor"),
            bazooka: off("bazooka"),
            rocket_num: off("rocketNum"),
            rocket_update_ptr,
            rocket_fixed_update_ptr,
            rocket_settings_off,
            rocket_weapon_off: rocket_cls
                .and_then(|cls| api.field_offset_by_type(cls, "WeaponSounds")),
            rocket_owner_off,
            rocket_pending_force_off,
            rocket_rigidbody_off,
            rocket_settings_get_force,
            rocket_start_force_off,
            rocket_use_gravity_off,
            weapon_get_damage,
            bullet_breakout_off: off("bulletBreakout"),
            bullet_super_breakout_off: off("bulletSuperBreakout"),
            railgun_off: off("railgun"),
            railgun_stop_at_wall_off: off("railgunStopAtWall"),
            is_hs_increased_off: off("isHeadshotDamageIncreased"),
            hs_increased_mult_off: off("increasedHeadshotDamageMultiplier"),
            first_shot_scatter: off("firstShotScatter"),
            first_shot_scatter_zoom: off("firstShotScatterZoom"),
            enable_rocket_scatter: off("enableRocketScatter"),
            move_scatter_coeff: off("moveScatterCoeff"),
            move_scatter_coeff_zoom: off("moveScatterCoeffZoom"),
            tek_koof: off("tekKoof"),
            up_koof_fire: off("upKoofFire"),
            down_koof_first: off("downKoofFirst"),
            down_koof: off("downKoof"),
            up_koof_fire_zoom: off("upKoofFireZoom"),
            down_koof_first_zoom: off("downKoofFirstZoom"),
            down_koof_zoom: off("downKoofZoom"),
            instant_horizontal_move_scatter: off("instantHorizontalMoveScatterCoeff"),
            instant_vertical_move_scatter: off("instantVerticalMoveScatterCoeff"),
            scatter_inversion: off("scatterInversion"),
            instant_horizontal_move_scatter_zoom: off("instantHorizontalMoveScatterCoeffZoom"),
            instant_vertical_move_scatter_zoom: off("instantVerticalMoveScatterCoeffZoom"),
            scatter_inversion_zoom: off("scatterInversionZoom"),
            max_koof_zoom: off("maxKoofZoom"),
            recoil_coeff_zoom: api.field_offset_with_type_and_kind(
                cls,
                "recoilCoeffZoom",
                "System.Single",
                false,
            ),
            modifier_baseline: Mutex::new(None),
            charge_time: api.field_offset_with_type_and_kind(
                cls,
                "chargeTime",
                "System.Single",
                false,
            ),
            is_charging: api.field_offset_with_type_and_kind(
                cls,
                "isCharging",
                "System.Boolean",
                false,
            ),
            all_renderers: method_sig(
                cls,
                "一丝丏业丛不丛不丙",
                &[],
                "UnityEngine.Renderer[]",
                false,
            ),
            is_unlimited_ammo: off("isUnlimitedAmmo"),
            ammo_in_clip: off("ammoInClip"),
            instant_reload: off("IsInstantReload"),
            instant_reload_shot_count: off("_numShotsForInstantReload"),
            first_kill_critical: off("firstKillCritical"),
            critical_after_reload: off("isCriticalHitAfterReload"),
            ignore_barrier: off("ignoreBarrier"),
            ignore_sly_wolf: off("ignoreSlyWolf"),
            ignore_reflector: off("ignoreReflector"),
            is_double_jump: off("isDoubleJump"),
            is_reduced_hs_damage: off("isReducedHeadshotDamage"),
            reduced_hs_damage_mult: off("reducedHeadshotDamageMultiplier"),
            fire_immunity: off("fireImmunity"),
            bleeding_immunity: off("bleedingImmunity"),
            toxic_immunity: off("toxicImmunity"),
            is_stun_resist: off("isStunResist"),
        };
        sdk.record_bindings();
        Some(sdk)
    }
}
