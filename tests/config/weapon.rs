#[test]
fn removed_quick_actions_are_ignored_on_load_and_not_saved() {
    let cfg: super::weapon::WeaponConfig = serde_json::from_value(serde_json::json!({
        "quick_reload":1.0,"quick_swap":1.0,"no_spread":true
    }))
    .unwrap();
    assert!(cfg.no_spread);
    let saved = serde_json::to_value(cfg).unwrap();
    assert!(saved.get("quick_reload").is_none());
    assert!(saved.get("quick_swap").is_none());
}

#[test]
fn multi_shot_count_defaults_to_single_and_migrates_legacy_setting() {
    let cfg: super::weapon::WeaponConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(cfg.multi_shot_count, 1);
    let cfg: super::weapon::WeaponConfig = serde_json::from_str(r#"{"double_tap":true}"#).unwrap();
    assert_eq!(cfg.multi_shot_count, 2);
    assert_eq!(serde_json::to_value(cfg).unwrap()["multi_shot_count"], 2);
}

#[test]
fn removed_two_shot_kill_is_ignored_on_load_and_not_saved() {
    let profile: super::AimProfile =
        serde_json::from_str(r#"{"two_shot_kill":true,"fov":45.0}"#).unwrap();
    assert_eq!(profile.fov, 45.0);
    assert!(
        serde_json::to_value(profile)
            .unwrap()
            .get("two_shot_kill")
            .is_none()
    );
}

#[test]
fn wallbang_is_opt_in_and_round_trips() {
    let default: super::weapon::WeaponConfig = serde_json::from_str("{}").unwrap();
    assert!(!default.wallbang);
    let enabled: super::weapon::WeaponConfig =
        serde_json::from_str(r#"{"wallbang":true}"#).unwrap();
    assert!(enabled.any_active());
    assert_eq!(serde_json::to_value(enabled).unwrap()["wallbang"], true);
}

#[test]
fn reserve_ammo_uses_only_current_json_key() {
    let cfg: super::weapon::WeaponConfig =
        serde_json::from_str(r#"{"infinite_reserve_ammo":true}"#).unwrap();
    assert!(cfg.infinite_reserve_ammo);
    let saved = serde_json::to_value(cfg).unwrap();
    assert_eq!(saved["infinite_reserve_ammo"], true);
    assert!(saved.get("infinite_ammo").is_none());

    let old: super::weapon::WeaponConfig =
        serde_json::from_str(r#"{"infinite_ammo":true}"#).unwrap();
    assert!(!old.infinite_reserve_ammo);
}

#[test]
fn removed_weapon_options_are_ignored_and_not_saved() {
    let cfg: super::weapon::WeaponConfig = serde_json::from_str(
        r#"{"xray_scopes":true,"better_scope":true,"debuffs":{"poison":true}}"#,
    )
    .unwrap();
    assert!(!cfg.any_active());
    let saved = serde_json::to_value(cfg).unwrap();
    for key in ["xray_scopes", "better_scope", "debuffs"] {
        assert!(saved.get(key).is_none());
    }
}
