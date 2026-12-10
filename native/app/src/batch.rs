//! Folder batch processing with progress, cancel and automatic subfolder groups.

use crate::protocol::Protocol;
use analizez_core::{
    analyze_with_intensity, image_stats, qc, read_metadata, Blob, Lang,
};
use image::RgbaImage;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub enum BatchEvent {
    Progress {
        done: usize,
        total: usize,
        name: String,
    },
    Finished(BatchSummary),
    Failed(String),
}

#[derive(Clone, Debug)]
pub struct BatchImage {
    pub name: String,
    pub path: PathBuf,
    pub grade: u8,
    pub grade_label: String,
    pub reason: String,
    pub objects: usize,
}

#[derive(Clone, Debug, Default)]
pub struct BatchSummary {
    pub images: usize,
    pub objects: usize,
    pub failed: Vec<String>,
    pub cancelled: bool,
    pub items: Vec<BatchImage>,
}

pub struct BatchHandle {
    pub rx: Receiver<BatchEvent>,
    pub cancel: Arc<AtomicBool>,
    pub total: usize,
    pub done: usize,
    pub current: String,
    pub finished: bool,
}

impl BatchHandle {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn poll(&mut self) -> Option<BatchEvent> {
        let mut last = None;
        loop {
            match self.rx.try_recv() {
                Ok(event) => {
                    match &event {
                        BatchEvent::Progress { done, name, .. } => {
                            self.done = *done;
                            self.current = name.clone();
                        }
                        BatchEvent::Finished(_) | BatchEvent::Failed(_) => {
                            self.finished = true;
                        }
                    }
                    last = Some(event);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.finished = true;
                    break;
                }
            }
        }
        last
    }
}

/// One image with the group derived from its relative folder.
#[derive(Clone, Debug)]
pub(crate) struct BatchFile {
    pub path: PathBuf,
    pub group: String,
}

/// Recursively collect image files. Files directly in the root get
/// `default_group`; each subfolder becomes a group named by its relative path.
pub(crate) fn collect_images(root: &Path, default_group: &str) -> Result<Vec<BatchFile>, String> {
    if !root.is_dir() {
        return Err("Ordner nicht lesbar: kein Ordner.".to_string());
    }
    let mut files = Vec::new();
    collect_into(root, root, default_group, &mut files)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

fn collect_into(
    current: &Path,
    root: &Path,
    default_group: &str,
    files: &mut Vec<BatchFile>,
) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(current)
        .map_err(|error| format!("Ordner nicht lesbar: {error}"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_into(&path, root, default_group, files)?;
        } else if is_image(&path) {
            files.push(BatchFile {
                group: group_for(&path, root, default_group),
                path,
            });
        }
    }
    Ok(())
}

fn is_image(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| {
                matches!(
                    value.to_ascii_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "tif" | "tiff" | "webp"
                )
            })
            .unwrap_or(false)
}

fn group_for(path: &Path, root: &Path, default_group: &str) -> String {
    let parent = path.parent().unwrap_or(root);
    let relative = parent.strip_prefix(root).unwrap_or(Path::new(""));
    if relative.as_os_str().is_empty() {
        return default_group.to_string();
    }
    relative
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("/")
}

/// Resolve the scale for every file and reject a folder with mixed scales.
/// Missing metadata falls back to the protocol scale. Any mix of missing and
/// known scales is also rejected, because one part would be measured in pixels.
pub(crate) fn ensure_uniform_scale(
    files: &[BatchFile],
    fallback: Option<f32>,
    lang: Lang,
) -> Result<(), String> {
    let mut known: Vec<f32> = Vec::new();
    let mut missing = false;
    for file in files {
        let metadata = read_metadata(&file.path);
        let scale = metadata
            .candidates
            .iter()
            .find(|candidate| candidate.high_confidence)
            .map(|candidate| candidate.um_per_px)
            .or(fallback);
        match scale.filter(|value| *value > 0.0) {
            Some(value) => known.push(value),
            None => missing = true,
        }
    }
    if scales_are_mixed(&known, missing) {
        return Err(mixed_scale_message(lang));
    }
    Ok(())
}

fn scales_are_mixed(known: &[f32], missing: bool) -> bool {
    if known.is_empty() {
        return false;
    }
    if missing {
        return true;
    }
    let min = known.iter().copied().fold(f32::INFINITY, f32::min);
    let max = known.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    (max - min) / min.max(1e-9) > 0.005
}

fn mixed_scale_message(lang: Lang) -> String {
    if lang == Lang::En {
        "The folder contains different scales. Analyse the groups separately or set the same scale for all images.".to_string()
    } else {
        "Im Ordner liegen verschiedene Maßstäbe. Werten Sie die Gruppen getrennt aus oder setzen Sie für alle Bilder denselben Maßstab.".to_string()
    }
}

pub fn start(folder: &Path, protocol: Protocol, lang: Lang) -> Result<BatchHandle, String> {
    let files = collect_images(folder, &protocol.group)?;
    if files.is_empty() {
        return Err("Keine Bilddateien im Ordner gefunden.".to_string());
    }
    ensure_uniform_scale(&files, protocol.scale_um_per_px, lang)?;

    let total = files.len();
    let cancel = Arc::new(AtomicBool::new(false));
    let (tx, rx) = std::sync::mpsc::channel();
    let thread_cancel = cancel.clone();
    let folder_owned = folder.to_path_buf();

    std::thread::spawn(move || {
        let summary = run(files, &folder_owned, protocol, lang, &thread_cancel, &tx);
        match summary {
            Ok(summary) => {
                let _ = tx.send(BatchEvent::Finished(summary));
            }
            Err(error) => {
                let _ = tx.send(BatchEvent::Failed(error));
            }
        }
    });

    Ok(BatchHandle {
        rx,
        cancel,
        total,
        done: 0,
        current: String::new(),
        finished: false,
    })
}

#[derive(Default)]
struct GroupAccum {
    images: usize,
    objects: usize,
    diameter: f64,
    feret_min: f64,
    feret_max: f64,
    perimeter: f64,
    area: f64,
    roundness: f64,
    solidity: f64,
    intensity: f64,
    coverage: f64,
}

fn run(
    files: Vec<BatchFile>,
    folder: &Path,
    protocol: Protocol,
    lang: Lang,
    cancel: &AtomicBool,
    tx: &Sender<BatchEvent>,
) -> Result<BatchSummary, String> {
    let mut summary = BatchSummary::default();
    let mut groups: BTreeMap<String, GroupAccum> = BTreeMap::new();
    let mut object_rows = String::from(if lang == Lang::En {
        "\u{FEFF}Image;Group;No;X;Y;Diameter;Feret_min;Feret_max;Perimeter;Area;Roundness;Solidity;Aspect;Mean;Maximum;Integrated;Estimated\r\n"
    } else {
        "\u{FEFF}Bild;Gruppe;Nr;X;Y;Durchmesser;Feret_min;Feret_max;Umfang;Flaeche;Rundheit;Soliditaet;Seitenverhaeltnis;Mittelwert;Maximum;Integriert;Schaetzung\r\n"
    });
    let mut image_rows = String::from(if lang == Lang::En {
        "\u{FEFF}Image;Group;Count;Mean;Median;SD;CV_percent;D10;D50;D90;Coverage_percent;Density_per_mm2;Scale_um_px;Scale_source;QC;Focus;Saturation_percent;Border_objects\r\n"
    } else {
        "\u{FEFF}Bild;Gruppe;Anzahl;Mittelwert;Median;SD;CV_Prozent;D10;D50;D90;Bedeckung_Prozent;Dichte_pro_mm2;Massstab_um_px;Massstab_Quelle;QC;Fokus;Saettigung_Prozent;Randobjekte\r\n"
    });

    for (index, file) in files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            summary.cancelled = true;
            break;
        }
        let file_name = file
            .path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Bild")
            .to_string();
        let name = if protocol.blind {
            analizez_core::blind::label(index)
        } else {
            file_name.clone()
        };
        let _ = tx.send(BatchEvent::Progress {
            done: index,
            total: files.len(),
            name: name.clone(),
        });

        let loaded = match load(&file.path) {
            Ok(value) => value,
            Err(error) => {
                summary.failed.push(format!("{name}: {error}"));
                continue;
            }
        };
        let (image, intensity) = loaded;
        let metadata = read_metadata(&file.path);
        let (scale, scale_source) = metadata
            .candidates
            .iter()
            .find(|candidate| candidate.high_confidence)
            .map(|candidate| (Some(candidate.um_per_px), candidate.source.clone()))
            .unwrap_or((
                protocol.scale_um_per_px,
                if protocol.scale_source.is_empty() {
                    "Protokoll".to_string()
                } else {
                    protocol.scale_source.clone()
                },
            ));
        let factor = scale.unwrap_or(1.0);
        let result = match analyze_with_intensity(&image, intensity.as_deref(), &protocol.params) {
            Ok(result) => result,
            Err(error) => {
                summary.failed.push(format!("{name}: {error}"));
                continue;
            }
        };
        let stats = image_stats(&result.blobs, result.width, result.height, scale);
        let quality = qc(&image, &result.blobs, scale.is_some());
        summary.images += 1;
        summary.objects += result.blobs.len();
        let group_name = file.group.clone();
        let accum = groups.entry(group_name.clone()).or_default();
        accum.images += 1;
        accum.objects += result.blobs.len();
        accum.coverage += stats.coverage_percent as f64;
        for blob in &result.blobs {
            accum.diameter += (blob.d_eq * factor) as f64;
            accum.feret_min += (blob.feret_min * factor) as f64;
            accum.feret_max += (blob.feret_max * factor) as f64;
            accum.perimeter += (blob.perimeter * factor) as f64;
            accum.area += (blob.area * factor * factor) as f64;
            accum.roundness += blob.roundness as f64;
            accum.solidity += blob.solidity as f64;
            accum.intensity += blob.mean_intensity as f64;
        }

        let reason = if quality.flags.is_empty() {
            analizez_core::i18n::qc_flag(lang, "keine Warnung")
        } else {
            quality
                .flags
                .iter()
                .map(|flag| analizez_core::i18n::qc_flag(lang, flag))
                .collect::<Vec<_>>()
                .join("; ")
        };
        summary.items.push(BatchImage {
            name: name.clone(),
            path: file.path.clone(),
            grade: quality.grade,
            grade_label: analizez_core::i18n::grade(lang, quality.grade).to_string(),
            reason: reason.clone(),
            objects: result.blobs.len(),
        });

        image_rows.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
            csv(&name),
            csv(&group_name),
            stats.count,
            num(stats.mean_d, 3),
            num(stats.median_d, 3),
            num(stats.sd_d, 3),
            num(stats.cv_percent, 2),
            num(stats.d10, 3),
            num(stats.d50, 3),
            num(stats.d90, 3),
            num(stats.coverage_percent, 2),
            num(stats.density_per_mm2, 1),
            scale.map(|value| num(value, 5)).unwrap_or_default(),
            csv(&scale_source),
            analizez_core::i18n::grade(lang, quality.grade),
            num(quality.focus, 1),
            num(quality.saturated_percent, 2),
            quality.border_objects,
        ));
        for blob in &result.blobs {
            object_rows.push_str(&blob_row(&name, blob, factor, &group_name));
        }
    }

    if !summary.cancelled {
        std::fs::write(folder.join("analizez_objekte.csv"), object_rows)
            .map_err(|error| format!("CSV schreiben fehlgeschlagen: {error}"))?;
        std::fs::write(folder.join("analizez_bilder.csv"), image_rows)
            .map_err(|error| format!("CSV schreiben fehlgeschlagen: {error}"))?;
        std::fs::write(folder.join("analizez_gruppen.csv"), group_csv(lang, &groups))
            .map_err(|error| format!("CSV schreiben fehlgeschlagen: {error}"))?;
    }
    let _ = tx.send(BatchEvent::Progress {
        done: files.len(),
        total: files.len(),
        name: String::new(),
    });
    Ok(summary)
}

fn group_csv(lang: Lang, groups: &BTreeMap<String, GroupAccum>) -> String {
    let mut out = String::from(if lang == Lang::En {
        "\u{FEFF}Group;Images;Objects;Mean_Diameter_um;Mean_Feret_min_um;Mean_Feret_max_um;Mean_Perimeter_um;Mean_Area_um2;Mean_Roundness;Mean_Solidity;Mean_Intensity;Mean_Coverage_percent\r\n"
    } else {
        "\u{FEFF}Gruppe;Bilder;Objekte;Mittelwert_Durchmesser_um;Mittelwert_Feret_min_um;Mittelwert_Feret_max_um;Mittelwert_Umfang_um;Mittelwert_Flaeche_um2;Mittelwert_Rundheit;Mittelwert_Soliditaet;Mittelwert_Mittelwert_Intensitaet;Mittelwert_Bedeckung_Prozent\r\n"
    });
    for (group, values) in groups {
        let objects = values.objects.max(1) as f64;
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
            csv(group),
            values.images,
            values.objects,
            fmt(values.diameter / objects, 3),
            fmt(values.feret_min / objects, 3),
            fmt(values.feret_max / objects, 3),
            fmt(values.perimeter / objects, 3),
            fmt(values.area / objects, 1),
            fmt(values.roundness / objects, 3),
            fmt(values.solidity / objects, 3),
            fmt(values.intensity / objects, 2),
            fmt(values.coverage / values.images.max(1) as f64, 2),
        ));
    }
    out
}

fn fmt(value: f64, digits: usize) -> String {
    if value.is_finite() {
        format!("{value:.digits$}").replace('.', ",")
    } else {
        String::new()
    }
}

fn load(path: &Path) -> Result<(RgbaImage, Option<Vec<f32>>), String> {
    let dynamic = image::open(path).map_err(|error| format!("Bild nicht lesbar: {error}"))?;
    let intensity = match &dynamic {
        image::DynamicImage::ImageLuma16(buffer) => {
            Some(buffer.pixels().map(|pixel| pixel.0[0] as f32).collect())
        }
        image::DynamicImage::ImageLuma8(buffer) => {
            Some(buffer.pixels().map(|pixel| pixel.0[0] as f32).collect())
        }
        _ => None,
    };
    Ok((dynamic.to_rgba8(), intensity))
}

fn blob_row(name: &str, blob: &Blob, factor: f32, group: &str) -> String {
    format!(
        "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
        csv(name),
        csv(group),
        blob.id,
        num(blob.cx * factor, 2),
        num(blob.cy * factor, 2),
        num(blob.d_eq * factor, 3),
        num(blob.feret_min * factor, 3),
        num(blob.feret_max * factor, 3),
        num(blob.perimeter * factor, 3),
        num(blob.area * factor * factor, 1),
        num(blob.roundness, 3),
        num(blob.solidity, 3),
        num(blob.aspect, 3),
        num(blob.mean_intensity, 2),
        num(blob.max_intensity, 2),
        num(blob.integrated_intensity, 1),
        if blob.estimated { 1 } else { 0 },
    )
}

fn num(value: f32, digits: usize) -> String {
    if value.is_finite() {
        format!("{value:.digits$}").replace('.', ",")
    } else {
        String::new()
    }
}

fn csv(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "analizez-batch-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_demo(folder: &Path, name: &str) {
        std::fs::create_dir_all(folder).unwrap();
        analizez_core::demo_image()
            .save(folder.join(name))
            .unwrap();
    }

    #[test]
    fn recursive_collection_uses_relative_folder_as_group() {
        let root = temp_root("groups");
        write_demo(&root, "root.png");
        write_demo(&root.join("A"), "a.png");
        write_demo(&root.join("B").join("B2"), "b.png");
        let files = collect_images(&root, "Kontrolle").unwrap();
        assert_eq!(files.len(), 3);
        let names: Vec<_> = files
            .iter()
            .map(|file| {
                (
                    file.path
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .to_string(),
                    file.group.clone(),
                )
            })
            .collect();
        assert!(names.contains(&("root.png".to_string(), "Kontrolle".to_string())));
        assert!(names.contains(&("a.png".to_string(), "A".to_string())));
        assert!(names.contains(&("b.png".to_string(), "B/B2".to_string())));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn group_csv_is_written_for_two_subfolders() {
        let root = temp_root("summary");
        write_demo(&root.join("A"), "a.png");
        write_demo(&root.join("B"), "b.png");
        let files = collect_images(&root, "A").unwrap();
        let protocol = Protocol::new(analizez_core::Params::default());
        let (tx, _rx) = std::sync::mpsc::channel();
        let summary = run(
            files,
            &root,
            protocol,
            Lang::De,
            &AtomicBool::new(false),
            &tx,
        )
        .unwrap();
        assert_eq!(summary.images, 2);
        let images = std::fs::read_to_string(root.join("analizez_bilder.csv")).unwrap();
        assert!(images.contains("\"A\""));
        assert!(images.contains("\"B\""));
        let objects = std::fs::read_to_string(root.join("analizez_objekte.csv")).unwrap();
        assert!(objects.contains("\"A\""));
        assert!(objects.contains("\"B\""));
        let groups = std::fs::read_to_string(root.join("analizez_gruppen.csv")).unwrap();
        let lines: Vec<_> = groups.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[1].starts_with("\"A\";1;"));
        assert!(lines[2].starts_with("\"B\";1;"));
        assert!(groups.contains("Mittelwert_Durchmesser_um"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn mixed_scales_are_rejected_with_advice() {
        assert!(scales_are_mixed(&[0.45, 0.50], false));
        assert!(scales_are_mixed(&[0.45, 0.455], false));
        assert!(!scales_are_mixed(&[0.45, 0.4501], false));
        assert!(!scales_are_mixed(&[], false));
        assert!(scales_are_mixed(&[0.45], true));
        assert!(!scales_are_mixed(&[], true));
        let message = mixed_scale_message(Lang::De);
        assert!(message.contains("verschiedene Maßstäbe"));
        assert!(message.contains("getrennt"));
        assert!(message.contains("denselben Maßstab"));
        assert_eq!(
            mixed_scale_message(Lang::En),
            "The folder contains different scales. Analyse the groups separately or set the same scale for all images."
        );
    }

    #[test]
    fn uniform_scale_accepts_equal_and_missing() {
        let root = temp_root("scale");
        write_demo(&root.join("A"), "a.png");
        write_demo(&root.join("B"), "b.png");
        let files = collect_images(&root, "A").unwrap();
        assert!(ensure_uniform_scale(&files, Some(0.45), Lang::De).is_ok());
        assert!(ensure_uniform_scale(&files, None, Lang::De).is_ok());
        let _ = std::fs::remove_dir_all(root);
    }
}
