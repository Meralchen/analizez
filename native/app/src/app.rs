use crate::ai::AiPanel;
use crate::batch::{self, BatchEvent};
use crate::export;
use crate::image_view::ImageState;
use crate::import;
use crate::protocol::Protocol;
use crate::report;
use crate::update::UpdateChecker;
use analizez_core::{
    colocalization, image_stats, protein_stats, Blob, Channel, CloudStats, ColocStats, Comparison,
    ImageStats, Params, Polarity, ProteinStats, Qc, RipleyPoint,
};
use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, RichText, ScrollArea, Sense, Ui};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};

pub(crate) const ALPHA: &str = include_str!("../../../VERSION");
pub(crate) fn alpha() -> &'static str {
    ALPHA.trim()
}
const THEME_KEY: &str = "analizez-theme";
const SESSION_KEY: &str = "analizez-session";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Session {
    params: Option<Params>,
    blind: bool,
    group: String,
}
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
    source_path: Option<PathBuf>,
    page: usize,
    pages: usize,
    protein_channel: Channel,
    protein_threshold: f32,
    protein: Option<ProteinStats>,
    coloc_a: Channel,
    coloc_b: Channel,
    coloc_threshold_a: f32,
    coloc_threshold_b: f32,
    coloc: Option<ColocStats>,
    batch: Option<batch::BatchHandle>,
    batch_message: String,
    roi_enabled: bool,
    roi_x: String,
    roi_y: String,
    roi_w: String,
    roi_h: String,
    blind: bool,
    group: String,
    group_a_text: String,
    group_b_text: String,
    comparison: Option<Comparison>,
    undo_params: Option<Params>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dark = cc
            .storage
            .and_then(|storage| storage.get_string(THEME_KEY))
            .map(|value| value == "dark")
            .unwrap_or(false);

        let session: Session = cc
            .storage
            .and_then(|storage| storage.get_string(SESSION_KEY))
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let mut app = Self {
            tab: Tab::Analyse,
            dark,
            applied_dark: false,
            params: session.params.unwrap_or_default(),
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
            source_path: None,
            page: 0,
            pages: 1,
            protein_channel: Channel::Green,
            protein_threshold: 1.5,
            protein: None,
            coloc_a: Channel::Green,
            coloc_b: Channel::Red,
            coloc_threshold_a: 20.0,
            coloc_threshold_b: 20.0,
            coloc: None,
            batch: None,
            batch_message: String::new(),
            roi_enabled: false,
            roi_x: "0".to_string(),
            roi_y: "0".to_string(),
            roi_w: String::new(),
            roi_h: String::new(),
            blind: session.blind,
            group: if session.group.is_empty() {
                "A".to_string()
            } else {
                session.group
            },
            group_a_text: String::new(),
            group_b_text: String::new(),
            comparison: None,
            undo_params: None,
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
                            if self.pages > 1 {
                                let mut page = self.page + 1;
                                if ui
                                    .add(
                                        egui::Slider::new(&mut page, 1..=self.pages)
                                            .text("Ebene"),
                                    )
                                    .on_hover_text("Z-Stapel oder Kanal: eine Ebene auswählen")
                                    .changed()
                                {
                                    self.page = page.saturating_sub(1);
                                    self.reload_page(ctx);
                                }
                                ui.label(
                                    RichText::new(format!(
                                        "{} Ebenen · Ebene {} von {}",
                                        self.pages,
                                        self.page + 1,
                                        self.pages
                                    ))
                                    .small()
                                    .weak(),
                                );
                                ui.horizontal(|ui| {
                                    if ui.button("Max-Projektion").clicked() {
                                        self.project_stack(ctx, analizez_core::Projection::Maximum);
                                    }
                                    if ui.button("Summen-Projektion").clicked() {
                                        self.project_stack(ctx, analizez_core::Projection::Sum);
                                    }
                                });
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
                        section_title(ui, "ROI");
                        ui.checkbox(&mut self.roi_enabled, "Nur im Ausschnitt messen");
                        ui.horizontal(|ui| {
                            ui.label("X");
                            ui.add(egui::TextEdit::singleline(&mut self.roi_x).desired_width(48.0));
                            ui.label("Y");
                            ui.add(egui::TextEdit::singleline(&mut self.roi_y).desired_width(48.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Breite");
                            ui.add(egui::TextEdit::singleline(&mut self.roi_w).desired_width(48.0));
                            ui.label("Höhe");
                            ui.add(egui::TextEdit::singleline(&mut self.roi_h).desired_width(48.0));
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Ausschnitt anwenden").clicked() {
                                self.apply_roi(ctx);
                            }
                            if ui.button("ROI löschen").clicked() {
                                self.roi_enabled = false;
                                if let Some(image) = &mut self.image {
                                    image.roi_rect = None;
                                }
                                self.run_analysis(ctx);
                            }
                        });
                        if ui.button("ROI-Maske als PNG").clicked() {
                            self.export_roi_mask();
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
                            .on_hover_text("1 = Kreis; kleinere Werte lassen unregelmäßige Objekte zu")
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut self.params.min_solidity, 0.0..=1.0)
                                    .text("Solidität")
                                    .max_decimals(2),
                            )
                            .on_hover_text("Fläche geteilt durch die Fläche der konvexen Hülle; 1 = kompakt")
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut self.params.max_aspect, 0.0..=8.0)
                                    .text("Max. Seitenverhältnis (0 = aus)")
                                    .max_decimals(1),
                            )
                            .on_hover_text("Feret max geteilt durch Feret min; kleine Werte fordern runde Objekte")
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

                        self.protein_ui(ui);
                        self.batch_ui(ui);
                        self.protocol_ui(ui, ctx);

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
                    Tab::Analyse => {
                        ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.analyse_ui(ui));
                    }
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
        image.ai_flags = match &scores {
            Some(scores) => scores
                .iter()
                .map(|score| *score >= self.ai.threshold)
                .collect(),
            None => Vec::new(),
        };
        if let Some(selected) = image.selected {
            if !result.blobs.iter().any(|blob| blob.id == selected) {
                image.selected = None;
            }
        }

        image.stage(
            ui,
            &result.blobs,
            self.zoom / 100.0,
            self.show_mask,
            self.show_cloud,
            self.show_ids,
            &self.status,
            self.blind,
        );
        if let Some(scores) = &scores {
            let accepted = image.ai_flags.iter().filter(|value| **value).count();
            ui.label(
                RichText::new(format!(
                    "KI-Vergleich: {accepted} von {} Kandidaten akzeptiert · grün = akzeptiert, rot = vom Modell verworfen",
                    result.blobs.len()
                ))
                .small()
                .color(Color32::from_rgb(16, 185, 129)),
            );
            let _ = scores;
        }

        ui.add_space(10.0);
        let factor = image.factor();
        let unit = image.unit();
        let summaries = image_stats(
            &result.blobs,
            result.width,
            result.height,
            image
                .scale_file
                .map(|scale| scale * image.file_per_analysis),
        );
        let cloud = analizez_core::cloud_stats(&result.blobs, result.width, result.height);
        let uniformity = analizez_core::uniformity(&result.blobs, result.width, result.height);
        let ripley = if cloud.mean_nn > 0.0 {
            let radii: Vec<f32> = [0.5f32, 1.0, 1.5, 2.0]
                .iter()
                .map(|value| value * cloud.mean_nn)
                .collect();
            analizez_core::ripley_k(&result.blobs, result.width, result.height, &radii)
        } else {
            Vec::new()
        };
        render_results(
            ui,
            &result.blobs,
            &summaries,
            &cloud,
            &ripley,
            image.qc.as_ref(),
            uniformity,
            factor,
            unit,
        );

        let protein = self.protein.clone();
        let coloc = self.coloc.clone();
        if protein.is_some() || coloc.is_some() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(protein) = &protein {
                    metric(
                        ui,
                        "Protein Verhältnis",
                        &fmt_de(protein.ratio, 2),
                        "×",
                    );
                    metric(
                        ui,
                        "Positive Tröpfchen",
                        &fmt_de(protein.positive_fraction * 100.0, 1),
                        "%",
                    );
                }
                if let Some(coloc) = &coloc {
                    metric(ui, "Pearson", &fmt_de(coloc.pearson, 3), "");
                    metric(ui, "Manders M1", &fmt_de(coloc.manders_m1, 2), "");
                    metric(ui, "Manders M2", &fmt_de(coloc.manders_m2, 2), "");
                    metric(ui, "Overlap", &fmt_de(coloc.overlap, 3), "");
                }
            });
        }

        ui.add_space(8.0);
        let base = base_name(&image.name);
        let params = self.params.clone();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !result.blobs.is_empty(),
                    egui::Button::new("Messwerte als CSV"),
                )
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_messwerte.csv"))
                    .add_filter("CSV-Tabelle", &["csv"])
                    .save_file()
                {
                    match export::csv(&path, &result.blobs, factor, unit) {
                        Ok(()) => self.status = format!("Gespeichert: {}", path.display()),
                        Err(error) => self.status = error,
                    }
                }
            }
            if ui.button("Kennzahlen als CSV").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_kennzahlen.csv"))
                    .add_filter("CSV-Tabelle", &["csv"])
                    .save_file()
                {
                    match export::summary_csv(&path, &image.name, &summaries, factor, unit) {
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
                    match export::png(&path, &image.image, &result.blobs) {
                        Ok(()) => self.status = format!("Gespeichert: {}", path.display()),
                        Err(error) => self.status = error,
                    }
                }
            }
            if ui.button("PDF-Bericht").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_bericht.pdf"))
                    .add_filter("PDF", &["pdf"])
                    .save_file()
                {
                    let methods = analizez_core::methods_text(&params, image.scale_file, result.blobs.len());
                    match report::pdf(
                        &path,
                        &image.name,
                        &image.image,
                        &result.blobs,
                        &summaries,
                        &params,
                        factor,
                        image.qc.as_ref(),
                        &methods,
                    ) {
                        Ok(()) => self.status = format!("Gespeichert: {}", path.display()),
                        Err(error) => self.status = error,
                    }
                }
            }
            if ui.button("Methodentext kopieren").clicked() {
                let text = analizez_core::methods_text(&params, image.scale_file, result.blobs.len());
                ui.output_mut(|output| output.copied_text = text);
                self.status = "Methodentext in die Zwischenablage kopiert.".to_string();
            }
            if ui.button("Zweimal prüfen").clicked() {
                let intensity = if params.channel == Channel::Luma {
                    image.intensity.as_deref()
                } else {
                    None
                };
                match analizez_core::analyze_with_intensity(&image.image, intensity, &params) {
                    Ok(second) => {
                        let report = analizez_core::compare(&result, &second);
                        self.status = format!(
                            "Wiederholung: {} / {} Objekte · max. Verschiebung {:.3} px · {} · Prüfsumme {}",
                            report.count_a,
                            report.count_b,
                            report.max_center_shift,
                            if report.identical { "identisch" } else { "abweichend" },
                            analizez_core::fingerprint(&params, image.scale_file)
                        );
                    }
                    Err(error) => self.status = error,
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
            self.blind,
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
        let intensity = if self.params.channel == Channel::Luma {
            image.intensity.as_deref()
        } else {
            None
        };
        let roi = if self.roi_enabled {
            let (w, h) = image.image.dimensions();
            let x = parse_number(&self.roi_x);
            let y = parse_number(&self.roi_y);
            let rw = parse_number(&self.roi_w);
            let rh = parse_number(&self.roi_h);
            if rw > 0.0 && rh > 0.0 {
                Some(analizez_core::rasterize(
                    &[analizez_core::Roi {
                        shape: analizez_core::Shape::Rect {
                            x0: x,
                            y0: y,
                            x1: x + rw,
                            y1: y + rh,
                        },
                        exclude: false,
                    }],
                    w,
                    h,
                ))
            } else {
                None
            }
        } else {
            None
        };
        let analysis = match &roi {
            Some(mask) => analizez_core::analyze_with_roi(&image.image, intensity, &self.params, mask),
            None => analizez_core::analyze_with_intensity(&image.image, intensity, &self.params),
        };
        match analysis {
            Ok(mut result) => {
                let cloud = analizez_core::cloud_stats(&result.blobs, result.width, result.height);
                let qc = analizez_core::qc(&image.image, &result.blobs, image.scale_file.is_some());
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
                image.qc = Some(qc);
                image.ai_flags.clear();
                image.refresh_textures(ctx);
                self.protein = None;
                self.coloc = None;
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
                image.qc = None;
                image.mask_tex = None;
                image.cloud_tex = None;
                self.status = error;
            }
        }
    }

    fn protein_ui(&mut self, ui: &mut Ui) {
        ui.separator();
        section_title(ui, "PROTEIN & KOLOKALISATION");
        ui.horizontal(|ui| {
            ui.label("Protein-Kanal");
            egui::ComboBox::from_id_salt("protein-channel")
                .selected_text(channel_label(&self.protein_channel))
                .show_ui(ui, |ui| {
                    for (value, label) in channel_choices() {
                        ui.selectable_value(&mut self.protein_channel, value, label);
                    }
                });
        });
        ui.add(
            egui::Slider::new(&mut self.protein_threshold, 1.0..=6.0)
                .text("Positiv ab Verhältnis")
                .max_decimals(2),
        )
        .on_hover_text("Tröpfchen ist positiv, wenn seine mittlere Intensität mindestens so viel Mal über dem Ring um das Tröpfchen liegt");
        if ui.button("Protein im Tröpfchen messen").clicked() {
            self.measure_protein();
        }
        if let Some(stats) = self.protein.clone() {
            ui.label(
                RichText::new(format!(
                    "Innen {:.0} · Hintergrund {:.0} · Verhältnis {:.2} · positiv {}/{} ({:.0} %)",
                    stats.mean_inside,
                    stats.mean_background,
                    stats.ratio,
                    stats.positive_count,
                    stats.total,
                    stats.positive_fraction * 100.0
                ))
                .small(),
            );
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("A");
            egui::ComboBox::from_id_salt("coloc-a")
                .selected_text(channel_label(&self.coloc_a))
                .show_ui(ui, |ui| {
                    for (value, label) in channel_choices() {
                        ui.selectable_value(&mut self.coloc_a, value, label);
                    }
                });
            ui.label("B");
            egui::ComboBox::from_id_salt("coloc-b")
                .selected_text(channel_label(&self.coloc_b))
                .show_ui(ui, |ui| {
                    for (value, label) in channel_choices() {
                        ui.selectable_value(&mut self.coloc_b, value, label);
                    }
                });
        });
        ui.add(
            egui::Slider::new(&mut self.coloc_threshold_a, 0.0..=100.0)
                .text("Schwelle A")
                .max_decimals(0),
        );
        ui.add(
            egui::Slider::new(&mut self.coloc_threshold_b, 0.0..=100.0)
                .text("Schwelle B")
                .max_decimals(0),
        );
        if ui.button("Kolokalisation berechnen").clicked() {
            self.measure_coloc();
        }
        if ui
            .button("Kanäle ausrichten")
            .on_hover_text("Verschiebt Grün per Kreuzkorrelation auf Rot")
            .clicked()
        {
            self.align_channels(ui.ctx());
        }
        if let Some(stats) = self.coloc.clone() {
            ui.label(
                RichText::new(format!(
                    "Pearson {:.3} · M1 {:.2} · M2 {:.2} · Overlap {:.3}",
                    stats.pearson, stats.manders_m1, stats.manders_m2, stats.overlap
                ))
                .small(),
            );
        }
    }

    fn measure_protein(&mut self) {
        let Some(image) = &self.image else {
            return;
        };
        let Some(result) = &image.result else {
            self.status = "Erst analysieren, dann Protein messen.".to_string();
            return;
        };
        let values = channel_values(&image.image, self.protein_channel, image.intensity.as_deref());
        self.protein = Some(protein_stats(
            &values,
            result.width,
            result.height,
            &result.blobs,
            self.protein_threshold,
        ));
    }

    fn measure_coloc(&mut self) {
        let Some(image) = &self.image else {
            return;
        };
        if self.coloc_a == self.coloc_b {
            self.status = "Bitte zwei verschiedene Kanäle wählen.".to_string();
            return;
        }
        let a = channel_values(&image.image, self.coloc_a, image.intensity.as_deref());
        let b = channel_values(&image.image, self.coloc_b, image.intensity.as_deref());
        self.coloc = Some(colocalization(
            &a,
            &b,
            self.coloc_threshold_a,
            self.coloc_threshold_b,
        ));
    }

    fn batch_ui(&mut self, ui: &mut Ui) {
        ui.separator();
        section_title(ui, "STAPELVERARBEITUNG");
        let running = self.batch.as_ref().is_some_and(|handle| !handle.finished);
        if running {
            let (done, total, current) = self
                .batch
                .as_ref()
                .map(|handle| (handle.done, handle.total, handle.current.clone()))
                .unwrap_or((0, 0, String::new()));
            ui.add(
                egui::ProgressBar::new(if total > 0 {
                    done as f32 / total as f32
                } else {
                    0.0
                })
                .show_percentage()
                .text(format!("{done}/{total} · {current}")),
            );
            if ui.button("Abbrechen").clicked() {
                if let Some(handle) = &self.batch {
                    handle.cancel();
                }
            }
        } else if ui
            .button("Ganzen Ordner auswerten …")
            .on_hover_text("Alle Bilder im Ordner mit den aktuellen Einstellungen messen")
            .clicked()
        {
            self.start_batch();
        }
        if !self.batch_message.is_empty() {
            ui.label(RichText::new(&self.batch_message).small().weak());
        }
    }

    fn start_batch(&mut self) {
        let Some(folder) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        let protocol = self.current_protocol();
        match batch::start(&folder, protocol) {
            Ok(handle) => {
                self.batch = Some(handle);
                self.batch_message = format!("Starte Ordner: {}", folder.display());
            }
            Err(error) => self.batch_message = error,
        }
    }

    fn current_protocol(&self) -> Protocol {
        let mut protocol = Protocol::new(self.params.clone());
        if let Some(image) = &self.image {
            protocol.scale_um_per_px = image.scale_file;
            protocol.scale_source = image.scale_source.clone();
        }
        protocol.protein_channel = self.protein_channel;
        protocol.protein_threshold = self.protein_threshold;
        protocol.coloc_channel_a = self.coloc_a;
        protocol.coloc_channel_b = self.coloc_b;
        protocol.coloc_threshold_a = self.coloc_threshold_a;
        protocol.coloc_threshold_b = self.coloc_threshold_b;
        protocol.blind = self.blind;
        protocol.group = self.group.clone();
        protocol
    }

    fn protocol_ui(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.separator();
        section_title(ui, "PROTOKOLL");
        ui.label(
            RichText::new("Einstellungen als JSON sichern, damit eine Auswertung reproduzierbar bleibt.")
                .small()
                .weak(),
        );
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.blind, "Blindmodus (Name verbergen)");
            ui.label("Gruppe");
            ui.add(egui::TextEdit::singleline(&mut self.group).desired_width(40.0));
        });
        ui.horizontal(|ui| {
            if ui.button("Protokoll speichern …").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("analizez_protokoll.json")
                    .add_filter("Protokoll", &["json"])
                    .save_file()
                {
                    match self.current_protocol().save(&path) {
                        Ok(()) => self.status = format!("Protokoll gespeichert: {}", path.display()),
                        Err(error) => self.status = error,
                    }
                }
            }
            if ui.button("Protokoll laden …").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Protokoll", &["json"])
                    .pick_file()
                {
                    match Protocol::load(&path) {
                        Ok(protocol) => self.apply_protocol(protocol, ctx),
                        Err(error) => self.status = error,
                    }
                }
            }
        });
        if ui.button("Fiji-CSV vergleichen …").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("CSV", &["csv", "txt"])
                .pick_file()
            {
                match std::fs::read_to_string(&path)
                    .map_err(|error| error.to_string())
                    .and_then(|text| analizez_core::fiji_csv::parse(&text))
                {
                    Ok(table) => {
                        let own = self
                            .image
                            .as_ref()
                            .and_then(|image| image.result.as_ref())
                            .map(|result| result.blobs.len())
                            .unwrap_or(0);
                        self.status = format!(
                            "Fiji: {} Objekte, {} Durchmesser · analizez: {} Objekte",
                            table.areas.len().max(table.diameters.len()),
                            table.diameters.len(),
                            own
                        );
                    }
                    Err(error) => self.status = error,
                }
            }
        }
        ui.collapsing("Gruppenvergleich", |ui| {
            ui.label(RichText::new("Werte je Gruppe, getrennt durch Komma oder Leerzeichen.").small().weak());
            ui.add(egui::TextEdit::multiline(&mut self.group_a_text).desired_rows(2).hint_text("Gruppe A"));
            ui.add(egui::TextEdit::multiline(&mut self.group_b_text).desired_rows(2).hint_text("Gruppe B"));
            if ui.button("Vergleichen").clicked() {
                let a = parse_values(&self.group_a_text);
                let b = parse_values(&self.group_b_text);
                if a.len() < 2 || b.len() < 2 {
                    self.status = "Bitte mindestens zwei Werte je Gruppe eingeben.".to_string();
                } else {
                    self.comparison = Some(analizez_core::compare_groups(&a, &b));
                }
            }
            if let Some(result) = &self.comparison {
                ui.label(
                    RichText::new(format!(
                        "A: n={} · {:.2} ± {:.2} · Median {:.2}",
                        result.a.n, result.a.mean, result.a.sd, result.a.median
                    ))
                    .small(),
                );
                ui.label(
                    RichText::new(format!(
                        "B: n={} · {:.2} ± {:.2} · Median {:.2}",
                        result.b.n, result.b.mean, result.b.sd, result.b.median
                    ))
                    .small(),
                );
                ui.label(
                    RichText::new(format!(
                        "Cohen d {:.2} · Mann-Whitney p {:.4} · t-Test p {:.4}",
                        result.cohen_d, result.mann_whitney_p, result.welch_p
                    ))
                    .small(),
                );
                if ui.button("Boxplot als PNG").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("analizez_boxplot.png")
                        .add_filter("PNG", &["png"])
                        .save_file()
                    {
                        let a = parse_values(&self.group_a_text);
                        let b = parse_values(&self.group_b_text);
                        match analizez_core::boxplot_png(&path, &a, &b, "A", "B") {
                            Ok(()) => self.status = format!("Boxplot: {}", path.display()),
                            Err(error) => self.status = error,
                        }
                    }
                }
            }
        });
    }

    fn apply_protocol(&mut self, protocol: Protocol, ctx: &egui::Context) {
        self.params = protocol.params;
        self.protein_channel = protocol.protein_channel;
        self.protein_threshold = protocol.protein_threshold;
        self.coloc_a = protocol.coloc_channel_a;
        self.coloc_b = protocol.coloc_channel_b;
        self.coloc_threshold_a = protocol.coloc_threshold_a;
        self.coloc_threshold_b = protocol.coloc_threshold_b;
        self.blind = protocol.blind;
        self.group = protocol.group.clone();
        self.apply_scale(
            protocol.scale_um_per_px,
            if protocol.scale_source.is_empty() {
                "aus Protokoll"
            } else {
                "aus Protokoll"
            },
            ctx,
            false,
        );
        self.set_size_fields();
        self.run_analysis(ctx);
        self.status = "Protokoll geladen.".to_string();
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
        let loaded = match import::load(path, 0) {
            Ok(loaded) => loaded,
            Err(error) => {
                self.status = format!("Bild konnte nicht gelesen werden: {error}");
                return;
            }
        };
        let image = loaded.image;
        let (original_w, original_h) = image.dimensions();
        let (texture, preview_scale) = preview_texture(ctx, &image);
        let intensity = loaded.intensity;
        let file_per_analysis = 1.0;
        let metadata = analizez_core::read_metadata(path);
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("Bild")
            .to_string();
        let mut params = Params::default();
        params.min_d = (original_w as f32 * 0.005).clamp(3.0, 12.0);

        self.source_path = Some(path.to_path_buf());
        self.page = 0;
        self.pages = loaded.pages.max(1);
        self.image = Some(ImageState {
            image,
            intensity,
            texture,
            name,
            original: (original_w, original_h),
            preview_scale,
            file_per_analysis,
            meta: Some(metadata),
            scale_file: None,
            scale_source: String::new(),
            result: None,
            cloud: None,
            qc: None,
            roi_rect: None,
            mask_tex: None,
            cloud_tex: None,
            selected: None,
            ai_flags: Vec::new(),
            calibrating: false,
            calib_points: Vec::new(),
        });
        self.params = params;
        self.scale_input.clear();
        self.calib_length.clear();
        self.min_size_text.clear();
        self.max_size_text.clear();
        self.protein = None;
        self.coloc = None;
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
        } else if self
            .image
            .as_ref()
            .and_then(|image| image.meta.as_ref())
            .is_none()
        {
            self.apply_scale(None, "kein Maßstab", ctx, false);
        }
        self.run_analysis(ctx);
    }

    fn reload_page(&mut self, ctx: &egui::Context) {
        let Some(path) = self.source_path.clone() else {
            return;
        };
        let loaded = match import::load(&path, self.page) {
            Ok(loaded) => loaded,
            Err(error) => {
                self.status = format!("Ebene konnte nicht gelesen werden: {error}");
                return;
            }
        };
        let image = loaded.image;
        let (original_w, original_h) = image.dimensions();
        let (texture, preview_scale) = preview_texture(ctx, &image);
        let intensity = loaded.intensity;
        if let Some(state) = &mut self.image {
            state.image = image;
            state.intensity = intensity;
            state.texture = texture;
            state.original = (original_w, original_h);
            state.preview_scale = preview_scale;
            state.file_per_analysis = 1.0;
            state.ai_flags.clear();
            state.selected = None;
            state.result = None;
            state.cloud = None;
            state.qc = None;
        }
        self.protein = None;
        self.coloc = None;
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
            intensity: None,
            texture,
            name: "Beispielbild".to_string(),
            original: (width, height),
            preview_scale: 1.0,
            file_per_analysis: 1.0,
            meta: None,
            scale_file: Some(0.45),
            scale_source: "Beispiel-Maßstab".to_string(),
            result: None,
            cloud: None,
            qc: None,
            roi_rect: None,
            mask_tex: None,
            cloud_tex: None,
            selected: None,
            ai_flags: Vec::new(),
            calibrating: false,
            calib_points: Vec::new(),
        });
        self.source_path = None;
        self.page = 0;
        self.pages = 1;
        self.protein = None;
        self.coloc = None;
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
        self.source_path = None;
        self.pages = 1;
        self.page = 0;
        self.protein = None;
        self.coloc = None;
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

    fn apply_roi(&mut self, ctx: &egui::Context) {
        let x = parse_number(&self.roi_x);
        let y = parse_number(&self.roi_y);
        let w = parse_number(&self.roi_w);
        let h = parse_number(&self.roi_h);
        if !(w > 0.0 && h > 0.0) {
            self.status = "Bitte Breite und Höhe des Ausschnitts eintragen.".to_string();
            return;
        }
        self.roi_enabled = true;
        if let Some(image) = &mut self.image {
            image.roi_rect = Some([x, y, w, h]);
        }
        self.run_analysis(ctx);
    }

    fn export_roi_mask(&mut self) {
        let Some(image) = &self.image else {
            return;
        };
        let (w, h) = image.image.dimensions();
        let mask = match image.roi_rect {
            Some(roi) => analizez_core::rasterize(
                &[analizez_core::Roi {
                    shape: analizez_core::Shape::Rect {
                        x0: roi[0],
                        y0: roi[1],
                        x1: roi[0] + roi[2],
                        y1: roi[1] + roi[3],
                    },
                    exclude: false,
                }],
                w,
                h,
            ),
            None => vec![255u8; w as usize * h as usize],
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("analizez_roi_maske.png")
            .add_filter("PNG", &["png"])
            .add_filter("TIFF", &["tif", "tiff"])
            .save_file()
        else {
            return;
        };
        let buffer = image::GrayImage::from_fn(w, h, |x, y| {
            image::Luma([mask[y as usize * w as usize + x as usize] * 255])
        });
        match buffer.save(&path) {
            Ok(()) => self.status = format!("ROI-Maske: {}", path.display()),
            Err(error) => self.status = format!("Maske speichern fehlgeschlagen: {error}"),
        }
    }

    fn project_stack(&mut self, ctx: &egui::Context, mode: analizez_core::Projection) {
        let Some(path) = self.source_path.clone() else {
            self.status = "Für die Projektion wird eine Bilddatei gebraucht.".to_string();
            return;
        };
        let mut images = Vec::new();
        for page in 0..self.pages {
            match import::load(&path, page) {
                Ok(loaded) => images.push(loaded.image),
                Err(error) => {
                    self.status = format!("Ebene {} nicht lesbar: {error}", page + 1);
                    return;
                }
            }
        }
        let projected = match analizez_core::project(&images, mode) {
            Ok(image) => image,
            Err(error) => {
                self.status = error;
                return;
            }
        };
        let (texture, preview_scale) = preview_texture(ctx, &projected);
        let (w, h) = projected.dimensions();
        if let Some(state) = &mut self.image {
            state.image = projected;
            state.intensity = None;
            state.texture = texture;
            state.original = (w, h);
            state.preview_scale = preview_scale;
            state.result = None;
            state.cloud = None;
            state.qc = None;
        }
        self.status = format!("Projektion aus {} Ebenen.", images.len());
        self.run_analysis(ctx);
    }

    fn align_channels(&mut self, ctx: &egui::Context) {
        let Some(image) = &mut self.image else {
            return;
        };
        let (w, h) = image.image.dimensions();
        let red = channel_values(&image.image, Channel::Red, None);
        let green = channel_values(&image.image, Channel::Green, None);
        let (dx, dy, score) = analizez_core::best_shift(&red, &green, w, h, 8);
        if dx == 0 && dy == 0 {
            self.status = format!("Kanäle stehen schon übereinander (Score {score:.3}).");
            return;
        }
        let source = image.image.clone();
        for y in 0..h {
            for x in 0..w {
                let sx = x as i32 + dx;
                let sy = y as i32 + dy;
                if sx >= 0 && sy >= 0 && sx < w as i32 && sy < h as i32 {
                    let pixel = source.get_pixel(sx as u32, sy as u32);
                    let mut target = *image.image.get_pixel(x, y);
                    target[1] = pixel[1];
                    image.image.put_pixel(x, y, target);
                }
            }
        }
        let (texture, preview_scale) = preview_texture(ctx, &image.image);
        image.texture = texture;
        image.preview_scale = preview_scale;
        self.status = format!("Grün um ({dx}, {dy}) px verschoben · Score {score:.3}");
        self.run_analysis(ctx);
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
        let before_params = self.params.clone();
        if self.dark != self.applied_dark {
            self.apply_theme(ctx);
        }
        self.update.poll();

        let mut batch_finished = None;
        if let Some(handle) = &mut self.batch {
            while let Some(event) = handle.poll() {
                match event {
                    BatchEvent::Finished(summary) => batch_finished = Some(Ok(summary)),
                    BatchEvent::Failed(error) => batch_finished = Some(Err(error)),
                    BatchEvent::Progress { .. } => {}
                }
            }
        }
        if let Some(result) = batch_finished {
            self.batch = None;
            self.batch_message = match result {
                Ok(summary) => format!(
                    "Fertig: {} Bilder, {} Objekte{} · CSVs im Ordner",
                    summary.images,
                    summary.objects,
                    if summary.failed.is_empty() {
                        String::new()
                    } else {
                        format!(", {} Fehler", summary.failed.len())
                    }
                ),
                Err(error) => format!("Stapel abgebrochen: {error}"),
            };
        }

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
        if self.params != before_params {
            self.undo_params = Some(before_params);
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::Z)) {
            if let Some(params) = self.undo_params.take() {
                self.params = params;
                self.set_size_fields();
                self.run_analysis(ctx);
                self.status = "Einstellungen zurückgenommen.".to_string();
            }
        }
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
        let session = Session {
            params: Some(self.params.clone()),
            blind: self.blind,
            group: self.group.clone(),
        };
        if let Ok(text) = serde_json::to_string(&session) {
            storage.set_string(SESSION_KEY, text);
        }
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
    stats: &ImageStats,
    cloud: &CloudStats,
    ripley: &[RipleyPoint],
    qc: Option<&Qc>,
    uniformity: f32,
    factor: f32,
    unit: &str,
) {
    let mut values: Vec<f32> = blobs.iter().map(|blob| blob.d_eq * factor).collect();
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let count = values.len();

    let cards = [
        ("Kügelchen", stats.count.to_string(), String::new()),
        ("Ø Durchmesser", fmt_de(stats.mean_d * factor, 2), unit.to_string()),
        ("Median", fmt_de(stats.median_d * factor, 2), unit.to_string()),
        ("SD", fmt_de(stats.sd_d * factor, 2), unit.to_string()),
        ("CV", fmt_de(stats.cv_percent, 1), "%".to_string()),
        (
            "D10 / D50 / D90",
            format!(
                "{:.1}/{:.1}/{:.1}",
                stats.d10 * factor,
                stats.d50 * factor,
                stats.d90 * factor
            ),
            unit.to_string(),
        ),
        ("Bedeckung", fmt_de(stats.coverage_percent, 1), "%".to_string()),
        ("Dichte", fmt_de(stats.density_per_mm2, 0), "/mm²".to_string()),
    ];
    egui::Grid::new("stats-grid")
        .num_columns(4)
        .spacing([8.0, 8.0])
        .show(ui, |ui| {
            for (index, (label, value, card_unit)) in cards.iter().enumerate() {
                metric(ui, label, value, card_unit);
                if index % 4 == 3 {
                    ui.end_row();
                }
            }
        });
    if let Some(qc) = qc {
        ui.add_space(6.0);
        let color = match qc.grade {
            0 => Color32::from_rgb(16, 150, 120),
            1 => Color32::from_rgb(196, 140, 30),
            _ => Color32::from_rgb(200, 70, 60),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("QC: {}", qc.grade_label())).strong().color(color));
            ui.label(
                RichText::new(format!(
                    "Fokus {:.0} · gesättigt {:.1} % · Randobjekte {} · {}",
                    qc.focus,
                    qc.saturated_percent,
                    qc.border_objects,
                    if qc.flags.is_empty() {
                        "keine Warnung".to_string()
                    } else {
                        qc.flags.join(", ")
                    }
                ))
                .small(),
            );
        });
    }
    ui.add_space(10.0);

    ui.columns(2, |columns| {
        histogram(&mut columns[0], &values, unit, count);
        cloud_panel(&mut columns[1], cloud, ripley, uniformity, factor, unit);
    });
    ui.add_space(10.0);
    table(ui, blobs, factor, unit);
}

fn metric(ui: &mut Ui, label: &str, value: &str, unit: &str) {
    ui.group(|ui| {
        ui.set_min_width(96.0);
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

fn cloud_panel(
    ui: &mut Ui,
    cloud: &CloudStats,
    ripley: &[RipleyPoint],
    uniformity: f32,
    factor: f32,
    unit: &str,
) {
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
        if !ripley.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new("Ripley's K").strong());
            ui.label(
                RichText::new(
                    "L(r) − r über dem Abstand r: positiv = Klumpen, nahe 0 = zufällig, negativ = gleichmäßig.",
                )
                .small()
                .weak(),
            );
            egui::Grid::new("ripley-grid")
                .num_columns(3)
                .spacing([10.0, 3.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("r").small().strong());
                    ui.label(RichText::new("K").small().strong());
                    ui.label(RichText::new("L−r").small().strong());
                    ui.end_row();
                    for point in ripley {
                        ui.label(
                            RichText::new(format!("{:.1} {}", point.radius * factor, unit))
                                .monospace()
                                .small(),
                        );
                        ui.label(RichText::new(fmt_de(point.k * factor * factor, 1)).monospace().small());
                        ui.label(RichText::new(fmt_de(point.l_minus_r * factor, 2)).monospace().small());
                        ui.end_row();
                    }
                });
        }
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
                ScrollArea::horizontal().show(ui, |ui| {
                egui::Grid::new("blob-table")
                    .striped(true)
                    .num_columns(11)
                    .spacing([12.0, 4.0])
                    .show(ui, |ui| {
                        for header in [
                            "Nr.",
                            "Ø",
                            "Feret min–max",
                            "Umfang",
                            "Fläche",
                            "Rundheit",
                            "Solidität",
                            "Aspekt",
                            "Mittel",
                            "Max",
                            "Gruppe",
                        ] {
                            ui.strong(header);
                        }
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
                                    "{}–{} {}",
                                    fmt_de(blob.feret_min * factor, 2),
                                    fmt_de(blob.feret_max * factor, 2),
                                    unit
                                ))
                                .monospace(),
                            );
                            ui.label(
                                RichText::new(format!("{:.1} {}", blob.perimeter * factor, unit))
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
                            ui.label(RichText::new(fmt_de(blob.roundness, 2)).monospace());
                            ui.label(RichText::new(fmt_de(blob.solidity, 2)).monospace());
                            ui.label(RichText::new(fmt_de(blob.aspect, 2)).monospace());
                            ui.label(RichText::new(fmt_de(blob.mean_intensity, 1)).monospace());
                            ui.label(RichText::new(fmt_de(blob.max_intensity, 1)).monospace());
                            ui.label(blob.group.to_string());
                            ui.end_row();
                        }
                    });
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

fn channel_choices() -> [(Channel, &'static str); 4] {
    [
        (Channel::Luma, "Helligkeit"),
        (Channel::Red, "Rot"),
        (Channel::Green, "Grün"),
        (Channel::Blue, "Blau"),
    ]
}

fn channel_values(
    image: &image::RgbaImage,
    channel: Channel,
    raw: Option<&[f32]>,
) -> Vec<f32> {
    if channel == Channel::Luma {
        if let Some(raw) = raw {
            if raw.len() == image.width() as usize * image.height() as usize {
                return raw.to_vec();
            }
        }
    }
    image
        .pixels()
        .map(|pixel| match channel {
            Channel::Luma => {
                0.299 * pixel[0] as f32 + 0.587 * pixel[1] as f32 + 0.114 * pixel[2] as f32
            }
            Channel::Red => pixel[0] as f32,
            Channel::Green => pixel[1] as f32,
            Channel::Blue => pixel[2] as f32,
        })
        .collect()
}

fn preview_texture(
    ctx: &egui::Context,
    image: &image::RgbaImage,
) -> (egui::TextureHandle, f32) {
    let (w, h) = image.dimensions();
    let max_side = 2048u32;
    let scale = (max_side as f32 / w.max(h) as f32).min(1.0);
    let pw = ((w as f32 * scale).round() as u32).max(1);
    let ph = ((h as f32 * scale).round() as u32).max(1);
    let preview = if pw != w || ph != h {
        image::imageops::resize(image, pw, ph, image::imageops::FilterType::Triangle)
    } else {
        image.clone()
    };
    let texture = ctx.load_texture(
        "image",
        egui::ColorImage::from_rgba_unmultiplied([pw as usize, ph as usize], preview.as_raw()),
        egui::TextureOptions::LINEAR,
    );
    (texture, pw as f32 / w as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_is_small_but_the_analysis_image_stays_full() {
        let image = image::RgbaImage::from_pixel(3200, 100, image::Rgba([10, 20, 30, 255]));
        let ctx = egui::Context::default();
        let (texture, scale) = preview_texture(&ctx, &image);
        assert_eq!(image.dimensions(), (3200, 100));
        assert_eq!(texture.size(), [2048, 64]);
        assert!(scale < 1.0 && scale > 0.5);
    }
}

fn parse_values(text: &str) -> Vec<f32> {
    text.split(|character: char| {
        character.is_whitespace() || character == ',' || character == ';'
    })
    .filter_map(|value| {
        let value = value.trim().replace(',', ".");
        value.parse::<f32>().ok().filter(|value| value.is_finite())
    })
    .collect()
}

