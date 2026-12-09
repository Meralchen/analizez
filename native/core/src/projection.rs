//! Z-stack projection.

use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    Maximum,
    Sum,
}

pub fn project(images: &[RgbaImage], mode: Projection) -> Result<RgbaImage, String> {
    let first = images.first().ok_or("Der Stapel ist leer.")?;
    let (w, h) = first.dimensions();
    if images.iter().any(|image| image.dimensions() != (w, h)) {
        return Err("Alle Ebenen müssen gleich groß sein.".to_string());
    }
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let mut pixel = [0u16; 4];
            for image in images {
                let value = image.get_pixel(x, y);
                for channel in 0..4 {
                    let v = value[channel] as u16;
                    pixel[channel] = match mode {
                        Projection::Maximum => pixel[channel].max(v),
                        Projection::Sum => (pixel[channel] + v).min(255),
                    };
                }
            }
            out.put_pixel(
                x,
                y,
                Rgba([
                    pixel[0] as u8,
                    pixel[1] as u8,
                    pixel[2] as u8,
                    pixel[3] as u8,
                ]),
            );
        }
    }
    Ok(out)
}

/// Volume estimate: projected area times slice thickness.
pub fn volume_um3(area_px: f32, um_per_px: f32, slice_um: f32) -> f32 {
    area_px * um_per_px * um_per_px * slice_um
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maximum_and_sum_work() {
        let a = RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255]));
        let b = RgbaImage::from_pixel(2, 2, Rgba([40, 5, 60, 255]));
        let max = project(&[a.clone(), b.clone()], Projection::Maximum).unwrap();
        assert_eq!(max.get_pixel(0, 0)[0], 40);
        assert_eq!(max.get_pixel(0, 0)[1], 20);
        let sum = project(&[a, b], Projection::Sum).unwrap();
        assert_eq!(sum.get_pixel(0, 0)[0], 50);
        assert_eq!(sum.get_pixel(0, 0)[2], 90);
    }

    #[test]
    fn volume_uses_area_and_slice() {
        let volume = volume_um3(100.0, 0.5, 2.0);
        assert!((volume - 50.0).abs() < 1e-6);
    }
}
