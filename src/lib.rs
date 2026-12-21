mod config;
mod core;
mod features;
mod game;
mod hook;
mod il2cpp;
mod memory;
mod sdk;
mod skin_library;
mod skin_preview;
mod ui;
mod unity;

use hudhook::hooks::dx11::ImguiDx11Hooks;

hudhook::hudhook!(ImguiDx11Hooks, hook::RenderLoop::new());
