//! Persist the decisions from the review list and build the small pre-sort
//! model.
//!
//! The file stays in the local user data directory. Nothing is uploaded. The
//! model only changes the order in the review list; it never removes a
//! candidate and never changes the count.

use analizez_core::{LearnModel, LearnSample, LEARN_FEATURES};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StoredSample {
    image: String,
    blob_id: usize,
    features: [f32; LEARN_FEATURES],
    label: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct LearningFile {
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    samples: Vec<StoredSample>,
}

pub struct Learning {
    samples: Vec<StoredSample>,
    enabled: bool,
    model: Option<LearnModel>,
    status: String,
}

impl Default for Learning {
    fn default() -> Self {
        Self::new()
    }
}

impl Learning {
    pub fn new() -> Self {
        let mut learning = Self {
            samples: Vec::new(),
            enabled: false,
            model: None,
            status: String::new(),
        };
        if let Some(path) = storage_path() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Ok(file) = serde_json::from_str::<LearningFile>(&text) {
                    learning.samples = file.samples;
                    learning.enabled = file.enabled;
                }
            }
        }
        learning.rebuild();
        learning
    }

    pub fn count(&self) -> usize {
        self.samples.len()
    }

    pub fn confirmed(&self) -> usize {
        self.samples.iter().filter(|sample| sample.label).count()
    }

    pub fn rejected(&self) -> usize {
        self.samples.len() - self.confirmed()
    }

    pub fn model(&self) -> Option<&LearnModel> {
        self.model.as_ref()
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, value: bool) {
        self.enabled = value && self.model.is_some();
        self.save();
    }

    /// True when the switch can be used. Without a model the toggle stays off.
    pub fn ready(&self) -> bool {
        self.model.is_some()
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    /// Replace the decision for this object. A later change of mind replaces
    /// the old label instead of adding a second, contradictory example.
    pub fn record(
        &mut self,
        image: &str,
        blob_id: usize,
        features: [f32; LEARN_FEATURES],
        label: bool,
    ) {
        self.record_memory(image, blob_id, features, label);
        self.save();
    }

    fn record_memory(
        &mut self,
        image: &str,
        blob_id: usize,
        features: [f32; LEARN_FEATURES],
        label: bool,
    ) {
        if features.iter().any(|value| !value.is_finite()) {
            return;
        }
        if let Some(sample) = self
            .samples
            .iter_mut()
            .find(|sample| sample.image == image && sample.blob_id == blob_id)
        {
            sample.features = features;
            sample.label = label;
        } else {
            self.samples.push(StoredSample {
                image: image.to_string(),
                blob_id,
                features,
                label,
            });
        }
        self.rebuild();
    }

    pub fn reset(&mut self) {
        self.samples.clear();
        self.enabled = false;
        self.model = None;
        self.save();
    }

    fn rebuild(&mut self) {
        let samples: Vec<LearnSample> = self
            .samples
            .iter()
            .map(|sample| LearnSample {
                features: sample.features,
                label: sample.label,
            })
            .collect();
        self.model = analizez_core::review_learn(&samples);
        if self.model.is_none() {
            self.enabled = false;
        }
    }

    fn save(&mut self) {
        let Some(path) = storage_path() else {
            self.status = "Kein Datenordner gefunden.".to_string();
            return;
        };
        if let Some(parent) = path.parent() {
            if let Err(error) = std::fs::create_dir_all(parent) {
                self.status = format!("Lernstand nicht gespeichert: {error}");
                return;
            }
        }
        let file = LearningFile {
            enabled: self.enabled,
            samples: self.samples.clone(),
        };
        match serde_json::to_string_pretty(&file)
            .map_err(|error| error.to_string())
            .and_then(|text| std::fs::write(&path, text).map_err(|error| error.to_string()))
        {
            Ok(()) => self.status.clear(),
            Err(error) => self.status = format!("Lernstand nicht gespeichert: {error}"),
        }
    }
}

fn storage_path() -> Option<PathBuf> {
    dirs::data_dir().map(|directory| directory.join("analizez").join("review-learning.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn learning() -> Learning {
        Learning {
            samples: Vec::new(),
            enabled: false,
            model: None,
            status: String::new(),
        }
    }

    fn add(learning: &mut Learning, id: usize, label: bool, d: f32) {
        learning.record_memory(
            "bild.png",
            id,
            [d, if label { 0.9 } else { 0.4 }, if label { 0.95 } else { 0.5 }, 120.0],
            label,
        );
    }

    #[test]
    fn a_model_needs_both_classes() {
        let mut learning = learning();
        for id in 0..8 {
            add(&mut learning, id, true, 12.0 + id as f32);
        }
        assert!(!learning.ready());
        assert!(learning.model().is_none());
        assert_eq!(learning.confirmed(), 8);
        assert_eq!(learning.rejected(), 0);
    }

    #[test]
    fn enough_decisions_build_a_model() {
        let mut learning = learning();
        for id in 0..6 {
            add(&mut learning, id, true, 12.0 + id as f32);
            add(&mut learning, id + 100, false, 3.0 + id as f32 * 0.2);
        }
        assert!(learning.ready());
        assert_eq!(learning.count(), 12);
        assert_eq!(learning.confirmed(), 6);
        assert_eq!(learning.rejected(), 6);
    }

    #[test]
    fn a_changed_decision_replaces_the_old_one() {
        let mut learning = learning();
        add(&mut learning, 1, true, 12.0);
        add(&mut learning, 1, false, 12.0);
        assert_eq!(learning.count(), 1);
        assert_eq!(learning.rejected(), 1);
    }

    #[test]
    fn reset_clears_decisions_and_switches_off() {
        let mut learning = learning();
        for id in 0..6 {
            add(&mut learning, id, true, 12.0);
            add(&mut learning, id + 100, false, 3.0);
        }
        learning.enabled = true;
        learning.reset();
        assert_eq!(learning.count(), 0);
        assert!(!learning.enabled());
        assert!(!learning.ready());
    }

    #[test]
    fn non_finite_features_are_ignored() {
        let mut learning = learning();
        learning.record_memory("bild.png", 1, [f32::NAN, 0.9, 0.9, 100.0], true);
        assert_eq!(learning.count(), 0);
    }
}
