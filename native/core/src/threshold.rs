//! Histogram-based threshold methods and a background-uniformity check.
//!
//! The implementations follow the published definitions used by Fiji's
//! Auto Threshold plugin (Huang, Li, Triangle, Yen) and Otsu (1979). They work
//! on a 256-bin histogram. Pixel values are clamped to 0..255 before they enter
//! the histogram, so all returned thresholds are in the same 8-bit range as the
//! native analysis.
//!
//! The module is deliberately free of image or UI dependencies. It never
//! invents a threshold: every value is derived from the supplied histogram.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Method {
    Otsu,
    Triangle,
    Yen,
    Li,
    Huang,
}

impl Default for Method {
    fn default() -> Self {
        Self::Otsu
    }
}

/// Public alias used by `Params` and the UI.
pub type ThresholdMethod = Method;

impl Method {
    pub fn label(self) -> &'static str {
        match self {
            Self::Otsu => "Otsu",
            Self::Triangle => "Triangle",
            Self::Yen => "Yen",
            Self::Li => "Li",
            Self::Huang => "Huang",
        }
    }

    pub fn all() -> [Method; 5] {
        [
            Method::Otsu,
            Method::Triangle,
            Method::Yen,
            Method::Li,
            Method::Huang,
        ]
    }
}

/// One threshold and its mask compared with the Otsu mask.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MethodComparison {
    pub method: Method,
    pub threshold: f32,
    /// Number of 4-connected foreground regions.
    pub objects: usize,
    /// Foreground pixels as a percentage of all pixels.
    pub area_percent: f32,
    /// Intersection over union against the Otsu mask (1.0 for Otsu itself).
    pub iou_otsu: f32,
    /// Dice coefficient against the Otsu mask (1.0 for Otsu itself).
    pub dice_otsu: f32,
}

/// Threshold spread over a 4x4 tile grid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Uniformity {
    pub tile_thresholds: Vec<f32>,
    /// Coefficient of variation of the tile thresholds, in percent.
    pub cv_percent: f32,
    /// Highest tile threshold divided by the lowest non-zero tile threshold.
    pub ratio: f32,
    pub warning: Option<String>,
}

/// Compute one threshold from a 256-bin histogram.
///
/// Empty histograms return 0.0. Methods that cannot produce a finite value on
/// a degenerate histogram fall back to Otsu, which is always defined for a
/// non-empty histogram.
pub fn threshold(hist: &[u32; 256], method: Method) -> f32 {
    let total: u64 = hist.iter().map(|value| *value as u64).sum();
    if total == 0 {
        return 0.0;
    }
    let value = match method {
        Method::Otsu => otsu(hist),
        Method::Triangle => triangle(hist),
        Method::Yen => yen(hist),
        Method::Li => li(hist),
        Method::Huang => huang(hist),
    };
    if value.is_finite() {
        value.clamp(0.0, 255.0) as f32
    } else {
        otsu(hist) as f32
    }
}

/// Compare all five methods on one gray image. `dark` selects the foreground
/// polarity: dark pixels below/at the threshold or bright pixels above it.
pub fn compare(gray: &[f32], w: usize, h: usize, dark: bool) -> Vec<MethodComparison> {
    let n = w.saturating_mul(h).min(gray.len());
    if n == 0 {
        return Vec::new();
    }
    let hist = histogram(gray);
    let otsu_threshold = otsu(&hist);
    let otsu_mask = mask(gray, n, otsu_threshold as f32, dark);
    let mut out = Vec::with_capacity(5);
    for method in Method::all() {
        let value = threshold(&hist, method);
        let current = mask(gray, n, value, dark);
        let (iou, dice) = overlap(&otsu_mask, &current);
        out.push(MethodComparison {
            method,
            threshold: value,
            objects: count_objects(&current, w, h),
            area_percent: current.iter().filter(|value| **value != 0).count() as f32 / n as f32
                * 100.0,
            iou_otsu: iou,
            dice_otsu: dice,
        });
    }
    out
}

/// Compare thresholds of 4x4 image tiles. Large spread means the background is
/// not uniform and one global threshold is questionable.
pub fn background_uniformity(
    gray: &[f32],
    w: usize,
    h: usize,
    method: Method,
    dark: bool,
) -> Uniformity {
    let _ = dark;
    let mut thresholds = Vec::new();
    if w == 0 || h == 0 || gray.len() < w * h {
        return Uniformity {
            tile_thresholds: thresholds,
            cv_percent: 0.0,
            ratio: 1.0,
            warning: None,
        };
    }
    let tiles_x = 4usize.min(w);
    let tiles_y = 4usize.min(h);
    for ty in 0..tiles_y {
        let y0 = ty * h / tiles_y;
        let y1 = ((ty + 1) * h / tiles_y).max(y0 + 1).min(h);
        for tx in 0..tiles_x {
            let x0 = tx * w / tiles_x;
            let x1 = ((tx + 1) * w / tiles_x).max(x0 + 1).min(w);
            let mut hist = [0u32; 256];
            let mut count = 0usize;
            for y in y0..y1 {
                for x in x0..x1 {
                    let value = gray[y * w + x];
                    if value.is_finite() {
                        hist[value.clamp(0.0, 255.0).round() as usize] += 1;
                        count += 1;
                    }
                }
            }
            if count >= 16 {
                let value = threshold(&hist, method);
                if value.is_finite() {
                    thresholds.push(value);
                }
            }
        }
    }
    if thresholds.len() < 2 {
        return Uniformity {
            tile_thresholds: thresholds,
            cv_percent: 0.0,
            ratio: 1.0,
            warning: None,
        };
    }
    let mean = thresholds.iter().map(|value| *value as f64).sum::<f64>() / thresholds.len() as f64;
    let variance = thresholds
        .iter()
        .map(|value| {
            let delta = *value as f64 - mean;
            delta * delta
        })
        .sum::<f64>()
        / (thresholds.len() - 1) as f64;
    let sd = variance.sqrt();
    let cv_percent = if mean > 1e-9 {
        (sd / mean * 100.0) as f32
    } else {
        0.0
    };
    let min = thresholds
        .iter()
        .copied()
        .fold(f32::INFINITY, f32::min)
        .max(1.0);
    let max = thresholds.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let ratio = (max / min).max(1.0);
    let warning = if cv_percent > 20.0 || ratio > 2.0 {
        Some(
            "Der Hintergrund ist ungleichmäßig: Die Schwellen der 4×4-Kacheln streuen stark. \
             Eine globale Schwelle kann Objekte übersehen oder Hintergrund mitzählen. \
             Flat-Field prüfen oder mit ROI arbeiten."
                .to_string(),
        )
    } else {
        None
    };
    Uniformity {
        tile_thresholds: thresholds,
        cv_percent,
        ratio,
        warning,
    }
}

pub fn histogram(gray: &[f32]) -> [u32; 256] {
    let mut hist = [0u32; 256];
    for value in gray {
        if value.is_finite() {
            hist[value.clamp(0.0, 255.0).round() as usize] += 1;
        }
    }
    hist
}

/// Otsu (1979): maximize the between-class variance.
fn otsu(hist: &[u32; 256]) -> f64 {
    let total: f64 = hist.iter().map(|value| *value as f64).sum();
    if total <= 0.0 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    for (index, count) in hist.iter().enumerate() {
        sum += index as f64 * *count as f64;
    }
    let mut weight_background = 0.0f64;
    let mut sum_background = 0.0f64;
    let mut best = 0.0f64;
    let mut best_threshold = 0usize;
    for index in 0..256 {
        weight_background += hist[index] as f64;
        if weight_background <= 0.0 {
            continue;
        }
        let weight_foreground = total - weight_background;
        if weight_foreground <= 0.0 {
            break;
        }
        sum_background += index as f64 * hist[index] as f64;
        let mean_background = sum_background / weight_background;
        let mean_foreground = (sum - sum_background) / weight_foreground;
        let between = weight_background
            * weight_foreground
            * (mean_background - mean_foreground)
            * (mean_background - mean_foreground);
        if between > best {
            best = between;
            best_threshold = index;
        }
    }
    best_threshold as f64
}

/// Triangle method (Zack, Rogers and Latt 1977), following Fiji's variant that
/// uses the farther histogram end.
fn triangle(hist: &[u32; 256]) -> f64 {
    let mut data = *hist;
    let mut min = match data.iter().position(|value| *value > 0) {
        Some(value) => value,
        None => return 0.0,
    };
    if min > 0 {
        min -= 1;
    }
    let mut min2 = match data.iter().rposition(|value| *value > 0) {
        Some(value) => value,
        None => return 0.0,
    };
    if min2 < 255 {
        min2 += 1;
    }
    let mut max = 0usize;
    let mut peak = 0u32;
    for (index, value) in data.iter().enumerate() {
        if *value > peak {
            peak = *value;
            max = index;
        }
    }
    let inverted = (max - min) < (min2 - max);
    if inverted {
        data.reverse();
        min = 255 - min2;
        max = 255 - max;
    }
    if min == max {
        return min as f64;
    }
    let nx = data[max] as f64;
    let ny = min as f64 - max as f64;
    let length = (nx * nx + ny * ny).sqrt();
    if length <= 0.0 {
        return max as f64;
    }
    let nx = nx / length;
    let ny = ny / length;
    let d = nx * min as f64 + ny * data[min] as f64;
    let mut split = min;
    let mut split_distance = 0.0f64;
    for index in (min + 1)..=max {
        let distance = nx * index as f64 + ny * data[index] as f64 - d;
        if distance > split_distance {
            split = index;
            split_distance = distance;
        }
    }
    if split > 0 {
        split -= 1;
    }
    if inverted {
        (255 - split) as f64
    } else {
        split as f64
    }
}

/// Yen, Chang and Chang (1995), following Fiji's criterion.
fn yen(hist: &[u32; 256]) -> f64 {
    let total: f64 = hist.iter().map(|value| *value as f64).sum();
    if total <= 0.0 {
        return 0.0;
    }
    let mut p1 = [0.0f64; 256];
    let mut p1_sq = [0.0f64; 256];
    let mut p2_sq = [0.0f64; 256];
    let first = hist.iter().position(|value| *value > 0).unwrap_or(0);
    p1[0] = hist[0] as f64 / total;
    p1_sq[0] = p1[0] * p1[0];
    for index in 1..256 {
        let norm = hist[index] as f64 / total;
        p1[index] = p1[index - 1] + norm;
        p1_sq[index] = p1_sq[index - 1] + norm * norm;
    }
    for index in (0..255).rev() {
        let norm = hist[index + 1] as f64 / total;
        p2_sq[index] = p2_sq[index + 1] + norm * norm;
    }
    let mut best = f64::NEG_INFINITY;
    let mut best_threshold = first as f64;
    for index in first..256 {
        let product = p1_sq[index] * p2_sq[index];
        let part1 = if product > 0.0 { product.ln() } else { 0.0 };
        let tail = p1[index] * (1.0 - p1[index]);
        let part2 = if tail > 0.0 { tail.ln() } else { 0.0 };
        let criterion = -part1 + 2.0 * part2;
        if criterion > best {
            best = criterion;
            best_threshold = index as f64;
        }
    }
    best_threshold
}

/// Li's minimum cross entropy, iterative form from Li and Tam (1998), as in
/// Fiji's Auto Threshold.
fn li(hist: &[u32; 256]) -> f64 {
    let total: f64 = hist.iter().map(|value| *value as f64).sum();
    if total <= 0.0 {
        return 0.0;
    }
    let mean = hist
        .iter()
        .enumerate()
        .map(|(index, count)| index as f64 * *count as f64)
        .sum::<f64>()
        / total;
    if !mean.is_finite() || mean <= 0.0 {
        return 0.0;
    }
    let mut threshold = (mean + 0.5).floor().clamp(0.0, 255.0);
    for _ in 0..100 {
        let index = threshold as usize;
        let mut sum_back = 0.0f64;
        let mut num_back = 0.0f64;
        for (bin, count) in hist.iter().enumerate().take(index + 1) {
            sum_back += bin as f64 * *count as f64;
            num_back += *count as f64;
        }
        let mut sum_obj = 0.0f64;
        let mut num_obj = 0.0f64;
        for (bin, count) in hist.iter().enumerate().skip(index + 1) {
            sum_obj += bin as f64 * *count as f64;
            num_obj += *count as f64;
        }
        if num_back <= 0.0 || num_obj <= 0.0 {
            break;
        }
        let mean_back = sum_back / num_back;
        let mean_obj = sum_obj / num_obj;
        if mean_back <= 0.0 || mean_obj <= 0.0 {
            break;
        }
        let denominator = mean_back.ln() - mean_obj.ln();
        if denominator.abs() < 1e-12 {
            break;
        }
        let next = (mean_back - mean_obj) / denominator;
        if !next.is_finite() {
            break;
        }
        let rounded = if next < -2.220446049250313e-16 {
            (next - 0.5).ceil()
        } else {
            (next + 0.5).floor()
        }
        .clamp(0.0, 255.0);
        if (rounded - threshold).abs() <= 0.5 {
            threshold = rounded;
            break;
        }
        threshold = rounded;
    }
    threshold
}

/// Huang and Wang (1995) fuzzy entropy, following Fiji's implementation.
fn huang(hist: &[u32; 256]) -> f64 {
    let first = match hist.iter().position(|value| *value > 0) {
        Some(value) => value,
        None => return 0.0,
    };
    let last = match hist.iter().rposition(|value| *value > 0) {
        Some(value) => value,
        None => return 0.0,
    };
    if first >= last {
        return first as f64;
    }
    let term = 1.0 / (last - first) as f64;
    let mut mu_0 = [0.0f64; 256];
    let mut sum_pix = 0.0f64;
    let mut num_pix = 0.0f64;
    for index in first..256 {
        sum_pix += index as f64 * hist[index] as f64;
        num_pix += hist[index] as f64;
        if num_pix > 0.0 {
            mu_0[index] = sum_pix / num_pix;
        }
    }
    let mut mu_1 = [0.0f64; 256];
    let mut sum_pix = 0.0f64;
    let mut num_pix = 0.0f64;
    for index in (1..=last).rev() {
        sum_pix += index as f64 * hist[index] as f64;
        num_pix += hist[index] as f64;
        if num_pix > 0.0 {
            mu_1[index - 1] = sum_pix / num_pix;
        }
    }
    let mut best = f64::MAX;
    let mut best_threshold = first;
    for split in 0..256 {
        let mut entropy = 0.0f64;
        for index in 0..=split {
            let membership = 1.0 / (1.0 + term * (index as f64 - mu_0[split]).abs());
            if membership > 1e-6 && membership < 0.999999 {
                entropy += hist[index] as f64
                    * (-membership * membership.ln()
                        - (1.0 - membership) * (1.0 - membership).ln());
            }
        }
        for index in (split + 1)..256 {
            let membership = 1.0 / (1.0 + term * (index as f64 - mu_1[split]).abs());
            if membership > 1e-6 && membership < 0.999999 {
                entropy += hist[index] as f64
                    * (-membership * membership.ln()
                        - (1.0 - membership) * (1.0 - membership).ln());
            }
        }
        if entropy < best {
            best = entropy;
            best_threshold = split;
        }
    }
    best_threshold as f64
}

fn mask(gray: &[f32], n: usize, threshold: f32, dark: bool) -> Vec<u8> {
    let mut out = vec![0u8; n];
    for index in 0..n {
        let value = gray[index];
        if !value.is_finite() {
            continue;
        }
        let on = if dark {
            value <= threshold
        } else {
            value > threshold
        };
        out[index] = on as u8;
    }
    out
}

fn overlap(reference: &[u8], current: &[u8]) -> (f32, f32) {
    let mut intersection = 0usize;
    let mut union = 0usize;
    let mut sum_reference = 0usize;
    let mut sum_current = 0usize;
    for (a, b) in reference.iter().zip(current.iter()) {
        let a = *a != 0;
        let b = *b != 0;
        if a && b {
            intersection += 1;
        }
        if a || b {
            union += 1;
        }
        if a {
            sum_reference += 1;
        }
        if b {
            sum_current += 1;
        }
    }
    let iou = if union > 0 {
        intersection as f32 / union as f32
    } else {
        1.0
    };
    let denominator = sum_reference + sum_current;
    let dice = if denominator > 0 {
        2.0 * intersection as f32 / denominator as f32
    } else {
        1.0
    };
    (iou.clamp(0.0, 1.0), dice.clamp(0.0, 1.0))
}

fn count_objects(mask_data: &[u8], w: usize, h: usize) -> usize {
    if w == 0 || h == 0 {
        return 0;
    }
    let mut seen = vec![false; mask_data.len()];
    let mut stack = Vec::new();
    let mut objects = 0usize;
    for start in 0..mask_data.len() {
        if mask_data[start] == 0 || seen[start] {
            continue;
        }
        objects += 1;
        seen[start] = true;
        stack.push(start);
        while let Some(index) = stack.pop() {
            let x = index % w;
            let y = index / w;
            if x > 0 && !seen[index - 1] && mask_data[index - 1] != 0 {
                seen[index - 1] = true;
                stack.push(index - 1);
            }
            if x + 1 < w && !seen[index + 1] && mask_data[index + 1] != 0 {
                seen[index + 1] = true;
                stack.push(index + 1);
            }
            if y > 0 && !seen[index - w] && mask_data[index - w] != 0 {
                seen[index - w] = true;
                stack.push(index - w);
            }
            if y + 1 < h
                && index + w < mask_data.len()
                && !seen[index + w]
                && mask_data[index + w] != 0
            {
                seen[index + w] = true;
                stack.push(index + w);
            }
        }
    }
    objects
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_class_histogram() -> [u32; 256] {
        let mut hist = [0u32; 256];
        for index in 20..60 {
            hist[index] = 100;
        }
        for index in 180..220 {
            hist[index] = 100;
        }
        hist
    }

    fn two_class_image(w: usize, h: usize, left: f32, right: f32) -> Vec<f32> {
        let mut gray = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                gray[y * w + x] = if x < w / 2 { left } else { right };
            }
        }
        gray
    }

    #[test]
    fn all_methods_find_a_threshold_between_the_two_classes() {
        let hist = two_class_histogram();
        for method in Method::all() {
            let value = threshold(&hist, method);
            assert!(value.is_finite(), "{method:?} is not finite");
            assert!(
                (20.0..=220.0).contains(&value),
                "{method:?} returned {value}"
            );
        }
    }

    #[test]
    fn empty_histogram_and_single_bin_are_safe() {
        let empty = [0u32; 256];
        for method in Method::all() {
            assert_eq!(threshold(&empty, method), 0.0);
        }
        let mut single = [0u32; 256];
        single[127] = 1000;
        for method in Method::all() {
            let value = threshold(&single, method);
            assert!(value.is_finite());
            assert!((0.0..=255.0).contains(&value));
        }
    }

    #[test]
    fn compare_returns_five_methods_with_otsu_as_the_reference() {
        let gray = two_class_image(64, 64, 20.0, 220.0);
        let comparisons = compare(&gray, 64, 64, true);
        assert_eq!(comparisons.len(), 5);
        assert_eq!(comparisons[0].method, Method::Otsu);
        assert!((comparisons[0].iou_otsu - 1.0).abs() < 1e-6);
        assert!((comparisons[0].dice_otsu - 1.0).abs() < 1e-6);
        assert!(comparisons[0].objects >= 1);
        assert!(comparisons.iter().all(|entry| entry.area_percent > 0.0));
        assert!(comparisons
            .iter()
            .all(|entry| entry.iou_otsu.is_finite() && (0.0..=1.0).contains(&entry.iou_otsu)));
    }

    #[test]
    fn bright_and_dark_polarity_count_the_expected_side() {
        let gray = two_class_image(20, 20, 30.0, 220.0);
        let dark = compare(&gray, 20, 20, true);
        let bright = compare(&gray, 20, 20, false);
        for (a, b) in dark.iter().zip(bright.iter()) {
            assert!((a.area_percent + b.area_percent - 100.0).abs() < 1e-4);
        }
    }

    #[test]
    fn uniform_background_has_no_warning() {
        // Every 16x16 tile contains the same 30/220 pattern.
        let w = 64;
        let h = 64;
        let mut gray = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                gray[y * w + x] = if (y % 16) < 8 { 30.0 } else { 220.0 };
            }
        }
        let result = background_uniformity(&gray, w, h, Method::Otsu, true);
        assert!(result.warning.is_none(), "{:?}", result.warning);
        assert!(result.cv_percent < 20.0);
    }

    #[test]
    fn uneven_gradient_background_produces_a_warning() {
        let w = 200;
        let h = 200;
        let mut gray = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let background = 20.0 + x as f32 * 0.9;
                let object = if (60..80).contains(&y) && (90..140).contains(&x) {
                    180.0
                } else {
                    0.0
                };
                gray[y * w + x] = (background + object).min(255.0);
            }
        }
        let result = background_uniformity(&gray, w, h, Method::Otsu, true);
        assert!(result.warning.is_some());
        assert!(result.cv_percent > 20.0 || result.ratio > 2.0);
        assert_eq!(result.tile_thresholds.len(), 16);
    }

    #[test]
    fn known_manders_style_histogram_keeps_all_thresholds_in_range() {
        let mut hist = [0u32; 256];
        for index in 0..256 {
            hist[index] = (1 + (index % 7)) as u32;
        }
        for method in Method::all() {
            let value = threshold(&hist, method);
            assert!((0.0..=255.0).contains(&value), "{method:?} -> {value}");
        }
    }
}
