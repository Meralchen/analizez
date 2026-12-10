//! Image loading: 8/16-bit TIFF with page selection, PNG/JPEG, raw intensity.

use image::RgbaImage;
use std::io::BufReader;
use std::path::Path;

pub struct Loaded {
    pub image: RgbaImage,
    pub intensity: Option<Vec<f32>>,
    pub pages: usize,
}

pub fn load(path: &Path, page: usize) -> Result<Loaded, String> {
    let is_tiff = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| matches!(value.to_ascii_lowercase().as_str(), "tif" | "tiff"))
        .unwrap_or(false);
    if is_tiff {
        if let Ok(loaded) = load_tiff(path, page) {
            return Ok(loaded);
        }
    }

    let dynamic = image::open(path).map_err(|error| format!("Bild nicht lesbar: {error}"))?;
    let intensity = match &dynamic {
        image::DynamicImage::ImageLuma16(buffer) => {
            Some(buffer.pixels().map(|pixel| pixel.0[0] as f32).collect())
        }
        image::DynamicImage::ImageLuma8(buffer) => {
            Some(buffer.pixels().map(|pixel| pixel.0[0] as f32).collect())
        }
        _ => None,
    };
    Ok(Loaded {
        image: dynamic.to_rgba8(),
        intensity,
        pages: 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_16bit_tiff_intensity() {
        let buffer = image::ImageBuffer::from_fn(32, 24, |x, y| {
            image::Luma([if x == 10 && y == 10 { 12000u16 } else { 200u16 }])
        });
        let path = std::env::temp_dir().join(format!("analizez-16bit-{}.tif", std::process::id()));
        image::DynamicImage::ImageLuma16(buffer)
            .save(&path)
            .expect("save tiff");
        let loaded = load(&path, 0).expect("load tiff");
        assert_eq!(loaded.image.dimensions(), (32, 24));
        assert_eq!(loaded.pages, 1);
        let intensity = loaded.intensity.expect("intensity");
        assert_eq!(intensity.len(), 32 * 24);
        assert!((intensity[10 * 32 + 10] - 12000.0).abs() < 1.0);
        let _ = std::fs::remove_file(path);
    }
}

fn load_tiff(path: &Path, page: usize) -> Result<Loaded, String> {
    use tiff::decoder::{Decoder, DecodingResult};
    use tiff::ColorType;

    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let mut decoder = Decoder::new(BufReader::new(file)).map_err(|error| error.to_string())?;
    let mut pages = 1usize;
    while decoder.more_images() {
        decoder.next_image().map_err(|error| error.to_string())?;
        pages += 1;
    }
    let page = page.min(pages.saturating_sub(1));
    decoder
        .seek_to_image(page)
        .map_err(|error| error.to_string())?;
    let (width, height) = decoder.dimensions().map_err(|error| error.to_string())?;
    let color = decoder.colortype().map_err(|error| error.to_string())?;
    if width == 0 || height == 0 {
        return Err("Leeres TIFF.".to_string());
    }
    let samples = match color {
        ColorType::Gray(_) => 1usize,
        ColorType::GrayA(_) => 2usize,
        ColorType::RGB(_) => 3usize,
        ColorType::RGBA(_) => 4usize,
        ColorType::Multiband { num_samples, .. } => num_samples as usize,
        _ => return Err("Dieses TIFF-Farbformat wird nicht unterstützt.".to_string()),
    };
    let data = decoder.read_image().map_err(|error| error.to_string())?;
    let mut image = RgbaImage::new(width, height);
    let mut intensity = Vec::new();
    let count = (width * height) as usize;

    match data {
        DecodingResult::U8(buffer) => {
            for index in 0..count {
                let base = index * samples;
                if base + samples > buffer.len() {
                    break;
                }
                let red = buffer[base] as f32;
                let green = if samples >= 2 {
                    buffer[base + 1] as f32
                } else {
                    red
                };
                let blue = if samples >= 3 {
                    buffer[base + 2] as f32
                } else {
                    red
                };
                let luma = (0.299f32 * red + 0.587f32 * green + 0.114f32 * blue)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                image.put_pixel(
                    (index as u32) % width,
                    (index as u32) / width,
                    image::Rgba([red as u8, green as u8, blue as u8, 255]),
                );
                intensity.push(luma as f32);
            }
        }
        DecodingResult::U16(buffer) => {
            for index in 0..count {
                let base = index * samples;
                if base + samples > buffer.len() {
                    break;
                }
                let red = buffer[base] as f32;
                let green = if samples >= 2 {
                    buffer[base + 1] as f32
                } else {
                    red
                };
                let blue = if samples >= 3 {
                    buffer[base + 2] as f32
                } else {
                    red
                };
                let luma = (0.299f32 * red + 0.587f32 * green + 0.114f32 * blue)
                    .round()
                    .clamp(0.0, 65535.0) as u16;
                image.put_pixel(
                    (index as u32) % width,
                    (index as u32) / width,
                    image::Rgba([
                        (red / 256.0) as u8,
                        (green / 256.0) as u8,
                        (blue / 256.0) as u8,
                        255,
                    ]),
                );
                intensity.push(luma as f32);
            }
        }
        _ => return Err("Dieses TIFF-Datenformat wird nicht unterstützt.".to_string()),
    }

    let intensity = if samples == 1 || samples == 2 {
        Some(intensity)
    } else {
        Some(intensity)
    };
    Ok(Loaded {
        image,
        intensity,
        pages,
    })
}
