use super::ThirdPerson;
use crate::config::VisualsConfig;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;
use std::collections::BTreeSet;
pub(super) struct Scene {
    pub body_renderers: BTreeSet<usize>,
    pub weapon_renderers: Vec<Object>,
    pub weapon_arms: Vec<Object>,
    pub all_renderers: BTreeSet<usize>,
    pub active_objects: BTreeSet<usize>,
}

impl ThirdPerson {
    pub(super) fn capture_scene(
        &mut self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        cfg: &VisualsConfig,
        objects: (Object, Object, Object),
    ) -> Scene {
        let (fps, body, head) = objects;
        let body_renderers: BTreeSet<usize> = sdk
            .unity
            .renderers(api, body)
            .into_iter()
            .chain(sdk.unity.renderers(api, head))
            .chain(sdk.player.third_person_renderers(api, player))
            .chain(sdk.player.model_renderers(player))
            .map(|obj| obj as usize)
            .collect();
        let skin_textures: BTreeSet<usize> = sdk
            .player
            .fps_renderer(player)
            .into_iter()
            .chain(sdk.player.model_arms_renderer(player))
            .flat_map(|renderer| sdk.unity.renderer_textures(api, renderer))
            .filter(|texture| *texture != 0)
            .collect();
        let equipped = sdk.player.equipped_weapon(api, player);
        // The native getter caches its array. Query the current hierarchy too,
        // so newly activated/spawned weapon effects enter the same visual path.
        let weapon_renderers: Vec<Object> = equipped
            .into_iter()
            .flat_map(|weapon| {
                sdk.weapon.renderers(api, weapon).into_iter().chain(
                    sdk.unity
                        .component_game_object(api, weapon)
                        .into_iter()
                        .flat_map(|object| sdk.unity.renderers(api, object)),
                )
            })
            .map(|r| r as usize)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .take(256)
            .map(|r| r as Object)
            .collect();
        if self.weapon != equipped.unwrap_or(std::ptr::null_mut()) as usize || !cfg.third_person {
            if let Some(visual) = &sdk.weapon_visual {
                self.resources.clear(api, visual);
            }
            self.weapon = equipped.unwrap_or(std::ptr::null_mut()) as usize;
            self.weapon_frame = None;
            self.weapon_drawn = 0;
            self.held_arms_drawn = 0;
            self.replace_arms = false;
            self.hidden_weapon.clear();
        }
        let weapon_arms: Vec<Object> = weapon_renderers
            .iter()
            .copied()
            .filter(|renderer| !body_renderers.contains(&(*renderer as usize)))
            .filter(|renderer| {
                crate::features::view_model::is_skin_only(
                    &sdk.unity.renderer_textures(api, *renderer),
                    &skin_textures,
                )
            })
            .collect();
        let all_renderers: BTreeSet<usize> = sdk
            .unity
            .renderers(api, fps)
            .into_iter()
            .chain(
                sdk.player
                    .fps_arms(player)
                    .into_iter()
                    .flat_map(|arms| sdk.unity.renderers(api, arms)),
            )
            .chain(sdk.player.fps_renderer(player))
            .chain(weapon_renderers.iter().copied())
            .map(|obj| obj as usize)
            .chain(body_renderers.iter().copied())
            .collect();

        let active_objects: BTreeSet<usize> =
            if let Some(root) = sdk.player.skin_transform(api, &sdk.unity, player) {
                [body, head]
                    .into_iter()
                    .chain(
                        sdk.player
                            .model_renderers(player)
                            .into_iter()
                            .filter_map(|renderer| sdk.unity.component_game_object(api, renderer)),
                    )
                    .filter(|object| !object.is_null())
                    .flat_map(|object| sdk.unity.model_ancestors(api, object, root))
                    .map(|object| object as usize)
                    .collect()
            } else {
                BTreeSet::new()
            };

        Scene {
            body_renderers,
            weapon_renderers,
            weapon_arms,
            all_renderers,
            active_objects,
        }
    }
}
