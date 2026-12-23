use super::*;

pub(super) unsafe extern "C" fn detour_weapon_update(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    let modifier_context = if INSTALLED.load(Ordering::Acquire)
        && !this.is_null()
        && this as usize == h.local_weapon.load(Ordering::Relaxed)
    {
        if let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) {
            let rocket_num = sdk.weapon.rocket_num(this);
            let is_bazooka = sdk.weapon.is_bazooka(this);
            h.registry.lock().observe_weapon(rocket_num, is_bazooka);

            let (weapon_cfg, player_cfg, menu_open) = {
                let cfg = config::global().read();
                (cfg.weapon, cfg.player, cfg.menu_open)
            };
            // Run unconditionally so a disabled toggle restores its captured native value.
            sdk.weapon.apply_mods(api, this, &weapon_cfg, &player_cfg);
            if !menu_open
                && player_cfg.air_strafe
                && player_cfg.double_jump
                && let Some(frame) = sdk.unity.frame_count(api)
            {
                use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
                let held = unsafe { GetAsyncKeyState(0x20) as u16 & 0x8000 != 0 };
                let allowed = h.jump_gate.lock().allow_double_jump(frame, held);
                sdk.weapon.set_double_jump(this, allowed);
            }
            Some((api, sdk, weapon_cfg, player_cfg))
        } else {
            None
        }
    } else {
        None
    };

    let saved_cam = if INSTALLED.load(Ordering::Acquire) {
        begin_silent_cam(h)
    } else {
        None
    };

    if let Some(orig) = h.weapon_update_orig {
        unsafe { orig(this, method_info) };
    }

    // WeaponSounds.Update can refresh native values, so re-apply after it as well.
    if let Some((api, sdk, weapon_cfg, player_cfg)) = modifier_context {
        sdk.weapon.apply_mods(api, this, &weapon_cfg, &player_cfg);
    }

    end_silent_cam(h, saved_cam);
}

pub(super) unsafe extern "C" fn detour_rocket_update(this: Object, method_info: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if INSTALLED.load(Ordering::Acquire)
        && let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk())
        && let Some((speed, gravity)) = sdk.weapon.rocket_launch_ballistics(api, &sdk.unity, this)
        && let Some(num) = sdk.weapon.rocket_weapon_num(this)
    {
        h.registry
            .lock()
            .record_rocket_ballistics(num, speed, gravity);
    }

    let _wallbang = wallbang_projectile::begin(h, this);
    if let Some(orig) = h.rocket_update_orig {
        unsafe { orig(this, method_info) };
    }
}

pub(super) unsafe extern "C" fn detour_rocket_fixed_update(
    this: Object,
    method_info: *const c_void,
) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };

    if INSTALLED.load(Ordering::Acquire)
        && let Some(sdk) = h.runtime.sdk()
        && sdk.weapon.rocket_has_pending_launch(this)
    {
        let local = h.local_player.load(Ordering::Relaxed) as Object;
        if !local.is_null() && sdk.weapon.rocket_is_owned_by(this, local) {
            aim_rocket_at_silent_target(h, this);
        }
    }

    let _wallbang = wallbang_projectile::begin(h, this);
    if let Some(orig) = h.rocket_fixed_update_orig {
        unsafe { orig(this, method_info) };
    }
}
