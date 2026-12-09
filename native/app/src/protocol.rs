//! Reproducible analysis protocol (JSON).

use analizez_core::{Channel, Params};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const FORMAT: &str = "analizez-protocol";
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Protocol {
    pub format: String,
    pub version: u32,
    pub params: Params,
    pub scale_um_per_px: Option<f32>,
    pub scale_source: String,
    pub protein_channel: Channel,
    pub protein_threshold: f32,
    pub coloc_channel_a: Channel,
    pub coloc_channel_b: Channel,
    pub coloc_threshold_a: f32,
    pub coloc_threshold_b: f32,
    #[serde(default)]
    pub blind: bool,
    #[serde(default)]
    pub group: String,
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
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text =
            serde_json::to_string_pretty(self).map_err(|error| format!("JSON-Fehler: {error}"))?;
        std::fs::write(path, text).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("Lesen fehlgeschlagen: {error}"))?;
        let protocol: Protocol =
            serde_json::from_str(&text).map_err(|error| format!("Protokoll ungültig: {error}"))?;
        if protocol.format != FORMAT {
            return Err("Das ist kein analizez-Protokoll.".to_string());
        }
        Ok(protocol)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let mut protocol = Protocol::new(Params::default());
        protocol.scale_um_per_px = Some(0.45);
        let path = std::env::temp_dir().join(format!(
            "analizez-protocol-{}.json",
            std::process::id()
        ));
        protocol.save(&path).expect("save");
        let loaded = Protocol::load(&path).expect("load");
        assert_eq!(loaded.format, FORMAT);
        assert_eq!(loaded.scale_um_per_px, Some(0.45));
        let _ = std::fs::remove_file(path);
    }
}
