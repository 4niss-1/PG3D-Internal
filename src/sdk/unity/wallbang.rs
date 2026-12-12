//! Optional physics fallback; native penetration flags remain the preferred path.
use crate::il2cpp::{Il2CppApi, Image, Method, Object};
use std::ffi::c_void;

// Assembly-CSharp declarations in PG3D-SDK. The interface covers other native
// damageables; concrete roots also protect colliders without that component.
const PRESERVE_TYPES: [(&str, &str); 15] = [
    ("", "世一世丝三丅丗东丏"),
    ("", "PlayerDamageable"),
    ("", "Player_move_c"),
    ("Rilisoft", "PetEngine"),
    ("", "TurretController"),
    ("", "TurretControllerScene"),
    ("RilisoftBot", "BaseBot"),
    ("", "HitBox"),
    ("", "ZombiUpravlenie"),
    ("", "BotMovement"),
    ("", "DamageableObject"),
    ("", "DamageableObjectWithoutDeath"),
    ("", "BreakableObject"),
    ("", "DirectionalProjectileBarrier"),
    ("", "WeaponChargeShield"),
];

/// Immutable, all-or-nothing bindings. Resolve and use on an attached game thread.
/// Reflection type objects are runtime metadata roots, as in ShotTraceSdk.
pub struct WallbangPhysics {
    collider: Method,
    parent_component: Method,
    preserve_types: [usize; PRESERVE_TYPES.len()],
    /// Unboxed RaycastHit payload size, validated in 1..=64.
    pub stride: usize,
    /// Byte offset of the f32 distance within the unboxed payload.
    pub distance_offset: usize,
}

impl WallbangPhysics {
    pub fn resolve(api: &Il2CppApi, physics_image: Image, core_image: Image) -> Option<Self> {
        let hit = api.class_from_name(physics_image, "UnityEngine", "RaycastHit")?;
        let component = api.class_from_name(core_image, "UnityEngine", "Component")?;
        let stride = api.value_size(hit)?;
        if !(1..=64).contains(&stride) {
            return None;
        }
        // Field offsets may include the boxed header. m_Point starts the payload.
        let distance_offset = api
            .field_offset(hit, "m_Distance")?
            .checked_sub(api.field_offset(hit, "m_Point")?)?;
        if distance_offset.checked_add(size_of::<f32>())? > stride {
            return None;
        }
        let collider = api.method_with_signature(hit, "get_collider", &[])?;
        let parent_component = api.method_with_signature(
            component,
            "GetComponentInParent",
            &["System.Type", "System.Boolean"],
        )?;
        let game = api.find_image(api.domain_get(), "Assembly-CSharp")?;
        let mut preserve_types = [0; PRESERVE_TYPES.len()];
        for (slot, (namespace, name)) in preserve_types.iter_mut().zip(PRESERVE_TYPES) {
            let class = api.class_from_name(game, namespace, name)?;
            let ty = api.reflection_type(class)?;
            if ty.is_null() {
                return None;
            }
            *slot = ty as usize;
        }
        Some(Self {
            collider,
            parent_component,
            preserve_types,
            stride,
            distance_offset,
        })
    }

    /// True only when a live collider has no protected component in its ancestry.
    /// Null hits/colliders and every managed exception preserve the native hit.
    ///
    /// # Safety
    /// A non-null `hit` must point to a live, suitably aligned, unboxed RaycastHit
    /// payload of at least `stride` bytes from the same runtime as these bindings.
    /// Call on the attached game thread while the hit and scene remain valid.
    pub unsafe fn is_environment(&self, api: &Il2CppApi, hit: *mut c_void) -> bool {
        if hit.is_null() {
            return false;
        }
        let Some(collider) = (unsafe { api.try_invoke(self.collider, hit, &mut []) }) else {
            return false;
        };
        if collider.is_null() {
            return false;
        }
        for ty in self.preserve_types {
            // Inactive ancestors must still protect their attached hitboxes.
            let mut include_inactive = true;
            let result = unsafe {
                api.try_invoke(
                    self.parent_component,
                    collider,
                    &mut [ty as Object, (&mut include_inactive as *mut bool).cast()],
                )
            };
            match result {
                Some(object) if object.is_null() => {}
                _ => return false,
            }
        }
        true
    }
}
