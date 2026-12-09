use analizez_core::{Blob, ImageStats};
use image::{Rgba, RgbaImage};
use std::path::Path;

pub fn csv(path: &Path, blobs: &[Blob], factor: f32, unit: &str) -> Result<(), String> {
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str("Nr;X;Y;Durchmesser;Feret_min;Feret_max;Umfang;Flaeche;Rundheit;Soliditaet;Seitenverhaeltnis;Mittelwert;Maximum;Integriert;Gruppe;Schaetzung;Einheit\r\n");
    for blob in blobs {
        let roundness = if blob.estimated {
            String::new()
        } else {
            fmt_de(blob.roundness, 3)
        };
        let solidity = if blob.estimated {
            String::new()
        } else {
            fmt_de(blob.solidity, 3)
        };
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
            blob.id,
            fmt_de(blob.cx * factor, 3),
            fmt_de(blob.cy * factor, 3),
            fmt_de(blob.d_eq * factor, 3),
            fmt_de(blob.feret_min * factor, 3),
            fmt_de(blob.feret_max * factor, 3),
            fmt_de(blob.perimeter * factor, 3),
            fmt_de(blob.area * factor * factor, 1),
            roundness,
            solidity,
            fmt_de(blob.aspect, 3),
            fmt_de(blob.mean_intensity, 2),
            fmt_de(blob.max_intensity, 2),
            fmt_de(blob.integrated_intensity, 1),
            blob.group,
            if blob.estimated { 1 } else { 0 },
            unit
        ));
    }
    std::fs::write(path, out).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

pub fn summary_csv(
    path: &Path,
    image_name: &str,
    stats: &ImageStats,
    factor: f32,
    unit: &str,
) -> Result<(), String> {
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str("Bild;Anzahl;Mittelwert;Median;SD;CV_Prozent;D10;D50;D90;Bedeckung_Prozent;Dichte_pro_mm2;Einheit\r\n");
    out.push_str(&format!(
        "{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
        csv_text(image_name),
        stats.count,
        fmt_de(stats.mean_d * factor, 3),
        fmt_de(stats.median_d * factor, 3),
        fmt_de(stats.sd_d * factor, 3),
        fmt_de(stats.cv_percent, 2),
        fmt_de(stats.d10 * factor, 3),
        fmt_de(stats.d50 * factor, 3),
        fmt_de(stats.d90 * factor, 3),
        fmt_de(stats.coverage_percent, 2),
        fmt_de(stats.density_per_mm2, 1),
        unit
    ));
    std::fs::write(path, out).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

fn csv_text(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

pub fn png(path: &Path, image: &RgbaImage, blobs: &[Blob]) -> Result<(), String> {
    let mut out = image.clone();
    for blob in blobs {
        draw_circle(
            &mut out,
            blob.cx,
            blob.cy,
            (blob.d_eq * 0.5).max(2.0),
            Rgba([255, 178, 72, 235]),
        );
    }
    out.save(path)
        .map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

fn draw_circle(image: &mut RgbaImage, cx: f32, cy: f32, radius: f32, color: Rgba<u8>) {
    let steps = ((radius * 8.0) as usize).max(48);
    let width = image.width() as i32;
    let height = image.height() as i32;
    for step in 0..steps {
        let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
        for offset in 0..2 {
            let r = radius - offset as f32;
            let x = (cx + r * angle.cos()).round() as i32;
            let y = (cy + r * angle.sin()).round() as i32;
            if x >= 0 && y >= 0 && x < width && y < height {
                image.put_pixel(x as u32, y as u32, color);
            }
        }
    }
}

fn fmt_de(value: f32, digits: usize) -> String {
    if !value.is_finite() {
        return String::new();
    }
    format!("{value:.digits$}").replace('.', ",")
}
