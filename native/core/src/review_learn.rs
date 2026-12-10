//! Small, explainable model trained from the human review decisions.
//!
//! It sorts uncertain candidates; it never deletes an object and never changes
//! a measurement. Every candidate still appears in the review list. The model is
//! a nearest-centre rule on four features: equivalent diameter, roundness,
//! solidity and mean brightness. Those are the numbers the sister sees in the
//! review list, so the order stays understandable.

use crate::analysis::Blob;
use serde::{Deserialize, Serialize};

pub const LEARN_FEATURES: usize = 4;
pub const FEATURE_NAMES_DE: [&str; LEARN_FEATURES] =
    ["Durchmesser", "Rundheit", "Solidität", "Helligkeit"];
pub const FEATURE_NAMES_EN: [&str; LEARN_FEATURES] =
    ["Diameter", "Roundness", "Solidity", "Brightness"];

/// At least this many confirmed and rejected examples are needed. Fewer labels
/// would only repeat the last click and look more certain than it is.
pub const MIN_PER_CLASS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LearnSample {
    pub features: [f32; LEARN_FEATURES],
    /// true = the sister said "Objekt", false = "Kein Objekt".
    pub label: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LearnModel {
    /// Centre of the confirmed objects.
    pub confirmed: [f32; LEARN_FEATURES],
    /// Centre of the rejected objects.
    pub rejected: [f32; LEARN_FEATURES],
    /// Robust spread per feature, so diameter does not dominate roundness.
    pub scale: [f32; LEARN_FEATURES],
    pub confirmed_count: usize,
    pub rejected_count: usize,
}

pub fn features(blob: &Blob) -> [f32; LEARN_FEATURES] {
    [
        blob.d_eq,
        blob.roundness,
        blob.solidity,
        blob.mean_intensity,
    ]
}

/// Build the model from all decisions. Returns `None` while either class has
/// fewer than `MIN_PER_CLASS` examples.
pub fn train(samples: &[LearnSample]) -> Option<LearnModel> {
    let confirmed: Vec<&LearnSample> = samples.iter().filter(|sample| sample.label).collect();
    let rejected: Vec<&LearnSample> = samples.iter().filter(|sample| !sample.label).collect();
    if confirmed.len() < MIN_PER_CLASS || rejected.len() < MIN_PER_CLASS {
        return None;
    }

    let centre = |group: &[&LearnSample]| {
        let mut out = [0f32; LEARN_FEATURES];
        for sample in group {
            for index in 0..LEARN_FEATURES {
                let value = sample.features[index];
                out[index] += if value.is_finite() { value } else { 0.0 };
            }
        }
        for value in &mut out {
            *value /= group.len() as f32;
        }
        out
    };

    let confirmed_centre = centre(&confirmed);
    let rejected_centre = centre(&rejected);

    // Interquartile range over all examples. It ignores outliers and is stable
    // with the small number of labels this app expects.
    let mut scale = [1f32; LEARN_FEATURES];
    for index in 0..LEARN_FEATURES {
        let mut values: Vec<f32> = samples
            .iter()
            .map(|sample| sample.features[index])
            .filter(|value| value.is_finite())
            .collect();
        if values.len() < 2 {
            continue;
        }
        values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let q1 = values[(values.len() as f32 * 0.25) as usize];
        let q3 = values[(values.len() as f32 * 0.75) as usize];
        scale[index] = (q3 - q1).abs().max(1e-3);
    }

    Some(LearnModel {
        confirmed: confirmed_centre,
        rejected: rejected_centre,
        scale,
        confirmed_count: confirmed.len(),
        rejected_count: rejected.len(),
    })
}

impl LearnModel {
    /// Positive means closer to the confirmed objects, negative closer to the
    /// rejected ones. The value is bounded to -1..=1.
    pub fn score(&self, features: [f32; LEARN_FEATURES]) -> f32 {
        let mut to_confirmed = 0f32;
        let mut to_rejected = 0f32;
        for index in 0..LEARN_FEATURES {
            let value = if features[index].is_finite() {
                features[index]
            } else {
                0.0
            };
            let scale = self.scale[index].max(1e-3);
            to_confirmed += ((value - self.confirmed[index]) / scale).powi(2);
            to_rejected += ((value - self.rejected[index]) / scale).powi(2);
        }
        let difference = (to_rejected - to_confirmed) / LEARN_FEATURES as f32;
        // A soft bound keeps the number readable and avoids huge values when a
        // candidate is far outside the learned range.
        (difference / (1.0 + difference.abs())).clamp(-1.0, 1.0)
    }

    pub fn is_object_like(&self, features: [f32; LEARN_FEATURES]) -> bool {
        self.score(features) >= 0.0
    }

    /// Stable order: best score first, ties by id. The result contains every
    /// item, so sorting can never hide a candidate.
    pub fn rank(&self, items: &[(usize, [f32; LEARN_FEATURES])]) -> Vec<usize> {
        let mut scored: Vec<(usize, f32)> = items
            .iter()
            .map(|(id, features)| (*id, self.score(*features)))
            .collect();
        scored.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        scored.into_iter().map(|(id, _)| id).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(label: bool, d: f32, roundness: f32, solidity: f32, brightness: f32) -> LearnSample {
        LearnSample {
            features: [d, roundness, solidity, brightness],
            label,
        }
    }

    fn learned() -> LearnModel {
        let mut samples = Vec::new();
        for index in 0..6 {
            samples.push(sample(true, 12.0 + index as f32, 0.9, 0.95, 80.0));
            samples.push(sample(false, 3.0 + index as f32 * 0.2, 0.4, 0.5, 180.0));
        }
        train(&samples).expect("model")
    }

    #[test]
    fn too_few_labels_give_no_model() {
        let mut samples = Vec::new();
        for index in 0..MIN_PER_CLASS - 1 {
            samples.push(sample(true, 10.0 + index as f32, 0.9, 0.9, 80.0));
            samples.push(sample(false, 3.0, 0.4, 0.5, 180.0));
        }
        assert!(train(&samples).is_none());
    }

    #[test]
    fn model_separates_confirmed_from_rejected() {
        let model = learned();
        let object = model.score([13.0, 0.9, 0.95, 80.0]);
        let reject = model.score([3.4, 0.4, 0.5, 180.0]);
        assert!(object > 0.0, "object score {object}");
        assert!(reject < 0.0, "reject score {reject}");
        assert!(model.is_object_like([13.0, 0.9, 0.95, 80.0]));
        assert!(!model.is_object_like([3.4, 0.4, 0.5, 180.0]));
    }

    #[test]
    fn score_is_bounded() {
        let model = learned();
        let score = model.score([1.0e9, -1.0e9, 0.0, 1.0e9]);
        assert!((-1.0..=1.0).contains(&score));
    }

    #[test]
    fn ranking_keeps_every_candidate() {
        let model = learned();
        let items = vec![
            (7, [13.0, 0.9, 0.95, 80.0]),
            (3, [3.4, 0.4, 0.5, 180.0]),
            (9, [8.0, 0.7, 0.8, 120.0]),
        ];
        let ranked = model.rank(&items);
        assert_eq!(ranked.len(), items.len());
        assert_eq!(ranked[0], 7);
        assert_eq!(ranked[2], 3);
        let mut sorted = ranked.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, vec![3, 7, 9]);
    }

    #[test]
    fn training_is_deterministic() {
        let samples = vec![
            sample(true, 10.0, 0.9, 0.95, 80.0),
            sample(true, 11.0, 0.9, 0.95, 82.0),
            sample(true, 12.0, 0.9, 0.95, 84.0),
            sample(true, 13.0, 0.9, 0.95, 86.0),
            sample(false, 3.0, 0.4, 0.5, 180.0),
            sample(false, 3.5, 0.4, 0.5, 180.0),
            sample(false, 4.0, 0.4, 0.5, 180.0),
            sample(false, 4.5, 0.4, 0.5, 180.0),
        ];
        assert_eq!(train(&samples), train(&samples));
    }

    #[test]
    fn non_finite_features_do_not_panic() {
        let model = learned();
        let score = model.score([f32::NAN, 0.9, f32::INFINITY, 80.0]);
        assert!(score.is_finite());
    }
}
