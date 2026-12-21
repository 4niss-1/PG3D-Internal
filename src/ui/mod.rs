pub mod menu;
pub mod render;
pub mod watermark;

use hudhook::imgui::{Context, StyleColor, TextureId, Ui};

use crate::config;
use crate::skin_library::SkinLibrary;

pub fn setup_style(ctx: &mut Context) {
    // Keep window movement on the title bar so dragging the 3D preview
    // cannot accidentally drag the entire overlay window.
    ctx.io_mut().config_windows_move_from_title_bar_only = true;

    let style = ctx.style_mut();
    style.window_rounding = 5.0;
    style.frame_rounding = 3.0;
    style.grab_rounding = 3.0;
    style.tab_rounding = 3.0;
    style.window_border_size = 1.0;

    style[StyleColor::WindowBg] = [0.09, 0.09, 0.11, 0.94];
    style[StyleColor::TitleBg] = [0.11, 0.12, 0.15, 1.0];
    style[StyleColor::TitleBgActive] = [0.15, 0.18, 0.24, 1.0];
    style[StyleColor::Tab] = [0.12, 0.13, 0.17, 1.0];
    style[StyleColor::TabHovered] = [0.22, 0.27, 0.36, 1.0];
    style[StyleColor::TabActive] = [0.18, 0.23, 0.32, 1.0];
    style[StyleColor::FrameBg] = [0.15, 0.16, 0.20, 1.0];
    style[StyleColor::FrameBgHovered] = [0.21, 0.24, 0.30, 1.0];
    style[StyleColor::CheckMark] = [0.45, 0.78, 0.98, 1.0];
    style[StyleColor::SliderGrab] = [0.45, 0.78, 0.98, 1.0];
    style[StyleColor::Button] = [0.19, 0.22, 0.28, 1.0];
    style[StyleColor::ButtonHovered] = [0.26, 0.31, 0.40, 1.0];
}

pub fn render(
    ui: &Ui,
    on_unload: fn(),
    skins: &mut SkinLibrary,
    preview_texture: Option<TextureId>,
) {
    let mut cfg = config::global().write();
    if cfg.misc.watermark {
        watermark::render(ui);
    }
    let unload_requested = cfg.menu_open && menu::render(ui, &mut cfg, skins, preview_texture);
    drop(cfg);
    if unload_requested {
        on_unload();
    }
}
