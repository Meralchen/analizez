//! Intensity profile along a freely drawn line.
//!
//! The profile samples the original values with bilinear interpolation and
//! averages over a perpendicular width. It never rescales or clips the values,
//! so saturation stays visible in the result.
//!
//! `distance_um` is in micrometres when `um_per_px` is set. Without a scale it
//! carries the distance in pixels; the field name is kept for a stable API.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ProfilePoint {
    pub distance_um: f32,
    pub value: f32,
}

/// Sample a line profile from `(x0, y0)` to `(x1, y1)`.
///
/// * `width_px` is the full perpendicular width in pixels. A value below one
///   pixel is treated as one pixel.
/// * Samples outside the image are clamped to the nearest edge pixel.
/// * A line with zero length returns exactly one point.
/// * Invalid image dimensions or a value slice that does not match them return
///   an empty profile.
pub fn line_profile(
    values: &[f32],
    w: u32,
    h: u32,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    width_px: f32,
    um_per_px: Option<f32>,
) -> Vec<ProfilePoint> {
    if w == 0 || h == 0 || values.len() != w as usize * h as usize {
        return Vec::new();
    }
    if !x0.is_finite() || !y0.is_finite() || !x1.is_finite() || !y1.is_finite() {
        return Vec::new();
    }

    let dx = x1 - x0;
    let dy = y1 - y0;
    let length_px = (dx * dx + dy * dy).sqrt();
    let width = width_px.max(1.0);
    let scale = um_per_px.filter(|value| value.is_finite() && *value > 0.0);

    if length_px <= f32::EPSILON {
        return vec![ProfilePoint {
            distance_um: 0.0,
            value: sample_width(values, w, h, x0, y0, 0.0, 0.0, width),
        }];
    }

    // Enough samples to follow the line pixel by pixel.
    let steps = (length_px * 2.0).ceil().max(1.0) as usize;
    let ux = dx / length_px;
    let uy = dy / length_px;
    let mut out = Vec::with_capacity(steps + 1);
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let x = x0 + dx * t;
        let y = y0 + dy * t;
        let distance_px = length_px * t;
        let distance = match scale {
            Some(um_per_px) => distance_px * um_per_px,
            None => distance_px,
        };
        out.push(ProfilePoint {
            distance_um: distance,
            value: sample_width(values, w, h, x, y, ux, uy, width),
        });
    }
    out
}

/// Mean of perpendicular samples around `(x, y)`.
fn sample_width(
    values: &[f32],
    w: u32,
    h: u32,
    x: f32,
    y: f32,
    ux: f32,
    uy: f32,
    width: f32,
) -> f32 {
    let nx = -uy;
    let ny = ux;
    let count = width.ceil().max(1.0) as usize;
    let mut sum = 0.0f64;
    for index in 0..count {
        let offset = if count == 1 {
            0.0
        } else {
            -width * 0.5 + width * (index as f32 + 0.5) / count as f32
        };
        sum += bilinear(values, w, h, x + nx * offset, y + ny * offset) as f64;
    }
    (sum / count as f64) as f32
}

/// Bilinear sample with edge clamping.
fn bilinear(values: &[f32], w: u32, h: u32, x: f32, y: f32) -> f32 {
    let max_x = w.saturating_sub(1) as f32;
    let max_y = h.saturating_sub(1) as f32;
    let x = x.clamp(0.0, max_x);
    let y = y.clamp(0.0, max_y);
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = (x0 + 1).min(w.saturating_sub(1));
    let y1 = (y0 + 1).min(h.saturating_sub(1));
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let w_usize = w as usize;
    let top_left = values[y0 as usize * w_usize + x0 as usize];
    let top_right = values[y0 as usize * w_usize + x1 as usize];
    let bottom_left = values[y1 as usize * w_usize + x0 as usize];
    let bottom_right = values[y1 as usize * w_usize + x1 as usize];
    let top = top_left + (top_right - top_left) * fx;
    let bottom = bottom_left + (bottom_right - bottom_left) * fx;
    top + (bottom - top) * fy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(w: u32, h: u32) -> Vec<f32> {
        (0..w * h).map(|index| (index % w) as f32 * 10.0).collect()
    }

    #[test]
    fn horizontal_gradient_rises_with_distance() {
        let values = gradient(10, 3);
        let profile = line_profile(&values, 10, 3, 0.5, 1.5, 9.5, 1.5, 1.0, None);
        assert!(profile.len() >= 10);
        assert_eq!(profile[0].distance_um, 0.0);
        assert!((profile[0].value - 5.0).abs() < 0.01, "{:?}", profile[0]);
        let last = profile.last().expect("last point");
        assert!((last.distance_um - 9.0).abs() < 1e-3);
        assert!((last.value - 90.0).abs() < 0.01);
        for pair in profile.windows(2) {
            assert!(pair[1].distance_um > pair[0].distance_um);
        }
    }

    #[test]
    fn micrometre_distance_uses_the_scale() {
        let values = gradient(10, 3);
        let profile = line_profile(&values, 10, 3, 0.5, 1.5, 9.5, 1.5, 1.0, Some(0.5));
        let last = profile.last().expect("last point");
        assert!((last.distance_um - 4.5).abs() < 1e-3, "{last:?}");
    }

    #[test]
    fn width_averages_two_rows() {
        // Row 0 is dark, row 1 is bright. A two-pixel wide line on y = 0.5
        // must average both rows to the middle value.
        let values = vec![0.0, 0.0, 0.0, 0.0, 10.0, 10.0, 10.0, 10.0];
        let profile = line_profile(&values, 4, 2, 0.5, 0.5, 2.5, 0.5, 2.0, None);
        assert!(!profile.is_empty());
        for point in &profile {
            assert!((point.value - 5.0).abs() < 0.01, "{point:?}");
        }
    }

    #[test]
    fn a_line_without_length_returns_one_point() {
        let values = gradient(5, 5);
        let profile = line_profile(&values, 5, 5, 2.0, 2.0, 2.0, 2.0, 3.0, Some(0.25));
        assert_eq!(profile.len(), 1);
        assert_eq!(profile[0].distance_um, 0.0);
        assert!((profile[0].value - 20.0).abs() < 0.01);
    }

    #[test]
    fn invalid_input_returns_an_empty_profile() {
        assert!(line_profile(&[0.0, 1.0], 10, 10, 0.0, 0.0, 1.0, 1.0, 1.0, None).is_empty());
        assert!(line_profile(&[], 0, 0, 0.0, 0.0, 1.0, 1.0, 1.0, None).is_empty());
        assert!(line_profile(&[0.0; 9], 3, 3, f32::NAN, 0.0, 1.0, 1.0, 1.0, None).is_empty());
    }

    #[test]
    fn values_are_not_clipped_or_rescaled() {
        let values = vec![1000.0; 16];
        let profile = line_profile(&values, 4, 4, 0.0, 0.0, 3.0, 3.0, 1.0, None);
        assert!(profile.iter().all(|point| point.value == 1000.0));
    }
}
