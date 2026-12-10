//! Channel alignment by normalised cross-correlation of a small shift search.

use image::{Rgba, RgbaImage};

/// Return `(dx, dy, score)` so that `b(x + dx, y + dy)` matches `a(x, y)`.
pub fn best_shift(
    a: &[f32],
    b: &[f32],
    width: u32,
    height: u32,
    max_shift: i32,
) -> (i32, i32, f32) {
    let w = width as i32;
    let h = height as i32;
    if w < 2 || h < 2 || a.len() != b.len() || a.len() != (w * h) as usize {
        return (0, 0, 0.0);
    }
    let max_shift = max_shift.max(0).min(w.min(h) / 4);
    let mut best = (0, 0, f32::NEG_INFINITY);
    for dy in -max_shift..=max_shift {
        for dx in -max_shift..=max_shift {
            let mut sum_a = 0f64;
            let mut sum_b = 0f64;
            let mut sum_aa = 0f64;
            let mut sum_bb = 0f64;
            let mut sum_ab = 0f64;
            let mut count = 0usize;
            for y in 0..h {
                let yy = y + dy;
                if yy < 0 || yy >= h {
                    continue;
                }
                for x in 0..w {
                    let xx = x + dx;
                    if xx < 0 || xx >= w {
                        continue;
                    }
                    let va = a[(y * w + x) as usize] as f64;
                    let vb = b[(yy * w + xx) as usize] as f64;
                    sum_a += va;
                    sum_b += vb;
                    sum_aa += va * va;
                    sum_bb += vb * vb;
                    sum_ab += va * vb;
                    count += 1;
                }
            }
            if count < 16 {
                continue;
            }
            let n = count as f64;
            let cov = sum_ab - sum_a * sum_b / n;
            let var_a = sum_aa - sum_a * sum_a / n;
            let var_b = sum_bb - sum_b * sum_b / n;
            let score = if var_a > 1e-9 && var_b > 1e-9 {
                (cov / (var_a * var_b).sqrt()) as f32
            } else {
                0.0
            };
            if score > best.2 {
                best = (dx, dy, score);
            }
        }
    }
    if best.2.is_finite() {
        best
    } else {
        (0, 0, 0.0)
    }
}

/// Move a channel by `(dx, dy)`; pixels outside the image become black.
pub fn shift(image: &RgbaImage, dx: i32, dy: i32) -> RgbaImage {
    let (w, h) = image.dimensions();
    RgbaImage::from_fn(w, h, |x, y| {
        let sx = x as i32 + dx;
        let sy = y as i32 + dy;
        if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
            Rgba([0, 0, 0, 255])
        } else {
            *image.get_pixel(sx as u32, sy as u32)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern(w: u32, h: u32) -> Vec<f32> {
        (0..w * h)
            .map(|i| {
                let x = i % w;
                let y = i / w;
                ((x * x * 3 + y * y * 5 + x * y * 7) % 97) as f32
            })
            .collect()
    }

    #[test]
    fn finds_a_known_shift() {
        let w = 40;
        let h = 40;
        let a = pattern(w, h);
        // b(x, y) = a(x - 3, y + 2), so b must move by (+3, -2).
        let mut b = vec![0f32; (w * h) as usize];
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let sx = x - 3;
                let sy = y + 2;
                if sx >= 0 && sy >= 0 && sx < w as i32 && sy < h as i32 {
                    b[(y * w as i32 + x) as usize] = a[(sy * w as i32 + sx) as usize];
                }
            }
        }
        let (dx, dy, score) = best_shift(&a, &b, w, h, 6);
        assert_eq!((dx, dy), (3, -2));
        assert!(score > 0.99, "score={score}");
    }

    #[test]
    fn shift_moves_pixels() {
        let image = RgbaImage::from_pixel(4, 4, Rgba([10, 20, 30, 255]));
        let moved = shift(&image, 1, 0);
        // shift() reads from x + dx, so the left column comes from x = 1.
        assert_eq!(moved.get_pixel(0, 0)[0], 10);
        assert_eq!(moved.get_pixel(3, 0)[0], 0);
    }
}
