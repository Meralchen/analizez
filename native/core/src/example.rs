//! Synthetic images with a known droplet count and diameter.
//!
//! The images live in `examples/beispiel/` at the repository root and are
//! embedded so the app can offer them without an external folder.

use image::RgbaImage;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct ExampleTruth {
    pub file: String,
    pub count: usize,
    pub diameters_px: Vec<f32>,
    pub mean_diameter_um: f32,
}

#[derive(Clone, Debug, Deserialize)]
struct TruthFile {
    scale_um_per_px: f32,
    images: Vec<ExampleTruth>,
}

pub struct Example {
    pub name: &'static str,
    pub image: RgbaImage,
    pub truth: ExampleTruth,
    pub scale_um_per_px: f32,
}

pub fn truth() -> (f32, Vec<ExampleTruth>) {
    let parsed: TruthFile =
        serde_json::from_str(include_str!("../../../examples/beispiel/wahrheit.json"))
            .expect("wahrheit.json must be valid");
    (parsed.scale_um_per_px, parsed.images)
}

/// Decode all example images. Call this only when the user asks for them.
pub fn examples() -> Vec<Example> {
    let (scale, truths) = truth();
    let files: [(&'static str, &'static [u8]); 3] = [
        (
            "beispiel-01.png",
            include_bytes!("../../../examples/beispiel/beispiel-01.png"),
        ),
        (
            "beispiel-02.png",
            include_bytes!("../../../examples/beispiel/beispiel-02.png"),
        ),
        (
            "beispiel-03.png",
            include_bytes!("../../../examples/beispiel/beispiel-03.png"),
        ),
    ];
    files
        .into_iter()
        .filter_map(|(name, bytes)| {
            let truth = truths.iter().find(|truth| truth.file == name)?.clone();
            let image = image::load_from_memory(bytes).ok()?.to_rgba8();
            Some(Example {
                name,
                image,
                truth,
                scale_um_per_px: scale,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{analyze, Params};

    #[test]
    fn every_example_decodes_and_has_the_known_count() {
        let examples = examples();
        assert_eq!(examples.len(), 3);
        for example in &examples {
            assert_eq!(example.image.dimensions(), (640, 480));
            let result = analyze(&example.image, &Params::default()).expect("analysis");
            assert_eq!(
                result.blobs.len(),
                example.truth.count,
                "{}: expected {} droplets",
                example.name,
                example.truth.count
            );
            let mut measured: Vec<f32> = result.blobs.iter().map(|blob| blob.d_eq).collect();
            measured.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mut expected = example.truth.diameters_px.clone();
            expected.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            assert_eq!(measured.len(), expected.len());
            for (index, (got, want)) in measured.iter().zip(expected.iter()).enumerate() {
                assert!(
                    (got - want).abs() <= 1.0,
                    "{} droplet {}: measured {got:.2} px, expected {want:.2} px",
                    example.name,
                    index + 1
                );
            }
            let mean_um =
                measured.iter().sum::<f32>() / measured.len() as f32 * example.scale_um_per_px;
            assert!(
                (mean_um - example.truth.mean_diameter_um).abs() <= 0.5,
                "{}: mean {mean_um:.2} µm, expected {:.2} µm",
                example.name,
                example.truth.mean_diameter_um
            );
        }
    }
}
