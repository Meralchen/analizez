#![cfg_attr(
    all(windows, not(debug_assertions), not(feature = "console")),
    windows_subsystem = "windows"
)]

#[macro_use]
mod text;
mod advice;
mod ai;
mod app;
mod assistant;
mod batch;
mod cli;
mod export;
mod help;
mod image_view;
mod import;
mod protocol;
mod report;
mod project;
mod series;
mod update;
mod xlsx;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(position) = args.iter().position(|value| value == "--batch") {
        let folder = args.get(position + 1).map(std::path::PathBuf::from);
        let protocol = arg_value(&args, "--protocol").map(std::path::PathBuf::from);
        let out = arg_value(&args, "--out").map(std::path::PathBuf::from);
        let (Some(folder), Some(protocol), Some(out)) = (folder, protocol, out) else {
            eprintln!("Aufruf: analizez --batch <ordner> --protocol <json> --out <csv>");
            std::process::exit(2);
        };
        match cli::run(&folder, &protocol, &out) {
            Ok(count) => {
                println!("{count} Bilder ausgewertet: {}", out.display());
                std::process::exit(0);
            }
            Err(error) => {
                eprintln!("Fehler: {error}");
                std::process::exit(1);
            }
        }
    }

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

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|value| value == name)
        .and_then(|position| args.get(position + 1))
        .cloned()
}
