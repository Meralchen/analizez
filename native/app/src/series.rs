//! Time-series analysis: measure every frame in a folder and track objects.
//!
//! Frames are loaded in natural name order with the normal importer, so 16-bit
//! TIFF frames keep their raw intensities. The result is a plain table that the
//! UI can show and export.

use analizez_core::{track, Params, Track};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub struct SeriesResult {
    pub frames: usize,
    pub tracks: Vec<Track>,
    pub failed: Vec<String>,
    pub folder: PathBuf,
}

impl SeriesResult {
    pub fn longest_track(&self) -> usize {
        self.tracks
            .iter()
            .map(|track| track.points.len())
            .max()
            .unwrap_or(0)
    }

    pub fn moving_tracks(&self) -> usize {
        self.tracks
            .iter()
            .filter(|track| track.displacement > 0.5)
            .count()
    }
}

pub fn image_files(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|value| value.to_str())
                .map(|value| {
                    matches!(
                        value.to_ascii_lowercase().as_str(),
                        "png" | "jpg" | "jpeg" | "webp" | "tif" | "tiff"
                    )
                })
                .unwrap_or(false)
        })
        .collect();
    files.sort_by(|a, b| natural_key(a).cmp(&natural_key(b)));
    files
}

/// Sort key that treats digit runs as numbers, so `frame2` comes before
/// `frame10`.
fn natural_key(path: &Path) -> (String, Vec<u64>, String) {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut prefix = String::new();
    let mut numbers = Vec::new();
    let mut current = String::new();
    for character in name.chars() {
        if character.is_ascii_digit() {
            current.push(character);
        } else {
            if !current.is_empty() {
                numbers.push(current.parse().unwrap_or(0));
                current.clear();
            }
            if numbers.is_empty() {
                prefix.push(character);
            }
        }
    }
    if !current.is_empty() {
        numbers.push(current.parse().unwrap_or(0));
    }
    (prefix, numbers, name)
}

pub fn analyze_folder(
    folder: &Path,
    params: &Params,
    scale_um_per_px: Option<f32>,
    frame_interval_s: f32,
    max_shift_px: f32,
) -> Result<SeriesResult, String> {
    let files = image_files(folder);
    if files.is_empty() {
        return Err("Keine Bilddateien im Ordner gefunden.".to_string());
    }
    let mut result = SeriesResult {
        folder: folder.to_path_buf(),
        ..Default::default()
    };
    let mut frames = Vec::new();
    for file in files {
        match crate::import::load(&file, 0) {
            Ok(loaded) => {
                let intensity = if params.channel == analizez_core::Channel::Luma {
                    loaded.intensity.as_deref()
                } else {
                    None
                };
                match analizez_core::analyze_with_intensity(&loaded.image, intensity, params) {
                    Ok(analysis) => {
                        frames.push(analysis.blobs);
                        result.frames += 1;
                    }
                    Err(error) => result.failed.push(format!(
                        "{}: {error}",
                        file.file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or("?")
                    )),
                }
            }
            Err(error) => result.failed.push(format!(
                "{}: {error}",
                file.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("?")
            )),
        }
    }
    if frames.is_empty() {
        return Err("Kein Frame konnte ausgewertet werden.".to_string());
    }
    result.tracks = track(
        &frames,
        max_shift_px,
        frame_interval_s,
        scale_um_per_px.unwrap_or(1.0),
    );
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    fn frame(path: &Path, cx: u32) {
        let mut image = RgbaImage::from_pixel(60, 40, Rgba([245, 245, 245, 255]));
        for y in 14..26 {
            for x in (cx - 5)..(cx + 5) {
                image.put_pixel(x, y, Rgba([20, 20, 20, 255]));
            }
        }
        image.save(path).expect("save frame");
    }

    #[test]
    fn natural_order_puts_frame2_before_frame10() {
        let a = PathBuf::from("/tmp/frame2.png");
        let b = PathBuf::from("/tmp/frame10.png");
        assert!(natural_key(&a) < natural_key(&b));
    }

    #[test]
    fn moving_droplet_is_tracked_across_frames() {
        let folder = std::env::temp_dir().join(format!("analizez-series-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        frame(&folder.join("frame1.png"), 15);
        frame(&folder.join("frame2.png"), 19);
        frame(&folder.join("frame3.png"), 23);
        let mut params = Params::default();
        params.min_d = 3.0;
        params.max_d = 30.0;
        params.exclude_border = false;
        params.split = false;
        params.flatten = false;
        let result = analyze_folder(&folder, &params, Some(0.5), 1.0, 10.0).expect("series");
        assert_eq!(result.frames, 3);
        assert!(result.tracks.iter().any(|track| track.points.len() == 3));
        let track = result
            .tracks
            .iter()
            .find(|track| track.points.len() == 3)
            .expect("track");
        assert!(
            track.displacement > 6.0,
            "displacement={}",
            track.displacement
        );
        assert!(track.speed_um_per_s > 0.0);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn empty_folder_is_an_error() {
        let folder = std::env::temp_dir().join(format!("analizez-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("folder");
        assert!(analyze_folder(&folder, &Params::default(), None, 1.0, 5.0).is_err());
        let _ = std::fs::remove_dir_all(&folder);
    }
}
