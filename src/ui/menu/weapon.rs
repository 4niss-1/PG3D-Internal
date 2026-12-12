use crate::config::Config;
use crate::core::constants::{MULTI_SHOT_MAX, MULTI_SHOT_MIN};
use hudhook::imgui::Ui;

pub(super) fn render_weapon_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    let mut multi_shot_count = u32::from(cfg.weapon.multi_shot_count.clamp(1, 10));
    ui.slider_config("Multi Shot", MULTI_SHOT_MIN, MULTI_SHOT_MAX)
        .display_format("%u×")
        .build(&mut multi_shot_count);
    cfg.weapon.multi_shot_count = multi_shot_count.clamp(MULTI_SHOT_MIN, MULTI_SHOT_MAX) as u8;
    ui.checkbox("Wallbang", &mut cfg.weapon.wallbang);
    ui.checkbox("No Spread", &mut cfg.weapon.no_spread);
    ui.checkbox("No Recoil", &mut cfg.weapon.no_recoil);
    ui.checkbox("Instant Charge", &mut cfg.weapon.instant_charge);
    ui.checkbox(
        "Infinite Reserve Ammo",
        &mut cfg.weapon.infinite_reserve_ammo,
    );
    ui.checkbox(
        "Instant Reload on Kill",
        &mut cfg.weapon.instant_reload_on_kill,
    );
    ui.checkbox("Criticals", &mut cfg.weapon.criticals);
    ui.checkbox("Anti-Barrier", &mut cfg.weapon.anti_barrier);
}
