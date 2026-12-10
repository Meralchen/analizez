//! The “KI” tab: label candidates, export data, and train a small classifier.

use analizez_core::classifier::{self, LogisticModel, Sample, TrainReport};
use analizez_core::{AnalysisResult, Blob, Lang};
use eframe::egui;
use image::RgbaImage;

pub struct AiPanel {
    pub active: bool,
    pub threshold: f32,
    pub samples: Vec<Sample>,
    pub model: Option<LogisticModel>,
    pub report: Option<TrainReport>,
    pub status: String,
}

impl AiPanel {
    pub fn new() -> Self {
        let dir = data_dir();
        let samples: Vec<Sample> = dir
            .as_ref()
            .and_then(|directory| std::fs::read_to_string(directory.join("labels.json")).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let model = dir
            .as_ref()
            .and_then(|directory| LogisticModel::load(&directory.join("model.json")).ok());

        let status = if model.is_some() {
            crate::text::t("Modell geladen. Markiere weitere Beispiele oder prüfe die Genauigkeit.")
                .to_string()
        } else if samples.is_empty() {
            crate::text::t("Noch keine Markierungen. Klicke im Bild auf einen Kandidaten.")
                .to_string()
        } else {
            tf!(
                "{} Markierungen geladen.",
                "{} labels loaded.",
                samples.len()
            )
        };

        Self {
            active: false,
            threshold: 0.5,
            samples,
            model,
            report: None,
            status,
        }
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        image_name: &str,
        image: &RgbaImage,
        result: &AnalysisResult,
        selected: &mut Option<usize>,
    ) {
        ui.set_min_width(260.0);
        ui.heading(crate::text::t("KI-Training"));
        ui.label(
            egui::RichText::new(crate::text::t(
                "Kandidaten bewerten. Das Modell markiert nur Kandidaten; die Messung bleibt klassisch.",
            ))
            .small(),
        );
        ui.separator();

        let selected_blob = selected
            .as_ref()
            .and_then(|id| result.blobs.iter().find(|blob| blob.id == *id));

        if let Some(blob) = selected_blob {
            let current_kind: Option<String> = self
                .matching_sample(image_name, image, blob)
                .map(|sample| sample.kind.clone());
            let mut chosen: Option<&'static str> = None;

            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.label(
                    egui::RichText::new(tf!("Kandidat Nr. {}", "Candidate No. {}", blob.id))
                        .strong(),
                );
                ui.label(tf!(
                    "Ø {:.1} px · Rundheit {:.2}{}",
                    "Ø {:.1} px · roundness {:.2}{}",
                    blob.d_eq,
                    blob.roundness,
                    if blob.estimated {
                        crate::text::t(" · geschätzt")
                    } else {
                        ""
                    }
                ));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for kind in ["Tröpfchen", "kein Tröpfchen", "Kern", "Artefakt"] {
                        let is_current = current_kind.as_deref() == Some(kind);
                        if ui
                            .selectable_label(is_current, crate::text::t(kind))
                            .clicked()
                        {
                            chosen = Some(kind);
                        }
                    }
                });
            });

            if let Some(kind) = chosen {
                self.label(kind, image_name, image, blob);
            }
        } else {
            ui.label(crate::text::t(
                "Klicke im Bild auf ein Kügelchen, um es zu bewerten.",
            ));
        }

        ui.add_space(8.0);
        let positives = self.samples.iter().filter(|sample| sample.label).count();
        let negatives = self.samples.len().saturating_sub(positives);
        ui.label(tf!(
            "Markiert: {} Tröpfchen · {} andere",
            "Labelled: {} droplets · {} other",
            positives,
            negatives
        ));
        ui.label(
            egui::RichText::new(crate::text::t(
                "Für die Prüfung müssen die Beispiele aus mindestens zwei Bildern kommen.",
            ))
            .small(),
        );

        let image_count = self
            .samples
            .iter()
            .map(|sample| sample.image.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let can_train = positives >= 6 && negatives >= 6 && image_count >= 2;
        if ui
            .add_enabled(
                can_train,
                egui::Button::new(crate::text::t("Modell trainieren")),
            )
            .clicked()
        {
            self.train();
        }

        if let Some(report) = &self.report {
            ui.label(tf!(
                "Genauigkeit: {:.0} % (Training {:.0} %)",
                "Accuracy: {:.0} % (training {:.0} %)",
                report.accuracy * 100.0,
                report.train_accuracy * 100.0
            ));
            ui.label(
                egui::RichText::new(tf!(
                    "Prüfbilder: {} Tröpfchen, {} andere",
                    "Test images: {} droplets, {} other",
                    report.test_positives,
                    report.test_negatives
                ))
                .small(),
            );
        }

        ui.add_space(6.0);
        let has_model = self.model.is_some();
        ui.add_enabled(
            has_model,
            egui::Checkbox::new(&mut self.active, crate::text::t("Modell aktiv")),
        );
        if has_model {
            ui.add(
                egui::Slider::new(&mut self.threshold, 0.05..=0.95)
                    .text(crate::text::t("Sicherheit")),
            );
        } else {
            ui.label(egui::RichText::new(crate::text::t("Noch kein Modell trainiert.")).small());
        }

        ui.add_space(6.0);
        if ui
            .add_enabled(
                !self.samples.is_empty(),
                egui::Button::new(crate::text::t("Daten als CSV exportieren")),
            )
            .clicked()
        {
            self.export_csv();
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    has_model,
                    egui::Button::new(crate::text::t("Modell speichern")),
                )
                .clicked()
            {
                self.save_model();
            }
            if ui.button(crate::text::t("Modell laden")).clicked() {
                self.load_model();
            }
        });

        ui.add_space(8.0);
        ui.label(egui::RichText::new(self.status.as_str()).small());
    }

    /// One probability per blob, aligned with `result.blobs`. Without a model
    /// every candidate gets 1.0, so the Analyse tab shows the classical result.
    pub fn scores(&self, image: &RgbaImage, result: &AnalysisResult) -> Vec<f32> {
        match &self.model {
            None => vec![1.0; result.blobs.len()],
            Some(model) => result
                .blobs
                .iter()
                .map(|blob| model.predict(&classifier::features(image, blob)))
                .collect(),
        }
    }

    fn matching_sample(&self, image_name: &str, image: &RgbaImage, blob: &Blob) -> Option<&Sample> {
        let features = classifier::features(image, blob);
        self.samples
            .iter()
            .find(|sample| same_candidate(sample, image_name, &features))
    }

    fn label(&mut self, kind: &str, image_name: &str, image: &RgbaImage, blob: &Blob) {
        let features = classifier::features(image, blob);
        self.samples
            .retain(|sample| !same_candidate(sample, image_name, &features));
        self.samples.push(Sample {
            features,
            label: kind == "Tröpfchen",
            image: image_name.to_string(),
            kind: kind.to_string(),
        });
        self.report = None;
        self.active = false;

        let positives = self.samples.iter().filter(|sample| sample.label).count();
        let negatives = self.samples.len().saturating_sub(positives);
        self.status = tf!(
            "Markiert: {} · {} Tröpfchen, {} andere. Modell neu trainieren.",
            "Labelled: {} · {} droplets, {} other. Train the model again.",
            crate::text::t(match kind {
                "Tröpfchen" => "Tröpfchen",
                "kein Tröpfchen" => "kein Tröpfchen",
                "Kern" => "Kern",
                _ => "Artefakt",
            }),
            positives,
            negatives
        );
        if let Err(error) = self.persist_samples() {
            self.status = crate::text::error(&format!(
                "{} Speichern fehlgeschlagen: {error}",
                self.status
            ));
        }
    }

    fn train(&mut self) {
        match classifier::train(&self.samples) {
            Ok(report) => {
                self.model = Some(report.model.clone());
                self.report = Some(report);
                if let Err(error) = self.persist_model() {
                    self.status = tf!(
                        "Modell trainiert, aber nicht gespeichert: {error}",
                        "Model trained but not saved: {error}"
                    );
                } else if let Some(report) = &self.report {
                    self.status = tf!(
                        "Modell trainiert: {:.0} % Genauigkeit. Aktiviere es für den Filter.",
                        "Model trained: {:.0} % accuracy. Activate it for the filter.",
                        report.accuracy * 100.0
                    );
                }
            }
            Err(error) => self.status = crate::text::error(&error),
        }
    }

    fn export_csv(&mut self) {
        let lang = crate::text::lang();
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(if lang == Lang::En {
                "analizez_ai_data.csv"
            } else {
                "analizez_ki_daten.csv"
            })
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            self.status = crate::text::t("Export abgebrochen.").to_string();
            return;
        };

        let mut lines = vec![if lang == Lang::En {
            "Image;Class;Label;Area;Diameter;Roundness;Solidity;Edge;Mean;Spread;Ring contrast"
                .to_string()
        } else {
            "Bild;Klasse;Label;Flaeche;Durchmesser;Rundheit;Soliditaet;Rand;Mittelwert;Streuung;Ringkontrast".to_string()
        }];
        for sample in &self.samples {
            let mut fields = vec![
                sample.image.clone(),
                analizez_core::i18n::tr(
                    lang,
                    match sample.kind.as_str() {
                        "Tröpfchen" => "Tröpfchen",
                        "kein Tröpfchen" => "kein Tröpfchen",
                        "Kern" => "Kern",
                        _ => "Artefakt",
                    },
                )
                .to_string(),
                if sample.label { "1" } else { "0" }.to_string(),
            ];
            for value in sample.features {
                fields.push(format_decimal(value));
            }
            lines.push(fields.join(";"));
        }

        let text = format!("\u{feff}{}", lines.join("\r\n"));
        match std::fs::write(&path, text) {
            Ok(()) => self.status = tf!("CSV gespeichert: {}", "CSV saved: {}", path.display()),
            Err(error) => {
                self.status = tf!("CSV nicht gespeichert: {error}", "CSV not saved: {error}")
            }
        }
    }

    fn save_model(&mut self) {
        match self.persist_model() {
            Ok(()) => self.status = crate::text::t("Modell gespeichert.").to_string(),
            Err(error) => self.status = crate::text::error(&error),
        }
    }

    fn load_model(&mut self) {
        let Some(directory) = data_dir() else {
            self.status = crate::text::t("Kein Datenordner gefunden.").to_string();
            return;
        };
        match LogisticModel::load(&directory.join("model.json")) {
            Ok(model) => {
                self.model = Some(model);
                self.report = None;
                self.active = false;
                self.status = tf!(
                    "Modell geladen. Genauigkeit unbekannt; bitte neu prüfen.",
                    "Model loaded. Accuracy unknown; please check again."
                )
                .to_string();
            }
            Err(error) => {
                self.status = tf!("Modell nicht geladen: {error}", "Model not loaded: {error}")
            }
        }
    }

    fn persist_samples(&self) -> Result<(), String> {
        let directory = data_dir().ok_or_else(|| "Kein Datenordner gefunden.".to_string())?;
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let json =
            serde_json::to_string_pretty(&self.samples).map_err(|error| error.to_string())?;
        std::fs::write(directory.join("labels.json"), json).map_err(|error| error.to_string())
    }

    fn persist_model(&self) -> Result<(), String> {
        let directory = data_dir().ok_or_else(|| "Kein Datenordner gefunden.".to_string())?;
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let model = self
            .model
            .as_ref()
            .ok_or_else(|| "Noch kein Modell trainiert.".to_string())?;
        model.save(&directory.join("model.json"))
    }
}

impl Default for AiPanel {
    fn default() -> Self {
        Self::new()
    }
}

fn data_dir() -> Option<std::path::PathBuf> {
    dirs::data_dir().map(|directory| directory.join("analizez"))
}

fn same_candidate(sample: &Sample, image_name: &str, features: &[f32; 8]) -> bool {
    sample.image == image_name
        && (sample.features[0] - features[0]).abs() < 0.5
        && (sample.features[1] - features[1]).abs() < 0.5
        && (sample.features[5] - features[5]).abs() < 0.01
}

fn format_decimal(value: f32) -> String {
    format!("{value:.3}").replace('.', ",")
}
