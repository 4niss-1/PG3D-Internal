pub mod aim;
pub mod air_strafer;
pub mod auto_fire;
pub mod automation;
pub mod esp;
pub mod third_person;

use hudhook::imgui::Ui;

use crate::config::Config;
use crate::features::aim::Aimbot;

#[derive(Default)]
pub struct FeatureManager {
    aim: Aimbot,
}

impl FeatureManager {
    pub fn render(&mut self, ui: &Ui, cfg: &Config) {
        esp::render(ui, cfg);
        self.aim.render_and_tick(ui, cfg);
    }
}
pub mod view_model;

pub mod infinite_jump;
