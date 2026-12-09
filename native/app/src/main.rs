#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "console")),
    windows_subsystem = "windows"
)]

mod ai;
mod app;
mod batch;
mod export;
mod image_view;
mod import;
mod protocol;
mod report;
mod update;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([980.0, 700.0])
            .with_title(format!("analizez Alpha v{}", app::alpha())),
        ..Default::default()
    };

    eframe::run_native(
        "analizez",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
