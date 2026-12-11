//! Publication-ready figure export: SVG and a one-page vector PDF.
//!
//! Both formats draw the measured objects as circles, a scale bar and a title.
//! The SVG embeds the image as PNG; the PDF embeds it as JPEG. Only the `image`
//! crate and the standard library are used.

use crate::Blob;
#[cfg(test)]
use image::Rgba;
use image::{codecs::jpeg::JpegEncoder, DynamicImage, ImageFormat, RgbaImage};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Write};
use std::path::Path;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FigureOptions {
    pub title: String,
    pub scale_um_per_px: Option<f32>,
    pub object_color: [u8; 3],
    pub label_objects: bool,
}

impl Default for FigureOptions {
    fn default() -> Self {
        Self {
            title: "analizez".to_string(),
            scale_um_per_px: None,
            object_color: [255, 178, 72],
            label_objects: false,
        }
    }
}

/// Largest 1-2-5 × 10^n length in µm that is at most 20 % of the image width.
/// Returns `None` when the scale or the width is unusable.
pub fn scale_bar_um(um_per_px: f32, width_px: u32) -> Option<f32> {
    if !um_per_px.is_finite() || um_per_px <= 0.0 || width_px == 0 {
        return None;
    }
    let max_um = width_px as f64 * um_per_px as f64 * 0.2;
    if !max_um.is_finite() || max_um <= 0.0 {
        return None;
    }
    let exponent = max_um.log10().floor();
    let base = 10f64.powf(exponent);
    for factor in [5.0, 2.0, 1.0] {
        let candidate = factor * base;
        if candidate <= max_um * (1.0 + 1e-9) {
            return Some(candidate as f32);
        }
    }
    Some(base as f32)
}

fn bar_label(bar: f32, unit: &str) -> String {
    if bar >= 10.0 || (bar - bar.round()).abs() < 1e-6 {
        format!("{:.0} {unit}", bar)
    } else if bar >= 1.0 {
        format!("{:.1} {unit}", bar)
    } else {
        format!("{:.2} {unit}", bar)
    }
}

fn bar_values(width: u32, opts: &FigureOptions) -> (f32, &'static str) {
    match opts.scale_um_per_px {
        Some(um) if um.is_finite() && um > 0.0 => (
            scale_bar_um(um, width).unwrap_or(um * width as f32 * 0.2),
            "µm",
        ),
        _ => (scale_bar_um(1.0, width).unwrap_or(width as f32 * 0.2), "px"),
    }
}

fn circle_polygon(cx: f64, cy: f64, radius: f64, segments: usize) -> Vec<(f64, f64)> {
    let segments = segments.max(12);
    (0..segments)
        .map(|index| {
            let angle = index as f64 / segments as f64 * std::f64::consts::TAU;
            (cx + radius * angle.cos(), cy + radius * angle.sin())
        })
        .collect()
}

fn base64(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        out.push(ALPHABET[b0 >> 2] as char);
        out.push(ALPHABET[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[((b1 & 0x0f) << 2) | (b2 >> 6)] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[b2 & 0x3f] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn png_bytes(image: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .map_err(|error| format!("PNG für Abbildung fehlgeschlagen: {error}"))?;
    Ok(png)
}

/// Write an SVG figure with embedded image, object circles and a scale bar.
pub fn svg(
    path: &Path,
    image: &RgbaImage,
    blobs: &[Blob],
    opts: &FigureOptions,
) -> Result<(), String> {
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return Err("Die Abbildung ist leer.".to_string());
    }
    let png = png_bytes(image)?;
    let encoded = base64(&png);
    let margin = 40u32;
    let top = 60u32;
    let bottom = 90u32;
    let total_w = w + margin * 2;
    let total_h = h + top + bottom;
    let (bar, unit) = bar_values(w, opts);
    let bar_px = match opts.scale_um_per_px {
        Some(um) if um.is_finite() && um > 0.0 => bar / um,
        _ => bar,
    }
    .clamp(1.0, w as f32 * 0.2);
    let bar_x = margin as f32 + w as f32 - bar_px - 20.0;
    let bar_y = top as f32 + h as f32 - 24.0;
    let color = format!(
        "#{:02x}{:02x}{:02x}",
        opts.object_color[0], opts.object_color[1], opts.object_color[2]
    );

    let mut out = String::new();
    out.push_str(&format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{total_w}\" height=\"{total_h}\" viewBox=\"0 0 {total_w} {total_h}\">\n"
    ));
    out.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n");
    out.push_str(&format!(
        "<text x=\"{margin}\" y=\"38\" font-family=\"Helvetica, Arial, sans-serif\" font-size=\"20\" font-weight=\"bold\" fill=\"#1b1b1b\">{}</text>\n",
        xml_escape(&opts.title)
    ));
    out.push_str(&format!(
        "<image x=\"{margin}\" y=\"{top}\" width=\"{w}\" height=\"{h}\" xlink:href=\"data:image/png;base64,{encoded}\"/>\n"
    ));
    for blob in blobs {
        let radius = (blob.d_eq * 0.5).max(1.0);
        out.push_str(&format!(
            "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1.5\"/>\n",
            margin as f32 + blob.cx,
            top as f32 + blob.cy,
            radius
        ));
        if opts.label_objects {
            out.push_str(&format!(
                "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"Helvetica, Arial, sans-serif\" font-size=\"9\" fill=\"{color}\">{}</text>\n",
                margin as f32 + blob.cx + radius + 1.0,
                top as f32 + blob.cy - 2.0,
                blob.id
            ));
        }
    }
    out.push_str(&format!(
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"34\" fill=\"#ffffff\" fill-opacity=\"0.88\"/>\n",
        bar_x - 10.0,
        bar_y - 8.0,
        bar_px + 20.0
    ));
    out.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" font-family=\"Helvetica, Arial, sans-serif\" font-size=\"12\" fill=\"#111111\">{}</text>\n",
        bar_x,
        bar_y - 3.0,
        bar_label(bar, unit)
    ));
    out.push_str(&format!(
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#111111\" stroke-width=\"5\"/>\n",
        bar_x,
        bar_y + 8.0,
        bar_x + bar_px,
        bar_y + 8.0
    ));
    out.push_str(&format!(
        "<text x=\"{margin}\" y=\"{}\" font-family=\"Helvetica, Arial, sans-serif\" font-size=\"11\" fill=\"#555555\">{} objects</text>\n",
        total_h - 24,
        blobs.len()
    ));
    out.push_str("</svg>\n");
    std::fs::write(path, out).map_err(|error| format!("SVG speichern fehlgeschlagen: {error}"))
}

fn pdf_text(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for character in text.chars() {
        match character {
            '(' => out.extend_from_slice(b"\\("),
            ')' => out.extend_from_slice(b"\\)"),
            '\\' => out.extend_from_slice(b"\\\\"),
            '\n' | '\r' => out.push(b' '),
            'µ' => out.push(0xb5),
            '–' => out.push(0x96),
            '−' => out.push(0x2d),
            other if (other as u32) <= 0xff => out.push(other as u8),
            _ => out.push(b'?'),
        }
    }
    out
}

fn push_text(content: &mut Vec<u8>, x: f64, y: f64, size: f64, text: &str) {
    content.extend_from_slice(format!("BT /F1 {size} Tf 1 0 0 1 {x:.2} {y:.2} Tm (").as_bytes());
    content.extend_from_slice(&pdf_text(text));
    content.extend_from_slice(b") Tj ET\n");
}

fn push_circle(content: &mut Vec<u8>, points: &[(f64, f64)]) {
    if points.len() < 3 {
        return;
    }
    content.extend_from_slice(format!("{:.3} {:.3} m\n", points[0].0, points[0].1).as_bytes());
    for point in &points[1..] {
        content.extend_from_slice(format!("{:.3} {:.3} l\n", point.0, point.1).as_bytes());
    }
    content.extend_from_slice(b"h S\n");
}

/// Write a one-page PDF figure with the image, object circles, title and scale bar.
pub fn pdf(
    path: &Path,
    image: &RgbaImage,
    blobs: &[Blob],
    opts: &FigureOptions,
) -> Result<(), String> {
    let (img_w, img_h) = image.dimensions();
    if img_w == 0 || img_h == 0 {
        return Err("Die Abbildung ist leer.".to_string());
    }
    let rgb = DynamicImage::ImageRgba8(image.clone()).to_rgb8();
    let (rgb_w, rgb_h) = rgb.dimensions();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 90)
        .encode_image(&DynamicImage::ImageRgb8(rgb))
        .map_err(|error| format!("JPEG für Abbildung fehlgeschlagen: {error}"))?;

    let page_w = 842.0f64;
    let margin = 40.0f64;
    let max_w = page_w - margin * 2.0;
    let max_h = 470.0f64;
    let scale = (max_w / rgb_w as f64).min(max_h / rgb_h as f64);
    let draw_w = rgb_w as f64 * scale;
    let draw_h = rgb_h as f64 * scale;
    let img_x = (page_w - draw_w) / 2.0;
    let img_y = 55.0 + (max_h - draw_h) / 2.0;

    let mut content = Vec::new();
    content.extend_from_slice(b"q\n");
    content.extend_from_slice(
        format!("{draw_w:.2} 0 0 {draw_h:.2} {img_x:.2} {img_y:.2} cm\n/Im0 Do\nQ\n").as_bytes(),
    );
    push_text(&mut content, margin, 560.0, 18.0, &opts.title);

    let [r, g, b] = opts.object_color;
    content.extend_from_slice(
        format!(
            "{:.3} {:.3} {:.3} RG 1.2 w\n",
            r as f64 / 255.0,
            g as f64 / 255.0,
            b as f64 / 255.0
        )
        .as_bytes(),
    );
    for blob in blobs {
        let sx = draw_w / img_w as f64;
        let sy = draw_h / img_h as f64;
        let cx = img_x + blob.cx as f64 * sx;
        let cy = img_y + draw_h - blob.cy as f64 * sy;
        let radius = (blob.d_eq as f64 * 0.5 * (sx + sy) * 0.5).max(1.0);
        push_circle(&mut content, &circle_polygon(cx, cy, radius, 28));
        if opts.label_objects {
            push_text(
                &mut content,
                cx + radius + 1.5,
                cy - 2.0,
                6.0,
                &blob.id.to_string(),
            );
        }
    }

    let (bar, unit) = bar_values(img_w, opts);
    let bar_px = match opts.scale_um_per_px {
        Some(um) if um.is_finite() && um > 0.0 => bar / um,
        _ => bar,
    };
    let bar_px = (bar_px as f64).clamp(1.0, draw_w * 0.2);
    let bar_x = img_x + draw_w - bar_px - 20.0;
    let bar_y = img_y + 22.0;
    content.extend_from_slice(b"1 1 1 rg\n");
    content.extend_from_slice(
        format!(
            "{:.2} {:.2} {:.2} 34 re f\n",
            bar_x - 10.0,
            bar_y - 8.0,
            bar_px + 20.0
        )
        .as_bytes(),
    );
    content.extend_from_slice(b"0 0 0 RG 4 w\n");
    content.extend_from_slice(
        format!(
            "{bar_x:.2} {:.2} m {:.2} {:.2} l S\n",
            bar_y + 8.0,
            bar_x + bar_px,
            bar_y + 8.0
        )
        .as_bytes(),
    );
    push_text(
        &mut content,
        bar_x,
        bar_y + 14.0,
        10.0,
        &bar_label(bar, unit),
    );
    push_text(
        &mut content,
        margin,
        24.0,
        9.0,
        &format!("{} objects · analizez", blobs.len()),
    );

    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objects.push(b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec());
    objects.push(
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 842 595] /Resources << /Font << /F1 4 0 R >> /XObject << /Im0 6 0 R >> >> /Contents 5 0 R >>"
            .to_vec(),
    );
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(&content);
    stream.extend_from_slice(b"endstream");
    objects.push(stream);
    let mut image_obj = format!(
        "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
        rgb_w,
        rgb_h,
        jpeg.len()
    )
    .into_bytes();
    image_obj.extend_from_slice(&jpeg);
    image_obj.extend_from_slice(b"\nendstream");
    objects.push(image_obj);

    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        writeln!(out, "{} 0 obj", index + 1).map_err(|error| error.to_string())?;
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    writeln!(out, "xref\n0 {}\n0000000000 65535 f ", objects.len() + 1)
        .map_err(|error| error.to_string())?;
    for offset in offsets {
        writeln!(out, "{offset:010} 00000 n ").map_err(|error| error.to_string())?;
    }
    writeln!(
        out,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        objects.len() + 1
    )
    .map_err(|error| error.to_string())?;
    std::fs::write(path, out).map_err(|error| format!("PDF speichern fehlgeschlagen: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(d: f32, x: f32, y: f32) -> Blob {
        Blob {
            id: 1,
            cx: x,
            cy: y,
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
            integrated_intensity: 1000.0,
            border: false,
            estimated: false,
            neighbor_contact: false,
            group: 0,
        }
    }

    fn path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("analizez-figure-{}-{name}", std::process::id()))
    }

    #[test]
    fn scale_bar_uses_one_two_five_and_stays_below_twenty_percent() {
        assert!((scale_bar_um(0.5, 1000).unwrap() - 100.0).abs() < 1e-4);
        assert!((scale_bar_um(0.2, 1000).unwrap() - 20.0).abs() < 1e-4);
        assert!((scale_bar_um(1.0, 75).unwrap() - 10.0).abs() < 1e-4);
        assert!(scale_bar_um(0.0, 100).is_none());
        assert!(scale_bar_um(1.0, 0).is_none());
        for width in [100u32, 640, 1000, 2048] {
            let bar = scale_bar_um(0.37, width).unwrap();
            assert!(bar <= width as f32 * 0.37 * 0.2 + 1e-4);
            let exponent = bar.log10().floor();
            let mantissa = bar / 10f32.powf(exponent);
            assert!(
                (mantissa - 1.0).abs() < 1e-3
                    || (mantissa - 2.0).abs() < 1e-3
                    || (mantissa - 5.0).abs() < 1e-3,
                "bar {bar} is not 1-2-5"
            );
        }
    }

    #[test]
    fn svg_contains_image_title_scale_and_circle() {
        let image = RgbaImage::from_pixel(200, 100, Rgba([30, 40, 50, 255]));
        let options = FigureOptions {
            title: "Testfigur & Fett".to_string(),
            scale_um_per_px: Some(0.5),
            object_color: [255, 120, 30],
            label_objects: true,
        };
        let file = path("test.svg");
        svg(&file, &image, &[blob(20.0, 100.0, 50.0)], &options).expect("svg");
        let text = std::fs::read_to_string(&file).expect("read svg");
        assert!(text.contains("<svg"));
        assert!(text.contains("Testfigur &amp; Fett"));
        assert!(text.contains("data:image/png;base64,"));
        assert!(text.contains("20 µm"), "scale label missing: {text}");
        assert!(text.contains("<circle"));
        assert!(text.len() > 500);
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn svg_without_scale_uses_pixels() {
        let image = RgbaImage::from_pixel(80, 60, Rgba([200, 200, 200, 255]));
        let options = FigureOptions {
            title: "Ohne Maßstab".to_string(),
            scale_um_per_px: None,
            ..FigureOptions::default()
        };
        let file = path("pixels.svg");
        svg(&file, &image, &[], &options).expect("svg");
        let text = std::fs::read_to_string(&file).expect("read");
        assert!(text.contains("px</text>"));
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn pdf_is_a_valid_one_page_document() {
        let image = RgbaImage::from_pixel(160, 120, Rgba([220, 210, 200, 255]));
        let options = FigureOptions {
            title: "PDF Test".to_string(),
            scale_um_per_px: Some(0.25),
            ..FigureOptions::default()
        };
        let file = path("test.pdf");
        pdf(&file, &image, &[blob(10.0, 80.0, 60.0)], &options).expect("pdf");
        let bytes = std::fs::read(&file).expect("read pdf");
        assert!(bytes.starts_with(b"%PDF"));
        assert!(String::from_utf8_lossy(&bytes)
            .trim_end()
            .ends_with("%%EOF"));
        assert!(bytes.len() > 1000);
        assert!(String::from_utf8_lossy(&bytes).contains("/Subtype /Image"));
        assert!(String::from_utf8_lossy(&bytes).contains("/Count 1"));
        let _ = std::fs::remove_file(file);
    }
}
