use crate::config::Config;
use crate::core::constants::{AIR_SPEED_MAX, AIR_SPEED_MIN};
use hudhook::imgui::Ui;

pub(super) fn render_player_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Air Strafe", &mut cfg.player.air_strafe);
    if cfg.player.air_strafe {
        ui.slider_config("Air Speed", AIR_SPEED_MIN, AIR_SPEED_MAX)
            .display_format("%.1f")
            .build(&mut cfg.player.air_speed);
    }
    ui.checkbox("Double Jump", &mut cfg.player.double_jump);
    ui.checkbox("Infinite Jump", &mut cfg.player.infinite_jump);
    ui.separator();
    ui.checkbox("Anti-Headshot", &mut cfg.player.anti_headshot);
    ui.checkbox("Status Immunities", &mut cfg.player.immunities);
}
