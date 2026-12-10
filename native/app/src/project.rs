//! Reproducible project file: every setting, the image reference and checksums.
//!
//! The project is JSON. It is deliberately readable and does not embed image
//! data, so a project stays small. A checksum over the image file shows later
//! whether the pixels are still the same.

use analizez_core::{Channel, ColocOptions, Params, Roi};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FORMAT: &str = "analizez-project";
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ImageRef {
    pub path: String,
    pub bytes: u64,
    /// FNV-1a 64 over the file bytes, prefixed with `fnv1a64:`.
    pub checksum: String,
}

impl ImageRef {
    pub fn from_path(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path)
            .map_err(|error| format!("Bild nicht lesbar für Prüfsumme: {error}"))?;
        Ok(Self {
            path: path.to_string_lossy().to_string(),
            bytes: bytes.len() as u64,
            checksum: checksum_bytes(&bytes),
        })
    }

    /// True when the file exists and still has the stored checksum.
    pub fn still_matches(&self) -> bool {
        let path = PathBuf::from(&self.path);
        match std::fs::read(&path) {
            Ok(bytes) => {
                checksum_bytes(&bytes) == self.checksum && bytes.len() as u64 == self.bytes
            }
            Err(_) => false,
        }
    }
}

/// Stable checksum for reproducibility reporting. This is not a cryptographic
/// hash; it detects accidental file changes.
pub fn checksum_bytes(bytes: &[u8]) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("fnv1a64:{hash:016x}")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub format: String,
    pub version: u32,
    pub saved_at: String,
    pub app_version: String,
    pub image: Option<ImageRef>,
    pub params: Params,
    pub scale_um_per_px: Option<f32>,
    pub scale_source: String,
    pub group: String,
    pub blind: bool,
    pub protein_channel: Channel,
    pub protein_threshold: f32,
    pub coloc_a: Channel,
    pub coloc_b: Channel,
    pub coloc_threshold_a: f32,
    pub coloc_threshold_b: f32,
    pub coloc_options: ColocOptions,
    pub channel_mode: String,
    pub channel_enabled: [bool; 3],
    pub channel_luts: [String; 3],
    pub channel_low: [f32; 3],
    pub channel_high: [f32; 3],
    pub math_a: String,
    pub math_b: String,
    pub math_op: String,
    pub rois: Vec<Roi>,
    pub roi_exclude: bool,
    pub slice_um: String,
    pub flat_field: bool,
    pub flat_radius: u32,
    pub stats_a: String,
    pub stats_b: String,
    pub stats_c: String,
    pub paired_mode: bool,
    pub zoom: f32,
    pub tab: String,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            format: FORMAT.to_string(),
            version: VERSION,
            saved_at: utc_now(),
            app_version: String::new(),
            image: None,
            params: Params::default(),
            scale_um_per_px: None,
            scale_source: String::new(),
            group: "A".to_string(),
            blind: false,
            protein_channel: Channel::Green,
            protein_threshold: 1.5,
            coloc_a: Channel::Green,
            coloc_b: Channel::Red,
            coloc_threshold_a: 20.0,
            coloc_threshold_b: 20.0,
            coloc_options: ColocOptions::default(),
            channel_mode: "Original".to_string(),
            channel_enabled: [true, true, true],
            channel_luts: ["Gray".to_string(), "Gray".to_string(), "Gray".to_string()],
            channel_low: [0.0, 0.0, 0.0],
            channel_high: [255.0, 255.0, 255.0],
            math_a: "Green".to_string(),
            math_b: "Red".to_string(),
            math_op: "Subtract".to_string(),
            rois: Vec::new(),
            roi_exclude: false,
            slice_um: String::new(),
            flat_field: false,
            flat_radius: 40,
            stats_a: String::new(),
            stats_b: String::new(),
            stats_c: String::new(),
            paired_mode: false,
            zoom: 100.0,
            tab: "Analyse".to_string(),
        }
    }
}

impl Project {
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut out = self.clone();
        out.format = FORMAT.to_string();
        out.version = VERSION;
        out.saved_at = utc_now();
        let text = serde_json::to_string_pretty(&out)
            .map_err(|error| format!("Projekt-JSON fehlgeschlagen: {error}"))?;
        std::fs::write(path, text)
            .map_err(|error| format!("Projekt speichern fehlgeschlagen: {error}"))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("Projekt lesen fehlgeschlagen: {error}"))?;
        let project: Self =
            serde_json::from_str(&text).map_err(|error| format!("Projekt ungültig: {error}"))?;
        if project.format != FORMAT {
            return Err("Das ist keine analizez-Projektdatei.".to_string());
        }
        if project.version > VERSION {
            return Err(format!(
                "Das Projekt wurde mit einer neueren Version gespeichert (Format {}).",
                project.version
            ));
        }
        Ok(project)
    }

    /// Human-readable summary of settings for the report.
    pub fn summary(&self) -> Vec<(String, String)> {
        let mut rows = vec![
            (
                "Format".to_string(),
                format!("{} v{}", self.format, self.version),
            ),
            ("Gespeichert".to_string(), self.saved_at.clone()),
            ("Version".to_string(), self.app_version.clone()),
        ];
        if let Some(image) = &self.image {
            rows.push(("Bild".to_string(), image.path.clone()));
            rows.push(("Prüfsumme".to_string(), image.checksum.clone()));
        }
        rows.push((
            "Schwelle".to_string(),
            format!(
                "{:?} · Offset {}",
                self.params.threshold_method, self.params.threshold_offset
            ),
        ));
        rows.push((
            "Maßstab".to_string(),
            self.scale_um_per_px
                .map(|value| format!("{value:.5} µm/px"))
                .unwrap_or_else(|| "nicht gesetzt".to_string()),
        ));
        rows.push((
            "Filter".to_string(),
            format!(
                "Ø {:.2}–{:.2} px · Rundheit {:.2} · Solidität {:.2}",
                self.params.min_d,
                self.params.max_d,
                self.params.min_round,
                self.params.min_solidity
            ),
        ));
        rows.push((
            "Kolokalisation".to_string(),
            format!(
                "{:?}/{:?} · Costes {} · n={}",
                self.coloc_a,
                self.coloc_b,
                if self.coloc_options.auto_thresholds {
                    "auto"
                } else {
                    "manuell"
                },
                self.coloc_options.permutations
            ),
        ));
        rows.push(("ROIs".to_string(), self.rois.len().to_string()));
        rows
    }
}

/// UTC timestamp without an external date crate. Format: `YYYY-MM-DD HH:MM UTC`.
pub fn utc_now() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    format_utc(seconds)
}

pub fn format_utc(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let rem = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        rem / 3600,
        (rem % 3600) / 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    // Howard Hinnant's days-from-civil inverse.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "analizez-project-{}-{name}.json",
            std::process::id()
        ))
    }

    #[test]
    fn checksum_changes_with_content() {
        assert_ne!(checksum_bytes(b"abc"), checksum_bytes(b"abd"));
        assert_eq!(checksum_bytes(b"abc"), checksum_bytes(b"abc"));
        assert!(checksum_bytes(b"abc").starts_with("fnv1a64:"));
    }

    #[test]
    fn project_round_trip_keeps_settings_and_rois() {
        let mut project = Project::default();
        project.params.min_d = 7.5;
        project.params.threshold_method = analizez_core::threshold::Method::Triangle;
        project.coloc_options.permutations = 250;
        project.group = "B".to_string();
        project.scale_um_per_px = Some(0.42);
        project.rois.push(Roi {
            name: "Zellkern".to_string(),
            shape: analizez_core::Shape::Rect {
                x0: 1.0,
                y0: 2.0,
                x1: 8.0,
                y1: 9.0,
            },
            exclude: false,
        });
        let file = path("roundtrip");
        project.save(&file).expect("save");
        let loaded = Project::load(&file).expect("load");
        assert_eq!(loaded.group, "B");
        assert_eq!(loaded.params.min_d, 7.5);
        assert_eq!(
            loaded.params.threshold_method,
            analizez_core::threshold::Method::Triangle
        );
        assert_eq!(loaded.coloc_options.permutations, 250);
        assert_eq!(loaded.rois.len(), 1);
        assert_eq!(loaded.rois[0].name, "Zellkern");
        assert!(loaded.saved_at.contains("UTC"));
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn wrong_file_is_rejected() {
        let file = path("wrong");
        std::fs::write(&file, r#"{"format":"other"}"#).expect("write");
        assert!(Project::load(&file).is_err());
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn utc_date_is_readable_and_stable() {
        assert_eq!(format_utc(0), "1970-01-01 00:00 UTC");
        assert_eq!(format_utc(1_767_225_600), "2026-01-01 00:00 UTC");
    }

    #[test]
    fn image_reference_detects_changes() {
        let file = path("image.bin");
        std::fs::write(&file, b"first").expect("write");
        let reference = ImageRef::from_path(&file).expect("ref");
        assert!(reference.still_matches());
        std::fs::write(&file, b"second").expect("rewrite");
        assert!(!reference.still_matches());
        let _ = std::fs::remove_file(file);
    }
}
