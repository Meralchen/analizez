//! Nearest-neighbour, clustering and density description of the droplets.

use crate::analysis::Blob;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Density {
    pub gw: usize,
    pub gh: usize,
    pub data: Vec<f32>,
}

#[derive(Clone, Debug)]
pub struct CloudStats {
    pub count: usize,
    pub mean_nn: f32,
    pub clark_evans: f32,
    pub cluster_count: usize,
    pub largest_share: f32,
    pub clustered_share: f32,
    pub largest_cluster_size: usize,
    pub labels: Vec<i32>,
    pub group_of: Vec<usize>,
    pub density: Option<Density>,
    pub eps: f32,
}

pub fn cloud_stats(blobs: &[Blob], width: u32, height: u32) -> CloudStats {
    let count = blobs.len();
    if count == 0 {
        return CloudStats {
            count,
            mean_nn: 0.0,
            clark_evans: 0.0,
            cluster_count: 0,
            largest_share: 0.0,
            clustered_share: 0.0,
            largest_cluster_size: 0,
            labels: Vec::new(),
            group_of: Vec::new(),
            density: None,
            eps: 0.0,
        };
    }

    // Keep the neighbour search fast on very dense images.
    let limit = 2500usize;
    let step = if count > limit {
        (count as f64 / limit as f64).ceil() as usize
    } else {
        1
    };
    let sample: Vec<&Blob> = blobs.iter().step_by(step).collect();
    let m = sample.len();

    let mut nn_sum = 0f64;
    for i in 0..m {
        let a = sample[i];
        let mut best = f64::INFINITY;
        for j in 0..m {
            if i == j {
                continue;
            }
            let dx = a.cx as f64 - sample[j].cx as f64;
            let dy = a.cy as f64 - sample[j].cy as f64;
            let d2 = dx * dx + dy * dy;
            if d2 < best {
                best = d2;
            }
        }
        if best.is_finite() {
            nn_sum += best.sqrt();
        }
    }

    let mean_nn = if m > 1 {
        (nn_sum / m as f64) as f32
    } else {
        0.0
    };
    let area = width.max(1) as f64 * height.max(1) as f64;
    let density = m as f64 / area;
    let expected = if density > 0.0 {
        0.5 / density.sqrt()
    } else {
        0.0
    };
    let clark_evans = if expected > 0.0 {
        (mean_nn as f64 / expected) as f32
    } else {
        0.0
    };

    let eps = (mean_nn * 1.5).max(4.0);
    let min_pts = 2usize.max(3usize.min(m / 2));
    let labels = dbscan(&sample, eps, min_pts);

    let mut sizes: HashMap<i32, usize> = HashMap::new();
    let mut clustered = 0usize;
    for label in &labels {
        if *label <= 0 {
            continue;
        }
        *sizes.entry(*label).or_insert(0) += 1;
        clustered += 1;
    }

    let largest_cluster_size = sizes.values().copied().max().unwrap_or(0);
    let mut group_of = vec![0usize; count];
    if m > 0 {
        for (i, group) in group_of.iter_mut().enumerate() {
            let sample_index =
                (((i as f64) / step as f64).round() as usize).min(m.saturating_sub(1));
            let label = labels.get(sample_index).copied().unwrap_or(0);
            *group = if label > 0 { label as usize } else { 0 };
        }
    }

    CloudStats {
        count,
        mean_nn,
        clark_evans,
        cluster_count: sizes.len(),
        largest_share: if clustered > 0 {
            largest_cluster_size as f32 / clustered as f32
        } else {
            0.0
        },
        clustered_share: if m > 0 {
            clustered as f32 / m as f32
        } else {
            0.0
        },
        largest_cluster_size,
        labels,
        group_of,
        density: Some(density_map(blobs, width, height)),
        eps,
    }
}

fn dbscan(points: &[&Blob], eps: f32, min_pts: usize) -> Vec<i32> {
    let n = points.len();
    let mut labels = vec![-1i32; n];
    let eps2 = eps * eps;

    let query = |index: usize| -> Vec<usize> {
        let mut result = Vec::new();
        let a = points[index];
        for (j, point) in points.iter().enumerate() {
            if j == index {
                continue;
            }
            let dx = a.cx - point.cx;
            let dy = a.cy - point.cy;
            if dx * dx + dy * dy <= eps2 {
                result.push(j);
            }
        }
        result
    };

    let mut cluster = 0i32;
    for i in 0..n {
        if labels[i] != -1 {
            continue;
        }
        let neighbours = query(i);
        if neighbours.len() + 1 < min_pts {
            labels[i] = 0;
            continue;
        }
        cluster += 1;
        labels[i] = cluster;
        let mut queue = neighbours;
        let mut qi = 0usize;
        while qi < queue.len() {
            let j = queue[qi];
            qi += 1;
            if labels[j] == -1 {
                labels[j] = cluster;
                let next = query(j);
                if next.len() + 1 >= min_pts {
                    for k in next {
                        if labels[k] == -1 {
                            queue.push(k);
                        }
                    }
                }
            } else if labels[j] == 0 {
                labels[j] = cluster;
            }
        }
    }

    labels
}

fn density_map(blobs: &[Blob], width: u32, height: u32) -> Density {
    let gw = 176usize;
    let gh = ((gw as f64 * height.max(1) as f64 / width.max(1) as f64).round() as usize).max(32);
    let mut grid = vec![0f32; gw * gh];

    for blob in blobs {
        let cx = ((blob.cx as f64 / width.max(1) as f64) * gw as f64 - 0.5).round() as i32;
        let cy = ((blob.cy as f64 / height.max(1) as f64) * gh as f64 - 0.5).round() as i32;
        for dy in -4i32..=4 {
            let y = cy + dy;
            if y < 0 || y >= gh as i32 {
                continue;
            }
            for dx in -4i32..=4 {
                let x = cx + dx;
                if x < 0 || x >= gw as i32 {
                    continue;
                }
                let weight = (-((dx * dx + dy * dy) as f32) / 10.0).exp();
                grid[y as usize * gw + x as usize] += weight;
            }
        }
    }

    let mut values: Vec<f32> = grid.iter().copied().filter(|value| *value > 0.0).collect();
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let reference = if values.is_empty() {
        1.0
    } else {
        values[((values.len() as f64 * 0.97).floor() as usize).min(values.len() - 1)]
    };
    let max = reference.max(1e-6);
    for value in &mut grid {
        *value = (*value / max).min(1.0);
    }

    Density { gw, gh, data: grid }
}

pub fn uniformity(blobs: &[Blob], width: u32, height: u32) -> f32 {
    if blobs.is_empty() || width == 0 || height == 0 {
        return 0.0;
    }
    let cells = 8usize;
    let tile_area = (width as f64 / cells as f64) * (height as f64 / cells as f64);
    if tile_area <= 0.0 {
        return 0.0;
    }

    let mut sums = [0f64; 64];
    for blob in blobs {
        let gx = (((blob.cx as f64 / width as f64) * cells as f64).floor() as isize)
            .clamp(0, cells as isize - 1) as usize;
        let gy = (((blob.cy as f64 / height as f64) * cells as f64).floor() as isize)
            .clamp(0, cells as isize - 1) as usize;
        sums[gy * cells + gx] += blob.area as f64;
    }

    let mut mean = 0f64;
    let mut cover = [0f64; 64];
    for i in 0..64 {
        cover[i] = (sums[i] / tile_area) * 100.0;
        mean += cover[i];
    }
    mean /= 64.0;
    let mut variance = 0f64;
    for value in cover {
        variance += (value - mean) * (value - mean);
    }
    (variance / 64.0).sqrt() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(id: usize, cx: f32, cy: f32, area: f32) -> Blob {
        Blob {
            id,
            cx,
            cy,
            area,
            d_eq: 2.0 * (area / std::f32::consts::PI).sqrt(),
            feret_min: 2.0 * (area / std::f32::consts::PI).sqrt(),
            feret_max: 2.0 * (area / std::f32::consts::PI).sqrt(),
            perimeter: std::f32::consts::PI * 2.0 * (area / std::f32::consts::PI).sqrt(),
            roundness: 1.0,
            solidity: 1.0,
            aspect: 1.0,
            mean_intensity: 100.0,
            max_intensity: 120.0,
            integrated_intensity: 100.0,
            border: false,
            estimated: false,
            neighbor_contact: false,
            group: 0,
        }
    }

    #[test]
    fn empty_input_is_safe() {
        let stats = cloud_stats(&[], 100, 100);
        assert_eq!(stats.count, 0);
        assert!(stats.density.is_none());
        assert_eq!(stats.group_of.len(), 0);
        assert_eq!(uniformity(&[], 100, 100), 0.0);
    }

    #[test]
    fn finds_two_groups() {
        let mut blobs = Vec::new();
        for i in 0..5 {
            blobs.push(blob(i + 1, 50.0 + i as f32 * 5.0, 50.0, 20.0));
        }
        for i in 0..5 {
            blobs.push(blob(i + 6, 250.0 + i as f32 * 5.0, 250.0, 20.0));
        }
        let stats = cloud_stats(&blobs, 400, 400);
        assert_eq!(stats.count, 10);
        assert_eq!(stats.group_of.len(), 10);
        assert_eq!(stats.labels.len(), 10);
        assert!(stats.density.is_some());
        assert!(stats.cluster_count >= 2);
        assert_eq!(stats.largest_cluster_size, 5);
        assert!(stats.clark_evans < 1.5);
        assert!(uniformity(&blobs, 400, 400) > 0.0);
    }
}
