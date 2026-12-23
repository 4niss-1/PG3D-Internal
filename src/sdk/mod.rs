pub mod actions;
pub mod automation;
pub mod camera;
pub mod collections;
pub mod custom_skin_request;
pub mod custom_skin_sync;
pub mod player;
pub mod scope;
pub mod unity;
pub mod weapon;
pub mod weapon_visual;
pub mod world;

use crate::il2cpp::Il2CppApi;

use automation::AutomationSdk;
use camera::CameraSdk;
use player::PlayerSdk;
use unity::UnitySdk;
use weapon::WeaponSdk;

pub struct Pg3dSdk {
    pub unity: UnitySdk,
    pub camera: CameraSdk,
    pub player: PlayerSdk,
    pub weapon: WeaponSdk,
    pub scope: Option<scope::ScopeSdk>,
    pub actions: Option<actions::ActionsSdk>,
    pub world: world::WorldSdk,
    pub automation: Option<AutomationSdk>,
    pub weapon_visual: Option<weapon_visual::WeaponVisualSdk>,
    pub custom_skin_sync: Option<custom_skin_sync::CustomSkinSyncSdk>,
}

impl Pg3dSdk {
    pub fn resolve(api: &Il2CppApi) -> Option<Self> {
        let domain = api.domain_get();
        if domain.is_null() {
            return None;
        }
        if !api.thread_attach(domain) {\n            return None;\n        }

        let core_image = api.find_image(domain, "UnityEngine.CoreModule")?;
        let game_image = api.find_image(domain, "Assembly-CSharp")?;

        let unity = UnitySdk::resolve(api, domain, core_image)?;
        let camera = CameraSdk::resolve(api, core_image)?;
        let player = PlayerSdk::resolve(api, game_image)?;
        let weapon = WeaponSdk::resolve(api, game_image)?;
        let weapon_visual = weapon_visual::WeaponVisualSdk::resolve(api, core_image);
        if let Some(visual) = weapon_visual.as_ref() {
            visual.record_bindings();
        } else {
            crate::core::diagnostics::record_event(|| {
                "[sdk.weapon_visual] unavailable: required Unity rendering binding unresolved"
                    .into()
            });
        }

        Some(Self {
            world: world::WorldSdk::resolve(api, game_image),
            actions: actions::ActionsSdk::resolve(api, game_image),
            scope: scope::ScopeSdk::resolve(api, game_image),
            weapon_visual,
            automation: AutomationSdk::resolve(api, game_image, core_image),
            custom_skin_sync: custom_skin_sync::CustomSkinSyncSdk::resolve(api, game_image),
            unity,
            camera,
            player,
            weapon,
        })
    }
}
