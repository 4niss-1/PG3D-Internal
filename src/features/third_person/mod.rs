use std::collections::{BTreeMap, BTreeSet};

use crate::config::VisualsConfig;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;
use crate::unity::{Quat, Vec3};

mod animation;
pub use animation::AnimationView;
mod camera;
mod diagnostics;
mod pose;
mod scene;
mod visibility;
mod weapon;

#[derive(Default)]
pub struct ThirdPerson {
    owner: usize,
    camera: usize,
    camera_position: Option<Vec3>,
    camera_mask: Option<i32>,
    objects: BTreeMap<usize, bool>,
    renderers: BTreeMap<usize, (bool, i32)>,
    animators: BTreeMap<usize, (bool, i32)>,
    body_rotation: Option<(usize, Quat)>,
    behaviours: BTreeMap<usize, bool>,
    animation_frame: Option<i32>,
    weapon: usize,
    weapon_frame: Option<i32>,
    resources: crate::sdk::weapon_visual::VisualResources,
    weapon_drawn: usize,
    held_arms_drawn: usize,
    replace_arms: bool,
    hidden_weapon: BTreeSet<usize>,
}

impl ThirdPerson {
    pub fn update(
        &mut self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        cfg: &VisualsConfig,
        angles: Option<(f32, f32)>,
        rendering: bool,
    ) {
        let Some((fps, body, head)) = sdk.player.skin_objects(player) else {
            return;
        };
        let Some(camera) = sdk.camera.main_camera(api) else {
            return;
        };
        let Some(transform) = sdk.unity.component_transform(api, camera) else {
            return;
        };
        if self.owner != body as usize {
            if let Some(visual) = &sdk.weapon_visual {
                self.resources.clear(api, visual);
            }
            // A new model or camera starts a fresh capture of the scene state.
            *self = Self {
                owner: body as usize,
                camera: camera as usize,
                ..Self::default()
            };
        }
        if self.camera != camera as usize {
            self.camera = camera as usize;
            self.camera_position = None;
            self.camera_mask = None;
        }
        if !cfg.third_person && self.camera_position.is_none() && self.renderers.is_empty() {
            return;
        }
        let scene = self.capture_scene(api, sdk, player, cfg, (fps, body, head));
        if cfg.third_person {
            self.record_model(api, sdk, player, transform, &scene);
            if self.camera_position.is_none() {
                self.camera_position = sdk.unity.transform_local_position(api, transform);
                self.camera_mask = sdk.camera.mask(api, camera);
            }
            let mask = self.show_model(api, sdk, player, camera, &scene);
            let view_rotation = sdk.unity.transform_rotation(api, transform);
            self.update_motion(api, sdk, player);
            if rendering {
                self.update_pose(api, sdk, player, transform, angles);
                self.draw_weapon(api, sdk, player, camera, &scene);
            }
            if let Some(rotation) = view_rotation {
                sdk.unity.set_transform_rotation(api, transform, rotation);
            }
            sdk.camera.set_mask(api, camera, mask | 1);
            self.orbit_camera(api, sdk, player, transform, cfg);
        } else {
            self.restore_scene(api, sdk, player, camera, transform, &scene);
        }
    }
}
