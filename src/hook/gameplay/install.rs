use super::*;

pub(super) unsafe fn try_hook<T: Copy>(
    target: Option<*mut c_void>,
    detour: *mut c_void,
) -> (usize, Option<T>) {
    let Some(ptr) = target else {
        return (0, None);
    };
    let mut orig: *mut c_void = ptr::null_mut();
    if unsafe { MH_CreateHook(ptr, detour, &mut orig) }
        .ok()
        .is_ok()
    {
        (
            ptr as usize,
            Some(unsafe { std::mem::transmute_copy(&orig) }),
        )
    } else {
        (0, None)
    }
}

pub fn ensure_installed() {
    if INSTALLED.load(Ordering::Acquire) {
        return;
    }

    let mut runtime = GameRuntime::default();
    if !runtime.ensure_initialized() {
        return;
    }

    let Some(sdk) = runtime.sdk() else {
        return;
    };

    unsafe {
        let mut hook_addrs = Vec::with_capacity(16);

        macro_rules! optional_hook {
            ($ty:ty, $target:expr, $detour:expr) => {{
                let (addr, orig) = try_hook::<$ty>($target, $detour as *const () as *mut c_void);
                if addr != 0 {
                    hook_addrs.push(addr);
                }
                orig
            }};
        }

        let Some(set_fov_orig) =
            optional_hook!(FnSetFov, Some(sdk.camera.set_fov_ptr), detour_set_fov)
        else {
            return;
        };
        let Some(player_update_orig) = optional_hook!(
            FnPlayerUpdate,
            Some(sdk.player.update_ptr),
            detour_player_update
        ) else {
            return;
        };

        let sniper_shot_impulse_update_orig = optional_hook!(
            FnPlayerUpdate,
            sdk.player.sniper_shot_impulse_update_ptr,
            detour_sniper_shot_impulse_update
        );
        let player_fixed_update_orig = optional_hook!(
            FnPlayerUpdate,
            sdk.player.fixed_update_ptr,
            detour_player_fixed_update
        );
        let shoot_rocket_orig = optional_hook!(
            FnShootRocket,
            sdk.player.shoot_rocket_ptr,
            detour_shoot_rocket
        );
        let (continuous_emission_addr, continuous_emission_original) = try_hook::<FnPlayerUpdate>(
            sdk.weapon.continuous_emission_ptr,
            multi_shot::continuous as *const () as *mut c_void,
        );
        if continuous_emission_addr != 0 {
            hook_addrs.push(continuous_emission_addr);
        }
        let (rocket_multi_shot_addr, rocket_multi_shot_original) = try_hook::<FnMoveNext>(
            sdk.weapon
                .rocket_multi_shot
                .as_ref()
                .map(|bindings| bindings.move_next_ptr),
            multi_shot::rocket_move_next as *const () as *mut c_void,
        );
        if rocket_multi_shot_addr != 0 {
            hook_addrs.push(rocket_multi_shot_addr);
        }
        let (wallbang_effect_addr, wallbang_effect_original) =
            try_hook::<wallbang_effect::FnEffectQuery>(
                sdk.weapon.wallbang_effect.as_ref().map(|b| b.query_ptr),
                wallbang_effect::query as *const () as *mut c_void,
            );
        if wallbang_effect_addr != 0 {
            hook_addrs.push(wallbang_effect_addr);
        }
        let (wallbang_obstruction_addr, wallbang_obstruction_original) =
            try_hook::<crate::sdk::weapon::FnWallbangObstruction>(
                sdk.weapon
                    .wallbang_obstruction
                    .as_ref()
                    .map(|b| b.query_ptr),
                wallbang_obstruction::query as *const () as *mut c_void,
            );
        if wallbang_obstruction_addr != 0 {
            hook_addrs.push(wallbang_obstruction_addr);
        }
        let wallbang_ballistic_fixed_update_original = optional_hook!(
            wallbang_ballistic::FnBallisticFixedUpdate,
            sdk.weapon
                .wallbang_ballistic
                .as_ref()
                .map(|b| b.fixed_update_ptr),
            wallbang_ballistic::fixed_update
        );
        let wallbang_ballistic_start_bullet_original = optional_hook!(
            wallbang_ballistic::FnBallisticStartBullet,
            sdk.weapon
                .wallbang_ballistic
                .as_ref()
                .map(|b| b.start_bullet_ptr),
            wallbang_ballistic::start_bullet
        );
        let rocket_wallbang_callback_originals = std::array::from_fn(|index| {
            optional_hook!(
                crate::sdk::weapon::wallbang_projectile::FnRocketWallbangCallback,
                sdk.weapon
                    .rocket_wallbang
                    .as_ref()
                    .and_then(|b| b.callback_ptrs[index]),
                wallbang_projectile::DETOURS[index]
            )
        });
        let mut emission_addrs = [0; EMISSION_COUNT];
        let emission_originals = std::array::from_fn(|index| {
            let (addr, original) = try_hook::<FnEmission>(
                sdk.weapon.emission_ptrs[index],
                multi_shot::DETOURS[index] as *const () as *mut c_void,
            );
            emission_addrs[index] = addr;
            if addr != 0 {
                hook_addrs.push(addr);
            }
            original
        });
        let weapon_update_orig =
            optional_hook!(FnWeaponUpdate, sdk.weapon.update_ptr, detour_weapon_update);
        let rocket_update_orig = optional_hook!(
            FnRocketUpdate,
            sdk.weapon.rocket_update_ptr,
            detour_rocket_update
        );
        let rocket_fixed_update_orig = optional_hook!(
            FnRocketUpdate,
            sdk.weapon.rocket_fixed_update_ptr,
            detour_rocket_fixed_update
        );
        let raycast_orig = optional_hook!(FnRaycast, sdk.unity.raycast_ptr, detour_raycast);
        let raycast_all_orig =
            optional_hook!(FnRaycastAll, sdk.unity.raycast_all_ptr, detour_raycast_all);
        let raycast_non_alloc_orig = optional_hook!(
            FnRaycastNonAlloc,
            sdk.unity.raycast_non_alloc_ptr,
            detour_raycast_non_alloc
        );
        let animation_tps_mode_orig = optional_hook!(
            unsafe extern "C" fn(Object, *const c_void) -> bool,
            sdk.player.animation_tps_mode_ptr,
            detour_animation_tps_mode
        );
        let animation_fps_mode_orig = optional_hook!(
            unsafe extern "C" fn(Object, *const c_void) -> bool,
            sdk.player.animation_fps_mode_ptr,
            detour_animation_fps_mode
        );
        let animation_late_orig = optional_hook!(
            FnPlayerUpdate,
            sdk.player.animation_late_ptr,
            detour_animation_late
        );
        let pre_cull_orig =
            optional_hook!(FnPlayerUpdate, sdk.camera.pre_cull_ptr, detour_pre_cull);
        let skin_late_orig = optional_hook!(
            FnPlayerUpdate,
            sdk.player.skin_late_update_ptr,
            detour_skin_late
        );
        let character_move_orig = optional_hook!(
            FnCharacterMove,
            sdk.unity.character_move_ptr,
            detour_character_move
        );

        let (synch_serialize_addr, synch_serialize_orig) = try_hook::<FnSynchSerialize>(
            sdk.player.synch_serialize_ptr,
            network::detour_synch_serialize as *const () as *mut c_void,
        );
        if synch_serialize_addr != 0 {
            hook_addrs.push(synch_serialize_addr);
        }

        let scope_sensitivity_orig = optional_hook!(
            FnScopeValue,
            sdk.scope.as_ref().and_then(|scope| scope.sensitivity_ptr),
            scope::detour_sensitivity
        );
        let hitmarker_2_orig =
            optional_hook!(FnHitmarker2, sdk.player.hitmarker_2_ptr, detour_hitmarker_2);
        let hitmarker_3_orig =
            optional_hook!(FnHitmarker3, sdk.player.hitmarker_3_ptr, detour_hitmarker_3);
        let disconnected_orig = optional_hook!(
            FnPlayerUpdate,
            sdk.automation.as_ref().and_then(|a| a.disconnected_ptr),
            connection::detour_disconnected
        );
        let connect_failed_orig = optional_hook!(
            FnConnectionFailure,
            sdk.automation.as_ref().and_then(|a| a.connect_failed_ptr),
            connection::detour_connect_failed
        );
        let connection_failed_orig = optional_hook!(
            FnConnectionFailure,
            sdk.automation
                .as_ref()
                .and_then(|a| a.connection_failed_ptr),
            connection::detour_connection_failed
        );
        let join_failed_orig = optional_hook!(
            FnJoinFailure,
            sdk.automation.as_ref().and_then(|a| a.join_failed_ptr),
            connection::detour_join_failed
        );
        let joined_orig = optional_hook!(
            FnPlayerUpdate,
            sdk.automation.as_ref().and_then(|a| a.joined_ptr),
            connection::detour_joined
        );
        let world_detours = world::detours();
        let world_originals = std::array::from_fn(|index| {
            optional_hook!(
                FnPlayerUpdate,
                sdk.world.classes[index].and_then(|class| class.update),
                world_detours[index]
            )
        });
        crate::core::diagnostics::record_event(|| {
            format!(
                "[world] observer hooks pet={} tower={} bonus-pickup={} pickup={} turret={} classic-bonus={} weapon-bonus={} fort-mob={} zombie={} campaign-bot={}",
                world_originals[0].is_some(),
                world_originals[1].is_some(),
                world_originals[2].is_some(),
                world_originals[3].is_some(),
                world_originals[4].is_some(),
                world_originals[5].is_some(),
                world_originals[6].is_some(),
                world_originals[7].is_some(),
                world_originals[8].is_some(),
                world_originals[9].is_some()
            )
        });
        let input = input_block::InputHooks::create(sdk.unity.input_hooks);
        let wallbang_dependencies = [
            Some(wallbang_effect_addr),
            Some(wallbang_obstruction_addr),
            sdk.weapon
                .wallbang_ballistic
                .as_ref()
                .map(|b| b.fixed_update_ptr as usize),
            sdk.weapon
                .wallbang_ballistic
                .as_ref()
                .map(|b| b.start_bullet_ptr as usize),
            sdk.unity.raycast_ptr.map(|p| p as usize),
            sdk.unity.raycast_all_ptr.map(|p| p as usize),
            sdk.unity.raycast_non_alloc_ptr.map(|p| p as usize),
        ];
        let wallbang_physics_resolved = sdk.unity.wallbang_physics.is_some();
        let _ = HOOKS.set(HookState {
            runtime,
            world_originals,
            hook_addrs,
            set_fov_orig,
            player_update_orig,
            sniper_shot_impulse_update_orig,
            player_fixed_update_orig,
            shoot_rocket_orig,
            emission_originals,
            wallbang_effect_original,
            wallbang_ballistic_fixed_update_original,
            wallbang_ballistic_start_bullet_original,
            wallbang_obstruction_original,
            rocket_multi_shot_original,
            rocket_wallbang_callback_originals,
            continuous_emission_original,
            synch_serialize_orig,
            weapon_update_orig,
            rocket_update_orig,
            rocket_fixed_update_orig,
            raycast_orig,
            raycast_all_orig,
            raycast_non_alloc_orig,
            animation_tps_mode_orig,
            animation_fps_mode_orig,
            animation_late_orig,
            pre_cull_orig,
            skin_late_orig,
            character_move_orig,
            scope_sensitivity_orig,
            hitmarker_2_orig,
            hitmarker_3_orig,
            disconnected_orig,
            connect_failed_orig,
            connection_failed_orig,
            join_failed_orig,
            joined_orig,
            failed_connection: AtomicUsize::new(0),
            registry: Mutex::new(PlayerRegistry::default()),
            snapshot_frame: AtomicI32::new(-1),
            started_at: Instant::now(),
            third_person_state: Mutex::new(crate::features::third_person::ThirdPerson::default()),
            local_player: AtomicUsize::new(0),
            local_player_frame: AtomicI32::new(-1),
            local_character: AtomicUsize::new(0),
            local_weapon: AtomicUsize::new(0),
            auto_fire: Mutex::new(crate::features::auto_fire::AutoFire::default()),
            automation: Mutex::new(crate::features::automation::Automation::default()),
            infinite_jump: Mutex::new(crate::features::infinite_jump::InfiniteJump::default()),
            auto_scoped: AtomicBool::new(false),
            action_cleanup_requested: AtomicBool::new(false),
            action_cleanup_done: AtomicBool::new(false),
            air_strafer: Mutex::new(crate::features::air_strafer::AirStrafer::default()),
            aa_angles: RwLock::new(None),
            jump_gate: Mutex::new(crate::features::air_strafer::JumpGate::default()),
            jitter_flip: AtomicBool::new(false),
            input,
        });

        let mut failed_hook_addrs = Vec::new();
        let mut network_enabled = false;
        let mut wallbang_effect_enabled = false;
        let mut wallbang_obstruction_enabled = false;
        let mut emission_enabled = [false; EMISSION_COUNT];
        let mut rocket_multi_shot_enabled = false;
        let mut continuous_emission_enabled = false;
        if let Some(h) = HOOKS.get() {
            for &addr in &h.hook_addrs {
                let ok = MH_EnableHook(addr as *mut c_void).ok().is_ok();
                if !ok {
                    failed_hook_addrs.push(addr);
                }
                if addr == wallbang_effect_addr && addr != 0 {
                    wallbang_effect_enabled = ok;
                }
                if addr == wallbang_obstruction_addr && addr != 0 {
                    wallbang_obstruction_enabled = ok;
                }
                if addr == rocket_multi_shot_addr && addr != 0 {
                    rocket_multi_shot_enabled = ok;
                }
                if addr == continuous_emission_addr && addr != 0 {
                    continuous_emission_enabled = ok;
                }
                for (index, emission) in emission_addrs.iter().enumerate() {
                    if addr == *emission && addr != 0 {
                        emission_enabled[index] = ok;
                    }
                }
                if addr == synch_serialize_addr && addr != 0 {
                    network_enabled = ok;
                }
            }
            h.input.enable_all();
        }
        commands::set_wallbang_available(
            wallbang_physics_resolved
                && wallbang_dependencies.iter().all(|address| {
                    address.is_some_and(|address| {
                        address != 0
                            && HOOKS.get().is_some_and(|h| h.hook_addrs.contains(&address))
                            && !failed_hook_addrs.contains(&address)
                    })
                })
                && wallbang_effect_enabled
                && wallbang_obstruction_enabled
                && emission_enabled.iter().all(|enabled| *enabled),
        );
        commands::set_multi_shot_rockets_available(rocket_multi_shot_enabled);
        commands::set_multi_shot_available(
            continuous_emission_enabled && emission_enabled.iter().all(|enabled| *enabled),
        );
        crate::core::diagnostics::record_event(|| {
            format!(
                "[hooks] weapon_update={} sniper_impulse_update={} multi_shot emissions={emission_enabled:?} rockets={rocket_multi_shot_enabled}; wallbang effect={wallbang_effect_enabled} obstruction={wallbang_obstruction_enabled}",
                weapon_update_orig.is_some(),
                sniper_shot_impulse_update_orig.is_some(),
            )
        });
        crate::game::anti_aim::set_network_available(network_enabled);
        INSTALLED.store(true, Ordering::Release);
        input_block::set_menu_open(config::global().read().menu_open);
    }
}

pub fn uninstall() -> bool {
    if !INSTALLED.load(Ordering::Acquire) {
        return ACTIVE_CALLS.load(Ordering::Acquire) == 0;
    }
    if let Some(h) = HOOKS.get() {
        h.action_cleanup_requested.store(true, Ordering::Release);
        let cleanup_deadline = Instant::now() + Duration::from_millis(500);
        while !h.action_cleanup_done.load(Ordering::Acquire) && Instant::now() < cleanup_deadline {
            std::thread::yield_now();
        }
        if !h.action_cleanup_done.load(Ordering::Acquire) {
            h.action_cleanup_requested.store(false, Ordering::Release);
            crate::core::diagnostics::record_event(|| {
                "[unload] deferred: waiting for Unity main-thread action cleanup".into()
            });
            return false;
        }
    }
    if !INSTALLED.swap(false, Ordering::AcqRel) {
        return true;
    }
    commands::set_wallbang_available(false);
    commands::set_multi_shot_available(false);
    commands::set_multi_shot_rockets_available(false);
    crate::game::hit_sound::stop();
    crate::game::anti_aim::set_network_available(false);
    set_silent_target(None);
    set_view_target(None);
    set_fire_target(false);
    if let Some(h) = HOOKS.get() {
        unsafe {
            h.input.disable_all();
            for &addr in &h.hook_addrs {
                let _ = MH_DisableHook(addr as *mut c_void).ok();
            }
        }
    }
    let deadline = Instant::now() + Duration::from_millis(250);
    while ACTIVE_CALLS.load(Ordering::Acquire) > 0 && Instant::now() < deadline {
        std::thread::yield_now();
    }
    if ACTIVE_CALLS.load(Ordering::Acquire) != 0 {
        crate::core::diagnostics::record_event(|| {
            "[unload] deferred: gameplay callbacks are still running".into()
        });
        return false;
    }
    true
}
