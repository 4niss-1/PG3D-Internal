use crate::{
    core::{
        damage::{Obstacle, PathTrace, ShotPath},
        raycast::InternalRaycastGuard,
    },
    il2cpp::{Il2CppApi, Image, Method, Object},
    memory,
    unity::Vec3,
};
use std::ptr;

/// Forward step past each wall surface hit (matches PG3D's iterative wallbreak raycast).
const SURFACE_STEP: f32 = 0.05;
/// Hard safety cap on ray iterations (10 obstacles + up to 6 skipped self/inside hits).
const MAX_TRACE_STEPS: usize = 16;

#[repr(align(16))]
struct HitBuffer([u8; 64]);

#[derive(Debug, Clone, Copy, Default)]
pub struct TraceOptions {
    pub allow_wallbang: bool,
    pub ignores_barriers: bool,
    pub ignores_charge_shields: bool,
}

#[derive(Clone, Copy)]
pub struct ShotQuery {
    pub from: Vec3,
    pub to: Vec3,
    pub mask: Option<i32>,
    pub local_root: Option<Object>,
    pub target_root: Option<Object>,
    pub opts: TraceOptions,
}

pub(super) struct ShotTraceSdk {
    raycast: Method,
    collider: Method,
    stride: usize,
    distance_offset: usize,
    parent_component: Method,
    child_of: Method,
    directional_type: Option<usize>,
    directional_inside: Option<Method>,
    charge_shield_type: Option<usize>,
}

impl ShotTraceSdk {
    pub(super) fn resolve(api: &Il2CppApi, physics: Image, core: Image) -> Option<Self> {
        let hit = api.class_from_name(physics, "UnityEngine", "RaycastHit")?;
        let physics_class = api.class_from_name(physics, "UnityEngine", "Physics")?;
        let component = api.class_from_name(core, "UnityEngine", "Component")?;
        let transform = api.class_from_name(core, "UnityEngine", "Transform")?;
        let game = api.find_image(api.domain_get(), "Assembly-CSharp")?;
        let directional = api.class_from_name(game, "", "DirectionalProjectileBarrier");
        let shield = api.class_from_name(game, "", "WeaponChargeShield");
        let stride = api.value_size(hit)?;
        if stride == 0 || stride > 64 {
            return None;
        }
        let distance_offset = api
            .field_offset(hit, "m_Distance")?
            .checked_sub(api.field_offset(hit, "m_Point")?)?;
        if distance_offset.checked_add(size_of::<f32>())? > stride {
            return None;
        }
        Some(Self {
            raycast: api.method_with_signature(
                physics_class,
                "Raycast",
                &[
                    "UnityEngine.Vector3",
                    "UnityEngine.Vector3",
                    "UnityEngine.RaycastHit&",
                    "System.Single",
                    "System.Int32",
                    "UnityEngine.QueryTriggerInteraction",
                ],
            )?,
            collider: api.method_from_name(hit, "get_collider", 0)?,
            stride,
            distance_offset,
            parent_component: api.method_with_signature(
                component,
                "GetComponentInParent",
                &["System.Type", "System.Boolean"],
            )?,
            child_of: api.method_with_signature(
                transform,
                "IsChildOf",
                &["UnityEngine.Transform"],
            )?,
            directional_type: directional
                .and_then(|class| api.reflection_type(class))
                .map(|v| v as usize),
            directional_inside: directional
                .and_then(|class| api.method_from_name(class, "且三丄丟丅三丙业上", 1)),
            charge_shield_type: shield
                .and_then(|class| api.reflection_type(class))
                .map(|v| v as usize),
        })
    }

    fn parent(
        &self,
        api: &Il2CppApi,
        collider: Object,
        ty: Option<usize>,
    ) -> Result<Option<Object>, &'static str> {
        let mut include_inactive = false;
        let ty = ty.ok_or("barrier type metadata unavailable")?;
        let object = unsafe {
            api.try_invoke(
                self.parent_component,
                collider,
                &mut [ty as Object, (&mut include_inactive as *mut bool).cast()],
            )
        }
        .ok_or("GetComponentInParent(Type, bool) raised an exception")?;
        Ok((!object.is_null()).then_some(object))
    }

    fn belongs_to(
        &self,
        api: &Il2CppApi,
        transform: Object,
        root: Object,
    ) -> Result<bool, &'static str> {
        if root.is_null() {
            return Err("missing player root");
        }
        let result = unsafe { api.invoke(self.child_of, transform, &mut [root]) };
        unsafe { api.unbox::<bool>(result) }.ok_or("Transform.IsChildOf failed")
    }

    /// Traces `from -> to` using iterative `Physics.Raycast` stepping past each hit surface.
    /// Unlike `Physics.RaycastAll` (which returns at most 1 hit per `MeshCollider`), this
    /// accurately counts every wall in PG3D's combined map meshes and stops immediately on
    /// target contact, blocking barriers, or PG3D's 10-hit penetration ceiling.
    pub(super) fn trace(
        &self,
        unity: &super::UnitySdk,
        api: &Il2CppApi,
        query: ShotQuery,
        mask: i32,
        roots: (Object, Object),
    ) -> Result<ShotPath, &'static str> {
        let from = query.from;
        let to = query.to;
        let opts = query.opts;
        let delta = to.sub(from);
        let total_distance = delta.len();
        if !total_distance.is_finite() {
            return Err("invalid shot distance");
        }
        if total_distance <= SURFACE_STEP {
            return Ok(ShotPath::default());
        }
        let mut direction = delta.scale(1.0 / total_distance);
        let mut cur_origin = from;
        let mut remaining = total_distance;
        let mut mask = mask;
        let mut triggers = 1_i32; // QueryTriggerInteraction.Ignore, matching PG3D's bullet query.
        let _internal = InternalRaycastGuard::enter();

        let mut trace = PathTrace::default();
        let mut hit_buf = HitBuffer([0u8; 64]);
        let mut reached = false;

        for _ in 0..MAX_TRACE_STEPS {
            if remaining <= SURFACE_STEP {
                reached = true;
                break;
            }
            hit_buf.0[..self.stride].fill(0);
            let mut max_dist = remaining;
            let hit_obj = unsafe {
                api.invoke(
                    self.raycast,
                    ptr::null_mut(),
                    &mut [
                        (&mut cur_origin as *mut Vec3).cast(),
                        (&mut direction as *mut Vec3).cast(),
                        hit_buf.0.as_mut_ptr().cast(),
                        (&mut max_dist as *mut f32).cast(),
                        (&mut mask as *mut i32).cast(),
                        (&mut triggers as *mut i32).cast(),
                    ],
                )
            };
            let did_hit = unsafe { api.unbox::<bool>(hit_obj) }.ok_or("Physics.Raycast failed")?;
            if !did_hit {
                reached = true;
                break;
            }

            let hit_distance =
                unsafe { memory::read::<f32>(hit_buf.0.as_ptr() as usize + self.distance_offset) };
            if !hit_distance.is_finite() || hit_distance < 0.0 {
                return Err("invalid hit distance in RaycastHit");
            }
            if hit_distance >= remaining - 0.01 {
                reached = true;
                break;
            }

            let collider =
                unsafe { api.invoke(self.collider, hit_buf.0.as_mut_ptr().cast(), &mut []) };
            if collider.is_null() {
                return Err("RaycastHit.get_collider failed");
            }
            let transform = unity
                .component_transform(api, collider)
                .ok_or("collider transform unavailable")?;

            // Reached the target hitbox directly; stop before counting geometry behind them.
            if self.belongs_to(api, transform, roots.1)? {
                reached = true;
                break;
            }

            let advance = hit_distance + SURFACE_STEP;
            if self.belongs_to(api, transform, roots.0)? {
                cur_origin = cur_origin.add(direction.scale(advance));
                remaining -= advance;
                continue;
            }

            if let Some(barrier) = self.parent(api, collider, self.directional_type)? {
                let mut shooter = from;
                let inside = unsafe {
                    api.invoke(
                        self.directional_inside
                            .ok_or("directional barrier predicate unavailable")?,
                        barrier,
                        &mut [(&mut shooter as *mut Vec3).cast()],
                    )
                };
                if unsafe { api.unbox::<bool>(inside) }
                    .ok_or("directional barrier predicate failed")?
                {
                    cur_origin = cur_origin.add(direction.scale(advance));
                    remaining -= advance;
                    continue;
                }
                let keep_going = trace.record(Obstacle::Barrier);
                if !opts.ignores_barriers || !keep_going {
                    trace.block();
                    break;
                }
            } else if self
                .parent(api, collider, self.charge_shield_type)?
                .is_some()
            {
                let keep_going = trace.record(Obstacle::ChargeShield);
                if !opts.ignores_charge_shields || !keep_going {
                    trace.block();
                    break;
                }
            } else {
                let keep_going = trace.record(Obstacle::Wall);
                if !opts.allow_wallbang || !keep_going {
                    trace.block();
                    break;
                }
            }

            cur_origin = cur_origin.add(direction.scale(advance));
            remaining -= advance;
        }

        if !reached {
            trace.block();
        }
        Ok(trace.finish())
    }
}

impl super::UnitySdk {
    pub fn shot_path(&self, api: &Il2CppApi, query: ShotQuery) -> Option<ShotPath> {
        let result = (|| {
            self.shot_trace
                .as_ref()
                .ok_or("shot trace bindings unavailable")?
                .trace(
                    self,
                    api,
                    query,
                    query.mask.ok_or("bullet layer mask unavailable")?,
                    (
                        query.local_root.ok_or("local root unavailable")?,
                        query.target_root.ok_or("target root unavailable")?,
                    ),
                )
        })();
        if let Err(reason) = result {
            crate::core::diagnostics::record(
                crate::core::diagnostics::DiagChannel::ShotTrace,
                || format!("shot trace unknown: {reason}"),
            );
        }
        result.ok()
    }
}
