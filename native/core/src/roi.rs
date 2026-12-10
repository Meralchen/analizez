//! Regions of interest. A mask is 1 where pixels may be measured.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Shape {
    Rect { x0: f32, y0: f32, x1: f32, y1: f32 },
    Ellipse { cx: f32, cy: f32, rx: f32, ry: f32 },
    Polygon(Vec<(f32, f32)>),
}

#[derive(Clone, Debug, Default)]
pub struct RoiSnapshot {
    pub rois: Vec<Roi>,
    pub deleted: Vec<Roi>,
}

/// Bounded undo stack for the ROI list. The caller records before each edit.
#[derive(Debug)]
pub struct RoiHistory {
    past: Vec<RoiSnapshot>,
    limit: usize,
}

impl Default for RoiHistory {
    fn default() -> Self {
        Self {
            past: Vec::new(),
            limit: 50,
        }
    }
}

impl RoiHistory {
    pub fn record(&mut self, snapshot: RoiSnapshot) {
        self.past.push(snapshot);
        if self.past.len() > self.limit {
            self.past.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn undo(&mut self) -> Option<RoiSnapshot> {
        self.past.pop()
    }

    pub fn clear(&mut self) {
        self.past.clear();
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Roi {
    /// User-visible name. Empty means "region N".
    #[serde(default)]
    pub name: String,
    pub shape: Shape,
    pub exclude: bool,
}

impl Roi {
    pub fn unnamed(shape: Shape, exclude: bool) -> Self {
        Self {
            name: String::new(),
            shape,
            exclude,
        }
    }

    pub fn display_name(&self, index: usize) -> String {
        if self.name.trim().is_empty() {
            format!("{}", index + 1)
        } else {
            self.name.clone()
        }
    }

    pub fn area_px(&self, width: u32, height: u32) -> u32 {
        if width == 0 || height == 0 {
            return 0;
        }
        let mut count = 0u32;
        for y in 0..height {
            for x in 0..width {
                if contains(&self.shape, x as f32 + 0.5, y as f32 + 0.5) {
                    count += 1;
                }
            }
        }
        count
    }

    /// Bounding box as `(x0, y0, width, height)`.
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        match &self.shape {
            Shape::Rect { x0, y0, x1, y1 } => {
                (x0.min(*x1), y0.min(*y1), (x1 - x0).abs(), (y1 - y0).abs())
            }
            Shape::Ellipse { cx, cy, rx, ry } => (cx - rx, cy - ry, rx * 2.0, ry * 2.0),
            Shape::Polygon(points) => {
                if points.is_empty() {
                    return (0.0, 0.0, 0.0, 0.0);
                }
                let mut min_x = f32::INFINITY;
                let mut min_y = f32::INFINITY;
                let mut max_x = f32::NEG_INFINITY;
                let mut max_y = f32::NEG_INFINITY;
                for (x, y) in points {
                    min_x = min_x.min(*x);
                    min_y = min_y.min(*y);
                    max_x = max_x.max(*x);
                    max_y = max_y.max(*y);
                }
                (min_x, min_y, max_x - min_x, max_y - min_y)
            }
        }
    }

    /// Scale and shift this region to another image size.
    pub fn transformed(&self, sx: f32, sy: f32, dx: f32, dy: f32) -> Self {
        let shape = match &self.shape {
            Shape::Rect { x0, y0, x1, y1 } => Shape::Rect {
                x0: x0 * sx + dx,
                y0: y0 * sy + dy,
                x1: x1 * sx + dx,
                y1: y1 * sy + dy,
            },
            Shape::Ellipse { cx, cy, rx, ry } => Shape::Ellipse {
                cx: cx * sx + dx,
                cy: cy * sy + dy,
                rx: rx * sx,
                ry: ry * sy,
            },
            Shape::Polygon(points) => Shape::Polygon(
                points
                    .iter()
                    .map(|(x, y)| (x * sx + dx, y * sy + dy))
                    .collect(),
            ),
        };
        Self {
            name: self.name.clone(),
            shape,
            exclude: self.exclude,
        }
    }
}

/// Serializable set of named regions, independent of one image.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoiSet {
    pub format: String,
    pub version: u32,
    pub width: u32,
    pub height: u32,
    pub rois: Vec<Roi>,
}

pub const ROI_SET_FORMAT: &str = "analizez-roi-set";

impl RoiSet {
    pub fn new(width: u32, height: u32, rois: &[Roi]) -> Self {
        Self {
            format: ROI_SET_FORMAT.to_string(),
            version: 1,
            width,
            height,
            rois: rois.to_vec(),
        }
    }

    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self)
            .map_err(|error| format!("ROI-Satz JSON fehlgeschlagen: {error}"))?;
        std::fs::write(path, text)
            .map_err(|error| format!("ROI-Satz speichern fehlgeschlagen: {error}"))
    }

    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("ROI-Satz lesen fehlgeschlagen: {error}"))?;
        let set: Self =
            serde_json::from_str(&text).map_err(|error| format!("ROI-Satz ungültig: {error}"))?;
        if set.format != ROI_SET_FORMAT {
            return Err("Das ist kein analizez-ROI-Satz.".to_string());
        }
        if set.width == 0 || set.height == 0 {
            return Err("Der ROI-Satz hat keine gültige Bildgröße.".to_string());
        }
        Ok(set)
    }

    /// Fit the set to another image. Returns the new regions and a warning if
    /// the aspect ratio differs by more than 5 %.
    pub fn fit_to(&self, width: u32, height: u32) -> (Vec<Roi>, Option<String>) {
        if width == 0 || height == 0 || self.width == 0 || self.height == 0 {
            return (Vec::new(), Some("Bildgröße fehlt.".to_string()));
        }
        let sx = width as f32 / self.width as f32;
        let sy = height as f32 / self.height as f32;
        let warning = if (sx / sy.max(1e-6) - 1.0).abs() > 0.05 {
            Some(format!(
                "Seitenverhältnis weicht ab: ROI-Satz {}×{}, Bild {}×{}. Regionen werden getrennt in X und Y skaliert; bitte prüfen.",
                self.width, self.height, width, height
            ))
        } else {
            None
        };
        (
            self.rois
                .iter()
                .map(|roi| roi.transformed(sx, sy, 0.0, 0.0))
                .collect(),
            warning,
        )
    }
}

/// Rasterise all regions. Without an include region the whole image is allowed.
pub fn rasterize(rois: &[Roi], width: u32, height: u32) -> Vec<u8> {
    let n = width as usize * height as usize;
    let has_include = rois.iter().any(|roi| !roi.exclude);
    let mut mask = vec![if has_include { 0 } else { 1 }; n];
    // Inclusions first, exclusions second: a hole wins regardless of list order.
    for exclude in [false, true] {
        for roi in rois.iter().filter(|roi| roi.exclude == exclude) {
            let value = if exclude { 0 } else { 1 };
            for y in 0..height {
                for x in 0..width {
                    if contains(&roi.shape, x as f32 + 0.5, y as f32 + 0.5) {
                        mask[y as usize * width as usize + x as usize] = value;
                    }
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
        let rois = vec![Roi::unnamed(
            Shape::Rect {
                x0: 2.0,
                y0: 2.0,
                x1: 5.0,
                y1: 5.0,
            },
            false,
        )];
        let mask = rasterize(&rois, 8, 8);
        assert_eq!(mask[0], 0);
        assert_eq!(mask[3 * 8 + 3], 1);
        assert_eq!(mask[6 * 8 + 6], 0);
    }

    #[test]
    fn exclusion_wins_even_when_listed_first() {
        let rois = vec![
            Roi::unnamed(
                Shape::Rect {
                    x0: 2.0,
                    y0: 2.0,
                    x1: 4.0,
                    y1: 4.0,
                },
                true,
            ),
            Roi::unnamed(
                Shape::Rect {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 8.0,
                    y1: 8.0,
                },
                false,
            ),
        ];
        let mask = rasterize(&rois, 8, 8);
        assert_eq!(mask[3 * 8 + 3], 0);
        assert_eq!(mask[1 * 8 + 1], 1);
    }

    #[test]
    fn exclusion_wins_over_inclusion() {
        let rois = vec![
            Roi::unnamed(
                Shape::Rect {
                    x0: 0.0,
                    y0: 0.0,
                    x1: 8.0,
                    y1: 8.0,
                },
                false,
            ),
            Roi::unnamed(
                Shape::Rect {
                    x0: 2.0,
                    y0: 2.0,
                    x1: 4.0,
                    y1: 4.0,
                },
                true,
            ),
        ];
        let mask = rasterize(&rois, 8, 8);
        assert_eq!(mask[3 * 8 + 3], 0);
        assert_eq!(mask[6 * 8 + 6], 1);
    }

    #[test]
    fn area_and_bounds_are_reported() {
        let roi = Roi::unnamed(
            Shape::Rect {
                x0: 2.0,
                y0: 3.0,
                x1: 7.0,
                y1: 8.0,
            },
            false,
        );
        assert_eq!(roi.area_px(10, 10), 25);
        assert_eq!(roi.bounds(), (2.0, 3.0, 5.0, 5.0));
    }

    #[test]
    fn roi_undo_restores_the_previous_list() {
        let first = Roi::unnamed(
            Shape::Rect {
                x0: 1.0,
                y0: 1.0,
                x1: 3.0,
                y1: 3.0,
            },
            false,
        );
        let mut history = RoiHistory::default();
        history.record(RoiSnapshot {
            rois: Vec::new(),
            deleted: Vec::new(),
        });
        history.record(RoiSnapshot {
            rois: vec![first.clone()],
            deleted: Vec::new(),
        });
        assert!(history.can_undo());
        let restored = history.undo().expect("undo");
        assert_eq!(restored.rois.len(), 1);
        assert!(!restored.rois[0].exclude);
        assert!(restored.deleted.is_empty());
        let empty = history.undo().expect("undo twice");
        assert!(empty.rois.is_empty());
        assert!(history.undo().is_none());
    }

    #[test]
    fn ellipse_is_round() {
        let rois = vec![Roi::unnamed(
            Shape::Ellipse {
                cx: 5.0,
                cy: 5.0,
                rx: 3.0,
                ry: 2.0,
            },
            false,
        )];
        let mask = rasterize(&rois, 10, 10);
        assert_eq!(mask[5 * 10 + 5], 1);
        assert_eq!(mask[5 * 10 + 9], 0);
        assert_eq!(mask[1 * 10 + 5], 0);
    }

    #[test]
    fn names_and_roi_sets_survive_a_round_trip() {
        let mut roi = Roi::unnamed(
            Shape::Ellipse {
                cx: 5.0,
                cy: 6.0,
                rx: 2.0,
                ry: 3.0,
            },
            false,
        );
        roi.name = "Kern".to_string();
        let set = RoiSet::new(10, 10, &[roi]);
        let file =
            std::env::temp_dir().join(format!("analizez-roiset-{}.json", std::process::id()));
        set.save(&file).expect("save");
        let loaded = RoiSet::load(&file).expect("load");
        assert_eq!(loaded.rois[0].name, "Kern");
        let (fitted, warning) = loaded.fit_to(20, 20);
        assert!(warning.is_none());
        assert!((fitted[0].bounds().2 - 8.0).abs() < 1e-4);
        if let Shape::Ellipse { rx, .. } = &fitted[0].shape {
            assert!((*rx - 4.0).abs() < 1e-4);
        } else {
            panic!("expected ellipse");
        }
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn transfer_warns_when_the_aspect_ratio_changes() {
        let set = RoiSet::new(
            100,
            100,
            &[Roi::unnamed(
                Shape::Rect {
                    x0: 10.0,
                    y0: 10.0,
                    x1: 20.0,
                    y1: 20.0,
                },
                false,
            )],
        );
        let (rois, warning) = set.fit_to(200, 50);
        assert!(warning.is_some());
        assert_eq!(rois.len(), 1);
        assert_eq!(rois[0].bounds(), (20.0, 5.0, 20.0, 5.0));
    }
}
