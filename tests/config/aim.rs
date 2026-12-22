use super::*;

#[test]
fn rage_auto_wall_and_min_damage_survive_profile_copy() {
    let mut config = AimConfig {
        enabled: true,
        global: AimProfile {
            mode: AimMode::Rage,
            min_damage: 150.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let rage = config.resolve(Some(WeaponCategory::Sniper)).profile;
    assert!(rage.uses_min_damage());
    assert!(rage.allows_wallbang());
    assert!(!rage.effective_vis_check());

    config.global.auto_wall = false;
    let rage = config.resolve(Some(WeaponCategory::Sniper)).profile;
    assert!(rage.uses_min_damage());
    assert!(!rage.allows_wallbang());
    assert!(rage.effective_vis_check());

    let slot = &mut config.weapon_profiles[WeaponCategory::Sniper.index()];
    slot.override_enabled = true;
    slot.profile.mode = AimMode::Rage;
    slot.profile.auto_wall = true;
    assert!(
        config
            .resolve(Some(WeaponCategory::Sniper))
            .profile
            .allows_wallbang()
    );
    config.copy_global_to(WeaponCategory::Sniper);
    assert!(
        !config
            .resolve(Some(WeaponCategory::Sniper))
            .profile
            .allows_wallbang()
    );
}

#[test]
fn legacy_flat_json_loads_with_auto_wall_on_and_roundtrips() {
    let config: AimConfig = serde_json::from_str(
        r#"{"enabled":true,"mode":"Rage","fov":120,"min_damage":150,"hitscan":false}"#,
    )
    .unwrap();
    assert!(config.enabled);
    assert_eq!(config.global.mode, AimMode::Rage);
    assert_eq!(config.global.fov, 120.0);
    assert_eq!(config.global.min_damage, 150.0);
    assert!(config.global.auto_wall);
    assert!(config.global.uses_min_damage());
    assert!(config.global.allows_wallbang());
    assert_eq!(config.global.hitbox_weights, HitboxWeights::default());

    let mut updated = config;
    updated.global.auto_wall = false;
    let json = serde_json::to_string(&updated).unwrap();
    let restored: AimConfig = serde_json::from_str(&json).unwrap();
    assert!(!restored.global.allows_wallbang());
    assert!(restored.global.uses_min_damage());
}

#[test]
fn weapon_profile_uses_global_until_override_enabled() {
    let mut cfg = AimConfig {
        enabled: true,
        global: AimProfile {
            fov: 15.0,
            mode: AimMode::Legit,
            ..Default::default()
        },
        ..Default::default()
    };
    let r = cfg.resolve(Some(WeaponCategory::Sniper));
    assert!(r.active);
    assert_eq!(r.profile.fov, 15.0);
    assert_eq!(r.profile.mode, AimMode::Legit);

    let ov = &mut cfg.weapon_profiles[WeaponCategory::Sniper.index()];
    ov.override_enabled = true;
    ov.profile.mode = AimMode::Rage;
    ov.profile.fov = 90.0;

    let r_sniper = cfg.resolve(Some(WeaponCategory::Sniper));
    assert!(r_sniper.active);
    assert_eq!(r_sniper.profile.mode, AimMode::Rage);
    assert_eq!(r_sniper.profile.fov, 90.0);

    let r_primary = cfg.resolve(Some(WeaponCategory::Primary));
    assert_eq!(r_primary.profile.mode, AimMode::Legit);
    assert_eq!(r_primary.profile.fov, 15.0);
}

#[test]
fn hitbox_weights_default_for_legacy_profiles_and_copy_to_weapon_overrides() {
    let legacy: AimProfile = serde_json::from_str(r#"{"mode":"Rage","fov":90}"#).unwrap();
    assert_eq!(legacy.hitbox_weights, HitboxWeights::default());

    let weights = HitboxWeights {
        head: 0,
        chest: 35,
        stomach: 65,
        legs: 0,
    };
    let mut cfg = AimConfig {
        global: AimProfile {
            hitbox_weights: weights,
            ..Default::default()
        },
        ..Default::default()
    };
    cfg.copy_global_to(WeaponCategory::Sniper);
    cfg.weapon_profiles[WeaponCategory::Sniper.index()].override_enabled = true;
    assert_eq!(
        cfg.resolve(Some(WeaponCategory::Sniper))
            .profile
            .hitbox_weights,
        weights
    );

    let encoded = serde_json::to_string(&cfg).unwrap();
    let restored: AimConfig = serde_json::from_str(&encoded).unwrap();
    assert_eq!(
        restored
            .resolve(Some(WeaponCategory::Sniper))
            .profile
            .hitbox_weights,
        weights
    );
}

#[test]
fn weapon_profile_can_disable_aim_for_slot() {
    let mut cfg = AimConfig {
        enabled: true,
        ..Default::default()
    };
    let ov = &mut cfg.weapon_profiles[WeaponCategory::Melee.index()];
    ov.override_enabled = true;
    ov.disable_aim = true;

    assert!(!cfg.resolve(Some(WeaponCategory::Melee)).active);
    assert!(cfg.resolve(Some(WeaponCategory::Backup)).active);
}
