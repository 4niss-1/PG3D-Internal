use super::*;
use crate::{il2cpp::Il2CppApi, sdk::Pg3dSdk};
pub(super) fn tick(h: &HookState, api: &Il2CppApi, sdk: &Pg3dSdk, player: Object) {
    if h.action_cleanup_requested.load(Ordering::Acquire) {
        return;
    }
    let Some(actions) = sdk.actions.as_ref() else {
        return;
    };
    let weapon = sdk.player.current_weapon(player).unwrap_or(ptr::null_mut());
    let (aim, menu) = {
        let cfg = config::global().read();
        (cfg.aim.resolve(sdk.weapon.category(weapon)), cfg.menu_open)
    };
    if menu {
        return;
    }
    let recent_target = commands::silent_target()
        .is_some_and(|target| target.live_target().is_some())
        || commands::view_target()
            .is_some_and(|(_, _, at)| at.elapsed() < Duration::from_millis(120));
    let desired =
        aim.active && aim.profile.auto_scope && recent_target && actions.can_scope(weapon);
    let Some(scoped) = actions.scoped(player) else {
        return;
    };
    if !scoped {
        h.auto_scoped.store(false, Ordering::Relaxed);
    }
    if desired && !scoped {
        if actions.toggle_scope(api, player) {
            h.auto_scoped.store(true, Ordering::Relaxed);
        }
    } else if !desired && scoped && h.auto_scoped.load(Ordering::Relaxed) {
        use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
        if unsafe { GetAsyncKeyState(0x02) as u16 & 0x8000 == 0 }
            && actions.toggle_scope(api, player)
        {
            h.auto_scoped.store(false, Ordering::Relaxed);
        }
    }
}

pub(super) fn cleanup(h: &HookState) {
    if !h.action_cleanup_requested.load(Ordering::Acquire)
        || h.action_cleanup_done.load(Ordering::Acquire)
    {
        return;
    }
    if let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) {
        sdk.weapon.restore_mods(api);
        if let Some(actions) = sdk.actions.as_ref() {
            let frame = sdk.unity.frame_count(api);
            let recent = frame
                .and_then(|frame| frame.checked_sub(h.local_player_frame.load(Ordering::Relaxed)))
                .is_some_and(|age| (0..=1).contains(&age));
            let local = h.local_player.load(Ordering::Relaxed) as Object;
            if recent
                && !local.is_null()
                && h.auto_scoped.swap(false, Ordering::Relaxed)
                && actions.scoped(local) == Some(true)
            {
                actions.toggle_scope(api, local);
            }
        }
    }
    h.action_cleanup_done.store(true, Ordering::Release);
}
