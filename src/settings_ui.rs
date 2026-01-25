use eframe::egui;
use crate::config::{LauncherConfig, save_config};

pub fn draw_settings(ctx: &egui::Context, open: &mut bool, cfg: &mut LauncherConfig) {
    egui::Window::new("⚙ Settings")
        .open(open)
        .resizable(false)
        .show(ctx, |ui| {
            ui.checkbox(&mut cfg.enable_rpc, "Enable Discord RPC");
            ui.checkbox(&mut cfg.debug_mode, "Enable Dev Menu");

            ui.separator();

            if ui.button("Save").clicked() {
                save_config(cfg);
            }
        });
}
