use super::{buttons::ButtonSdk, maps::reference, *};
use crate::core::results::{ResultStep, ResultUi};

pub(super) struct ResultsSdk {
    buttons: ButtonSdk,
    advance: usize,
    accept: usize,
    continue_button: usize,
    reward_window: usize,
    tournament: usize,
    tournament_continue: usize,
}
impl ResultsSdk {
    pub fn resolve(api: &Il2CppApi, game: Image, core: Image) -> Option<Self> {
        let class = api.class_from_name(game, "", "NetworkStartTableNGUIController")?;
        let tournament =
            api.class_from_name(game, "PGCompany.GameModeHub", "TournamentResultsView")?;
        Some(Self {
            buttons: ButtonSdk::resolve(api, game, core)?,
            advance: api.field_offset(class, "rewardFullScreenButton")?,
            tournament: api.field_offset(class, "gmhTournamentResults")?,
            tournament_continue: api.field_offset(tournament, "_continueButton")?,
            accept: api.field_offset(class, "OkNoAdsButton")?,
            continue_button: api.field_offset(class, "Continue_GoToLobbyButton")?,
            reward_window: api.field_offset(class, "<丗世东丄一丝不丟东>k__BackingField")?,
        })
    }
    pub fn step(&self, api: &Il2CppApi, unity: &UnitySdk, window: Object) -> ResultStep {
        let tournament_continue = reference(window, Some(self.tournament))
            .and_then(|view| unity.component_game_object(api, view))
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go))
            .filter(|active| *active)
            .map(|_| {
                self.tournament_button(api, unity, window)
                    .is_some_and(|go| self.buttons.ready(api, unity, go) == Some(true))
            });
        let visible = |offset| match reference(window, Some(offset)) {
            Some(go) => unity.game_object_active_in_hierarchy(api, go),
            None => Some(false),
        };
        let reward_window = self.reward_visible(api, unity, window);
        let ui = ResultUi {
            advance: visible(self.advance),
            accept: visible(self.accept),
            continue_ready: reference(window, Some(self.continue_button))
                .and_then(|go| self.buttons.ready(api, unity, go)),
            reward_window,
            tournament_continue,
        };
        let step = ui.step();
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::ResultFlow, || {
            format!("[automation] results step={step:?} ui={ui:?}")
        });
        step
    }
    pub fn reward_visible(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        window: Object,
    ) -> Option<bool> {
        match reference(window, Some(self.reward_window)) {
            Some(component) => unity
                .component_game_object(api, component)
                .and_then(|go| unity.game_object_active_in_hierarchy(api, go)),
            None => Some(false),
        }
    }
    fn tournament_button(
        &self,
        api: &Il2CppApi,
        unity: &UnitySdk,
        window: Object,
    ) -> Option<Object> {
        let view = reference(window, Some(self.tournament))?;
        let button = reference(view, Some(self.tournament_continue))?;
        unity.component_game_object(api, button)
    }
    pub fn advance_tournament(&self, api: &Il2CppApi, unity: &UnitySdk, window: Object) -> bool {
        self.tournament_button(api, unity, window)
            .is_some_and(|go| self.buttons.click(api, unity, go))
    }
    pub fn advance(&self, api: &Il2CppApi, unity: &UnitySdk, window: Object) -> bool {
        reference(window, Some(self.advance)).is_some_and(|go| self.buttons.click(api, unity, go))
    }
    pub fn accept(&self, api: &Il2CppApi, unity: &UnitySdk, window: Object) -> bool {
        reference(window, Some(self.accept)).is_some_and(|go| self.buttons.click(api, unity, go))
    }
}
