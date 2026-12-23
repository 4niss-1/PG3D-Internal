use super::*;

pub(super) const DETOURS: [FnEmission; EMISSION_COUNT] =
    [normal, legacy, railgun, shocker, charged, effect, area];

fn can_repeat(h: &HookState, player: Object, weapon: Object) -> bool {
    INSTALLED.load(Ordering::Acquire)
        && !h.action_cleanup_requested.load(Ordering::Acquire)
        && !is_menu_open()
        && commands::burst_count() > 1
        && h.runtime
            .api()
            .zip(h.runtime.sdk())
            .is_some_and(|(api, sdk)| {
                sdk.player.is_local_with(api, player)
                    && !sdk.player.is_dead(api, player)
                    && sdk.weapon.ammo_in_clip(weapon).is_some_and(|ammo| ammo > 0)
                    && {
                        let category = sdk.weapon.category(weapon);
                        let aim = config::global().read().aim.resolve(category).profile;
                        aim.is_rage() || aim.is_auto_fire()
                    }
                    && sdk
                        .player
                        .equipped_weapon(api, player)
                        .or_else(|| sdk.player.current_weapon(player))
                        == Some(weapon)
            })
}

/// Re-applies weapon and player modifiers synchronously before each multi-shot shot
/// so spread/recoil accumulated by the first shot never leaks into the second bullet.
fn reapply_weapon_mods(h: &HookState, weapon: Object) {
    if weapon.is_null() {
        return;
    }
    let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) else {
        return;
    };
    let (weapon_cfg, player_cfg) = {
        let cfg = config::global().read();
        (cfg.weapon, cfg.player)
    };
    if weapon_cfg.any_active() || player_cfg.any_weapon_attr_active() {
        sdk.weapon.apply_mods(api, weapon, &weapon_cfg, &player_cfg);
    }
}

unsafe fn emit(index: usize, player: Object, weapon: Object, method: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    let Some(original) = h.emission_originals[index] else {
        return;
    };
    let enabled = !weapon.is_null() && can_repeat(h, player, weapon);
    let shot_target = commands::silent_target();
    crate::core::multi_shot::dispatch_shots(
        enabled,
        commands::burst_count(),
        || can_repeat(h, player, weapon),
        || {
            if enabled {
                reapply_weapon_mods(h, weapon);
            }
            let saved_cam = if enabled {
                begin_silent_cam_for_target(h, shot_target)
            } else {
                None
            };
            let _attack = crate::core::wallbang::AttackScope::enter(wallbang::attack_enabled(
                h, player, weapon,
            ));
            let penetration = wallbang::begin(h, player, weapon);
            unsafe { original(player, weapon, method) };
            drop(penetration);
            end_silent_cam(h, saved_cam);
        },
    );
}

macro_rules! emission_detour {
    ($name:ident, $index:expr) => {
        unsafe extern "C" fn $name(player: Object, weapon: Object, method: *const c_void) {
            unsafe { emit($index, player, weapon, method) };
        }
    };
}
emission_detour!(normal, 0);
emission_detour!(legacy, 1);
emission_detour!(railgun, 2);
emission_detour!(shocker, 3);
emission_detour!(charged, 4);
emission_detour!(effect, 5);
emission_detour!(area, 6);

pub(super) unsafe extern "C" fn rocket_move_next(iterator: Object, method: *const c_void) -> bool {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return false;
    };
    let Some(original) = h.rocket_multi_shot_original else {
        return false;
    };
    let scope = crate::core::multi_shot::EmissionScope::enter();
    let context = h
        .runtime
        .sdk()
        .and_then(|sdk| sdk.weapon.rocket_multi_shot.as_ref()?.context(iterator));
    let pair = context.and_then(|(owner, captured, state)| {
        let (api, sdk) = h.runtime.api().zip(h.runtime.sdk())?;
        let weapon = captured.or_else(|| sdk.player.equipped_weapon(api, owner))?;
        if !scope.outermost() || !can_repeat(h, owner, weapon) {
            return None;
        }
        reapply_weapon_mods(h, weapon);
        sdk.weapon
            .rocket_multi_shot
            .as_ref()?
            .begin(api, weapon, state, commands::burst_count())
    });
    let result = unsafe { original(iterator, method) };
    drop(pair);
    result
}

pub(super) unsafe extern "C" fn continuous(player: Object, method: *const c_void) {
    let _guard = CallGuard::enter();
    let Some(h) = HOOKS.get() else {
        return;
    };
    let Some(original) = h.continuous_emission_original else {
        return;
    };
    let weapon = h
        .runtime
        .sdk()
        .and_then(|sdk| sdk.player.current_weapon(player));
    let enabled = weapon.is_some_and(|weapon| can_repeat(h, player, weapon));
    let shot_target = commands::silent_target();
    crate::core::multi_shot::dispatch_shots(
        enabled,
        commands::burst_count(),
        || weapon.is_some_and(|weapon| can_repeat(h, player, weapon)),
        || {
            if enabled && let Some(weapon) = weapon {
                reapply_weapon_mods(h, weapon);
            }
            let saved_cam = if enabled {
                begin_silent_cam_for_target(h, shot_target)
            } else {
                None
            };
            let _attack = crate::core::wallbang::AttackScope::enter(
                weapon.is_some_and(|weapon| wallbang::attack_enabled(h, player, weapon)),
            );
            let penetration = weapon.and_then(|weapon| wallbang::begin(h, player, weapon));
            unsafe { original(player, method) };
            drop(penetration);
            end_silent_cam(h, saved_cam);
        },
    );
}
