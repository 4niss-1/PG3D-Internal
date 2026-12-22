use super::enum_combo;
use crate::config::{self, AimKey, AimMode, AimProfile, Config, HitboxKind, WeaponCategory};
use crate::core::constants::{
    AIM_FOV_MAX, AIM_FOV_MIN, AIM_SPEED_MAX, AIM_SPEED_MIN, AUTO_FIRE_DELAY_MAX,
    AUTO_FIRE_DELAY_MIN, RAGE_MIN_DAMAGE_MAX, RAGE_MIN_DAMAGE_MIN,
};
use crate::game::snapshots;
use hudhook::imgui::Ui;
use std::sync::atomic::{AtomicUsize, Ordering};

static SELECTED_AIM_PROFILE: AtomicUsize = AtomicUsize::new(0);

pub(super) fn render_aim_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Enable Aim", &mut cfg.aim.enabled);
    if !cfg.aim.enabled {
        return;
    }

    let (active_slot, wd) = {
        let snap = snapshots::snapshot_lock().read();
        (snap.weapon_category, snap.weapon_damage)
    };
    if let Some(slot) = active_slot {
        ui.same_line();
        let tag = if cfg.aim.weapon_profiles[slot.index()].override_enabled {
            "Override"
        } else {
            "Global"
        };
        ui.text_disabled(format!("({} - {})", slot.label(), tag));
    }
    if wd.base_damage > 0.0 {
        ui.text_disabled(format!(
            "Damage: {:.0} body / {:.0} head | {}",
            wd.base_damage,
            wd.base_damage * wd.headshot_mult,
            wd.penetration.label(),
        ));
    }

    let selected_idx = render_weapon_profile_selector(ui, &cfg.aim);
    ui.separator();

    if selected_idx == 0 {
        render_aim_profile_controls(ui, &mut cfg.aim.global);
    } else if let Some(&cat) = WeaponCategory::ALL.get(selected_idx - 1) {
        render_weapon_override_controls(ui, &mut cfg.aim, cat);
    }

    ui.separator();
    ui.checkbox("Draw FOV", &mut cfg.aim.draw_fov);
    ui.checkbox("Team Check", &mut cfg.aim.team_check);
    ui.checkbox("Ignore Immune", &mut cfg.aim.ignore_immune);
}

fn render_weapon_profile_selector(ui: &Ui, aim: &config::AimConfig) -> usize {
    let mut selected_idx = SELECTED_AIM_PROFILE.load(Ordering::Relaxed);
    let preview = if selected_idx == 0 {
        "Global".to_owned()
    } else if let Some(cat) = WeaponCategory::ALL.get(selected_idx - 1) {
        if aim.weapon_profiles[cat.index()].override_enabled {
            format!("{} [Override]", cat.label())
        } else {
            format!("{} (Global)", cat.label())
        }
    } else {
        selected_idx = 0;
        "Global".to_owned()
    };

    if let Some(_combo) = ui.begin_combo("Weapon Profile", &preview) {
        if ui
            .selectable_config("Global")
            .selected(selected_idx == 0)
            .build()
        {
            selected_idx = 0;
        }
        for cat in WeaponCategory::ALL {
            let idx = cat.index() + 1;
            let label = if aim.weapon_profiles[cat.index()].override_enabled {
                format!("{} [Override]", cat.label())
            } else {
                cat.label().to_owned()
            };
            if ui
                .selectable_config(&label)
                .selected(selected_idx == idx)
                .build()
            {
                selected_idx = idx;
            }
        }
        SELECTED_AIM_PROFILE.store(selected_idx, Ordering::Relaxed);
    }
    selected_idx
}

fn render_weapon_override_controls(ui: &Ui, aim: &mut config::AimConfig, cat: WeaponCategory) {
    let was_enabled = aim.weapon_profiles[cat.index()].override_enabled;
    ui.checkbox(
        "Override Global",
        &mut aim.weapon_profiles[cat.index()].override_enabled,
    );
    ui.same_line();
    if ui.button("Copy Global") {
        aim.copy_global_to(cat);
    }

    let is_enabled = aim.weapon_profiles[cat.index()].override_enabled;
    if is_enabled && !was_enabled {
        let ov = &aim.weapon_profiles[cat.index()];
        if !ov.disable_aim
            && ov.profile.fov == AimProfile::default().fov
            && ov.profile.mode == AimMode::Legit
            && !ov.profile.silent_aim
            && !ov.profile.auto_fire
        {
            aim.copy_global_to(cat);
        }
    }

    if !is_enabled {
        ui.text_disabled("Using Global settings for this weapon slot.");
        return;
    }

    let ov = &mut aim.weapon_profiles[cat.index()];
    ui.checkbox("Disable for Slot", &mut ov.disable_aim);
    if !ov.disable_aim {
        ui.separator();
        render_aim_profile_controls(ui, &mut ov.profile);
    }
}

fn render_aim_profile_controls(ui: &Ui, profile: &mut AimProfile) {
    enum_combo(ui, "Mode", &mut profile.mode, &AimMode::ALL, AimMode::label);

    if profile.mode == AimMode::Legit {
        ui.checkbox("Auto Fire", &mut profile.auto_fire);
        ui.checkbox("Silent Aim", &mut profile.silent_aim);
    }
    if profile.is_auto_fire() {
        ui.slider_config("Fire Delay", AUTO_FIRE_DELAY_MIN, AUTO_FIRE_DELAY_MAX)
            .display_format("%.0f ms")
            .build(&mut profile.auto_fire_delay_ms);
    }
    if !profile.is_rage() {
        ui.checkbox("Visible Only", &mut profile.vis_check);
    }
    ui.checkbox("Prediction", &mut profile.prediction);
    ui.checkbox("Auto Scope", &mut profile.auto_scope);
    if let Some(_combo) = ui.begin_combo("Targets", "Select target types") {
        ui.checkbox("Players", &mut profile.targets.players);
        ui.checkbox("Pets", &mut profile.targets.pets);
        ui.checkbox("Turrets / Raid Towers", &mut profile.targets.towers);
        ui.checkbox("Campaign / Raid Mobs", &mut profile.targets.mobs);
    }

    ui.slider_config("FOV", AIM_FOV_MIN, AIM_FOV_MAX)
        .display_format("%.0f deg")
        .build(&mut profile.fov);

    if profile.is_rage() {
        ui.checkbox("Auto-Wall", &mut profile.auto_wall);
        ui.slider_config("Min Damage", RAGE_MIN_DAMAGE_MIN, RAGE_MIN_DAMAGE_MAX)
            .display_format("%.0f HP")
            .build(&mut profile.min_damage);
        if ui.is_item_hovered() {
            ui.tooltip_text(
                "If no selected hitbox can reach this threshold, use their average weapon damage.",
            );
        }
    }

    if !profile.is_silent() {
        ui.slider_config("Smoothing", AIM_SPEED_MIN, AIM_SPEED_MAX)
            .display_format("%.0f")
            .build(&mut profile.speed);
    }

    let hitbox_preview = profile.hitboxes.summary();
    if let Some(_combo) = ui.begin_combo("Hitboxes", &hitbox_preview) {
        for kind in HitboxKind::ALL {
            ui.checkbox(kind.label(), profile.hitboxes.flag_mut(kind));
        }
    }

    if profile.is_silent() {
        ui.separator();
        ui.text("Silent Aim Hitbox Weights");
        ui.text_disabled("Relative weights; 0 disables a hitbox.");
        ui.slider_config("Head Weight", 0, 100)
            .display_format("%u")
            .build(&mut profile.hitbox_weights.head);
        ui.slider_config("Chest Weight", 0, 100)
            .display_format("%u")
            .build(&mut profile.hitbox_weights.chest);
        ui.slider_config("Stomach Weight", 0, 100)
            .display_format("%u")
            .build(&mut profile.hitbox_weights.stomach);
        ui.slider_config("Legs Weight", 0, 100)
            .display_format("%u")
            .build(&mut profile.hitbox_weights.legs);
    }

    if !profile.is_auto_fire() {
        enum_combo(ui, "Aim Key", &mut profile.key, &AimKey::ALL, AimKey::label);
    }
}
