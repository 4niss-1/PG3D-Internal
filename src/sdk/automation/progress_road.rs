use super::{maps::reference, *};
use crate::core::progression::{ProgressionStep, progression_step};

pub(super) struct ProgressRoadSdk {
    instance: Field,
    animating: Method,
    current: Method,
    target: Method,
    info: usize,
    close_info: Method,
    back: Method,
}
impl ProgressRoadSdk {
    pub fn resolve(api: &Il2CppApi, game: Image) -> Option<Self> {
        let class = api.class_from_name(game, "", "ProgressRoadView")?;
        let info = api.class_from_name(game, "", "ProgressRoadPointInfoView")?;
        Some(Self {
            instance: api.field_from_name(class, "<丛三七七丛世世丆丏>k__BackingField")?,
            animating: api.method_with_signature(class, "get_AnimationInProgress", &[])?,
            current: api.method_with_signature(class, "get_AnimatedProgress", &[])?,
            target: api.method_with_signature(class, "get_TargetedViewProgress", &[])?,
            info: api.field_offset(class, "pointInfoView")?,
            close_info: api.method_with_signature(info, "Hide", &[])?,
            back: api.method_with_signature(class, "U_Back", &[])?,
        })
    }
    fn window(&self, api: &Il2CppApi, unity: &UnitySdk) -> Option<Object> {
        let view = api.static_field_object(self.instance)?;
        let go = unity.component_game_object(api, view)?;
        (unity.game_object_active_in_hierarchy(api, go) == Some(true)).then_some(view)
    }
    pub fn visible(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        self.window(api, unity).is_some()
    }
    pub fn advance(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        let Some(view) = self.window(api, unity) else {
            return false;
        };
        let info = reference(view, Some(self.info));
        let info_visible = match info {
            Some(info) => unity
                .component_game_object(api, info)
                .and_then(|go| unity.game_object_active_in_hierarchy(api, go)),
            None => Some(false),
        };
        let animating = unsafe { api.unbox::<bool>(api.invoke(self.animating, view, &mut [])) };
        let current = unsafe { api.unbox::<i32>(api.invoke(self.current, view, &mut [])) };
        let target = unsafe { api.unbox::<i32>(api.invoke(self.target, view, &mut [])) };
        let step = progression_step(info_visible, animating, current, target);
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::ResultFlow, || {
            format!(
                "[automation] progress-road step={step:?} info={info_visible:?} animating={animating:?} current={current:?} target={target:?}"
            )
        });
        match step {
            ProgressionStep::Wait => true,
            ProgressionStep::CloseInfo => info
                .is_some_and(|info| unsafe { api.invoke_checked(self.close_info, info, &mut []) }),
            ProgressionStep::CloseRoad => unsafe { api.invoke_checked(self.back, view, &mut []) },
        }
    }
}
