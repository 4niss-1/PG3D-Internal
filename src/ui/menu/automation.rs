use super::enum_combo;
use crate::config::{AutoPlayMode, AutomationConfig};
use hudhook::imgui::Ui;

pub(super) fn render_automation(ui: &Ui, automation: &mut AutomationConfig) {
    ui.text("Automation");
    ui.checkbox("Auto Respawn", &mut automation.auto_respawn);
    ui.checkbox("Auto Play", &mut automation.auto_play);
    if !automation.auto_play {
        return;
    }
    ui.indent();
    let previous_mode = automation.play_mode;
    enum_combo(
        ui,
        "Mode",
        &mut automation.play_mode,
        &AutoPlayMode::ALL,
        AutoPlayMode::label,
    );
    if previous_mode != automation.play_mode {
        automation.play_map_name.clear();
    }
    if !automation.play_mode.tournament() {
        let catalog = crate::game::automation::view().read();
        let preview = if automation.play_map_name.is_empty() {
            "Any map"
        } else {
            &automation.play_map_name
        };
        if let Some(_combo) = ui.begin_combo("Map", preview) {
            if ui
                .selectable_config("Any map")
                .selected(automation.play_map_name.is_empty())
                .build()
            {
                automation.play_map_name.clear();
            }
            if catalog.mode == Some(automation.play_mode.game_mode()) {
                for name in &catalog.maps {
                    if ui
                        .selectable_config(name)
                        .selected(automation.play_map_name == *name)
                        .build()
                    {
                        automation.play_map_name.clone_from(name);
                    }
                }
            }
        }
        if catalog.mode != Some(automation.play_mode.game_mode()) {
            ui.text_disabled("Loading maps for the selected mode...");
        }
    } else {
        ui.text_disabled("Random Mode + Map");
        ui.text_disabled("Collect available first-match reward before searching");
    }
    ui.text_disabled(crate::game::automation::view().read().status);
    ui.unindent();
}
