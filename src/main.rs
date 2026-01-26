mod config;
mod settings_ui;
mod dev_menu;
mod session;
mod ws;

use eframe::egui;
use std::env;
use std::fs::{File, create_dir_all};
use std::io::copy;
use std::path::PathBuf;
use std::fs;
use std::io;
use reqwest::blocking::get;
use reqwest::Url;
use zip::ZipArchive;
use discord_rpc_client::Client as DiscordClient;


#[cfg(unix)]
use std::os::unix::fs::PermissionsExt; // <-- import the trait for from_mode

fn download_update() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let filename = "dawn.jar";
    let url = "https://cdn.donskyblock.xyz/dawn/latest/dawn.jar";

    // OS-specific app data dir
    let app_data_dir = if cfg!(target_os = "windows") {
        env::var("APPDATA")?
    } else {
        let home = env::var("HOME")?;
        format!("{}/.local/share", home)
    };

    let mut file_path = PathBuf::from(&app_data_dir);
    file_path.push("dawnclient");
    file_path.push("libs");
    create_dir_all(&file_path)?;
    file_path.push(filename);

    let url = Url::parse(url)?;
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let bytes = response.bytes()?;
    let mut content = bytes.as_ref();
    let mut file = File::create(&file_path)?;
    copy(&mut content, &mut file)?;

    println!("Downloaded {} to {:?}", filename, file_path);
    Ok(file_path)
}
fn download_minecraft() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let filename = "Minecraft.jar";
    let url = "https://cdn.donskyblock.xyz/dawn/latest/minecraft.jar";

    // OS-specific app data dir
    let app_data_dir = if cfg!(target_os = "windows") {
        env::var("APPDATA")?
    } else {
        let home = env::var("HOME")?;
        format!("{}/.local/share", home)
    };

    let mut file_path = PathBuf::from(&app_data_dir);
    file_path.push("dawnclient");
    file_path.push("libs");
    create_dir_all(&file_path)?;
    if file_path.exists() {
        println!("{} already exists at {:?}", filename, file_path);
        return Ok(file_path);
    }

    file_path.push(filename);


    let url = Url::parse(url)?;
    let response = reqwest::blocking::get(url)?.error_for_status()?;

    let bytes = response.bytes()?;
    let mut content = bytes.as_ref();
    let mut file = File::create(&file_path)?;
    copy(&mut content, &mut file)?;

    println!("Downloaded {} to {:?}", filename, file_path);
    Ok(file_path)
}

fn download_assets() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let filename = "assets.zip";
    let url = "https://cdn.donskyblock.xyz/dawn/assets/assets.zip";

    // OS-specific app data dir
    let app_data_dir = if cfg!(target_os = "windows") {
        env::var("APPDATA")?
    } else {
        let home = env::var("HOME")?;
        format!("{}/.local/share", home)
    };

    // Build path: {app_data_dir}/dawnclient/assets/{filename}
    let mut file_path = PathBuf::from(&app_data_dir);
    file_path.push("dawnclient");
    file_path.push("assets");
    create_dir_all(&file_path)?;
    file_path.push(filename);

    // Download file
    let url = Url::parse(url)?;
    let response = get(url)?.error_for_status()?;

    let bytes = response.bytes()?;          // keep bytes alive
    let mut file = File::create(&file_path)?;
    copy(&mut bytes.as_ref(), &mut file)?;  // write bytes to file

    // Open the zip file
    let file_zip = File::open(&file_path)?;
    let mut archive = ZipArchive::new(file_zip)?;

    // Extract all files
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = match file.enclosed_name() {
            Some(path) => {
                // Prepend the base extraction path
                let mut p = PathBuf::from(&file_path.parent().unwrap()); // {app_data_dir}/dawnclient/assets
                p.push(path);
                p
            }
            None => continue,
        };

        if file.name().ends_with('/') {
            create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                create_dir_all(parent)?;
            }
            let mut outfile = File::create(&outpath)?;
            io::copy(&mut file, &mut outfile)?;
        }

        // Set permissions on Unix
        #[cfg(unix)]
        if let Some(mode) = file.unix_mode() {
            fs::set_permissions(&outpath, fs::Permissions::from_mode(mode))?;
        }
    }

    println!("Downloaded and extracted {} to {:?}", filename, file_path.parent().unwrap());
    Ok(file_path)
}




fn main() {
    ws::start_ws_server();
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Dawn Client Launcher",
        native_options,
        Box::new(|cc| Box::new(MyEguiApp::new(cc))),
    ).unwrap();
}

struct MyEguiApp {
    accounts: Vec<String>,
    selected_account: usize,
    account_menu_open: bool,
    discord: Option<DiscordClient>,
    show_settings: bool,
    show_dev: bool,
    launching: bool,
    config: config::LauncherConfig,
}


impl Default for MyEguiApp {
    fn default() -> Self {
        Self {
            accounts: vec![
                "Steve".to_string(),
                "Alex".to_string(),
                "SkyblockMain".to_string(),
            ],
            selected_account: 0,
            account_menu_open: false,

            show_settings: false,
            show_dev: false,
            launching: false,

            discord: None,
            config: config::LauncherConfig::default(),
        }
    }
}


impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(110, 140, 255);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(90, 120, 235);
        visuals.selection.bg_fill = egui::Color32::from_rgb(110, 140, 255);
        visuals.window_rounding = egui::Rounding::same(14.0);
        visuals.panel_fill = egui::Color32::from_rgb(20, 20, 26);

        cc.egui_ctx.set_visuals(visuals);

        let mut app = Self::default();

        // ---- DISCORD RPC INIT ----
        let mut client = DiscordClient::new(1464337948270006446);
        client.start();

        let _ = client.set_activity(|act| {
            act.state("In the launcher")
                .details("Dawn Client")
                .assets(|ass| {
                    ass.large_image("logo")
                        .large_text("Dawn Client Launcher")
                })
        });

        let cfg = config::load_config();
        let mut app = Self::default();

        app.accounts = if cfg.accounts.is_empty() { app.accounts } else { cfg.accounts.clone() };
        app.selected_account = cfg.last_account;
        app.show_settings = false;
        app.show_dev = false;
        app.launching = false;
        app.config = cfg;


        app.discord = Some(client);

        app
    }
}

impl eframe::App for MyEguiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // ---- POPUPS ----
        if self.show_settings {
            settings_ui::draw_settings(ctx, &mut self.show_settings, &mut self.config);
        }

        if self.config.debug_mode && self.show_dev {
            dev_menu::draw_dev_menu(ctx, &mut self.show_dev);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(egui::Color32::from_rgb(16, 16, 22)))
            .show(ctx, |ui| {
                let size = ui.available_size();

                // ===== TOP BAR =====
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(24, 24, 30))
                    .inner_margin(egui::Margin::symmetric(18.0, 12.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("🌅 Dawn Client");

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button("⚙").clicked() {
                                        self.show_settings = true;
                                    }

                                    if self.config.debug_mode {
                                        if ui.button("🛠").clicked() {
                                            self.show_dev = true;
                                        }
                                    }

                                    ui.add_space(8.0);
                                    top_button(ui, "Website");
                                    ui.add_space(8.0);
                                    top_button(ui, "Home");
                                },
                            );
                        });
                    });

                ui.add_space(24.0);

                // ===== CENTER AREA =====
                ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Center), |ui| {
                    ui.add_space(40.0);

                    ui.heading(
                        egui::RichText::new("Dawn Client")
                            .size(38.0)
                            .strong(),
                    );

                    ui.colored_label(
                        egui::Color32::from_rgb(150, 180, 255),
                        "The best 1.21 Hypixel Skyblock Client",
                    );

                    ui.add_space(40.0);

                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(28, 28, 36))
                        .rounding(egui::Rounding::same(20.0))
                        .inner_margin(egui::Margin::same(28.0))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new("Account")
                                        .size(16.0)
                                        .color(egui::Color32::from_rgb(160, 180, 255)),
                                );

                                ui.add_space(8.0);

                                let button = egui::Button::new(
                                    egui::RichText::new(&self.accounts[self.selected_account])
                                        .size(18.0),
                                )
                                    .min_size(egui::vec2(260.0, 42.0))
                                    .rounding(egui::Rounding::same(12.0))
                                    .fill(egui::Color32::from_rgb(38, 38, 50));

                                if ui.add(button).clicked() {
                                    self.account_menu_open = !self.account_menu_open;
                                }

                                if self.account_menu_open {
                                    ui.add_space(6.0);

                                    egui::Frame::none()
                                        .fill(egui::Color32::from_rgb(32, 32, 44))
                                        .rounding(egui::Rounding::same(12.0))
                                        .stroke(egui::Stroke::new(
                                            1.0,
                                            egui::Color32::from_rgb(70, 90, 150),
                                        ))
                                        .show(ui, |ui| {
                                            for (i, acc) in self.accounts.iter().enumerate() {
                                                let selected = i == self.selected_account;

                                                let row = egui::Button::new(
                                                    egui::RichText::new(acc)
                                                        .size(16.0)
                                                        .color(if selected {
                                                            egui::Color32::WHITE
                                                        } else {
                                                            egui::Color32::from_rgb(190, 190, 210)
                                                        }),
                                                )
                                                    .fill(if selected {
                                                        egui::Color32::from_rgb(70, 90, 150)
                                                    } else {
                                                        egui::Color32::from_rgb(40, 40, 54)
                                                    })
                                                    .rounding(egui::Rounding::same(8.0))
                                                    .min_size(egui::vec2(240.0, 34.0));

                                                if ui.add(row).clicked() {
                                                    self.selected_account = i;
                                                    self.account_menu_open = false;
                                                }

                                                ui.add_space(4.0);
                                            }
                                        });
                                }

                                ui.add_space(14.0);

                                // ---- SESSION LOGIN ----
                                if self.config.debug_mode {
                                    if ui.button("Login using Session").clicked() {
                                        let ign = session::fake_session_login();

                                        self.accounts.push(ign.clone());
                                        self.selected_account = self.accounts.len() - 1;

                                        self.config.accounts = self.accounts.clone();
                                        self.config.last_account = self.selected_account;
                                        config::save_config(&self.config);
                                    }

                                    ui.add_space(20.0);
                                }
                                let play = egui::Button::new(
                                    egui::RichText::new(if self.launching { "Launching..." } else { "▶ PLAY" })
                                        .size(26.0)
                                        .strong(),
                                )
                                    .min_size(egui::vec2(300.0, 70.0))
                                    .rounding(egui::Rounding::same(22.0));

                                if ui.add(play).clicked() && !self.launching {
                                    self.launching = true;

                                    if let Some(discord) = &mut self.discord {
                                        let account = &self.accounts[self.selected_account];

                                        let _ = discord.set_activity(|act| {
                                            act.state("Playing Skyblock")
                                                .details(format!("Account: {}", account))
                                                .assets(|ass| {
                                                    ass.large_image("logo")
                                                        .large_text("Dawn Client")
                                                })
                                        });
                                    }

                                    let _ = download_update();
                                    let _ = download_assets();

                                    println!("Launching {}", self.accounts[self.selected_account]);

                                    self.launching = false;
                                }

                                ui.add_space(14.0);
                                ui.label(if self.launching {
                                    "Status: Launching..."
                                } else {
                                    "Status: Ready"
                                });
                            });
                        });

                    ui.add_space(26.0);

                    // ===== FOOTER =====
                    ui.horizontal(|ui| {
                        footer_button(ui, "🌐 Website");
                        ui.add_space(8.0);
                        footer_button(ui, "💬 Discord");
                        ui.add_space(8.0);
                        footer_button(ui, "🐦 Twitter");
                    });
                });
            });
    }

}

// ===== UI HELPERS =====

fn top_button(ui: &mut egui::Ui, text: &str) {
    let btn = egui::Button::new(
        egui::RichText::new(text)
            .size(14.0)
            .color(egui::Color32::from_rgb(200, 210, 255)),
    )
        .rounding(egui::Rounding::same(10.0))
        .fill(egui::Color32::from_rgb(34, 34, 44))
        .min_size(egui::vec2(80.0, 30.0));

    ui.add(btn);
}

fn footer_button(ui: &mut egui::Ui, text: &str) {
    let btn = egui::Button::new(
        egui::RichText::new(text)
            .size(13.0)
            .color(egui::Color32::from_rgb(180, 190, 230)),
    )
        .rounding(egui::Rounding::same(999.0))
        .fill(egui::Color32::from_rgb(30, 30, 40))
        .min_size(egui::vec2(110.0, 28.0));

    ui.add(btn);
}
