use super::automation::render_automation;
use super::enum_combo;
use crate::config::{self, Config, HitSoundKind};
use crate::game::hit_sound;
use hudhook::imgui::Ui;

pub(super) fn render_misc_tab(ui: &Ui, cfg: &mut Config) -> bool {
    ui.spacing();
    ui.checkbox("Watermark", &mut cfg.misc.watermark);
    ui.checkbox(
        "No Scope Sensitivity Reduction",
        &mut cfg.misc.no_scope_sensitivity_reduction,
    );
    ui.separator();
    ui.checkbox("Hit Sound", &mut cfg.misc.hit_sound.enabled);
    if cfg.misc.hit_sound.enabled {
        enum_combo(
            ui,
            "Sound",
            &mut cfg.misc.hit_sound.sound,
            &HitSoundKind::ALL,
            HitSoundKind::label,
        );
        let mut pct = (cfg.misc.hit_sound.volume * 100.0).clamp(0.0, 100.0);
        if ui
            .slider_config("Volume", 0.0, 100.0)
            .display_format("%.0f%%")
            .build(&mut pct)
        {
            cfg.misc.hit_sound.volume = pct / 100.0;
        }
        if ui.button("Test Hit Sound") {
            hit_sound::play_test(cfg.misc.hit_sound.sound, cfg.misc.hit_sound.volume);
        }
    }
    ui.separator();
    render_automation(ui, &mut cfg.misc.automation);
    ui.separator();
    if ui.button("Save Settings") {
        config::save(cfg);
    }
    ui.same_line();
    if ui.button("Load Settings") {
        config::reload_into(cfg);
    }
    ui.spacing();
    ui.button("Unload")
}
