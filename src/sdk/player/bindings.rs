use super::PlayerSdk;

impl PlayerSdk {
    pub(super) fn record_bindings(&self) {
        crate::core::diagnostics::record_event(|| {
            format!(
                "[sdk] player view={} shot_mask={} protection={} fire_input={} animation={} weapon_model={} network_angles={} sniper_impulse={}",
                self.rotate_view.is_some()
                    && self.pitch_view.is_some()
                    && self.control_off.is_some()
                    && self.camera_off.is_some(),
                self.bullet_mask_method.is_some(),
                self.temp_invuln_off.is_some(),
                self.gui_instance_field.is_some()
                    && self.get_component.is_some()
                    && self.fire_button_type.is_some()
                    && self.right_fire_button_off.is_some()
                    && self.set_fire_pressed.is_some()
                    && self.get_fire_pressed.is_some()
                    && self.can_fire_press.is_some(),
                self.animation_tps_mode_ptr.is_some()
                    && self.animation_fps_mode_ptr.is_some()
                    && self.animation_late_ptr.is_some()
                    && self.player_animation_off.is_some()
                    && self.animation_parameters.iter().all(Option::is_some),
                self.equipped_weapon.is_some()
                    && self.held_rig_off.is_some()
                    && self.weapon_points_off.iter().all(Option::is_some),
                self.synch_serialize_ptr.is_some()
                    && self.synch_player_off.is_some()
                    && self.synch_transform_off.is_some()
                    && self.stream_writing_off.is_some(),
                self.sniper_shot_impulse_off.is_some()
                    && self.sniper_shot_impulse_reset.is_some()
                    && self.sniper_shot_impulse_update_ptr.is_some(),
            )
        });
        crate::core::diagnostics::record_event(|| {
            format!(
                "[sdk.player.model] skin={} animation_wrapper={} animator={} head_bone={} root_bone={} body_renderers={:?} fps_renderer={} third_animation={} third_animator={} third_renderers={}",
                self.skin_name_off.is_some(),
                self.player_animation_off.is_some(),
                self.player_animator_off.is_some(),
                self.model_head_off.is_some(),
                self.model_root_off.is_some(),
                self.model_renderer_offsets.map(|offset| offset.is_some()),
                self.fps_renderer_off.is_some(),
                self.third_animation_off.is_some(),
                self.third_animator_off.is_some(),
                self.third_renderers_off.is_some(),
            )
        });
        crate::core::diagnostics::record_event(|| {
            format!(
                "[sdk.player.model_animation] parameter_offsets={:?}",
                self.animation_parameters.map(|offset| offset.is_some()),
            )
        });
    }
}
