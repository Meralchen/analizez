use analizez_core::{analyze, Params};
use image::{Rgba, RgbaImage};
use std::time::Instant;
fn main() {
    let sizes: Vec<u32> = std::env::args()
        .skip(1)
        .filter_map(|s| s.parse().ok())
        .collect();
    for size in sizes {
        let mut img = RgbaImage::from_pixel(size, size, Rgba([240, 240, 240, 255]));
        let mut seed = 1234567u64;
        for _ in 0..(size as usize * size as usize / 20000).max(30) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let x = (seed >> 33) as u32 % size;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let y = (seed >> 33) as u32 % size;
            let r = 4 + (seed >> 20) as u32 % 9;
            for yy in y.saturating_sub(r)..=(y + r).min(size - 1) {
                for xx in x.saturating_sub(r)..=(x + r).min(size - 1) {
                    let dx = xx as i64 - x as i64;
                    let dy = yy as i64 - y as i64;
                    if dx * dx + dy * dy <= (r * r) as i64 {
                        img.put_pixel(xx, yy, Rgba([50, 50, 50, 255]));
                    }
                }
            }
        }
        let start = Instant::now();
        let result = analyze(
            &img,
            &Params {
                min_d: 2.0,
                ..Default::default()
            },
        )
        .unwrap();
        println!(
            "{}x{} blobs={} tiles={} time={:.2}s",
            size,
            size,
            result.blobs.len(),
            result.tiles,
            start.elapsed().as_secs_f64()
        );
    }
}
