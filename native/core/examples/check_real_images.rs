//! Check the ported analysis against the two real Perilipin/adipophilin crops.
//! Run from the repository root:
//!   cargo run --manifest-path native/Cargo.toml -p analizez-core --example check_real_images

use analizez_core::{analyze, Channel, Params, Polarity};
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
        ("perilipin-d.png", 195.0_f32),
        ("perilipin-a.png", 178.0_f32),
    ];
    for (name, bar_px) in cases {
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
            split: true,
            flatten: true,
            exclude_border: true,
            channel: Channel::Luma,
        };
        let result = match analyze(&image, &params) {
            Ok(result) => result,
            Err(error) => {
                println!("{name}: Analysefehler: {error}");
                continue;
            }
        };
        let mut values: Vec<f32> = result.blobs.iter().map(|blob| blob.d_eq * um_per_px).collect();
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
    }
}
