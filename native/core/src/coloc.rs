//! Colocalization analysis for two aligned intensity channels.
//!
//! The module implements the measures that Fiji Coloc 2 and JaCoP report:
//! Pearson correlation, Manders M1/M2, Manders overlap and the Costes
//! randomization test. Thresholds can be set by the user or estimated with the
//! Costes procedure. All randomness is deterministic: the same options and the
//! same pixels always produce the same p-value.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColocOptions {
    /// Fixed threshold for channel A. Used when `auto_thresholds` is false.
    pub threshold_a: f32,
    /// Fixed threshold for channel B. Used when `auto_thresholds` is false.
    pub threshold_b: f32,
    /// Estimate both thresholds with the Costes procedure.
    pub auto_thresholds: bool,
    /// Number of block permutations for the Costes p-value.
    pub permutations: usize,
    /// Seed for the deterministic block shuffle.
    pub seed: u64,
    /// Edge length of one shuffled block in pixels.
    pub block: usize,
}

impl Default for ColocOptions {
    fn default() -> Self {
        Self {
            threshold_a: 0.0,
            threshold_b: 0.0,
            auto_thresholds: true,
            permutations: 100,
            seed: 42,
            block: 8,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ColocResult {
    /// Pearson correlation over all pixels.
    pub pearson: f32,
    /// Pearson correlation over pixels above both thresholds.
    pub pearson_thresholded: f32,
    /// Fraction of channel A above its threshold that overlaps channel B.
    pub manders_m1: f32,
    /// Fraction of channel B above its threshold that overlaps channel A.
    pub manders_m2: f32,
    /// Manders overlap coefficient in 0..=1.
    pub overlap: f32,
    pub threshold_a: f32,
    pub threshold_b: f32,
    /// Costes randomization p-value, `(1 + hits) / (permutations + 1)`.
    pub costes_p: f32,
    pub permutations: usize,
    pub seed: u64,
    pub pixels: usize,
    pub above_a: usize,
    pub above_b: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ObjectPearson {
    /// One-based index of the connected mask component.
    pub object: usize,
    pub cx: f32,
    pub cy: f32,
    pub pixels: usize,
    pub pearson: f32,
}

/// Full colocalization analysis. Returns a zeroed result for empty or
/// mismatched input. Non-finite values are treated as zero.
pub fn colocalization(a: &[f32], b: &[f32], opts: &ColocOptions) -> ColocResult {
    if a.len() != b.len() || a.is_empty() {
        return ColocResult::default();
    }
    let n = a.len();

    let (threshold_a, threshold_b) = if opts.auto_thresholds {
        costes_thresholds(a, b)
    } else {
        (opts.threshold_a.max(0.0), opts.threshold_b.max(0.0))
    };

    let mut sum_a = 0f64;
    let mut sum_b = 0f64;
    let mut sum_min = 0f64;
    let mut above_a = 0usize;
    let mut above_b = 0usize;
    let mut a_above = 0f64;
    let mut b_above = 0f64;

    let (mut mean_a, mut mean_b, mut var_a, mut var_b, mut cov) = (0f64, 0f64, 0f64, 0f64, 0f64);
    for (va, vb) in a.iter().zip(b.iter()) {
        let va = clean(*va) as f64;
        let vb = clean(*vb) as f64;
        sum_a += va;
        sum_b += vb;
        sum_min += va.min(vb);
        if va >= threshold_a as f64 {
            above_a += 1;
            a_above += va;
        }
        if vb >= threshold_b as f64 {
            above_b += 1;
            b_above += vb;
        }
        mean_a += va;
        mean_b += vb;
    }
    mean_a /= n as f64;
    mean_b /= n as f64;
    for (va, vb) in a.iter().zip(b.iter()) {
        let va = clean(*va) as f64 - mean_a;
        let vb = clean(*vb) as f64 - mean_b;
        cov += va * vb;
        var_a += va * va;
        var_b += vb * vb;
    }
    let pearson = correlation(cov, var_a, var_b);

    let mut m1 = 0f64;
    let mut m2 = 0f64;
    if a_above > 0.0 {
        for (va, vb) in a.iter().zip(b.iter()) {
            let va = clean(*va) as f64;
            if va >= threshold_a as f64 && clean(*vb) as f64 >= threshold_b as f64 {
                m1 += va;
            }
        }
        m1 /= a_above;
    }
    if b_above > 0.0 {
        for (va, vb) in a.iter().zip(b.iter()) {
            let vb = clean(*vb) as f64;
            if vb >= threshold_b as f64 && clean(*va) as f64 >= threshold_a as f64 {
                m2 += vb;
            }
        }
        m2 /= b_above;
    }
    let overlap = if sum_a.min(sum_b) > 0.0 {
        (sum_min / sum_a.min(sum_b)).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let pearson_thresholded = pearson_above(a, b, threshold_a, threshold_b).unwrap_or(0.0);

    let permutations = opts.permutations.max(1);
    let block = opts.block.max(1);
    let (width, height) = infer_shape(n);
    let mut rng = Rng::new(opts.seed ^ 0x9e37_79b9_7f4a_7c15);
    let mut hits = 0usize;
    let mut attempted = 0usize;
    for _ in 0..permutations {
        let shuffled = shuffle_blocks(b, width, height, block, &mut rng);
        if let Some(random_r) = pearson_above(a, &shuffled, threshold_a, threshold_b) {
            attempted += 1;
            if random_r >= pearson_thresholded {
                hits += 1;
            }
        }
    }
    let costes_p = if attempted == 0 {
        1.0
    } else {
        ((1 + hits) as f32 / (attempted + 1) as f32).min(1.0)
    };

    ColocResult {
        pearson,
        pearson_thresholded,
        manders_m1: m1.clamp(0.0, 1.0) as f32,
        manders_m2: m2.clamp(0.0, 1.0) as f32,
        overlap: overlap as f32,
        threshold_a,
        threshold_b,
        costes_p,
        permutations,
        seed: opts.seed,
        pixels: n,
        above_a,
        above_b,
    }
}

/// Costes threshold estimation. Scans high percentiles downwards and stops at
/// the last pair where the thresholded Pearson correlation is still positive.
fn costes_thresholds(a: &[f32], b: &[f32]) -> (f32, f32) {
    let mut sorted_a: Vec<f32> = a.iter().copied().map(clean).filter(|v| *v > 0.0).collect();
    let mut sorted_b: Vec<f32> = b.iter().copied().map(clean).filter(|v| *v > 0.0).collect();
    if sorted_a.is_empty() || sorted_b.is_empty() {
        return (0.0, 0.0);
    }
    sorted_a.sort_by(|x, y| x.total_cmp(y));
    sorted_b.sort_by(|x, y| x.total_cmp(y));

    let steps = 40usize;
    let mut last_positive = (percentile(&sorted_a, 0.995), percentile(&sorted_b, 0.995));
    let mut positive_seen = false;
    let mut last_pair = last_positive;
    for step in 0..=steps {
        let fraction = 0.995 * (1.0 - step as f32 / steps as f32);
        let ta = percentile(&sorted_a, fraction);
        let tb = percentile(&sorted_b, fraction);
        last_pair = (ta, tb);
        if let Some(r) = pearson_above(a, b, ta, tb) {
            if r > 0.0 {
                positive_seen = true;
                last_positive = (ta, tb);
            } else if positive_seen {
                return last_positive;
            }
        }
    }
    last_pair
}

fn percentile(sorted: &[f32], fraction: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let position = (fraction.clamp(0.0, 1.0) * (sorted.len() - 1) as f32).round() as usize;
    sorted[position.min(sorted.len() - 1)]
}

fn clean(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

fn correlation(cov: f64, var_a: f64, var_b: f64) -> f32 {
    if var_a > 0.0 && var_b > 0.0 {
        (cov / (var_a * var_b).sqrt()).clamp(-1.0, 1.0) as f32
    } else {
        0.0
    }
}

/// Pearson correlation over the pixels above both thresholds. Returns `None`
/// when fewer than 10 pixels or no variance is available.
fn pearson_above(a: &[f32], b: &[f32], ta: f32, tb: f32) -> Option<f32> {
    let mut n = 0usize;
    let mut sum_a = 0f64;
    let mut sum_b = 0f64;
    for (va, vb) in a.iter().zip(b.iter()) {
        if clean(*va) >= ta && clean(*vb) >= tb {
            n += 1;
            sum_a += clean(*va) as f64;
            sum_b += clean(*vb) as f64;
        }
    }
    if n < 10 {
        return None;
    }
    let mean_a = sum_a / n as f64;
    let mean_b = sum_b / n as f64;
    let (mut var_a, mut var_b, mut cov) = (0f64, 0f64, 0f64);
    for (va, vb) in a.iter().zip(b.iter()) {
        if clean(*va) >= ta && clean(*vb) >= tb {
            let da = clean(*va) as f64 - mean_a;
            let db = clean(*vb) as f64 - mean_b;
            var_a += da * da;
            var_b += db * db;
            cov += da * db;
        }
    }
    if var_a <= 0.0 || var_b <= 0.0 {
        return None;
    }
    Some((cov / (var_a * var_b).sqrt()).clamp(-1.0, 1.0) as f32)
}

fn infer_shape(n: usize) -> (usize, usize) {
    let mut width = (n as f64).sqrt().round() as usize;
    width = width.max(1);
    while width > 1 && n % width != 0 {
        width -= 1;
    }
    (width, (n / width).max(1))
}

/// Permute whole `block × block` tiles of channel B. The block order is
/// shuffled with a small deterministic PRNG; values inside a block stay
/// together, as in the Costes test.
fn shuffle_blocks(
    values: &[f32],
    width: usize,
    height: usize,
    block: usize,
    rng: &mut Rng,
) -> Vec<f32> {
    let width = width.max(1);
    let height = height.max(1);
    let block = block.max(1);
    let mut out = vec![0f32; values.len()];
    if values.len() != width * height {
        return values.to_vec();
    }
    let cols = (width + block - 1) / block;
    let rows = (height + block - 1) / block;
    let mut order: Vec<usize> = (0..cols * rows).collect();
    for index in (1..order.len()).rev() {
        let swap = rng.below(index + 1);
        order.swap(index, swap);
    }
    for (destination, source) in order.into_iter().enumerate() {
        let dst_x = (destination % cols) * block;
        let dst_y = (destination / cols) * block;
        let src_x = (source % cols) * block;
        let src_y = (source / cols) * block;
        for y in 0..block {
            for x in 0..block {
                let dx = dst_x + x;
                let dy = dst_y + y;
                let sx = src_x + x;
                let sy = src_y + y;
                if dx < width && dy < height && sx < width && sy < height {
                    out[dy * width + dx] = values[sy * width + sx];
                }
            }
        }
    }
    out
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: usize) -> usize {
        if limit <= 1 {
            0
        } else {
            (self.next() % limit as u64) as usize
        }
    }
}

/// Pearson correlation per connected object in `mask`. Components are
/// 4-connected; only components with at least `min_pixels` pixels and variance
/// in both channels are returned. `object` is a one-based component index.
pub fn per_object(
    a: &[f32],
    b: &[f32],
    mask: &[u8],
    width: u32,
    height: u32,
    min_pixels: usize,
) -> Vec<ObjectPearson> {
    let w = width as usize;
    let h = height as usize;
    if w == 0 || h == 0 || a.len() != w * h || b.len() != w * h || mask.len() != w * h {
        return Vec::new();
    }
    let min_pixels = min_pixels.max(1);
    let mut labels = vec![0u32; w * h];
    let mut out = Vec::new();
    let mut next_label = 1u32;
    let mut stack: Vec<usize> = Vec::new();
    for start in 0..w * h {
        if mask[start] == 0 || labels[start] != 0 {
            continue;
        }
        labels[start] = next_label;
        stack.clear();
        stack.push(start);
        let mut pixels = 0usize;
        let mut sum_x = 0f64;
        let mut sum_y = 0f64;
        let mut indices: Vec<usize> = Vec::new();
        while let Some(index) = stack.pop() {
            let x = index % w;
            let y = index / w;
            pixels += 1;
            sum_x += x as f64;
            sum_y += y as f64;
            indices.push(index);
            if x > 0 {
                push_component(index - 1, mask, &mut labels, &mut stack, next_label);
            }
            if x + 1 < w {
                push_component(index + 1, mask, &mut labels, &mut stack, next_label);
            }
            if y > 0 {
                push_component(index - w, mask, &mut labels, &mut stack, next_label);
            }
            if y + 1 < h {
                push_component(index + w, mask, &mut labels, &mut stack, next_label);
            }
        }
        if pixels >= min_pixels {
            if let Some(r) = correlation_indices(a, b, &indices) {
                out.push(ObjectPearson {
                    object: next_label as usize,
                    cx: (sum_x / pixels as f64) as f32,
                    cy: (sum_y / pixels as f64) as f32,
                    pixels,
                    pearson: r,
                });
            }
        }
        next_label += 1;
    }
    out
}

fn push_component(
    index: usize,
    mask: &[u8],
    labels: &mut [u32],
    stack: &mut Vec<usize>,
    label: u32,
) {
    if mask[index] != 0 && labels[index] == 0 {
        labels[index] = label;
        stack.push(index);
    }
}

fn correlation_indices(a: &[f32], b: &[f32], indices: &[usize]) -> Option<f32> {
    if indices.len() < 3 {
        return None;
    }
    let n = indices.len() as f64;
    let mut mean_a = 0f64;
    let mut mean_b = 0f64;
    for index in indices {
        mean_a += clean(a[*index]) as f64;
        mean_b += clean(b[*index]) as f64;
    }
    mean_a /= n;
    mean_b /= n;
    let (mut var_a, mut var_b, mut cov) = (0f64, 0f64, 0f64);
    for index in indices {
        let da = clean(a[*index]) as f64 - mean_a;
        let db = clean(b[*index]) as f64 - mean_b;
        var_a += da * da;
        var_b += db * db;
        cov += da * db;
    }
    if var_a <= 0.0 || var_b <= 0.0 {
        None
    } else {
        Some((cov / (var_a * var_b).sqrt()).clamp(-1.0, 1.0) as f32)
    }
}

/// Deterministic scatter sample, at most `max_points` pairs.
pub fn scatter(a: &[f32], b: &[f32], max_points: usize) -> Vec<(f32, f32)> {
    let n = a.len().min(b.len());
    if n == 0 || max_points == 0 {
        return Vec::new();
    }
    let step = ((n + max_points - 1) / max_points).max(1);
    let mut out = Vec::with_capacity(max_points.min(n));
    let mut index = 0usize;
    while index < n && out.len() < max_points {
        out.push((clean(a[index]), clean(b[index])));
        index += step;
    }
    out
}

/// Two-dimensional intensity histogram. Values are clamped to 0..=255 and
/// mapped into `bins × bins`; the returned vector is row-major `[by * bins + bx]`.
pub fn histogram_2d(a: &[f32], b: &[f32], bins: usize) -> Vec<u32> {
    let bins = bins.clamp(1, 256);
    let mut out = vec![0u32; bins * bins];
    for (va, vb) in a.iter().zip(b.iter()) {
        let x = ((clean(*va) / 255.0 * bins as f32).floor() as usize).min(bins - 1);
        let y = ((clean(*vb) / 255.0 * bins as f32).floor() as usize).min(bins - 1);
        out[y * bins + x] += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(width: usize, height: usize) -> Vec<f32> {
        (0..width * height)
            .map(|index| {
                let x = index % width;
                let y = index / width;
                ((x * 3 + y * 5) % 256) as f32
            })
            .collect()
    }

    #[test]
    fn identical_channels_are_perfectly_colocalized() {
        let values: Vec<f32> = (0..4096).map(|i| (i % 251) as f32).collect();
        let options = ColocOptions {
            auto_thresholds: false,
            threshold_a: 0.0,
            threshold_b: 0.0,
            permutations: 20,
            ..Default::default()
        };
        let result = colocalization(&values, &values, &options);
        assert!((result.pearson - 1.0).abs() < 1e-5, "r={}", result.pearson);
        assert!((result.manders_m1 - 1.0).abs() < 1e-5);
        assert!((result.manders_m2 - 1.0).abs() < 1e-5);
        assert!((result.overlap - 1.0).abs() < 1e-5);
        assert!(
            (result.costes_p - 1.0 / 21.0).abs() < 1e-6,
            "p={}",
            result.costes_p
        );
    }

    #[test]
    fn independent_channels_are_not_significant() {
        let a: Vec<f32> = (0..64 * 64).map(|i| ((i * 37) % 256) as f32).collect();
        let b: Vec<f32> = (0..64 * 64).map(|i| ((i * 89 + 17) % 256) as f32).collect();
        let options = ColocOptions {
            auto_thresholds: false,
            threshold_a: 0.0,
            threshold_b: 0.0,
            permutations: 99,
            seed: 7,
            ..Default::default()
        };
        let result = colocalization(&a, &b, &options);
        assert!(result.costes_p > 0.05, "p={}", result.costes_p);
    }

    #[test]
    fn manders_matches_a_known_example() {
        let a = [1.0, 1.0, 0.0];
        let b = [1.0, 0.0, 0.0];
        let options = ColocOptions {
            auto_thresholds: false,
            threshold_a: 0.5,
            threshold_b: 0.5,
            permutations: 5,
            ..Default::default()
        };
        let result = colocalization(&a, &b, &options);
        assert!(
            (result.manders_m1 - 0.5).abs() < 1e-6,
            "m1={}",
            result.manders_m1
        );
        assert!(
            (result.manders_m2 - 1.0).abs() < 1e-6,
            "m2={}",
            result.manders_m2
        );
        assert!(
            (result.overlap - 1.0).abs() < 1e-6,
            "overlap={}",
            result.overlap
        );
        assert!(result.overlap >= 0.0 && result.overlap <= 1.0);
    }

    #[test]
    fn auto_thresholds_stay_inside_the_data() {
        let a = gradient(32, 32);
        let mut b = Vec::with_capacity(a.len());
        for value in &a {
            b.push((value * 0.8 + 3.0).min(255.0));
        }
        let result = colocalization(&a, &b, &ColocOptions::default());
        assert!(result.threshold_a >= 0.0 && result.threshold_a <= 255.0);
        assert!(result.threshold_b >= 0.0 && result.threshold_b <= 255.0);
        assert!(result.above_a > 0);
        assert!(result.above_b > 0);
    }

    #[test]
    fn overlap_cannot_exceed_one() {
        let a = [255.0, 255.0];
        let b = [255.0, 0.0];
        let result = colocalization(
            &a,
            &b,
            &ColocOptions {
                auto_thresholds: false,
                threshold_a: 0.0,
                threshold_b: 0.0,
                ..Default::default()
            },
        );
        assert!(result.overlap <= 1.0, "overlap={}", result.overlap);
        assert!((result.overlap - 1.0).abs() < 1e-6);
    }

    #[test]
    fn per_object_finds_two_components() {
        let w = 20usize;
        let h = 10usize;
        let mut mask = vec![0u8; w * h];
        let mut a = vec![0f32; w * h];
        let mut b = vec![0f32; w * h];
        for y in 2..6 {
            for x in 2..6 {
                mask[y * w + x] = 1;
                a[y * w + x] = (x + y) as f32;
                b[y * w + x] = (x * 2 + y) as f32;
            }
        }
        for y in 2..6 {
            for x in 12..16 {
                mask[y * w + x] = 1;
                a[y * w + x] = (x * y) as f32;
                b[y * w + x] = (x + y * 3) as f32;
            }
        }
        let objects = per_object(&a, &b, &mask, w as u32, h as u32, 4);
        assert_eq!(objects.len(), 2, "{objects:?}");
        assert!(objects.iter().all(|object| object.pixels == 16));
        assert!(objects.iter().all(|object| object.pearson.is_finite()));
    }

    #[test]
    fn histogram_counts_every_pixel() {
        let a: Vec<f32> = (0..1000).map(|i| (i % 256) as f32).collect();
        let b: Vec<f32> = (0..1000).map(|i| ((i * 7) % 256) as f32).collect();
        let histogram = histogram_2d(&a, &b, 16);
        assert_eq!(histogram.len(), 256);
        assert_eq!(histogram.iter().sum::<u32>(), 1000);
    }

    #[test]
    fn scatter_is_bounded_and_deterministic() {
        let a: Vec<f32> = (0..1000).map(|i| i as f32).collect();
        let points = scatter(&a, &a, 10);
        assert_eq!(points.len(), 10);
        assert_eq!(points, scatter(&a, &a, 10));
        assert_eq!(points[0], (0.0, 0.0));
    }
}
