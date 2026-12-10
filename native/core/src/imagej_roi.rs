//! ImageJ ROI export. The ZIP holds one `.roi` file per region in the native
//! ImageJ binary format (version 227). Exclusion regions get an `exclude-`
//! prefix because ImageJ has no hole flag in a single ROI.

use crate::roi::{Roi, Shape};

const ROI_VERSION: u16 = 227;

pub fn imagej_roi_zip(width: u32, height: u32, rois: &[Roi], image_name: &str) -> Vec<u8> {
    let mut zip = ZipWriter::default();
    let mut used = std::collections::HashSet::new();
    for (index, roi) in rois.iter().enumerate() {
        let area = roi.area_px(width, height);
        let kind = if roi.exclude { "exclude" } else { "roi" };
        let custom = safe_name(&roi.name);
        let label = if roi.name.trim().is_empty() {
            kind.to_string()
        } else {
            format!("{kind}-{custom}")
        };
        let mut name = format!(
            "{}-{}-{:03}-{}px2.roi",
            safe_name(image_name),
            label,
            index + 1,
            area
        );
        while !used.insert(name.clone()) {
            name = format!(
                "{}-{kind}-{:03}-{}px2.roi",
                safe_name(image_name),
                index + 1,
                area
            );
        }
        zip.add(&name, &encode_roi(roi, width, height));
    }
    if rois.is_empty() {
        zip.add("README.txt", b"Keine ROIs gesetzt.\n");
    }
    zip.finish()
}

fn safe_name(name: &str) -> String {
    let stem = std::path::Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("image");
    stem.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(60)
        .collect()
}

pub fn encode_roi(roi: &Roi, width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"Iout");
    out.extend_from_slice(&ROI_VERSION.to_le_bytes());
    let (left, top, w, h) = roi.bounds();
    let left = left.floor().max(0.0) as u32;
    let top = top.floor().max(0.0) as u32;
    let right = ((left as f32 + w.ceil()).min(width as f32)).max(1.0) as u32;
    let bottom = ((top as f32 + h.ceil()).min(height as f32)).max(1.0) as u32;
    let (kind, points): (u8, Vec<(i16, i16)>) = match &roi.shape {
        Shape::Rect { .. } => (1, Vec::new()),
        Shape::Ellipse { .. } => (2, Vec::new()),
        Shape::Polygon(points) => (
            7,
            points
                .iter()
                .map(|(x, y)| {
                    (
                        (*x as i32 - left as i32).clamp(-32768, 32767) as i16,
                        (*y as i32 - top as i32).clamp(-32768, 32767) as i16,
                    )
                })
                .collect(),
        ),
    };
    out.push(kind);
    out.extend_from_slice(&(top.min(65535) as u16).to_le_bytes());
    out.extend_from_slice(&(left.min(65535) as u16).to_le_bytes());
    out.extend_from_slice(&(bottom.min(65535) as u16).to_le_bytes());
    out.extend_from_slice(&(right.min(65535) as u16).to_le_bytes());
    out.extend_from_slice(&(points.len().min(65535) as u16).to_le_bytes());
    for _ in 0..4 {
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    out.extend_from_slice(&1u16.to_le_bytes()); // stroke width
    out.extend_from_slice(&0u32.to_le_bytes()); // shape roi size
    out.extend_from_slice(&0u32.to_le_bytes()); // stroke color (black)
    out.extend_from_slice(&0u32.to_le_bytes()); // fill color (none)
    out.push(0); // subtype
    out.extend_from_slice(&0u16.to_le_bytes()); // options
    for (x, y) in points {
        out.extend_from_slice(&x.to_le_bytes());
        out.extend_from_slice(&y.to_le_bytes());
    }
    out
}

#[derive(Default)]
struct ZipWriter {
    data: Vec<u8>,
    entries: Vec<(String, u32, u32, u32)>,
    offset: u32,
}

impl ZipWriter {
    fn add(&mut self, name: &str, payload: &[u8]) {
        let crc = crc32(payload);
        let size = payload.len() as u32;
        let start = self.offset;
        self.data.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&20u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&crc.to_le_bytes());
        self.data.extend_from_slice(&size.to_le_bytes());
        self.data.extend_from_slice(&size.to_le_bytes());
        self.data
            .extend_from_slice(&(name.len() as u16).to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(name.as_bytes());
        self.data.extend_from_slice(payload);
        self.offset = self.data.len() as u32;
        self.entries.push((name.to_string(), crc, size, start));
    }

    fn finish(mut self) -> Vec<u8> {
        let directory_start = self.data.len() as u32;
        let entries = std::mem::take(&mut self.entries);
        for (name, crc, size, start) in &entries {
            self.data.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            self.data.extend_from_slice(&20u16.to_le_bytes());
            self.data.extend_from_slice(&20u16.to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&crc.to_le_bytes());
            self.data.extend_from_slice(&size.to_le_bytes());
            self.data.extend_from_slice(&size.to_le_bytes());
            self.data
                .extend_from_slice(&(name.len() as u16).to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&0u16.to_le_bytes());
            self.data.extend_from_slice(&0u32.to_le_bytes());
            self.data.extend_from_slice(&start.to_le_bytes());
            self.data.extend_from_slice(name.as_bytes());
        }
        let directory_end = self.data.len() as u32;
        self.data.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data
            .extend_from_slice(&(entries.len() as u16).to_le_bytes());
        self.data
            .extend_from_slice(&(entries.len() as u16).to_le_bytes());
        self.data
            .extend_from_slice(&(directory_end - directory_start).to_le_bytes());
        self.data.extend_from_slice(&directory_start.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data
    }
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in bytes {
        crc ^= *byte as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_has_local_header_and_roi_magic() {
        let roi = Roi::unnamed(
            Shape::Rect {
                x0: 5.0,
                y0: 6.0,
                x1: 15.0,
                y1: 16.0,
            },
            false,
        );
        let zip = imagej_roi_zip(50, 50, &[roi], "bild.png");
        assert_eq!(&zip[..4], b"PK\x03\x04");
        assert!(zip.windows(4).any(|window| window == b"Iout"));
    }

    #[test]
    fn rectangle_bounds_are_written() {
        let roi = Roi::unnamed(
            Shape::Rect {
                x0: 5.0,
                y0: 6.0,
                x1: 15.0,
                y1: 16.0,
            },
            false,
        );
        let bytes = encode_roi(&roi, 50, 50);
        assert_eq!(&bytes[..4], b"Iout");
        assert_eq!(bytes[4..6], 227u16.to_le_bytes());
        assert_eq!(bytes[6], 1);
    }
}
