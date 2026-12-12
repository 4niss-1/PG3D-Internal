use crate::config::Config;
use crate::core::constants::{FOV_MAX, FOV_MIN, THIRD_PERSON_MAX, THIRD_PERSON_MIN};
use hudhook::imgui::Ui;

pub(super) fn render_visuals_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("FOV Changer", &mut cfg.visuals.fov_enabled);
    if cfg.visuals.fov_enabled {
        ui.slider_config("FOV", FOV_MIN, FOV_MAX)
            .display_format("%.0f")
            .build(&mut cfg.visuals.fov);
    }

    ui.checkbox("Third Person", &mut cfg.visuals.third_person);
    if cfg.visuals.third_person {
        ui.slider_config("Camera Distance", THIRD_PERSON_MIN, THIRD_PERSON_MAX)
            .display_format("%.1fm")
            .build(&mut cfg.visuals.third_person_dist);
    }
}
