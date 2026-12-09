//! Headless batch mode: `analizez --batch <folder> --protocol <json> --out <csv>`.

use crate::import;
use crate::protocol::Protocol;
use analizez_core::{analyze_with_intensity, qc, read_metadata};
use std::path::Path;

pub fn run(folder: &Path, protocol_path: &Path, out: &Path) -> Result<usize, String> {
    let protocol = Protocol::load(protocol_path)?;
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(folder)
        .map_err(|error| format!("Ordner nicht lesbar: {error}"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|value| value.to_str())
                    .map(|value| {
                        matches!(
                            value.to_ascii_lowercase().as_str(),
                            "png" | "jpg" | "jpeg" | "tif" | "tiff" | "webp"
                        )
                    })
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    if files.is_empty() {
        return Err("Keine Bilddateien im Ordner gefunden.".to_string());
    }

    let mut rows = String::from(
        "\u{FEFF}Bild;Gruppe;Nr;X;Y;Durchmesser;Flaeche;Rundheit;Soliditaet;Massstab_um_px;Massstab_Quelle;QC\r\n",
    );
    let mut images = 0usize;
    for path in &files {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Bild")
            .to_string();
        let loaded = import::load(path, 0)?;
        let metadata = read_metadata(path);
        let (scale, source) = metadata
            .candidates
            .iter()
            .find(|candidate| candidate.high_confidence)
            .map(|candidate| (Some(candidate.um_per_px), candidate.source.clone()))
            .unwrap_or((protocol.scale_um_per_px, protocol.scale_source.clone()));
        let result = analyze_with_intensity(&loaded.image, loaded.intensity.as_deref(), &protocol.params)?;
        let quality = qc(&loaded.image, &result.blobs, scale.is_some());
        let factor = scale.unwrap_or(1.0);
        for blob in &result.blobs {
            rows.push_str(&format!(
                "{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
                csv(&name),
                csv(&protocol.group),
                blob.id,
                num(blob.cx * factor, 2),
                num(blob.cy * factor, 2),
                num(blob.d_eq * factor, 3),
                num(blob.area * factor * factor, 1),
                num(blob.roundness, 3),
                num(blob.solidity, 3),
                scale.map(|value| num(value, 5)).unwrap_or_default(),
                csv(&source),
                quality.grade_label(),
            ));
        }
        images += 1;
    }
    std::fs::write(out, rows).map_err(|error| format!("CSV schreiben fehlgeschlagen: {error}"))?;
    Ok(images)
}

fn csv(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn num(value: f32, digits: usize) -> String {
    if value.is_finite() {
        format!("{value:.digits$}").replace('.', ",")
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_writes_a_csv_for_a_folder() {
        let dir = std::env::temp_dir().join(format!("analizez-cli-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        analizez_core::demo_image()
            .save(dir.join("bild.png"))
            .unwrap();
        let protocol_path = dir.join("protokoll.json");
        Protocol::new(analizez_core::Params::default())
            .save(&protocol_path)
            .unwrap();
        let out = dir.join("ergebnis.csv");
        let count = run(&dir, &protocol_path, &out).unwrap();
        assert_eq!(count, 1);
        let text = std::fs::read_to_string(&out).unwrap();
        assert!(text.contains("Durchmesser"));
        assert!(text.contains("bild.png"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
