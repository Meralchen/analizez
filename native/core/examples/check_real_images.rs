//! Check the ported analysis against the two real Perilipin/adipophilin crops.
//! Run from the repository root:
//!   cargo run --manifest-path native/Cargo.toml -p analizez-core --example check_real_images

use analizez_core::{analyze, image_stats, Channel, Params, Polarity};
use std::path::Path;

fn percentile(sorted: &[f32], fraction: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let position = (sorted.len() - 1) as f32 * fraction;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    if lower == upper {
        sorted[lower]
    } else {
        sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f32)
    }
}

fn main() {
    let cases = [
        ("perilipin-d.png", 195.0_f32, Channel::Red),
        ("perilipin-a.png", 178.0_f32, Channel::Green),
    ];
    for (name, bar_px, channel) in cases {
        let Some(path) = ["test-images", "../test-images", "../../test-images"]
            .iter()
            .map(|base| Path::new(base).join(name))
            .find(|path| path.exists())
        else {
            println!("{name}: nicht gefunden (test-images/ fehlt)");
            continue;
        };
        let image = match image::open(&path) {
            Ok(image) => image.to_rgba8(),
            Err(error) => {
                println!("{name}: konnte nicht gelesen werden: {error}");
                continue;
            }
        };
        let um_per_px = 20.0 / bar_px;
        let params = Params {
            polarity: Polarity::Auto,
            threshold_offset: 0,
            min_d: 0.8 / um_per_px,
            max_d: 8.0 / um_per_px,
            min_round: 0.55,
            min_solidity: 0.78,
            max_aspect: 0.0,
            split: true,
            flatten: true,
            exclude_border: true,
            channel,
            ..Params::default()
        };
        let result = match analyze(&image, &params) {
            Ok(result) => result,
            Err(error) => {
                println!("{name}: Analysefehler: {error}");
                continue;
            }
        };
        let mut values: Vec<f32> = result
            .blobs
            .iter()
            .map(|blob| blob.d_eq * um_per_px)
            .collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mean = if values.is_empty() {
            0.0
        } else {
            values.iter().sum::<f32>() / values.len() as f32
        };
        println!(
            "{name}: {} Kügelchen, Ø {:.2} µm, Median {:.2} µm, Schwelle {:.0}, {} Klumpen getrennt, zu klein {}, zu groß {}, nicht rund {}, Rand {} (Bild {}×{})",
            result.blobs.len(),
            mean,
            percentile(&values, 0.5),
            result.threshold,
            result.split_count,
            result.counts.too_small,
            result.counts.too_big,
            result.counts.not_round,
            result.counts.border,
            image.width(),
            image.height()
        );
        let fiji_params = Params {
            min_d: 0.0,
            max_d: 100_000.0,
            min_round: 0.0,
            min_solidity: 0.0,
            max_aspect: 0.0,
            split: false,
            exclude_border: false,
            ..params.clone()
        };
        if let Ok(fiji_like) = analyze(&image, &fiji_params) {
            let mut fiji_values: Vec<f32> = fiji_like.blobs.iter().map(|blob| blob.d_eq).collect();
            fiji_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let fiji_mean_area = fiji_like.blobs.iter().map(|blob| blob.area).sum::<f32>()
                / fiji_like.blobs.len().max(1) as f32;
            let fiji_coverage = fiji_like.blobs.iter().map(|blob| blob.area).sum::<f32>()
                / (fiji_like.width * fiji_like.height) as f32
                * 100.0;
            println!(
                "  Fiji-nah (keine Filter, Rand mit): {} Segmente · Fläche {:.1} px² · D_eq Mittel {:.2} px · Median {:.2} px · Bedeckung {:.2} %",
                fiji_like.blobs.len(),
                fiji_mean_area,
                fiji_values.iter().sum::<f32>() / fiji_values.len().max(1) as f32,
                percentile(&fiji_values, 0.5),
                fiji_coverage
            );
        }
        let stats = image_stats(&result.blobs, result.width, result.height, Some(um_per_px));
        let mask_coverage = result.mask.iter().filter(|value| **value != 0).count() as f32
            / (result.width * result.height) as f32
            * 100.0;
        let mean_area = result.blobs.iter().map(|blob| blob.area).sum::<f32>()
            / result.blobs.len().max(1) as f32;
        println!(
            "  Fläche {:.1} px² · D10/D50/D90 {:.2}/{:.2}/{:.2} µm · Bedeckung Objekte {:.2} % · Bedeckung Maske {:.2} % · Dichte {:.0}/mm² · CV {:.1} %",
            mean_area,
            stats.d10 * um_per_px,
            stats.d50 * um_per_px,
            stats.d90 * um_per_px,
            stats.coverage_percent,
            mask_coverage,
            stats.density_per_mm2,
            stats.cv_percent
        );
    }
}
