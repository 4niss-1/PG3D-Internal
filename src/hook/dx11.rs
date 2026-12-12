use hudhook::imgui::{Context, Io, Ui};
use hudhook::windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use hudhook::{BeforeWndProc, ImguiRenderLoop, MessageFilter, RenderContext};

use crate::config;
use crate::features::FeatureManager;
use crate::hook::gameplay;
use crate::hook::input::InputHandler;
use crate::ui;

#[derive(Default)]
pub struct RenderLoop {
    features: FeatureManager,
    input: InputHandler,
}

impl RenderLoop {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ImguiRenderLoop for RenderLoop {
    fn initialize<'a>(&'a mut self, ctx: &mut Context, _render_context: &'a mut dyn RenderContext) {
        ui::setup_style(ctx);
        gameplay::ensure_installed();
    }

    fn before_render<'a>(
        &'a mut self,
        ctx: &mut Context,
        _render_context: &'a mut dyn RenderContext,
    ) {
        if self.input.take_menu_toggle() {
            let mut cfg = config::global().write();
            cfg.menu_open = !cfg.menu_open;
        }
        let menu_open = config::global().read().menu_open;
        gameplay::set_menu_open(menu_open);
        ctx.io_mut().mouse_draw_cursor = menu_open && !gameplay::is_cursor_unlocked();
    }

    fn render(&mut self, ui_ctx: &mut Ui) {
        gameplay::ensure_installed();

        let cfg = config::global().read().clone();
        self.features.render(ui_ctx, &cfg);

        ui::render(ui_ctx, crate::hook::eject_cleanly);
        gameplay::set_menu_open(config::global().read().menu_open);
    }

    fn before_wnd_proc(
        &self,
        hwnd: HWND,
        umsg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> BeforeWndProc {
        self.input.on_wnd_proc(hwnd, umsg, wparam, lparam)
    }

    fn message_filter(&self, _io: &Io) -> MessageFilter {
        InputHandler::message_filter(config::global().read().menu_open)
    }
}
