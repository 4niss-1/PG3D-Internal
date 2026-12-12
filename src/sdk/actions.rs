//! Native scope bindings for Auto Scope.
use crate::il2cpp::{Il2CppApi, Image, Method, Object};
use crate::memory;

pub struct ActionsSdk {
    scoped: Option<usize>,
    zoom: Option<Method>,
    can_zoom: Option<usize>,
}
unsafe impl Send for ActionsSdk {}
unsafe impl Sync for ActionsSdk {}
impl ActionsSdk {
    pub fn resolve(api: &Il2CppApi, game: Image) -> Option<Self> {
        let player = api.class_from_name(game, "", "Player_move_c")?;
        let weapon = api.class_from_name(game, "", "WeaponSounds")?;
        Some(Self {
            scoped: api.field_offset(player, "丑世丝世丏丟丐一一"),
            zoom: api.method_from_name(player, "丁丕丗丙世三与丘丝", 2),
            can_zoom: api.field_offset(weapon, "isZooming"),
        })
    }
    pub fn scoped(&self, player: Object) -> Option<bool> {
        if player.is_null() {
            return None;
        }
        Some(unsafe { memory::read::<bool>(player as usize + self.scoped?) })
    }
    pub fn can_scope(&self, weapon: Object) -> bool {
        !weapon.is_null()
            && self
                .can_zoom
                .is_some_and(|offset| unsafe { memory::read::<bool>(weapon as usize + offset) })
    }
    /// Player_move_c::丁丕丗丙世三与丘丝(bool = false, zoom-mode = 1) -> void.
    pub fn toggle_scope(&self, api: &Il2CppApi, player: Object) -> bool {
        let Some(method) = self.zoom else {
            return false;
        };
        let mut option = false;
        let mut mode = 1_i32;
        unsafe {
            api.invoke_checked(
                method,
                player,
                &mut [
                    (&mut option as *mut bool).cast(),
                    (&mut mode as *mut i32).cast(),
                ],
            )
        }
    }
}
