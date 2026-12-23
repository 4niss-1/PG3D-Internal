use super::PlayerSdk;
use crate::il2cpp::{Il2CppApi, Object};
use crate::memory;
use crate::sdk::unity::UnitySdk;

fn read_obj(base: Object, offset: Option<usize>) -> Option<Object> {
    if base.is_null() {
        return None;
    }
    let ptr = unsafe { memory::read::<usize>(base as usize + offset?) } as Object;
    (!ptr.is_null()).then_some(ptr)
}

impl PlayerSdk {
    pub(super) fn skin_component(&self, player: Object, offset: Option<usize>) -> Option<Object> {
        read_obj(read_obj(player, self.skin_name_off)?, offset)
    }

    pub fn skin_transform(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        player: Object,
    ) -> Option<Object> {
        unity.component_transform(api, read_obj(player, self.skin_name_off)?)
    }

    pub fn fps_arms(&self, player: Object) -> Option<Object> {
        self.skin_component(player, self.skin_arms_off)
    }

    pub fn control(&self, player: Object) -> Option<Object> {
        self.skin_component(player, self.control_off)
    }

    pub fn sniper_shot_impulse(&self, player: Object) -> Option<Object> {
        read_obj(self.control(player)?, self.sniper_shot_impulse_off)
    }

    pub fn is_local_sniper_shot_impulse(
        &self,
        player: Object,
        impulse: Object,
    ) -> bool {
        !impulse.is_null() && self.sniper_shot_impulse(player) == Some(impulse)
    }

    pub fn reset_sniper_shot_impulse(
        &self,
        api: &Il2CppApi,
        impulse: Object,
    ) -> bool {
        if impulse.is_null() {
            return false;
        }
        let Some(method) = self.sniper_shot_impulse_reset else {
            return false;
        };
        unsafe { api.invoke_checked(method, impulse, &mut []) }
    }

    pub fn animation_camera(&self, player: Object) -> Option<Object> {
        read_obj(self.control(player)?, self.camera_off)
    }

    pub fn character(&self, player: Object) -> Option<Object> {
        self.skin_component(player, self.character_off)
    }

    pub fn local_skin_player(&self, skin: Object) -> Option<Object> {
        if skin.is_null()
            || !unsafe { memory::read::<bool>(skin as usize + self.skin_is_mine_off?) }
        {
            return None;
        }
        read_obj(skin, self.skin_player_off)
    }

    pub fn is_player_animation(&self, animation: Object, player: Object) -> bool {
        self.skin_component(player, self.player_animation_off) == Some(animation)
    }

    pub fn model_pose_bones(&self, player: Object) -> (Option<Object>, Option<Object>) {
        let Some(wrapper) = self.skin_component(player, self.player_animation_off) else {
            return (None, None);
        };
        (
            read_obj(wrapper, self.model_root_off),
            read_obj(wrapper, self.model_head_off),
        )
    }

    pub fn weapon_points(&self, player: Object) -> Option<(Object, Object)> {
        let wrapper = self.skin_component(player, self.player_animation_off)?;
        Some((
            read_obj(wrapper, self.weapon_points_off[0])?,
            read_obj(wrapper, self.weapon_points_off[1])?,
        ))
    }

    /// Native PlayerAnimationWrapper reparents this entire rig to
    /// weaponPointNotMine for remote players, with localPosition = zero.
    pub fn held_weapon_points(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        player: Object,
    ) -> Option<(Object, Object)> {
        let rig = read_obj(self.control(player)?, self.held_rig_off)?;
        Some((
            unity.game_object_transform(api, rig)?,
            self.weapon_points(player)?.1,
        ))
    }

    pub fn model_animators(&self, player: Object) -> Vec<Object> {
        [
            (self.player_animation_off, self.player_animator_off),
            (self.third_animation_off, self.third_animator_off),
        ]
        .into_iter()
        .filter_map(|(wrapper_off, animator_off)| {
            read_obj(self.skin_component(player, wrapper_off)?, animator_off)
        })
        .collect()
    }

    pub fn model_arms_renderer(&self, player: Object) -> Option<Object> {
        read_obj(player, self.model_renderer_offsets[2])
    }

    pub fn model_renderers(&self, player: Object) -> Vec<Object> {
        self.model_renderer_offsets
            .iter()
            .filter_map(|&off| read_obj(player, off))
            .collect()
    }

    pub fn fps_renderer(&self, player: Object) -> Option<Object> {
        read_obj(player, self.fps_renderer_off)
    }

    pub fn third_person_renderers(&self, api: &Il2CppApi, player: Object) -> Vec<Object> {
        let Some(array) = self
            .skin_component(player, self.third_animation_off)
            .and_then(|anim| read_obj(anim, self.third_renderers_off))
        else {
            return Vec::new();
        };
        (0..api.array_len(array).min(256))
            .map(|i| unsafe { api.array_get_obj(array, i) })
            .filter(|renderer| !renderer.is_null())
            .collect()
    }

    pub fn skin_objects(&self, player: Object) -> Option<(Object, Object, Object)> {
        let skin = read_obj(player, self.skin_name_off)?;
        let or_null = |off| read_obj(skin, off).unwrap_or(std::ptr::null_mut());
        Some((
            or_null(self.skin_fps_obj_off),
            or_null(self.skin_body_layer_off),
            or_null(self.skin_head_obj_off),
        ))
    }
}
