//! Folder batch processing with progress and cancel.

use crate::protocol::Protocol;
use analizez_core::{
    analyze_with_intensity, image_stats, qc, read_metadata, Blob, Lang,
};
use image::RgbaImage;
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

pub fn start(folder: &Path, protocol: Protocol, lang: Lang) -> Result<BatchHandle, String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .map_err(|error| format!("Ordner nicht lesbar: {error}"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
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
        })
        .collect();
    files.sort();
    if files.is_empty() {
        return Err("Keine Bilddateien im Ordner gefunden.".to_string());
    }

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

fn run(
    files: Vec<PathBuf>,
    folder: &Path,
    protocol: Protocol,
    lang: Lang,
    cancel: &AtomicBool,
    tx: &Sender<BatchEvent>,
) -> Result<BatchSummary, String> {
    let _ = folder;
    let mut summary = BatchSummary::default();
    let mut object_rows = String::from(if lang == Lang::En {
        "\u{FEFF}Image;No;X;Y;Diameter;Feret_min;Feret_max;Perimeter;Area;Roundness;Solidity;Aspect;Mean;Maximum;Integrated;Group;Estimated\r\n"
    } else {
        "\u{FEFF}Bild;Nr;X;Y;Durchmesser;Feret_min;Feret_max;Umfang;Flaeche;Rundheit;Soliditaet;Seitenverhaeltnis;Mittelwert;Maximum;Integriert;Gruppe;Schaetzung\r\n"
    });
    let mut image_rows = String::from(if lang == Lang::En {
        "\u{FEFF}Image;Group;Count;Mean;Median;SD;CV_percent;D10;D50;D90;Coverage_percent;Density_per_mm2;Scale_um_px;Scale_source;QC;Focus;Saturation_percent;Border_objects\r\n"
    } else {
        "\u{FEFF}Bild;Gruppe;Anzahl;Mittelwert;Median;SD;CV_Prozent;D10;D50;D90;Bedeckung_Prozent;Dichte_pro_mm2;Massstab_um_px;Massstab_Quelle;QC;Fokus;Saettigung_Prozent;Randobjekte\r\n"
    });

    for (index, path) in files.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            summary.cancelled = true;
            break;
        }
        let file_name = path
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

        let loaded = match load(path) {
            Ok(value) => value,
            Err(error) => {
                summary.failed.push(format!("{name}: {error}"));
                continue;
            }
        };
        let (image, intensity) = loaded;
        let metadata = read_metadata(path);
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
            path: path.clone(),
            grade: quality.grade,
            grade_label: analizez_core::i18n::grade(lang, quality.grade).to_string(),
            reason: reason.clone(),
            objects: result.blobs.len(),
        });

        image_rows.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
            csv(&name),
            csv(&protocol.group),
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
            object_rows.push_str(&blob_row(&name, blob, factor));
        }
    }

    if !summary.cancelled {
        std::fs::write(folder.join("analizez_objekte.csv"), object_rows)
            .map_err(|error| format!("CSV schreiben fehlgeschlagen: {error}"))?;
        std::fs::write(folder.join("analizez_bilder.csv"), image_rows)
            .map_err(|error| format!("CSV schreiben fehlgeschlagen: {error}"))?;
    }
    let _ = tx.send(BatchEvent::Progress {
        done: files.len(),
        total: files.len(),
        name: String::new(),
    });
    Ok(summary)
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

fn blob_row(name: &str, blob: &Blob, factor: f32) -> String {
    format!(
        "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
        csv(name),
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
        blob.group,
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
