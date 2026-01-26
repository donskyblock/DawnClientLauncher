use eframe::egui;
use egui::DragValue;
use crate::config;
use crate::config::{LauncherConfig, save_config};

pub fn draw_settings(ctx: &egui::Context, open: &mut bool, cfg: &mut LauncherConfig) {
    egui::Window::new("⚙ Settings")
        .open(open)
        .resizable(false)
        .show(ctx, |ui| {
            ui.checkbox(&mut cfg.enable_rpc, "Enable Discord RPC");
            ui.checkbox(&mut cfg.debug_mode, "Enable Dev Menu");

            ui.separator();

            ui.label("Java");

            let mut java_str = cfg
                .java_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default();

            if ui.text_edit_singleline(&mut java_str).changed() {
                if java_str.trim().is_empty() {
                    cfg.java_path = None;
                } else {
                    cfg.java_path = Some(java_str.into());
                }
            }

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Memory (MB):");

                // Slider from 512 MB to 16384 MB
                ui.add(
                    egui::Slider::new(&mut cfg.java_memory, 512..=16384)
                        .text("MB")
                        .clamp_to_range(true)
                );
            });


            (ui).separator();

            if ui.button("🧹 Clear Accounts").clicked() {
                config::clear_accounts().expect("TODO: panic message");
                cfg.last_account = 0;
            }

            ui.separator();

            if ui.button("💾 Save").clicked() {
                save_config(cfg);
            }
        });
}
