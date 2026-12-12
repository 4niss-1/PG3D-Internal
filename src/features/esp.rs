use std::time::Duration;

use hudhook::imgui::Ui;

use crate::config::{Config, EspGroup};
use crate::core::constants::colors;
use crate::game::snapshots;
use crate::ui::render::DrawUtil;

pub fn render(ui: &Ui, cfg: &Config) {
    let esp = &cfg.esp;
    if !esp.any_active() {
        return;
    }

    let snap = snapshots::snapshot_lock().read();
    if snap
        .updated_at
        .is_none_or(|t| t.elapsed() > Duration::from_millis(500))
    {
        return;
    }

    let screen = ui.io().display_size;
    let draw = DrawUtil::background(ui);

    for player in &snap.players {
        if !player.on_screen {
            continue;
        }
        let group = match player.kind {
            crate::core::target_kind::TargetKind::Pet => &esp.pets,
            crate::core::target_kind::TargetKind::Tower => &esp.towers,
            crate::core::target_kind::TargetKind::Mob => &esp.mobs,
            crate::core::target_kind::TargetKind::Player if player.is_enemy => &esp.enemies,
            _ => &esp.teammates,
        };
        render_entry(
            &draw,
            screen,
            group,
            Entry {
                top: player.box_top,
                bottom: player.box_bottom,
                tracer: player.box_bottom,
                aspect: 0.55,
                name: &player.name,
                distance: player.distance,
                health: player
                    .health_known
                    .then_some((player.health, player.max_health)),
            },
        );
    }
    for item in &snap.items {
        let group = match item.kind {
            crate::game::entities::ItemKind::Health => &esp.health_items,
            crate::game::entities::ItemKind::Armor => &esp.armor_items,
            crate::game::entities::ItemKind::Ammo => &esp.ammo_items,
            crate::game::entities::ItemKind::Weapon => &esp.weapon_items,
        };
        render_entry(
            &draw,
            screen,
            group,
            Entry {
                top: item.box_top,
                bottom: item.box_bottom,
                tracer: item.screen,
                aspect: 1.0,
                name: &item.name,
                distance: item.distance,
                health: None,
            },
        );
    }
}
struct Entry<'a> {
    top: [f32; 2],
    bottom: [f32; 2],
    tracer: [f32; 2],
    aspect: f32,
    name: &'a str,
    distance: f32,
    health: Option<(f32, f32)>,
}
fn render_entry(draw: &DrawUtil<'_>, screen: [f32; 2], group: &EspGroup, entry: Entry<'_>) {
    if !group.enabled || !entry.distance.is_finite() || entry.distance > group.max_distance {
        return;
    }
    if group.tracers {
        draw.tracer(screen, entry.tracer, group.tracer_color(), 1.0);
    }
    let h = (entry.bottom[1] - entry.top[1]).abs().clamp(8.0, 280.0);
    let w = h * entry.aspect;
    let cx = (entry.top[0] + entry.bottom[0]) * 0.5;
    let min = [cx - w * 0.5, entry.bottom[1] - h];
    let max = [cx + w * 0.5, entry.bottom[1]];
    if group.boxes {
        draw.rect(min, max, group.color, 1.2);
    }
    if group.show_health
        && let Some((health, maximum)) = entry.health
    {
        draw.health_bar(min, h, health / maximum.max(1.0));
    }
    if group.show_name && !entry.name.is_empty() {
        draw.text_outlined([min[0], min[1] - 15.0], colors::TEXT, entry.name);
    }
    if group.show_distance {
        draw.text_outlined(
            [min[0], max[1] + 2.0],
            colors::TEXT,
            &format!("{:.0}m", entry.distance),
        );
    }
}
