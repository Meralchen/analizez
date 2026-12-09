use crate::ai::AiPanel;
use crate::export;
use crate::image_view::ImageState;
use crate::update::UpdateChecker;
use analizez_core::{Blob, Channel, CloudStats, Params, Polarity};
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, RichText, ScrollArea, Sense, Ui};
use std::cmp::Ordering;
use std::path::Path;

pub(crate) const ALPHA: &str = include_str!("../../../VERSION");
pub(crate) fn alpha() -> &'static str {
    ALPHA.trim()
}
const THEME_KEY: &str = "analizez-theme";
const NOTE: &str = "analizez ist aus dem Fiji-Makro meiner Schwester entstanden. Ein Lichtmikroskop zeigt Fetttröpfchen und Partikel, keine einzelnen Moleküle. Alle Berechnungen laufen lokal, die Bilder bleiben auf diesem Gerät.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Analyse,
    Ki,
}

pub struct App {
    tab: Tab,
    dark: bool,
    applied_dark: bool,
    params: Params,
    image: Option<ImageState>,
    ai: AiPanel,
    status: String,
    scale_input: String,
    calib_length: String,
    min_size_text: String,
    max_size_text: String,
    show_mask: bool,
    show_cloud: bool,
    show_ids: bool,
    zoom: f32,
    update: UpdateChecker,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dark = cc
            .storage
            .and_then(|storage| storage.get_string(THEME_KEY))
            .map(|value| value == "dark")
            .unwrap_or(false);

        let mut app = Self {
            tab: Tab::Analyse,
            dark,
            applied_dark: false,
            params: Params::default(),
            image: None,
            ai: AiPanel::new(),
            status: "Bild laden, um zu starten.".to_string(),
            scale_input: String::new(),
            calib_length: String::new(),
            min_size_text: String::new(),
            max_size_text: String::new(),
            show_mask: true,
            show_cloud: true,
            show_ids: false,
            zoom: 100.0,
            update: UpdateChecker::new(),
        };
        app.apply_theme(&cc.egui_ctx);
        app.update.start(alpha(), &cc.egui_ctx);
        app
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.selection.bg_fill = Color32::from_rgb(16, 185, 129);
        visuals.hyperlink_color = Color32::from_rgb(16, 185, 129);
        visuals.panel_fill = if self.dark {
            Color32::from_rgb(14, 17, 16)
        } else {
            Color32::from_rgb(242, 240, 233)
        };
        visuals.window_fill = if self.dark {
            Color32::from_rgb(22, 26, 24)
        } else {
            Color32::from_rgb(251, 250, 246)
        };
        visuals.extreme_bg_color = if self.dark {
            Color32::from_rgb(9, 12, 11)
        } else {
            Color32::from_rgb(255, 254, 251)
        };
        visuals.faint_bg_color = if self.dark {
            Color32::from_rgb(19, 23, 21)
        } else {
            Color32::from_rgb(235, 232, 224)
        };
        ctx.set_visuals(visuals);
        self.applied_dark = self.dark;
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("topbar")
            .exact_height(64.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    draw_logo(ui, self.dark);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("analizez").size(23.0).strong());
                        ui.label(
                            RichText::new("Fettkugeln und Partikel in Mikroskopbildern messen")
                                .small()
                                .weak(),
                        );
                    });
                    ui.add_space(20.0);
                    ui.selectable_value(&mut self.tab, Tab::Analyse, "Analyse");
                    ui.selectable_value(&mut self.tab, Tab::Ki, "KI");
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button(if self.dark { "☀" } else { "☾" })
                            .on_hover_text(if self.dark {
                                "Helles Design"
                            } else {
                                "Dunkles Design"
                            })
                            .clicked()
                        {
                            self.dark = !self.dark;
                        }
                        ui.label(
                            RichText::new(format!("Alpha v{}", alpha()))
                                .small()
                                .strong()
                                .color(Color32::from_rgb(16, 185, 129)),
                        );
                    });
                });
            });
    }

    fn left_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(300.0)
            .min_width(260.0)
            .max_width(390.0)
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        section_title(ui, "BILD");
                        if ui.button("Bild wählen …").clicked() {
                            self.pick_image(ctx);
                        }
                        ui.add_space(2.0);
                        if ui.button("Beispielbild laden").clicked() {
                            self.load_demo(ctx);
                        }
                        if self.image.is_some() {
                            ui.add_space(2.0);
                            if ui.button("Zurücksetzen").clicked() {
                                self.clear();
                            }
                            if let Some(image) = &self.image {
                                ui.label(RichText::new(&image.name).small().weak());
                            }
                        }

                        ui.separator();
                        section_title(ui, "MASSSTAB");
                        ui.horizontal(|ui| {
                            ui.label("µm pro Pixel");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.scale_input)
                                    .desired_width(78.0),
                            );
                            if ui.button("Übernehmen").clicked() {
                                self.apply_scale_text(ctx);
                            }
                        });
                        if let Some(image) = &self.image {
                            let source = if image.scale_source.is_empty() {
                                "kein Maßstab"
                            } else {
                                image.scale_source.as_str()
                            };
                            ui.label(RichText::new(source).small().weak());
                        }
                        let calibrating =
                            self.image.as_ref().is_some_and(|image| image.calibrating);
                        ui.horizontal(|ui| {
                            if ui.button("Maßstab zeichnen").clicked() {
                                self.start_calibration();
                            }
                            if calibrating && ui.button("Abbruch").clicked() {
                                self.cancel_calibration();
                            }
                        });

                        if calibrating {
                            if let Some(image) = &self.image {
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(
                                        "Zwei Punkte auf einer bekannten Strecke setzen.",
                                    )
                                    .small(),
                                );
                                let readout = match image.calib_points.len() {
                                    0 => "Punkt 1 von 2 setzen.".to_string(),
                                    1 => "Punkt 1 gesetzt. Jetzt Punkt 2 setzen.".to_string(),
                                    _ => {
                                        let a = image.calib_points[0];
                                        let b = image.calib_points[1];
                                        format!(
                                            "Strecke: {:.1} px. Länge in µm eintragen.",
                                            (b - a).length()
                                        )
                                    }
                                };
                                ui.label(RichText::new(readout).small().monospace());
                                ui.horizontal(|ui| {
                                    ui.label("Strecke in µm");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.calib_length)
                                            .desired_width(70.0),
                                    );
                                    if ui.button("Setzen").clicked() {
                                        self.apply_calibration(ctx);
                                    }
                                });
                            }
                        }

                        let metadata = self.image.as_ref().and_then(|image| {
                            image.meta.as_ref().map(|meta| {
                                (
                                    meta.rows.clone(),
                                    meta.candidates
                                        .iter()
                                        .map(|candidate| {
                                            (
                                                candidate.um_per_px,
                                                candidate.source.clone(),
                                                candidate.high_confidence,
                                            )
                                        })
                                        .collect::<Vec<_>>(),
                                    meta.magnification,
                                )
                            })
                        });
                        if let Some((rows, candidates, magnification)) = metadata {
                            if !candidates.is_empty() {
                                ui.add_space(6.0);
                                for (scale, source, high) in candidates {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} · {:.4} µm/px{}",
                                                source,
                                                scale,
                                                if high { " · aus Text" } else { " · prüfen" }
                                            ))
                                            .small()
                                            .weak(),
                                        );
                                        if ui.button("Übernehmen").clicked() {
                                            self.apply_scale(Some(scale), &source, ctx, true);
                                        }
                                    });
                                }
                            }
                            if !rows.is_empty() {
                                egui::CollapsingHeader::new("Bilddetails")
                                    .default_open(false)
                                    .show(ui, |ui| {
                                        for (key, value) in rows {
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(key).small().weak());
                                                ui.with_layout(
                                                    Layout::right_to_left(Align::Center),
                                                    |ui| {
                                                        ui.label(
                                                            RichText::new(value)
                                                                .monospace()
                                                                .small(),
                                                        );
                                                    },
                                                );
                                            });
                                        }
                                    });
                            }
                            if let Some(magnification) = magnification {
                                ui.label(
                                    RichText::new(format!("Vergrößerung {magnification}×"))
                                        .small()
                                        .weak(),
                                );
                            }
                        }

                        ui.separator();
                        section_title(ui, "ERKENNUNG");
                        let mut rerun = false;
                        ui.horizontal(|ui| {
                            ui.label("Kontrast");
                            egui::ComboBox::from_id_salt("polarity")
                                .selected_text(polarity_label(&self.params.polarity))
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_value(
                                            &mut self.params.polarity,
                                            Polarity::Auto,
                                            "Automatisch",
                                        )
                                        .clicked()
                                    {
                                        rerun = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut self.params.polarity,
                                            Polarity::Dark,
                                            "Dunkle Kügelchen auf hell",
                                        )
                                        .clicked()
                                    {
                                        rerun = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut self.params.polarity,
                                            Polarity::Bright,
                                            "Helle Kügelchen auf dunkel",
                                        )
                                        .clicked()
                                    {
                                        rerun = true;
                                    }
                                });
                        });
                        if ui
                            .add(
                                egui::Slider::new(&mut self.params.threshold_offset, -40..=40)
                                    .text("Schwelle"),
                            )
                            .changed()
                        {
                            rerun = true;
                        }
                        let unit = self
                            .image
                            .as_ref()
                            .map(|image| image.unit())
                            .unwrap_or("px");
                        ui.horizontal(|ui| {
                            ui.label("Min.");
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut self.min_size_text)
                                    .desired_width(62.0),
                            );
                            ui.label(unit);
                            let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                            if response.lost_focus() && enter {
                                self.read_size_fields();
                                rerun = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Max.");
                            let response = ui.add(
                                egui::TextEdit::singleline(&mut self.max_size_text)
                                    .desired_width(62.0),
                            );
                            ui.label(unit);
                            let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                            if response.lost_focus() && enter {
                                self.read_size_fields();
                                rerun = true;
                            }
                        });
                        if ui
                            .add(
                                egui::Slider::new(&mut self.params.min_round, 0.0..=0.95)
                                    .text("Rundheit")
                                    .max_decimals(2),
                            )
                            .changed()
                        {
                            rerun = true;
                        }
                        ui.horizontal(|ui| {
                            ui.label("Kanal");
                            egui::ComboBox::from_id_salt("channel")
                                .selected_text(channel_label(&self.params.channel))
                                .show_ui(ui, |ui| {
                                    for (value, label) in [
                                        (Channel::Luma, "Helligkeit"),
                                        (Channel::Red, "Rot"),
                                        (Channel::Green, "Grün"),
                                        (Channel::Blue, "Blau"),
                                    ] {
                                        if ui
                                            .selectable_value(
                                                &mut self.params.channel,
                                                value,
                                                label,
                                            )
                                            .clicked()
                                        {
                                            rerun = true;
                                        }
                                    }
                                });
                        });
                        if ui
                            .checkbox(&mut self.params.split, "Zusammenklebende Kügelchen trennen")
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.params.flatten,
                                "Unruhigen Hintergrund ausgleichen",
                            )
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.params.exclude_border,
                                "Angeschnittene Kügelchen am Rand auslassen",
                            )
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui.button("Standard").clicked() {
                            self.reset_params(ctx);
                        }
                        if rerun {
                            self.run_analysis(ctx);
                        }

                        ui.separator();
                        section_title(ui, "ANSICHT");
                        ui.checkbox(&mut self.show_mask, "Schwellenfläche (gelb)");
                        ui.checkbox(&mut self.show_cloud, "Wolkenkarte (blau)");
                        ui.checkbox(&mut self.show_ids, "Nummern anzeigen");
                        if ui
                            .add(
                                egui::Slider::new(&mut self.zoom, 100.0..=400.0)
                                    .text("Zoom")
                                    .max_decimals(0),
                            )
                            .changed()
                        {
                            // The stage reads the zoom on the next frame.
                        }

                        self.update.ui(ui, alpha());
                    });
            });
    }

    fn central_panel(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.image.is_none() {
                self.empty_state(ui, ctx);
            } else {
                match self.tab {
                    Tab::Analyse => self.analyse_ui(ui),
                    Tab::Ki => self.ki_ui(ui),
                }
            }
        });
    }

    fn ai_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::right("ai_panel")
            .resizable(true)
            .default_width(340.0)
            .min_width(300.0)
            .max_width(450.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                let Some(image) = self.image.as_mut() else {
                    ui.label("Bild laden, um Kandidaten zu labeln.");
                    return;
                };
                let Some(result) = image.result.as_ref() else {
                    ui.label("Erst ein Bild analysieren.");
                    return;
                };
                let name = image.name.clone();
                self.ai
                    .ui(ui, &name, &image.image, result, &mut image.selected);
            });
    }

    fn empty_state(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.add_space(50.0);
        ui.vertical_centered(|ui| {
            ui.label(
                RichText::new("◎")
                    .size(48.0)
                    .color(Color32::from_rgb(224, 138, 44)),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new("Mikroskopbild hier ablegen")
                    .size(22.0)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(
                "Das Programm findet runde Kügelchen, misst sie und zeigt die Wolkenstruktur.",
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Bild wählen").clicked() {
                    self.pick_image(ctx);
                }
                if ui.button("Beispiel ansehen").clicked() {
                    self.load_demo(ctx);
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new("JPEG, PNG oder WebP · bleibt lokal im Programm")
                    .small()
                    .weak(),
            );
        });
    }

    fn analyse_ui(&mut self, ui: &mut Ui) {
        let Some(image) = self.image.as_mut() else {
            return;
        };
        let Some(result) = image.result.clone() else {
            ui.label(&self.status);
            return;
        };

        let scores = if self.ai.active && self.ai.model.is_some() {
            Some(self.ai.scores(&image.image, &result))
        } else {
            None
        };
        let displayed: Vec<Blob> = match &scores {
            Some(scores) => result
                .blobs
                .iter()
                .enumerate()
                .filter(|(index, _)| {
                    scores.get(*index).copied().unwrap_or(1.0) >= self.ai.threshold
                })
                .map(|(_, blob)| blob.clone())
                .collect(),
            None => result.blobs.clone(),
        };
        let filtered = scores.is_some() && displayed.len() != result.blobs.len();
        if let Some(selected) = image.selected {
            if !displayed.iter().any(|blob| blob.id == selected) {
                image.selected = None;
            }
        }

        image.stage(
            ui,
            &displayed,
            self.zoom / 100.0,
            self.show_mask,
            self.show_cloud,
            self.show_ids,
            &self.status,
        );
        if filtered {
            ui.label(
                RichText::new(format!(
                    "KI-Filter: {} von {} Kandidaten",
                    displayed.len(),
                    result.blobs.len()
                ))
                .small()
                .color(Color32::from_rgb(16, 185, 129)),
            );
        }

        ui.add_space(10.0);
        let factor = image.factor();
        let unit = image.unit();
        let coverage = if result.mask.is_empty() {
            0.0
        } else {
            result.mask.iter().filter(|value| **value != 0).count() as f32
                / (result.width * result.height) as f32
                * 100.0
        };
        let cloud = analizez_core::cloud_stats(&displayed, result.width, result.height);
        let uniformity = analizez_core::uniformity(&displayed, result.width, result.height);
        render_results(ui, &displayed, &cloud, uniformity, coverage, factor, unit);

        ui.add_space(8.0);
        let base = base_name(&image.name);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !displayed.is_empty(),
                    egui::Button::new("Messwerte als CSV"),
                )
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_messwerte.csv"))
                    .add_filter("CSV-Tabelle", &["csv"])
                    .save_file()
                {
                    match export::csv(&path, &displayed, factor, unit) {
                        Ok(()) => self.status = format!("Gespeichert: {}", path.display()),
                        Err(error) => self.status = error,
                    }
                }
            }
            if ui.button("Bild als PNG").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_messung.png"))
                    .add_filter("PNG-Bild", &["png"])
                    .save_file()
                {
                    match export::png(&path, &image.image, &displayed) {
                        Ok(()) => self.status = format!("Gespeichert: {}", path.display()),
                        Err(error) => self.status = error,
                    }
                }
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(NOTE).small().weak());
    }

    fn ki_ui(&mut self, ui: &mut Ui) {
        let Some(image) = self.image.as_mut() else {
            return;
        };
        let blobs = image
            .result
            .as_ref()
            .map(|result| result.blobs.clone())
            .unwrap_or_default();
        image.stage(
            ui,
            &blobs,
            self.zoom / 100.0,
            self.show_mask,
            self.show_cloud,
            self.show_ids,
            &self.status,
        );
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Kandidat im Bild anklicken und rechts als Tröpfchen, Kern oder Artefakt labeln.",
            )
            .small()
            .weak(),
        );
    }

    fn run_analysis(&mut self, ctx: &egui::Context) {
        let Some(image) = self.image.as_mut() else {
            return;
        };
        match analizez_core::analyze(&image.image, &self.params) {
            Ok(mut result) => {
                let cloud = analizez_core::cloud_stats(&result.blobs, result.width, result.height);
                for (index, blob) in result.blobs.iter_mut().enumerate() {
                    blob.group = cloud.group_of.get(index).copied().unwrap_or(0);
                }
                let count = result.blobs.len();
                let threshold = result.threshold;
                let polarity = match &result.polarity {
                    Polarity::Dark => "dunkle",
                    Polarity::Bright => "helle",
                    Polarity::Auto => "automatische",
                };
                let split = result.split_count;
                let unit = image.unit();
                image.result = Some(result);
                image.cloud = Some(cloud);
                image.refresh_textures(ctx);
                if let Some(selected) = image.selected {
                    if !image
                        .result
                        .as_ref()
                        .is_some_and(|result| result.blobs.iter().any(|blob| blob.id == selected))
                    {
                        image.selected = None;
                    }
                }
                self.status = if split > 0 {
                    format!(
                        "{count} Kügelchen · Schwelle {threshold:.0} · {polarity} Objekte · {unit} · {split} Klumpen getrennt"
                    )
                } else {
                    format!(
                        "{count} Kügelchen · Schwelle {threshold:.0} · {polarity} Objekte · {unit}"
                    )
                };
            }
            Err(error) => {
                image.result = None;
                image.cloud = None;
                image.mask_tex = None;
                image.cloud_tex = None;
                self.status = error;
            }
        }
    }

    fn pick_image(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Bilder", &["png", "jpg", "jpeg", "webp", "tif", "tiff"])
            .pick_file()
        {
            self.load_path(ctx, &path);
        }
    }

    fn load_path(&mut self, ctx: &egui::Context, path: &Path) {
        let dynamic = match image::open(path) {
            Ok(dynamic) => dynamic,
            Err(error) => {
                self.status = format!("Bild konnte nicht gelesen werden: {error}");
                return;
            }
        };
        let rgba = dynamic.to_rgba8();
        let (original_w, original_h) = rgba.dimensions();
        let max_side = 3000u32;
        let scale_down = (max_side as f32 / original_w.max(original_h) as f32).min(1.0);
        let loaded_w = ((original_w as f32 * scale_down).round() as u32).max(1);
        let loaded_h = ((original_h as f32 * scale_down).round() as u32).max(1);
        let loaded = if loaded_w != original_w || loaded_h != original_h {
            image::imageops::resize(
                &rgba,
                loaded_w,
                loaded_h,
                image::imageops::FilterType::Triangle,
            )
        } else {
            rgba
        };
        let file_per_analysis = original_w as f32 / loaded_w as f32;
        let texture = ctx.load_texture(
            "image",
            egui::ColorImage::from_rgba_unmultiplied(
                [loaded_w as usize, loaded_h as usize],
                loaded.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        );
        let metadata = analizez_core::read_metadata(path);
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Bild")
            .to_string();
        let mut params = Params::default();
        params.min_d = ((original_w as f32 * 0.005).clamp(3.0, 12.0)) / file_per_analysis;

        self.image = Some(ImageState {
            image: loaded,
            texture,
            name,
            original: (original_w, original_h),
            file_per_analysis,
            meta: Some(metadata),
            scale_file: None,
            scale_source: String::new(),
            result: None,
            cloud: None,
            mask_tex: None,
            cloud_tex: None,
            selected: None,
            calibrating: false,
            calib_points: Vec::new(),
        });
        self.params = params;
        self.scale_input.clear();
        self.calib_length.clear();
        self.min_size_text.clear();
        self.max_size_text.clear();
        self.set_size_fields();
        self.status = "Bild geladen. Suche Kügelchen …".to_string();

        if let Some((scale, source)) = self.image.as_ref().and_then(|image| {
            image.meta.as_ref().and_then(|meta| {
                meta.candidates
                    .iter()
                    .find(|candidate| candidate.high_confidence)
                    .map(|candidate| (candidate.um_per_px, candidate.source.clone()))
            })
        }) {
            self.apply_scale(Some(scale), &source, ctx, false);
        }
        self.run_analysis(ctx);
    }

    fn load_demo(&mut self, ctx: &egui::Context) {
        let rgba = analizez_core::demo_image();
        let (width, height) = rgba.dimensions();
        let texture = ctx.load_texture(
            "image",
            egui::ColorImage::from_rgba_unmultiplied(
                [width as usize, height as usize],
                rgba.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        );
        self.image = Some(ImageState {
            image: rgba,
            texture,
            name: "Beispielbild".to_string(),
            original: (width, height),
            file_per_analysis: 1.0,
            meta: None,
            scale_file: Some(0.45),
            scale_source: "Beispiel-Maßstab".to_string(),
            result: None,
            cloud: None,
            mask_tex: None,
            cloud_tex: None,
            selected: None,
            calibrating: false,
            calib_points: Vec::new(),
        });
        self.params = Params::default();
        self.params.min_d = 5.0;
        self.scale_input = fmt_input(0.45);
        self.calib_length.clear();
        self.set_size_fields();
        self.status = "Beispielbild mit Wolken. Analyse läuft …".to_string();
        self.run_analysis(ctx);
    }

    fn clear(&mut self) {
        self.image = None;
        self.params = Params::default();
        self.status = "Bild laden, um zu starten.".to_string();
        self.scale_input.clear();
        self.calib_length.clear();
        self.min_size_text.clear();
        self.max_size_text.clear();
    }

    fn apply_scale_text(&mut self, ctx: &egui::Context) {
        let value = parse_number(&self.scale_input);
        if value > 0.0 {
            self.apply_scale(Some(value), "manuell", ctx, true);
        } else {
            self.apply_scale(None, "manuell", ctx, true);
        }
    }

    fn apply_scale(&mut self, value: Option<f32>, source: &str, ctx: &egui::Context, rerun: bool) {
        if let Some(image) = &mut self.image {
            image.scale_file = value;
            image.scale_source = source.to_string();
            self.scale_input = value.map(fmt_input).unwrap_or_default();
        }
        self.set_size_fields();
        if rerun {
            self.run_analysis(ctx);
        }
    }

    fn set_size_fields(&mut self) {
        let Some(image) = &self.image else {
            return;
        };
        let factor = image.factor();
        self.min_size_text = fmt_input(self.params.min_d * factor);
        self.max_size_text = if self.params.max_d >= 99000.0 {
            String::new()
        } else {
            fmt_input(self.params.max_d * factor)
        };
    }

    fn read_size_fields(&mut self) {
        let factor = self
            .image
            .as_ref()
            .map(|image| image.factor())
            .unwrap_or(1.0);
        let min = parse_number(&self.min_size_text);
        if min > 0.0 {
            self.params.min_d = min / factor;
        }
        let max = parse_number(&self.max_size_text);
        if max > 0.0 {
            self.params.max_d = max / factor;
        } else {
            self.params.max_d = 100000.0;
        }
        if self.params.max_d <= self.params.min_d {
            self.params.max_d = 100000.0;
        }
        self.set_size_fields();
    }

    fn start_calibration(&mut self) {
        if let Some(image) = &mut self.image {
            image.calibrating = true;
            image.calib_points.clear();
            self.calib_length.clear();
            self.status = "Maßstab: zwei Punkte auf einer bekannten Strecke anklicken.".to_string();
        }
    }

    fn cancel_calibration(&mut self) {
        if let Some(image) = &mut self.image {
            image.calibrating = false;
            image.calib_points.clear();
        }
        self.status = "Maßstab abgebrochen.".to_string();
    }

    fn apply_calibration(&mut self, ctx: &egui::Context) {
        let Some((a, b, file_per_analysis)) = self.image.as_ref().and_then(|image| {
            if image.calib_points.len() == 2 {
                Some((
                    image.calib_points[0],
                    image.calib_points[1],
                    image.file_per_analysis,
                ))
            } else {
                None
            }
        }) else {
            self.status = "Bitte zuerst zwei Punkte setzen.".to_string();
            return;
        };
        let um = parse_number(&self.calib_length);
        if !(um > 0.0) {
            self.status = "Bitte eine Länge in µm eintragen.".to_string();
            return;
        }
        let analysis_distance = (b - a).length();
        let file_distance = analysis_distance * file_per_analysis;
        if file_distance < 1.0 {
            self.status = "Die Strecke ist zu kurz. Bitte weiter auseinander klicken.".to_string();
            return;
        }
        let scale = um / file_distance;
        self.apply_scale(Some(scale), "aus gezeichneter Strecke", ctx, true);
        if let Some(image) = &mut self.image {
            image.calibrating = false;
            image.calib_points.clear();
        }
    }

    fn reset_params(&mut self, ctx: &egui::Context) {
        self.params = Params::default();
        if let Some(image) = &self.image {
            self.params.min_d =
                ((image.original.0 as f32 * 0.005).clamp(3.0, 12.0)) / image.file_per_analysis;
        }
        self.set_size_fields();
        self.run_analysis(ctx);
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.dark != self.applied_dark {
            self.apply_theme(ctx);
        }
        self.update.poll();

        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if let Some(path) = dropped.iter().find_map(|file| file.path.clone()) {
            self.load_path(ctx, &path);
        }

        self.top_bar(ctx);
        match self.tab {
            Tab::Analyse => self.left_panel(ctx),
            Tab::Ki => self.ai_panel(ctx),
        }
        self.central_panel(ctx);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(
            THEME_KEY,
            if self.dark {
                "dark".to_string()
            } else {
                "light".to_string()
            },
        );
    }
}

fn section_title(ui: &mut Ui, title: &str) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(title)
            .size(10.5)
            .strong()
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(2.0);
}

fn draw_logo(ui: &mut Ui, dark: bool) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), Sense::hover());
    let painter = ui.painter();
    let background = if dark {
        Color32::from_rgb(20, 20, 22)
    } else {
        Color32::from_rgb(252, 252, 252)
    };
    let foreground = if dark {
        Color32::from_rgb(212, 212, 216)
    } else {
        Color32::from_rgb(26, 26, 28)
    };
    painter.rect_filled(rect, egui::Rounding::same(10.0), background);
    painter.text(
        rect.center() + egui::vec2(-3.0, -1.0),
        Align2::CENTER_CENTER,
        "a",
        FontId::proportional(28.0),
        foreground,
    );
    painter.circle_filled(
        egui::pos2(rect.right() - 10.0, rect.bottom() - 10.0),
        4.0,
        Color32::from_rgb(16, 185, 129),
    );
}

fn render_results(
    ui: &mut Ui,
    blobs: &[Blob],
    cloud: &CloudStats,
    uniformity: f32,
    coverage: f32,
    factor: f32,
    unit: &str,
) {
    let mut values: Vec<f32> = blobs.iter().map(|blob| blob.d_eq * factor).collect();
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let count = values.len();
    let mean = if count > 0 {
        values.iter().sum::<f32>() / count as f32
    } else {
        0.0
    };
    let median = percentile(&values, 0.5);
    let d10 = percentile(&values, 0.1);
    let d90 = percentile(&values, 0.9);

    ui.horizontal_wrapped(|ui| {
        metric(ui, "Kügelchen", &count.to_string(), "");
        metric(ui, "Ø Durchmesser", &fmt_de(mean, 2), unit);
        metric(ui, "Median", &fmt_de(median, 2), unit);
        metric(ui, "D10", &fmt_de(d10, 2), unit);
        metric(ui, "D90", &fmt_de(d90, 2), unit);
        metric(ui, "Bedeckung", &fmt_de(coverage, 1), "%");
    });
    ui.add_space(10.0);

    ui.columns(2, |columns| {
        histogram(&mut columns[0], &values, unit, count);
        cloud_panel(&mut columns[1], cloud, uniformity, factor, unit);
    });
    ui.add_space(10.0);
    table(ui, blobs, factor, unit);
}

fn metric(ui: &mut Ui, label: &str, value: &str, unit: &str) {
    ui.group(|ui| {
        ui.set_min_width(100.0);
        ui.label(
            RichText::new(label)
                .size(9.5)
                .strong()
                .color(ui.visuals().weak_text_color()),
        );
        ui.horizontal(|ui| {
            ui.label(RichText::new(value).size(19.0).monospace());
            if !unit.is_empty() {
                ui.label(RichText::new(unit).small().weak());
            }
        });
    });
}

fn histogram(ui: &mut Ui, values: &[f32], unit: &str, count: usize) {
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Größenverteilung").strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(unit).small().weak());
            });
        });
        if values.is_empty() {
            ui.label(
                RichText::new("Keine Werte. Schwelle oder Mindestgröße ändern.")
                    .small()
                    .weak(),
            );
            return;
        }
        let bins = 14;
        let min = values[0];
        let max = *values.last().unwrap();
        let span = (max - min).max(1e-6);
        let mut bins_count = vec![0usize; bins];
        for value in values {
            let mut index = (((value - min) / span) * bins as f32).floor() as usize;
            if index >= bins {
                index = bins - 1;
            }
            bins_count[index] += 1;
        }
        let peak = bins_count.iter().copied().max().unwrap_or(1).max(1);
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 130.0), Sense::hover());
        let painter = ui.painter_at(rect);
        let gap = 3.0;
        let bar_width = ((rect.width() - gap * (bins as f32 - 1.0)) / bins as f32).max(1.0);
        for (index, bin) in bins_count.iter().enumerate() {
            let height = (*bin as f32 / peak as f32) * (rect.height() - 8.0);
            let x = rect.left() + index as f32 * (bar_width + gap);
            let bar = egui::Rect::from_min_size(
                egui::pos2(x, rect.bottom() - height.max(1.0)),
                egui::vec2(bar_width, height.max(1.0)),
            );
            painter.rect_filled(
                bar,
                egui::Rounding::same(2.0),
                Color32::from_rgb(14, 122, 109),
            );
        }
        ui.label(
            RichText::new(format!(
                "n = {} · Median {} {} · Klasse {} {}",
                count,
                fmt_de(percentile(values, 0.5), 2),
                unit,
                fmt_de(span / bins as f32, 2),
                unit
            ))
            .small()
            .weak(),
        );
    });
}

fn cloud_panel(ui: &mut Ui, cloud: &CloudStats, uniformity: f32, factor: f32, unit: &str) {
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Wolkenstruktur").strong());
            let (label, color) = if cloud.count >= 8 {
                if cloud.clark_evans < 0.95 {
                    ("geklumpt", Color32::from_rgb(196, 112, 32))
                } else if cloud.clark_evans < 1.1 {
                    ("zufällig", Color32::from_rgb(110, 112, 104))
                } else {
                    ("gleichmäßig", Color32::from_rgb(35, 95, 138))
                }
            } else {
                ("zu wenige", Color32::from_rgb(110, 112, 104))
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(label).small().color(color));
            });
        });
        egui::Grid::new("cloud-grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Clark-Evans (R)");
                ui.label(RichText::new(fmt_de(cloud.clark_evans, 2)).monospace());
                ui.end_row();
                ui.label("Gruppen");
                ui.label(RichText::new(cloud.cluster_count.to_string()).monospace());
                ui.end_row();
                ui.label("Größte Gruppe");
                ui.label(
                    RichText::new(format!("{:.0} %", cloud.largest_share * 100.0))
                        .monospace(),
                );
                ui.end_row();
                ui.label("Streuung 8×8");
                ui.label(
                    RichText::new(format!("{:.1} %", uniformity)).monospace(),
                );
                ui.end_row();
            });
        ui.label(
            RichText::new(format!(
                "Mittlerer Abstand {} {}. R < 0,95 = Wolken, R ≈ 1 = Zufall, R > 1,1 = gleichmäßig.",
                fmt_de(cloud.mean_nn * factor, 2),
                unit
            ))
            .small()
            .weak(),
        );
    });
}

fn table(ui: &mut Ui, blobs: &[Blob], factor: f32, unit: &str) {
    ui.group(|ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Messwerte").strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} Zeilen", blobs.len()))
                        .small()
                        .weak(),
                );
            });
        });
        ui.add_space(4.0);
        ScrollArea::vertical()
            .max_height(300.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("blob-table")
                    .striped(true)
                    .num_columns(5)
                    .spacing([14.0, 4.0])
                    .show(ui, |ui| {
                        ui.strong("Nr.");
                        ui.strong("Durchmesser");
                        ui.strong("Fläche");
                        ui.strong("Rundheit");
                        ui.strong("Gruppe");
                        ui.end_row();
                        let mut sorted: Vec<&Blob> = blobs.iter().collect();
                        sorted.sort_by(|a, b| {
                            b.d_eq.partial_cmp(&a.d_eq).unwrap_or(Ordering::Equal)
                        });
                        for blob in sorted.iter().take(300) {
                            ui.label(blob.id.to_string());
                            ui.label(
                                RichText::new(format!(
                                    "{}{} {}",
                                    if blob.estimated { "≈ " } else { "" },
                                    fmt_de(blob.d_eq * factor, 2),
                                    unit
                                ))
                                .monospace(),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} {}²",
                                    fmt_de(blob.area * factor * factor, 1),
                                    unit
                                ))
                                .monospace(),
                            );
                            ui.label(
                                RichText::new(if blob.estimated {
                                    "–".to_string()
                                } else {
                                    fmt_de(blob.roundness, 2)
                                })
                                .monospace(),
                            );
                            ui.label(blob.group.to_string());
                            ui.end_row();
                        }
                    });
            });
        ui.label(
            RichText::new(
                "≈ bedeutet: Das Kügelchen steckte in einem Klumpen. Der Durchmesser ist geschätzt.",
            )
            .small()
            .weak(),
        );
    });
}

fn percentile(sorted: &[f32], fraction: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let position = (sorted.len() - 1) as f32 * fraction;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    if lower == upper {
        return sorted[lower];
    }
    sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower as f32)
}

fn fmt_de(value: f32, digits: usize) -> String {
    if !value.is_finite() {
        return "–".to_string();
    }
    format!("{value:.digits$}").replace('.', ",")
}

fn fmt_input(value: f32) -> String {
    let text = format!("{value:.4}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.replace('.', ",")
}

fn parse_number(value: &str) -> f32 {
    value
        .trim()
        .replace(',', ".")
        .parse::<f32>()
        .unwrap_or(f32::NAN)
}

fn base_name(name: &str) -> String {
    let stem = name.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(name);
    let cleaned: String = stem
        .chars()
        .filter(|character| character.is_alphanumeric() || matches!(character, '_' | '-' | '.'))
        .take(60)
        .collect();
    if cleaned.is_empty() {
        "messung".to_string()
    } else {
        cleaned
    }
}

fn polarity_label(value: &Polarity) -> &'static str {
    match value {
        Polarity::Auto => "Automatisch",
        Polarity::Dark => "Dunkle Kügelchen auf hell",
        Polarity::Bright => "Helle Kügelchen auf dunkel",
    }
}

fn channel_label(value: &Channel) -> &'static str {
    match value {
        Channel::Luma => "Helligkeit",
        Channel::Red => "Rot",
        Channel::Green => "Grün",
        Channel::Blue => "Blau",
    }
}
