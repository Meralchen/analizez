//! Small candidate classifier. The fixed public API is in `native/API.md`.

use crate::analysis::Blob;
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const FEATURES: usize = 8;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sample {
    pub features: [f32; FEATURES],
    pub label: bool,
    pub image: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogisticModel {
    pub weights: [f32; FEATURES],
    pub bias: f32,
    pub mean: [f32; FEATURES],
    pub scale: [f32; FEATURES],
}

impl LogisticModel {
    pub fn predict(&self, features: &[f32; FEATURES]) -> f32 {
        let mut z = self.bias as f64;
        for i in 0..FEATURES {
            let scale = if self.scale[i].abs() < 1e-6 {
                1.0
            } else {
                self.scale[i]
            };
            let normalized = (features[i] - self.mean[i]) / scale;
            z += self.weights[i] as f64 * normalized as f64;
        }
        (1.0 / (1.0 + (-z).exp())) as f32
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("Modellordner konnte nicht angelegt werden: {error}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|error| format!("Modell konnte nicht geschrieben werden: {error}"))?;
        std::fs::write(path, json)
            .map_err(|error| format!("Modell konnte nicht gespeichert werden: {error}"))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("Modell konnte nicht gelesen werden: {error}"))?;
        serde_json::from_str(&text)
            .map_err(|error| format!("Modellformat ist ungültig: {error}"))
    }
}

#[derive(Clone, Debug)]
pub struct TrainReport {
    pub model: LogisticModel,
    pub accuracy: f32,
    pub train_accuracy: f32,
    pub positives: usize,
    pub negatives: usize,
    pub test_positives: usize,
    pub test_negatives: usize,
}

/// Features: area, equivalent diameter, roundness, solidity, border,
/// mean luminance inside, luminance standard deviation inside, and
/// inside-minus-ring contrast.
///
/// The disk and ring are sampled on a grid with a fixed work cap, so a large
/// droplet does not cost more than a small one.
pub fn features(image: &RgbaImage, blob: &Blob) -> [f32; FEATURES] {
    let (width, height) = image.dimensions();
    let radius = (blob.d_eq * 0.5).max(1.0);
    let outer = radius * 1.6;
    let inner_ring = radius * 1.15;
    let step = ((outer * 2.0) / 72.0).ceil().max(1.0);

    let mut inside_sum = 0.0f64;
    let mut inside_sq = 0.0f64;
    let mut inside_count = 0usize;
    let mut ring_sum = 0.0f64;
    let mut ring_count = 0usize;

    if width > 0 && height > 0 {
        let x0 = (blob.cx - outer).floor().max(0.0) as i32;
        let y0 = (blob.cy - outer).floor().max(0.0) as i32;
        let x1 = (blob.cx + outer).ceil().min(width as f32 - 1.0) as i32;
        let y1 = (blob.cy + outer).ceil().min(height as f32 - 1.0) as i32;

        let mut y = y0 as f32;
        while y <= y1 as f32 {
            let mut x = x0 as f32;
            while x <= x1 as f32 {
                let dx = x - blob.cx;
                let dy = y - blob.cy;
                let distance_sq = dx * dx + dy * dy;
                let in_disk = distance_sq <= radius * radius;
                let in_ring =
                    distance_sq >= inner_ring * inner_ring && distance_sq <= outer * outer;
                if in_disk || in_ring {
                    let px = x.round().clamp(0.0, width as f32 - 1.0) as u32;
                    let py = y.round().clamp(0.0, height as f32 - 1.0) as u32;
                    let pixel = image.get_pixel(px, py);
                    let luminance = 0.299 * pixel[0] as f64
                        + 0.587 * pixel[1] as f64
                        + 0.114 * pixel[2] as f64;
                    if in_disk {
                        inside_sum += luminance;
                        inside_sq += luminance * luminance;
                        inside_count += 1;
                    } else {
                        ring_sum += luminance;
                        ring_count += 1;
                    }
                }
                x += step;
            }
            y += step;
        }
    }

    let mean_inside = if inside_count > 0 {
        (inside_sum / inside_count as f64) as f32
    } else {
        0.0
    };
    let variance = if inside_count > 1 {
        (inside_sq / inside_count as f64 - (mean_inside as f64).powi(2)).max(0.0)
    } else {
        0.0
    };
    let std_inside = variance.sqrt() as f32;
    let mean_ring = if ring_count > 0 {
        (ring_sum / ring_count as f64) as f32
    } else {
        mean_inside
    };

    [
        blob.area,
        blob.d_eq,
        blob.roundness,
        blob.solidity,
        if blob.border { 1.0 } else { 0.0 },
        mean_inside,
        std_inside,
        mean_inside - mean_ring,
    ]
}

/// Train a small L2 logistic regression on labelled candidate features.
///
/// The train/test split is by image, never by patch. At least two images are
/// required; both classes must appear in the training and test parts.
pub fn train(samples: &[Sample]) -> Result<TrainReport, String> {
    let positives = samples.iter().filter(|sample| sample.label).count();
    let negatives = samples.len().saturating_sub(positives);
    if positives < 6 || negatives < 6 {
        return Err(format!(
            "Bitte mindestens 6 Tröpfchen und 6 andere Beispiele markieren (aktuell {positives} und {negatives})."
        ));
    }

    let mut names: Vec<String> = samples.iter().map(|sample| sample.image.clone()).collect();
    names.sort();
    names.dedup();
    if names.len() < 2 {
        return Err(
            "Bitte Beispiele aus mindestens zwei Bildern markieren. Sonst gibt es keine echte Prüfung."
                .to_string(),
        );
    }

    let test_names = choose_test_names(samples, &names).ok_or_else(|| {
        "Die Beispiele lassen sich nicht nach Bild in Training und Prüfung trennen. Bitte auf mindestens zwei Bildern beide Klassen markieren."
            .to_string()
    })?;

    let train: Vec<&Sample> = samples
        .iter()
        .filter(|sample| !test_names.iter().any(|name| name == &sample.image))
        .collect();
    let test: Vec<&Sample> = samples
        .iter()
        .filter(|sample| test_names.iter().any(|name| name == &sample.image))
        .collect();
    if train.is_empty() || test.is_empty() {
        return Err("Die Aufteilung in Training und Prüfung ist leer.".to_string());
    }

    let mut mean = [0.0f64; FEATURES];
    for sample in &train {
        for i in 0..FEATURES {
            mean[i] += sample.features[i] as f64;
        }
    }
    for value in &mut mean {
        *value /= train.len() as f64;
    }

    let mut scale = [1.0f64; FEATURES];
    for i in 0..FEATURES {
        let mut variance = 0.0f64;
        for sample in &train {
            let difference = sample.features[i] as f64 - mean[i];
            variance += difference * difference;
        }
        variance /= train.len() as f64;
        scale[i] = variance.sqrt().max(1e-6);
    }

    let mut weights = [0.0f64; FEATURES];
    let mut bias = 0.0f64;
    let learning_rate = 0.15;
    let l2 = 0.01;
    let iterations = 800;

    for _ in 0..iterations {
        let mut gradient_weights = [0.0f64; FEATURES];
        let mut gradient_bias = 0.0f64;
        for sample in &train {
            let mut z = bias;
            for i in 0..FEATURES {
                z += weights[i] * ((sample.features[i] as f64 - mean[i]) / scale[i]);
            }
            let prediction = sigmoid(z);
            let error = prediction - if sample.label { 1.0 } else { 0.0 };
            for i in 0..FEATURES {
                gradient_weights[i] +=
                    error * ((sample.features[i] as f64 - mean[i]) / scale[i]);
            }
            gradient_bias += error;
        }
        for i in 0..FEATURES {
            weights[i] -= learning_rate
                * (gradient_weights[i] / train.len() as f64 + l2 * weights[i]);
        }
        bias -= learning_rate * gradient_bias / train.len() as f64;
    }

    let model = LogisticModel {
        weights: weights.map(|value| value as f32),
        bias: bias as f32,
        mean: mean.map(|value| value as f32),
        scale: scale.map(|value| value as f32),
    };

    let train_accuracy = accuracy(&model, &train);
    let accuracy = accuracy(&model, &test);
    let test_positives = test.iter().filter(|sample| sample.label).count();
    let test_negatives = test.len().saturating_sub(test_positives);

    Ok(TrainReport {
        model,
        accuracy,
        train_accuracy,
        positives,
        negatives,
        test_positives,
        test_negatives,
    })
}

fn choose_test_names(samples: &[Sample], names: &[String]) -> Option<Vec<String>> {
    let mut primary: Vec<String> = names
        .iter()
        .filter(|name| hash_name(name) % 5 == 0)
        .cloned()
        .collect();
    if primary.is_empty() {
        primary.push(names[names.len() - 1].clone());
    }
    if valid_split(samples, &primary) {
        return Some(primary);
    }

    for name in names {
        let test = vec![name.clone()];
        if valid_split(samples, &test) {
            return Some(test);
        }
    }
    None
}

fn valid_split(samples: &[Sample], test_names: &[String]) -> bool {
    let in_test = |sample: &&Sample| test_names.iter().any(|name| name == &sample.image);
    let train_positives = samples
        .iter()
        .filter(|sample| !in_test(sample) && sample.label)
        .count();
    let train_negatives = samples
        .iter()
        .filter(|sample| !in_test(sample) && !sample.label)
        .count();
    let test_positives = samples
        .iter()
        .filter(|sample| in_test(sample) && sample.label)
        .count();
    let test_negatives = samples
        .iter()
        .filter(|sample| in_test(sample) && !sample.label)
        .count();
    train_positives > 0 && train_negatives > 0 && test_positives > 0 && test_negatives > 0
}

fn accuracy(model: &LogisticModel, samples: &[&Sample]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let correct = samples
        .iter()
        .filter(|sample| (model.predict(&sample.features) >= 0.5) == sample.label)
        .count();
    correct as f32 / samples.len() as f32
}

fn sigmoid(value: f64) -> f64 {
    1.0 / (1.0 + (-value).exp())
}

fn hash_name(name: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in name.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn blob(center_x: f32, center_y: f32, diameter: f32, area: f32) -> Blob {
        Blob {
            id: 1,
            cx: center_x,
            cy: center_y,
            area,
            d_eq: diameter,
            feret_min: diameter,
            feret_max: diameter,
            perimeter: std::f32::consts::PI * diameter,
            roundness: 0.9,
            solidity: 0.95,
            aspect: 1.0,
            mean_intensity: 100.0,
            max_intensity: 120.0,
            integrated_intensity: 100.0,
            border: false,
            estimated: false,
            group: 0,
        }
    }

    fn sample(image: &str, label: bool, index: usize) -> Sample {
        let features = [
            if label { 100.0 } else { 50.0 } + index as f32,
            if label { 12.0 } else { 8.0 },
            0.9,
            0.95,
            0.0,
            if label { 70.0 } else { 170.0 },
            if label { 10.0 } else { 20.0 },
            if label { -80.0 } else { 60.0 },
        ];
        Sample {
            features,
            label,
            image: image.to_string(),
            kind: if label { "Tröpfchen" } else { "Kern" }.to_string(),
        }
    }

    fn separable_samples() -> Vec<Sample> {
        let mut samples = Vec::new();
        for image in ["a.png", "b.png"] {
            for index in 0..8 {
                samples.push(sample(image, true, index));
                samples.push(sample(image, false, index));
            }
        }
        samples
    }

    #[test]
    fn features_are_finite_and_detect_dark_droplet() {
        let mut image = RgbaImage::from_pixel(64, 64, Rgba([230, 230, 230, 255]));
        for y in 24..40 {
            for x in 24..40 {
                let dx = x as f32 - 32.0;
                let dy = y as f32 - 32.0;
                if dx * dx + dy * dy <= 64.0 {
                    image.put_pixel(x, y, Rgba([40, 40, 40, 255]));
                }
            }
        }

        let features = features(&image, &blob(32.0, 32.0, 16.0, 200.0));
        assert!(features.iter().all(|value| value.is_finite()));
        assert!(
            features[5] < 100.0,
            "inside mean should be dark: {}",
            features[5]
        );
        assert!(
            features[7] < 0.0,
            "inside-minus-ring should be negative: {}",
            features[7]
        );
    }

    #[test]
    fn trains_separable_data_and_reports_test_classes() {
        let report = train(&separable_samples()).expect("training should succeed");
        assert!(report.accuracy >= 0.75, "test accuracy {}", report.accuracy);
        assert!(report.train_accuracy >= 0.75);
        assert!(report.test_positives > 0);
        assert!(report.test_negatives > 0);
        assert!(report.positives >= 6);
        assert!(report.negatives >= 6);

        let positive = sample("a.png", true, 0);
        let negative = sample("a.png", false, 0);
        assert!(report.model.predict(&positive.features) > 0.6);
        assert!(report.model.predict(&negative.features) < 0.4);
    }

    #[test]
    fn rejects_too_few_labels() {
        let mut samples = Vec::new();
        for index in 0..5 {
            samples.push(sample("a.png", true, index));
            samples.push(sample("a.png", false, index));
        }
        assert!(train(&samples).is_err());
    }

    #[test]
    fn rejects_a_single_image() {
        let mut samples = Vec::new();
        for index in 0..7 {
            samples.push(sample("a.png", true, index));
            samples.push(sample("a.png", false, index));
        }
        assert!(train(&samples).is_err());
    }

    #[test]
    fn model_round_trips_through_json() {
        let report = train(&separable_samples()).expect("training should succeed");
        let path = std::env::temp_dir().join(format!(
            "analizez-model-test-{}.json",
            std::process::id()
        ));
        report.model.save(&path).expect("save model");
        let loaded = LogisticModel::load(&path).expect("load model");
        let features = sample("a.png", true, 0).features;
        let difference = (report.model.predict(&features) - loaded.predict(&features)).abs();
        assert!(difference < 1e-5);
        let _ = std::fs::remove_file(path);
    }
}
