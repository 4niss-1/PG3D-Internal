use super::enum_combo;
use crate::config::{AntiAimPitch, AntiAimYaw, Config};
use crate::core::constants::{SPIN_SPEED_MAX, SPIN_SPEED_MIN};
use hudhook::imgui::Ui;

pub(super) fn render_anti_aim_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Enable Anti-Aim", &mut cfg.anti_aim.enabled);
    if !cfg.anti_aim.enabled {
        return;
    }
    ui.text_disabled(if crate::game::anti_aim::network_available() {
        "Network hook active"
    } else {
        "Network hook unavailable"
    });
    ui.separator();

    enum_combo(
        ui,
        "Pitch",
        &mut cfg.anti_aim.pitch,
        &AntiAimPitch::ALL,
        AntiAimPitch::label,
    );
    enum_combo(
        ui,
        "Yaw",
        &mut cfg.anti_aim.yaw,
        &AntiAimYaw::ALL,
        AntiAimYaw::label,
    );

    if cfg.anti_aim.yaw == AntiAimYaw::Spin {
        ui.slider_config("Spin Speed", SPIN_SPEED_MIN, SPIN_SPEED_MAX)
            .display_format("%.0f deg/s")
            .build(&mut cfg.anti_aim.spin_speed);
    }
}
