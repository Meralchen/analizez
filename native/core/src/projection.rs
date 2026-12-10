//! Z-stack projection.

use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    Maximum,
    Sum,
    Mean,
}

/// XZ and YZ views through one pixel of a Z-stack.
#[derive(Clone, Debug)]
pub struct Orthogonal {
    pub xz: RgbaImage,
    pub yz: RgbaImage,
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
                        Projection::Mean => pixel[channel].saturating_add(v),
                    };
                }
            }
            let divisor = if mode == Projection::Mean {
                images.len().max(1) as u16
            } else {
                1
            };
            out.put_pixel(
                x,
                y,
                Rgba([
                    (pixel[0] / divisor) as u8,
                    (pixel[1] / divisor) as u8,
                    (pixel[2] / divisor) as u8,
                    (pixel[3] / divisor) as u8,
                ]),
            );
        }
    }
    Ok(out)
}

/// Build XZ and YZ views through `cursor_x`/`cursor_y`. The first axis is the
/// image axis, the second is the plane index.
pub fn orthogonal(
    images: &[RgbaImage],
    cursor_x: u32,
    cursor_y: u32,
) -> Result<Orthogonal, String> {
    let first = images.first().ok_or("Der Stapel ist leer.")?;
    let (w, h) = first.dimensions();
    if images.iter().any(|image| image.dimensions() != (w, h)) {
        return Err("Alle Ebenen müssen gleich groß sein.".to_string());
    }
    if w == 0 || h == 0 {
        return Err("Das Bild ist leer.".to_string());
    }
    let x = cursor_x.min(w - 1);
    let y = cursor_y.min(h - 1);
    let depth = images.len() as u32;
    let mut xz = RgbaImage::new(w, depth);
    let mut yz = RgbaImage::new(h, depth);
    for (z, image) in images.iter().enumerate() {
        for xi in 0..w {
            xz.put_pixel(xi, z as u32, *image.get_pixel(xi, y));
        }
        for yi in 0..h {
            yz.put_pixel(yi, z as u32, *image.get_pixel(x, yi));
        }
    }
    Ok(Orthogonal { xz, yz })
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
    fn mean_and_orthogonal_views_use_every_plane() {
        let a = RgbaImage::from_pixel(3, 2, Rgba([10, 20, 30, 255]));
        let b = RgbaImage::from_pixel(3, 2, Rgba([40, 60, 80, 255]));
        let mean = project(&[a.clone(), b.clone()], Projection::Mean).unwrap();
        assert_eq!(mean.get_pixel(0, 0)[0], 25);
        let views = orthogonal(&[a, b], 1, 1).unwrap();
        assert_eq!(views.xz.dimensions(), (3, 2));
        assert_eq!(views.yz.dimensions(), (2, 2));
        assert_eq!(views.xz.get_pixel(0, 0)[0], 10);
        assert_eq!(views.xz.get_pixel(0, 1)[0], 40);
    }

    #[test]
    fn volume_uses_area_and_slice() {
        let volume = volume_um3(100.0, 0.5, 2.0);
        assert!((volume - 50.0).abs() < 1e-6);
    }
}
