//! Synthetic brightfield demo image with droplets and cloud-like groups.

use image::{Rgba, RgbaImage};
use rand::Rng;

pub fn demo_image() -> RgbaImage {
    let w = 1440u32;
    let h = 1000u32;
    let mut img = RgbaImage::new(w, h);
    let mut rng = rand::thread_rng();

    // Soft diagonal background.
    for y in 0..h {
        for x in 0..w {
            let t = (x as f32 / w as f32 * 0.55 + y as f32 / h as f32 * 0.45).clamp(0.0, 1.0);
            let r = lerp(238.0, 213.0, t);
            let g = lerp(241.0, 220.0, t);
            let b = lerp(231.0, 207.0, t);
            img.put_pixel(x, y, Rgba([r as u8, g as u8, b as u8, 255]));
        }
    }

    // A few soft out-of-focus patches.
    for _ in 0..26 {
        let x = rng.gen::<f32>() * w as f32;
        let y = rng.gen::<f32>() * h as f32;
        let radius = 30.0 + rng.gen::<f32>() * 100.0;
        let r2 = radius * radius;
        let x0 = (x - radius).max(0.0) as u32;
        let x1 = (x + radius).min(w as f32 - 1.0) as u32;
        let y0 = (y - radius).max(0.0) as u32;
        let y1 = (y + radius).min(h as f32 - 1.0) as u32;
        for py in y0..=y1 {
            for px in x0..=x1 {
                let dx = px as f32 - x;
                let dy = py as f32 - y;
                let d2 = dx * dx + dy * dy;
                if d2 > r2 {
                    continue;
                }
                let alpha = 0.10 * (1.0 - d2 / r2);
                blend(&mut img, px, py, [120.0, 140.0, 120.0], alpha);
            }
        }
    }

    let centers = [
        (w as f32 * 0.30, h as f32 * 0.34),
        (w as f32 * 0.63, h as f32 * 0.62),
        (w as f32 * 0.78, h as f32 * 0.24),
        (w as f32 * 0.20, h as f32 * 0.75),
    ];

    let mut droplets: Vec<(f32, f32, f32)> = Vec::new();
    for _ in 0..170 {
        let (x, y) = if rng.gen::<f32>() < 0.76 {
            let center = centers[rng.gen_range(0..centers.len())];
            let mut x = center.0 + gauss(&mut rng) * 62.0;
            let mut y = center.1 + gauss(&mut rng) * 62.0;
            if x < 20.0 || x > w as f32 - 20.0 || y < 20.0 || y > h as f32 - 20.0 {
                x = 40.0 + rng.gen::<f32>() * (w as f32 - 80.0);
                y = 40.0 + rng.gen::<f32>() * (h as f32 - 80.0);
            }
            (x, y)
        } else {
            (
                30.0 + rng.gen::<f32>() * (w as f32 - 60.0),
                30.0 + rng.gen::<f32>() * (h as f32 - 60.0),
            )
        };
        let radius = 5.0 + rng.gen::<f32>().powf(1.7) * 22.0;
        droplets.push((x, y, radius));
    }

    // Touching pairs make the splitting option visible.
    for _ in 0..8 {
        let base = droplets[rng.gen_range(0..droplets.len())];
        droplets.push((
            base.0 + base.2 * 1.5,
            base.1 + (rng.gen::<f32>() - 0.5) * base.2,
            base.2 * (0.8 + rng.gen::<f32>() * 0.3),
        ));
    }

    for (cx, cy, radius) in droplets {
        let radius = radius.max(1.0);
        let x0 = (cx - radius).max(0.0) as u32;
        let x1 = (cx + radius).min(w as f32 - 1.0) as u32;
        let y0 = (cy - radius).max(0.0) as u32;
        let y1 = (cy + radius).min(h as f32 - 1.0) as u32;
        for py in y0..=y1 {
            for px in x0..=x1 {
                let dx = px as f32 - cx;
                let dy = py as f32 - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > radius {
                    continue;
                }
                let t = dist / radius;
                let color = if t > 0.93 {
                    [79.0, 95.0, 82.0]
                } else {
                    [
                        lerp(185.0, 111.0, t),
                        lerp(195.0, 127.0, t),
                        lerp(185.0, 113.0, t),
                    ]
                };
                blend(&mut img, px, py, color, 0.94);
            }
        }
    }

    // Vignette and sensor noise.
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;
    let max_dist = (cx * cx + cy * cy).sqrt();
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt() / max_dist;
            let vignette = 1.0 - 0.28 * dist * dist;
            let noise = (rng.gen::<f32>() - 0.5) * 9.0;
            let p = img.get_pixel_mut(x, y);
            p[0] = ((p[0] as f32 * vignette) + noise).clamp(0.0, 255.0) as u8;
            p[1] = ((p[1] as f32 * vignette) + noise).clamp(0.0, 255.0) as u8;
            p[2] = ((p[2] as f32 * vignette) + noise).clamp(0.0, 255.0) as u8;
        }
    }

    img
}

fn gauss(rng: &mut impl Rng) -> f32 {
    let mut u = 0.0;
    let mut v = 0.0;
    while u == 0.0 {
        u = rng.gen::<f32>();
    }
    while v == 0.0 {
        v = rng.gen::<f32>();
    }
    (-2.0 * u.ln()).sqrt() * (2.0 * std::f32::consts::PI * v).cos()
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn blend(img: &mut RgbaImage, x: u32, y: u32, color: [f32; 3], alpha: f32) {
    let p = img.get_pixel_mut(x, y);
    p[0] = (p[0] as f32 * (1.0 - alpha) + color[0] * alpha).clamp(0.0, 255.0) as u8;
    p[1] = (p[1] as f32 * (1.0 - alpha) + color[1] * alpha).clamp(0.0, 255.0) as u8;
    p[2] = (p[2] as f32 * (1.0 - alpha) + color[2] * alpha).clamp(0.0, 255.0) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_has_expected_size_and_variation() {
        let img = demo_image();
        assert_eq!(img.width(), 1440);
        assert_eq!(img.height(), 1000);
        let raw = img.as_raw();
        let min = raw.iter().copied().min().unwrap_or(0);
        let max = raw.iter().copied().max().unwrap_or(0);
        assert!(max.saturating_sub(min) > 20);
    }
}
