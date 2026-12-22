use super::*;

pub(super) unsafe extern "C" fn detour_set_fov(
    cam: Object,
    mut value: f32,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if INSTALLED.load(Ordering::Acquire) {
        let (enabled, target_fov) = {
            let cfg = config::global().read();
            (cfg.visuals.fov_enabled, cfg.visuals.fov)
        };
        if enabled
            && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
            && sdk.camera.main_camera(api) == Some(cam)
        {
            value = target_fov;
        }
    }

    unsafe { (h.set_fov_orig)(cam, value, method_info) };
}

pub(super) unsafe extern "C" fn detour_hitmarker_2(
    this: Object,
    a: bool,
    b: bool,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    if INSTALLED.load(Ordering::Acquire) {
        crate::game::hit_sound::play_on_hit();
    }
    if let Some(original) = h.hitmarker_2_orig {
        unsafe { original(this, a, b, method_info) };
    }
}

pub(super) unsafe extern "C" fn detour_hitmarker_3(
    this: Object,
    a: bool,
    b: bool,
    c: bool,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    if INSTALLED.load(Ordering::Acquire) {
        crate::game::hit_sound::play_on_hit();
    }
    if let Some(original) = h.hitmarker_3_orig {
        unsafe { original(this, a, b, c, method_info) };
    }
}

pub(super) unsafe extern "C" fn detour_skin_late(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    if let Some(original) = h.skin_late_orig {
        unsafe { original(this, method_info) };
    }
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(player) = sdk.player.local_skin_player(this)
    {
        if let Some(frame) = sdk.unity.frame_count(api) {
            h.local_player.store(player as usize, Ordering::Relaxed);
            h.local_player_frame.store(frame, Ordering::Relaxed);
        }
        let cfg = config::global().read().visuals;
        let angles = *h.aa_angles.read();
        h.third_person_state
            .lock()
            .update(api, sdk, player, &cfg, angles, false);
    }
}

pub(super) unsafe extern "C" fn detour_pre_cull(camera: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    h.input.sync_on_main_thread(h.runtime.api());
    if let Some(original) = h.pre_cull_orig {
        unsafe { original(camera, method_info) };
    }
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && sdk.camera.main_camera(api) == Some(camera)
    {
        // PreCull runs on Unity's main thread, including while the lobby is visible.
        super::player::tick_custom_skin_sync(h, api, sdk);

        if let Some(frame) = sdk.unity.frame_count(api)
            && h.local_player_frame.load(Ordering::Relaxed) == frame
        {
            // Only use a player reference observed during this same Unity frame.
            let player = h.local_player.load(Ordering::Relaxed) as Object;
            if player.is_null() {
                return;
            }
            let cfg = config::global().read().visuals;
            let angles = *h.aa_angles.read();
            h.third_person_state
                .lock()
                .update(api, sdk, player, &cfg, angles, true);
            super::player::publish_snapshot(h, frame);
        }
    }
}

pub(super) unsafe extern "C" fn detour_animation_late(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else { return };
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(frame) = sdk.unity.frame_count(api)
        && h.local_player_frame.load(Ordering::Relaxed) == frame
    {
        let player = h.local_player.load(Ordering::Relaxed) as Object;
        if !player.is_null() && sdk.player.is_player_animation(this, player) {
            h.third_person_state.lock().restore_pose(api, sdk, player);
        }
    }
    let control = if INSTALLED.load(Ordering::Acquire)
        && config::global().read().visuals.third_person
        && h.animation_fps_mode_orig.is_some()
    {
        h.runtime.api().zip(h.runtime.sdk()).and_then(|(api, sdk)| {
            let frame = sdk.unity.frame_count(api)?;
            if h.local_player_frame.load(Ordering::Relaxed) != frame {
                return None;
            }
            let player = h.local_player.load(Ordering::Relaxed) as Object;
            if player.is_null() || !sdk.player.is_player_animation(this, player) {
                return None;
            }
            sdk.player.animation_camera(player)?;
            sdk.player.control(player)
        })
    } else {
        None
    };
    let view = control
        .filter(|_| h.animation_tps_mode_orig.is_some())
        .and_then(|_| {
            let (api, sdk) = (h.runtime.api()?, h.runtime.sdk()?);
            let player = h.local_player.load(Ordering::Relaxed) as Object;
            crate::features::third_person::AnimationView::capture(
                api,
                sdk,
                player,
                *h.aa_angles.read(),
            )
        });
    if let Some(original) = h.animation_late_orig {
        crate::core::animation_context::with_control(
            control.map_or(0, |control| control as usize),
            || unsafe { original(this, method_info) },
        );
    }
    drop(view);
    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(frame) = sdk.unity.frame_count(api)
        && h.local_player_frame.load(Ordering::Relaxed) == frame
    {
        let player = h.local_player.load(Ordering::Relaxed) as Object;
        if player.is_null() || !sdk.player.is_player_animation(this, player) {
            return;
        }
        crate::core::diagnostics::record(
            crate::core::diagnostics::DiagChannel::NativeAnimation,
            || {
                format!(
                    "[animation] native LateUpdate delivered motion={:?}",
                    sdk.player.native_animation_values(api, &sdk.unity, player)
                )
            },
        );
        let cfg = config::global().read().visuals;
        let angles = *h.aa_angles.read();
        h.third_person_state
            .lock()
            .update(api, sdk, player, &cfg, angles, false);
    }
}

pub(super) unsafe extern "C" fn detour_animation_fps_mode(
    this: Object,
    method: *const c_void,
) -> bool {
    let _guard = CallGuard::enter();
    if INSTALLED.load(Ordering::Acquire)
        && crate::core::animation_context::applies_to(this as usize)
    {
        return false;
    }
    HOOKS
        .get()
        .and_then(|h| h.animation_fps_mode_orig)
        .is_some_and(|original| unsafe { original(this, method) })
}

pub(super) unsafe extern "C" fn detour_animation_tps_mode(
    this: Object,
    method: *const c_void,
) -> bool {
    let _guard = CallGuard::enter();
    if INSTALLED.load(Ordering::Acquire)
        && crate::core::animation_context::applies_to(this as usize)
    {
        return true;
    }
    HOOKS
        .get()
        .and_then(|h| h.animation_tps_mode_orig)
        .is_some_and(|original| unsafe { original(this, method) })
}
