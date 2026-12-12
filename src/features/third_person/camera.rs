use super::ThirdPerson;
use crate::config::VisualsConfig;
use crate::il2cpp::{Il2CppApi, Object};
use crate::sdk::Pg3dSdk;
use crate::unity::Vec3;

impl ThirdPerson {
    pub(super) fn orbit_camera(
        &self,
        api: &Il2CppApi,
        sdk: &Pg3dSdk,
        player: Object,
        transform: Object,
        cfg: &VisualsConfig,
    ) {
        if let (Some(position), Some(rotation)) = (
            sdk.unity.component_position(api, player),
            sdk.unity.transform_rotation(api, transform),
        ) {
            let forward = rotation.forward();
            let pivot = position.add_y(1.6);
            let right = Vec3 {
                x: forward.z,
                y: 0.0,
                z: -forward.x,
            }
            .normalize()
            .unwrap_or_default();
            sdk.unity.set_transform_position(
                api,
                transform,
                pivot
                    .sub(forward.scale(cfg.third_person_dist.clamp(1.5, 8.0)))
                    .add(right.scale(0.4)),
            );
        }
    }
}
