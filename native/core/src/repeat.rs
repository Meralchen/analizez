//! Reproducibility: a stable fingerprint of the settings and a run comparison.

use crate::analysis::{AnalysisResult, Params};
use serde::Serialize;

#[derive(Clone, Debug, Default)]
pub struct RepeatReport {
    pub same_count: bool,
    pub count_a: usize,
    pub count_b: usize,
    pub max_center_shift: f32,
    pub max_diameter_delta: f32,
    pub identical: bool,
}

pub fn fingerprint(params: &Params, scale_um_per_px: Option<f32>) -> String {
    #[derive(Serialize)]
    struct Key<'a> {
        params: &'a Params,
        scale: Option<f32>,
    }
    let text = serde_json::to_string(&Key {
        params,
        scale: scale_um_per_px,
    })
    .unwrap_or_default();
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

pub fn compare(a: &AnalysisResult, b: &AnalysisResult) -> RepeatReport {
    let mut report = RepeatReport {
        count_a: a.blobs.len(),
        count_b: b.blobs.len(),
        same_count: a.blobs.len() == b.blobs.len(),
        ..Default::default()
    };
    if a.blobs.len() != b.blobs.len() {
        return report;
    }
    for (left, right) in a.blobs.iter().zip(b.blobs.iter()) {
        let dx = left.cx - right.cx;
        let dy = left.cy - right.cy;
        report.max_center_shift = report.max_center_shift.max((dx * dx + dy * dy).sqrt());
        report.max_diameter_delta = report
            .max_diameter_delta
            .max((left.d_eq - right.d_eq).abs());
    }
    report.identical = report.max_center_shift < 1e-4 && report.max_diameter_delta < 1e-4;
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::analyze;
    use crate::demo::demo_image;

    #[test]
    fn fingerprint_is_stable_and_changes_with_settings() {
        let params = Params::default();
        let a = fingerprint(&params, Some(0.45));
        let b = fingerprint(&params, Some(0.45));
        assert_eq!(a, b);
        let mut other = params.clone();
        other.min_d = 9.0;
        assert_ne!(a, fingerprint(&other, Some(0.45)));
    }

    #[test]
    fn two_runs_are_identical() {
        let image = demo_image();
        let params = Params::default();
        let a = analyze(&image, &params).unwrap();
        let b = analyze(&image, &params).unwrap();
        let report = compare(&a, &b);
        assert!(report.same_count);
        assert!(report.identical);
    }
}
