use super::*;
use crate::game::prediction;

pub(super) fn begin_silent_cam(h: &HookState) -> Option<(Object, Quat)> {
    begin_silent_cam_for_target(h, commands::silent_target())
}

pub(super) fn begin_silent_cam_for_target(
    h: &HookState,
    silent: Option<commands::SilentTarget>,
) -> Option<(Object, Quat)> {
    let silent = silent?;
    let target = silent.live_target()?;
    let (api, sdk) = (h.runtime.api()?, h.runtime.sdk()?);
    let cam = sdk.camera.main_camera(api)?;
    let cam_tr = sdk.unity.component_transform(api, cam)?;
    // Use the LIVE camera transform position at shot time instead of a stale snapshot origin.
    let live_cam_pos = sdk.unity.transform_position(api, cam_tr)?;
    let orig_rot = sdk.unity.transform_rotation(api, cam_tr)?;
    let look_rot = Quat::look_rotation(target.sub(live_cam_pos))?;
    sdk.unity.set_transform_rotation(api, cam_tr, look_rot);
    Some((cam_tr, orig_rot))
}

pub(super) fn end_silent_cam(h: &HookState, saved: Option<(Object, Quat)>) {
    if let Some((cam_tr, orig_rot)) = saved
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
    {
        sdk.unity.set_transform_rotation(api, cam_tr, orig_rot);
    }
}

/// Rotates a newly launched `Rocket` / lobbed projectile directly along the exact ballistic arc
/// from its live muzzle `transform.position` before PG3D applies `Rigidbody.AddForce(forward * force)`.
pub(super) fn aim_rocket_at_silent_target(h: &HookState, rocket: Object) {
    if rocket.is_null() {
        return;
    }
    let Some(silent) = commands::silent_target() else {
        return;
    };
    let Some(raw_target) = silent.live_raw_target() else {
        return;
    };
    let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) else {
        return;
    };
    let Some(rocket_tr) = sdk.unity.component_transform(api, rocket) else {
        return;
    };
    let Some(rocket_pos) = sdk.unity.transform_position(api, rocket_tr) else {
        return;
    };

    let aim_point = if let Some((speed, gravity)) =
        sdk.weapon.rocket_launch_ballistics(api, &sdk.unity, rocket)
    {
        if let Some(num) = sdk.weapon.rocket_weapon_num(rocket) {
            h.registry
                .lock()
                .record_rocket_ballistics(num, speed, gravity);
        }
        if silent.prediction_enabled {
            prediction::predict_intercept_accelerated(
                rocket_pos,
                raw_target,
                silent.active_velocity(),
                silent.active_acceleration(),
                speed,
                gravity,
            )
        } else {
            prediction::predict_intercept(rocket_pos, raw_target, Vec3::default(), speed, gravity)
        }
    } else {
        silent.live_target().unwrap_or(raw_target)
    };

    if let Some(look_rot) = Quat::look_rotation(aim_point.sub(rocket_pos)) {
        sdk.unity.set_transform_rotation(api, rocket_tr, look_rot);
    }
}

pub(super) fn auto_fire_active() -> bool {
    if !INSTALLED.load(Ordering::Acquire) {
        return false;
    }
    let category = HOOKS.get().and_then(|h| {
        let weapon = h.local_weapon.load(Ordering::Relaxed) as Object;
        h.runtime.sdk()?.weapon.category(weapon)
    });
    let cfg = config::global().read();
    let aim = cfg.aim.resolve(category);
    aim.active && aim.profile.is_auto_fire() && !cfg.menu_open && commands::fire_target_recent()
}
