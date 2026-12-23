//! Observe live components from their own Update hooks. Never scan the Unity scene.
use crate::{
    il2cpp::{Il2CppApi, Image, Method, Object},
    memory,
};
use std::ffi::c_void;
#[path = "world/bonus.rs"]
pub mod bonus;

pub const CLASS_COUNT: usize = 10;

#[derive(Clone, Copy)]
pub struct WorldClass {
    pub update: Option<*mut c_void>,
    dead: Option<Method>,
    deaded_off: Option<usize>,
    enemy: Option<Method>,
    offline_mode_off: Option<usize>,
    always_enemy: bool,
    maximum: Option<Method>,
    health: Option<usize>,
    sounds_off: Option<usize>,
    sounds_health_off: Option<usize>,
    body: Option<usize>,
    aim_collider: Option<Method>,
    head_aim_collider: Option<Method>,
    respawning: Option<usize>,
    bonus_type: Option<usize>,
    active: Option<usize>,
    picked_up: Option<usize>,
    weapon_name: Option<Method>,
}

pub struct WorldSdk {
    pub classes: [Option<WorldClass>; CLASS_COUNT],
}

unsafe impl Send for WorldSdk {}
unsafe impl Sync for WorldSdk {}

impl WorldSdk {
    pub fn resolve(api: &Il2CppApi, image: Image) -> Self {
        let sounds_health_off = api
            .class_from_name(image, "", "Sounds")
            .and_then(|cls| api.field_offset(cls, "health"));

        let classes = [
            ("Rilisoft", "PetEngine"),
            ("", "TurretControllerScene"),
            ("", "BonusPickup"),
            ("PickUpObjectSystem", "PickUpObject"),
            ("", "TurretController"),
            ("", "BonusItem"),
            ("", "WeaponBonusItem"),
            ("", "FortGuardMob"),
            ("", "ZombiUpravlenie"),
            ("", "BotMovement"),
        ]
        .map(|(ns, name)| {
            let class = api.class_from_name(image, ns, name)?;
            let method = |name, arity| api.method_from_name(class, name, arity);
            let method_sig = |name: &str, params: &[&str], ret: &str| {
                api.method_with_signature_and_kind(class, name, params, ret, false)
            };
            let (active, picked_up, bonus_type) = if name == "BonusItem" {
                (
                    Some(api.field_offset(class, "isActive")?),
                    Some(api.field_offset(class, "isPickedUp")?),
                    Some(api.field_offset(class, "type")?),
                )
            } else {
                (None, None, api.field_offset(class, "myType"))
            };
            let is_mob_script = matches!(name, "ZombiUpravlenie" | "BotMovement");
            let body = api.field_offset(class, "BodyCollider").or_else(|| {
                is_mob_script
                    .then(|| api.field_offset_by_type(class, "BoxCollider"))
                    .flatten()
            });
            let sounds_off = (name == "BotMovement")
                .then(|| api.field_offset_by_type(class, "Sounds"))
                .flatten();
            Some(WorldClass {
                update: method_sig(
                    if name == "BonusItem" {
                        "UpdateBonus"
                    } else {
                        "Update"
                    },
                    &[],
                    "System.Void",
                )
                .and_then(|m| api.method_pointer(m)),
                dead: method("IsDead", 0),
                deaded_off: (name == "ZombiUpravlenie")
                    .then(|| api.field_offset(class, "deaded"))
                    .flatten(),
                enemy: method("IsEnemyTo", 1),
                offline_mode_off: (name == "FortGuardMob")
                    .then(|| api.field_offset(class, "offlineMode"))
                    .flatten(),
                always_enemy: is_mob_script,
                maximum: method_sig("get_maxHealth", &[], "System.Single"),
                health: api.field_offset(class, "health"),
                sounds_off,
                sounds_health_off: sounds_off.and(sounds_health_off),
                body,
                aim_collider: method_sig("get_aimCollider", &[], "UnityEngine.Collider"),
                head_aim_collider: method_sig("get_headAimCollider", &[], "UnityEngine.Collider"),
                respawning: (name == "BonusPickup")
                    .then(|| api.field_offset(class, "isRespawning"))
                    .flatten(),
                bonus_type,
                active,
                picked_up,
                weapon_name: method_sig("GetWeaponName", &[], "System.String"),
            })
        });
        Self { classes }
    }
}

impl WorldClass {
    pub fn active(&self, api: &Il2CppApi, object: Object, target: bool) -> bool {
        if self
            .active
            .is_some_and(|offset| !unsafe { memory::read::<bool>(object as usize + offset) })
            || self
                .picked_up
                .is_some_and(|offset| unsafe { memory::read::<bool>(object as usize + offset) })
        {
            return false;
        }
        if self
            .respawning
            .is_some_and(|offset| unsafe { memory::read::<bool>(object as usize + offset) })
        {
            return false;
        }
        if !target {
            return true;
        }
        if let Some(method) = self.dead {
            return (unsafe { api.unbox::<bool>(api.invoke(method, object, &mut [])) })
                == Some(false);
        }
        if let Some(deaded_off) = self.deaded_off
            && unsafe { memory::read::<bool>(object as usize + deaded_off) }
        {
            return false;
        }
        if let Some(health) = self.read_health_field(object) {
            return health.is_finite() && health > 0.0;
        }
        false
    }

    pub fn enemy(&self, api: &Il2CppApi, object: Object, local: Object) -> bool {
        if self.always_enemy {
            return true;
        }
        if self
            .offline_mode_off
            .is_some_and(|off| unsafe { memory::read::<bool>(object as usize + off) })
        {
            return true;
        }
        !local.is_null()
            && self.enemy.is_some_and(|method| {
                (unsafe { api.unbox::<bool>(api.invoke(method, object, &mut [local])) })
                    == Some(true)
            })
    }

    fn read_health_field(&self, object: Object) -> Option<f32> {
        if let Some(off) = self.health {
            let v = unsafe { memory::read::<f32>(object as usize + off) };
            return v.is_finite().then_some(v);
        }
        if let (Some(sounds_off), Some(hp_off)) = (self.sounds_off, self.sounds_health_off) {
            let sounds = unsafe { memory::read::<usize>(object as usize + sounds_off) };
            if sounds != 0 {
                let v = unsafe { memory::read::<f32>(sounds + hp_off) };
                return v.is_finite().then_some(v);
            }
        }
        None
    }

    pub fn health(&self, api: &Il2CppApi, object: Object) -> (f32, f32, bool) {
        let maximum = self
            .maximum
            .and_then(|m| unsafe { api.unbox::<f32>(api.invoke(m, object, &mut [])) })
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);
        let health = self.read_health_field(object);
        let cur = health.unwrap_or(maximum);
        let max = if maximum > 0.0 { maximum } else { cur.max(1.0) };
        (cur, max, health.is_some())
    }

    pub fn collider(&self, api: &Il2CppApi, object: Object) -> Option<Object> {
        for method in [self.head_aim_collider, self.aim_collider]
            .into_iter()
            .flatten()
        {
            let collider = unsafe { api.invoke(method, object, &mut []) };
            if !collider.is_null() {
                return Some(collider);
            }
        }
        let object = unsafe { memory::read::<Object>(object as usize + self.body?) };
        (!object.is_null()).then_some(object)
    }

    pub fn bonus_kind(&self, object: Object) -> Option<i32> {
        Some(unsafe { memory::read::<i32>(object as usize + self.bonus_type?) })
    }

    pub fn name(&self, api: &Il2CppApi, object: Object) -> Option<String> {
        unsafe { api.read_string(api.invoke(self.weapon_name?, object, &mut [])) }
    }
}
