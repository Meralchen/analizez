//! Round-object detection and measurement.
//!
//! This is a Rust port of `web/js/analyze.js`. All sizes are in pixels of the
//! analysed image.

use image::RgbaImage;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Channel {
    Luma,
    Red,
    Green,
    Blue,
}

impl Default for Channel {
    fn default() -> Self {
        Self::Luma
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Polarity {
    Auto,
    Dark,
    Bright,
}

impl Default for Polarity {
    fn default() -> Self {
        Self::Auto
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Params {
    pub polarity: Polarity,
    pub threshold_offset: i32,
    pub min_d: f32,
    pub max_d: f32,
    pub min_round: f32,
    pub min_solidity: f32,
    /// Maximum Feret-max / Feret-min ratio. 0 disables the filter.
    #[serde(default)]
    pub max_aspect: f32,
    pub split: bool,
    pub flatten: bool,
    pub exclude_border: bool,
    pub channel: Channel,
    /// Histogram threshold method. Added in 0.p; old protocols use Otsu.
    #[serde(default)]
    pub threshold_method: crate::threshold::Method,
    /// Fill holes inside a connected object. Off is useful for rings.
    #[serde(default = "default_true")]
    pub fill_holes: bool,
    /// How readily the watershed splits a touching clump, 0..1.
    /// Higher values split weaker necks. The default is deliberately cautious.
    #[serde(default = "default_split_sensitivity")]
    pub split_sensitivity: f32,
}

fn default_true() -> bool {
    true
}

fn default_split_sensitivity() -> f32 {
    0.5
}

impl Default for Params {
    fn default() -> Self {
        Self {
            polarity: Polarity::Auto,
            threshold_offset: 0,
            min_d: 4.0,
            max_d: 100_000.0,
            min_round: 0.55,
            min_solidity: 0.78,
            max_aspect: 0.0,
            split: true,
            flatten: true,
            exclude_border: true,
            channel: Channel::Luma,
            threshold_method: crate::threshold::Method::Otsu,
            fill_holes: true,
            split_sensitivity: 0.5,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Blob {
    pub id: usize,
    pub cx: f32,
    pub cy: f32,
    pub area: f32,
    pub d_eq: f32,
    pub feret_min: f32,
    pub feret_max: f32,
    pub perimeter: f32,
    pub roundness: f32,
    pub solidity: f32,
    pub aspect: f32,
    pub mean_intensity: f32,
    pub max_intensity: f32,
    pub integrated_intensity: f32,
    pub border: bool,
    pub estimated: bool,
    /// The object touched at least one neighbour before splitting, or was a
    /// split piece. Review shows this separately from a split estimate.
    pub neighbor_contact: bool,
    pub group: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Counts {
    pub too_small: usize,
    pub too_big: usize,
    pub not_round: usize,
    pub border: usize,
}

#[derive(Clone, Debug)]
pub struct AnalysisResult {
    pub width: u32,
    pub height: u32,
    pub blobs: Vec<Blob>,
    pub mask: Vec<u8>,
    pub threshold: f32,
    /// Otsu and Triangle suggestions on the same background-corrected image.
    /// The selected method is in `threshold_method`; `threshold` is its value
    /// after the manual offset.
    pub threshold_otsu: f32,
    pub threshold_triangle: f32,
    pub threshold_method: crate::threshold::Method,
    pub polarity: Polarity,
    /// Set when automatic polarity is close to a tie.
    pub polarity_warning: Option<String>,
    /// Variance of the Laplacian of the original channel, for blur warnings.
    pub focus: f32,
    /// Set when the original image is likely blurred. The detection must not
    /// hide this warning; review adds it to the image warnings.
    pub sharpness_warning: Option<String>,
    pub split_count: usize,
    pub counts: Counts,
    /// Number of work tiles. 1 means the full image was processed at once.
    pub tiles: usize,
}

/// Images above this size use parallel tiles automatically.
const AUTO_TILE_PIXELS: usize = 24_000_000;
const TILE_ROWS: usize = 768;

#[derive(Clone, Debug)]
struct Component {
    id: i32,
    area: u32,
    sum_x: f64,
    sum_y: f64,
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
    border: bool,
}

#[derive(Clone, Debug)]
struct Shape {
    id: i32,
    area: f32,
    cx: f32,
    cy: f32,
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
    bw: f32,
    bh: f32,
    border: bool,
    feret_min: f32,
    feret_max: f32,
    perimeter: f32,
    roundness: f32,
    solidity: f32,
    aspect: f32,
    d_eq: f32,
    mean_intensity: f32,
    max_intensity: f32,
    integrated_intensity: f32,
    estimated: bool,
    neighbor_contact: bool,
}

#[derive(Clone, Debug)]
struct Peak {
    x: f32,
    y: f32,
    d: f32,
}

pub fn analyze(image: &RgbaImage, params: &Params) -> Result<AnalysisResult, String> {
    analyze_with_intensity(image, None, params)
}

/// Force row tiles of `tile_rows` pixels. The result must be identical to the
/// untiled path; the test below checks that.
pub fn analyze_tiled(
    image: &RgbaImage,
    intensity: Option<&[f32]>,
    params: &Params,
    tile_rows: usize,
) -> Result<AnalysisResult, String> {
    analyze_inner(image, intensity, params, None, Some(tile_rows.max(16)))
}

/// `intensity` holds the original channel values (for example 16-bit data).
/// When it is `None`, the 8-bit channel values are used.
pub fn analyze_with_intensity(
    image: &RgbaImage,
    intensity: Option<&[f32]>,
    params: &Params,
) -> Result<AnalysisResult, String> {
    analyze_inner(image, intensity, params, None, None)
}

/// Like [`analyze_with_intensity`], but only pixels with `roi[i] != 0` are
/// measured. The ROI mask must match the image dimensions.
pub fn analyze_with_roi(
    image: &RgbaImage,
    intensity: Option<&[f32]>,
    params: &Params,
    roi: &[u8],
) -> Result<AnalysisResult, String> {
    analyze_inner(image, intensity, params, Some(roi), None)
}

fn analyze_inner(
    image: &RgbaImage,
    intensity: Option<&[f32]>,
    params: &Params,
    roi: Option<&[u8]>,
    forced_tile_rows: Option<usize>,
) -> Result<AnalysisResult, String> {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Err("Das Bild ist leer.".to_string());
    }
    if let Some(roi) = roi {
        if roi.len() != width as usize * height as usize {
            return Err("Die ROI-Maske passt nicht zur Bildgröße.".to_string());
        }
    }

    let w = width as usize;
    let h = height as usize;
    let n = w * h;
    let raw = image.as_raw();

    let tile_rows = forced_tile_rows
        .unwrap_or(if n >= AUTO_TILE_PIXELS { TILE_ROWS } else { 0 })
        .min(h)
        .max(0);
    let tiles = if tile_rows == 0 {
        1
    } else {
        (h + tile_rows - 1) / tile_rows
    };

    let mut gray = vec![0f32; n];
    if tile_rows == 0 {
        for i in 0..n {
            let p = i * 4;
            let r = raw[p] as f32;
            let g = raw[p + 1] as f32;
            let b = raw[p + 2] as f32;
            gray[i] = match params.channel {
                Channel::Luma => 0.299 * r + 0.587 * g + 0.114 * b,
                Channel::Red => r,
                Channel::Green => g,
                Channel::Blue => b,
            };
        }
    } else {
        let channel = params.channel;
        let chunks: Vec<&mut [f32]> = gray.chunks_mut(tile_rows * w).collect();
        std::thread::scope(|scope| {
            for (tile_index, chunk) in chunks.into_iter().enumerate() {
                let y0 = tile_index * tile_rows;
                scope.spawn(move || {
                    for (row_index, row) in chunk.chunks_mut(w).enumerate() {
                        let y = y0 + row_index;
                        for (x, value) in row.iter_mut().enumerate() {
                            let p = (y * w + x) * 4;
                            let r = raw[p] as f32;
                            let g = raw[p + 1] as f32;
                            let b = raw[p + 2] as f32;
                            *value = match channel {
                                Channel::Luma => 0.299 * r + 0.587 * g + 0.114 * b,
                                Channel::Red => r,
                                Channel::Green => g,
                                Channel::Blue => b,
                            };
                        }
                    }
                });
            }
        });
    }

    let raw_values: Vec<f32> = gray.clone();
    if let Some(values) = intensity {
        if values.len() != n {
            return Err("Die Intensitätsdaten passen nicht zur Bildgröße.".to_string());
        }
    }
    let focus = crate::qc::focus_variance(&raw_values, w, h);
    let sharpness_warning = if focus < 10.0 {
        Some(format!(
            "Das Bild ist unscharf (Fokus {focus:.0}). Die Erkennung kann kleine Scheinobjekte erzeugen. \
             Erst das Bild verbessern (Mehr → Bild verbessern → Vorschau), dann erneut messen."
        ))
    } else if focus < 30.0 {
        Some(
            "Der Fokus ist grenzwertig. Vor dem Zählen das Bild verbessern oder die Prüfliste ganz durchgehen."
                .to_string(),
        )
    } else {
        None
    };
    let intensity = intensity.unwrap_or(&raw_values);

    let mut field = gray;
    if params.flatten {
        let radius = 5usize.max((w.min(h) as f64 / 10.0).round() as usize);
        // Three box passes approximate a large Gaussian and follow uneven
        // illumination better than one hard box. The mean is restored so the
        // threshold stays on the familiar 0..255 scale.
        let mut background = box_blur(&field, w, h, radius);
        background = box_blur(&background, w, h, radius);
        background = box_blur(&background, w, h, radius);
        let mut mean = 0.0f64;
        for value in &field {
            mean += *value as f64;
        }
        mean /= n as f64;
        let mean = mean as f32;
        for i in 0..n {
            field[i] = field[i] - background[i] + mean;
        }
    }

    let mut hist = [0u32; 256];
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for value in &field {
        if *value < min {
            min = *value;
        }
        if *value > max {
            max = *value;
        }
        let bin = if *value <= 0.0 {
            0
        } else if *value >= 255.0 {
            255
        } else {
            *value as usize
        };
        hist[bin] += 1;
    }

    if max - min < 5.0 {
        return Err(
            "Zu wenig Kontrast. Bitte ein anderes Bild oder eine andere Schwelle probieren."
                .to_string(),
        );
    }

    let threshold_otsu = crate::threshold::threshold(&hist, crate::threshold::Method::Otsu);
    let threshold_triangle =
        crate::threshold::threshold(&hist, crate::threshold::Method::Triangle);
    let threshold = crate::threshold::threshold(&hist, params.threshold_method) as i32;
    let _ = n;
    let mut dark_pixels = 0u64;
    for i in 0..=threshold.max(0) as usize {
        dark_pixels += hist[i] as u64;
    }

    let dark_fraction = dark_pixels as f32 / n as f32;
    let polarity = match params.polarity {
        Polarity::Auto => {
            if dark_fraction <= 0.5 {
                Polarity::Dark
            } else {
                Polarity::Bright
            }
        }
        other => other,
    };
    let polarity_warning = if params.polarity == Polarity::Auto
        && (0.35..=0.65).contains(&dark_fraction)
    {
        Some(
            "Die automatische Polarität ist unsicher: hell und dunkel sind fast gleich häufig. Bitte die Polarität von Hand wählen."
                .to_string(),
        )
    } else {
        None
    };

    let offset = params.threshold_offset as f32;
    let mut mask = vec![0u8; n];
    if tile_rows == 0 {
        if polarity == Polarity::Dark {
            let limit = threshold as f32 + 1.0 + offset;
            for i in 0..n {
                if field[i] < limit {
                    mask[i] = 1;
                }
            }
        } else {
            let limit = threshold as f32 - offset;
            for i in 0..n {
                if field[i] > limit {
                    mask[i] = 1;
                }
            }
        }
    } else {
        let dark = polarity == Polarity::Dark;
        let limit = if dark {
            threshold as f32 + 1.0 + offset
        } else {
            threshold as f32 - offset
        };
        let chunks: Vec<&mut [u8]> = mask.chunks_mut(tile_rows * w).collect();
        std::thread::scope(|scope| {
            for (tile_index, chunk) in chunks.into_iter().enumerate() {
                let start = tile_index * tile_rows * w;
                let field = &field[start..start + chunk.len()];
                scope.spawn(move || {
                    for (value, source) in chunk.iter_mut().zip(field.iter()) {
                        let on = if dark {
                            *source < limit
                        } else {
                            *source > limit
                        };
                        *value = on as u8;
                    }
                });
            }
        });
    }

    if params.fill_holes {
        fill_holes(&mut mask, w, h);
    }
    if let Some(roi) = roi {
        for i in 0..n {
            mask[i] &= roi[i];
        }
    }

    let mut labels = vec![0i32; n];
    let mut components: Vec<Component> = Vec::new();
    let mut stack: Vec<usize> = Vec::with_capacity(n);

    for i in 0..n {
        if mask[i] == 0 || labels[i] != 0 {
            continue;
        }

        let id = components.len() as i32 + 1;
        stack.clear();
        stack.push(i);
        labels[i] = id;

        let mut area = 0u32;
        let mut sum_x = 0f64;
        let mut sum_y = 0f64;
        let mut min_x = w;
        let mut min_y = h;
        let mut max_x = 0usize;
        let mut max_y = 0usize;
        let mut border = false;

        while let Some(p) = stack.pop() {
            let x = p % w;
            let y = p / w;
            area += 1;
            sum_x += x as f64;
            sum_y += y as f64;
            if x < min_x {
                min_x = x;
            }
            if x > max_x {
                max_x = x;
            }
            if y < min_y {
                min_y = y;
            }
            if y > max_y {
                max_y = y;
            }
            if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                border = true;
            }

            for dy in -1i32..=1 {
                let yy = y as i32 + dy;
                if yy < 0 || yy >= h as i32 {
                    continue;
                }
                let row = yy as usize * w;
                for dx in -1i32..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let xx = x as i32 + dx;
                    if xx < 0 || xx >= w as i32 {
                        continue;
                    }
                    let q = row + xx as usize;
                    if let Some(roi) = roi {
                        if roi[q] == 0 {
                            // The region cuts the object: treat it like an image edge.
                            border = true;
                        }
                    }
                    if mask[q] != 0 && labels[q] == 0 {
                        labels[q] = id;
                        stack.push(q);
                    }
                }
            }
        }

        components.push(Component {
            id,
            area,
            sum_x,
            sum_y,
            min_x,
            min_y,
            max_x,
            max_y,
            border,
        });
    }

    let measured: Vec<Shape> = if tiles > 1 && components.len() > 1 {
        let per_tile = (components.len() + tiles - 1) / tiles;
        std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for chunk in components.chunks(per_tile) {
                let labels = &labels;
                let intensity = &intensity;
                handles.push(scope.spawn(move || {
                    chunk
                        .iter()
                        .filter(|comp| comp.area >= 4 && comp.area as f64 <= n as f64 * 0.55)
                        .map(|comp| measure_global(labels, w, h, comp, intensity))
                        .collect::<Vec<_>>()
                }));
            }
            handles
                .into_iter()
                .flat_map(|handle| handle.join().unwrap_or_default())
                .collect()
        })
    } else {
        let mut measured = Vec::new();
        for comp in &components {
            if comp.area < 4 {
                continue;
            }
            if comp.area as f64 > n as f64 * 0.55 {
                continue;
            }
            measured.push(measure_global(&labels, w, h, comp, intensity));
        }
        measured
    };

    let mut areas: Vec<f32> = measured.iter().map(|shape| shape.area).collect();
    let median_area = median(&mut areas);
    let min_d = if params.min_d > 0.0 {
        params.min_d
    } else {
        0.0
    };
    let max_d = if params.max_d.is_finite() && params.max_d > 0.0 {
        params.max_d
    } else {
        f32::INFINITY
    };

    let mut pieces: Vec<Shape> = Vec::new();
    let mut split_count = 0usize;
    for mut shape in measured {
        // A large or irregular component is a likely clump. This heuristic is
        // used when splitting is off; when it is on, the watershed itself
        // reports whether it saw more than one distance peak.
        let suspicious = shape.area >= 12.0
            && shape.bw >= 5.0
            && shape.bh >= 5.0
            && (shape.area > median_area * 1.9 || shape.roundness < 0.78);
        if params.split {
            let candidate = shape.area >= 12.0 && shape.bw >= 5.0 && shape.bh >= 5.0;
            if candidate {
                let mut multiple_peaks = false;
                if let Some(parts) = split_component(
                    &labels,
                    w,
                    h,
                    &shape,
                    intensity,
                    params.split_sensitivity.clamp(0.0, 1.0),
                    params.min_d.max(0.0),
                    &mut multiple_peaks,
                ) {
                    // If any piece would fall outside the hard size limits, keep
                    // the original object. Never let a split delete the object.
                    if parts.len() >= 2
                        && parts
                            .iter()
                            .all(|piece| piece.d_eq >= min_d && piece.d_eq <= max_d)
                    {
                        pieces.extend(parts.into_iter().map(|mut piece| {
                            piece.neighbor_contact = true;
                            piece
                        }));
                        split_count += 1;
                        continue;
                    }
                }
                if multiple_peaks {
                    shape.neighbor_contact = true;
                }
            }
        } else if suspicious {
            shape.neighbor_contact = true;
        }
        pieces.push(shape);
    }

    let min_round = params.min_round;
    let min_solidity = params.min_solidity;

    let mut blobs = Vec::new();
    let mut counts = Counts::default();
    for piece in pieces {
        if piece.d_eq < min_d {
            counts.too_small += 1;
            continue;
        }
        if piece.d_eq > max_d {
            counts.too_big += 1;
            continue;
        }
        // A likely clump that could not be split is kept as one uncertain
        // object, even when its outline is irregular. Dropping it would silently
        // lose real droplets; counting it without review would over-count.
        if !piece.estimated
            && !piece.neighbor_contact
            && (piece.roundness < min_round || piece.solidity < min_solidity)
        {
            counts.not_round += 1;
            continue;
        }
        if !piece.estimated
            && !piece.neighbor_contact
            && params.max_aspect > 0.0
            && piece.aspect > params.max_aspect
        {
            counts.not_round += 1;
            continue;
        }
        if params.exclude_border && piece.border {
            counts.border += 1;
            continue;
        }
        blobs.push(Blob {
            id: blobs.len() + 1,
            cx: piece.cx,
            cy: piece.cy,
            area: piece.area,
            d_eq: piece.d_eq,
            feret_min: piece.feret_min,
            feret_max: piece.feret_max,
            perimeter: piece.perimeter,
            roundness: piece.roundness,
            solidity: piece.solidity,
            aspect: piece.aspect,
            mean_intensity: piece.mean_intensity,
            max_intensity: piece.max_intensity,
            integrated_intensity: piece.integrated_intensity,
            border: piece.border,
            estimated: piece.estimated,
            neighbor_contact: piece.neighbor_contact,
            group: 0,
        });
    }

    Ok(AnalysisResult {
        width,
        height,
        blobs,
        mask,
        threshold: (threshold as f32 + offset).clamp(0.0, 255.0),
        threshold_otsu,
        threshold_triangle,
        threshold_method: params.threshold_method,
        polarity,
        polarity_warning,
        focus,
        sharpness_warning,
        split_count,
        counts,
        tiles,
    })
}

fn measure_global(
    labels: &[i32],
    w: usize,
    h: usize,
    comp: &Component,
    intensity: &[f32],
) -> Shape {
    let mut points: Vec<(i32, i32)> = Vec::new();
    let mut sum_int = 0f64;
    let mut max_int = f32::NEG_INFINITY;
    let mut edge_sum = 0f32;
    let mut edge_count = 0usize;

    for y in comp.min_y..=comp.max_y {
        let row = y * w;
        for x in comp.min_x..=comp.max_x {
            let p = row + x;
            if labels[p] != comp.id {
                continue;
            }
            let value = intensity[p];
            sum_int += value as f64;
            if value > max_int {
                max_int = value;
            }
            edge_sum += value;
            edge_count += 1;

            let edge = x == 0
                || labels[p - 1] != comp.id
                || x + 1 == w
                || labels[p + 1] != comp.id
                || y == 0
                || labels[p - w] != comp.id
                || y + 1 == h
                || labels[p + w] != comp.id;
            if edge && points.len() < 20_000 {
                points.push((x as i32, y as i32));
            }
        }
    }

    let cx = (comp.sum_x / comp.area as f64) as f32;
    let cy = (comp.sum_y / comp.area as f64) as f32;
    let area = comp.area as f32;
    let hull = convex_hull(&points);
    let (feret_max, feret_min) = feret_measures(&hull);
    let perimeter = crofton_perimeter_global(labels, w, comp, comp.id);
    let (solidity, aspect) = shape_ratios(area, &hull, feret_max, feret_min);
    let roundness = if perimeter > 0.0 {
        (4.0 * std::f32::consts::PI * area / (perimeter * perimeter)).clamp(0.0, 1.0)
    } else {
        0.0
    };

    Shape {
        id: comp.id,
        area,
        cx,
        cy,
        min_x: comp.min_x,
        min_y: comp.min_y,
        max_x: comp.max_x,
        max_y: comp.max_y,
        bw: (comp.max_x - comp.min_x + 1) as f32,
        bh: (comp.max_y - comp.min_y + 1) as f32,
        border: comp.border,
        feret_min,
        feret_max,
        perimeter,
        roundness,
        solidity,
        aspect,
        d_eq: 2.0 * (area / std::f32::consts::PI).sqrt(),
        mean_intensity: if edge_count > 0 {
            (edge_sum / edge_count as f32).max(f32::MIN)
        } else {
            0.0
        },
        max_intensity: if max_int.is_finite() { max_int } else { 0.0 },
        integrated_intensity: sum_int as f32,
        estimated: false,
        neighbor_contact: false,
    }
}

fn split_component(
    labels: &[i32],
    w: usize,
    _h: usize,
    shape: &Shape,
    intensity: &[f32],
    sensitivity: f32,
    min_d: f32,
    multiple_peaks: &mut bool,
) -> Option<Vec<Shape>> {
    let min_x = shape.min_x;
    let min_y = shape.min_y;
    let bw = (shape.max_x - shape.min_x + 1) as usize;
    let bh = (shape.max_y - shape.min_y + 1) as usize;
    if bw * bh > 2_500_000 {
        return None;
    }
    let size = bw * bh;

    let mut local = vec![0u8; size];
    for y in 0..bh {
        let src_row = (min_y + y) * w + min_x;
        let dst_row = y * bw;
        for x in 0..bw {
            if labels[src_row + x] == shape.id {
                local[dst_row + x] = 1;
            }
        }
    }

    const INF: f32 = 1.0e9;
    let mut dist = vec![0f32; size];
    for i in 0..size {
        dist[i] = if local[i] != 0 { INF } else { 0.0 };
    }

    let d1 = 1.0f32;
    let d2 = std::f32::consts::SQRT_2;

    for y in 0..bh {
        for x in 0..bw {
            let i = y * bw + x;
            if local[i] == 0 {
                continue;
            }
            let mut d = dist[i];
            if x > 0 {
                d = d.min(dist[i - 1] + d1);
            }
            if y > 0 {
                d = d.min(dist[i - bw] + d1);
                if x > 0 {
                    d = d.min(dist[i - bw - 1] + d2);
                }
                if x + 1 < bw {
                    d = d.min(dist[i - bw + 1] + d2);
                }
            }
            dist[i] = d;
        }
    }

    for y in (0..bh).rev() {
        for x in (0..bw).rev() {
            let i = y * bw + x;
            if local[i] == 0 {
                continue;
            }
            let mut d = dist[i];
            if x + 1 < bw {
                d = d.min(dist[i + 1] + d1);
            }
            if y + 1 < bh {
                d = d.min(dist[i + bw] + d1);
                if x + 1 < bw {
                    d = d.min(dist[i + bw + 1] + d2);
                }
                if x > 0 {
                    d = d.min(dist[i + bw - 1] + d2);
                }
            }
            dist[i] = d;
        }
    }

    let max_dist = dist.iter().copied().fold(0.0f32, f32::max);
    if max_dist < 3.0 {
        return None;
    }

    let sensitivity = sensitivity.clamp(0.0, 1.0);
    let min_peak = 2.2f32.max(max_dist * 0.2);
    let mut peak_at = vec![-1i32; size];
    let mut peaks: Vec<Peak> = Vec::new();

    for y in 0..bh {
        for x in 0..bw {
            let i = y * bw + x;
            if local[i] == 0 {
                continue;
            }
            let d = dist[i];
            if d < min_peak {
                continue;
            }
            let mut is_peak = true;
            'neighbors: for dy in -1i32..=1 {
                let yy = y as i32 + dy;
                if yy < 0 || yy >= bh as i32 {
                    continue;
                }
                for dx in -1i32..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let xx = x as i32 + dx;
                    if xx < 0 || xx >= bw as i32 {
                        continue;
                    }
                    if dist[yy as usize * bw + xx as usize] > d + 0.01 {
                        is_peak = false;
                        break 'neighbors;
                    }
                }
            }
            if is_peak {
                peak_at[i] = peaks.len() as i32;
                peaks.push(Peak {
                    x: x as f32,
                    y: y as f32,
                    d,
                });
            }
        }
    }

    let mut used = vec![false; peaks.len()];
    let mut plateaus: Vec<Peak> = Vec::new();
    for start in 0..peaks.len() {
        if used[start] {
            continue;
        }
        let mut todo = vec![start];
        used[start] = true;
        let mut sum_x = 0f32;
        let mut sum_y = 0f32;
        let mut best = 0f32;
        let mut members = 0usize;
        while let Some(index) = todo.pop() {
            let peak = &peaks[index];
            sum_x += peak.x;
            sum_y += peak.y;
            members += 1;
            if peak.d > best {
                best = peak.d;
            }
            for dy in -1i32..=1 {
                let yy = peak.y as i32 + dy;
                if yy < 0 || yy >= bh as i32 {
                    continue;
                }
                for dx in -1i32..=1 {
                    let xx = peak.x as i32 + dx;
                    if xx < 0 || xx >= bw as i32 {
                        continue;
                    }
                    let other = peak_at[yy as usize * bw + xx as usize];
                    if other >= 0 {
                        let other = other as usize;
                        if !used[other] && (peaks[other].d - peak.d).abs() < 0.75 {
                            used[other] = true;
                            todo.push(other);
                        }
                    }
                }
            }
        }
        plateaus.push(Peak {
            x: sum_x / members as f32,
            y: sum_y / members as f32,
            d: best,
        });
    }

    plateaus.sort_by(|a, b| b.d.partial_cmp(&a.d).unwrap_or(std::cmp::Ordering::Equal));
    let mut keep: Vec<Peak> = Vec::new();
    for peak in plateaus {
        let mut ok = true;
        for other in &keep {
            let dx = other.x - peak.x;
            let dy = other.y - peak.y;
            if (dx * dx + dy * dy).sqrt() < 2.5f32.max(0.9 * other.d.max(peak.d)) {
                ok = false;
                break;
            }
        }
        if ok {
            keep.push(peak);
            if keep.len() >= 12 {
                break;
            }
        }
    }

    if keep.len() < 2 {
        return None;
    }
    *multiple_peaks = true;

    // Marker-controlled watershed: each foreground pixel is flooded from the
    // highest distance peak it can reach. Regions are real pixel sets, not
    // estimated circles.
    let mut basin = vec![-1i32; size];
    for (index, peak) in keep.iter().enumerate() {
        let px = peak.x.round().clamp(0.0, bw as f32 - 1.0) as usize;
        let py = peak.y.round().clamp(0.0, bh as f32 - 1.0) as usize;
        basin[py * bw + px] = index as i32;
    }

    let mut order: Vec<usize> = (0..size).filter(|&index| local[index] != 0).collect();
    order.sort_by(|&a, &b| {
        dist[b]
            .partial_cmp(&dist[a])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for index in order {
        if basin[index] >= 0 {
            continue;
        }
        let x = index % bw;
        let y = index / bw;
        let mut best = -1i32;
        let mut best_distance = -1.0f32;
        for dy in -1i32..=1 {
            let yy = y as i32 + dy;
            if yy < 0 || yy >= bh as i32 {
                continue;
            }
            for dx in -1i32..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let xx = x as i32 + dx;
                if xx < 0 || xx >= bw as i32 {
                    continue;
                }
                let other = yy as usize * bw + xx as usize;
                if local[other] != 0 && basin[other] >= 0 && dist[other] > best_distance {
                    best = basin[other];
                    best_distance = dist[other];
                }
            }
        }
        basin[index] = best;
    }

    // Check the neck between every pair of markers on the direct path. The
    // lowest distance on that path is a conservative saddle. If it is high,
    // the two peaks sit on one broad body, not on two droplets.
    let allowed = 0.35 + 0.50 * sensitivity;
    for a in 0..keep.len() {
        for b in (a + 1)..keep.len() {
            let dx = keep[b].x - keep[a].x;
            let dy = keep[b].y - keep[a].y;
            let steps = (dx * dx + dy * dy).sqrt().ceil().max(1.0) as usize * 2;
            let mut saddle = f32::INFINITY;
            for step in 0..=steps {
                let t = step as f32 / steps as f32;
                let x = (keep[a].x + dx * t).round().clamp(0.0, bw as f32 - 1.0) as usize;
                let y = (keep[a].y + dy * t).round().clamp(0.0, bh as f32 - 1.0) as usize;
                saddle = saddle.min(dist[y * bw + x]);
            }
            if saddle > keep[a].d.min(keep[b].d) * allowed {
                return None;
            }
        }
    }

    let mut parts = Vec::new();
    let mut mask = vec![0u8; size];
    for marker in 0..keep.len() as i32 {
        mask.iter_mut().for_each(|value| *value = 0);
        let mut count = 0usize;
        for (index, label) in basin.iter().enumerate() {
            if *label == marker {
                mask[index] = 1;
                count += 1;
            }
        }
        if count < 4 {
            return None;
        }
        let part = measure_local_region(
            &mask,
            bw,
            bh,
            min_x,
            min_y,
            shape.border,
            intensity,
            w,
        );
        // No artificial slivers and no piece below the practical size limit.
        if part.area < shape.area * 0.08 || part.d_eq < min_d.max(2.0) * 0.6 {
            return None;
        }
        parts.push(part);
    }

    if parts.len() < 2 {
        None
    } else {
        Some(parts)
    }
}

fn measure_local_region(
    mask: &[u8],
    bw: usize,
    bh: usize,
    min_x: usize,
    min_y: usize,
    border: bool,
    intensity: &[f32],
    width: usize,
) -> Shape {
    let mut area = 0f32;
    let mut sum_x = 0f64;
    let mut sum_y = 0f64;
    let mut sum_int = 0f64;
    let mut max_int = f32::NEG_INFINITY;
    let mut min_px = bw;
    let mut min_py = bh;
    let mut max_px = 0usize;
    let mut max_py = 0usize;
    let mut points = Vec::new();

    for y in 0..bh {
        for x in 0..bw {
            let index = y * bw + x;
            if mask[index] == 0 {
                continue;
            }
            area += 1.0;
            sum_x += x as f64;
            sum_y += y as f64;
            min_px = min_px.min(x);
            max_px = max_px.max(x);
            min_py = min_py.min(y);
            max_py = max_py.max(y);
            let value = intensity[(min_y + y) * width + (min_x + x)];
            sum_int += value as f64;
            max_int = max_int.max(value);

            let edge = x == 0
                || mask[index - 1] == 0
                || x + 1 == bw
                || mask[index + 1] == 0
                || y == 0
                || mask[index - bw] == 0
                || y + 1 == bh
                || mask[index + bw] == 0;
            if edge && points.len() < 20_000 {
                points.push(((min_x + x) as i32, (min_y + y) as i32));
            }
        }
    }

    if area <= 0.0 {
        area = 1.0;
    }
    let cx = min_x as f32 + (sum_x / area as f64) as f32;
    let cy = min_y as f32 + (sum_y / area as f64) as f32;
    let hull = convex_hull(&points);
    let (feret_max, feret_min) = feret_measures(&hull);
    let perimeter = crofton_perimeter_local(mask, bw, bh);
    let (solidity, aspect) = shape_ratios(area, &hull, feret_max, feret_min);
    let roundness = if perimeter > 0.0 {
        (4.0 * std::f32::consts::PI * area / (perimeter * perimeter)).clamp(0.0, 1.0)
    } else {
        0.0
    };

    Shape {
        id: 0,
        area,
        cx,
        cy,
        min_x: min_x + min_px,
        min_y: min_y + min_py,
        max_x: min_x + max_px,
        max_y: min_y + max_py,
        bw: (max_px - min_px + 1) as f32,
        bh: (max_py - min_py + 1) as f32,
        border,
        feret_min,
        feret_max,
        perimeter,
        roundness,
        solidity,
        aspect,
        d_eq: 2.0 * (area / std::f32::consts::PI).sqrt(),
        mean_intensity: sum_int as f32 / area,
        max_intensity: if max_int.is_finite() { max_int } else { 0.0 },
        integrated_intensity: sum_int as f32,
        estimated: true,
        neighbor_contact: true,
    }
}

fn crofton_perimeter_local(mask: &[u8], bw: usize, bh: usize) -> f32 {
    let mut horizontal = 0usize;
    let mut vertical = 0usize;
    let mut diagonal_a = 0usize;
    let mut diagonal_b = 0usize;
    for y in 0..bh {
        for x in 0..bw {
            let index = y * bw + x;
            if mask[index] == 0 {
                continue;
            }
            if x == 0 || mask[index - 1] == 0 {
                horizontal += 1;
            }
            if y == 0 || mask[index - bw] == 0 {
                vertical += 1;
            }
            if x == 0 || y == 0 || mask[index - bw - 1] == 0 {
                diagonal_a += 1;
            }
            if x + 1 == bw || y == 0 || mask[index - bw + 1] == 0 {
                diagonal_b += 1;
            }
        }
    }
    std::f32::consts::FRAC_PI_4 * (horizontal + vertical) as f32
        + std::f32::consts::FRAC_PI_4 * (diagonal_a + diagonal_b) as f32 / std::f32::consts::SQRT_2
}

fn crofton_perimeter_global(labels: &[i32], w: usize, comp: &Component, id: i32) -> f32 {
    let mut horizontal = 0usize;
    let mut vertical = 0usize;
    let mut diagonal_a = 0usize;
    let mut diagonal_b = 0usize;
    for y in comp.min_y..=comp.max_y {
        let row = y * w;
        for x in comp.min_x..=comp.max_x {
            let p = row + x;
            if labels[p] != id {
                continue;
            }
            if x == 0 || labels[p - 1] != id {
                horizontal += 1;
            }
            if y == 0 || labels[p - w] != id {
                vertical += 1;
            }
            if x == 0 || y == 0 || labels[p - w - 1] != id {
                diagonal_a += 1;
            }
            if x + 1 == w || y == 0 || labels[p - w + 1] != id {
                diagonal_b += 1;
            }
        }
    }
    std::f32::consts::FRAC_PI_4 * (horizontal + vertical) as f32
        + std::f32::consts::FRAC_PI_4 * (diagonal_a + diagonal_b) as f32 / std::f32::consts::SQRT_2
}

fn feret_measures(hull: &[(i32, i32)]) -> (f32, f32) {
    if hull.len() < 2 {
        return (1.0, 1.0);
    }
    let mut max_distance = 0f32;
    for i in 0..hull.len() {
        for j in i + 1..hull.len() {
            let dx = (hull[i].0 - hull[j].0) as f32;
            let dy = (hull[i].1 - hull[j].1) as f32;
            max_distance = max_distance.max((dx * dx + dy * dy).sqrt());
        }
    }
    let mut min_width = f32::INFINITY;
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        let dx = (b.0 - a.0) as f32;
        let dy = (b.1 - a.1) as f32;
        let length = (dx * dx + dy * dy).sqrt();
        if length < 0.01 {
            continue;
        }
        let mut width = 0f32;
        for point in hull {
            let px = (point.0 - a.0) as f32;
            let py = (point.1 - a.1) as f32;
            let distance = (px * dy - py * dx).abs() / length;
            width = width.max(distance);
        }
        min_width = min_width.min(width);
    }
    if !min_width.is_finite() {
        min_width = max_distance;
    }
    (max_distance.max(1.0), min_width.max(1.0))
}

fn shape_ratios(area: f32, hull: &[(i32, i32)], feret_max: f32, feret_min: f32) -> (f32, f32) {
    let hull_area = polygon_area(hull).max(area);
    let solidity = if hull_area > 0.0 {
        (area / hull_area).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let aspect = (feret_max / feret_min.max(0.001)).max(1.0);
    (solidity, aspect)
}

fn convex_hull(points: &[(i32, i32)]) -> Vec<(i32, i32)> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut sorted = points.to_vec();
    sorted.sort();
    sorted.dedup();

    let cross = |o: &(i32, i32), a: &(i32, i32), b: &(i32, i32)| -> i64 {
        (a.0 - o.0) as i64 * (b.1 - o.1) as i64 - (a.1 - o.1) as i64 * (b.0 - o.0) as i64
    };

    let mut lower: Vec<(i32, i32)> = Vec::new();
    for p in &sorted {
        while lower.len() >= 2 && cross(&lower[lower.len() - 2], &lower[lower.len() - 1], p) <= 0 {
            lower.pop();
        }
        lower.push(*p);
    }

    let mut upper: Vec<(i32, i32)> = Vec::new();
    for p in sorted.iter().rev() {
        while upper.len() >= 2 && cross(&upper[upper.len() - 2], &upper[upper.len() - 1], p) <= 0 {
            upper.pop();
        }
        upper.push(*p);
    }

    lower.pop();
    upper.pop();
    lower.into_iter().chain(upper).collect()
}

fn polygon_area(hull: &[(i32, i32)]) -> f32 {
    if hull.len() < 3 {
        return 0.0;
    }
    let mut area = 0f64;
    for i in 0..hull.len() {
        let j = if i == 0 { hull.len() - 1 } else { i - 1 };
        area += hull[j].0 as f64 * hull[i].1 as f64 - hull[i].0 as f64 * hull[j].1 as f64;
    }
    (area.abs() / 2.0) as f32
}

fn fill_holes(mask: &mut [u8], w: usize, h: usize) {
    let n = w * h;
    let mut outside = vec![0u8; n];
    let mut stack: Vec<usize> = Vec::new();

    fn push(index: usize, mask: &[u8], outside: &mut [u8], stack: &mut Vec<usize>) {
        if mask[index] == 0 && outside[index] == 0 {
            outside[index] = 1;
            stack.push(index);
        }
    }

    for x in 0..w {
        push(x, mask, &mut outside, &mut stack);
        push((h - 1) * w + x, mask, &mut outside, &mut stack);
    }
    for y in 0..h {
        push(y * w, mask, &mut outside, &mut stack);
        push(y * w + w - 1, mask, &mut outside, &mut stack);
    }

    while let Some(index) = stack.pop() {
        let x = index % w;
        let y = index / w;
        if x > 0 {
            push(index - 1, mask, &mut outside, &mut stack);
        }
        if x + 1 < w {
            push(index + 1, mask, &mut outside, &mut stack);
        }
        if y > 0 {
            push(index - w, mask, &mut outside, &mut stack);
        }
        if y + 1 < h {
            push(index + w, mask, &mut outside, &mut stack);
        }
    }

    for i in 0..n {
        if mask[i] == 0 && outside[i] == 0 {
            mask[i] = 1;
        }
    }
}

fn box_blur(src: &[f32], w: usize, h: usize, radius: usize) -> Vec<f32> {
    let mut temp = vec![0f32; w * h];
    let mut out = vec![0f32; w * h];
    let norm = 1.0 / (2 * radius + 1) as f32;

    for y in 0..h {
        let row = y * w;
        let mut acc = 0f32;
        for x in -(radius as isize)..=radius as isize {
            let idx = row + clamp_index(x, w);
            acc += src[idx];
        }
        for x in 0..w {
            temp[row + x] = acc * norm;
            let out_index = if x >= radius { x - radius } else { 0 };
            let in_index = (x + radius + 1).min(w - 1);
            acc += src[row + in_index] - src[row + out_index];
        }
    }

    for x in 0..w {
        let mut acc = 0f32;
        for y in -(radius as isize)..=radius as isize {
            let idx = clamp_index(y, h) * w + x;
            acc += temp[idx];
        }
        for y in 0..h {
            out[y * w + x] = acc * norm;
            let out_index = if y >= radius { y - radius } else { 0 };
            let in_index = (y + radius + 1).min(h - 1);
            acc += temp[in_index * w + x] - temp[out_index * w + x];
        }
    }

    out
}

fn clamp_index(value: isize, len: usize) -> usize {
    if value < 0 {
        0
    } else if value >= len as isize {
        len - 1
    } else {
        value as usize
    }
}

fn median(values: &mut [f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        (values[middle - 1] + values[middle]) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn white(w: u32, h: u32) -> RgbaImage {
        RgbaImage::from_pixel(w, h, Rgba([245, 245, 245, 255]))
    }

    fn circle(img: &mut RgbaImage, cx: i32, cy: i32, r: i32, color: [u8; 4]) {
        for y in (cy - r)..=(cy + r) {
            for x in (cx - r)..=(cx + r) {
                if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
                    continue;
                }
                let dx = x - cx;
                let dy = y - cy;
                if dx * dx + dy * dy <= r * r {
                    img.put_pixel(x as u32, y as u32, Rgba(color));
                }
            }
        }
    }

    #[test]
    fn detects_two_circles() {
        let mut img = white(200, 200);
        circle(&mut img, 60, 60, 8, [40, 40, 40, 255]);
        circle(&mut img, 140, 140, 10, [40, 40, 40, 255]);
        let params = Params {
            min_d: 2.0,
            ..Default::default()
        };
        let result = analyze(&img, &params).expect("analysis");
        assert_eq!(result.blobs.len(), 2);
        assert!(result.blobs.iter().all(|blob| blob.d_eq > 12.0));
        assert_eq!(result.polarity, Polarity::Dark);
    }

    #[test]
    fn full_width_image_is_analyzed_without_downscale() {
        let mut img = white(3200, 200);
        circle(&mut img, 1600, 100, 15, [40, 40, 40, 255]);
        let result = analyze(
            &img,
            &Params {
                min_d: 2.0,
                ..Default::default()
            },
        )
        .expect("full width analysis");
        assert_eq!(result.width, 3200);
        assert_eq!(result.blobs.len(), 1);
        assert!((result.blobs[0].cx - 1600.0).abs() < 2.0);
    }

    #[test]
    fn roi_keeps_only_objects_inside() {
        let mut img = white(200, 200);
        circle(&mut img, 60, 60, 8, [40, 40, 40, 255]);
        circle(&mut img, 140, 140, 10, [40, 40, 40, 255]);
        let params = Params {
            min_d: 2.0,
            ..Default::default()
        };
        let mut roi = vec![0u8; 200 * 200];
        for y in 100..200 {
            for x in 100..200 {
                roi[y * 200 + x] = 1;
            }
        }
        let result = analyze_with_roi(&img, None, &params, &roi).expect("roi analysis");
        assert_eq!(result.blobs.len(), 1);
        assert!(result.blobs[0].cx > 100.0 && result.blobs[0].cy > 100.0);
    }

    #[test]
    fn roi_mask_must_match_the_image() {
        let img = white(20, 20);
        let error = analyze_with_roi(&img, None, &Params::default(), &[1, 0]).unwrap_err();
        assert!(error.contains("ROI-Maske"));
    }

    #[test]
    fn splits_touching_pair() {
        let mut img = white(200, 200);
        circle(&mut img, 90, 100, 10, [30, 30, 30, 255]);
        circle(&mut img, 110, 100, 10, [30, 30, 30, 255]);
        let params = Params {
            min_d: 2.0,
            ..Default::default()
        };
        let result = analyze(&img, &params).expect("analysis");
        assert!(
            result.split_count >= 1,
            "split_count={}",
            result.split_count
        );
        assert!(result.blobs.len() >= 2);
        assert!(result.blobs.iter().any(|blob| blob.estimated));
    }

    #[test]
    fn filters_too_small() {
        let mut img = white(100, 100);
        circle(&mut img, 50, 50, 1, [30, 30, 30, 255]);
        let result = analyze(&img, &Params::default()).expect("analysis");
        assert!(result.blobs.is_empty());
        assert!(result.counts.too_small >= 1);
    }

    #[test]
    fn channel_selection_works() {
        let mut img = RgbaImage::from_pixel(120, 120, Rgba([200, 100, 100, 255]));
        circle(&mut img, 60, 60, 12, [40, 100, 100, 255]);

        let red = analyze(
            &img,
            &Params {
                channel: Channel::Red,
                min_d: 2.0,
                ..Default::default()
            },
        )
        .expect("red channel");
        assert_eq!(red.blobs.len(), 1);

        let green = analyze(
            &img,
            &Params {
                channel: Channel::Green,
                ..Default::default()
            },
        );
        assert!(green.is_err());
    }

    #[test]
    fn low_contrast_is_an_error() {
        let img = RgbaImage::from_pixel(50, 50, Rgba([128, 128, 128, 255]));
        let error = analyze(&img, &Params::default()).unwrap_err();
        assert!(error.contains("Kontrast"));
    }

    #[test]
    fn demo_image_is_analyzable() {
        let img = crate::demo::demo_image();
        let result = analyze(&img, &Params::default()).expect("demo analysis");
        assert!(result.blobs.len() > 20, "only {} blobs", result.blobs.len());
    }

    #[test]
    fn measures_known_circle_geometry() {
        let mut img = white(240, 240);
        circle(&mut img, 120, 120, 20, [40, 40, 40, 255]);
        let result = analyze(
            &img,
            &Params {
                min_d: 10.0,
                ..Default::default()
            },
        )
        .expect("analysis");
        assert_eq!(result.blobs.len(), 1);
        let blob = &result.blobs[0];
        // A filled digital circle with r=20 has an area close to 1257 px².
        assert!((blob.d_eq - 40.0).abs() < 2.0, "d_eq={}", blob.d_eq);
        assert!(
            (blob.feret_max - 40.0).abs() < 3.0,
            "feret_max={}",
            blob.feret_max
        );
        assert!(
            (blob.feret_min - 40.0).abs() < 3.0,
            "feret_min={}",
            blob.feret_min
        );
        assert!((blob.aspect - 1.0).abs() < 0.2, "aspect={}", blob.aspect);
        let expected_perimeter = std::f32::consts::TAU * 20.0;
        assert!(
            (blob.perimeter - expected_perimeter).abs() / expected_perimeter < 0.15,
            "perimeter={}",
            blob.perimeter
        );
        assert!(blob.roundness > 0.75, "roundness={}", blob.roundness);
        assert!(blob.solidity > 0.9, "solidity={}", blob.solidity);
        // The circle is dark (40) on white (245).
        assert!(blob.mean_intensity < 100.0, "mean={}", blob.mean_intensity);
        assert!(blob.max_intensity < 100.0, "max={}", blob.max_intensity);
    }

    #[test]
    fn uses_raw_16bit_intensity() {
        let mut img = white(160, 160);
        circle(&mut img, 80, 80, 12, [30, 30, 30, 255]);
        let mut values = vec![200f32; 160 * 160];
        for y in 68..92 {
            for x in 68..92 {
                let dx = x as i32 - 80;
                let dy = y as i32 - 80;
                if dx * dx + dy * dy <= 144 {
                    values[y * 160 + x] = 12000.0;
                }
            }
        }
        let result = analyze_with_intensity(
            &img,
            Some(&values),
            &Params {
                min_d: 5.0,
                ..Default::default()
            },
        )
        .expect("analysis");
        assert_eq!(result.blobs.len(), 1);
        let blob = &result.blobs[0];
        assert!(
            (blob.mean_intensity - 12000.0).abs() < 60.0,
            "mean={}",
            blob.mean_intensity
        );
        assert!((blob.max_intensity - 12000.0).abs() < 60.0);
        assert!(blob.integrated_intensity > 500_000.0);
    }

    #[test]
    fn finds_circle_in_noise() {
        use rand::rngs::StdRng;
        use rand::{Rng, SeedableRng};
        let mut img = RgbaImage::from_pixel(220, 220, Rgba([210, 210, 210, 255]));
        let mut rng = StdRng::seed_from_u64(7);
        for pixel in img.pixels_mut() {
            let noise = rng.gen_range(-8..=8i16);
            let value = (210i16 + noise).clamp(0, 255) as u8;
            *pixel = Rgba([value, value, value, 255]);
        }
        circle(&mut img, 110, 110, 15, [50, 50, 50, 255]);
        let result = analyze(
            &img,
            &Params {
                min_d: 8.0,
                ..Default::default()
            },
        )
        .expect("analysis");
        assert_eq!(result.blobs.len(), 1, "blobs={}", result.blobs.len());
        assert!((result.blobs[0].d_eq - 30.0).abs() < 3.0);
    }

    #[test]
    fn watershed_splits_a_clump_into_real_regions() {
        let mut img = white(220, 220);
        circle(&mut img, 90, 110, 13, [30, 30, 30, 255]);
        circle(&mut img, 112, 110, 13, [30, 30, 30, 255]);
        let result = analyze(
            &img,
            &Params {
                min_d: 5.0,
                min_round: 0.0,
                min_solidity: 0.0,
                ..Default::default()
            },
        )
        .expect("analysis");
        assert!(
            result.split_count >= 1,
            "split_count={}",
            result.split_count
        );
        assert!(result.blobs.len() >= 2);
        assert!(result.blobs.iter().any(|blob| blob.estimated));
        assert!(result.blobs.iter().all(|blob| blob.perimeter > 0.0));
    }

    #[test]
    fn fill_holes_can_be_switched_off_for_rings() {
        let mut img = white(120, 120);
        circle(&mut img, 60, 60, 20, [30, 30, 30, 255]);
        circle(&mut img, 60, 60, 10, [245, 245, 245, 255]);
        let base = Params {
            min_d: 3.0,
            min_round: 0.0,
            min_solidity: 0.0,
            split: false,
            flatten: false,
            exclude_border: false,
            ..Default::default()
        };
        let filled = analyze(&img, &base).expect("filled");
        let ring = analyze(
            &img,
            &Params {
                fill_holes: false,
                ..base.clone()
            },
        )
        .expect("ring");
        assert_eq!(filled.blobs.len(), 1);
        assert_eq!(ring.blobs.len(), 1);
        assert!(
            filled.blobs[0].area > ring.blobs[0].area * 1.25,
            "filled={} ring={}",
            filled.blobs[0].area,
            ring.blobs[0].area
        );
    }

    #[test]
    fn threshold_method_is_recorded_and_used() {
        let mut img = white(160, 160);
        circle(&mut img, 80, 80, 18, [30, 30, 30, 255]);
        let result = analyze(
            &img,
            &Params {
                threshold_method: crate::threshold::Method::Triangle,
                min_d: 3.0,
                ..Default::default()
            },
        )
        .expect("triangle analysis");
        assert_eq!(result.threshold_method, crate::threshold::Method::Triangle);
        assert!(result.threshold > 0.0 && result.threshold < 255.0);
        assert!((result.threshold - result.threshold_triangle).abs() < 0.01);
        assert!(result.threshold_otsu > 0.0 && result.threshold_otsu < 255.0);
    }

    #[test]
    fn roi_edge_marks_partial_objects_as_border() {
        let mut img = white(100, 100);
        circle(&mut img, 95, 50, 12, [30, 30, 30, 255]);
        let mut roi = vec![0u8; 100 * 100];
        for y in 0..100 {
            for x in 0..90 {
                roi[y * 100 + x] = 1;
            }
        }
        let params = Params {
            min_d: 2.0,
            exclude_border: true,
            ..Default::default()
        };
        let result = analyze_with_roi(&img, None, &params, &roi).expect("roi");
        assert!(result.blobs.is_empty(), "partial object was kept");
        assert!(result.counts.border >= 1);
    }

    #[test]
    fn automatic_polarity_warns_on_a_near_tie() {
        let img = RgbaImage::from_fn(256, 80, |x, _| {
            let value = x as u8;
            Rgba([value, value, value, 255])
        });
        let result = analyze(
            &img,
            &Params {
                flatten: false,
                ..Default::default()
            },
        )
        .expect("analysis");
        assert!(result.polarity_warning.is_some());
    }

    #[test]
    fn empty_image_is_an_error() {
        let img = RgbaImage::new(0, 0);
        assert!(analyze(&img, &Params::default()).is_err());
    }

    #[test]
    fn tiled_analysis_is_identical_to_the_full_image() {
        let mut img = white(512, 384);
        for (x, y, r) in [
            (70, 60, 9),
            (180, 90, 14),
            (300, 70, 7),
            (420, 150, 18),
            (90, 280, 12),
            (260, 260, 20),
            (410, 310, 10),
        ] {
            circle(&mut img, x, y, r, [35, 35, 35, 255]);
        }
        let params = Params {
            min_d: 2.0,
            ..Default::default()
        };
        let full = analyze(&img, &params).expect("full");
        let tiled = analyze_tiled(&img, None, &params, 64).expect("tiled");
        assert_eq!(tiled.tiles, 6);
        assert_eq!(full.mask, tiled.mask);
        assert_eq!(full.threshold, tiled.threshold);
        assert_eq!(full.polarity, tiled.polarity);
        assert_eq!(full.split_count, tiled.split_count);
        assert_eq!(full.blobs.len(), tiled.blobs.len());
        for (a, b) in full.blobs.iter().zip(tiled.blobs.iter()) {
            assert_eq!(a.id, b.id);
            assert_eq!(a.area, b.area);
            assert_eq!(a.cx, b.cx);
            assert_eq!(a.cy, b.cy);
            assert_eq!(a.d_eq, b.d_eq);
            assert_eq!(a.roundness, b.roundness);
            assert_eq!(a.solidity, b.solidity);
            assert_eq!(a.estimated, b.estimated);
        }
    }

    #[test]
    fn touching_circles_are_counted_as_exactly_two() {
        let mut img = white(240, 200);
        circle(&mut img, 100, 100, 12, [30, 30, 30, 255]);
        circle(&mut img, 124, 100, 12, [30, 30, 30, 255]);
        let result = analyze(
            &img,
            &Params {
                min_d: 5.0,
                exclude_border: false,
                ..Default::default()
            },
        )
        .expect("analysis");
        assert_eq!(result.blobs.len(), 2, "blobs={}", result.blobs.len());
        assert!(result.blobs.iter().all(|blob| blob.neighbor_contact));
    }

    #[test]
    fn uneven_background_keeps_three_circles() {
        let mut img = RgbaImage::from_fn(320, 240, |x, y| {
            let value = (95.0 + x as f32 / 320.0 * 110.0 - y as f32 / 240.0 * 30.0)
                .clamp(0.0, 255.0) as u8;
            Rgba([value, value, value, 255])
        });
        for (x, y) in [(70, 80), (160, 120), (250, 165)] {
            circle(&mut img, x, y, 13, [20, 20, 20, 255]);
        }
        let params = Params {
            min_d: 5.0,
            split: false,
            flatten: true,
            exclude_border: false,
            ..Default::default()
        };
        let result = analyze(&img, &params).expect("analysis");
        assert_eq!(result.blobs.len(), 3, "blobs={}", result.blobs.len());
        assert!(result.threshold_otsu > 0.0 && result.threshold_otsu < 255.0);
        assert!(result.threshold_triangle > 0.0 && result.threshold_triangle < 255.0);
    }

    #[test]
    fn blurred_image_warns_and_keeps_the_three_real_objects() {
        let mut img = white(320, 240);
        for (x, y) in [(70, 80), (160, 120), (250, 165)] {
            circle(&mut img, x, y, 13, [25, 25, 25, 255]);
        }
        let blurred = image::imageops::blur(&img, 3.0);
        let params = Params {
            min_d: 2.0,
            min_round: 0.0,
            min_solidity: 0.0,
            split: false,
            flatten: true,
            exclude_border: false,
            ..Default::default()
        };
        let result = analyze(&blurred, &params).expect("analysis");
        assert_eq!(result.blobs.len(), 3, "blobs={}", result.blobs.len());
        assert!(result.focus < 10.0, "focus={}", result.focus);
        assert!(result.sharpness_warning.is_some());
    }

    #[test]
    fn default_splitting_prefers_one_object_over_an_artificial_cut() {
        let mut img = white(240, 200);
        circle(&mut img, 100, 100, 18, [30, 30, 30, 255]);
        circle(&mut img, 124, 100, 18, [30, 30, 30, 255]);
        let base = Params {
            min_d: 5.0,
            exclude_border: false,
            split_sensitivity: 0.5,
            ..Default::default()
        };
        let safe = analyze(&img, &base).expect("safe analysis");
        assert_eq!(safe.blobs.len(), 1, "default should keep one uncertain object");
        let forced = analyze(
            &img,
            &Params {
                split_sensitivity: 1.0,
                ..base
            },
        )
        .expect("forced analysis");
        assert_eq!(forced.blobs.len(), 2, "high sensitivity should split");
    }

    #[test]
    fn one_object_in_a_large_image_is_found() {
        let mut img = white(1500, 1200);
        circle(&mut img, 750, 600, 25, [40, 40, 40, 255]);
        let result = analyze(
            &img,
            &Params {
                min_d: 10.0,
                ..Default::default()
            },
        )
        .expect("analysis");
        assert_eq!(result.blobs.len(), 1);
        assert!((result.blobs[0].d_eq - 50.0).abs() < 3.0);
    }
}
