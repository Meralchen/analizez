//! Image quality control: focus, exposure, object count and border objects.

use crate::analysis::Blob;
use image::RgbaImage;

#[derive(Clone, Debug, Default)]
pub struct Qc {
    /// Variance of the Laplacian on the 8-bit luma image.
    pub focus: f32,
    pub saturated_percent: f32,
    pub dark_percent: f32,
    pub mean_luma: f32,
    pub objects: usize,
    pub border_objects: usize,
    pub scale_missing: bool,
    pub flags: Vec<String>,
    /// 0 = green, 1 = yellow, 2 = red.
    pub grade: u8,
}

impl Qc {
    pub fn grade_label(&self) -> &'static str {
        match self.grade {
            0 => "grün",
            1 => "gelb",
            _ => "rot",
        }
    }

    pub fn grade_label_lang(&self, lang: crate::i18n::Lang) -> &'static str {
        crate::i18n::grade(lang, self.grade)
    }
}

/// Variance of the 4-neighbour Laplacian. Sharp images have high values.
/// The analysis uses the same measure for its blur warning.
pub fn focus_variance(gray: &[f32], width: usize, height: usize) -> f32 {
    if width < 3 || height < 3 || gray.len() < width * height {
        return 0.0;
    }
    let mut sum = 0f64;
    let mut square_sum = 0f64;
    let mut count = 0usize;
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let i = y * width + x;
            let value = gray[i - 1] + gray[i + 1] + gray[i - width] + gray[i + width] - 4.0 * gray[i];
            sum += value as f64;
            square_sum += (value * value) as f64;
            count += 1;
        }
    }
    if count == 0 {
        return 0.0;
    }
    let mean = sum / count as f64;
    (square_sum / count as f64 - mean * mean).max(0.0) as f32
}

pub fn qc(image: &RgbaImage, blobs: &[Blob], scale_present: bool) -> Qc {
    let (width, height) = image.dimensions();
    let mut out = Qc {
        objects: blobs.len(),
        border_objects: blobs.iter().filter(|blob| blob.border).count(),
        scale_missing: !scale_present,
        ..Default::default()
    };
    if width < 3 || height < 3 {
        out.flags.push("Bild zu klein".to_string());
        out.grade = 2;
        return out;
    }

    let w = width as usize;
    let h = height as usize;
    let raw = image.as_raw();
    let mut luma = Vec::with_capacity(w * h);
    let mut sum = 0f64;
    let mut saturated = 0usize;
    let mut dark = 0usize;
    for index in 0..w * h {
        let p = index * 4;
        let value = 0.299 * raw[p] as f32 + 0.587 * raw[p + 1] as f32 + 0.114 * raw[p + 2] as f32;
        luma.push(value);
        sum += value as f64;
        if value >= 250.0 {
            saturated += 1;
        }
        if value <= 5.0 {
            dark += 1;
        }
    }
    let n = (w * h) as f64;
    out.mean_luma = (sum / n) as f32;
    out.saturated_percent = (saturated as f64 / n * 100.0) as f32;
    out.dark_percent = (dark as f64 / n * 100.0) as f32;

    out.focus = focus_variance(&luma, w, h);

    if out.scale_missing {
        out.flags.push("Maßstab fehlt".to_string());
    }
    if out.focus < 10.0 {
        out.flags.push("Bild unscharf".to_string());
    } else if out.focus < 30.0 {
        out.flags.push("Fokus prüfen".to_string());
    }
    if out.saturated_percent > 5.0 {
        out.flags.push("Überbelichtet".to_string());
    }
    if out.dark_percent > 50.0 || out.mean_luma < 15.0 {
        out.flags.push("Unterbelichtet".to_string());
    }
    if out.objects < 10 {
        out.flags.push("Zu wenige Objekte".to_string());
    }
    if out.objects > 0 && out.border_objects as f32 / out.objects as f32 > 0.25 {
        out.flags.push("Viele Objekte am Rand".to_string());
    }

    out.grade = if out.scale_missing
        || out.focus < 10.0
        || out.saturated_percent > 20.0
        || out.dark_percent > 70.0
    {
        2
    } else if !out.flags.is_empty() {
        1
    } else {
        0
    };
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn checker(size: u32, cell: u32) -> RgbaImage {
        RgbaImage::from_fn(size, size, |x, y| {
            let value = if ((x / cell) + (y / cell)) % 2 == 0 {
                20
            } else {
                235
            };
            Rgba([value, value, value, 255])
        })
    }

    #[test]
    fn sharp_image_has_higher_focus_than_blurred() {
        let sharp = checker(64, 4);
        let blurred = image::imageops::blur(&sharp, 3.0);
        let sharp_qc = qc(&sharp, &[], true);
        let blurred_qc = qc(&blurred, &[], true);
        assert!(
            sharp_qc.focus > blurred_qc.focus * 3.0,
            "sharp={} blurred={}",
            sharp_qc.focus,
            blurred_qc.focus
        );
        assert!(blurred_qc
            .flags
            .iter()
            .any(|flag| flag.contains("unscharf")));
    }

    #[test]
    fn overexposed_image_is_flagged() {
        let image = RgbaImage::from_pixel(40, 40, Rgba([255, 255, 255, 255]));
        let report = qc(&image, &[], true);
        assert!(report.saturated_percent > 90.0);
        assert!(report
            .flags
            .iter()
            .any(|flag| flag.contains("Überbelichtet")));
        assert_eq!(report.grade, 2);
    }

    #[test]
    fn missing_scale_is_red() {
        let image = checker(32, 4);
        let report = qc(&image, &[], false);
        assert!(report.scale_missing);
        assert_eq!(report.grade, 2);
    }
}
