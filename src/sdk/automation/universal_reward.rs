use super::{maps::reference, *};

pub(super) struct UniversalRewardSdk {
    active: Field,
    view_type: usize,
    find: Method,
    collect_buttons: usize,
    collect: Method,
}
impl UniversalRewardSdk {
    pub fn resolve(api: &Il2CppApi, game: Image, core: Image) -> Option<Self> {
        let view = api.class_from_name(game, "", "UniversalRewardView")?;
        let object = api.class_from_name(core, "UnityEngine", "Object")?;
        Some(Self {
            active: api.field_from_name(view, "丁不七且丞世一三与")?,
            view_type: api.reflection_type(view)? as usize,
            find: api.method_with_signature(object, "FindObjectOfType", &["System.Type"])?,
            collect_buttons: api.field_offset(view, "collectButton")?,
            collect: api.method_with_signature(view, "U_CollectButtonPressed", &[])?,
        })
    }
    pub fn visible(&self, api: &Il2CppApi) -> Option<bool> {
        api.static_field_bool(self.active)
    }
    pub fn claim(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        if self.visible(api) != Some(true) {
            return false;
        }
        let view =
            unsafe { api.invoke(self.find, ptr::null_mut(), &mut [self.view_type as Object]) };
        if view.is_null() {
            return false;
        }
        let active = unity
            .component_game_object(api, view)
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go));
        if active != Some(true) {
            return false;
        }
        let ready = reference(view, Some(self.collect_buttons))
            .and_then(|list| crate::sdk::collections::objects(api, list, 32))
            .is_some_and(|buttons| {
                buttons
                    .into_iter()
                    .any(|go| unity.game_object_active_in_hierarchy(api, go) == Some(true))
            });
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::ResultFlow, || {
            format!("[automation] universal-reward collect_visible={ready}")
        });
        if !ready {
            return true;
        }
        unsafe { api.invoke_checked(self.collect, view, &mut []) }
    }
}
