use super::*;

struct HandlerBinding {
    button_type: Object,
    enabled: usize,
    click: Method,
}
impl HandlerBinding {
    fn resolve(api: &Il2CppApi, game: Image) -> Option<Self> {
        let class = api.class_from_name(game, "Rilisoft", "ButtonHandler")?;
        Some(Self {
            button_type: api.reflection_type(class)?,
            enabled: api.field_offset(class, "isEnable")?,
            click: api.method_with_signature_and_kind(
                class,
                "DoClick",
                &[],
                "System.Void",
                false,
            )?,
        })
    }
}

pub(super) struct ButtonSdk {
    button_type: Object,
    get_component: Method,
    enabled: Method,
    click: Method,
    handler: Option<HandlerBinding>,
}
impl ButtonSdk {
    pub fn resolve(api: &Il2CppApi, game: Image, core: Image) -> Option<Self> {
        let button = api.class_from_name(game, "", "UIButton")?;
        let go = api.class_from_name(core, "UnityEngine", "GameObject")?;
        Some(Self {
            button_type: api.reflection_type(button)?,
            get_component: api.method_with_signature_and_kind(
                go,
                "GetComponent",
                &["System.Type"],
                "UnityEngine.Component",
                false,
            )?,
            enabled: api.method_with_signature_and_kind(
                button,
                "get_isEnabled",
                &[],
                "System.Boolean",
                false,
            )?,
            click: api.method_with_signature_and_kind(
                button,
                "OnClick",
                &[],
                "System.Void",
                false,
            )?,
            handler: HandlerBinding::resolve(api, game),
        })
    }
    fn component(&self, api: &Il2CppApi, go: Object) -> Option<(Object, bool, Method)> {
        let button = unsafe { api.invoke(self.get_component, go, &mut [self.button_type]) };
        if !button.is_null() {
            let enabled = unsafe { api.unbox::<bool>(api.invoke(self.enabled, button, &mut [])) }?;
            return Some((button, enabled, self.click));
        }
        let handler = self.handler.as_ref()?;
        let button = unsafe { api.invoke(self.get_component, go, &mut [handler.button_type]) };
        if button.is_null() {
            return None;
        }
        let enabled = unsafe { memory::read::<bool>(button as usize + handler.enabled) };
        Some((button, enabled, handler.click))
    }
    pub fn ready(&self, api: &Il2CppApi, unity: &UnitySdk, go: Object) -> Option<bool> {
        if !unity.game_object_active_in_hierarchy(api, go)? {
            return Some(false);
        }
        self.component(api, go).map(|(_, enabled, _)| enabled)
    }
    pub fn click(&self, api: &Il2CppApi, unity: &UnitySdk, go: Object) -> bool {
        if unity.game_object_active_in_hierarchy(api, go) != Some(true) {
            return false;
        }
        let Some((button, enabled, click)) = self.component(api, go) else {
            return false;
        };
        enabled && unsafe { api.invoke_checked(click, button, &mut []) }
    }
}
