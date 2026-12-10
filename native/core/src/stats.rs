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
    fn boxplot_is_written() {
        let path = std::env::temp_dir().join(format!("analizez-box-{}.png", std::process::id()));
        boxplot_png(&path, &[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], "A", "B").unwrap();
        assert!(path.metadata().unwrap().len() > 1000);
        let _ = std::fs::remove_file(path);
    }
}
