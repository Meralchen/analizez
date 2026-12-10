//! Two-group statistics and a simple boxplot PNG.

use image::{Rgba, RgbaImage};
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct GroupStats {
    pub n: usize,
    pub mean: f32,
    pub median: f32,
    pub sd: f32,
    pub min: f32,
    pub max: f32,
}

#[derive(Clone, Debug, Default)]
pub struct PairwiseComparison {
    pub a: usize,
    pub b: usize,
    pub z: f32,
    pub p_raw: f32,
    pub p_adjusted: f32,
    pub significant: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MultiComparison {
    pub groups: Vec<GroupStats>,
    pub kruskal_h: f32,
    pub kruskal_df: usize,
    pub kruskal_p: f32,
    pub pairs: Vec<PairwiseComparison>,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct PairedComparison {
    pub n: usize,
    pub mean_a: f32,
    pub mean_b: f32,
    pub mean_diff: f32,
    pub sd_diff: f32,
    pub t: f32,
    pub p: f32,
    pub wilcoxon_w: f32,
    pub wilcoxon_p: f32,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Comparison {
    pub a: GroupStats,
    pub b: GroupStats,
    /// Cohen's d (a minus b), pooled SD.
    pub cohen_d: f32,
    pub mann_whitney_u: f32,
    pub mann_whitney_p: f32,
    pub welch_t: f32,
    pub welch_p: f32,
}

pub fn group(values: &[f32]) -> GroupStats {
    let mut values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if values.is_empty() {
        return GroupStats::default();
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = values.len();
    let mean = values.iter().map(|v| *v as f64).sum::<f64>() / n as f64;
    let variance = values
        .iter()
        .map(|v| {
            let d = *v as f64 - mean;
            d * d
        })
        .sum::<f64>()
        / (n.max(2) - 1) as f64;
    GroupStats {
        n,
        mean: mean as f32,
        median: percentile(&values, 0.5),
        sd: variance.sqrt() as f32,
        min: values[0],
        max: values[n - 1],
    }
}

pub fn compare(a: &[f32], b: &[f32]) -> Comparison {
    let ga = group(a);
    let gb = group(b);
    let mut out = Comparison {
        a: ga.clone(),
        b: gb.clone(),
        ..Default::default()
    };
    if ga.n < 2 || gb.n < 2 {
        return out;
    }
    let pooled = (((ga.n - 1) as f32 * ga.sd * ga.sd + (gb.n - 1) as f32 * gb.sd * gb.sd)
        / (ga.n + gb.n - 2) as f32)
        .sqrt();
    out.cohen_d = if pooled > 0.0 {
        (ga.mean - gb.mean) / pooled
    } else {
        0.0
    };

    let (u, z) = mann_whitney(a, b);
    out.mann_whitney_u = u;
    out.mann_whitney_p = 2.0 * normal_tail(z.abs());

    let se = (ga.sd * ga.sd / ga.n as f32 + gb.sd * gb.sd / gb.n as f32).sqrt();
    out.welch_t = if se > 0.0 {
        (ga.mean - gb.mean) / se
    } else {
        0.0
    };
    out.welch_p = 2.0 * normal_tail(out.welch_t.abs());
    out
}

fn mann_whitney(a: &[f32], b: &[f32]) -> (f32, f32) {
    let mut all: Vec<(f32, u8)> = a
        .iter()
        .map(|v| (*v, 0u8))
        .chain(b.iter().map(|v| (*v, 1u8)))
        .filter(|(v, _)| v.is_finite())
        .collect();
    all.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
    let n = all.len();
    let mut ranks = vec![0f64; n];
    let mut i = 0;
    while i < n {
        let mut j = i + 1;
        while j < n && (all[j].0 - all[i].0).abs() < 1e-9 {
            j += 1;
        }
        let rank = (i + 1 + j) as f64 / 2.0;
        for slot in ranks.iter_mut().take(j).skip(i) {
            *slot = rank;
        }
        i = j;
    }
    let n1 = a.len() as f64;
    let n2 = b.len() as f64;
    let rank_sum: f64 = all
        .iter()
        .zip(ranks.iter())
        .filter(|((_, group), _)| *group == 0)
        .map(|(_, rank)| *rank)
        .sum();
    let u = rank_sum - n1 * (n1 + 1.0) / 2.0;
    let mean_u = n1 * n2 / 2.0;
    let sd_u = (n1 * n2 * (n1 + n2 + 1.0) / 12.0).sqrt();
    let z = if sd_u > 0.0 {
        (u - mean_u) / sd_u
    } else {
        0.0
    };
    (u as f32, z as f32)
}

fn normal_tail(z: f32) -> f32 {
    // Abramowitz-Stegun 7.1.26.
    let x = z.abs() as f64;
    let t = 1.0 / (1.0 + 0.2316419 * x);
    let d = 0.3989423 * (-x * x / 2.0).exp();
    let p = d * t * (0.3193815 + t * (-0.3565638 + t * (1.781478 + t * (-1.821256 + t * 1.330274))));
    (p.max(0.0).min(0.5)) as f32
}

/// Kruskal-Wallis test with Dunn pairwise comparisons and Holm correction.
/// Groups with fewer than two finite values are reported, but no test is run.
pub fn kruskal_wallis(groups: &[Vec<f32>]) -> MultiComparison {
    let clean: Vec<Vec<f32>> = groups
        .iter()
        .map(|group| {
            group
                .iter()
                .copied()
                .filter(|value| value.is_finite())
                .collect()
        })
        .collect();
    let mut out = MultiComparison {
        groups: clean.iter().map(|values| group(values)).collect(),
        ..Default::default()
    };
    if clean.len() < 2 {
        out.warning = Some("Mindestens zwei Gruppen sind nötig.".to_string());
        return out;
    }
    if clean.iter().any(|group| group.len() < 2) {
        out.warning = Some(
            "Mindestens eine Gruppe hat weniger als zwei Werte. Der Test braucht mindestens zwei Werte pro Gruppe."
                .to_string(),
        );
        return out;
    }

    let mut all: Vec<(f64, usize)> = Vec::new();
    for (index, group) in clean.iter().enumerate() {
        for value in group {
            all.push((*value as f64, index));
        }
    }
    all.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let n = all.len();
    let mut ranks = vec![0f64; n];
    let mut tie_sum = 0f64;
    let mut start = 0usize;
    while start < n {
        let mut end = start + 1;
        while end < n && (all[end].0 - all[start].0).abs() < 1e-12 {
            end += 1;
        }
        let count = end - start;
        let rank = (start + 1 + end) as f64 / 2.0;
        for slot in ranks.iter_mut().take(end).skip(start) {
            *slot = rank;
        }
        tie_sum += (count * count * count - count) as f64;
        start = end;
    }

    let mut rank_sums = vec![0f64; clean.len()];
    for (index, (_, group)) in all.iter().enumerate() {
        rank_sums[*group] += ranks[index];
    }
    let n_f = n as f64;
    let h_raw = 12.0 / (n_f * (n_f + 1.0))
        * rank_sums
            .iter()
            .zip(clean.iter())
            .map(|(sum, group)| sum * sum / group.len() as f64)
            .sum::<f64>()
        - 3.0 * (n_f + 1.0);
    let tie_denominator = n_f * n_f * n_f - n_f;
    let correction = if tie_denominator > 0.0 {
        (1.0 - tie_sum / tie_denominator).max(1e-12)
    } else {
        1.0
    };
    let h = (h_raw / correction).max(0.0);
    out.kruskal_h = h as f32;
    out.kruskal_df = clean.len() - 1;
    out.kruskal_p = chi_square_sf(h, out.kruskal_df) as f32;

    let rank_variance = n_f * (n_f + 1.0) / 12.0 - tie_sum / (12.0 * (n_f - 1.0));
    let mut pairs = Vec::new();
    for a in 0..clean.len() {
        for b in (a + 1)..clean.len() {
            let mean_a = rank_sums[a] / clean[a].len() as f64;
            let mean_b = rank_sums[b] / clean[b].len() as f64;
            let se = (rank_variance * (1.0 / clean[a].len() as f64 + 1.0 / clean[b].len() as f64))
                .sqrt();
            let z = if se > 0.0 { (mean_a - mean_b) / se } else { 0.0 };
            let p_raw = (2.0 * normal_tail(z.abs() as f32) as f64).min(1.0);
            pairs.push(PairwiseComparison {
                a,
                b,
                z: z as f32,
                p_raw: p_raw as f32,
                p_adjusted: p_raw as f32,
                significant: false,
            });
        }
    }
    holm(&mut pairs);
    out.pairs = pairs;
    out
}

fn holm(pairs: &mut [PairwiseComparison]) {
    let m = pairs.len();
    if m == 0 {
        return;
    }
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|a, b| {
        pairs[*a]
            .p_raw
            .partial_cmp(&pairs[*b].p_raw)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut previous = 0f32;
    for (rank, index) in order.into_iter().enumerate() {
        let adjusted = (pairs[index].p_raw * (m - rank) as f32).min(1.0);
        let adjusted = adjusted.max(previous);
        pairs[index].p_adjusted = adjusted;
        pairs[index].significant = adjusted < 0.05;
        previous = adjusted;
    }
}

/// Paired t-test and Wilcoxon signed-rank test for two measurements of the same objects.
/// Only complete, finite pairs are used. The Wilcoxon p-value uses a normal
/// approximation with tie correction; n < 6 produces a warning.
pub fn paired(a: &[f32], b: &[f32]) -> PairedComparison {
    let mut left = Vec::new();
    let mut right = Vec::new();
    for (x, y) in a.iter().zip(b.iter()) {
        if x.is_finite() && y.is_finite() {
            left.push(*x);
            right.push(*y);
        }
    }
    let n = left.len();
    let mut out = PairedComparison {
        n,
        ..Default::default()
    };
    if n == 0 {
        out.warning = Some("Keine vollständigen Wertepaare gefunden.".to_string());
        return out;
    }
    out.mean_a = left.iter().sum::<f32>() / n as f32;
    out.mean_b = right.iter().sum::<f32>() / n as f32;
    let diffs: Vec<f32> = left
        .iter()
        .zip(right.iter())
        .map(|(x, y)| x - y)
        .collect();
    out.mean_diff = diffs.iter().sum::<f32>() / n as f32;
    if n >= 2 {
        let variance = diffs
            .iter()
            .map(|value| {
                let delta = *value - out.mean_diff;
                (delta * delta) as f64
            })
            .sum::<f64>()
            / (n - 1) as f64;
        out.sd_diff = variance.sqrt() as f32;
        let se = out.sd_diff / (n as f32).sqrt();
        out.t = if se > 0.0 {
            out.mean_diff / se
        } else {
            0.0
        };
        out.p = student_t_two_sided(out.t, n - 1);
    } else {
        out.p = 1.0;
    }

    let (w, wilcoxon_p) = wilcoxon(&diffs);
    out.wilcoxon_w = w;
    out.wilcoxon_p = wilcoxon_p;
    if n < 6 {
        out.warning = Some(
            "Weniger als sechs Paare: Der Test ist wenig aussagekräftig. Die p-Werte sind unsicher."
                .to_string(),
        );
    }
    out
}

fn wilcoxon(diffs: &[f32]) -> (f32, f32) {
    let nonzero: Vec<f32> = diffs
        .iter()
        .copied()
        .filter(|value| *value != 0.0 && value.is_finite())
        .collect();
    if nonzero.is_empty() {
        return (0.0, 1.0);
    }
    let mut indexed: Vec<(f32, bool)> = nonzero
        .iter()
        .map(|value| (value.abs(), *value > 0.0))
        .collect();
    indexed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let n = indexed.len();
    let mut ranks = vec![0f64; n];
    let mut tie_sum = 0f64;
    let mut start = 0usize;
    while start < n {
        let mut end = start + 1;
        while end < n && (indexed[end].0 - indexed[start].0).abs() < 1e-12 {
            end += 1;
        }
        let count = end - start;
        let rank = (start + 1 + end) as f64 / 2.0;
        for slot in ranks.iter_mut().take(end).skip(start) {
            *slot = rank;
        }
        tie_sum += (count * count * count - count) as f64;
        start = end;
    }
    let mut positive = 0f64;
    for (index, (_, is_positive)) in indexed.iter().enumerate() {
        if *is_positive {
            positive += ranks[index];
        }
    }
    let total = n as f64 * (n as f64 + 1.0) / 2.0;
    let negative = total - positive;
    let w = positive.min(negative);
    let mean = n as f64 * (n as f64 + 1.0) / 4.0;
    let variance = (n as f64 * (n as f64 + 1.0) * (2.0 * n as f64 + 1.0)) / 24.0
        - tie_sum / 48.0;
    let p = if variance > 0.0 {
        let z = (positive - mean) / variance.sqrt();
        2.0 * normal_tail(z.abs() as f32) as f64
    } else {
        1.0
    };
    (w as f32, p.min(1.0) as f32)
}

fn student_t_two_sided(t: f32, df: usize) -> f32 {
    if !t.is_finite() || df == 0 {
        return 1.0;
    }
    let t = t as f64;
    let x = df as f64 / (df as f64 + t * t);
    betai(df as f64 / 2.0, 0.5, x).min(1.0) as f32
}

fn chi_square_sf(x: f64, df: usize) -> f64 {
    if !x.is_finite() || x <= 0.0 {
        return 1.0;
    }
    gamma_q(df as f64 / 2.0, x / 2.0)
}

fn gamma_q(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x < a + 1.0 {
        1.0 - gamma_p_series(a, x)
    } else {
        gamma_q_cf(a, x)
    }
}

fn gamma_p_series(a: f64, x: f64) -> f64 {
    let mut ap = a;
    let mut sum = 1.0 / a;
    let mut del = sum;
    for _ in 0..200 {
        ap += 1.0;
        del *= x / ap;
        sum += del;
        if del.abs() < sum.abs() * 3e-12 {
            break;
        }
    }
    sum * (-x + a * x.ln() - ln_gamma(a)).exp()
}

fn gamma_q_cf(a: f64, x: f64) -> f64 {
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / 1e-300;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..=200 {
        let an = -(i as f64) * (i as f64 - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < 1e-300 {
            d = 1e-300;
        }
        c = b + an / c;
        if c.abs() < 1e-300 {
            c = 1e-300;
        }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < 3e-12 {
            break;
        }
    }
    (-x + a * x.ln() - ln_gamma(a)).exp() * h
}

fn betai(a: f64, b: f64, x: f64) -> f64 {
    if !(0.0..=1.0).contains(&x) {
        return if x < 0.0 { 0.0 } else { 1.0 };
    }
    if x == 0.0 {
        return 0.0;
    }
    if x == 1.0 {
        return 1.0;
    }
    let bt = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b)
        + a * x.ln()
        + b * (1.0 - x).ln())
        .exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * betacf(a, b, x) / a
    } else {
        1.0 - bt * betacf(b, a, 1.0 - x) / b
    }
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < 1e-300 {
        d = 1e-300;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=200 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < 1e-300 {
            d = 1e-300;
        }
        c = 1.0 + aa / c;
        if c.abs() < 1e-300 {
            c = 1e-300;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < 1e-300 {
            d = 1e-300;
        }
        c = 1.0 + aa / c;
        if c.abs() < 1e-300 {
            c = 1e-300;
        }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < 3e-12 {
            break;
        }
    }
    h
}

fn ln_gamma(xx: f64) -> f64 {
    const COF: [f64; 6] = [
        76.18009172947146,
        -86.50532032941677,
        24.01409824083091,
        -1.231739572450155,
        0.1208650973866179e-2,
        -0.5395239384953e-5,
    ];
    let x = xx;
    let mut y = xx;
    let mut tmp = x + 5.5;
    tmp -= (x + 0.5) * tmp.ln();
    let mut ser = 1.000000000190015;
    for coefficient in COF {
        y += 1.0;
        ser += coefficient / y;
    }
    -tmp + (2.5066282746310005 * ser / x).ln()
}

fn percentile(sorted: &[f32], fraction: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let position = (sorted.len() - 1) as f32 * fraction.clamp(0.0, 1.0);
    let low = position.floor() as usize;
    let high = position.ceil() as usize;
    sorted[low] + (sorted[high] - sorted[low]) * (position - low as f32)
}

/// Build a two-group boxplot image. The y axis is scaled to both groups.
pub fn boxplot_image(a: &[f32], b: &[f32], label_a: &str, label_b: &str) -> Result<RgbaImage, String> {
    let width = 640u32;
    let height = 420u32;
    let mut image = RgbaImage::from_pixel(width, height, Rgba([250, 249, 245, 255]));
    let all: Vec<f32> = a.iter().chain(b.iter()).copied().filter(|v| v.is_finite()).collect();
    if all.is_empty() {
        return Err("Keine Werte für den Boxplot.".to_string());
    }
    let min = all.iter().copied().fold(f32::INFINITY, f32::min);
    let max = all.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let span = (max - min).max(1e-6);
    let top = 40.0;
    let bottom = height as f32 - 60.0;
    let y_of = |value: f32| bottom - (value - min) / span * (bottom - top);
    for step in 0..=4 {
        let value = min + span * step as f32 / 4.0;
        let y = y_of(value) as u32;
        for x in 40..width - 20 {
            image.put_pixel(x, y, Rgba([225, 222, 214, 255]));
        }
    }
    for (index, values) in [a, b].iter().enumerate() {
        let mut values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
        if values.is_empty() {
            continue;
        }
        values.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        let q1 = percentile(&values, 0.25);
        let median = percentile(&values, 0.5);
        let q3 = percentile(&values, 0.75);
        let center = 190.0 + index as f32 * 260.0;
        let box_w = 110.0;
        let color = if index == 0 {
            Rgba([16, 150, 130, 255])
        } else {
            Rgba([210, 130, 40, 255])
        };
        for y in y_of(q3) as u32..=y_of(q1) as u32 {
            for x in (center - box_w / 2.0) as u32..=(center + box_w / 2.0) as u32 {
                image.put_pixel(x, y, Rgba([color[0], color[1], color[2], 60]));
            }
        }
        draw_line(&mut image, center - box_w / 2.0, y_of(q1), center + box_w / 2.0, y_of(q1), color);
        draw_line(&mut image, center - box_w / 2.0, y_of(q3), center + box_w / 2.0, y_of(q3), color);
        draw_line(&mut image, center - box_w / 2.0, y_of(median), center + box_w / 2.0, y_of(median), Rgba([30, 30, 30, 255]));
        draw_line(&mut image, center, y_of(q3), center, y_of(values[0]), color);
        draw_line(&mut image, center, y_of(q1), center, y_of(values[values.len() - 1]), color);
        draw_line(&mut image, center - 25.0, y_of(values[0]), center + 25.0, y_of(values[0]), color);
        draw_line(&mut image, center - 25.0, y_of(values[values.len() - 1]), center + 25.0, y_of(values[values.len() - 1]), color);
        let label = if index == 0 { label_a } else { label_b };
        draw_text(&mut image, center - 30.0, height as f32 - 38.0, label, Rgba([40, 40, 40, 255]));
    }
    Ok(image)
}

/// Write a two-group boxplot as PNG.
pub fn boxplot_png(
    path: &Path,
    a: &[f32],
    b: &[f32],
    label_a: &str,
    label_b: &str,
) -> Result<(), String> {
    boxplot_image(a, b, label_a, label_b)?
        .save(path)
        .map_err(|error| format!("Boxplot speichern fehlgeschlagen: {error}"))
}

fn draw_line(image: &mut RgbaImage, x0: f32, y0: f32, x1: f32, y1: f32, color: Rgba<u8>) {
    let steps = ((x1 - x0).abs().max((y1 - y0).abs()) * 2.0).max(1.0) as usize;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let x = (x0 + (x1 - x0) * t).round() as i32;
        let y = (y0 + (y1 - y0) * t).round() as i32;
        if x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32 {
            image.put_pixel(x as u32, y as u32, color);
        }
    }
}

fn draw_text(image: &mut RgbaImage, x: f32, y: f32, text: &str, color: Rgba<u8>) {
    // Tiny 5×7 bitmap font for the two group labels.
    let mut cursor = x;
    for character in text.chars().take(18) {
        let glyph = glyph(character);
        for (row, bits) in glyph.iter().enumerate() {
            for column in 0..5 {
                if bits & (1 << (4 - column)) != 0 {
                    let px = cursor + column as f32;
                    let py = y + row as f32;
                    if px >= 0.0 && py >= 0.0 && px < image.width() as f32 && py < image.height() as f32 {
                        image.put_pixel(px as u32, py as u32, color);
                    }
                }
            }
        }
        cursor += 6.0;
    }
}

fn glyph(character: char) -> [u8; 7] {
    match character.to_ascii_uppercase() {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b11110, 0b10001, 0b10001, 0b10001, 0b11110],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        _ => [0; 7],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_and_effect_size() {
        let a = [1.0, 2.0, 3.0, 4.0, 5.0];
        let b = [11.0, 12.0, 13.0, 14.0, 15.0];
        let result = compare(&a, &b);
        assert_eq!(result.a.median, 3.0);
        assert_eq!(result.b.median, 13.0);
        assert!(result.cohen_d < -2.0);
        assert!(result.mann_whitney_p < 0.05);
        assert!(result.welch_p < 0.05);
    }

    #[test]
    fn kruskal_wallis_finds_separated_groups_and_adjusts_pairs() {
        let result = kruskal_wallis(&[
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
            vec![11.0, 12.0, 13.0, 14.0, 15.0],
            vec![21.0, 22.0, 23.0, 24.0, 25.0],
        ]);
        assert!(result.warning.is_none(), "{:?}", result.warning);
        assert_eq!(result.groups.len(), 3);
        assert_eq!(result.kruskal_df, 2);
        assert!(result.kruskal_p < 0.01, "p={}", result.kruskal_p);
        assert_eq!(result.pairs.len(), 3);
        assert!(result.pairs.iter().all(|pair| pair.p_adjusted >= pair.p_raw));
        assert!(result.pairs.iter().all(|pair| pair.p_adjusted <= 1.0));
        assert!(result.pairs.iter().any(|pair| pair.significant));
    }

    #[test]
    fn kruskal_wallis_warns_for_a_group_that_is_too_small() {
        let result = kruskal_wallis(&[vec![1.0], vec![2.0, 3.0, 4.0]]);
        assert!(result.warning.is_some());
        assert!(result.pairs.is_empty());
    }

    #[test]
    fn paired_t_and_wilcoxon_find_a_consistent_shift() {
        let a = [10.0, 12.0, 14.0, 16.0, 18.0, 20.0];
        let b = [11.0, 14.0, 15.0, 18.0, 19.0, 22.0];
        let result = paired(&a, &b);
        assert_eq!(result.n, 6);
        assert!(result.warning.is_none());
        assert!(result.p < 0.05, "t p={}", result.p);
        assert!(result.wilcoxon_p < 0.05, "wilcoxon p={}", result.wilcoxon_p);
        assert!(result.mean_diff < 0.0);
        assert!(result.t < 0.0);
    }

    #[test]
    fn paired_uses_only_complete_pairs_and_warns_when_short() {
        let a = [1.0, 2.0, 3.0, f32::NAN, 5.0];
        let b = [2.0, 4.0, 6.0, 8.0];
        let result = paired(&a, &b);
        assert_eq!(result.n, 3);
        assert!(result.warning.is_some());
    }

    #[test]
    fn boxplot_is_written() {
        let path = std::env::temp_dir().join(format!("analizez-box-{}.png", std::process::id()));
        boxplot_png(&path, &[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], "A", "B").unwrap();
        assert!(path.metadata().unwrap().len() > 1000);
        let _ = std::fs::remove_file(path);
    }
}
