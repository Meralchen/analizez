//! Preview-only image enhancement.
//!
//! The functions never touch the original image. The app shows the result as a
//! display texture and keeps measuring the original pixels. This module exists
//! because blurred microscopy images are hard to judge by eye; it must not
//! change a single measurement.

use image::{Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Denoise {
    #[default]
    Off,
    Light,
    Medium,
}

impl Denoise {
    pub fn de(self) -> &'static str {
        match self {
            Self::Off => "Aus",
            Self::Light => "Leicht",
            Self::Medium => "Mittel",
        }
    }

    pub fn en(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Light => "Light",
            Self::Medium => "Medium",
        }
    }

    fn radius(self) -> u32 {
        match self {
            Self::Off => 0,
            Self::Light => 1,
            Self::Medium => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnhanceSettings {
    /// 0..1. Zero means no sharpening.
    pub sharpen: f32,
    pub denoise: Denoise,
}

impl Default for EnhanceSettings {
    fn default() -> Self {
        Self {
            sharpen: 0.0,
            denoise: Denoise::Off,
        }
    }
}

impl EnhanceSettings {
    pub fn active(&self) -> bool {
        self.sharpen > 0.0 || self.denoise != Denoise::Off
    }
}

/// Denoise first, then sharpen. The order matters: sharpening noise first would
/// make the noise stronger and the preview misleading.
pub fn enhance(image: &RgbaImage, settings: &EnhanceSettings) -> RgbaImage {
    let mut out = image.clone();
    if settings.denoise != Denoise::Off {
        out = median(&out, settings.denoise.radius());
    }
    if settings.sharpen > 0.0 {
        out = unsharp(&out, settings.sharpen.clamp(0.0, 1.0));
    }
    out
}

/// Absolute per-pixel difference, amplified for the eye. Identical images give
/// a black image. A larger difference is brighter.
pub fn difference(original: &RgbaImage, enhanced: &RgbaImage) -> RgbaImage {
    let (width, height) = original.dimensions();
    let mut out = RgbaImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let a = original.get_pixel(x, y);
            let b = enhanced.get_pixel(x, y);
            let mut value = [0u8; 3];
            for channel in 0..3 {
                let delta = (a[channel] as i32 - b[channel] as i32).unsigned_abs();
                value[channel] = (delta * 6).min(255) as u8;
            }
            // Cyan tint: a pure gray difference is easy to confuse with the image.
            out.put_pixel(
                x,
                y,
                Rgba([value[0] / 3, value[1], value[2], 255]),
            );
        }
    }
    out
}

fn unsharp(image: &RgbaImage, strength: f32) -> RgbaImage {
    let (width, height) = image.dimensions();
    let amount = strength * 1.6;
    let mut out = RgbaImage::new(width, height);
    for y in 0..height {
        for x in 0..width {
            let center = image.get_pixel(x, y);
            let mut blurred = [0f32; 3];
            let mut weight = 0f32;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let sx = (x as i32 + dx).clamp(0, width as i32 - 1) as u32;
                    let sy = (y as i32 + dy).clamp(0, height as i32 - 1) as u32;
                    let w = if dx == 0 && dy == 0 { 4.0 } else if dx == 0 || dy == 0 { 2.0 } else { 1.0 };
                    let pixel = image.get_pixel(sx, sy);
                    for channel in 0..3 {
                        blurred[channel] += pixel[channel] as f32 * w;
                    }
                    weight += w;
                }
            }
            let mut value = [0u8; 3];
            for channel in 0..3 {
                let blur = blurred[channel] / weight;
                let sharp = center[channel] as f32 + amount * (center[channel] as f32 - blur);
                value[channel] = sharp.round().clamp(0.0, 255.0) as u8;
            }
            out.put_pixel(x, y, Rgba([value[0], value[1], value[2], center[3]]));
        }
    }
    out
}

/// Median filter on each colour channel. It removes salt-and-pepper noise and
/// keeps edges sharper than a mean filter.
fn median(image: &RgbaImage, radius: u32) -> RgbaImage {
    let (width, height) = image.dimensions();
    let mut out = RgbaImage::new(width, height);
    let side = (radius * 2 + 1) as usize;
    let mut window = [0u8; 25];
    for y in 0..height {
        for x in 0..width {
            let mut value = [0u8; 3];
            for channel in 0..3 {
                let mut count = 0usize;
                for dy in -(radius as i32)..=(radius as i32) {
                    for dx in -(radius as i32)..=(radius as i32) {
                        let sx = (x as i32 + dx).clamp(0, width as i32 - 1) as u32;
                        let sy = (y as i32 + dy).clamp(0, height as i32 - 1) as u32;
                        window[count] = image.get_pixel(sx, sy)[channel];
                        count += 1;
                    }
                }
                let values = &mut window[..count.min(side * side)];
                values.sort_unstable();
                value[channel] = values[values.len() / 2];
            }
            out.put_pixel(x, y, Rgba([value[0], value[1], value[2], image.get_pixel(x, y)[3]]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::imageops::FilterType;

    fn edge_image() -> RgbaImage {
        let mut image = RgbaImage::from_pixel(32, 32, Rgba([30, 30, 30, 255]));
        for y in 0..32 {
            for x in 16..32 {
                image.put_pixel(x, y, Rgba([220, 220, 220, 255]));
            }
        }
        image
    }

    fn vertical_contrast(image: &RgbaImage) -> u64 {
        let mut sum = 0u64;
        for y in 0..image.height() {
            let left = image.get_pixel(15, y)[0] as i64;
            let right = image.get_pixel(16, y)[0] as i64;
            sum += (left - right).unsigned_abs();
        }
        sum
    }

    #[test]
    fn enhancement_never_changes_the_original() {
        let original = edge_image();
        let before = original.clone();
        let settings = EnhanceSettings {
            sharpen: 1.0,
            denoise: Denoise::Medium,
        };
        let _ = enhance(&original, &settings);
        assert_eq!(original, before);
    }

    #[test]
    fn sharpen_raises_edge_contrast() {
        let original = edge_image();
        let sharp = enhance(
            &original,
            &EnhanceSettings {
                sharpen: 1.0,
                denoise: Denoise::Off,
            },
        );
        assert!(vertical_contrast(&sharp) > vertical_contrast(&original));
    }

    #[test]
    fn denoise_reduces_noise_variance() {
        let mut noisy = RgbaImage::from_pixel(40, 40, Rgba([128, 128, 128, 255]));
        // Salt-and-pepper noise: isolated bright and dark pixels, the noise a
        // median filter is made for.
        for y in 0..40 {
            for x in 0..40 {
                if (x * 7 + y * 11) % 13 == 0 {
                    let value = if (x + y) % 2 == 0 { 0 } else { 255 };
                    noisy.put_pixel(x, y, Rgba([value, value, value, 255]));
                }
            }
        }
        let smooth = enhance(
            &noisy,
            &EnhanceSettings {
                sharpen: 0.0,
                denoise: Denoise::Light,
            },
        );
        let variance = |image: &RgbaImage| {
            let values: Vec<f32> = image.pixels().map(|pixel| pixel[0] as f32).collect();
            let mean = values.iter().sum::<f32>() / values.len() as f32;
            values.iter().map(|value| (value - mean).powi(2)).sum::<f32>() / values.len() as f32
        };
        assert!(variance(&smooth) < variance(&noisy) * 0.2);
    }

    #[test]
    fn difference_of_identical_images_is_black() {
        let original = edge_image();
        let diff = difference(&original, &original);
        assert!(diff
            .pixels()
            .all(|pixel| pixel[0] == 0 && pixel[1] == 0 && pixel[2] == 0));
    }

    #[test]
    fn difference_shows_what_changed() {
        let original = edge_image();
        let settings = EnhanceSettings {
            sharpen: 1.0,
            denoise: Denoise::Off,
        };
        let enhanced = enhance(&original, &settings);
        let diff = difference(&original, &enhanced);
        assert!(diff
            .pixels()
            .any(|pixel| pixel[0] != 0 || pixel[1] != 0 || pixel[2] != 0));
        assert_eq!(diff.dimensions(), original.dimensions());
    }

    #[test]
    fn settings_are_inactive_by_default() {
        assert!(!EnhanceSettings::default().active());
        let denoise_only = EnhanceSettings {
            sharpen: 0.0,
            denoise: Denoise::Light,
        };
        assert!(denoise_only.active());
    }

    /// The preview may be downscaled, but the transformation itself must keep
    /// the geometry. A resized preview is only a display detail.
    #[test]
    fn downscaled_preview_keeps_its_size() {
        let original = image::imageops::resize(&edge_image(), 16, 16, FilterType::Triangle);
        let enhanced = enhance(
            &original,
            &EnhanceSettings {
                sharpen: 0.5,
                denoise: Denoise::Light,
            },
        );
        assert_eq!(enhanced.dimensions(), (16, 16));
    }
}
