use super::*;
use crate::il2cpp::Il2CppApi;
use crate::sdk::Pg3dSdk;

pub(super) fn tick_custom_skin_sync(api: &Il2CppApi, sdk: &Pg3dSdk) {
    let Some(request) = commands::take_custom_skin_sync_request() else {
        return;
    };

    let result = sdk
        .custom_skin_sync
        .as_ref()
        .ok_or_else(|| {
            "Custom-skin cloud sync is unavailable: current game bindings could not be resolved."
                .to_owned()
        })
        .and_then(|sync| sync.sync_custom_skin(api, &request));

    let status = match result {
        Ok(()) => format!(
            "The game's custom-skin progress call completed for '{}'. It may no-op when cached values already match; check the cloud icon after progress sync completes.",
            request.name
        ),
        Err(error) => format!("Custom-skin cloud sync failed: {error}"),
    };
    commands::set_custom_skin_sync_status(status.clone());
    crate::core::diagnostics::record_event(|| format!("[skin.cloud_sync] {}", status));
}

pub(super) unsafe extern "C" fn detour_player_update(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    let active = INSTALLED.load(Ordering::Acquire);
    if active {
        h.input.sync_on_main_thread(h.runtime.api());
    }
    let is_local = active
        && h.runtime
            .api()
            .zip(h.runtime.sdk())
            .is_some_and(|(api, sdk)| sdk.player.is_local_with(api, this));

    if is_local && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) {
        sync_local_state(h, api, sdk, this);
        tick_auto_fire(h, api, sdk, this);
    }

    let saved_cam_rot = if is_local { begin_silent_cam(h) } else { None };
    unsafe { (h.player_update_orig)(this, method_info) };
    end_silent_cam(h, saved_cam_rot);

    if !active {
        return;
    }

    if is_local && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) {
        tick_local_post_update(h, api, sdk, this);
        automation::post_player_update(h, api, sdk, this);
        actions::tick(h, api, sdk, this);
    }

    h.registry.lock().observe(this, Instant::now());
}

fn sync_local_state(h: &HookState, api: &Il2CppApi, sdk: &Pg3dSdk, this: Object) {
    if let Some(frame) = sdk.unity.frame_count(api) {
        h.local_player.store(this as usize, Ordering::Relaxed);
        h.local_player_frame.store(frame, Ordering::Relaxed);
    }
    let weapon = sdk.player.current_weapon(this).unwrap_or(ptr::null_mut());
    let previous_weapon = h.local_weapon.swap(weapon as usize, Ordering::Relaxed) as Object;
    if previous_weapon != weapon && !previous_weapon.is_null() {
        // A retained baseline may outlive a weapon switch; restore it before tracking the new weapon.
        sdk.weapon.restore_mods(api);
    }
    let character = sdk.player.character(this).unwrap_or(ptr::null_mut()) as usize;
    if h.local_character.swap(character, Ordering::Relaxed) != character {
        h.air_strafer.lock().reset();
        h.infinite_jump.lock().reset();
        h.auto_scoped.store(false, Ordering::Relaxed);
        *h.jump_gate.lock() = crate::features::air_strafer::JumpGate::default();
    }
}

fn tick_auto_fire(h: &HookState, api: &Il2CppApi, sdk: &Pg3dSdk, this: Object) {
    let weapon = sdk.player.current_weapon(this).unwrap_or(ptr::null_mut());
    let weapon_category = sdk.weapon.category(weapon);
    let active = auto_fire_active() && !weapon.is_null() && !sdk.player.is_dead(api, this);
    let confirm_delay = {
        let ms = config::global()
            .read()
            .aim
            .resolve(weapon_category)
            .profile
            .auto_fire_delay_ms;
        Duration::from_secs_f32((ms / 1000.0).clamp(0.0, 1.0))
    };
    let charge_time = (!weapon.is_null())
        .then(|| sdk.weapon.auto_fire_charge_time(weapon))
        .flatten();
    let fire_now = Instant::now();
    let action = h.auto_fire.lock().next_action(
        this as usize,
        weapon as usize,
        active,
        charge_time,
        confirm_delay,
        fire_now,
    );
    let dispatched = action.map(|pressed| sdk.player.fire_action(api, is_menu_open(), pressed));
    if let (Some(pressed), Some(success)) = (action, dispatched) {
        h.auto_fire.lock().record_result(pressed, success, fire_now);
    }
}

fn tick_local_post_update(h: &HookState, api: &Il2CppApi, sdk: &Pg3dSdk, this: Object) {
    let weapon_category = sdk
        .player
        .current_weapon(this)
        .and_then(|w| sdk.weapon.category(w));

    let (anti_aim, menu_open, resolved_aim) = {
        let cfg = config::global().read();
        (
            cfg.anti_aim,
            cfg.menu_open,
            cfg.aim.resolve(weapon_category),
        )
    };

    let flip = h.jitter_flip.fetch_xor(true, Ordering::Relaxed);
    let angles = anti_aim.angles(h.started_at.elapsed().as_secs_f32(), flip);
    *h.aa_angles.write() = angles;

    if menu_open || !resolved_aim.active || resolved_aim.profile.is_silent() {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            format!(
                "[aim.view] skip=profile menu_open={} active={} silent={}",
                menu_open,
                resolved_aim.active,
                resolved_aim.profile.is_silent(),
            )
        });
        return;
    }
    let Some(control) = sdk.player.control(this) else {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            "[aim.view] skip=missing_player_control".into()
        });
        return;
    };
    let Some((position, factor, updated)) = commands::view_target() else {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            "[aim.view] skip=no_view_target".into()
        });
        return;
    };
    let target_age = updated.elapsed();
    if target_age >= Duration::from_millis(100) {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            format!(
                "[aim.view] skip=stale_target age_ms={}",
                target_age.as_millis()
            )
        });
        return;
    }
    let Some(cam) = sdk.camera.main_camera(api) else {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            "[aim.view] skip=no_main_camera".into()
        });
        return;
    };
    let Some(transform) = sdk.unity.component_transform(api, cam) else {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            "[aim.view] skip=no_camera_transform".into()
        });
        return;
    };
    let (Some(origin), Some(current)) = (
        sdk.unity.transform_position(api, transform),
        sdk.unity.transform_rotation(api, transform),
    ) else {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            "[aim.view] skip=no_camera_pose".into()
        });
        return;
    };
    let Some(desired) = Quat::look_rotation(position.sub(origin)) else {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
            "[aim.view] skip=invalid_look_rotation".into()
        });
        return;
    };
    let (yaw_ok, pitch_ok) =
        sdk.player
            .set_view_rotation(api, control, current, current.interpolate(desired, factor));
    crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimView, || {
        format!(
            "[aim.view] invoked yaw_ok={} pitch_ok={} target_age_ms={} factor={:.3}",
            yaw_ok,
            pitch_ok,
            target_age.as_millis(),
            factor,
        )
    });
}

pub(super) fn publish_snapshot(h: &HookState, frame: i32) {
    if h.snapshot_frame.swap(frame, Ordering::Relaxed) == frame {
        return;
    }
    let cfg = config::global().read().clone();
    if cfg.visuals.fov_enabled
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some(camera) = sdk.camera.main_camera(api)
    {
        unsafe { (h.set_fov_orig)(camera, cfg.visuals.fov, ptr::null()) };
    }
    let mut registry = h.registry.lock();
    let mut snapshot = snapshot_lock().write();
    registry.build_snapshot(&h.runtime, &cfg, Instant::now(), &mut snapshot);
    let sampled_hitboxes = snapshot
        .players
        .iter()
        .map(|player| {
            player
                .hitboxes
                .iter()
                .filter(|hitbox| hitbox.is_some())
                .count()
        })
        .sum::<usize>();
    crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimSnapshot, || {
        format!(
            "[aim.snapshot] enabled={} players={} sampled_hitboxes={} category_present={} updated={} camera_fov={:.1}",
            cfg.aim.enabled,
            snapshot.players.len(),
            sampled_hitboxes,
            snapshot.weapon_category.is_some(),
            snapshot.updated_at.is_some(),
            snapshot.cam_fov_deg,
        )
    });
}

pub(super) unsafe extern "C" fn detour_player_fixed_update(
    this: Object,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    let active = INSTALLED.load(Ordering::Acquire);
    let is_local = active
        && h.runtime
            .api()
            .zip(h.runtime.sdk())
            .is_some_and(|(api, sdk)| sdk.player.is_local_with(api, this));
    if is_local && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) {
        // Rotate every queued rocket/lobbed projectile along its exact ballistic arc
        // immediately before `Player_move_c::FixedUpdate` applies `Rigidbody.AddForce`.
        for rocket in sdk.player.pending_rockets(api, this) {
            aim_rocket_at_silent_target(h, rocket);
        }
    }

    let saved_cam = if is_local { begin_silent_cam(h) } else { None };
    if let Some(orig) = h.player_fixed_update_orig {
        unsafe { orig(this, method_info) };
    }
    end_silent_cam(h, saved_cam);
}

pub(super) unsafe extern "C" fn detour_shoot_rocket(
    this: Object,
    rocket: Object,
    pos: *const c_void,
    rot: *const c_void,
    vel: *const c_void,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    let active = INSTALLED.load(Ordering::Acquire);
    let is_local = active
        && h.runtime
            .api()
            .zip(h.runtime.sdk())
            .is_some_and(|(api, sdk)| sdk.player.is_local_with(api, this));
    let saved_cam = if is_local { begin_silent_cam(h) } else { None };

    if let Some(orig) = h.shoot_rocket_orig {
        unsafe { orig(this, rocket, pos, rot, vel, method_info) };
    }

    if is_local && !rocket.is_null() {
        aim_rocket_at_silent_target(h, rocket);
    }
    end_silent_cam(h, saved_cam);
}


/// Clears only the local first-person sniper impulse after the game's native update.
pub(super) unsafe extern "C" fn detour_sniper_shot_impulse_update(
    this: Object,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if let Some(original) = h.sniper_shot_impulse_update_orig {
        unsafe { original(this, method_info) };
    }

    if !INSTALLED.load(Ordering::Acquire)
        || !config::global().read().weapon.no_recoil
    {
        return;
    }

    let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) else {
        return;
    };
    let local = h.local_player.load(Ordering::Relaxed) as Object;
    if !local.is_null()
        && sdk.player.is_local_sniper_shot_impulse(local, this)
        && !sdk.player.reset_sniper_shot_impulse(api, this)
    {
        crate::core::diagnostics::record_event(|| {
            "[weapon.recoil] local sniper impulse reset invocation failed".into()
        });
    }
}
