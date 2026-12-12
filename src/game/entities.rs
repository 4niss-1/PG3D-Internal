use std::time::Instant;

use crate::config::WeaponCategory;
use crate::sdk::weapon::WeaponDamageProfile;
use crate::unity::Vec3;

#[derive(Debug, Clone, Copy)]
pub struct HitboxPoint {
    pub screen: Option<[f32; 2]>,
    pub world: Vec3,
    pub raw_world: Vec3,
    pub visible: bool,
    pub estimated_damage: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct PlayerEntity {
    pub kind: crate::core::target_kind::TargetKind,
    pub on_screen: bool,
    pub box_top: [f32; 2],
    pub box_bottom: [f32; 2],
    /// Indexed by `HitboxKind::index()` in priority order: `[Head, Chest, Stomach, Legs]`.
    pub hitboxes: [Option<HitboxPoint>; 4],
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub distance: f32,
    pub is_enemy: bool,
    pub is_immune: bool,
    pub health: f32,
    pub health_known: bool,
    pub max_health: f32,
    pub name: String,
}

#[derive(Default)]
pub struct EspSnapshot {
    pub players: Vec<PlayerEntity>,
    pub items: Vec<ItemEntity>,
    pub cam_pos: Vec3,
    pub shot_origin: Vec3,
    pub cam_forward: Vec3,
    pub cam_fov_deg: f32,
    pub weapon_category: Option<WeaponCategory>,
    pub weapon_damage: WeaponDamageProfile,
    pub multi_shot_available: bool,
    pub projectile_speed: f32,
    pub projectile_gravity: f32,
    pub updated_at: Option<Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Health,
    Armor,
    Ammo,
    Weapon,
}
#[derive(Debug, Clone)]
pub struct ItemEntity {
    pub kind: ItemKind,
    pub screen: [f32; 2],
    pub box_top: [f32; 2],
    pub box_bottom: [f32; 2],
    pub distance: f32,
    pub name: String,
}
