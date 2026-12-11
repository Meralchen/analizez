//! Reproducible analysis protocol (JSON).

use analizez_core::{Blob, Channel, Params, Roi};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

pub const FORMAT: &str = "analizez-protocol";
pub const VERSION: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Template {
    Droplets,
    Protein,
    Colocalization,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolWarning {
    OldVersion { found: u32, expected: u32 },
    MissingFields(Vec<String>),
    ChecksumMissing,
    ChecksumMismatch,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ResultFingerprint {
    pub count: usize,
    /// Sum of the equivalent diameters in pixels.
    pub diameter_sum_px: f64,
    /// Sum of the object areas in square pixels.
    pub area_sum_px2: f64,
}

impl ResultFingerprint {
    pub fn from_blobs(blobs: &[Blob]) -> Self {
        // Round the sums to micrometre precision. Without this, a JSON
        // round-trip can change the last f64 bit, which would make the file
        // checksum fail even though the measurement is unchanged.
        let round6 = |value: f64| (value * 1_000_000.0).round() / 1_000_000.0;
        Self {
            count: blobs.len(),
            diameter_sum_px: round6(blobs.iter().map(|blob| blob.d_eq as f64).sum()),
            area_sum_px2: round6(blobs.iter().map(|blob| blob.area as f64).sum()),
        }
    }

    pub fn matches(&self, other: &Self) -> bool {
        self.count == other.count
            && close(self.diameter_sum_px, other.diameter_sum_px)
            && close(self.area_sum_px2, other.area_sum_px2)
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= (a.abs().max(b.abs()) * 1e-4).max(1e-4)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolDifference {
    ImageChecksum,
    Count,
    DiameterSum,
    AreaSum,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolCheck {
    /// Stored checksum and fingerprint match the current image and result.
    Match,
    /// The stored values differ from the current measurement.
    Mismatch(Vec<ProtocolDifference>),
    /// The file has no fingerprint yet, or no result is loaded.
    NotAvailable,
}

#[derive(Clone, Debug)]
pub struct LoadedProtocol {
    pub protocol: Protocol,
    pub warnings: Vec<ProtocolWarning>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Protocol {
    pub format: String,
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default)]
    pub params: Params,
    #[serde(default)]
    pub scale_um_per_px: Option<f32>,
    #[serde(default)]
    pub scale_source: String,
    #[serde(default = "default_green")]
    pub protein_channel: Channel,
    #[serde(default = "default_protein_threshold")]
    pub protein_threshold: f32,
    #[serde(default = "default_green")]
    pub coloc_channel_a: Channel,
    #[serde(default = "default_red")]
    pub coloc_channel_b: Channel,
    #[serde(default = "default_coloc_threshold")]
    pub coloc_threshold_a: f32,
    #[serde(default = "default_coloc_threshold")]
    pub coloc_threshold_b: f32,
    #[serde(default)]
    pub blind: bool,
    #[serde(default = "default_group")]
    pub group: String,
    #[serde(default)]
    pub checksum: String,
    /// Public alpha version that wrote this protocol.
    #[serde(default)]
    pub app_version: String,
    #[serde(default)]
    pub image_name: String,
    #[serde(default)]
    pub image_format: String,
    #[serde(default)]
    pub image_width: u32,
    #[serde(default)]
    pub image_height: u32,
    /// FNV-1a checksum of the image file, with the `fnv1a64:` prefix.
    #[serde(default)]
    pub image_checksum: String,
    #[serde(default)]
    pub flat_field: bool,
    #[serde(default = "default_flat_radius")]
    pub flat_radius: u32,
    #[serde(default)]
    pub roi_exclude: bool,
    #[serde(default)]
    pub slice_um: String,
    #[serde(default)]
    pub rois: Vec<Roi>,
    /// Review decisions, indexed by blob id. `None` is still open.
    #[serde(default)]
    pub review_decisions: Vec<Option<bool>>,
    /// Count and size sums of the accepted result.
    #[serde(default)]
    pub result: Option<ResultFingerprint>,
}

impl Protocol {
    pub fn new(params: Params) -> Self {
        Self {
            format: FORMAT.to_string(),
            version: VERSION,
            params,
            scale_um_per_px: None,
            scale_source: String::new(),
            protein_channel: Channel::Green,
            protein_threshold: 1.5,
            coloc_channel_a: Channel::Green,
            coloc_channel_b: Channel::Red,
            coloc_threshold_a: 20.0,
            coloc_threshold_b: 20.0,
            blind: false,
            group: "A".to_string(),
            checksum: String::new(),
            app_version: String::new(),
            image_name: String::new(),
            image_format: String::new(),
            image_width: 0,
            image_height: 0,
            image_checksum: String::new(),
            flat_field: false,
            flat_radius: 40,
            roi_exclude: false,
            slice_um: String::new(),
            rois: Vec::new(),
            review_decisions: Vec::new(),
            result: None,
        }
    }

    pub fn template(kind: Template) -> Self {
        let mut protocol = Self::new(Params::default());
        match kind {
            Template::Droplets => {}
            Template::Protein => {
                protocol.params.channel = Channel::Green;
                protocol.protein_channel = Channel::Green;
                protocol.protein_threshold = 2.0;
                protocol.coloc_channel_a = Channel::Green;
                protocol.coloc_channel_b = Channel::Red;
            }
            Template::Colocalization => {
                protocol.params.channel = Channel::Luma;
                protocol.coloc_channel_a = Channel::Green;
                protocol.coloc_channel_b = Channel::Red;
                protocol.coloc_threshold_a = 30.0;
                protocol.coloc_threshold_b = 30.0;
            }
        }
        protocol
    }

    /// Stable FNV-1a checksum over the canonical JSON with an empty checksum.
    pub fn checksum(&self) -> String {
        let mut copy = self.clone();
        copy.checksum.clear();
        let bytes = serde_json::to_string(&copy).unwrap_or_default();
        let mut hash = 0xcbf29ce484222325u64;
        for byte in bytes.as_bytes() {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        format!("{hash:016x}")
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut out = self.clone();
        out.version = VERSION;
        out.checksum = out.checksum();
        let text =
            serde_json::to_string_pretty(&out).map_err(|error| format!("JSON-Fehler: {error}"))?;
        std::fs::write(path, text).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
    }

    /// Strict load for callers that cannot show warnings. A checksum mismatch
    /// is an error. Missing checksums are accepted for old protocols.
    pub fn load(path: &Path) -> Result<Self, String> {
        let loaded = Self::load_checked(path)?;
        if loaded
            .warnings
            .iter()
            .any(|warning| matches!(warning, ProtocolWarning::ChecksumMismatch))
        {
            return Err("Protokoll-Prüfsumme stimmt nicht. Datei wurde verändert.".to_string());
        }
        Ok(loaded.protocol)
    }

    /// Load a protocol and report version, missing-field and checksum problems.
    /// The protocol is still returned with defaults for missing optional fields.
    pub fn load_checked(path: &Path) -> Result<LoadedProtocol, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("Lesen fehlgeschlagen: {error}"))?;
        let value: Value =
            serde_json::from_str(&text).map_err(|error| format!("Protokoll ungültig: {error}"))?;
        if value.get("format").and_then(Value::as_str) != Some(FORMAT) {
            return Err("Das ist kein analizez-Protokoll.".to_string());
        }
        let protocol: Protocol = serde_json::from_value(value.clone())
            .map_err(|error| format!("Protokoll ungültig: {error}"))?;
        if protocol.format != FORMAT {
            return Err("Das ist kein analizez-Protokoll.".to_string());
        }

        let mut warnings = Vec::new();
        if protocol.version != VERSION {
            warnings.push(ProtocolWarning::OldVersion {
                found: protocol.version,
                expected: VERSION,
            });
        }

        let missing: Vec<String> = [
            "params",
            "scale_um_per_px",
            "protein_channel",
            "coloc_channel_a",
            "coloc_channel_b",
            "group",
            "app_version",
            "image_checksum",
            "slice_um",
            "review_decisions",
            "result",
        ]
        .iter()
        .filter(|key| value.get(**key).is_none())
        .map(|key| (*key).to_string())
        .collect();
        if !missing.is_empty() {
            warnings.push(ProtocolWarning::MissingFields(missing));
        }

        if protocol.checksum.trim().is_empty() {
            warnings.push(ProtocolWarning::ChecksumMissing);
        } else if protocol.checksum != protocol.checksum() {
            warnings.push(ProtocolWarning::ChecksumMismatch);
        }

        Ok(LoadedProtocol { protocol, warnings })
    }

    /// Compare the stored file checksum and result fingerprint with the current
    /// measurement. A missing image or result means the check cannot run yet.
    pub fn check(
        &self,
        image_checksum: Option<&str>,
        current: Option<&ResultFingerprint>,
    ) -> ProtocolCheck {
        let (Some(stored), Some(actual)) = (self.result.as_ref(), current) else {
            return ProtocolCheck::NotAvailable;
        };
        let mut differences = Vec::new();
        if let Some(checksum) = image_checksum {
            if !self.image_checksum.is_empty() && checksum != self.image_checksum {
                differences.push(ProtocolDifference::ImageChecksum);
            }
        }
        if stored.count != actual.count {
            differences.push(ProtocolDifference::Count);
        }
        if !close(stored.diameter_sum_px, actual.diameter_sum_px) {
            differences.push(ProtocolDifference::DiameterSum);
        }
        if !close(stored.area_sum_px2, actual.area_sum_px2) {
            differences.push(ProtocolDifference::AreaSum);
        }
        if differences.is_empty() {
            ProtocolCheck::Match
        } else {
            ProtocolCheck::Mismatch(differences)
        }
    }
}

fn default_version() -> u32 {
    0
}

fn default_green() -> Channel {
    Channel::Green
}

fn default_red() -> Channel {
    Channel::Red
}

fn default_protein_threshold() -> f32 {
    1.5
}

fn default_coloc_threshold() -> f32 {
    20.0
}

fn default_group() -> String {
    "A".to_string()
}

fn default_flat_radius() -> u32 {
    40
}

/// File checksum for the reproducibility protocol. The same FNV-1a prefix as
/// the project file is used, so both files can be compared directly.
pub fn checksum_file(path: &Path) -> String {
    std::fs::read(path)
        .map(|bytes| crate::project::checksum_bytes(&bytes))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "analizez-protocol-{}-{name}.json",
            std::process::id()
        ))
    }

    #[test]
    fn round_trip_writes_version_and_checksum() {
        let mut protocol = Protocol::new(Params::default());
        protocol.scale_um_per_px = Some(0.45);
        let file = path("roundtrip");
        protocol.save(&file).expect("save");
        let raw = std::fs::read_to_string(&file).expect("read");
        let value: Value = serde_json::from_str(&raw).expect("json");
        assert_eq!(value["version"], VERSION);
        assert!(!value["checksum"].as_str().unwrap_or_default().is_empty());
        let loaded = Protocol::load(&file).expect("load");
        assert_eq!(loaded.version, VERSION);
        assert_eq!(loaded.scale_um_per_px, Some(0.45));
        assert_eq!(loaded.checksum, loaded.checksum());
        let checked = Protocol::load_checked(&file).expect("checked");
        assert!(checked.warnings.is_empty());
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn changed_file_reports_checksum_mismatch() {
        let protocol = Protocol::new(Params::default());
        let file = path("tampered");
        protocol.save(&file).expect("save");
        let raw = std::fs::read_to_string(&file).expect("read");
        let mut value: Value = serde_json::from_str(&raw).expect("json");
        value["params"]["threshold_offset"] = Value::from(17);
        std::fs::write(&file, serde_json::to_string_pretty(&value).unwrap()).expect("write");
        assert!(Protocol::load(&file).is_err());
        let checked = Protocol::load_checked(&file).expect("checked");
        assert!(checked
            .warnings
            .iter()
            .any(|warning| matches!(warning, ProtocolWarning::ChecksumMismatch)));
        assert_eq!(checked.protocol.params.threshold_offset, 17);
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn old_protocol_without_checksum_returns_warnings() {
        let mut protocol = Protocol::new(Params::default());
        protocol.version = 1;
        protocol.checksum.clear();
        let file = path("old");
        std::fs::write(&file, serde_json::to_string_pretty(&protocol).unwrap()).expect("write");
        let checked = Protocol::load_checked(&file).expect("checked");
        assert!(checked.warnings.iter().any(|warning| matches!(
            warning,
            ProtocolWarning::OldVersion {
                found: 1,
                expected: VERSION
            }
        )));
        assert!(checked
            .warnings
            .iter()
            .any(|warning| matches!(warning, ProtocolWarning::ChecksumMissing)));
        assert!(!checked
            .warnings
            .iter()
            .any(|warning| matches!(warning, ProtocolWarning::MissingFields(_))));
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn missing_known_field_is_reported_and_defaulted() {
        let protocol = Protocol::new(Params::default());
        let file = path("missing");
        protocol.save(&file).expect("save");
        let raw = std::fs::read_to_string(&file).expect("read");
        let mut value: Value = serde_json::from_str(&raw).expect("json");
        value.as_object_mut().expect("object").remove("group");
        value.as_object_mut().expect("object").remove("checksum");
        std::fs::write(&file, serde_json::to_string_pretty(&value).unwrap()).expect("write");
        let checked = Protocol::load_checked(&file).expect("checked");
        assert!(checked.warnings.iter().any(|warning| matches!(
            warning,
            ProtocolWarning::MissingFields(fields) if fields == &vec!["group".to_string()]
        )));
        assert!(checked
            .warnings
            .iter()
            .any(|warning| matches!(warning, ProtocolWarning::ChecksumMissing)));
        assert_eq!(checked.protocol.group, "A");
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn fingerprint_round_trip_and_match() {
        let blobs = vec![blob(1, 10.0), blob(2, 20.0)];
        let fingerprint = ResultFingerprint::from_blobs(&blobs);
        assert_eq!(fingerprint.count, 2);
        assert!((fingerprint.diameter_sum_px - 30.0).abs() < 1e-9);
        let mut protocol = Protocol::new(Params::default());
        protocol.app_version = "0.r".to_string();
        protocol.image_checksum = "fnv1a64:test".to_string();
        protocol.slice_um = "1,5".to_string();
        protocol.review_decisions = vec![None, Some(true), Some(false)];
        protocol.result = Some(fingerprint.clone());
        let file = path("fingerprint");
        protocol.save(&file).expect("save");
        let checked = Protocol::load_checked(&file).expect("checked load");
        assert!(
            !checked
                .warnings
                .iter()
                .any(|warning| matches!(warning, ProtocolWarning::ChecksumMismatch)),
            "warnings: {:?}",
            checked.warnings
        );
        let loaded = checked.protocol;
        assert_eq!(loaded.app_version, "0.r");
        assert_eq!(loaded.image_checksum, "fnv1a64:test");
        assert_eq!(loaded.slice_um, "1,5");
        assert_eq!(loaded.review_decisions, vec![None, Some(true), Some(false)]);
        assert!(loaded.result.as_ref().expect("result").matches(&fingerprint));
        assert_eq!(
            loaded.check(Some("fnv1a64:test"), Some(&fingerprint)),
            ProtocolCheck::Match
        );
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn fingerprint_check_reports_changed_result_and_image() {
        let original = ResultFingerprint {
            count: 2,
            diameter_sum_px: 30.0,
            area_sum_px2: 100.0,
        };
        let mut protocol = Protocol::new(Params::default());
        protocol.image_checksum = "fnv1a64:old".to_string();
        protocol.result = Some(original.clone());
        let changed = ResultFingerprint {
            count: 3,
            diameter_sum_px: 45.0,
            area_sum_px2: 140.0,
        };
        assert_eq!(
            protocol.check(Some("fnv1a64:new"), Some(&changed)),
            ProtocolCheck::Mismatch(vec![
                ProtocolDifference::ImageChecksum,
                ProtocolDifference::Count,
                ProtocolDifference::DiameterSum,
                ProtocolDifference::AreaSum
            ])
        );
    }

    fn blob(id: usize, d: f32) -> Blob {
        Blob {
            id,
            cx: 0.0,
            cy: 0.0,
            area: d * d * 0.785,
            d_eq: d,
            feret_min: d,
            feret_max: d,
            perimeter: d * 3.14,
            roundness: 1.0,
            solidity: 1.0,
            aspect: 1.0,
            mean_intensity: 0.0,
            max_intensity: 0.0,
            integrated_intensity: 0.0,
            border: false,
            estimated: false,
            neighbor_contact: false,
            group: 0,
        }
    }

    #[test]
    fn templates_set_different_practical_values() {
        let droplets = Protocol::template(Template::Droplets);
        let protein = Protocol::template(Template::Protein);
        let coloc = Protocol::template(Template::Colocalization);
        assert_eq!(droplets.protein_threshold, 1.5);
        assert_eq!(protein.protein_threshold, 2.0);
        assert_eq!(protein.params.channel, Channel::Green);
        assert_eq!(coloc.coloc_threshold_a, 30.0);
        assert_eq!(coloc.coloc_threshold_b, 30.0);
        assert_ne!(protein.checksum(), coloc.checksum());
    }
}
