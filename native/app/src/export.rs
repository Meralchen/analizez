use analizez_core::{Blob, ImageStats};
use image::{Rgba, RgbaImage};
use std::path::Path;

pub fn csv(path: &Path, blobs: &[Blob], factor: f32, unit: &str) -> Result<(), String> {
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str(if crate::text::lang() == crate::text::Lang::En {
        "No;X;Y;Diameter;Feret_min;Feret_max;Perimeter;Area;Roundness;Solidity;Aspect;Mean;Maximum;Integrated;Group;Estimated;Unit\r\n"
    } else {
        "Nr;X;Y;Durchmesser;Feret_min;Feret_max;Umfang;Flaeche;Rundheit;Soliditaet;Seitenverhaeltnis;Mittelwert;Maximum;Integriert;Gruppe;Schaetzung;Einheit\r\n"
    });
    for blob in blobs {
        let roundness = if blob.estimated {
            String::new()
        } else {
            fmt_num(blob.roundness, 3)
        };
        let solidity = if blob.estimated {
            String::new()
        } else {
            fmt_num(blob.solidity, 3)
        };
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
            blob.id,
            fmt_num(blob.cx * factor, 3),
            fmt_num(blob.cy * factor, 3),
            fmt_num(blob.d_eq * factor, 3),
            fmt_num(blob.feret_min * factor, 3),
            fmt_num(blob.feret_max * factor, 3),
            fmt_num(blob.perimeter * factor, 3),
            fmt_num(blob.area * factor * factor, 1),
            roundness,
            solidity,
            fmt_num(blob.aspect, 3),
            fmt_num(blob.mean_intensity, 2),
            fmt_num(blob.max_intensity, 2),
            fmt_num(blob.integrated_intensity, 1),
            blob.group,
            if blob.estimated { 1 } else { 0 },
            unit
        ));
    }
    std::fs::write(path, out).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

/// GraphPad/Prism-friendly CSV: object values and image values in separate
/// blocks, one column per group.
pub fn prism_csv(
    path: &Path,
    image_name: &str,
    group_name: &str,
    blobs: &[Blob],
    factor: f32,
    unit: &str,
) -> Result<(), String> {
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str(&if crate::text::lang() == crate::text::Lang::En {
        format!("Object values\r\nGroup;Object;Diameter_{unit};Area_{unit}2\r\n")
    } else {
        format!("Objektwerte\r\nGruppe;Objekt;Durchmesser_{unit};Flaeche_{unit}2\r\n")
    });
    for blob in blobs {
        out.push_str(&format!(
            "{};{};{};{}\r\n",
            csv_text(group_name),
            blob.id,
            fmt_num(blob.d_eq * factor, 3),
            fmt_num(blob.area * factor * factor, 1)
        ));
    }
    out.push_str("\r\n");
    out.push_str(&if crate::text::lang() == crate::text::Lang::En {
        format!("Image values\r\nImage;Group;Count;Mean_{unit};Median_{unit};SD_{unit};Minimum_{unit};Maximum_{unit}\r\n")
    } else {
        format!("Bildwerte\r\nBild;Gruppe;Anzahl;Mittelwert_{unit};Median_{unit};SD_{unit};Minimum_{unit};Maximum_{unit}\r\n")
    });
    if !blobs.is_empty() {
        let values: Vec<f32> = blobs.iter().map(|blob| blob.d_eq * factor).collect();
        let stats = analizez_core::stats::group(&values);
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{}\r\n",
            csv_text(image_name),
            csv_text(group_name),
            stats.n,
            fmt_num(stats.mean, 3),
            fmt_num(stats.median, 3),
            fmt_num(stats.sd, 3),
            fmt_num(stats.min, 3),
            fmt_num(stats.max, 3)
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
    out.push_str(if crate::text::lang() == crate::text::Lang::En {
        "Image;Count;Mean;Median;SD;CV_percent;D10;D50;D90;Coverage_percent;Density_per_mm2;Unit\r\n"
    } else {
        "Bild;Anzahl;Mittelwert;Median;SD;CV_Prozent;D10;D50;D90;Bedeckung_Prozent;Dichte_pro_mm2;Einheit\r\n"
    });
    out.push_str(&format!(
        "{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
        csv_text(image_name),
        stats.count,
        fmt_num(stats.mean_d * factor, 3),
        fmt_num(stats.median_d * factor, 3),
        fmt_num(stats.sd_d * factor, 3),
        fmt_num(stats.cv_percent, 2),
        fmt_num(stats.d10 * factor, 3),
        fmt_num(stats.d50 * factor, 3),
        fmt_num(stats.d90 * factor, 3),
        fmt_num(stats.coverage_percent, 2),
        fmt_num(stats.density_per_mm2, 1),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(id: usize, d: f32) -> Blob {
        Blob {
            id,
            cx: 1.0,
            cy: 1.0,
            area: d * d * 0.785,
            d_eq: d,
            feret_min: d,
            feret_max: d,
            perimeter: d * 3.14,
            roundness: 1.0,
            solidity: 1.0,
            aspect: 1.0,
            mean_intensity: 10.0,
            max_intensity: 20.0,
            integrated_intensity: 100.0,
            border: false,
            estimated: false,
            group: 0,
        }
    }

    #[test]
    fn prism_csv_has_object_and_image_blocks() {
        let path = std::env::temp_dir().join(format!(
            "analizez-prism-{}.csv",
            std::process::id()
        ));
        prism_csv(&path, "bild.png", "A", &[blob(1, 4.0), blob(2, 6.0)], 1.0, "px")
            .expect("prism csv");
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(text.contains("Object values") || text.contains("Objektwerte"));
        assert!(text.contains("\"bild.png\";\"A\";2"));
        let _ = std::fs::remove_file(path);
    }
}

fn fmt_num(value: f32, digits: usize) -> String {
    if crate::text::lang() == crate::text::Lang::En {
        if !value.is_finite() {
            return String::new();
        }
        format!("{value:.digits$}")
    } else {
        fmt_de(value, digits)
    }
}

fn fmt_de(value: f32, digits: usize) -> String {
    if !value.is_finite() {
        return String::new();
    }
    format!("{value:.digits$}").replace('.', ",")
}
