mod aim;
mod anti_aim;
mod automation;
mod cosmetics;
mod esp;
mod misc;
mod player;
mod visuals;
mod weapon;
use aim::render_aim_tab;
use anti_aim::render_anti_aim_tab;
use esp::render_esp_tab;
use misc::render_misc_tab;
use player::render_player_tab;
use visuals::render_visuals_tab;
use weapon::render_weapon_tab;

use crate::config::Config;
use crate::core::constants::{MENU_POS, MENU_SIZE, PROJECT_NAME};
use crate::skin_library::SkinLibrary;
use hudhook::imgui::{Condition, TextureId, Ui};

pub fn render(
    ui: &Ui,
    cfg: &mut Config,
    skins: &mut SkinLibrary,
    preview_texture: Option<TextureId>,
) -> bool {
    let mut unload_requested = false;
    let mut opened = cfg.menu_open;

    ui.window(PROJECT_NAME)
        .opened(&mut opened)
        .size(MENU_SIZE, Condition::FirstUseEver)
        .position(MENU_POS, Condition::FirstUseEver)
        .build(|| {
            let Some(_tabs) = ui.tab_bar("tabs") else {
                return;
            };

            if let Some(_tab) = ui.tab_item("Aim") {
                render_aim_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Anti-Aim") {
                render_anti_aim_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Weapon") {
                render_weapon_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Player") {
                render_player_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Visuals") {
                render_visuals_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("ESP") {
                render_esp_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Misc") {
                unload_requested = render_misc_tab(ui, cfg);
            }
            if let Some(_tab) = ui.tab_item("Cosmetics") {
                cosmetics::render(ui, skins, preview_texture);
            }
        });

    cfg.menu_open = opened;
    unload_requested
}

fn enum_combo<T: Copy + PartialEq>(
    ui: &Ui,
    label: &str,
    current: &mut T,
    options: &[T],
    name: fn(T) -> &'static str,
) {
    if let Some(_combo) = ui.begin_combo(label, name(*current)) {
        for &opt in options {
            if ui
                .selectable_config(name(opt))
                .selected(*current == opt)
                .build()
            {
                *current = opt;
            }
        }
    }
}
