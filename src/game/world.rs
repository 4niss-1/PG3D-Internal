//! Bounded registry of owned world observations; no managed pointers survive callbacks.
use crate::config::{Config, EspGroup};
use crate::{
    core::{damage::ShotPath, target_kind::TargetKind},
    game::entities::{EspSnapshot, HitboxPoint, ItemEntity, ItemKind, PlayerEntity},
    il2cpp::Il2CppApi,
    sdk::Pg3dSdk,
    unity::Vec3,
};
use parking_lot::RwLock;
use std::{
    sync::OnceLock,
    time::{Duration, Instant},
};
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Pet,
    Tower,
    Mob,
    Item(ItemKind),
}
impl Kind {
    pub fn target(self) -> Option<TargetKind> {
        match self {
            Self::Pet => Some(TargetKind::Pet),
            Self::Tower => Some(TargetKind::Tower),
            Self::Mob => Some(TargetKind::Mob),
            Self::Item(_) => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Pet => "Pet",
            Self::Tower => "Tower",
            Self::Mob => "Mob",
            Self::Item(ItemKind::Health) => "Health",
            Self::Item(ItemKind::Armor) => "Armor",
            Self::Item(ItemKind::Ammo) => "Ammo",
            Self::Item(ItemKind::Weapon) => "Weapon",
        }
    }
    pub fn group(self, cfg: &Config) -> &EspGroup {
        match self {
            Self::Pet => &cfg.esp.pets,
            Self::Tower => &cfg.esp.towers,
            Self::Mob => &cfg.esp.mobs,
            Self::Item(ItemKind::Health) => &cfg.esp.health_items,
            Self::Item(ItemKind::Armor) => &cfg.esp.armor_items,
            Self::Item(ItemKind::Ammo) => &cfg.esp.ammo_items,
            Self::Item(ItemKind::Weapon) => &cfg.esp.weapon_items,
        }
    }
}
pub struct Observation {
    pub id: usize,
    pub kind: Kind,
    pub position: Vec3,
    pub point: Vec3,
    pub enemy: bool,
    pub health: f32,
    pub max_health: f32,
    pub health_known: bool,
    pub path: Option<ShotPath>,
    pub name: Option<String>,
}
struct Entry {
    observation: Observation,
    motion: crate::game::motion::Motion,
    seen: Instant,
    named: Instant,
}
fn registry() -> &'static RwLock<Vec<Entry>> {
    static WORLD: OnceLock<RwLock<Vec<Entry>>> = OnceLock::new();
    WORLD.get_or_init(|| RwLock::new(Vec::new()))
}

pub fn wants_name(id: usize, now: Instant) -> bool {
    registry()
        .read()
        .iter()
        .find(|e| e.observation.id == id)
        .is_none_or(|e| now.duration_since(e.named) > Duration::from_secs(1))
}
pub fn observe(mut observation: Observation, now: Instant) {
    let mut entries = registry().write();
    entries.retain(|e| now.duration_since(e.seen) < Duration::from_millis(500));
    if let Some(entry) = entries
        .iter_mut()
        .find(|e| e.observation.id == observation.id)
    {
        entry.motion.observe(observation.position, now);
        if observation.name.is_none() {
            observation.name = entry.observation.name.take();
        } else {
            entry.named = now;
        }
        entry.observation = observation;
        entry.seen = now;
    } else if entries.len() < 512 {
        let mut motion = crate::game::motion::Motion::default();
        motion.observe(observation.position, now);
        entries.push(Entry {
            observation,
            motion,
            seen: now,
            named: now,
        });
    }
}
pub fn remove(id: usize) {
    registry()
        .write()
        .retain(|entry| entry.observation.id != id);
}
pub fn append(api: &Il2CppApi, sdk: &Pg3dSdk, cfg: &Config, snapshot: &mut EspSnapshot) {
    let Some(camera) = sdk.camera.main_camera(api) else {
        return;
    };
    let height = sdk.unity.screen_height(api);
    let now = Instant::now();
    let entries = registry().read();
    let aim = cfg.aim.resolve(snapshot.weapon_category);
    for entry in entries
        .iter()
        .filter(|entry| now.duration_since(entry.seen) < Duration::from_millis(300))
    {
        let row = &entry.observation;
        let distance = row.position.distance(snapshot.cam_pos);
        let screen = sdk.camera.world_to_screen(api, camera, row.point, height);
        if let Kind::Item(kind) = row.kind {
            if row.kind.group(cfg).enabled
                && distance <= row.kind.group(cfg).max_distance
                && let Some(screen) = screen
                && let Some(box_top) =
                    sdk.camera
                        .world_to_screen(api, camera, row.point.add_y(0.25), height)
                && let Some(box_bottom) =
                    sdk.camera
                        .world_to_screen(api, camera, row.point.add_y(-0.25), height)
            {
                snapshot.items.push(ItemEntity {
                    kind,
                    screen,
                    box_top,
                    box_bottom,
                    distance,
                    name: row.name.clone().unwrap_or_else(|| row.kind.label().into()),
                });
            }
            continue;
        }
        let Some(kind) = row.kind.target() else {
            continue;
        };
        if !row.kind.group(cfg).enabled && !(aim.active && aim.profile.targets.allows(kind)) {
            continue;
        }
        let world = if aim.profile.prediction {
            crate::game::prediction::predict_intercept_accelerated(
                snapshot.shot_origin,
                row.point,
                entry.motion.velocity,
                entry.motion.acceleration,
                snapshot.projectile_speed,
                snapshot.projectile_gravity,
            )
        } else {
            row.point
        };
        let hitbox = HitboxPoint {
            screen: sdk.camera.world_to_screen(api, camera, world, height),
            world,
            raw_world: row.point,
            visible: row.path.is_some_and(ShotPath::is_visible),
            estimated_damage: snapshot.weapon_damage.estimate(false, row.path),
        };
        snapshot.players.push(PlayerEntity {
            kind,
            on_screen: screen.is_some(),
            box_top: sdk
                .camera
                .world_to_screen(api, camera, row.point.add_y(0.4), height)
                .unwrap_or_default(),
            box_bottom: sdk
                .camera
                .world_to_screen(api, camera, row.point.add_y(-0.5), height)
                .unwrap_or_default(),
            hitboxes: std::array::from_fn(|index| {
                let selected = if aim.profile.hitboxes.any_enabled() {
                    aim.profile
                        .hitboxes
                        .is_enabled(crate::config::HitboxKind::ALL[index])
                } else {
                    index == 0
                };
                selected.then_some(hitbox)
            }),
            velocity: entry.motion.velocity,
            acceleration: entry.motion.acceleration,
            distance,
            is_enemy: row.enemy,
            is_immune: false,
            health: row.health,
            max_health: row.max_health,
            health_known: row.health_known,
            name: row.name.clone().unwrap_or_else(|| row.kind.label().into()),
        });
    }
}
