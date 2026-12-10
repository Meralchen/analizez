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
    /// Lower bound of the 95 % confidence interval of the mean (t distribution).
    pub ci_low: f32,
    /// Upper bound of the 95 % confidence interval of the mean (t distribution).
    pub ci_high: f32,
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
    /// Epsilon squared effect size for Kruskal-Wallis, clamped to 0..1.
    pub epsilon_squared: f32,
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
    /// Hedges' g: Cohen's d with the small-sample correction.
    pub hedges_g: f32,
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
    let sd = variance.sqrt();
    let (ci_low, ci_high) = if n >= 2 {
        let half = t_critical_95((n - 1) as f64) * sd / (n as f64).sqrt();
        ((mean - half) as f32, (mean + half) as f32)
    } else {
        (mean as f32, mean as f32)
    };
    GroupStats {
        n,
        mean: mean as f32,
        median: percentile(&values, 0.5),
        sd: sd as f32,
        min: values[0],
        max: values[n - 1],
        ci_low,
        ci_high,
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
    let correction = 1.0 - 3.0 / (4.0 * (ga.n + gb.n) as f32 - 9.0).max(1.0);
    out.hedges_g = out.cohen_d * correction;

    let (u, z) = mann_whitney(a, b);
    out.mann_whitney_u = u;
    out.mann_whitney_p = (2.0 * normal_tail(z.abs())).min(1.0);

    // Welch t-test with Welch-Satterthwaite degrees of freedom and the exact
    // t distribution. A normal approximation is too optimistic for small n.
    let var_a = (ga.sd as f64) * (ga.sd as f64) / ga.n as f64;
    let var_b = (gb.sd as f64) * (gb.sd as f64) / gb.n as f64;
    let se = (var_a + var_b).sqrt();
    out.welch_t = if se > 0.0 {
        ((ga.mean - gb.mean) as f64 / se) as f32
    } else {
        0.0
    };
    let denominator = var_a * var_a / (ga.n as f64 - 1.0) + var_b * var_b / (gb.n as f64 - 1.0);
    let df = if denominator > 0.0 {
        (var_a + var_b) * (var_a + var_b) / denominator
    } else {
        (ga.n + gb.n - 2) as f64
    };
    out.welch_p = student_t_two_sided_f64(out.welch_t as f64, df).min(1.0) as f32;
    out
}

fn mann_whitney(a: &[f32], b: &[f32]) -> (f32, f32) {
    let a: Vec<f64> = a
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .map(|value| value as f64)
        .collect();
    let b: Vec<f64> = b
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .map(|value| value as f64)
        .collect();
    if a.is_empty() || b.is_empty() {
        return (0.0, 0.0);
    }
    let mut all: Vec<(f64, u8)> = a
        .iter()
        .map(|value| (*value, 0u8))
        .chain(b.iter().map(|value| (*value, 1u8)))
        .collect();
    all.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
    let n = all.len();
    let mut ranks = vec![0f64; n];
    let mut tie_sum = 0f64;
    let mut i = 0;
    while i < n {
        let mut j = i + 1;
        while j < n && (all[j].0 - all[i].0).abs() < 1e-9 {
            j += 1;
        }
        let count = (j - i) as f64;
        let rank = (i + 1 + j) as f64 / 2.0;
        for slot in ranks.iter_mut().take(j).skip(i) {
            *slot = rank;
        }
        tie_sum += count * count * count - count;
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
    let n_f = n1 + n2;
    // Tie-corrected variance of U (Gibbons & Chakraborti).
    let variance = n1 * n2 / 12.0 * ((n_f + 1.0) - tie_sum / (n_f * (n_f - 1.0)));
    let sd_u = variance.max(0.0).sqrt();
    // Continuity correction: move the integer U half a step toward the mean.
    let distance = (u - mean_u).abs();
    let z = if sd_u > 0.0 {
        (distance - 0.5).max(0.0) / sd_u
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
    let p =
        d * t * (0.3193815 + t * (-0.3565638 + t * (1.781478 + t * (-1.821256 + t * 1.330274))));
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
    out.epsilon_squared = if n_f > 1.0 {
        (h / (n_f - 1.0)).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };

    let rank_variance = n_f * (n_f + 1.0) / 12.0 - tie_sum / (12.0 * (n_f - 1.0));
    let mut pairs = Vec::new();
    for a in 0..clean.len() {
        for b in (a + 1)..clean.len() {
            let mean_a = rank_sums[a] / clean[a].len() as f64;
            let mean_b = rank_sums[b] / clean[b].len() as f64;
            let se = (rank_variance * (1.0 / clean[a].len() as f64 + 1.0 / clean[b].len() as f64))
                .sqrt();
            let z = if se > 0.0 {
                (mean_a - mean_b) / se
            } else {
                0.0
            };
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
    if clean.iter().any(|group| group.len() < 5) {
        out.warning = Some(
            "Mindestens eine Gruppe hat weniger als fünf Werte. Die p-Werte sind unsicher; die Stichprobe ist klein."
                .to_string(),
        );
    }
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
    let diffs: Vec<f32> = left.iter().zip(right.iter()).map(|(x, y)| x - y).collect();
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
        out.t = if se > 0.0 { out.mean_diff / se } else { 0.0 };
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
    let variance = (n as f64 * (n as f64 + 1.0) * (2.0 * n as f64 + 1.0)) / 24.0 - tie_sum / 48.0;
    let p = if variance > 0.0 {
        let z = (positive - mean) / variance.sqrt();
        2.0 * normal_tail(z.abs() as f32) as f64
    } else {
        1.0
    };
    (w as f32, p.min(1.0) as f32)
}

fn student_t_two_sided(t: f32, df: usize) -> f32 {
    student_t_two_sided_f64(t as f64, df as f64).min(1.0) as f32
}

fn student_t_two_sided_f64(t: f64, df: f64) -> f64 {
    if !t.is_finite() || df <= 0.0 {
        return 1.0;
    }
    let x = df / (df + t * t);
    betai(df / 2.0, 0.5, x).clamp(0.0, 1.0)
}

/// Critical two-sided 95 % t value for the given degrees of freedom.
fn t_critical_95(df: f64) -> f64 {
    if df <= 0.0 {
        return 0.0;
    }
    let mut low = 0.0f64;
    let mut high = 100.0f64;
    for _ in 0..80 {
        let mid = (low + high) / 2.0;
        if student_t_two_sided_f64(mid, df) > 0.05 {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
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
    let bt = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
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

#[derive(Clone, Debug, Default)]
pub struct BoxplotStats {
    pub q1: f32,
    pub median: f32,
    pub q3: f32,
    pub whisker_low: f32,
    pub whisker_high: f32,
    pub outliers: Vec<f32>,
}

/// Tukey boxplot statistics: whiskers reach the most extreme value inside
/// 1.5 x IQR; values outside the fences are outliers.
pub fn boxplot_stats(values: &[f32]) -> BoxplotStats {
    let mut values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if values.is_empty() {
        return BoxplotStats::default();
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let q1 = percentile(&values, 0.25);
    let median = percentile(&values, 0.5);
    let q3 = percentile(&values, 0.75);
    let iqr = q3 - q1;
    let low_fence = q1 - 1.5 * iqr;
    let high_fence = q3 + 1.5 * iqr;
    let whisker_low = values
        .iter()
        .copied()
        .find(|value| *value >= low_fence)
        .unwrap_or(q1);
    let whisker_high = values
        .iter()
        .rev()
        .copied()
        .find(|value| *value <= high_fence)
        .unwrap_or(q3);
    let outliers = values
        .iter()
        .copied()
        .filter(|value| *value < low_fence || *value > high_fence)
        .collect();
    BoxplotStats {
        q1,
        median,
        q3,
        whisker_low,
        whisker_high,
        outliers,
    }
}

/// Build a two-group boxplot image. The y axis is scaled to both groups.
/// Whiskers end at the last value inside 1.5 x IQR; outliers are drawn as dots.
pub fn boxplot_image(
    a: &[f32],
    b: &[f32],
    label_a: &str,
    label_b: &str,
) -> Result<RgbaImage, String> {
    let width = 640u32;
    let height = 420u32;
    let mut image = RgbaImage::from_pixel(width, height, Rgba([250, 249, 245, 255]));
    let all: Vec<f32> = a
        .iter()
        .chain(b.iter())
        .copied()
        .filter(|v| v.is_finite())
        .collect();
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
        draw_text(
            &mut image,
            8.0,
            y.saturating_sub(3) as f32,
            &format_axis(value),
            Rgba([90, 90, 90, 255]),
        );
    }
    for (index, values) in [a, b].iter().enumerate() {
        let mut values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
        if values.is_empty() {
            continue;
        }
        values.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        let stats = boxplot_stats(&values);
        let center = 190.0 + index as f32 * 260.0;
        let box_w = 110.0;
        let color = if index == 0 {
            Rgba([16, 150, 130, 255])
        } else {
            Rgba([210, 130, 40, 255])
        };
        for y in y_of(stats.q3) as u32..=y_of(stats.q1) as u32 {
            for x in (center - box_w / 2.0) as u32..=(center + box_w / 2.0) as u32 {
                image.put_pixel(x, y, Rgba([color[0], color[1], color[2], 60]));
            }
        }
        draw_line(
            &mut image,
            center - box_w / 2.0,
            y_of(stats.q1),
            center + box_w / 2.0,
            y_of(stats.q1),
            color,
        );
        draw_line(
            &mut image,
            center - box_w / 2.0,
            y_of(stats.q3),
            center + box_w / 2.0,
            y_of(stats.q3),
            color,
        );
        draw_line(
            &mut image,
            center - box_w / 2.0,
            y_of(stats.median),
            center + box_w / 2.0,
            y_of(stats.median),
            Rgba([30, 30, 30, 255]),
        );
        draw_line(
            &mut image,
            center,
            y_of(stats.q3),
            center,
            y_of(stats.whisker_high),
            color,
        );
        draw_line(
            &mut image,
            center,
            y_of(stats.q1),
            center,
            y_of(stats.whisker_low),
            color,
        );
        draw_line(
            &mut image,
            center - 25.0,
            y_of(stats.whisker_low),
            center + 25.0,
            y_of(stats.whisker_low),
            color,
        );
        draw_line(
            &mut image,
            center - 25.0,
            y_of(stats.whisker_high),
            center + 25.0,
            y_of(stats.whisker_high),
            color,
        );
        for outlier in &stats.outliers {
            let x = center.round() as i32;
            let y = y_of(*outlier).round() as i32;
            for dy in -3..=3 {
                for dx in -3..=3 {
                    if dx * dx + dy * dy <= 9 {
                        let px = x + dx;
                        let py = y + dy;
                        if px >= 0 && py >= 0 && px < width as i32 && py < height as i32 {
                            image.put_pixel(px as u32, py as u32, color);
                        }
                    }
                }
            }
        }
        let label = if index == 0 { label_a } else { label_b };
        draw_text(
            &mut image,
            center - 30.0,
            height as f32 - 38.0,
            label,
            Rgba([40, 40, 40, 255]),
        );
    }
    Ok(image)
}

fn format_axis(value: f32) -> String {
    if value.abs() >= 100.0 {
        format!("{value:.0}")
    } else if value.abs() >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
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

/// Violin plot for two or more groups. KDE with Silverman bandwidth, a white
/// median line and a labelled y axis. `unit` is drawn above the plot.
pub fn violin_image(groups: &[(&str, &[f32])], unit: &str) -> Result<RgbaImage, String> {
    let clean: Vec<(String, Vec<f32>)> = groups
        .iter()
        .map(|(label, values)| {
            (
                (*label).to_string(),
                values
                    .iter()
                    .copied()
                    .filter(|value| value.is_finite())
                    .collect::<Vec<f32>>(),
            )
        })
        .filter(|(_, values)| !values.is_empty())
        .collect();
    if clean.is_empty() {
        return Err("Keine Werte für den Violinplot.".to_string());
    }
    let width = 720u32;
    let height = 460u32;
    let left = 82.0f32;
    let right = width as f32 - 28.0;
    let top = 58.0f32;
    let bottom = height as f32 - 66.0;
    let mut image = RgbaImage::from_pixel(width, height, Rgba([250, 249, 245, 255]));
    let min = clean
        .iter()
        .flat_map(|(_, values)| values.iter().copied())
        .fold(f32::INFINITY, f32::min);
    let max = clean
        .iter()
        .flat_map(|(_, values)| values.iter().copied())
        .fold(f32::NEG_INFINITY, f32::max);
    let padding = ((max - min).abs() * 0.08).max(0.5);
    let low = min - padding;
    let high = max + padding;
    let span = (high - low).max(1e-6);
    let y_of = |value: f32| bottom - (value - low) / span * (bottom - top);

    for step in 0..=4 {
        let value = low + span * step as f32 / 4.0;
        let y = y_of(value).round() as u32;
        for x in left as u32..right as u32 {
            image.put_pixel(x, y, Rgba([225, 222, 214, 255]));
        }
        draw_text(
            &mut image,
            18.0,
            y.saturating_sub(3) as f32,
            &format_axis(value),
            Rgba([80, 80, 80, 255]),
        );
    }
    draw_text(&mut image, 18.0, 20.0, unit, Rgba([80, 80, 80, 255]));

    let colors = [
        Rgba([16, 150, 130, 255]),
        Rgba([210, 130, 40, 255]),
        Rgba([120, 92, 180, 255]),
        Rgba([60, 120, 190, 255]),
    ];
    let slot = (right - left) / clean.len() as f32;
    let samples = 180usize;
    for (index, (label, values)) in clean.iter().enumerate() {
        let center = left + slot * (index as f32 + 0.5);
        let half_width = slot * 0.32;
        let color = colors[index % colors.len()];
        let n = values.len() as f64;
        let mean = values.iter().map(|v| *v as f64).sum::<f64>() / n;
        let sd = (values
            .iter()
            .map(|v| (*v as f64 - mean).powi(2))
            .sum::<f64>()
            / (n.max(2.0) - 1.0))
            .sqrt();
        let mut sorted = values.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let iqr = percentile(&sorted, 0.75) - percentile(&sorted, 0.25);
        let spread = sd.min(iqr as f64 / 1.34);
        let bandwidth = if spread.is_finite() && spread > 0.0 {
            0.9 * spread * n.powf(-0.2)
        } else {
            (span as f64 / 50.0).max(1e-6)
        }
        .max(1e-6);
        let densities: Vec<f64> = (0..samples)
            .map(|step| {
                let y = high - span * (step as f32 + 0.5) / samples as f32;
                let sum = values
                    .iter()
                    .map(|value| {
                        let z = (*value as f64 - y as f64) / bandwidth;
                        (-0.5 * z * z).exp()
                    })
                    .sum::<f64>();
                sum / (n * bandwidth * (2.0 * std::f64::consts::PI).sqrt())
            })
            .collect();
        let peak = densities.iter().copied().fold(0.0f64, f64::max).max(1e-12);
        for (step, density) in densities.iter().enumerate() {
            let y = top + (bottom - top) * (step as f32 + 0.5) / samples as f32;
            let half = (density / peak) as f32 * half_width;
            let start = (center - half).round().max(left) as u32;
            let end = (center + half).round().min(right) as u32;
            for x in start..=end {
                let alpha = 0.55f32;
                let background = [250.0f32, 249.0, 245.0];
                let blended = Rgba([
                    (background[0] * (1.0 - alpha) + color[0] as f32 * alpha) as u8,
                    (background[1] * (1.0 - alpha) + color[1] as f32 * alpha) as u8,
                    (background[2] * (1.0 - alpha) + color[2] as f32 * alpha) as u8,
                    255,
                ]);
                image.put_pixel(x, y.round() as u32, blended);
            }
            // Outline on both sides of the violin.
            let left_edge = (center - half).round().clamp(left, right) as u32;
            let right_edge = (center + half).round().clamp(left, right) as u32;
            image.put_pixel(left_edge, y.round() as u32, color);
            image.put_pixel(right_edge, y.round() as u32, color);
        }
        let median = percentile(&sorted, 0.5);
        let median_y = y_of(median).round() as u32;
        draw_line(
            &mut image,
            center - half_width * 0.55,
            median_y as f32,
            center + half_width * 0.55,
            median_y as f32,
            Rgba([30, 30, 30, 255]),
        );
        draw_text(
            &mut image,
            center - 3.0,
            height as f32 - 34.0,
            label,
            Rgba([40, 40, 40, 255]),
        );
    }
    Ok(image)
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
                    if px >= 0.0
                        && py >= 0.0
                        && px < image.width() as f32
                        && py < image.height() as f32
                    {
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
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b11110, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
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
        assert!(result
            .pairs
            .iter()
            .all(|pair| pair.p_adjusted >= pair.p_raw));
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

    #[test]
    fn welch_p_uses_the_t_distribution() {
        let result = compare(&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]);
        assert!(
            (result.welch_p - 0.0209).abs() < 1e-3,
            "welch p={}",
            result.welch_p
        );
        assert!(
            (result.welch_t + 3.6742).abs() < 1e-3,
            "welch t={}",
            result.welch_t
        );
    }

    #[test]
    fn mann_whitney_handles_ties_and_identical_groups() {
        let tied = compare(&[1.0, 2.0, 2.0, 3.0], &[2.0, 3.0, 3.0, 4.0]);
        assert!(
            tied.mann_whitney_p > 0.05 && tied.mann_whitney_p < 0.3,
            "p={}",
            tied.mann_whitney_p
        );
        let identical = compare(&[2.0; 5], &[2.0; 5]);
        assert!((identical.mann_whitney_p - 1.0).abs() < 1e-6);
        assert!(identical.mann_whitney_p.is_finite());
    }

    #[test]
    fn group_has_a_confidence_interval_around_the_mean() {
        let stats = group(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert!(stats.ci_low < stats.mean && stats.mean < stats.ci_high);
        assert!((stats.ci_low - 1.036).abs() < 0.01, "low={}", stats.ci_low);
        assert!(
            (stats.ci_high - 4.964).abs() < 0.01,
            "high={}",
            stats.ci_high
        );
        let one = group(&[7.0]);
        assert_eq!(one.ci_low, 7.0);
        assert_eq!(one.ci_high, 7.0);
    }

    #[test]
    fn hedges_g_is_smaller_than_cohen_d_in_magnitude() {
        let result = compare(&[1.0, 2.0, 3.0, 4.0, 5.0], &[11.0, 12.0, 13.0, 14.0, 15.0]);
        assert!(result.hedges_g.abs() < result.cohen_d.abs());
        assert!(result.hedges_g < 0.0);
    }

    #[test]
    fn kruskal_wallis_reports_epsilon_and_warns_for_small_groups() {
        let result = kruskal_wallis(&[
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
            vec![11.0, 12.0, 13.0, 14.0, 15.0],
            vec![21.0, 22.0, 23.0, 24.0, 25.0],
        ]);
        assert!((0.0..=1.0).contains(&result.epsilon_squared));
        assert!(result.epsilon_squared > 0.5);
        assert!(result.warning.is_none());
        let small = kruskal_wallis(&[vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]);
        assert!(small.warning.is_some());
        assert!(small.kruskal_p.is_finite());
    }

    #[test]
    fn boxplot_uses_the_1_5_iqr_fence_for_outliers() {
        let stats = boxplot_stats(&[1.0, 2.0, 3.0, 4.0, 100.0]);
        assert!((stats.q1 - 2.0).abs() < 1e-6);
        assert!((stats.q3 - 4.0).abs() < 1e-6);
        assert!((stats.whisker_high - 4.0).abs() < 1e-6);
        assert!((stats.whisker_low - 1.0).abs() < 1e-6);
        assert_eq!(stats.outliers, vec![100.0]);
    }

    #[test]
    fn violin_is_written_with_two_groups() {
        let path = std::env::temp_dir().join(format!("analizez-violin-{}.png", std::process::id()));
        let image = violin_image(
            &[("A", &[1.0, 2.0, 3.0, 4.0]), ("B", &[4.0, 5.0, 6.0, 7.0])],
            "um",
        )
        .unwrap();
        image.save(&path).unwrap();
        assert!(path.metadata().unwrap().len() > 1000);
        assert_eq!(image.dimensions(), (720, 460));
        let _ = std::fs::remove_file(path);
    }
}
