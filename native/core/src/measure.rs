//! Per-image summary statistics, protein intensity, colocalization and
//! spatial point statistics. All functions are pure and work on plain slices.

use crate::analysis::Blob;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ImageStats {
    pub count: usize,
    pub mean_d: f32,
    pub median_d: f32,
    pub sd_d: f32,
    /// Coefficient of variation (SD / mean), in percent.
    pub cv_percent: f32,
    pub d10: f32,
    pub d50: f32,
    pub d90: f32,
    pub area_sum: f32,
    pub coverage_percent: f32,
    pub density_per_mm2: f32,
    pub histogram: Vec<usize>,
    pub histogram_bin: f32,
    pub histogram_max: f32,
}

pub fn image_stats(blobs: &[Blob], width: u32, height: u32, um_per_px: Option<f32>) -> ImageStats {
    let mut stats = ImageStats::default();
    stats.count = blobs.len();
    if blobs.is_empty() {
        return stats;
    }

    let mut diameters: Vec<f32> = blobs.iter().map(|blob| blob.d_eq).collect();
    diameters.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let sum: f64 = diameters.iter().map(|value| *value as f64).sum();
    let mean = sum / diameters.len() as f64;
    let variance = diameters
        .iter()
        .map(|value| {
            let delta = *value as f64 - mean;
            delta * delta
        })
        .sum::<f64>()
        / diameters.len() as f64;

    stats.mean_d = mean as f32;
    stats.median_d = percentile(&diameters, 50.0);
    stats.sd_d = variance.sqrt() as f32;
    stats.cv_percent = if mean > 0.0 {
        (stats.sd_d as f64 / mean * 100.0) as f32
    } else {
        0.0
    };
    stats.d10 = percentile(&diameters, 10.0);
    stats.d50 = stats.median_d;
    stats.d90 = percentile(&diameters, 90.0);
    stats.area_sum = blobs.iter().map(|blob| blob.area).sum();

    let image_area = (width.max(1) as f64) * (height.max(1) as f64);
    stats.coverage_percent = (stats.area_sum as f64 / image_area * 100.0) as f32;
    if let Some(um_per_px) = um_per_px {
        let side_mm_x = width as f64 * um_per_px as f64 / 1000.0;
        let side_mm_y = height as f64 * um_per_px as f64 / 1000.0;
        let area_mm2 = side_mm_x * side_mm_y;
        if area_mm2 > 0.0 {
            stats.density_per_mm2 = (blobs.len() as f64 / area_mm2) as f32;
        }
    }

    stats.histogram_max = diameters.last().copied().unwrap_or(0.0).max(1.0);
    stats.histogram_bin = (stats.histogram_max / 20.0).max(1e-6);
    let mut histogram = vec![0usize; 20];
    for value in &diameters {
        let bin = ((value / stats.histogram_bin).floor() as usize).min(19);
        histogram[bin] += 1;
    }
    stats.histogram = histogram;
    stats
}

fn percentile(sorted: &[f32], percent: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let position = (percent / 100.0).clamp(0.0, 1.0) * (sorted.len() - 1) as f32;
    let low = position.floor() as usize;
    let high = position.ceil() as usize;
    let fraction = position - low as f32;
    sorted[low] * (1.0 - fraction) + sorted[high] * fraction
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProteinStats {
    pub mean_inside: f32,
    pub mean_background: f32,
    pub ratio: f32,
    pub positive_count: usize,
    pub total: usize,
    pub positive_fraction: f32,
    pub threshold_ratio: f32,
}

/// Mean intensity inside each candidate and in a ring around it.
/// `values` must match the image dimensions (one value per pixel).
pub fn protein_stats(
    values: &[f32],
    width: u32,
    height: u32,
    blobs: &[Blob],
    threshold_ratio: f32,
) -> ProteinStats {
    let mut stats = ProteinStats {
        threshold_ratio,
        total: blobs.len(),
        ..Default::default()
    };
    if blobs.is_empty() || width == 0 || height == 0 {
        return stats;
    }
    let w = width as usize;
    let h = height as usize;
    if values.len() != w * h {
        return stats;
    }

    let mut inside_sum = 0f64;
    let mut background_sum = 0f64;
    let mut used = 0usize;

    for blob in blobs {
        let radius = (blob.d_eq * 0.5).max(1.0);
        let outer = radius + 3.0;
        let cx = blob.cx;
        let cy = blob.cy;
        let x0 = (cx - outer).floor().max(0.0) as usize;
        let x1 = ((cx + outer).ceil() as usize).min(w.saturating_sub(1));
        let y0 = (cy - outer).floor().max(0.0) as usize;
        let y1 = ((cy + outer).ceil() as usize).min(h.saturating_sub(1));

        let mut inside = 0f64;
        let mut inside_n = 0usize;
        let mut ring = 0f64;
        let mut ring_n = 0usize;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let dx = x as f32 - cx;
                let dy = y as f32 - cy;
                let distance = (dx * dx + dy * dy).sqrt();
                let value = values[y * w + x] as f64;
                if distance <= radius {
                    inside += value;
                    inside_n += 1;
                } else if distance <= outer {
                    ring += value;
                    ring_n += 1;
                }
            }
        }
        if inside_n == 0 || ring_n == 0 {
            continue;
        }
        let mean_inside = inside / inside_n as f64;
        let mean_ring = ring / ring_n as f64;
        inside_sum += mean_inside;
        background_sum += mean_ring;
        used += 1;
        let ratio = if mean_ring > 0.0 {
            mean_inside / mean_ring
        } else {
            0.0
        };
        if ratio >= threshold_ratio as f64 {
            stats.positive_count += 1;
        }
    }

    if used > 0 {
        stats.mean_inside = (inside_sum / used as f64) as f32;
        stats.mean_background = (background_sum / used as f64) as f32;
        stats.ratio = if stats.mean_background > 0.0 {
            stats.mean_inside / stats.mean_background
        } else {
            0.0
        };
        stats.positive_fraction = stats.positive_count as f32 / used as f32;
        stats.total = used;
    }
    stats
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ColocStats {
    pub pearson: f32,
    pub manders_m1: f32,
    pub manders_m2: f32,
    pub overlap: f32,
    pub pixels: usize,
}

/// Pearson and Manders coefficients for two aligned channels.
/// Manders uses the given intensity thresholds.
pub fn colocalization(a: &[f32], b: &[f32], threshold_a: f32, threshold_b: f32) -> ColocStats {
    if a.len() != b.len() || a.is_empty() {
        return ColocStats::default();
    }

    let n = a.len() as f64;
    let mean_a = a.iter().map(|value| *value as f64).sum::<f64>() / n;
    let mean_b = b.iter().map(|value| *value as f64).sum::<f64>() / n;
    let mut cov = 0f64;
    let mut var_a = 0f64;
    let mut var_b = 0f64;
    let mut sum_a_positive = 0f64;
    let mut sum_b_positive = 0f64;
    let mut sum_a_above = 0f64;
    let mut sum_b_above = 0f64;
    let mut sum_ab = 0f64;
    let mut sum_a2 = 0f64;
    let mut sum_b2 = 0f64;

    for (va, vb) in a.iter().zip(b.iter()) {
        let va = *va as f64;
        let vb = *vb as f64;
        let da = va - mean_a;
        let db = vb - mean_b;
        cov += da * db;
        var_a += da * da;
        var_b += db * db;
        if va > threshold_a as f64 {
            sum_a_positive += va;
        }
        if vb > threshold_b as f64 {
            sum_b_positive += vb;
        }
        if va > threshold_a as f64 && vb > threshold_b as f64 {
            sum_a_above += va;
            sum_b_above += vb;
        }
        sum_ab += va * vb;
        sum_a2 += va * va;
        sum_b2 += vb * vb;
    }

    let denominator = (var_a * var_b).sqrt();
    let pearson = if denominator > 0.0 {
        (cov / denominator) as f32
    } else {
        0.0
    };
    let manders_m1 = if sum_a_positive > 0.0 {
        (sum_a_above / sum_a_positive) as f32
    } else {
        0.0
    };
    let manders_m2 = if sum_b_positive > 0.0 {
        (sum_b_above / sum_b_positive) as f32
    } else {
        0.0
    };
    // Manders overlap is the summed minimum over the smaller total signal.
    // Unlike cosine similarity it is always in 0..=1.
    let mut sum_min = 0f64;
    for (va, vb) in a.iter().zip(b.iter()) {
        sum_min += (*va as f64).min(*vb as f64);
    }
    let smaller = sum_a2.max(0.0);
    let _ = (sum_ab, smaller);
    let total_a: f64 = a.iter().map(|value| *value as f64).sum();
    let total_b: f64 = b.iter().map(|value| *value as f64).sum();
    let overlap = if total_a.min(total_b) > 0.0 {
        (sum_min / total_a.min(total_b)).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    ColocStats {
        pearson,
        manders_m1,
        manders_m2,
        overlap,
        pixels: a.len(),
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RipleyPoint {
    pub radius: f32,
    pub k: f32,
    pub l_minus_r: f32,
}

/// Estimate Ripley's K on the bounding rectangle (no edge correction).
pub fn ripley_k(blobs: &[Blob], width: u32, height: u32, radii: &[f32]) -> Vec<RipleyPoint> {
    let n = blobs.len();
    if n < 2 || width == 0 || height == 0 {
        return Vec::new();
    }
    let area = width as f64 * height as f64;
    let mut counts = vec![0usize; radii.len()];
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let dx = blobs[i].cx as f64 - blobs[j].cx as f64;
            let dy = blobs[i].cy as f64 - blobs[j].cy as f64;
            let distance = (dx * dx + dy * dy).sqrt();
            for (index, radius) in radii.iter().enumerate() {
                if distance <= *radius as f64 {
                    counts[index] += 1;
                }
            }
        }
    }

    let n2 = (n * n) as f64;
    radii
        .iter()
        .enumerate()
        .map(|(index, radius)| {
            let k = area / n2 * counts[index] as f64;
            let l = (k / std::f64::consts::PI).sqrt() - *radius as f64;
            RipleyPoint {
                radius: *radius,
                k: k as f32,
                l_minus_r: l as f32,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(id: usize, cx: f32, cy: f32, d: f32) -> Blob {
        Blob {
            id,
            cx,
            cy,
            area: std::f32::consts::PI * (d * 0.5) * (d * 0.5),
            d_eq: d,
            feret_min: d,
            feret_max: d,
            perimeter: std::f32::consts::PI * d,
            roundness: 1.0,
            solidity: 1.0,
            aspect: 1.0,
            mean_intensity: 100.0,
            max_intensity: 120.0,
            integrated_intensity: 100.0,
            border: false,
            estimated: false,
            neighbor_contact: false,
            group: 0,
        }
    }

    #[test]
    fn image_stats_are_correct() {
        let blobs: Vec<Blob> = (1..=5)
            .map(|i| blob(i, 10.0, 10.0, i as f32 * 2.0))
            .collect();
        let stats = image_stats(&blobs, 1000, 1000, Some(0.5));
        assert_eq!(stats.count, 5);
        assert!((stats.median_d - 6.0).abs() < 1e-4);
        assert!((stats.mean_d - 6.0).abs() < 1e-4);
        assert!((stats.d10 - 2.8).abs() < 0.01);
        assert!((stats.d90 - 9.2).abs() < 0.01);
        // 1000 px * 0.5 µm = 0.5 mm per side, 0.25 mm².
        assert!((stats.density_per_mm2 - 20.0).abs() < 0.01);
        assert_eq!(stats.histogram.iter().sum::<usize>(), 5);
    }

    #[test]
    fn empty_stats_are_safe() {
        let stats = image_stats(&[], 100, 100, None);
        assert_eq!(stats.count, 0);
        assert_eq!(stats.histogram.len(), 0);
    }

    #[test]
    fn protein_ratio_and_threshold() {
        // 20×20 image: bright 10×10 block, dark rest.
        let mut values = vec![10f32; 400];
        for y in 5..15 {
            for x in 5..15 {
                values[y * 20 + x] = 100.0;
            }
        }
        let blob = blob(1, 10.0, 10.0, 9.0);
        let stats = protein_stats(&values, 20, 20, &[blob], 1.5);
        assert!(stats.ratio > 2.0, "ratio={}", stats.ratio);
        assert_eq!(stats.positive_count, 1);
        assert_eq!(stats.positive_fraction, 1.0);
    }

    #[test]
    fn colocalization_of_identical_images_is_one() {
        let values: Vec<f32> = (0..100).map(|i| i as f32).collect();
        let stats = colocalization(&values, &values, 4.0, 4.0);
        assert!((stats.pearson - 1.0).abs() < 1e-4);
        assert!((stats.overlap - 1.0).abs() < 1e-4);
        assert!((stats.manders_m1 - 1.0).abs() < 1e-4);
        assert!((stats.manders_m2 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn overlap_is_a_fraction_and_never_above_one() {
        let stats = colocalization(&[1.0, 1.0], &[1.0, 0.0], 0.0, 0.0);
        assert!(
            (stats.overlap - 1.0).abs() < 1e-6,
            "overlap={}",
            stats.overlap
        );
        let stats = colocalization(&[5.0, 1.0], &[1.0, 5.0], 0.0, 0.0);
        assert!((0.0..=1.0).contains(&stats.overlap));
    }

    #[test]
    fn ripley_k_grows_with_radius() {
        let blobs: Vec<Blob> = (0..10)
            .map(|i| blob(i + 1, 10.0 + i as f32 * 5.0, 50.0, 2.0))
            .collect();
        let points = ripley_k(&blobs, 100, 100, &[5.0, 20.0]);
        assert_eq!(points.len(), 2);
        assert!(points[1].k > points[0].k);
    }
}
