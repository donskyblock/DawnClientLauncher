use eframe::egui;

pub fn draw_dev_menu(ctx: &egui::Context, open: &mut bool) {
    egui::Window::new("🛠 Dev Menu")
        .open(open)
        .show(ctx, |ui| {
            ui.label("Developer Tools");

            if ui.button("Force Update").clicked() {
                println!("Force update pressed");
            }

            if ui.button("Clear Cache").clicked() {
                println!("Clear cache pressed");
            }

            if ui.button("Fake Crash").clicked() {
                panic!("Dev crash");
            }
        });
}
