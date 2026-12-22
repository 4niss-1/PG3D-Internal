mod geometry;
mod hitbox_selection;
use geometry::{angle_between_deg, angular_fov_to_screen_radius};

use std::time::Duration;

use hudhook::imgui::Ui;
use hudhook::windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_LMENU, VK_LSHIFT, VK_RBUTTON,
};

use crate::config::{AimKey, Config, HitboxKind, HitboxWeights};
use crate::core::constants::colors;
use crate::core::damage::{RageScore, accepts_rage_hit};
use crate::game::commands::{self, AimPoint, SilentTarget};
use crate::game::prediction;
use crate::game::snapshots;
use crate::ui::render::DrawUtil;

const AUTO_FIRE_ANGLE_TOLERANCE_DEG: f32 = 1.5;
const MAX_SUBFRAME_COMP_SECS: f32 = 0.05;

#[derive(Clone, Copy)]
struct AimCandidate {
    score: RageScore,
    screen_pt: Option<[f32; 2]>,
    point: AimPoint,
    recommended_shots: usize,
}

impl AimCandidate {
    fn is_better_than(&self, other: &Self, is_rage: bool) -> bool {
        if is_rage {
            self.score.is_better_than(other.score)
        } else {
            self.score.hitbox_rank < other.score.hitbox_rank
                || (self.score.hitbox_rank == other.score.hitbox_rank
                    && self.score.angle_deg < other.score.angle_deg)
        }
    }
}

#[derive(Clone, Copy)]
struct PlayerCandidates {
    representative: AimCandidate,
    hitboxes: [Option<AimCandidate>; 4],
}

impl PlayerCandidates {
    fn is_better_than(&self, other: &Self, is_rage: bool) -> bool {
        self.representative
            .is_better_than(&other.representative, is_rage)
    }

    fn choose_weighted(&self, weights: HitboxWeights) -> Option<AimCandidate> {
        let eligible = std::array::from_fn(|index| self.hitboxes[index].is_some());
        let weight_values =
            std::array::from_fn(|index| weights.weight(HitboxKind::ALL[index]));
        let index = hitbox_selection::choose_weighted(weight_values, eligible)?;
        self.hitboxes[index]
    }
}

#[derive(Default)]
pub struct Aimbot;

impl Aimbot {
    pub fn render_and_tick(&mut self, ui: &Ui, cfg: &Config) {
        if !cfg.aim.enabled {
            crate::core::diagnostics::record(
                crate::core::diagnostics::DiagChannel::AimRender,
                || "[aim.render] skip=disabled".into(),
            );
            self.reset();
            commands::set_burst_count(1);
            commands::set_silent_target(None);
            return;
        }

        let screen = ui.io().display_size;
        let center = [screen[0] * 0.5, screen[1] * 0.5];

        let snap = snapshots::snapshot_lock().read();
        let resolved = cfg.aim.resolve(snap.weapon_category);
        if !resolved.active {
            crate::core::diagnostics::record(
                crate::core::diagnostics::DiagChannel::AimRender,
                || {
                    format!(
                        "[aim.render] skip=inactive category_present={} players={} updated={}",
                        snap.weapon_category.is_some(),
                        snap.players.len(),
                        snap.updated_at.is_some(),
                    )
                },
            );
            self.reset();
            commands::set_burst_count(1);
            commands::set_silent_target(None);
            return;
        }
        let aim = resolved.profile;
        let is_silent = aim.is_silent();
        let is_auto_fire = aim.is_auto_fire();
        let key_active = is_key_active(aim.key);
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::AimRender, || {
            format!(
                "[aim.render] active=true menu_open={} silent={} auto_fire={} key_active={} category_present={} players={} updated={}",
                cfg.menu_open,
                is_silent,
                is_auto_fire,
                key_active,
                snap.weapon_category.is_some(),
                snap.players.len(),
                snap.updated_at.is_some(),
            )
        });

        let cam_fov_deg = if snap.cam_fov_deg > 5.0 {
            snap.cam_fov_deg
        } else {
            60.0
        };

        if resolved.draw_fov
            && let Some(radius_px) = angular_fov_to_screen_radius(aim.fov, cam_fov_deg, screen[1])
            && radius_px < screen[0] * 1.5
        {
            DrawUtil::background(ui).circle(center, radius_px, colors::AIM_FOV, 1.0);
        }

        if cfg.menu_open || !(is_auto_fire || key_active) {
            self.reset();
            commands::set_burst_count(1);
            commands::set_silent_target(None);
            return;
        }

        let Some(updated_at) = snap.updated_at else {
            self.reset();
            commands::set_burst_count(1);
            commands::set_silent_target(None);
            return;
        };
        let snap_age = updated_at.elapsed();
        if snap_age > Duration::from_millis(100) {
            self.reset();
            commands::set_burst_count(1);
            commands::set_silent_target(None);
            return;
        }
        let comp_secs = snap_age.as_secs_f32().min(MAX_SUBFRAME_COMP_SECS);

        let is_rage = aim.is_rage();
        let vis_check = aim.effective_vis_check();
        let max_fov = aim.fov.clamp(1.0, 180.0);
        let mut best: Option<PlayerCandidates> = None;
        let mut second_best: Option<PlayerCandidates> = None;
        let mut eligible_candidates = 0usize;

        for player in &snap.players {
            if !aim.targets.allows(player.kind) {
                continue;
            }
            if resolved.team_check && !player.is_enemy {
                continue;
            }
            if resolved.ignore_immune && player.is_immune {
                continue;
            }
            let effective_hp = if player.health_known {
                player.health
            } else {
                f32::NAN
            };
            let min_damage = crate::core::damage::effective_min_damage(
                aim.min_damage,
                std::array::from_fn(|index| {
                    let kind = HitboxKind::ALL[index];
                    if !aim.hitboxes.is_enabled(kind)
                        || (is_silent && aim.hitbox_weights.weight(kind) == 0)
                    {
                        return None;
                    }
                    player.hitboxes[index]?;
                    snap.weapon_damage.estimate(
                        player.kind == crate::core::target_kind::TargetKind::Player
                            && index == HitboxKind::Head.index(),
                        Some(Default::default()),
                    )
                }),
            );

            let mut entity_best: Option<AimCandidate> = None;
            let mut entity_hitboxes = [None; 4];
            for kind in HitboxKind::ALL {
                let rank = kind.index();
                if !aim.hitboxes.is_enabled(kind)
                    || (is_silent && aim.hitbox_weights.weight(kind) == 0)
                {
                    continue;
                }
                let Some(sample) = player.hitboxes[rank] else {
                    continue;
                };
                let shot_damage = sample.estimated_damage;
                if is_rage {
                    if !accepts_rage_hit(
                        aim.auto_wall,
                        sample.visible,
                        shot_damage,
                        min_damage,
                        effective_hp,
                    ) {
                        continue;
                    }
                } else if vis_check && !sample.visible {
                    continue;
                }

                let world_pt = prediction::extrapolate_accelerated(
                    sample.world,
                    player.velocity,
                    player.acceleration,
                    comp_secs,
                );
                let raw_world_pt = prediction::extrapolate_accelerated(
                    sample.raw_world,
                    player.velocity,
                    player.acceleration,
                    comp_secs,
                );
                let angle_deg = angle_between_deg(snap.cam_pos, snap.cam_forward, world_pt);
                if angle_deg > max_fov {
                    continue;
                }
                eligible_candidates += 1;

                let candidate = AimCandidate {
                    score: RageScore::new(
                        sample.visible,
                        shot_damage.unwrap_or(0.0),
                        effective_hp,
                        rank,
                        angle_deg,
                    ),
                    screen_pt: sample.screen,
                    point: AimPoint {
                        target: world_pt,
                        raw_target: raw_world_pt,
                        velocity: player.velocity,
                        acceleration: player.acceleration,
                    },
                    recommended_shots: recommended_shots(
                        cfg.weapon.multi_shot_count as usize,
                        effective_hp,
                        shot_damage.or_else(|| {
                            snap.weapon_damage.estimate(
                                player.kind == crate::core::target_kind::TargetKind::Player
                                    && kind == HitboxKind::Head,
                                Some(Default::default()),
                            )
                        }),
                    ),
                };
                entity_hitboxes[rank] = Some(candidate);
                if entity_best.is_none_or(|prev| candidate.is_better_than(&prev, is_rage)) {
                    entity_best = Some(candidate);
                }
                if !is_silent {
                    break;
                }
            }

            let Some(representative) = entity_best else {
                continue;
            };
            let candidates = PlayerCandidates {
                representative,
                hitboxes: entity_hitboxes,
            };
            if best.is_none_or(|prev| candidates.is_better_than(&prev, is_rage)) {
                second_best = best;
                best = Some(candidates);
            } else if second_best.is_none_or(|prev| candidates.is_better_than(&prev, is_rage)) {
                second_best = Some(candidates);
            }
        }

        crate::core::diagnostics::record(
            crate::core::diagnostics::DiagChannel::AimSelection,
            || {
                format!(
                    "[aim.selection] players={} eligible_candidates={} selected={}",
                    snap.players.len(),
                    eligible_candidates,
                    best.is_some(),
                )
            },
        );
        let Some(chosen_set) = best else {
            self.reset();
            commands::set_burst_count(1);
            commands::set_silent_target(None);
            return;
        };
        let chosen = if is_silent {
            chosen_set.choose_weighted(aim.hitbox_weights)
        } else {
            Some(chosen_set.representative)
        };
        let Some(chosen) = chosen else {
            self.reset();
            commands::set_burst_count(1);
            commands::set_silent_target(None);
            return;
        };

        if (aim.prediction || is_silent)
            && let Some(screen_pt) = chosen.screen_pt
        {
            DrawUtil::background(ui).circle_filled(screen_pt, 3.5, colors::LEAD_MARKER);
        }

        if is_silent {
            self.reset();
            commands::set_fire_target_from_snapshot(is_auto_fire, updated_at);
            // If one bullet kills the primary target, route the second multi-shot bullet
            // directly into the next best target instead of wasting it on a dead body.
            let followup = if chosen.score.lethal && cfg.weapon.multi_shot_count > 1 {
                second_best
                    .and_then(|second| second.choose_weighted(aim.hitbox_weights))
                    .map(|second| second.point)
            } else {
                None
            };
            commands::set_silent_target(Some(SilentTarget::new(
                snap.shot_origin,
                chosen.point,
                followup,
                aim.prediction,
            )));
            commands::set_burst_count(if is_auto_fire || is_rage {
                if chosen.score.lethal && followup.is_some() {
                    2
                } else {
                    chosen.recommended_shots
                }
            } else {
                1
            });
            return;
        }

        commands::set_silent_target(None);

        commands::set_fire_target_from_snapshot(
            is_auto_fire && chosen.score.angle_deg <= AUTO_FIRE_ANGLE_TOLERANCE_DEG,
            updated_at,
        );
        commands::set_view_target(Some((
            chosen.point.target,
            (aim.speed / 100.0).clamp(0.01, 1.0),
        )));
        commands::set_burst_count(if is_auto_fire || is_rage {
            chosen.recommended_shots
        } else {
            1
        });
    }

    fn reset(&mut self) {
        commands::set_fire_target(false);
        commands::set_view_target(None);
    }
}

fn recommended_shots(configured: usize, health: f32, damage: Option<f32>) -> usize {
    let configured = configured.clamp(1, 10);
    if health.is_finite()
        && health > 0.0
        && let Some(damage) = damage.filter(|damage| damage.is_finite() && *damage > 0.0)
    {
        return configured.min((health / damage).ceil().max(1.0) as usize);
    }
    configured
}

fn is_key_active(key: AimKey) -> bool {
    let vk = match key {
        AimKey::Always => return true,
        AimKey::Lmb => VK_LBUTTON.0 as i32,
        AimKey::Rmb => VK_RBUTTON.0 as i32,
        AimKey::Shift => VK_LSHIFT.0 as i32,
        AimKey::Alt => VK_LMENU.0 as i32,
    };
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}
