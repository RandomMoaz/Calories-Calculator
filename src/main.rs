#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod domain;
mod ui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("IRON FUEL — Calorie Calculator")
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([960.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "IRON FUEL",
        options,
        Box::new(|cc| Ok(Box::new(ui::app::IronFuelApp::new(cc)))),
    )
}
