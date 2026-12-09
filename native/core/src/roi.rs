//! Regions of interest. A mask is 1 where pixels may be measured.

#[derive(Clone, Debug)]
pub enum Shape {
    Rect { x0: f32, y0: f32, x1: f32, y1: f32 },
    Ellipse { cx: f32, cy: f32, rx: f32, ry: f32 },
    Polygon(Vec<(f32, f32)>),
}

#[derive(Clone, Debug)]
pub struct Roi {
    pub shape: Shape,
    pub exclude: bool,
}

/// Rasterise all regions. Without an include region the whole image is allowed.
pub fn rasterize(rois: &[Roi], width: u32, height: u32) -> Vec<u8> {
    let n = width as usize * height as usize;
    let has_include = rois.iter().any(|roi| !roi.exclude);
    let mut mask = vec![if has_include { 0 } else { 1 }; n];
    for roi in rois {
        let value = if roi.exclude { 0 } else { 1 };
        for y in 0..height {
            for x in 0..width {
                if contains(&roi.shape, x as f32 + 0.5, y as f32 + 0.5) {
                    mask[y as usize * width as usize + x as usize] = value;
                }
            }
        }
    }
    mask
}

fn contains(shape: &Shape, x: f32, y: f32) -> bool {
    match shape {
        Shape::Rect { x0, y0, x1, y1 } => {
            x >= x0.min(*x1) && x <= x0.max(*x1) && y >= y0.min(*y1) && y <= y0.max(*y1)
        }
        Shape::Ellipse { cx, cy, rx, ry } => {
            if *rx <= 0.0 || *ry <= 0.0 {
                return false;
            }
            let dx = (x - cx) / rx;
            let dy = (y - cy) / ry;
            dx * dx + dy * dy <= 1.0
        }
        Shape::Polygon(points) => {
            if points.len() < 3 {
                return false;
            }
            let mut inside = false;
            let mut j = points.len() - 1;
            for i in 0..points.len() {
                let (xi, yi) = points[i];
                let (xj, yj) = points[j];
                if (yi > y) != (yj > y)
                    && x < (xj - xi) * (y - yi) / (yj - yi).max(f32::EPSILON) + xi
                {
                    inside = !inside;
                }
                j = i;
            }
            inside
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_limits_the_mask() {
        let rois = vec![Roi {
            shape: Shape::Rect {
                x0: 2.0,
                y0: 2.0,
                x1: 5.0,
                y1: 5.0,
            },
            exclude: false,
        }];
        let mask = rasterize(&rois, 8, 8);
        assert_eq!(mask[0], 0);
        assert_eq!(mask[3 * 8 + 3], 1);
        assert_eq!(mask[6 * 8 + 6], 0);
    }

    #[test]
    fn exclusion_wins_over_inclusion() {
        let rois = vec![
            Roi {
                shape: Shape::Rect {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 8.0,
                    y1: 8.0,
                },
                exclude: false,
            },
            Roi {
                shape: Shape::Rect {
                    x0: 2.0,
                    y0: 2.0,
                    x1: 4.0,
                    y1: 4.0,
                },
                exclude: true,
            },
        ];
        let mask = rasterize(&rois, 8, 8);
        assert_eq!(mask[3 * 8 + 3], 0);
        assert_eq!(mask[6 * 8 + 6], 1);
    }

    #[test]
    fn ellipse_is_round() {
        let rois = vec![Roi {
            shape: Shape::Ellipse {
                cx: 5.0,
                cy: 5.0,
                rx: 3.0,
                ry: 2.0,
            },
            exclude: false,
        }];
        let mask = rasterize(&rois, 10, 10);
        assert_eq!(mask[5 * 10 + 5], 1);
        assert_eq!(mask[5 * 10 + 9], 0);
        assert_eq!(mask[1 * 10 + 5], 0);
    }
}
