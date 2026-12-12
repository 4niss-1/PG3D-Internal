use crate::config::Config;
use crate::core::constants::{ESP_DIST_MAX, ESP_DIST_MIN};
use hudhook::imgui::Ui;
use std::sync::atomic::{AtomicUsize, Ordering};

static SELECTED_ESP_CATEGORY: AtomicUsize = AtomicUsize::new(0);

pub(super) fn render_esp_tab(ui: &Ui, cfg: &mut Config) {
    use crate::config::EspConfig;
    let mut selected = SELECTED_ESP_CATEGORY
        .load(Ordering::Relaxed)
        .min(EspConfig::LABELS.len() - 1);
    ui.combo_simple_string("Category", &mut selected, &EspConfig::LABELS);
    SELECTED_ESP_CATEGORY.store(selected, Ordering::Relaxed);
    let group = cfg.esp.groups_mut().into_iter().nth(selected).unwrap();
    ui.checkbox("Enabled", &mut group.enabled);
    ui.color_edit4("Color", &mut group.color);
    ui.separator();
    ui.checkbox("Boxes", &mut group.boxes);
    ui.checkbox("Names", &mut group.show_name);
    ui.checkbox("Health Bar (when available)", &mut group.show_health);
    ui.checkbox("Distance", &mut group.show_distance);
    ui.checkbox("Tracers", &mut group.tracers);
    ui.slider_config("Max Distance", ESP_DIST_MIN, ESP_DIST_MAX)
        .display_format("%.0fm")
        .build(&mut group.max_distance);
}
