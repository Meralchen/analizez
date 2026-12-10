//! Flat-field correction from a smooth illumination background.

use image::RgbaImage;

/// Correct a single-channel image. The background is a box mean with the given
/// radius; the global mean sets the target level.
pub fn flat_field_gray(
    values: &[f32],
    width: u32,
    height: u32,
    radius: u32,
) -> Result<Vec<f32>, String> {
    let w = width as usize;
    let h = height as usize;
    if w == 0 || h == 0 || values.len() != w * h {
        return Err("Flat-Field: Die Werte passen nicht zur Bildgröße.".to_string());
    }
    let _ = radius;
    let background = fit_background(values, w, h);
    let mean = values.iter().map(|v| *v as f64).sum::<f64>() / values.len() as f64;
    let mean = mean.max(1e-6) as f32;
    let mut out = Vec::with_capacity(values.len());
    for (value, background) in values.iter().zip(background.iter()) {
        let corrected = if *background > 1e-6 {
            *value * mean / *background
        } else {
            *value
        };
        out.push(corrected.clamp(0.0, 65535.0));
    }
    Ok(out)
}

/// Correct an RGB image per channel. Alpha stays unchanged.
pub fn flat_field(image: &RgbaImage, radius: u32) -> Result<RgbaImage, String> {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return Err("Flat-Field: Das Bild ist leer.".to_string());
    }
    let n = w as usize * h as usize;
    let mut out = image.clone();
    for channel in 0..3 {
        let mut values = Vec::with_capacity(n);
        for pixel in image.pixels() {
            values.push(pixel[channel] as f32);
        }
        let corrected = flat_field_gray(&values, w, h, radius)?;
        for (index, value) in corrected.iter().enumerate() {
            let x = index as u32 % w;
            let y = index as u32 / w;
            let mut pixel = *out.get_pixel(x, y);
            pixel[channel] = value.round().clamp(0.0, 255.0) as u8;
            out.put_pixel(x, y, pixel);
        }
    }
    Ok(out)
}

/// Fit a smooth quadratic background. Dark objects are excluded in a second
/// pass, so the fit follows the illumination and not the cells.
fn fit_background(values: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut exclude = vec![false; values.len()];
    let mut coefficients = [0f64; 6];
    for pass in 0..2 {
        let mut matrix = [[0f64; 6]; 6];
        let mut rhs = [0f64; 6];
        for y in 0..h {
            let yn = y as f64 / (h.max(2) - 1) as f64 * 2.0 - 1.0;
            for x in 0..w {
                let index = y * w + x;
                if exclude[index] {
                    continue;
                }
                let xn = x as f64 / (w.max(2) - 1) as f64 * 2.0 - 1.0;
                let terms = [1.0, xn, yn, xn * xn, xn * yn, yn * yn];
                let value = values[index] as f64;
                for row in 0..6 {
                    rhs[row] += terms[row] * value;
                    for column in 0..6 {
                        matrix[row][column] += terms[row] * terms[column];
                    }
                }
            }
        }
        coefficients = solve(matrix, rhs);
        if pass == 0 {
            let mut residuals: Vec<f64> = Vec::with_capacity(values.len());
            for y in 0..h {
                let yn = y as f64 / (h.max(2) - 1) as f64 * 2.0 - 1.0;
                for x in 0..w {
                    let xn = x as f64 / (w.max(2) - 1) as f64 * 2.0 - 1.0;
                    let fit = coefficients[0]
                        + coefficients[1] * xn
                        + coefficients[2] * yn
                        + coefficients[3] * xn * xn
                        + coefficients[4] * xn * yn
                        + coefficients[5] * yn * yn;
                    residuals.push(values[y * w + x] as f64 - fit);
                }
            }
            let sd = standard_deviation(&residuals).max(1.0);
            for (index, residual) in residuals.iter().enumerate() {
                exclude[index] = *residual < -1.5 * sd;
            }
        }
    }
    let mut out = vec![0f32; values.len()];
    for y in 0..h {
        let yn = y as f64 / (h.max(2) - 1) as f64 * 2.0 - 1.0;
        for x in 0..w {
            let xn = x as f64 / (w.max(2) - 1) as f64 * 2.0 - 1.0;
            let fit = coefficients[0]
                + coefficients[1] * xn
                + coefficients[2] * yn
                + coefficients[3] * xn * xn
                + coefficients[4] * xn * yn
                + coefficients[5] * yn * yn;
            out[y * w + x] = fit.max(1e-6) as f32;
        }
    }
    out
}

fn standard_deviation(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let variance = values
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / (values.len() - 1) as f64;
    variance.sqrt()
}

fn solve(mut matrix: [[f64; 6]; 6], mut rhs: [f64; 6]) -> [f64; 6] {
    for column in 0..6 {
        let pivot = (column..6)
            .max_by(|a, b| {
                matrix[*a][column]
                    .abs()
                    .partial_cmp(&matrix[*b][column].abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(column);
        if pivot != column {
            matrix.swap(pivot, column);
            rhs.swap(pivot, column);
        }
        let divisor = matrix[column][column];
        if divisor.abs() < 1e-12 {
            continue;
        }
        for index in column..6 {
            matrix[column][index] /= divisor;
        }
        rhs[column] /= divisor;
        for row in 0..6 {
            if row == column {
                continue;
            }
            let factor = matrix[row][column];
            for index in column..6 {
                matrix[row][index] -= factor * matrix[column][index];
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    rhs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_background_becomes_flat() {
        let image = RgbaImage::from_fn(200, 100, |x, _| {
            let value = (70.0 + x as f32 * 0.5) as u8;
            image::Rgba([value, value, value, 255])
        });
        let corrected = flat_field(&image, 40).unwrap();
        let left = corrected.get_pixel(10, 10)[0] as f32;
        let right = corrected.get_pixel(190, 10)[0] as f32;
        assert!((left - right).abs() < 6.0, "left={left} right={right}");
    }

    #[test]
    fn bad_length_is_an_error() {
        assert!(flat_field_gray(&[1.0, 2.0], 10, 10, 3).is_err());
    }
}
