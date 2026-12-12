#[test]
fn removed_speed_boost_is_ignored_and_not_saved() {
    let cfg: super::player::PlayerConfig =
        serde_json::from_str(r#"{"speed_boost":true,"speed_mult":5.0}"#).unwrap();
    assert!(!cfg.any_weapon_attr_active());
    let saved = serde_json::to_value(cfg).unwrap();
    assert!(saved.get("speed_boost").is_none());
    assert!(saved.get("speed_mult").is_none());
}

#[test]
fn air_strafe_aliases_are_not_loaded() {
    let cfg: super::player::PlayerConfig =
        serde_json::from_str(r#"{"auto_strafe":true,"air_movement_speed":5.0}"#).unwrap();
    assert!(!cfg.air_strafe);
    assert_eq!(cfg.air_speed, 40.0);
}
