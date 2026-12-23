//! Tournament preparation uses only the active view's normal UI handlers.
use super::{maps::reference, *};

pub(super) struct TournamentSdk {
    selector: usize,
    show_selector: Method,
    hide_selector: Method,
    random_card: usize,
    selected: usize,
    interact: usize,
    click: Method,
    leaderboard_controller: usize,
    leaderboard_panels: [usize; 2],
    leaderboard_init: usize,
    leaderboard_view: usize,
    collect_overlay: usize,
    collect: Method,
}
impl TournamentSdk {
    pub fn resolve(api: &Il2CppApi, image: Image) -> Option<Self> {
        let tournament = api.class_from_name(image, "", "GMHCustomViewTournament")?;
        let selector = api.class_from_name(image, "", "GMHTournamentSelectModeView")?;
        let card = api.class_from_name(image, "", "SelectableButton")?;
        let class = |name| api.class_from_name(image, "PGCompany.LeaderboardNewYear2023", name);
        let controller = class("GmhLeaderboardTabController")?;
        let panel = class("GmhTournamentLeaderboardTabPanel")?;
        let init = class("LeaderboardInitialize")?;
        let leaderboard = class("LeaderboardView")?;
        Some(Self {
            selector: api.field_offset(tournament, "selectModeView")?,
            show_selector: api.method_with_signature_and_kind(
                tournament,
                "U_ShowSelectModeView",
                &[],
                "System.Void",
                false,
            )?,
            hide_selector: api.method_with_signature_and_kind(
                selector,
                "Hide",
                &[],
                "System.Void",
                false,
            )?,
            random_card: api.field_offset(selector, "randomPickCard")?,
            selected: api.field_offset(card, "selected")?,
            interact: api.field_offset(card, "canInteract")?,
            click: api.method_with_signature_and_kind(
                card,
                "U_OnClick",
                &[],
                "System.Void",
                false,
            )?,
            leaderboard_controller: api.field_offset(tournament, "_leaderboardTabController")?,
            leaderboard_panels: [
                api.field_offset(controller, "_twoTabsContainer")?,
                api.field_offset(controller, "_threeTabsContainer")?,
            ],
            leaderboard_init: api.field_offset(panel, "_leaderboardInitialize")?,
            leaderboard_view: api.field_offset(init, "_leaderboardView")?,
            collect_overlay: api.field_offset(leaderboard, "_collectFirstMatchRewardOverlay")?,
            collect: api.method_with_signature_and_kind(
                leaderboard,
                "U_CollectFirstMatchReward",
                &[],
                "System.Void",
                false,
            )?,
        })
    }
    fn active(unity: &UnitySdk, api: &Il2CppApi, component: Object) -> Option<bool> {
        unity
            .component_game_object(api, component)
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go))
    }
    /// Claim only a visible first-match reward belonging to this Tournament view.
    /// A claim is pending until the normal UI removes its collect overlay.
    fn rewards_ready(&self, api: &Il2CppApi, unity: &UnitySdk, tournament: Object) -> bool {
        let Some(controller) = reference(tournament, Some(self.leaderboard_controller)) else {
            return false;
        };
        for offset in self.leaderboard_panels {
            let Some(panel) = reference(controller, Some(offset)) else {
                continue;
            };
            match Self::active(unity, api, panel) {
                Some(false) => continue,
                Some(true) => (),
                None => return false,
            }
            let Some(view) = reference(panel, Some(self.leaderboard_init))
                .and_then(|init| reference(init, Some(self.leaderboard_view)))
            else {
                return false;
            };
            let Some(overlay) = reference(view, Some(self.collect_overlay)) else {
                return false;
            };
            match unity.game_object_active_in_hierarchy(api, overlay) {
                Some(true) => {
                    unsafe {
                        api.invoke_checked(self.collect, view, &mut []);
                    }
                    return false;
                }
                Some(false) => (),
                None => return false,
            }
        }
        true
    }
    /// U_ShowSelectModeView -> randomPickCard.U_OnClick -> Hide.
    /// Random card selects both Random Mode and Random Map through the game's callback.
    pub fn prepare(&self, api: &Il2CppApi, unity: &UnitySdk, tournament: Object) -> bool {
        if Self::active(unity, api, tournament) != Some(true)
            || !self.rewards_ready(api, unity, tournament)
        {
            return false;
        }
        let Some(selector) = reference(tournament, Some(self.selector)) else {
            return false;
        };
        if Self::active(unity, api, selector) == Some(false)
            && !unsafe { api.invoke_checked(self.show_selector, tournament, &mut []) }
        {
            return false;
        }
        if Self::active(unity, api, selector) != Some(true) {
            return false;
        }
        let Some(card) = reference(selector, Some(self.random_card)) else {
            return false;
        };
        if Self::active(unity, api, card) != Some(true)
            || !unsafe { memory::read::<bool>(card as usize + self.interact) }
        {
            return false;
        }
        if !unsafe { memory::read::<bool>(card as usize + self.selected) }
            && !unsafe { api.invoke_checked(self.click, card, &mut []) }
        {
            return false;
        }
        if !unsafe { memory::read::<bool>(card as usize + self.selected) } {
            return false;
        }
        (unsafe { api.invoke_checked(self.hide_selector, selector, &mut []) })
            && Self::active(unity, api, selector) == Some(false)
    }
}
