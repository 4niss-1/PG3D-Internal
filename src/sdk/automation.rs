//! Respawn and hub bindings. See ../PG3D-SDK/references/index.h for dump declarations.
//! All calls and borrowed Object values are confined to Unity's main thread.
mod buttons;
mod input;
mod maps;
mod match_table;
mod matchmaking;
mod navigation;
mod progress_road;
mod progression;
mod respawn;
mod result_exit;
mod results;
mod tournament;
mod universal_reward;

use std::ffi::c_void;
use std::ptr;

use crate::il2cpp::{Class, Field, Il2CppApi, Image, Method, Object};
use crate::memory;
use crate::sdk::unity::UnitySdk;

pub struct AutomationSdk {
    progression: Option<progression::ProgressionSdk>,
    navigation: Option<navigation::NavigationSdk>,
    input_instance: Option<Field>,
    input_current: Option<usize>,
    input_previous: Option<usize>,
    input_restore_previous: Option<Method>,
    input_flush: Option<Method>,
    gui_instance: Option<Field>,
    pause_panel: Option<usize>,
    respawn_instance: Option<Field>,
    respawn_is_shown: Option<Method>,
    respawn_can_close: Option<Method>,
    respawn_go_battle: Option<Method>,
    in_match: Option<Field>,
    hub_instance: Option<Field>,
    lobby_instance: Option<Field>,
    lobby_open_hub: Option<Method>,
    result_instance: Option<Field>,
    result_finished: Option<usize>,
    result_tournament: Option<usize>,
    result_start: Option<usize>,
    result_end_panels: [Option<usize>; 3],
    result_leave: Option<Method>,
    result_controls: Option<results::ResultsSdk>,
    pub disconnected_ptr: Option<*mut c_void>,
    pub connect_failed_ptr: Option<*mut c_void>,
    pub connection_failed_ptr: Option<*mut c_void>,
    pub join_failed_ptr: Option<*mut c_void>,
    pub joined_ptr: Option<*mut c_void>,
    connection_instance: Option<Field>,
    reconnect_interface: Option<usize>,
    connection_cancel: Option<Method>,
    hub_selector: Option<usize>,
    map_selector: Option<usize>,
    map_tabs: Option<usize>,
    map_models: Option<usize>,
    map_mode: Option<usize>,
    map_mode_id: Option<usize>,
    map_model: Option<Method>,
    map_name: Option<Method>,
    map_click: Option<Method>,
}

unsafe impl Send for AutomationSdk {}
unsafe impl Sync for AutomationSdk {}

impl AutomationSdk {
    pub fn resolve(api: &Il2CppApi, game_image: Image, _core_image: Image) -> Option<Self> {
        let class = |ns: &str, name: &str| api.class_from_name(game_image, ns, name);
        let method = |cls: Option<Class>, name: &str, args: i32| {
            cls.and_then(|c| api.method_from_name(c, name, args))
        };
        let field = |cls: Option<Class>, name: &str| cls.and_then(|c| api.field_from_name(c, name));

        let input_cls = class("PGCompany", "GamepadCoreController");
        let gui_cls = class("", "InGameGUI");
        let respawn_cls = class("", "RespawnWindow");
        let controller_cls = class("", "GameController");
        let hub_cls = class("PGCompany.GameModeHub", "GMHMainView");
        let lobby_cls = class("", "MainMenuController");
        let result_cls = class("", "NetworkStartTableNGUIController");
        let connection_cls = class("", "InGameConnection");
        let selectors_cls = class("PGCompany.GameModeHub", "GMHModeMapSelector");
        let map_selector_cls = class("PGCompany.GameModeHub", "GMHMapSelector");
        let tab_cls = class("PGCompany.GameModeHub", "GMHMapTab");
        let map_cls = class("PGCompany.GameModeHub", "丒下一世丗丕与丅万");
        let offset = |cls: Option<Class>, name: &str| cls.and_then(|c| api.field_offset(c, name));

        Some(Self {
            progression: progression::ProgressionSdk::resolve(api, game_image, _core_image),
            navigation: navigation::NavigationSdk::resolve(api, game_image, _core_image),
            input_instance: field(input_cls, "<丛三七七丛世世丆丏>k__BackingField"),
            input_current: offset(input_cls, "<丄专东丗与业专丛丙>k__BackingField"),
            input_previous: offset(input_cls, "下丘丝一丄丒丈上丙"),
            input_restore_previous: input_cls
                .and_then(|c| api.method_with_signature(c, "丁三丘且丂丄丌丐丕", &[])),
            input_flush: input_cls.and_then(|c| {
                api.method_with_signature(c, "丁丛专万丏丈丂丘专", &["System.Boolean"])
            }),
            gui_instance: field(gui_cls, "丙丙丏丄丞万上一上"),
            pause_panel: offset(gui_cls, "pausePanel"),
            lobby_instance: field(lobby_cls, "丘下一丐丕丑与东丝"),
            lobby_open_hub: method(lobby_cls, "GoToGameModeHub", 3),
            result_instance: field(result_cls, "丘下一丐丕丑与东丝"),
            result_finished: offset(result_cls, "finishedInterface"),
            result_tournament: offset(result_cls, "gmhTournamentResults"),
            result_start: offset(result_cls, "startInterfacePanel"),
            result_end_panels: [
                "endInterfacePanel",
                "siegeEndInterfacePanel",
                "dungeonsEndInterfacePanel",
            ]
            .map(|name| offset(result_cls, name)),
            result_leave: method(result_cls, "HandleContinue_GoToLobbyButton", 0),
            result_controls: results::ResultsSdk::resolve(api, game_image, _core_image),
            disconnected_ptr: method(connection_cls, "OnDisconnectedFromPhoton", 0)
                .and_then(|m| api.method_pointer(m)),
            connect_failed_ptr: method(connection_cls, "OnFailedToConnectToPhoton", 1)
                .and_then(|m| api.method_pointer(m)),
            connection_failed_ptr: method(connection_cls, "OnConnectionFail", 1)
                .and_then(|m| api.method_pointer(m)),
            join_failed_ptr: method(connection_cls, "OnPhotonJoinRoomFailed", 1)
                .and_then(|m| api.method_pointer(m)),
            joined_ptr: method(connection_cls, "OnJoinedRoom", 0)
                .and_then(|m| api.method_pointer(m)),
            connection_instance: field(controller_cls, "业万七丘丛七丕且丆"),
            reconnect_interface: offset(connection_cls, "reconnectInterface"),
            connection_cancel: method(connection_cls, "OnCancelButtonClick", 0),
            hub_selector: offset(hub_cls, "modeMapSelector"),
            map_selector: offset(selectors_cls, "丌丛丟丈丘万丅丟丟"),
            map_tabs: offset(map_selector_cls, "不丛世丆不丑丐万丂"),
            map_models: offset(map_selector_cls, "丈丏丄东丄丆丗丙不"),
            map_mode: offset(map_selector_cls, "丏丁丑丄丞与丕一丂"),
            map_mode_id: offset(
                class("PGCompany.GameModeHub", "三丅丈业丁专丟丟丄"),
                "万丟不丌丁丒业丛丗",
            ),
            map_model: method(tab_cls, "丙万且丆丞丟丑丗丝", 0),
            map_name: method(map_cls, "丐丁业丕丄丏三丈丆", 0),
            map_click: method(tab_cls, "OnClick", 0),
            respawn_instance: field(respawn_cls, "丛丗丝丌丒专丘丏丂"),
            respawn_is_shown: method(respawn_cls, "get_isShown", 0),
            respawn_can_close: method(respawn_cls, "get_isCanClose", 0),
            respawn_go_battle: method(respawn_cls, "OnBtnGoBattleClick", 0),
            in_match: field(controller_cls, "mode"),
            hub_instance: field(hub_cls, "上业三三专丝世业世"),
        })
    }

    pub fn play_binding_error(&self) -> Option<&'static str> {
        if self.lobby_instance.is_none() || self.lobby_open_hub.is_none() {
            Some("Auto Play unavailable: main-menu bindings")
        } else if self.hub_instance.is_none() || self.navigation.is_none() {
            Some("Auto Play unavailable: mode-hub bindings")
        } else if self.result_instance.is_none() || self.result_controls.is_none() {
            Some("Auto Play unavailable: match-reward bindings")
        } else if self.progression.is_none() {
            Some("Auto Play unavailable: progression-reward bindings")
        } else {
            None
        }
    }

    pub fn in_match(&self, api: &Il2CppApi) -> bool {
        self.in_match
            .and_then(|field| api.static_field_object(field))
            .is_some()
    }

    pub fn hub_window(&self, api: &Il2CppApi) -> Option<Object> {
        self.hub_instance
            .and_then(|field| api.static_field_object(field))
    }

    pub fn hub_visible(&self, unity: &UnitySdk, api: &Il2CppApi, hub: Object) -> bool {
        unity
            .component_game_object(api, hub)
            .and_then(|go| unity.game_object_active_in_hierarchy(api, go))
            .unwrap_or(false)
    }

    pub fn select_mode(&self, api: &Il2CppApi, unity: &UnitySdk, hub: Object, mode: i32) -> bool {
        self.navigation
            .as_ref()
            .is_some_and(|navigation| navigation.select_mode(api, unity, hub, mode))
    }
    pub fn start_battle(&self, api: &Il2CppApi, unity: &UnitySdk, hub: Object) -> bool {
        self.navigation
            .as_ref()
            .is_some_and(|navigation| navigation.battle(api, unity, hub, false))
    }
    pub fn prepare_tournament(&self, api: &Il2CppApi, unity: &UnitySdk, hub: Object) -> bool {
        self.navigation
            .as_ref()
            .is_some_and(|navigation| navigation.prepare_tournament(api, unity, hub))
    }
    pub fn start_tournament(&self, api: &Il2CppApi, unity: &UnitySdk, hub: Object) -> bool {
        self.navigation
            .as_ref()
            .is_some_and(|navigation| navigation.battle(api, unity, hub, true))
    }
}
