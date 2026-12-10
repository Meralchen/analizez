use crate::ai::AiPanel;
use crate::batch::{self, BatchEvent};
use crate::export;
use crate::image_view::{ImageState, RoiTool};
use crate::import;
use crate::protocol::Protocol;
use crate::report;
use crate::update::UpdateChecker;
use analizez_core::{
    colocalization, image_stats, protein_stats, Blob, Channel, CloudStats, ColocStats, Comparison,
    ImageStats, Params, Polarity, ProteinStats, Qc, RipleyPoint, Roi,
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
const LANGUAGE_KEY: &str = "analizez-language";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Session {
    params: Option<Params>,
    blind: bool,
    group: String,
    image_path: Option<String>,
    #[serde(default)]
    rois: Vec<Roi>,
    #[serde(default)]
    roi_exclude: bool,
    #[serde(default)]
    slice_um: String,
    #[serde(default)]
    flat_field: bool,
    #[serde(default = "default_flat_radius")]
    flat_radius: u32,
}

fn default_flat_radius() -> u32 {
    40
}
const NOTE: &str = "analizez ist aus dem Fiji-Makro meiner Schwester entstanden. Ein Lichtmikroskop zeigt Fetttröpfchen und Partikel, keine einzelnen Moleküle. Alle Berechnungen laufen lokal, die Bilder bleiben auf diesem Gerät.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Analyse,
    Ki,
    Qc,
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
    batch_folder: String,
    roi_exclude: bool,
    flat_field: bool,
    flat_radius: u32,
    flat_preview: Option<(egui::TextureHandle, egui::TextureHandle)>,
    flat_candidate: Option<image::RgbaImage>,
    slice_input: String,
    blind: bool,
    group: String,
    group_a_text: String,
    group_b_text: String,
    comparison: Option<Comparison>,
    fiji_table: Option<analizez_core::FijiTable>,
    fiji_area_col: usize,
    fiji_diam_col: usize,
    fiji_group_col: Option<usize>,
    fiji_name: String,
    batch_items: Vec<batch::BatchImage>,
    qc_only_problems: bool,
    undo_params: Option<Params>,
    lang: analizez_core::Lang,
    example: Option<ExampleRun>,
    example_index: usize,
}

#[derive(Clone, Debug)]
struct ExampleRun {
    name: String,
    index: usize,
    expected: usize,
    measured: usize,
    expected_um: f32,
    measured_um: f32,
    passed: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dark = cc
            .storage
            .and_then(|storage| storage.get_string(THEME_KEY))
            .map(|value| value == "dark")
            .unwrap_or(false);

        let lang = cc
            .storage
            .and_then(|storage| storage.get_string(LANGUAGE_KEY))
            .map(|value| analizez_core::Lang::from_code(&value))
            .unwrap_or(analizez_core::Lang::De);
        crate::text::set_lang(lang);
        let session: Session = cc
            .storage
            .and_then(|storage| storage.get_string(SESSION_KEY))
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let saved_path = session.image_path.clone();
        let saved_rois = session.rois.clone();
        let saved_params = session.params.clone();
        let mut app = Self {
            tab: Tab::Analyse,
            dark,
            applied_dark: false,
            params: session.params.unwrap_or_default(),
            image: None,
            ai: AiPanel::new(),
            status: crate::text::t("Bild laden, um zu starten.").to_string(),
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
            batch_folder: String::new(),
            roi_exclude: session.roi_exclude,
            flat_field: session.flat_field,
            flat_radius: session.flat_radius.max(1),
            flat_preview: None,
            flat_candidate: None,
            slice_input: session.slice_um,
            blind: session.blind,
            group: if session.group.is_empty() {
                "A".to_string()
            } else {
                session.group
            },
            group_a_text: String::new(),
            group_b_text: String::new(),
            comparison: None,
            fiji_table: None,
            fiji_area_col: 0,
            fiji_diam_col: 0,
            fiji_group_col: None,
            fiji_name: String::new(),
            batch_items: Vec::new(),
            qc_only_problems: false,
            undo_params: None,
            lang,
            example: None,
            example_index: 0,
        };
        app.apply_theme(&cc.egui_ctx);
        if let Some(path) = saved_path {
            let path = PathBuf::from(path);
            if path.exists() {
                app.load_path(&cc.egui_ctx, &path);
                if let Some(params) = saved_params {
                    app.params = params;
                    app.set_size_fields();
                }
                if let Some(image) = &mut app.image {
                    image.rois = saved_rois;
                    image.roi_areas = image
                        .rois
                        .iter()
                        .map(|roi| roi.area_px(image.original.0, image.original.1))
                        .collect();
                }
                app.run_analysis(&cc.egui_ctx);
                app.status = if app.image.as_ref().is_some_and(|image| !image.rois.is_empty()) {
                    "Sitzung wiederhergestellt: Bild und ROIs geladen.".to_string()
                } else {
                    "Sitzung wiederhergestellt: Bild und Einstellungen geladen.".to_string()
                };
            }
        }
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
                            RichText::new(crate::text::t(
                                "Fettkugeln und Partikel in Mikroskopbildern messen",
                            ))
                            .small()
                            .weak(),
                        );
                    });
                    ui.add_space(20.0);
                    ui.selectable_value(
                        &mut self.tab,
                        Tab::Analyse,
                        crate::text::t("Analyse"),
                    );
                    ui.selectable_value(&mut self.tab, Tab::Ki, crate::text::t("KI"));
                    ui.selectable_value(
                        &mut self.tab,
                        Tab::Qc,
                        crate::text::t("Stapel-QC"),
                    );
                    ui.separator();
                    if ui
                        .selectable_label(self.lang == analizez_core::Lang::De, "DE")
                        .clicked()
                    {
                        self.set_language(analizez_core::Lang::De);
                    }
                    if ui
                        .selectable_label(self.lang == analizez_core::Lang::En, "EN")
                        .clicked()
                    {
                        self.set_language(analizez_core::Lang::En);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button(if self.dark { "☀" } else { "☾" })
                            .on_hover_text(crate::text::t(if self.dark {
                                "Helles Design"
                            } else {
                                "Dunkles Design"
                            }))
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
                        section_title(ui, crate::text::t("BILD"));
                        if ui.button(crate::text::t("Bild wählen …")).clicked() {
                            self.pick_image(ctx);
                        }
                        ui.add_space(2.0);
                        if ui.button(crate::text::t("Beispielbild laden")).clicked() {
                            self.load_demo(ctx);
                        }
                        if ui.button(crate::text::t("Beispiel laden")).clicked() {
                            let next = (self.example_index + 1) % 3;
                            self.load_example(ctx, next);
                        }
                        if self.image.is_some() {
                            ui.add_space(2.0);
                            if ui.button(crate::text::t("Zurücksetzen")).clicked() {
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
                                            .text(crate::text::t("Ebene")),
                                    )
                                    .on_hover_text(crate::text::t("Z-Stapel oder Kanal: eine Ebene auswählen"))
                                    .changed()
                                {
                                    self.page = page.saturating_sub(1);
                                    self.reload_page(ctx);
                                }
                                ui.label(
                                    RichText::new(tf!(
                                        "{} Ebenen · Ebene {} von {}",
                                        "{} planes · plane {} of {}",
                                        self.pages,
                                        self.page + 1,
                                        self.pages
                                    ))
                                    .small()
                                    .weak(),
                                );
                                ui.horizontal(|ui| {
                                    if ui.button(crate::text::t("Max-Projektion")).clicked() {
                                        self.project_stack(ctx, analizez_core::Projection::Maximum);
                                    }
                                    if ui.button(crate::text::t("Summen-Projektion")).clicked() {
                                        self.project_stack(ctx, analizez_core::Projection::Sum);
                                    }
                                });
                            }
                        }

                        ui.separator();
                        section_title(ui, crate::text::t("MASSSTAB"));
                        ui.horizontal(|ui| {
                            ui.label(crate::text::t("µm pro Pixel"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.scale_input)
                                    .desired_width(78.0),
                            );
                            if ui.button(crate::text::t("Übernehmen")).clicked() {
                                self.apply_scale_text(ctx);
                            }
                        });
                        if let Some(image) = &self.image {
                            let source = if image.scale_source.is_empty() {
                                "kein Maßstab"
                            } else {
                                image.scale_source.as_str()
                            };
                            ui.label(RichText::new(scale_source_label(source)).small().weak());
                        }
                        let calibrating =
                            self.image.as_ref().is_some_and(|image| image.calibrating);
                        ui.horizontal(|ui| {
                            if ui.button(crate::text::t("Maßstab zeichnen")).clicked() {
                                self.start_calibration();
                            }
                            if calibrating && ui.button(crate::text::t("Abbruch")).clicked() {
                                self.cancel_calibration();
                            }
                        });

                        if calibrating {
                            if let Some(image) = &self.image {
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(crate::text::t(
                                        "Zwei Punkte auf einer bekannten Strecke setzen.",
                                    ))
                                    .small(),
                                );
                                let readout = match image.calib_points.len() {
                                    0 => crate::text::t("Punkt 1 von 2 setzen.").to_string(),
                                    1 => crate::text::t("Punkt 1 gesetzt. Jetzt Punkt 2 setzen.")
                                        .to_string(),
                                    _ => {
                                        let a = image.calib_points[0];
                                        let b = image.calib_points[1];
                                        tf!(
                                            "Strecke: {:.1} px. Länge in µm eintragen.",
                                            "Distance: {:.1} px. Enter the length in µm.",
                                            (b - a).length()
                                        )
                                    }
                                };
                                ui.label(RichText::new(readout).small().monospace());
                                ui.horizontal(|ui| {
                                    ui.label(crate::text::t("Strecke in µm"));
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.calib_length)
                                            .desired_width(70.0),
                                    );
                                    if ui.button(crate::text::t("Setzen")).clicked() {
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
                                                if high {
                                                    crate::text::t(" · aus Text")
                                                } else {
                                                    crate::text::t(" · prüfen")
                                                }
                                            ))
                                            .small()
                                            .weak(),
                                        );
                                        if ui.button(crate::text::t("Übernehmen")).clicked() {
                                            self.apply_scale(Some(scale), &source, ctx, true);
                                        }
                                    });
                                }
                            }
                            if !rows.is_empty() {
                                egui::CollapsingHeader::new(crate::text::t("Bilddetails"))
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
                                    RichText::new(tf!(
                                        "Vergrößerung {}×",
                                        "Magnification {}×",
                                        magnification
                                    ))
                                        .small()
                                        .weak(),
                                );
                            }
                        }

                        ui.separator();
                        section_title(ui, crate::text::t("ROI"));
                        let tool = self.image.as_ref().and_then(|image| image.roi_tool);
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(tool == Some(RoiTool::Rect), crate::text::t("Rechteck"))
                                .clicked()
                            {
                                if let Some(image) = &mut self.image {
                                    image.roi_tool = Some(RoiTool::Rect);
                                }
                            }
                            if ui
                                .selectable_label(tool == Some(RoiTool::Ellipse), crate::text::t("Ellipse"))
                                .clicked()
                            {
                                if let Some(image) = &mut self.image {
                                    image.roi_tool = Some(RoiTool::Ellipse);
                                }
                            }
                            if ui
                                .selectable_label(tool == Some(RoiTool::Freehand), crate::text::t("Freihand"))
                                .clicked()
                            {
                                if let Some(image) = &mut self.image {
                                    image.roi_tool = Some(RoiTool::Freehand);
                                    image.roi_freehand_clear();
                                }
                            }
                        });
                        if tool.is_some() {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut self.roi_exclude, crate::text::t("Als Ausschlussfläche"));
                                if let Some(image) = &mut self.image {
                                    image.roi_exclude = self.roi_exclude;
                                    if ui.button(crate::text::t("Fertig")).clicked() {
                                        image.roi_tool = None;
                                        image.roi_freehand_clear();
                                    }
                                }
                            });
                            ui.label(
                                RichText::new(if tool == Some(RoiTool::Freehand) {
                                    crate::text::t(
                                        "Klicken setzt Punkte, Doppelklick schließt das Polygon.",
                                    )
                                } else {
                                    crate::text::t(
                                        "Im Bild aufziehen. Mehrere Regionen sind möglich.",
                                    )
                                })
                                .small()
                                .weak(),
                            );
                        }
                        let mut delete: Option<usize> = None;
                        let mut select: Option<usize> = None;
                        let mut restore = false;
                        let mut clear = false;
                        if let Some(image) = &self.image {
                            if image.rois.is_empty() {
                                ui.label(RichText::new(crate::text::t("Keine Region gesetzt.")).small().weak());
                            }
                            ScrollArea::vertical().max_height(130.0).show(ui, |ui| {
                                for (index, roi) in image.rois.iter().enumerate() {
                                    let area = image.roi_areas.get(index).copied().unwrap_or(0);
                                    let text = format!(
                                        "{} {} · {} px²",
                                        index + 1,
                                        roi_kind(&roi.shape),
                                        area
                                    );
                                    ui.horizontal(|ui| {
                                        if ui
                                            .selectable_label(image.selected_roi == Some(index), text)
                                            .clicked()
                                        {
                                            select = Some(index);
                                        }
                                        if ui.small_button("×").on_hover_text(crate::text::t("Region löschen")).clicked() {
                                            delete = Some(index);
                                        }
                                        if roi.exclude {
                                            ui.colored_label(Color32::from_rgb(200, 90, 80), "Loch");
                                        }
                                    });
                                }
                            });
                            restore = !image.deleted_rois.is_empty();
                            clear = !image.rois.is_empty();
                        }
                        ui.horizontal(|ui| {
                            if ui.button(crate::text::t("Region wiederherstellen")).clicked() && restore {
                                if let Some(image) = &mut self.image {
                                    image.record_roi_state();
                                    if let Some(roi) = image.deleted_rois.pop() {
                                        let area = roi.area_px(image.original.0, image.original.1);
                                        image.roi_areas.push(area);
                                        image.rois.push(roi);
                                        image.selected_roi = Some(image.rois.len() - 1);
                                    }
                                }
                                self.run_analysis(ctx);
                            }
                            if ui.button(crate::text::t("Alle löschen")).clicked() && clear {
                                if let Some(image) = &mut self.image {
                                    image.record_roi_state();
                                    image.deleted_rois.append(&mut image.rois);
                                    image.roi_areas.clear();
                                    image.selected_roi = None;
                                }
                                self.run_analysis(ctx);
                            }
                        });
                        if let (Some(index), Some(image)) = (select, self.image.as_mut()) {
                            image.selected_roi = Some(index);
                        }
                        if let Some(index) = delete {
                            if let Some(image) = &mut self.image {
                                image.record_roi_state();
                                if index < image.rois.len() {
                                    image.deleted_rois.push(image.rois.remove(index));
                                }
                                if index < image.roi_areas.len() {
                                    image.roi_areas.remove(index);
                                }
                                image.selected_roi = None;
                            }
                            self.run_analysis(ctx);
                        }
                        ui.horizontal(|ui| {
                            if ui.button(crate::text::t("Maske PNG")).clicked() {
                                self.export_roi_mask(false);
                            }
                            if ui.button(crate::text::t("Maske TIFF")).clicked() {
                                self.export_roi_mask(true);
                            }
                            if ui.button(crate::text::t("ROIs als ZIP")).clicked() {
                                self.export_roi_zip();
                            }
                        });

                        ui.separator();
                        section_title(ui, crate::text::t("FLAT-FIELD"));
                        let mut flat = self.flat_field;
                        if ui
                            .checkbox(
                                &mut flat,
                                crate::text::t("Hintergrund beleuchten (Flat-Field)"),
                            )
                            .changed()
                        {
                            self.flat_field = flat;
                            if flat {
                                self.open_flat_preview(ctx);
                            } else {
                                self.restore_flat(ctx);
                            }
                        }
                        if ui
                            .add_sized(
                                [220.0, 22.0],
                                egui::Button::new(crate::text::t("Vorschau vorher/nachher")),
                            )
                            .clicked()
                        {
                            self.open_flat_preview(ctx);
                        }

                        ui.separator();
                        section_title(ui, crate::text::t("VOLUMEN (Z-STAPEL)"));
                        ui.label(
                            RichText::new(tf!(
                                "Ebenen in der Datei: {}",
                                "Planes in the file: {}",
                                self.pages
                            ))
                                .small()
                                .weak(),
                        );
                        ui.horizontal(|ui| {
                            ui.label(crate::text::t("Schichtdicke"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.slice_input)
                                    .desired_width(64.0)
                                    .hint_text("µm"),
                            );
                            if let Some(slice) = self
                                .image
                                .as_ref()
                                .and_then(|image| image.meta.as_ref())
                                .and_then(|meta| meta.slice_um)
                            {
                                if ui.small_button(crate::text::t("aus Metadaten")).clicked() {
                                    self.slice_input = fmt_input(slice);
                                }
                            }
                        });
                        if let Some(image) = &self.image {
                            if let Some(result) = &image.result {
                                let slice = parse_number(&self.slice_input);
                                if slice > 0.0 && image.scale_file.is_some() {
                                    let area: f32 = result.blobs.iter().map(|blob| blob.area).sum();
                                    let area_um2 = area * image.factor() * image.factor();
                                    let volume = area_um2 * slice;
                                    ui.label(
                                        RichText::new(format!(
                                            "{:.1} µm² × {:.2} µm = {:.1} µm³",
                                            area_um2, slice, volume
                                        ))
                                        .small(),
                                    );
                                }
                            }
                        }

                        ui.separator();
                        section_title(ui, crate::text::t("ERKENNUNG"));
                        let mut rerun = false;
                        ui.horizontal(|ui| {
                            ui.label(crate::text::t("Kontrast"));
                            egui::ComboBox::from_id_salt("polarity")
                                .selected_text(polarity_label(&self.params.polarity))
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_value(
                                            &mut self.params.polarity,
                                            Polarity::Auto,
                                            crate::text::t("Automatisch"),
                                        )
                                        .clicked()
                                    {
                                        rerun = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut self.params.polarity,
                                            Polarity::Dark,
                                            crate::text::t("Dunkle Kügelchen auf hell"),
                                        )
                                        .clicked()
                                    {
                                        rerun = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut self.params.polarity,
                                            Polarity::Bright,
                                            crate::text::t("Helle Kügelchen auf dunkel"),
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
                                    .text(crate::text::t("Schwelle")),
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
                            ui.label(crate::text::t("Min."));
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
                            ui.label(crate::text::t("Max."));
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
                                    .text(crate::text::t("Rundheit"))
                                    .max_decimals(2),
                            )
                            .on_hover_text(crate::text::t("1 = Kreis; kleinere Werte lassen unregelmäßige Objekte zu"))
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut self.params.min_solidity, 0.0..=1.0)
                                    .text(crate::text::t("Solidität"))
                                    .max_decimals(2),
                            )
                            .on_hover_text(crate::text::t("Fläche geteilt durch die Fläche der konvexen Hülle; 1 = kompakt"))
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .add(
                                egui::Slider::new(&mut self.params.max_aspect, 0.0..=8.0)
                                    .text(crate::text::t("Max. Seitenverhältnis (0 = aus)"))
                                    .max_decimals(1),
                            )
                            .on_hover_text(crate::text::t("Feret max geteilt durch Feret min; kleine Werte fordern runde Objekte"))
                            .changed()
                        {
                            rerun = true;
                        }
                        ui.horizontal(|ui| {
                            ui.label(crate::text::t("Kanal"));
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
                                                crate::text::t(label),
                                            )
                                            .clicked()
                                        {
                                            rerun = true;
                                        }
                                    }
                                });
                        });
                        if ui
                            .checkbox(
                                &mut self.params.split,
                                crate::text::t("Zusammenklebende Kügelchen trennen"),
                            )
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.params.flatten,
                                crate::text::t("Unruhigen Hintergrund ausgleichen"),
                            )
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.params.exclude_border,
                                crate::text::t("Angeschnittene Kügelchen am Rand auslassen"),
                            )
                            .changed()
                        {
                            rerun = true;
                        }
                        if ui.button(crate::text::t("Standard")).clicked() {
                            self.reset_params(ctx);
                        }
                        if rerun {
                            self.run_analysis(ctx);
                        }

                        self.protein_ui(ui);
                        self.batch_ui(ui);
                        self.protocol_ui(ui, ctx);

                        ui.separator();
                        section_title(ui, crate::text::t("ANSICHT"));
                        ui.checkbox(&mut self.show_mask, crate::text::t("Schwellenfläche (gelb)"));
                        ui.checkbox(&mut self.show_cloud, crate::text::t("Wolkenkarte (blau)"));
                        ui.checkbox(&mut self.show_ids, crate::text::t("Nummern anzeigen"));
                        if ui
                            .add(
                                egui::Slider::new(&mut self.zoom, 100.0..=400.0)
                                    .text(crate::text::t("Zoom"))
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
            if self.tab == Tab::Qc {
                self.qc_overview_ui(ui, ctx);
            } else if self.image.is_none() {
                self.empty_state(ui, ctx);
            } else {
                match self.tab {
                    Tab::Analyse => {
                        ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.analyse_ui(ui));
                    }
                    Tab::Ki => self.ki_ui(ui),
                    Tab::Qc => {}
                }
            }
        });
    }

    fn qc_overview_ui(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(crate::text::t("QC-Übersicht")).size(20.0).strong());
            if !self.batch_items.is_empty() {
                let red = self.batch_items.iter().filter(|item| item.grade >= 2).count();
                let yellow = self
                    .batch_items
                    .iter()
                    .filter(|item| item.grade == 1)
                    .count();
                ui.label(
                    RichText::new(tf!(
                        "{} Bilder · {} rot · {} gelb",
                        "{} images · {} red · {} yellow",
                        self.batch_items.len(),
                        red,
                        yellow
                    ))
                    .small()
                    .weak(),
                );
            }
        });
        ui.label(
            RichText::new(crate::text::t("Ampel pro Bild. Klick auf den Namen öffnet das Bild."))
                .small()
                .weak(),
        );
        if self.batch_items.is_empty() {
            ui.add_space(12.0);
            ui.label(crate::text::t("Noch keine Stapelauswertung. Links unter Stapelverarbeitung einen Ordner starten."));
            return;
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.qc_only_problems, crate::text::t("Nur problematische Bilder"));
            if ui.button(crate::text::t("Alle anzeigen")).clicked() {
                self.qc_only_problems = false;
            }
        });
        ui.separator();
        let mut open: Option<PathBuf> = None;
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("qc-overview-grid")
                .striped(true)
                .num_columns(5)
                .show(ui, |ui| {
                    ui.label(RichText::new(crate::text::t("Ampel")).strong());
                    ui.label(RichText::new(crate::text::t("Bild")).strong());
                    ui.label(RichText::new(crate::text::t("Objekte")).strong());
                    ui.label(RichText::new(crate::text::t("Grund / Warnung")).strong());
                    ui.label(RichText::new(crate::text::t("Ordner")).strong());
                    ui.end_row();
                    for item in &self.batch_items {
                        if self.qc_only_problems && item.grade == 0 {
                            continue;
                        }
                        let color = match item.grade {
                            0 => Color32::from_rgb(46, 190, 120),
                            1 => Color32::from_rgb(235, 185, 60),
                            _ => Color32::from_rgb(228, 88, 76),
                        };
                        let (dot, response) =
                            ui.allocate_exact_size(egui::vec2(14.0, 14.0), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 6.0, color);
                        response.on_hover_text(crate::text::grade(item.grade));
                        if ui.link(&item.name).clicked() {
                            open = Some(item.path.clone());
                        }
                        ui.label(item.objects.to_string());
                        let reason = crate::text::qc_flag(&item.reason);
                        ui.label(
                            RichText::new(if item.grade >= 2 {
                                tf!("rot: {}", "red: {}", reason)
                            } else {
                                reason
                            })
                            .small(),
                        );
                        ui.label(
                            RichText::new(
                                item.path
                                    .parent()
                                    .and_then(|path| path.file_name())
                                    .and_then(|name| name.to_str())
                                    .unwrap_or("–"),
                            )
                            .small()
                            .weak(),
                        );
                        ui.end_row();
                    }
                });
        });
        if let Some(path) = open {
            self.load_path(ctx, &path);
            self.tab = Tab::Analyse;
        }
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
                    ui.label(crate::text::t("Bild laden, um Kandidaten zu labeln."));
                    return;
                };
                let Some(result) = image.result.as_ref() else {
                    ui.label(crate::text::t("Erst ein Bild analysieren."));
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
                RichText::new(crate::text::t("Mikroskopbild hier ablegen"))
                    .size(22.0)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(crate::text::t(
                "Das Programm findet runde Kügelchen, misst sie und zeigt die Wolkenstruktur.",
            ));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button(crate::text::t("Bild wählen")).clicked() {
                    self.pick_image(ctx);
                }
                if ui.button(crate::text::t("Beispiel ansehen")).clicked() {
                    self.load_demo(ctx);
                }
                if ui.button(crate::text::t("Beispiel laden")).clicked() {
                    self.load_example(ctx, 0);
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(crate::text::t("JPEG, PNG oder WebP · bleibt lokal im Programm"))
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

        ui.horizontal(|ui| {
            ui.label(RichText::new(crate::text::t("ROI-Werkzeug")).small().strong());
            if ui
                .selectable_label(image.roi_tool == Some(RoiTool::Rect), crate::text::t("Rechteck"))
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Rect);
            }
            if ui
                .selectable_label(image.roi_tool == Some(RoiTool::Ellipse), crate::text::t("Ellipse"))
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Ellipse);
            }
            if ui
                .selectable_label(image.roi_tool == Some(RoiTool::Freehand), crate::text::t("Freihand"))
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Freehand);
                image.roi_freehand_clear();
            }
            if image.roi_tool.is_some() {
                ui.checkbox(&mut image.roi_exclude, crate::text::t("Ausschluss"));
                if ui.button(crate::text::t("Fertig")).clicked() {
                    image.roi_tool = None;
                    image.roi_freehand_clear();
                }
            }
            ui.label(
                RichText::new(tf!(
                    "{} Region(en)",
                    "{} region(s)",
                    image.rois.len()
                ))
                .small()
                .weak(),
            );
            if ui
                .add_enabled(
                    image.roi_history.can_undo(),
                    egui::Button::new(crate::text::t("Rückgängig")),
                )
                .clicked()
            {
                image.undo_roi();
            }
        });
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
        if let Some(run) = &self.example {
            example_panel(ui, run);
        }
        if let Some(scores) = &scores {
            let accepted = image.ai_flags.iter().filter(|value| **value).count();
            ui.label(
                RichText::new(tf!(
                    "KI-Vergleich: {accepted} von {} Kandidaten akzeptiert · grün = akzeptiert, rot = vom Modell verworfen",
                    "AI comparison: {accepted} of {} candidates accepted · green = accepted, red = rejected by the model",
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
                        crate::text::t("Protein Verhältnis"),
                        &fmt_de(protein.ratio, 2),
                        "×",
                    );
                    metric(
                        ui,
                        crate::text::t("Positive Tröpfchen"),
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
                    egui::Button::new(crate::text::t("Messwerte als CSV")),
                )
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_messwerte.csv"))
                    .add_filter(crate::text::t("CSV-Tabelle"), &["csv"])
                    .save_file()
                {
                    match export::csv(&path, &result.blobs, factor, unit) {
                        Ok(()) => self.status = tf!(
                            "Gespeichert: {}",
                            "Saved: {}",
                            path.display()
                        ),
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
            if ui.button(crate::text::t("Kennzahlen als CSV")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_kennzahlen.csv"))
                    .add_filter(crate::text::t("CSV-Tabelle"), &["csv"])
                    .save_file()
                {
                    match export::summary_csv(&path, &image.name, &summaries, factor, unit) {
                        Ok(()) => self.status = tf!(
                            "Gespeichert: {}",
                            "Saved: {}",
                            path.display()
                        ),
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
            if ui.button(crate::text::t("GraphPad/Prism CSV")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_prism.csv"))
                    .add_filter(crate::text::t("CSV-Tabelle"), &["csv"])
                    .save_file()
                {
                    match export::prism_csv(
                        &path,
                        &image.name,
                        &self.group,
                        &result.blobs,
                        factor,
                        unit,
                    ) {
                        Ok(()) => self.status = tf!(
                            "Gespeichert: {}",
                            "Saved: {}",
                            path.display()
                        ),
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
            if ui.button(crate::text::t("Bild als PNG")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_messung.png"))
                    .add_filter(crate::text::t("PNG-Bild"), &["png"])
                    .save_file()
                {
                    match export::png(&path, &image.image, &result.blobs) {
                        Ok(()) => self.status = tf!(
                            "Gespeichert: {}",
                            "Saved: {}",
                            path.display()
                        ),
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
            if ui.button(crate::text::t("PDF-Bericht")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_bericht.pdf"))
                    .add_filter(crate::text::t("PDF"), &["pdf"])
                    .save_file()
                {
                    let methods = analizez_core::methods_text_lang(
                        &params,
                        image.scale_file,
                        result.blobs.len(),
                        self.lang,
                    );
                    let a_values = parse_values(&self.group_a_text);
                    let b_values = parse_values(&self.group_b_text);
                    let comparison = if a_values.len() >= 2 && b_values.len() >= 2 {
                        Some(analizez_core::compare_groups(&a_values, &b_values))
                    } else {
                        self.comparison.clone()
                    };
                    let boxplot = if comparison.is_some() {
                        analizez_core::boxplot_image(&a_values, &b_values, "A", "B").ok()
                    } else {
                        None
                    };
                    let intensity = if params.channel == Channel::Luma {
                        image.intensity.as_deref()
                    } else {
                        None
                    };
                    let repeat = analizez_core::analyze_with_intensity(
                        &image.image,
                        intensity,
                        &params,
                    )
                    .ok()
                    .map(|second| analizez_core::compare(&result, &second));
                    let slice = parse_number(&self.slice_input);
                    let volume = if slice > 0.0 && image.scale_file.is_some() {
                        let area: f32 = result.blobs.iter().map(|blob| blob.area).sum();
                        let area_um2 = area * image.factor() * image.factor();
                        Some((area_um2, self.pages.max(1), area_um2 * slice))
                    } else {
                        None
                    };
                    let extras = report::ReportExtras {
                        comparison,
                        label_a: "A".to_string(),
                        label_b: "B".to_string(),
                        repeat,
                        fingerprint: Some(analizez_core::fingerprint(&params, image.scale_file)),
                        volume,
                        flat_field: self.flat_field,
                        boxplot,
                    };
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
                        self.lang,
                        &extras,
                    ) {
                        Ok(()) => self.status = tf!(
                            "Gespeichert: {}",
                            "Saved: {}",
                            path.display()
                        ),
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
            if ui.button(crate::text::t("Methodentext kopieren")).clicked() {
                let text = analizez_core::methods_text_lang(
                    &params,
                    image.scale_file,
                    result.blobs.len(),
                    self.lang,
                );
                ui.output_mut(|output| output.copied_text = text);
                self.status = crate::text::t("Methodentext in die Zwischenablage kopiert.").to_string();
            }
            if ui.button(crate::text::t("Zweimal prüfen")).clicked() {
                let intensity = if params.channel == Channel::Luma {
                    image.intensity.as_deref()
                } else {
                    None
                };
                match analizez_core::analyze_with_intensity(&image.image, intensity, &params) {
                    Ok(second) => {
                        let report = analizez_core::compare(&result, &second);
                        self.status = tf!(
                            "Wiederholung: {} / {} Objekte · max. Verschiebung {:.3} px · {} · Prüfsumme {}",
                            "Repeat: {} / {} objects · max. shift {:.3} px · {} · checksum {}",
                            report.count_a,
                            report.count_b,
                            report.max_center_shift,
                            if report.identical {
                                crate::text::t("identisch")
                            } else {
                                crate::text::t("abweichend")
                            },
                            analizez_core::fingerprint(&params, image.scale_file)
                        );
                    }
                    Err(error) => self.status = crate::text::error(&error),
                }
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(crate::text::t(NOTE)).small().weak());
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
        ui.horizontal(|ui| {
            ui.label(RichText::new(crate::text::t("ROI-Werkzeug")).small().strong());
            if ui
                .selectable_label(image.roi_tool == Some(RoiTool::Rect), crate::text::t("Rechteck"))
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Rect);
            }
            if ui
                .selectable_label(image.roi_tool == Some(RoiTool::Ellipse), crate::text::t("Ellipse"))
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Ellipse);
            }
            if ui
                .selectable_label(image.roi_tool == Some(RoiTool::Freehand), crate::text::t("Freihand"))
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Freehand);
                image.roi_freehand_clear();
            }
            if image.roi_tool.is_some() {
                ui.checkbox(&mut image.roi_exclude, crate::text::t("Ausschluss"));
                if ui.button(crate::text::t("Fertig")).clicked() {
                    image.roi_tool = None;
                    image.roi_freehand_clear();
                }
            }
            ui.label(
                RichText::new(tf!(
                    "{} Region(en)",
                    "{} region(s)",
                    image.rois.len()
                ))
                .small()
                .weak(),
            );
            if ui
                .add_enabled(
                    image.roi_history.can_undo(),
                    egui::Button::new(crate::text::t("Rückgängig")),
                )
                .clicked()
            {
                image.undo_roi();
            }
        });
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
        let roi = if image.rois.is_empty() {
            None
        } else {
            let (w, h) = image.image.dimensions();
            Some(analizez_core::rasterize(&image.rois, w, h))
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
                let tiles = result.tiles;
                let unit = image.unit();
                let mean_px = if result.blobs.is_empty() {
                    0.0
                } else {
                    result.blobs.iter().map(|blob| blob.d_eq).sum::<f32>()
                        / result.blobs.len() as f32
                };
                let mean_um = mean_px * image.factor();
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
                if let Some(run) = &mut self.example {
                    run.measured = count;
                    run.measured_um = mean_um;
                    run.passed = run.measured == run.expected
                        && (run.measured_um - run.expected_um).abs() <= 0.5;
                }
                let mut status = if split > 0 {
                    tf!(
                        "{} Kügelchen · Schwelle {:.0} · {} Objekte · {} · {} Klumpen getrennt",
                        "{} droplets · threshold {:.0} · {} objects · {} · {} clusters separated",
                        count,
                        threshold,
                        crate::text::t(polarity),
                        unit,
                        split
                    )
                } else {
                    tf!(
                        "{} Kügelchen · Schwelle {:.0} · {} Objekte · {}",
                        "{} droplets · threshold {:.0} · {} objects · {}",
                        count,
                        threshold,
                        crate::text::t(polarity),
                        unit
                    )
                };
                if tiles > 1 {
                    status.push_str(&tf!(" · {} Kacheln", " · {} tiles", tiles));
                }
                self.status = status;
            }
            Err(error) => {
                image.result = None;
                image.cloud = None;
                image.qc = None;
                image.mask_tex = None;
                image.cloud_tex = None;
                self.status = crate::text::error(&error);
            }
        }
    }

    fn protein_ui(&mut self, ui: &mut Ui) {
        ui.separator();
        section_title(ui, crate::text::t("PROTEIN & KOLOKALISATION"));
        ui.horizontal(|ui| {
            ui.label(crate::text::t("Protein-Kanal"));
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
                .text(crate::text::t("Positiv ab Verhältnis"))
                .max_decimals(2),
        )
        .on_hover_text(crate::text::t("Tröpfchen ist positiv, wenn seine mittlere Intensität mindestens so viel Mal über dem Ring um das Tröpfchen liegt"));
        if ui.button(crate::text::t("Protein im Tröpfchen messen")).clicked() {
            self.measure_protein();
        }
        if let Some(stats) = self.protein.clone() {
            ui.label(
                RichText::new(tf!(
                    "Innen {:.0} · Hintergrund {:.0} · Verhältnis {:.2} · positiv {}/{} ({:.0} %)",
                    "Inside {:.0} · background {:.0} · ratio {:.2} · positive {}/{} ({:.0} %)",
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
                .text(crate::text::t("Schwelle A"))
                .max_decimals(0),
        );
        ui.add(
            egui::Slider::new(&mut self.coloc_threshold_b, 0.0..=100.0)
                .text(crate::text::t("Schwelle B"))
                .max_decimals(0),
        );
        if ui.button(crate::text::t("Kolokalisation berechnen")).clicked() {
            self.measure_coloc();
        }
        if ui
            .button(crate::text::t("Kanäle ausrichten"))
            .on_hover_text(crate::text::t("Verschiebt Grün per Kreuzkorrelation auf Rot"))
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
            self.status = crate::text::t("Erst analysieren, dann Protein messen.").to_string();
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
            self.status = crate::text::t("Bitte zwei verschiedene Kanäle wählen.").to_string();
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
        section_title(ui, crate::text::t("STAPELVERARBEITUNG"));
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
            if ui.button(crate::text::t("Abbrechen")).clicked() {
                if let Some(handle) = &self.batch {
                    handle.cancel();
                }
            }
        } else {
            if ui
                .button(crate::text::t("Ganzen Ordner auswerten …"))
                .on_hover_text(crate::text::t("Alle Bilder im Ordner mit den aktuellen Einstellungen messen"))
                .clicked()
            {
                self.start_batch();
            }
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.batch_folder)
                        .desired_width(180.0)
                        .hint_text(crate::text::t("oder Ordnerpfad")),
                );
                if ui.button(crate::text::t("Start")).clicked() && !self.batch_folder.trim().is_empty() {
                    self.start_batch_path(PathBuf::from(self.batch_folder.trim()));
                }
            });
        }
        if !self.batch_message.is_empty() {
            ui.label(RichText::new(&self.batch_message).small().weak());
        }
    }

    fn start_batch(&mut self) {
        let Some(folder) = rfd::FileDialog::new().pick_folder() else {
            return;
        };
        self.start_batch_path(folder);
    }

    fn start_batch_path(&mut self, folder: PathBuf) {
        let protocol = self.current_protocol();
        match batch::start(&folder, protocol, self.lang) {
            Ok(handle) => {
                self.batch = Some(handle);
                self.batch_message = tf!(
                    "Starte Ordner: {}",
                    "Starting folder: {}",
                    folder.display()
                );
            }
            Err(error) => self.batch_message = crate::text::error(&error),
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
        section_title(ui, crate::text::t("PROTOKOLL"));
        ui.label(
            RichText::new(crate::text::t("Einstellungen als JSON sichern, damit eine Auswertung reproduzierbar bleibt."))
                .small()
                .weak(),
        );
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.blind, crate::text::t("Blindmodus (Name verbergen)"));
            ui.label(crate::text::t("Gruppe"));
            ui.add(egui::TextEdit::singleline(&mut self.group).desired_width(40.0));
        });
        ui.horizontal(|ui| {
            if ui.button(crate::text::t("Protokoll speichern …")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name("analizez_protokoll.json")
                    .add_filter(crate::text::t("Protokoll"), &["json"])
                    .save_file()
                {
                    match self.current_protocol().save(&path) {
                        Ok(()) => {
                            self.status = tf!(
                                "Protokoll gespeichert: {}",
                                "Protocol saved: {}",
                                path.display()
                            )
                        }
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
            if ui.button(crate::text::t("Protokoll laden …")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(crate::text::t("Protokoll"), &["json"])
                    .pick_file()
                {
                    match Protocol::load(&path) {
                        Ok(protocol) => self.apply_protocol(protocol, ctx),
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
        });
        if ui.button(crate::text::t("Fiji-CSV laden …")).clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("CSV", &["csv", "txt"])
                .pick_file()
            {
                match std::fs::read_to_string(&path)
                    .map_err(|error| error.to_string())
                    .and_then(|text| analizez_core::fiji_csv::parse(&text))
                {
                    Ok(table) => {
                        self.fiji_area_col = pick_column(&table.header, &["area", "fläche", "flaeche"], 0);
                        self.fiji_diam_col = pick_column(
                            &table.header,
                            &["diam", "d_eq", "equivalent", "feret"],
                            self.fiji_area_col,
                        );
                        self.fiji_group_col = find_column(&table.header, &["group", "gruppe"]);
                        self.fiji_name = path
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or("Fiji-CSV")
                            .to_string();
                        self.status = tf!(
                            "Fiji-CSV: {} Zeilen, {} Spalten. Spalten unten zuordnen.",
                            "Fiji CSV: {} rows, {} columns. Assign columns below.",
                            table.rows.len(),
                            table.header.len()
                        );
                        self.fiji_table = Some(table);
                    }
                    Err(error) => self.status = crate::text::error(&error),
                }
            }
        }
        if let Some(table) = self.fiji_table.clone() {
            ui.collapsing(tf!("Fiji-Tabelle: {}", "Fiji table: {}", self.fiji_name), |ui| {
                let width = table.header.len().max(1);
                ScrollArea::both().max_height(190.0).show(ui, |ui| {
                    egui::Grid::new("fiji-table-grid")
                        .striped(true)
                        .show(ui, |ui| {
                            for header in &table.header {
                                ui.label(RichText::new(header).small().strong());
                            }
                            ui.end_row();
                            for row in table.rows.iter().take(40) {
                                for index in 0..width {
                                    ui.label(
                                        RichText::new(row.get(index).map(String::as_str).unwrap_or(""))
                                            .small()
                                            .monospace(),
                                    );
                                }
                                ui.end_row();
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(crate::text::t("Fläche"));
                    egui::ComboBox::from_id_salt("fiji-area-column")
                        .selected_text(
                            table
                                .header
                                .get(self.fiji_area_col)
                                .map(String::as_str)
                                .unwrap_or("—"),
                        )
                        .show_ui(ui, |ui| {
                            for (index, header) in table.header.iter().enumerate() {
                                ui.selectable_value(&mut self.fiji_area_col, index, header);
                            }
                        });
                    ui.label(crate::text::t("D_eq"));
                    egui::ComboBox::from_id_salt("fiji-diam-column")
                        .selected_text(
                            table
                                .header
                                .get(self.fiji_diam_col)
                                .map(String::as_str)
                                .unwrap_or("—"),
                        )
                        .show_ui(ui, |ui| {
                            for (index, header) in table.header.iter().enumerate() {
                                ui.selectable_value(&mut self.fiji_diam_col, index, header);
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(crate::text::t("Gruppe"));
                    egui::ComboBox::from_id_salt("fiji-group-column")
                        .selected_text(
                            self.fiji_group_col
                                .and_then(|index| table.header.get(index))
                                .map(String::as_str)
                                .unwrap_or("keine"),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.fiji_group_col, None, crate::text::t("keine"));
                            for (index, header) in table.header.iter().enumerate() {
                                ui.selectable_value(&mut self.fiji_group_col, Some(index), header);
                            }
                        });
                });
                let own = self.image.as_ref().and_then(|image| {
                    let result = image.result.as_ref()?;
                    let factor = image.factor();
                    let d: Vec<f32> = result.blobs.iter().map(|blob| blob.d_eq * factor).collect();
                    let area: Vec<f32> = result
                        .blobs
                        .iter()
                        .map(|blob| blob.area * factor * factor)
                        .collect();
                    Some((analizez_core::stats::group(&d), analizez_core::stats::group(&area)))
                });
                let fiji_area = table.column_values(self.fiji_area_col);
                let fiji_diam = table.column_values(self.fiji_diam_col);
                egui::Grid::new("fiji-diff-grid")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label(crate::text::t("Kennzahl"));
                        ui.label(crate::text::t("analizez Median"));
                        ui.label(crate::text::t("Fiji Median"));
                        ui.label(crate::text::t("Abweichung"));
                        ui.end_row();
                        ui.label(crate::text::t("D_eq"));
                        if let Some((d, _)) = &own {
                            let fiji = median(&fiji_diam);
                            ui.label(fmt_de(d.median, 3));
                            ui.label(fmt_de(fiji, 3));
                            ui.label(format!("{:+.3} ({:+.1} %)", fiji - d.median, relative(fiji, d.median)));
                        } else {
                            ui.label("—");
                            ui.label(fmt_de(median(&fiji_diam), 3));
                            ui.label(crate::text::t("kein eigenes Ergebnis"));
                        }
                        ui.end_row();
                        ui.label(crate::text::t("Fläche"));
                        if let Some((_, area)) = &own {
                            let fiji = median(&fiji_area);
                            ui.label(fmt_de(area.median, 1));
                            ui.label(fmt_de(fiji, 1));
                            ui.label(format!("{:+.1} ({:+.1} %)", fiji - area.median, relative(fiji, area.median)));
                        } else {
                            ui.label("—");
                            ui.label(fmt_de(median(&fiji_area), 1));
                            ui.label(crate::text::t("kein eigenes Ergebnis"));
                        }
                        ui.end_row();
                    });
                ui.label(
                    RichText::new(crate::text::t("Fiji-Mittelwerte werden nicht automatisch umgerechnet. Maßstab und Einheit prüfen."))
                        .small()
                        .weak(),
                );
            });
        }
        ui.collapsing(crate::text::t("Gruppenvergleich"), |ui| {
            ui.label(RichText::new(crate::text::t("Werte je Gruppe, getrennt durch Komma oder Leerzeichen.")).small().weak());
            ui.add(
                egui::TextEdit::multiline(&mut self.group_a_text)
                    .desired_rows(2)
                    .hint_text(crate::text::t("Gruppe A")),
            );
            ui.add(
                egui::TextEdit::multiline(&mut self.group_b_text)
                    .desired_rows(2)
                    .hint_text(crate::text::t("Gruppe B")),
            );
            if ui.button(crate::text::t("Vergleichen")).clicked() {
                let a = parse_values(&self.group_a_text);
                let b = parse_values(&self.group_b_text);
                if a.len() < 2 || b.len() < 2 {
                    self.status = crate::text::t("Bitte mindestens zwei Werte je Gruppe eingeben.").to_string();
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
                if ui.button(crate::text::t("Boxplot als PNG")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("analizez_boxplot.png")
                        .add_filter("PNG", &["png"])
                        .save_file()
                    {
                        let a = parse_values(&self.group_a_text);
                        let b = parse_values(&self.group_b_text);
                        match analizez_core::boxplot_png(&path, &a, &b, "A", "B") {
                            Ok(()) => self.status = tf!(
                            "Boxplot: {}",
                            "Box plot: {}",
                            path.display()
                        ),
                            Err(error) => self.status = crate::text::error(&error),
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
        self.status = crate::text::t("Protokoll geladen.").to_string();
    }

    fn pick_image(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(crate::text::t("Bilder"), &["png", "jpg", "jpeg", "webp", "tif", "tiff"])
            .pick_file()
        {
            self.load_path(ctx, &path);
        }
    }

    fn load_path(&mut self, ctx: &egui::Context, path: &Path) {
        let loaded = match import::load(path, 0) {
            Ok(loaded) => loaded,
            Err(error) => {
                self.status = crate::text::error(&format!(
                    "Bild konnte nicht gelesen werden: {error}"
                ));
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
        self.example = None;
        self.page = 0;
        self.pages = loaded.pages.max(1);
        self.image = Some(ImageState {
            image,
            intensity,
            texture,
            pre_flat: None,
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
            rois: Vec::new(),
            roi_areas: Vec::new(),
            deleted_rois: Vec::new(),
            roi_tool: None,
            roi_exclude: self.roi_exclude,
            selected_roi: None,
            roi_dirty: false,
            roi_draft: None,
            roi_freehand: Vec::new(),
            mask_tex: None,
            cloud_tex: None,
            selected: None,
            ai_flags: Vec::new(),
            calibrating: false,
            calib_points: Vec::new(),
            roi_drag: None,
            roi_history: Default::default(),
        });
        self.params = params;
        self.scale_input.clear();
        self.calib_length.clear();
        self.min_size_text.clear();
        self.max_size_text.clear();
        self.protein = None;
        self.coloc = None;
        self.set_size_fields();
        self.status = crate::text::t("Bild geladen. Suche Kügelchen …").to_string();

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
                self.status = crate::text::error(&format!(
                    "Ebene konnte nicht gelesen werden: {error}"
                ));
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

    fn set_language(&mut self, lang: analizez_core::Lang) {
        self.lang = lang;
        crate::text::set_lang(lang);
        self.status = if self.image.is_some() {
            crate::text::t("Sprache geändert.").to_string()
        } else {
            crate::text::t("Bild laden, um zu starten.").to_string()
        };
    }

    fn load_example(&mut self, ctx: &egui::Context, index: usize) {
        let examples = analizez_core::example::examples();
        if examples.is_empty() {
            self.status = crate::text::t("Der Beispielsatz fehlt.").to_string();
            return;
        }
        let index = index % examples.len();
        let example = &examples[index];
        let rgba = example.image.clone();
        let (width, height) = rgba.dimensions();
        let texture = ctx.load_texture(
            "image",
            egui::ColorImage::from_rgba_unmultiplied(
                [width as usize, height as usize],
                rgba.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        );
        let scale = example.scale_um_per_px;
        self.image = Some(ImageState {
            image: rgba,
            pre_flat: None,
            intensity: None,
            texture,
            name: example.name.to_string(),
            original: (width, height),
            preview_scale: 1.0,
            file_per_analysis: 1.0,
            meta: None,
            scale_file: Some(scale),
            scale_source: "Beispiel-Maßstab".to_string(),
            result: None,
            cloud: None,
            qc: None,
            rois: Vec::new(),
            roi_areas: Vec::new(),
            deleted_rois: Vec::new(),
            roi_tool: None,
            roi_exclude: self.roi_exclude,
            selected_roi: None,
            roi_dirty: false,
            roi_draft: None,
            roi_freehand: Vec::new(),
            mask_tex: None,
            cloud_tex: None,
            selected: None,
            ai_flags: Vec::new(),
            calibrating: false,
            calib_points: Vec::new(),
            roi_drag: None,
            roi_history: Default::default(),
        });
        self.example_index = index;
        self.example = Some(ExampleRun {
            name: example.name.to_string(),
            index,
            expected: example.truth.count,
            measured: 0,
            expected_um: example.truth.mean_diameter_um,
            measured_um: 0.0,
            passed: false,
        });
        self.source_path = None;
        self.page = 0;
        self.pages = 1;
        self.protein = None;
        self.coloc = None;
        self.params = Params::default();
        self.params.min_d = 4.0;
        self.scale_input = fmt_input(scale);
        self.calib_length.clear();
        self.set_size_fields();
        self.status = tf!(
            "Beispiel {} von {}: {} Tröpfchen erwartet.",
            "Example {} of {}: {} droplets expected.",
            index + 1,
            examples.len(),
            example.truth.count
        );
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
            pre_flat: None,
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
            rois: Vec::new(),
            roi_areas: Vec::new(),
            deleted_rois: Vec::new(),
            roi_tool: None,
            roi_exclude: self.roi_exclude,
            selected_roi: None,
            roi_dirty: false,
            roi_draft: None,
            roi_freehand: Vec::new(),
            mask_tex: None,
            cloud_tex: None,
            selected: None,
            ai_flags: Vec::new(),
            calibrating: false,
            calib_points: Vec::new(),
            roi_drag: None,
            roi_history: Default::default(),
        });
        self.source_path = None;
        self.page = 0;
        self.pages = 1;
        self.protein = None;
        self.coloc = None;
        self.example = None;
        self.params = Params::default();
        self.params.min_d = 5.0;
        self.scale_input = fmt_input(0.45);
        self.calib_length.clear();
        self.set_size_fields();
        self.status = crate::text::t("Beispielbild mit Wolken. Analyse läuft …").to_string();
        self.run_analysis(ctx);
    }

    fn clear(&mut self) {
        self.image = None;
        self.source_path = None;
        self.example = None;
        self.pages = 1;
        self.page = 0;
        self.protein = None;
        self.coloc = None;
        self.params = Params::default();
        self.status = crate::text::t("Bild laden, um zu starten.").to_string();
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
            self.status = crate::text::t("Maßstab: zwei Punkte auf einer bekannten Strecke anklicken.").to_string();
        }
    }

    fn cancel_calibration(&mut self) {
        if let Some(image) = &mut self.image {
            image.calibrating = false;
            image.calib_points.clear();
        }
        self.status = crate::text::t("Maßstab abgebrochen.").to_string();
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
            self.status = crate::text::t("Bitte zuerst zwei Punkte setzen.").to_string();
            return;
        };
        let um = parse_number(&self.calib_length);
        if !(um > 0.0) {
            self.status = crate::text::t("Bitte eine Länge in µm eintragen.").to_string();
            return;
        }
        let analysis_distance = (b - a).length();
        let file_distance = analysis_distance * file_per_analysis;
        if file_distance < 1.0 {
            self.status = crate::text::t(
                "Die Strecke ist zu kurz. Bitte weiter auseinander klicken.",
            )
            .to_string();
            return;
        }
        let scale = um / file_distance;
        self.apply_scale(Some(scale), "aus gezeichneter Strecke", ctx, true);
        if let Some(image) = &mut self.image {
            image.calibrating = false;
            image.calib_points.clear();
        }
    }

    fn export_roi_mask(&mut self, tiff: bool) {
        let Some(image) = &self.image else {
            self.status = crate::text::t("Bitte zuerst ein Bild laden.").to_string();
            return;
        };
        if image.rois.is_empty() {
            self.status = crate::text::t("Keine ROI gesetzt. Bitte zuerst eine Region zeichnen.").to_string();
            return;
        }
        let (w, h) = image.image.dimensions();
        let mask = analizez_core::rasterize(&image.rois, w, h);
        let default_name = if tiff {
            "analizez_roi_maske.tif"
        } else {
            "analizez_roi_maske.png"
        };
        let mut dialog = rfd::FileDialog::new().set_file_name(default_name);
        dialog = if tiff {
            dialog.add_filter("TIFF", &["tif", "tiff"])
        } else {
            dialog.add_filter("PNG", &["png"])
        };
        let Some(path) = dialog.save_file() else {
            return;
        };
        let buffer = image::GrayImage::from_fn(w, h, |x, y| {
            image::Luma([mask[y as usize * w as usize + x as usize] * 255])
        });
        match buffer.save(&path) {
            Ok(()) => {
                self.status = tf!(
                    "ROI-Maske ({}): {}",
                    "ROI mask ({}): {}",
                    if tiff { "TIFF" } else { "PNG" },
                    path.display()
                )
            }
            Err(error) => {
                self.status = crate::text::error(&format!(
                    "Maske speichern fehlgeschlagen: {error}"
                ))
            }
        }
    }

    fn export_roi_zip(&mut self) {
        let Some(image) = &self.image else {
            self.status = crate::text::t("Bitte zuerst ein Bild laden.").to_string();
            return;
        };
        if image.rois.is_empty() {
            self.status = crate::text::t("Keine ROI gesetzt. Bitte zuerst eine Region zeichnen.").to_string();
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("analizez_rois.zip")
            .add_filter("ZIP", &["zip"])
            .save_file()
        else {
            return;
        };
        let (w, h) = image.image.dimensions();
        let zip = analizez_core::imagej_roi_zip(w, h, &image.rois, &image.name);
        match std::fs::write(&path, zip) {
            Ok(()) => {
                self.status = tf!(
                    "{} ROIs als ImageJ-ZIP: {}",
                    "{} ROIs as ImageJ ZIP: {}",
                    image.rois.len(),
                    path.display()
                )
            }
            Err(error) => {
                self.status = crate::text::error(&format!(
                    "ROI-ZIP speichern fehlgeschlagen: {error}"
                ))
            }
        }
    }

    fn open_flat_preview(&mut self, ctx: &egui::Context) {
        let Some(image) = &self.image else {
            self.status = crate::text::t("Bitte zuerst ein Bild laden.").to_string();
            return;
        };
        let source = image.pre_flat.clone().unwrap_or_else(|| image.image.clone());
        let corrected = match analizez_core::flat_field(&source, self.flat_radius.max(1)) {
            Ok(corrected) => corrected,
            Err(error) => {
                self.status = crate::text::error(&error);
                return;
            }
        };
        let before_tex = ctx.load_texture(
            "flat-before",
            egui::ColorImage::from_rgba_unmultiplied(
                [source.width() as usize, source.height() as usize],
                source.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        );
        let (after_tex, _) = preview_texture(ctx, &corrected);
        self.flat_candidate = Some(corrected);
        self.flat_preview = Some((before_tex, after_tex));
    }

    fn apply_flat(&mut self, ctx: &egui::Context) {
        let Some(corrected) = self.flat_candidate.take() else {
            return;
        };
        let Some(image) = &mut self.image else {
            return;
        };
        if image.pre_flat.is_none() {
            image.pre_flat = Some(image.image.clone());
        }
        let (texture, _) = preview_texture(ctx, &corrected);
        image.image = corrected;
        image.texture = texture;
        image.result = None;
        self.flat_field = true;
        self.run_analysis(ctx);
        self.status = tf!(
            "Flat-Field angewendet (Radius {} px).",
            "Flat-field applied (radius {} px).",
            self.flat_radius
        );
    }

    fn restore_flat(&mut self, ctx: &egui::Context) {
        let Some(image) = &mut self.image else {
            return;
        };
        let Some(original) = image.pre_flat.take() else {
            return;
        };
        let (texture, _) = preview_texture(ctx, &original);
        image.image = original;
        image.texture = texture;
        image.result = None;
        self.flat_field = false;
        self.run_analysis(ctx);
        self.status = crate::text::t("Flat-Field aus: Originalbild wiederhergestellt.")
            .to_string();
    }

    fn flat_preview_window(&mut self, ctx: &egui::Context) {
        let Some((before, after)) = &self.flat_preview else {
            return;
        };
        let mut apply = false;
        let mut close = false;
        egui::Window::new(crate::text::t("Flat-Field: vorher / nachher"))
            .collapsible(false)
            .resizable(true)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(crate::text::t("Links Original, rechts mit Hintergrundausgleich."))
                        .small()
                        .weak(),
                );
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(crate::text::t("Vorher"));
                        let size = egui::vec2(320.0, 220.0);
                        ui.add(egui::Image::new(before).fit_to_exact_size(size));
                    });
                    ui.vertical(|ui| {
                        ui.label(crate::text::t("Nachher"));
                        let size = egui::vec2(320.0, 220.0);
                        ui.add(egui::Image::new(after).fit_to_exact_size(size));
                    });
                });
                ui.horizontal(|ui| {
                    if ui.button(crate::text::t("Übernehmen")).clicked() {
                        apply = true;
                    }
                    if ui.button(crate::text::t("Abbrechen")).clicked() {
                        close = true;
                    }
                });
            });
        if apply {
            self.apply_flat(ctx);
            self.flat_preview = None;
        } else if close {
            self.flat_candidate = None;
            self.flat_preview = None;
            if self.image.as_ref().is_none_or(|image| image.pre_flat.is_none()) {
                self.flat_field = false;
            }
        }
    }

    fn project_stack(&mut self, ctx: &egui::Context, mode: analizez_core::Projection) {
        let Some(path) = self.source_path.clone() else {
            self.status = crate::text::t("Für die Projektion wird eine Bilddatei gebraucht.").to_string();
            return;
        };
        let mut images = Vec::new();
        for page in 0..self.pages {
            match import::load(&path, page) {
                Ok(loaded) => images.push(loaded.image),
                Err(error) => {
                    self.status = crate::text::error(&format!(
                        "Ebene {} nicht lesbar: {error}",
                        page + 1
                    ));
                    return;
                }
            }
        }
        let projected = match analizez_core::project(&images, mode) {
            Ok(image) => image,
            Err(error) => {
                self.status = crate::text::error(&error);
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
        self.status = tf!(
            "Projektion aus {} Ebenen.",
            "Projection from {} planes.",
            images.len()
        );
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
            self.status = tf!(
                "Kanäle stehen schon übereinander (Score {:.3}).",
                "Channels are already aligned (score {:.3}).",
                score
            );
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
        self.status = tf!(
            "Grün um ({}, {}) px verschoben · Score {:.3}",
            "Green shifted by ({}, {}) px · score {:.3}",
            dx,
            dy,
            score
        );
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
        if self.batch.as_ref().is_some_and(|handle| !handle.finished) {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }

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
                Ok(summary) => {
                    self.batch_items = summary.items.clone();
                    let errors = if summary.failed.is_empty() {
                        String::new()
                    } else {
                        tf!(", {} Fehler", ", {} errors", summary.failed.len())
                    };
                    tf!(
                        "Fertig: {} Bilder, {} Objekte{} · CSVs im Ordner",
                        "Done: {} images, {} objects{} · CSVs in the folder",
                        summary.images,
                        summary.objects,
                        errors
                    )
                }
                Err(error) => tf!(
                    "Stapel abgebrochen: {error}",
                    "Batch cancelled: {error}"
                ),
            };
        }

        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if let Some(path) = dropped.iter().find_map(|file| file.path.clone()) {
            self.load_path(ctx, &path);
        }

        self.flat_preview_window(ctx);
        self.top_bar(ctx);
        match self.tab {
            Tab::Analyse => self.left_panel(ctx),
            Tab::Ki => self.ai_panel(ctx),
            Tab::Qc => {}
        }
        self.central_panel(ctx);
        if self.image.as_ref().is_some_and(|image| image.roi_dirty) {
            if let Some(image) = &mut self.image {
                image.roi_dirty = false;
            }
            self.run_analysis(ctx);
        }
        if self.params != before_params {
            self.undo_params = Some(before_params);
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::Z)) {
            let roi_undone = self
                .image
                .as_mut()
                .is_some_and(|image| image.roi_history.can_undo() && image.undo_roi());
            if roi_undone {
                self.status = crate::text::t("ROI zurückgenommen.").to_string();
            } else if let Some(params) = self.undo_params.take() {
                self.params = params;
                self.set_size_fields();
                self.run_analysis(ctx);
                self.status = crate::text::t("Einstellungen zurückgenommen.").to_string();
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
        storage.set_string(LANGUAGE_KEY, self.lang.code().to_string());
        let session = Session {
            params: Some(self.params.clone()),
            blind: self.blind,
            group: self.group.clone(),
            image_path: self
                .source_path
                .as_ref()
                .map(|path| path.to_string_lossy().to_string()),
            rois: self
                .image
                .as_ref()
                .map(|image| image.rois.clone())
                .unwrap_or_default(),
            roi_exclude: self.roi_exclude,
            slice_um: self.slice_input.clone(),
            flat_field: self.flat_field,
            flat_radius: self.flat_radius,
        };
        if let Ok(text) = serde_json::to_string(&session) {
            storage.set_string(SESSION_KEY, text);
        }
    }
}

fn scale_source_label(source: &str) -> String {
    match source {
        "kein Maßstab" => crate::text::t("kein Maßstab").to_string(),
        "manuell" => crate::text::t("manuell").to_string(),
        "aus Protokoll" => crate::text::t("aus Protokoll").to_string(),
        "aus gezeichneter Strecke" => crate::text::t("aus gezeichneter Strecke").to_string(),
        "Beispiel-Maßstab" => crate::text::t("Beispiel-Maßstab").to_string(),
        other => other.to_string(),
    }
}

fn roi_kind(shape: &analizez_core::Shape) -> &'static str {
    match shape {
        analizez_core::Shape::Rect { .. } => crate::text::t("Rechteck"),
        analizez_core::Shape::Ellipse { .. } => crate::text::t("Ellipse"),
        analizez_core::Shape::Polygon(_) => crate::text::t("Polygon"),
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

fn example_panel(ui: &mut Ui, run: &ExampleRun) {
    let color = if run.passed {
        Color32::from_rgb(16, 150, 120)
    } else {
        Color32::from_rgb(200, 70, 60)
    };
    let title = if run.passed {
        tf!(
            "Beispiel {}: bestanden",
            "Example {}: passed",
            run.index + 1
        )
    } else {
        tf!(
            "Beispiel {}: nicht bestanden",
            "Example {}: failed",
            run.index + 1
        )
    };
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgba_unmultiplied(16, 150, 120, 18))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong().color(color));
                ui.label(
                    RichText::new(crate::text::t(
                        "Bekannte Wahrheit: Anzahl und Größe sind fest hinterlegt.",
                    ))
                    .small()
                    .weak(),
                );
            });
            ui.label(
                RichText::new(tf!(
                    "Erwartet: {} Tröpfchen · Ø {:.1} µm",
                    "Expected: {} droplets · Ø {:.1} µm",
                    run.expected,
                    run.expected_um
                ))
                .monospace(),
            );
            ui.label(
                RichText::new(tf!(
                    "Gemessen: {} Tröpfchen · Ø {:.1} µm",
                    "Measured: {} droplets · Ø {:.1} µm",
                    run.measured,
                    run.measured_um
                ))
                .monospace(),
            );
            ui.label(
                RichText::new(crate::text::t(
                    "Der Beispielsatz prüft Zählen und Größe auf diesem Rechner. Er ist kein Test Ihrer Probe.",
                ))
                .small()
                .weak(),
            );
        });
    ui.add_space(8.0);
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
        (
            crate::text::t("Kügelchen"),
            stats.count.to_string(),
            String::new(),
        ),
        (
            crate::text::t("Ø Durchmesser"),
            fmt_de(stats.mean_d * factor, 2),
            unit.to_string(),
        ),
        (
            crate::text::t("Median"),
            fmt_de(stats.median_d * factor, 2),
            unit.to_string(),
        ),
        (
            "SD",
            fmt_de(stats.sd_d * factor, 2),
            unit.to_string(),
        ),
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
        (
            crate::text::t("Bedeckung"),
            fmt_de(stats.coverage_percent, 1),
            "%".to_string(),
        ),
        (
            crate::text::t("Dichte"),
            fmt_de(stats.density_per_mm2, 0),
            "/mm²".to_string(),
        ),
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
        let warnings = if qc.flags.is_empty() {
            crate::text::qc_flag("keine Warnung")
        } else {
            qc.flags
                .iter()
                .map(|flag| crate::text::qc_flag(flag))
                .collect::<Vec<_>>()
                .join(", ")
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(tf!("QC: {}", "QC: {}", crate::text::grade(qc.grade)))
                    .strong()
                    .color(color),
            );
            ui.label(
                RichText::new(tf!(
                    "Fokus {:.0} · gesättigt {:.1} % · Randobjekte {} · {}",
                    "Focus {:.0} · saturated {:.1} % · edge objects {} · {}",
                    qc.focus,
                    qc.saturated_percent,
                    qc.border_objects,
                    warnings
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
            ui.label(RichText::new(crate::text::t("Größenverteilung")).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(unit).small().weak());
            });
        });
        if values.is_empty() {
            ui.label(
                RichText::new(crate::text::t("Keine Werte. Schwelle oder Mindestgröße ändern."))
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
            RichText::new(tf!(
                "n = {} · Median {} {} · Klasse {} {}",
                "n = {} · median {} {} · class {} {}",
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
            ui.label(RichText::new(crate::text::t("Wolkenstruktur")).strong());
            let (label, color) = if cloud.count >= 8 {
                if cloud.clark_evans < 0.95 {
                    (crate::text::t("geklumpt"), Color32::from_rgb(196, 112, 32))
                } else if cloud.clark_evans < 1.1 {
                    (crate::text::t("zufällig"), Color32::from_rgb(110, 112, 104))
                } else {
                    (crate::text::t("gleichmäßig"), Color32::from_rgb(35, 95, 138))
                }
            } else {
                (
                    crate::text::t("zu wenige"),
                    Color32::from_rgb(110, 112, 104),
                )
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(label).small().color(color));
            });
        });
        egui::Grid::new("cloud-grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label(crate::text::t("Clark-Evans (R)"));
                ui.label(RichText::new(fmt_de(cloud.clark_evans, 2)).monospace());
                ui.end_row();
                ui.label(crate::text::t("Gruppen"));
                ui.label(RichText::new(cloud.cluster_count.to_string()).monospace());
                ui.end_row();
                ui.label(crate::text::t("Größte Gruppe"));
                ui.label(
                    RichText::new(format!("{:.0} %", cloud.largest_share * 100.0))
                        .monospace(),
                );
                ui.end_row();
                ui.label(crate::text::t("Streuung 8×8"));
                ui.label(
                    RichText::new(format!("{:.1} %", uniformity)).monospace(),
                );
                ui.end_row();
            });
        ui.label(
            RichText::new(tf!(
                "Mittlerer Abstand {} {}. R < 0,95 = Wolken, R ≈ 1 = Zufall, R > 1,1 = gleichmäßig.",
                "Mean distance {} {}. R < 0.95 = clustered, R ≈ 1 = random, R > 1.1 = uniform.",
                fmt_de(cloud.mean_nn * factor, 2),
                unit
            ))
            .small()
            .weak(),
        );
        if !ripley.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(crate::text::t("Ripley's K")).strong());
            ui.label(
                RichText::new(crate::text::t(
                    "L(r) − r über dem Abstand r: positiv = Klumpen, nahe 0 = zufällig, negativ = gleichmäßig.",
                ))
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
            ui.label(RichText::new(crate::text::t("Messwerte")).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(tf!("{} Zeilen", "{} rows", blobs.len()))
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
                            crate::text::t("Nr."),
                            "Ø",
                            "Feret min–max",
                            crate::text::t("Umfang"),
                            crate::text::t("Fläche"),
                            crate::text::t("Rundheit"),
                            crate::text::t("Solidität"),
                            crate::text::t("Aspekt"),
                            crate::text::t("Mittel"),
                            crate::text::t("Max"),
                            crate::text::t("Gruppe"),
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
            RichText::new(crate::text::t(
                "≈ bedeutet: Das Kügelchen steckte in einem Klumpen. Der Durchmesser ist geschätzt.",
            ))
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

fn find_column(header: &[String], needles: &[&str]) -> Option<usize> {
    header.iter().position(|name| {
        let lower = name.to_ascii_lowercase();
        needles.iter().any(|needle| lower.contains(needle))
    })
}

fn pick_column(header: &[String], needles: &[&str], fallback: usize) -> usize {
    find_column(header, needles).unwrap_or(fallback)
}

fn median(values: &[f32]) -> f32 {
    let mut values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if values.is_empty() {
        return f32::NAN;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let middle = values.len() / 2;
    if values.len() % 2 == 0 {
        (values[middle - 1] + values[middle]) * 0.5
    } else {
        values[middle]
    }
}

fn relative(value: f32, reference: f32) -> f32 {
    if reference.abs() < 1e-9 {
        return f32::NAN;
    }
    (value - reference) / reference * 100.0
}

fn fmt_de(value: f32, digits: usize) -> String {
    if !value.is_finite() {
        return "–".to_string();
    }
    let text = format!("{value:.digits$}");
    if crate::text::lang() == crate::text::Lang::En {
        text
    } else {
        text.replace('.', ",")
    }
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
        Polarity::Auto => crate::text::t("Automatisch"),
        Polarity::Dark => crate::text::t("Dunkle Kügelchen auf hell"),
        Polarity::Bright => crate::text::t("Helle Kügelchen auf dunkel"),
    }
}

fn channel_label(value: &Channel) -> &'static str {
    match value {
        Channel::Luma => crate::text::t("Helligkeit"),
        Channel::Red => crate::text::t("Rot"),
        Channel::Green => crate::text::t("Grün"),
        Channel::Blue => crate::text::t("Blau"),
    }
}

fn channel_choices() -> [(Channel, &'static str); 4] {
    [
        (Channel::Luma, crate::text::t("Helligkeit")),
        (Channel::Red, crate::text::t("Rot")),
        (Channel::Green, crate::text::t("Grün")),
        (Channel::Blue, crate::text::t("Blau")),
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
    fn session_keeps_image_and_rois() {
        let session = Session {
            params: Some(Params::default()),
            blind: true,
            group: "B".to_string(),
            image_path: Some("/tmp/bild.png".to_string()),
            rois: vec![Roi {
                shape: analizez_core::Shape::Ellipse {
                    cx: 5.0,
                    cy: 6.0,
                    rx: 2.0,
                    ry: 3.0,
                },
                exclude: false,
            }],
            roi_exclude: false,
            slice_um: "1,5".to_string(),
            flat_field: true,
            flat_radius: 40,
        };
        let text = serde_json::to_string(&session).expect("session");
        let back: Session = serde_json::from_str(&text).expect("session back");
        assert_eq!(back.image_path.as_deref(), Some("/tmp/bild.png"));
        assert_eq!(back.rois.len(), 1);
        assert!(back.flat_field);
    }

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

