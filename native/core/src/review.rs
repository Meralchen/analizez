//! Review layer for uncertain objects.
//!
//! The classical detector is unchanged. This module only splits its result into
//! certain objects and candidates that a human must check before they count.
//! It never removes objects by itself and never changes a measurement.

use crate::analysis::{AnalysisResult, Blob, Params};
use crate::threshold::Uniformity;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewReason {
    Split,
    Touching,
    Border,
    TooSmall,
    TooBig,
    ShapeLimit,
    LowContrast,
    /// Reserved for image-level warnings. The review function reports these in
    /// `image_warnings` instead of attaching them to every object.
    ImageWarning,
}

impl ReviewReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::Split => "split",
            Self::Touching => "touching",
            Self::Border => "border",
            Self::TooSmall => "too_small",
            Self::TooBig => "too_big",
            Self::ShapeLimit => "shape",
            Self::LowContrast => "low_contrast",
            Self::ImageWarning => "image_warning",
        }
    }

    pub fn de(self) -> &'static str {
        match self {
            Self::Split => "Geteiltes Objekt",
            Self::Touching => "Berührt Nachbar",
            Self::Border => "Am Bildrand",
            Self::TooSmall => "Zu klein (Grenzfall)",
            Self::TooBig => "Zu groß (Grenzfall)",
            Self::ShapeLimit => "Nahe an der Formgrenze",
            Self::LowContrast => "Schwacher Kontrast",
            Self::ImageWarning => "Bildwarnung",
        }
    }

    pub fn en(self) -> &'static str {
        match self {
            Self::Split => "Split object",
            Self::Touching => "Touches neighbour",
            Self::Border => "At image edge",
            Self::TooSmall => "Too small (borderline)",
            Self::TooBig => "Too big (borderline)",
            Self::ShapeLimit => "Near shape limit",
            Self::LowContrast => "Low contrast",
            Self::ImageWarning => "Image warning",
        }
    }

    fn score(self) -> f32 {
        match self {
            Self::Split => 0.40,
            Self::Touching => 0.35,
            Self::Border => 0.25,
            Self::TooSmall => 0.25,
            Self::TooBig => 0.25,
            Self::ShapeLimit => 0.20,
            Self::LowContrast => 0.20,
            Self::ImageWarning => 0.10,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReviewCandidate {
    pub blob_id: usize,
    pub reasons: Vec<ReviewReason>,
    /// 0..1, higher means more uncertain. Capped at 1.
    pub score: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReviewReport {
    pub sure_ids: Vec<usize>,
    pub uncertain: Vec<ReviewCandidate>,
    pub image_warnings: Vec<String>,
}

impl ReviewReport {
    pub fn is_uncertain(&self, blob_id: usize) -> bool {
        self.uncertain
            .iter()
            .any(|candidate| candidate.blob_id == blob_id)
    }
}

/// Counts after a human review.
///
/// `sure` are objects the detector considers stable. `confirmed` and `rejected`
/// are decisions on uncertain candidates. `open` candidates are not counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewSummary {
    pub sure: usize,
    pub confirmed: usize,
    pub rejected: usize,
    pub open: usize,
}

impl ReviewSummary {
    /// The only count that may be reported as the final object count.
    pub fn final_count(self) -> usize {
        self.sure + self.confirmed
    }
}

/// Per-object review state for exports. Indexed by blob id.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewState {
    /// A stable object the detector counted without a question.
    Sure,
    /// An uncertain candidate without a decision yet.
    #[default]
    Open,
    Confirmed,
    Rejected,
}

impl ReviewState {
    pub fn de(self) -> &'static str {
        match self {
            Self::Sure => "sicher",
            Self::Open => "offen",
            Self::Confirmed => "bestätigt",
            Self::Rejected => "aussortiert",
        }
    }

    pub fn en(self) -> &'static str {
        match self {
            Self::Sure => "sure",
            Self::Open => "open",
            Self::Confirmed => "confirmed",
            Self::Rejected => "rejected",
        }
    }
}

/// Build the per-object state list for CSV and Excel. The result is indexed by
/// blob id; objects the report does not mention stay `Open`.
pub fn states(report: &ReviewReport, decisions: &[Option<bool>]) -> Vec<ReviewState> {
    let length = report
        .sure_ids
        .iter()
        .copied()
        .chain(report.uncertain.iter().map(|candidate| candidate.blob_id))
        .max()
        .map(|id| id + 1)
        .unwrap_or(0);
    let mut out = vec![ReviewState::Open; length];
    for id in &report.sure_ids {
        if let Some(state) = out.get_mut(*id) {
            *state = ReviewState::Sure;
        }
    }
    for candidate in &report.uncertain {
        if let Some(state) = out.get_mut(candidate.blob_id) {
            *state = match decisions.get(candidate.blob_id).copied().flatten() {
                Some(true) => ReviewState::Confirmed,
                Some(false) => ReviewState::Rejected,
                None => ReviewState::Open,
            };
        }
    }
    out
}

/// Classify objects without changing the detector result.
///
/// Rules are deliberately conservative: a near limit is a question, not a
/// rejection. Border objects only appear when the caller asked to keep them.
pub fn review(
    result: &AnalysisResult,
    params: &Params,
    uniformity: Option<&Uniformity>,
) -> ReviewReport {
    let mut sure_ids = Vec::new();
    let mut uncertain = Vec::new();

    for blob in &result.blobs {
        let reasons = reasons(blob, result, params);
        if reasons.is_empty() {
            sure_ids.push(blob.id);
        } else {
            let score = reasons
                .iter()
                .map(|reason| reason.score())
                .sum::<f32>()
                .min(1.0);
            uncertain.push(ReviewCandidate {
                blob_id: blob.id,
                reasons,
                score,
            });
        }
    }

    sure_ids.sort_unstable();
    uncertain.sort_by_key(|candidate| candidate.blob_id);

    let mut image_warnings = Vec::new();
    if let Some(warning) = &result.polarity_warning {
        image_warnings.push(warning.clone());
    }
    if let Some(warning) = &result.sharpness_warning {
        image_warnings.push(warning.clone());
    }
    if let Some(uniformity) = uniformity {
        if let Some(warning) = &uniformity.warning {
            image_warnings.push(warning.clone());
        }
    }
    image_warnings.sort();
    image_warnings.dedup();

    ReviewReport {
        sure_ids,
        uncertain,
        image_warnings,
    }
}

/// `decisions` is indexed by `blob_id`. A missing or `None` entry is open.
/// Every uncertain id must fit in the slice to be counted.
pub fn summary(report: &ReviewReport, decisions: &[Option<bool>]) -> ReviewSummary {
    let mut out = ReviewSummary {
        sure: report.sure_ids.len(),
        ..Default::default()
    };
    for candidate in &report.uncertain {
        match decisions.get(candidate.blob_id).copied().flatten() {
            Some(true) => out.confirmed += 1,
            Some(false) => out.rejected += 1,
            None => out.open += 1,
        }
    }
    out
}

fn reasons(blob: &Blob, result: &AnalysisResult, params: &Params) -> Vec<ReviewReason> {
    let mut reasons = Vec::new();
    let mut add = |reason: ReviewReason| {
        if !reasons.contains(&reason) {
            reasons.push(reason);
        }
    };

    if blob.estimated {
        add(ReviewReason::Split);
    }
    if blob.neighbor_contact {
        add(ReviewReason::Touching);
    }
    if blob.border && !params.exclude_border {
        add(ReviewReason::Border);
    }

    let min_d = params.min_d.max(0.0);
    if min_d > 0.0 && blob.d_eq <= min_d * 1.12 {
        add(ReviewReason::TooSmall);
    }
    let max_d = params.max_d;
    if max_d.is_finite() && max_d > 0.0 && blob.d_eq >= max_d * 0.88 {
        add(ReviewReason::TooBig);
    }

    let near_round = params.min_round > 0.0 && (blob.roundness - params.min_round).abs() <= 0.04;
    let near_solidity =
        params.min_solidity > 0.0 && (blob.solidity - params.min_solidity).abs() <= 0.04;
    if near_round || near_solidity {
        add(ReviewReason::ShapeLimit);
    }

    if result.threshold.is_finite()
        && blob.mean_intensity.is_finite()
        && (blob.mean_intensity - result.threshold).abs() <= 6.0
    {
        add(ReviewReason::LowContrast);
    }

    reasons
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{AnalysisResult, Blob, Counts, Params, Polarity};
    use crate::threshold::Method;

    fn blob(id: usize, d_eq: f32, roundness: f32, solidity: f32, mean: f32) -> Blob {
        Blob {
            id,
            cx: 10.0,
            cy: 10.0,
            area: std::f32::consts::PI * (d_eq / 2.0).powi(2),
            d_eq,
            feret_min: d_eq,
            feret_max: d_eq,
            perimeter: std::f32::consts::PI * d_eq,
            roundness,
            solidity,
            aspect: 1.0,
            mean_intensity: mean,
            max_intensity: mean + 10.0,
            integrated_intensity: mean * 100.0,
            border: false,
            estimated: false,
            neighbor_contact: false,
            group: 0,
        }
    }

    fn result(blobs: Vec<Blob>) -> AnalysisResult {
        AnalysisResult {
            width: 100,
            height: 100,
            blobs,
            mask: Vec::new(),
            threshold: 50.0,
            threshold_otsu: 50.0,
            threshold_triangle: 48.0,
            threshold_method: Method::Otsu,
            polarity: Polarity::Dark,
            polarity_warning: None,
            focus: 100.0,
            sharpness_warning: None,
            split_count: 0,
            counts: Counts::default(),
            tiles: 1,
        }
    }

    fn params() -> Params {
        Params {
            min_d: 3.0,
            max_d: 100.0,
            min_round: 0.5,
            min_solidity: 0.7,
            ..Default::default()
        }
    }

    #[test]
    fn a_clear_object_is_sure() {
        let report = review(
            &result(vec![blob(1, 20.0, 0.9, 0.95, 120.0)]),
            &params(),
            None,
        );
        assert_eq!(report.sure_ids, vec![1]);
        assert!(report.uncertain.is_empty());
    }

    #[test]
    fn split_objects_are_uncertain() {
        let mut candidate = blob(1, 20.0, 0.9, 0.95, 120.0);
        candidate.estimated = true;
        let report = review(&result(vec![candidate]), &params(), None);
        assert_eq!(report.uncertain.len(), 1);
        assert!(report.uncertain[0].reasons.contains(&ReviewReason::Split));
        assert!((report.uncertain[0].score - 0.40).abs() < 1e-6);
    }

    #[test]
    fn touching_objects_are_flagged_even_without_a_split() {
        let mut candidate = blob(1, 20.0, 0.9, 0.95, 120.0);
        candidate.neighbor_contact = true;
        let report = review(&result(vec![candidate]), &params(), None);
        assert_eq!(report.uncertain.len(), 1);
        assert!(report.uncertain[0]
            .reasons
            .contains(&ReviewReason::Touching));
    }

    #[test]
    fn border_objects_are_only_uncertain_when_they_are_kept() {
        let mut candidate = blob(1, 20.0, 0.9, 0.95, 120.0);
        candidate.border = true;
        let kept = Params {
            exclude_border: false,
            ..params()
        };
        let report = review(&result(vec![candidate.clone()]), &kept, None);
        assert!(report.uncertain[0].reasons.contains(&ReviewReason::Border));
        let excluded = Params {
            exclude_border: true,
            ..params()
        };
        let report = review(&result(vec![candidate]), &excluded, None);
        assert_eq!(report.sure_ids, vec![1]);
    }

    #[test]
    fn objects_near_a_size_limit_are_uncertain() {
        let report = review(
            &result(vec![
                blob(1, 3.3, 0.9, 0.95, 120.0),
                blob(2, 95.0, 0.9, 0.95, 120.0),
            ]),
            &params(),
            None,
        );
        assert_eq!(report.uncertain.len(), 2);
        assert!(report.uncertain[0]
            .reasons
            .contains(&ReviewReason::TooSmall));
        assert!(report.uncertain[1]
            .reasons
            .contains(&ReviewReason::TooBig));
    }

    #[test]
    fn objects_near_a_shape_limit_are_uncertain() {
        let report = review(
            &result(vec![blob(1, 20.0, 0.53, 0.95, 120.0)]),
            &params(),
            None,
        );
        assert!(report.uncertain[0]
            .reasons
            .contains(&ReviewReason::ShapeLimit));
    }

    #[test]
    fn low_contrast_objects_are_uncertain() {
        let report = review(
            &result(vec![blob(1, 20.0, 0.9, 0.95, 54.0)]),
            &params(),
            None,
        );
        assert!(report.uncertain[0]
            .reasons
            .contains(&ReviewReason::LowContrast));
    }

    #[test]
    fn image_warnings_do_not_mark_every_object() {
        let mut analysis = result(vec![blob(1, 20.0, 0.9, 0.95, 120.0)]);
        analysis.polarity_warning = Some("Polarity is close to a tie".to_string());
        let report = review(&analysis, &params(), None);
        assert_eq!(report.sure_ids, vec![1]);
        assert!(report.uncertain.is_empty());
        assert_eq!(report.image_warnings.len(), 1);
    }

    #[test]
    fn summary_counts_only_sure_and_confirmed() {
        let mut split = blob(2, 20.0, 0.9, 0.95, 120.0);
        split.estimated = true;
        let mut border = blob(3, 20.0, 0.9, 0.95, 120.0);
        border.border = true;
        let kept = Params {
            exclude_border: false,
            ..params()
        };
        let report = review(
            &result(vec![blob(1, 20.0, 0.9, 0.95, 120.0), split, border]),
            &kept,
            None,
        );
        let summary = summary(&report, &[None, None, Some(true), Some(false)]);
        assert_eq!(summary.sure, 1);
        assert_eq!(summary.confirmed, 1);
        assert_eq!(summary.rejected, 1);
        assert_eq!(summary.open, 0);
        assert_eq!(summary.final_count(), 2);
    }

    #[test]
    fn open_uncertain_objects_are_not_counted() {
        let mut split = blob(2, 20.0, 0.9, 0.95, 120.0);
        split.estimated = true;
        let report = review(
            &result(vec![blob(1, 20.0, 0.9, 0.95, 120.0), split]),
            &params(),
            None,
        );
        let summary = summary(&report, &[None, None, None]);
        assert_eq!(summary.open, 1);
        assert_eq!(summary.final_count(), 1);
    }

    #[test]
    fn export_states_follow_the_decisions() {
        let mut split = blob(2, 20.0, 0.9, 0.95, 120.0);
        split.estimated = true;
        let mut border = blob(3, 20.0, 0.9, 0.95, 120.0);
        border.border = true;
        let kept = Params {
            exclude_border: false,
            ..params()
        };
        let report = review(
            &result(vec![blob(1, 20.0, 0.9, 0.95, 120.0), split, border]),
            &kept,
            None,
        );
        let states = states(&report, &[None, None, Some(true), Some(false)]);
        assert_eq!(states[1], ReviewState::Sure);
        assert_eq!(states[2], ReviewState::Confirmed);
        assert_eq!(states[3], ReviewState::Rejected);
        assert_eq!(states.len(), 4);
    }

    #[test]
    fn export_state_defaults_to_open_without_a_decision() {
        let mut split = blob(1, 20.0, 0.9, 0.95, 120.0);
        split.estimated = true;
        let report = review(&result(vec![split]), &params(), None);
        let states = states(&report, &[]);
        // Indexed by blob id, so id 1 sits at index 1.
        assert_eq!(states.len(), 2);
        assert_eq!(states[1], ReviewState::Open);
    }

    #[test]
    fn uncertain_objects_are_sorted_and_reasons_are_unique() {
        let mut first = blob(9, 20.0, 0.9, 0.95, 120.0);
        first.estimated = true;
        let mut second = blob(2, 20.0, 0.9, 0.95, 120.0);
        second.estimated = true;
        second.border = true;
        let kept = Params {
            exclude_border: false,
            ..params()
        };
        let report = review(&result(vec![first, second]), &kept, None);
        assert_eq!(
            report
                .uncertain
                .iter()
                .map(|candidate| candidate.blob_id)
                .collect::<Vec<_>>(),
            vec![2, 9]
        );
        let reasons = &report.uncertain[0].reasons;
        let mut unique = reasons.clone();
        unique.sort_by_key(|reason| reason.code());
        unique.dedup();
        assert_eq!(unique.len(), reasons.len());
    }
}
