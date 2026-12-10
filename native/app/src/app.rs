use crate::advice::{self, Problem};
use crate::ai::AiPanel;
use crate::assistant::Assistant;
use crate::batch::{self, BatchEvent};
use crate::export;
use crate::help;
use crate::image_view::{ImageState, RoiTool};
use crate::import;
use crate::learning::Learning;
use crate::project::{self, Project};
use crate::protocol::{LoadedProtocol, Protocol, ProtocolWarning, Template};
use crate::report;
use crate::series::{self, SeriesResult};
use crate::update::UpdateChecker;
use analizez_core::{
    channels::{self, ChannelMode, ChannelSetting, Lut, MathChannel, MathOp},
    image_stats, protein_stats, Blob, Channel, CloudStats, ColocOptions, ColocResult, ColocStats,
    Comparison, Denoise, EnhanceSettings, ImageStats, MethodComparison, MultiComparison,
    ObjectPearson, PairedComparison, Params, Polarity, ProfilePoint, ProteinStats, Qc,
    RipleyPoint, Roi, RoiSet, Uniformity,
};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, Layout, Rect, RichText, ScrollArea, Sense, Stroke,
    TextureOptions, Ui,
};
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
const ASSISTANT_KEY: &str = "analizez-assistant";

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
    #[serde(default)]
    tab: String,
    #[serde(default = "default_zoom")]
    zoom: f32,
    #[serde(default)]
    channel_mode: String,
    #[serde(default)]
    coloc_options: ColocOptions,
    #[serde(default)]
    enhance: EnhanceSettings,
    #[serde(default = "default_true")]
    enhance_preview: bool,
    #[serde(default)]
    enhance_difference: bool,
}

fn default_true() -> bool {
    true
}

fn default_zoom() -> f32 {
    100.0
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
    channel_mode: ChannelMode,
    channel_settings: [ChannelSetting; 3],
    math_a: MathChannel,
    math_b: MathChannel,
    math_op: MathOp,
    group_c_text: String,
    paired_mode: bool,
    multi: Option<MultiComparison>,
    paired_result: Option<PairedComparison>,
    table: ObjectTableState,
    pending_protocol: Option<LoadedProtocol>,
    assistant: Assistant,
    help_open: bool,
    help_query: String,
    project_path: Option<PathBuf>,
    confirm_reset: bool,
    coloc_options: ColocOptions,
    coloc_result: Option<ColocResult>,
    coloc_objects: Vec<ObjectPearson>,
    coloc_pixels: Vec<(f32, f32)>,
    coloc_hist: Vec<u32>,
    coloc_window: bool,
    threshold_compare: Vec<MethodComparison>,
    threshold_uniformity: Option<Uniformity>,
    threshold_window: bool,
    profile_points: Vec<ProfilePoint>,
    profile_width: f32,
    profile_pick: bool,
    profile_window: bool,
    series: Option<SeriesResult>,
    series_window: bool,
    series_folder: String,
    series_interval: String,
    series_shift: String,
    series_message: String,
    roi_set: Option<RoiSet>,
    roi_set_message: String,
    figure_labels: bool,
    fiji_unit: String,
    fiji_scale_input: String,
    stack_open: bool,
    stack_images: Vec<image::RgbaImage>,
    stack_textures: Vec<egui::TextureHandle>,
    stack_xz: Option<egui::TextureHandle>,
    stack_yz: Option<egui::TextureHandle>,
    stack_cursor: [u32; 2],
    review_open: bool,
    review_index: usize,
    left_scroll_reset: bool,
    /// Indexed by blob id. None = still open, Some(true) = object, Some(false) = reject.
    review_decisions: Vec<Option<bool>>,
    /// Decision time per blob id, as seconds since 1970 (UTC).
    review_times: Vec<Option<u64>>,
    /// Learned pre-sort score per blob id for the current run. Higher = more
    /// likely an object. Only changes the order, never the count.
    review_priority: Vec<f32>,
    learning: Learning,
    enhance: EnhanceSettings,
    enhance_preview: bool,
    enhance_difference: bool,
    enhance_tex: Option<egui::TextureHandle>,
    enhance_diff_tex: Option<egui::TextureHandle>,
    enhance_dirty: bool,
    /// Shows the scale dialog after a file without a scale was loaded.
    scale_prompt: bool,
    /// The user explicitly chose pixel values for this image.
    scale_pixels_ack: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlobSort {
    Id,
    Diameter,
    Area,
    Roundness,
    Mean,
    Group,
}

impl Default for BlobSort {
    fn default() -> Self {
        Self::Diameter
    }
}

#[derive(Default)]
struct ObjectTableState {
    sort: BlobSort,
    descending: bool,
    query: String,
    min_d: String,
    max_d: String,
    min_round: String,
    min_mean: String,
    group: Option<usize>,
    selected: Vec<usize>,
}

struct ExampleRun {
    name: String,
    index: usize,
    expected: usize,
    measured: usize,
    expected_um: f32,
    measured_um: f32,
    passed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AssistantAction {
    Pick,
    Demo,
    ApplyScale,
    DrawScale,
    Template(Template),
    Evaluate,
    DemoEvaluate,
    Skip,
    Next,
    Finish,
}

fn recommended_template(name: &str) -> Template {
    let name = name.to_ascii_lowercase();
    if name.contains("coloc") || name.contains("colok") || name.contains("colocal") {
        Template::Colocalization
    } else if name.contains("protein") {
        Template::Protein
    } else {
        Template::Droplets
    }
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
        let assistant_raw = cc
            .storage
            .and_then(|storage| storage.get_string(ASSISTANT_KEY));
        let assistant = Assistant::from_storage(assistant_raw.as_deref());
        let saved_path = session.image_path.clone();
        let saved_rois = session.rois.clone();
        let saved_params = session.params.clone();
        let saved_tab = session.tab.clone();
        let saved_zoom = session.zoom;
        let saved_mode = session.channel_mode.clone();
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
            channel_mode: ChannelMode::Original,
            channel_settings: channels::default_settings(),
            math_a: MathChannel::Green,
            math_b: MathChannel::Red,
            math_op: MathOp::Subtract,
            group_c_text: String::new(),
            paired_mode: false,
            multi: None,
            paired_result: None,
            table: ObjectTableState::default(),
            pending_protocol: None,
            assistant,
            help_open: false,
            help_query: String::new(),
            project_path: None,
            confirm_reset: false,
            coloc_options: session.coloc_options.clone(),
            coloc_result: None,
            coloc_objects: Vec::new(),
            coloc_pixels: Vec::new(),
            coloc_hist: Vec::new(),
            coloc_window: false,
            threshold_compare: Vec::new(),
            threshold_uniformity: None,
            threshold_window: false,
            profile_points: Vec::new(),
            profile_width: 3.0,
            profile_pick: false,
            profile_window: false,
            series: None,
            series_window: false,
            series_folder: String::new(),
            series_interval: "1".to_string(),
            series_shift: "10".to_string(),
            series_message: String::new(),
            roi_set: None,
            roi_set_message: String::new(),
            figure_labels: false,
            fiji_unit: "px".to_string(),
            fiji_scale_input: String::new(),
            stack_open: false,
            stack_images: Vec::new(),
            stack_textures: Vec::new(),
            stack_xz: None,
            stack_yz: None,
            stack_cursor: [0, 0],
            review_open: false,
            review_index: 0,
            review_decisions: Vec::new(),
            review_times: Vec::new(),
            review_priority: Vec::new(),
            learning: Learning::new(),
            enhance: session.enhance,
            enhance_preview: session.enhance_preview,
            enhance_difference: session.enhance_difference,
            enhance_tex: None,
            enhance_diff_tex: None,
            enhance_dirty: true,
            scale_prompt: false,
            scale_pixels_ack: false,
            left_scroll_reset: false,
        };
        egui_extras::install_image_loaders(&cc.egui_ctx);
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
                app.status = if app
                    .image
                    .as_ref()
                    .is_some_and(|image| !image.rois.is_empty())
                {
                    "Sitzung wiederhergestellt: Bild und ROIs geladen.".to_string()
                } else {
                    "Sitzung wiederhergestellt: Bild und Einstellungen geladen.".to_string()
                };
            }
        }
        if !saved_tab.is_empty() {
            app.tab = match saved_tab.as_str() {
                "Ki" => Tab::Ki,
                "Qc" => Tab::Qc,
                _ => Tab::Analyse,
            };
        }
        if saved_zoom >= 100.0 {
            app.zoom = saved_zoom.clamp(100.0, 400.0);
        }
        if !saved_mode.is_empty() {
            app.channel_mode = channel_mode_from_key(&saved_mode);
            if app.image.is_some() && app.channel_mode != ChannelMode::Original {
                app.refresh_channel(&cc.egui_ctx);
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
        if self.dark {
            visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(216);
            visuals.widgets.inactive.fg_stroke.color = Color32::from_gray(226);
            visuals.widgets.hovered.fg_stroke.color = Color32::WHITE;
        }
        ctx.set_visuals(visuals);
        self.applied_dark = self.dark;
    }

    #[allow(dead_code)]
    fn top_bar_legacy(&mut self, ctx: &egui::Context) {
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
                            .color(ui.visuals().text_color()),
                        );
                    });
                    ui.add_space(20.0);
                    ui.selectable_value(&mut self.tab, Tab::Analyse, crate::text::t("Analyse"));
                    ui.selectable_value(&mut self.tab, Tab::Ki, crate::text::t("KI"));
                    ui.selectable_value(&mut self.tab, Tab::Qc, crate::text::t("Stapel-QC"));
                    ui.menu_button(tf!("Werkzeuge", "Tools"), |ui| {
                        if ui
                            .button(tf!("Schwellen vergleichen …", "Compare thresholds …"))
                            .clicked()
                        {
                            self.threshold_window = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Kolokalisation …", "Colocalization …"))
                            .clicked()
                        {
                            self.coloc_window = true;
                            ui.close_menu();
                        }
                        if ui.button(tf!("Linienprofil …", "Line profile …")).clicked() {
                            if let Some(image) = &mut self.image {
                                image.profile_pick = true;
                                image.profile_points.clear();
                                image.profile_dirty = false;
                            }
                            self.profile_window = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!(
                                "Zeitreihe und Tracking …",
                                "Time series and tracking …"
                            ))
                            .clicked()
                        {
                            self.series_window = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Orthogonalansicht …", "Orthogonal view …"))
                            .clicked()
                        {
                            self.stack_open = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!(
                                "Flat-Field vorher/nachher …",
                                "Flat-field before/after …"
                            ))
                            .clicked()
                        {
                            self.open_flat_preview(ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui
                            .button(tf!("Hilfe und Suche …", "Help and search …"))
                            .clicked()
                        {
                            self.help_open = true;
                            ui.close_menu();
                        }
                    });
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
                            self.apply_theme(ctx);
                            ctx.request_repaint();
                        }
                        if ui
                            .button(tf!("Hilfe", "Help"))
                            .on_hover_text(tf!("Hilfe mit Suche (F1)", "Searchable help (F1)"))
                            .clicked()
                        {
                            self.help_open = true;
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

    fn top_bar(&mut self, ctx: &egui::Context) {
        let review_count = self
            .image
            .as_ref()
            .and_then(|image| image.result.as_ref())
            .map(|result| {
                analizez_core::review(result, &self.params, self.threshold_uniformity.as_ref())
                    .uncertain
                    .len()
            })
            .unwrap_or(0);

        egui::TopBottomPanel::top("menubar")
            .exact_height(32.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    draw_logo_size(ui, self.dark, 20.0);
                    ui.label(RichText::new("analizez").size(15.0).strong());
                    ui.separator();
                    ui.menu_button(tf!("Datei", "File"), |ui| {
                        if ui
                            .button(tf!("Bild öffnen …  Strg+O", "Open image …  Ctrl+O"))
                            .clicked()
                        {
                            self.pick_image(ctx);
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Beispielbild laden", "Load demo image"))
                            .clicked()
                        {
                            self.load_demo(ctx);
                            ui.close_menu();
                        }
                        if ui.button(tf!("Beispiel laden", "Load example")).clicked() {
                            let next = (self.example_index + 1) % 3;
                            self.load_example(ctx, next);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui
                            .button(tf!("Projekt speichern …", "Save project …"))
                            .clicked()
                        {
                            self.save_project();
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Projekt laden …", "Load project …"))
                            .clicked()
                        {
                            self.load_project(ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(tf!("Beenden", "Quit")).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.menu_button(tf!("Bearbeiten", "Edit"), |ui| {
                        let can_undo = self
                            .image
                            .as_ref()
                            .is_some_and(|image| image.roi_history.can_undo())
                            || self.undo_params.is_some();
                        if ui
                            .add_enabled(
                                can_undo,
                                egui::Button::new(tf!("Rückgängig  Strg+Z", "Undo  Ctrl+Z")),
                            )
                            .clicked()
                        {
                            let roi_undone = self.image.as_mut().is_some_and(|image| {
                                image.roi_history.can_undo() && image.undo_roi()
                            });
                            if roi_undone {
                                self.status = crate::text::t("ROI zurückgenommen.").to_string();
                            } else if let Some(params) = self.undo_params.take() {
                                self.params = params;
                                self.set_size_fields();
                                self.run_analysis(ctx);
                            }
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Einstellungen zurücksetzen", "Reset settings"))
                            .clicked()
                        {
                            self.confirm_reset = true;
                            ui.close_menu();
                        }
                    });
                    ui.menu_button(tf!("Bild", "Image"), |ui| {
                        if ui.button(tf!("Bild wählen …", "Choose image …")).clicked() {
                            self.pick_image(ctx);
                            ui.close_menu();
                        }
                        if let Some(image) = &self.image {
                            if image.roi_tool.is_some() {
                                if ui
                                    .button(tf!("ROI-Werkzeug beenden", "End ROI tool"))
                                    .clicked()
                                {
                                    if let Some(image) = &mut self.image {
                                        image.roi_tool = None;
                                        image.roi_freehand_clear();
                                    }
                                    ui.close_menu();
                                }
                            }
                        }
                        ui.separator();
                        if self.pages > 1 {
                            if ui.button(tf!("Max-Projektion", "Max projection")).clicked() {
                                self.project_stack(ctx, analizez_core::Projection::Maximum);
                                ui.close_menu();
                            }
                            if ui
                                .button(tf!("Summen-Projektion", "Sum projection"))
                                .clicked()
                            {
                                self.project_stack(ctx, analizez_core::Projection::Sum);
                                ui.close_menu();
                            }
                            if ui
                                .button(tf!("Mittelwert-Projektion", "Mean projection"))
                                .clicked()
                            {
                                self.project_stack(ctx, analizez_core::Projection::Mean);
                                ui.close_menu();
                            }
                            if ui
                                .button(tf!("Orthogonalansicht …", "Orthogonal view …"))
                                .clicked()
                            {
                                self.open_stack(ctx);
                                ui.close_menu();
                            }
                        }
                        if ui
                            .button(tf!(
                                "Flat-Field vorher/nachher …",
                                "Flat-field before/after …"
                            ))
                            .clicked()
                        {
                            self.open_flat_preview(ctx);
                            ui.close_menu();
                        }
                    });
                    ui.menu_button(tf!("Messen", "Measure"), |ui| {
                        if ui
                            .add_enabled(
                                self.image.is_some(),
                                egui::Button::new(tf!("Jetzt messen", "Measure now")),
                            )
                            .clicked()
                        {
                            self.run_analysis(ctx);
                            ui.close_menu();
                        }
                        if ui.button(tf!("Überprüfen …", "Review …")).clicked() {
                            self.review_open = true;
                            self.review_index = 0;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Schwellen vergleichen …", "Compare thresholds …"))
                            .clicked()
                        {
                            self.threshold_window = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Kolokalisation …", "Colocalization …"))
                            .clicked()
                        {
                            self.coloc_window = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!(
                                "Zeitreihe und Tracking …",
                                "Time series and tracking …"
                            ))
                            .clicked()
                        {
                            self.series_window = true;
                            ui.close_menu();
                        }
                    });
                    ui.menu_button(tf!("Ansicht", "View"), |ui| {
                        if ui
                            .button(if self.dark {
                                tf!("Helles Design", "Light theme")
                            } else {
                                tf!("Dunkles Design", "Dark theme")
                            })
                            .clicked()
                        {
                            self.dark = !self.dark;
                            self.apply_theme(ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.checkbox(
                            &mut self.show_mask,
                            tf!("Schwellenfläche", "Threshold area"),
                        );
                        ui.checkbox(&mut self.show_cloud, tf!("Wolkenkarte", "Cloud map"));
                        ui.checkbox(&mut self.show_ids, tf!("Objektnummern", "Object numbers"));
                        ui.separator();
                        if ui.button(tf!("Vergrößern", "Zoom in")).clicked() {
                            self.zoom = (self.zoom + 25.0).min(400.0);
                            ui.close_menu();
                        }
                        if ui.button(tf!("Verkleinern", "Zoom out")).clicked() {
                            self.zoom = (self.zoom - 25.0).max(100.0);
                            ui.close_menu();
                        }
                    });
                    ui.menu_button(tf!("Hilfe", "Help"), |ui| {
                        if ui
                            .button(tf!("Hilfe und Suche …  F1", "Help and search …  F1"))
                            .clicked()
                        {
                            self.help_open = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Tastenkürzel", "Keyboard shortcuts"))
                            .clicked()
                        {
                            self.help_open = true;
                            self.help_query = "Tastenkürzel".to_string();
                            ui.close_menu();
                        }
                        if ui
                            .button(tf!("Nach Update suchen", "Check for update"))
                            .clicked()
                        {
                            self.update.start(alpha(), ctx);
                            ui.close_menu();
                        }
                    });
                });
            });

        egui::TopBottomPanel::top("tabbar")
            .exact_height(34.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    tab_button(ui, &mut self.tab, Tab::Analyse, tf!("Analyse", "Analysis"));
                    tab_button(ui, &mut self.tab, Tab::Ki, "KI");
                    tab_button(ui, &mut self.tab, Tab::Qc, tf!("Stapel-QC", "Batch QC"));
                    if let Some(image) = &self.image {
                        ui.separator();
                        ui.label(RichText::new(format!("◉ {}", image.name)).small().strong());
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Alpha v{}", alpha()))
                                .small()
                                .color(Color32::from_rgb(16, 185, 129)),
                        );
                        if ui
                            .small_button(if self.lang == analizez_core::Lang::De {
                                "EN"
                            } else {
                                "DE"
                            })
                            .clicked()
                        {
                            self.set_language(if self.lang == analizez_core::Lang::De {
                                analizez_core::Lang::En
                            } else {
                                analizez_core::Lang::De
                            });
                        }
                        if ui
                            .small_button(if self.dark {
                                tf!("Hell", "Light")
                            } else {
                                tf!("Dunkel", "Dark")
                            })
                            .clicked()
                        {
                            self.dark = !self.dark;
                            self.apply_theme(ctx);
                        }
                        ui.separator();
                        let label = if review_count > 0 {
                            tf!("Überprüfen ({})", "Review ({})", review_count)
                        } else {
                            tf!("Überprüfen", "Review")
                        };
                        if ui
                            .add_enabled(
                                self.image.is_some(),
                                egui::Button::new(RichText::new(label).strong()),
                            )
                            .clicked()
                        {
                            self.review_open = true;
                            self.review_index = 0;
                        }
                        if ui
                            .add_enabled(
                                self.image.is_some(),
                                egui::Button::new(tf!("Messen", "Measure")),
                            )
                            .clicked()
                        {
                            self.run_analysis(ctx);
                        }
                    });
                });
            });
    }

    fn left_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(340.0)
            .min_width(300.0)
            .max_width(440.0)
            .show(ctx, |ui| {
                let mut area = ScrollArea::vertical().auto_shrink([false, false]);
                if !self.left_scroll_reset {
                    area = area.vertical_scroll_offset(0.0);
                    self.left_scroll_reset = true;
                }
                area.show(ui, |ui| {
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
                        if ui
                            .small_button(tf!("Erste Schritte", "First steps"))
                            .clicked()
                        {
                            self.assistant.reopen();
                        }
                        ui.horizontal(|ui| {
                            if ui
                                .button(tf!("Projekt speichern …", "Save project …"))
                                .on_hover_text(tf!("Alle Einstellungen und ROIs als JSON (Strg+S)", "All settings and ROIs as JSON (Ctrl+S)"))
                                .clicked()
                            {
                                self.save_project();
                            }
                            if ui
                                .button(tf!("Projekt laden …", "Load project …"))
                                .on_hover_text(tf!("Projektdatei öffnen (Strg+Umschalt+S)", "Open a project file (Ctrl+Shift+S)"))
                                .clicked()
                            {
                                self.load_project(ctx);
                            }
                        });
                        if self.image.is_some() {
                            ui.add_space(2.0);
                            if ui.button(crate::text::t("Zurücksetzen")).clicked() {
                                self.confirm_reset = true;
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
                                    if ui.button(tf!("Mittelwert", "Mean")).clicked() {
                                        self.project_stack(ctx, analizez_core::Projection::Mean);
                                    }
                                });
                                if ui
                                    .button(tf!("Orthogonalansicht (XZ/YZ)", "Orthogonal view (XZ/YZ)"))
                                    .on_hover_text(tf!("Einzelne Linien durch den Stapel an der Mausposition", "Single lines through the stack at the cursor"))
                                    .clicked()
                                {
                                    self.open_stack(ctx);
                                }
                            }
                        }

                        ui.separator();
                        section_title(ui, &tf!("BILD VERBESSERN", "IMPROVE IMAGE"));
                        ui.label(
                            RichText::new(tf!(
                                "Nur Vorschau. Gemessen wird immer das Originalbild.",
                                "Preview only. Measurement always uses the original image."
                            ))
                            .small()
                            .weak(),
                        );
                        let mut enhance_changed = false;
                        let mut sharpen = self.enhance.sharpen * 100.0;
                        if ui
                            .add(
                                egui::Slider::new(&mut sharpen, 0.0..=100.0)
                                    .text(tf!("Schärfen", "Sharpen"))
                                    .suffix(" %")
                                    .max_decimals(0),
                            )
                            .changed()
                        {
                            self.enhance.sharpen = sharpen / 100.0;
                            enhance_changed = true;
                        }
                        ui.horizontal(|ui| {
                            ui.label(tf!("Entrauschen", "Denoise"));
                            let mut denoise = self.enhance.denoise;
                            egui::ComboBox::from_id_salt("denoise")
                                .selected_text(denoise_label(denoise, self.lang))
                                .show_ui(ui, |ui| {
                                    for value in [Denoise::Off, Denoise::Light, Denoise::Medium] {
                                        ui.selectable_value(
                                            &mut denoise,
                                            value,
                                            denoise_label(value, self.lang),
                                        );
                                    }
                                });
                            if denoise != self.enhance.denoise {
                                self.enhance.denoise = denoise;
                                enhance_changed = true;
                            }
                        });
                        if ui
                            .checkbox(&mut self.enhance_preview, tf!("Vorschau", "Preview"))
                            .changed()
                        {
                            enhance_changed = true;
                        }
                        if ui
                            .checkbox(
                                &mut self.enhance_difference,
                                tf!("Differenzbild", "Difference image"),
                            )
                            .on_hover_text(tf!(
                                "Zeigt, was Schärfen und Entrauschen am Bild ändern",
                                "Shows what sharpening and denoising change in the image"
                            ))
                            .changed()
                        {
                            enhance_changed = true;
                        }
                        if enhance_changed {
                            self.enhance_dirty = true;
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
                            if image.scale_file.is_none() {
                                ui.add_space(2.0);
                                ui.colored_label(
                                    Color32::from_rgb(196, 120, 30),
                                    tf!(
                                        "Kein Maßstab in dieser Datei. Alle Werte sind Pixel.",
                                        "This file has no scale. All values are pixels."
                                    ),
                                );
                                if !self.scale_pixels_ack
                                    && ui
                                        .small_button(tf!(
                                            "Ohne Maßstab in Pixeln rechnen",
                                            "Calculate in pixels without a scale"
                                        ))
                                        .clicked()
                                {
                                    self.scale_pixels_ack = true;
                                    self.scale_prompt = false;
                                    self.status = tf!(
                                        "Kein Maßstab: Werte in Pixeln. Für µm-Angaben Maßstab eintragen.",
                                        "No scale: values in pixels. Enter a scale for µm values."
                                    )
                                    .to_string();
                                }
                            }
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
                                        roi.display_name(index),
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
                                            ui.colored_label(
                                                Color32::from_rgb(200, 90, 80),
                                                crate::text::t("Loch"),
                                            );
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
                        if let Some(index) = self.image.as_ref().and_then(|image| image.selected_roi) {
                            if let Some(image) = &mut self.image {
                                if let Some(roi) = image.rois.get_mut(index) {
                                    ui.horizontal(|ui| {
                                        ui.label(tf!("Name", "Name"));
                                        ui.add(
                                            egui::TextEdit::singleline(&mut roi.name)
                                                .desired_width(150.0)
                                                .hint_text(tf!("z. B. Zellkern", "e.g. nucleus")),
                                        );
                                    });
                                }
                            }
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tf!("ROI-Satz speichern …", "Save ROI set …")).clicked() {
                                self.save_roi_set();
                            }
                            if ui.button(tf!("ROI-Satz laden …", "Load ROI set …")).clicked() {
                                self.load_roi_set();
                            }
                            if ui
                                .add_enabled(self.roi_set.is_some(), egui::Button::new(tf!("Auf Bild übertragen", "Transfer to image")))
                                .clicked()
                            {
                                self.transfer_roi_set(ctx);
                            }
                        });
                        if !self.roi_set_message.is_empty() {
                            ui.label(RichText::new(&self.roi_set_message).small().weak());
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
                        section_title(ui, &tf!("AUS DER PRÜFLISTE LERNEN", "LEARN FROM REVIEW"));
                        let mut learning_enabled = self.learning.enabled();
                        if ui
                            .add_enabled(
                                self.learning.ready(),
                                egui::Checkbox::new(
                                    &mut learning_enabled,
                                    tf!(
                                        "Aus meinen Entscheidungen vorsortieren",
                                        "Pre-sort from my decisions"
                                    ),
                                ),
                            )
                            .on_hover_text(tf!(
                                "Ändert nur die Reihenfolge in der Prüfliste. Kein Objekt wird gelöscht.",
                                "Only changes the order in the review list. No object is deleted."
                            ))
                            .changed()
                        {
                            self.learning.set_enabled(learning_enabled);
                            self.refresh_learning_order();
                        }
                        ui.label(
                            RichText::new(tf!(
                                "{} Entscheidungen gelernt · {} bestätigt, {} aussortiert",
                                "{} decisions learned · {} confirmed, {} rejected",
                                self.learning.count(),
                                self.learning.confirmed(),
                                self.learning.rejected()
                            ))
                            .small()
                            .weak(),
                        );
                        if !self.learning.ready() {
                            ui.label(
                                RichText::new(tf!(
                                    "Noch zu wenig: mindestens 4 bestätigte und 4 aussortierte Objekte nötig.",
                                    "Not enough yet: at least 4 confirmed and 4 rejected objects are needed."
                                ))
                                .small()
                                .weak(),
                            );
                        }
                        if ui
                            .add_enabled(
                                self.learning.count() > 0,
                                egui::Button::new(tf!("Lernen zurücksetzen", "Reset learning")),
                            )
                            .clicked()
                        {
                            self.learning.reset();
                            self.review_priority.clear();
                            self.status = tf!(
                                "Lernstand gelöscht. Die Prüfliste ist wieder in Bildreihenfolge.",
                                "Learning data deleted. The review list is back in image order."
                            )
                            .to_string();
                        }
                        if !self.learning.status().is_empty() {
                            ui.label(
                                RichText::new(self.learning.status())
                                    .small()
                                    .color(Color32::from_rgb(196, 120, 30)),
                            );
                        }

                        ui.separator();
                        section_title(ui, crate::text::t("ERKENNUNG"));
                        let mut rerun = false;
                        ui.horizontal(|ui| {
                            ui.label(tf!("Schwellenverfahren", "Threshold method"));
                            let before = self.params.threshold_method;
                            egui::ComboBox::from_id_salt("threshold-method")
                                .selected_text(self.params.threshold_method.label())
                                .show_ui(ui, |ui| {
                                    for method in analizez_core::threshold::Method::all() {
                                        ui.selectable_value(
                                            &mut self.params.threshold_method,
                                            method,
                                            method.label(),
                                        );
                                    }
                                });
                            if before != self.params.threshold_method {
                                rerun = true;
                            }
                        });
                        if ui
                            .button(tf!("Verfahren vergleichen …", "Compare methods …"))
                            .on_hover_text(tf!("Otsu, Triangle, Yen, Li und Huang auf demselben Bild", "Otsu, Triangle, Yen, Li and Huang on the same image"))
                            .clicked()
                        {
                            self.compute_thresholds();
                        }
                        if let Some(uniformity) = &self.threshold_uniformity {
                            if uniformity.warning.is_some() {
                                ui.colored_label(
                                    Color32::from_rgb(196, 120, 30),
                                    tf!(
                                        "Hintergrund ungleichmäßig (CV {:.0} %). Flat-Field prüfen.",
                                        "Background is uneven (CV {:.0} %). Check flat-field.",
                                        uniformity.cv_percent
                                    ),
                                );
                            }
                        }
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
                                    .text(crate::text::t("Max. Verhältnis (0 = aus)"))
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
                                &mut self.params.fill_holes,
                                tf!("Löcher in Objekten füllen", "Fill holes inside objects"),
                            )
                            .on_hover_text(tf!("Bei Ringen (Perilipin) ausschalten, damit der Innenraum nicht zur Fläche zählt", "Turn off for rings (perilipin) so the inside is not counted as area"))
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

                        self.channel_ui(ui, ctx);
                        self.protein_ui(ui);
                        self.batch_ui(ui);
                        self.protocol_ui(ui, ctx);

                        ui.separator();
                        section_title(ui, &tf!("ZEITREIHE", "TIME SERIES"));
                        if ui
                            .button(tf!("Zeitreihe und Tracking …", "Time series and tracking …"))
                            .on_hover_text(tf!("Ordner mit Frames messen und Objekte verfolgen", "Measure a folder of frames and track objects"))
                            .clicked()
                        {
                            self.series_window = true;
                        }

                        ui.separator();
                        section_title(ui, &tf!("ABBILDUNG", "FIGURE"));
                        ui.checkbox(&mut self.figure_labels, tf!("Objektnummern zeigen", "Show object numbers"));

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

    fn review_window(&mut self, ctx: &egui::Context) {
        if !self.review_open {
            return;
        }
        let Some(image) = self.image.as_ref() else {
            self.review_open = false;
            return;
        };
        let Some(result) = image.result.as_ref() else {
            self.review_open = false;
            return;
        };
        let report =
            analizez_core::review(result, &self.params, self.threshold_uniformity.as_ref());
        let blobs = result.blobs.clone();
        let image_name = image.name.clone();
        let texture = image.texture.clone();
        let lang = self.lang;
        let mut decisions = self.review_decisions.clone();
        let mut summary = analizez_core::review_summary(&report, &decisions);
        let mut candidates = report.uncertain.clone();
        let learning_active = self.learning.enabled() && self.learning.ready();
        if learning_active {
            candidates.sort_by(|a, b| {
                let score_a = self.review_priority.get(a.blob_id).copied().unwrap_or(0.0);
                let score_b = self.review_priority.get(b.blob_id).copied().unwrap_or(0.0);
                score_b
                    .partial_cmp(&score_a)
                    .unwrap_or(Ordering::Equal)
                    .then_with(|| a.blob_id.cmp(&b.blob_id))
            });
        }
        if candidates.is_empty() {
            self.review_index = 0;
        } else {
            while self.review_index < candidates.len()
                && decisions
                    .get(candidates[self.review_index].blob_id)
                    .copied()
                    .flatten()
                    .is_some()
            {
                self.review_index += 1;
            }
        }
        let mut open = self.review_open;
        let mut close = false;
        let mut decision: Option<(usize, bool)> = None;
        let mut next = false;
        egui::Window::new(tf!("Prüfliste", "Review list"))
            .open(&mut open)
            .anchor(Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(560.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tf!("Sicher gezählt", "Counted as sure"))
                            .small()
                            .weak(),
                    );
                    ui.label(RichText::new(summary.final_count().to_string()).size(22.0).strong());
                    ui.separator();
                    ui.label(
                        RichText::new(tf!(
                            "Sicher {} · Bestätigt {} · Aussortiert {} · Offen {}",
                            "Sure {} · Confirmed {} · Rejected {} · Open {}",
                            summary.sure,
                            summary.confirmed,
                            summary.rejected,
                            summary.open
                        ))
                        .small(),
                    );
                });
                if learning_active {
                    ui.label(
                        RichText::new(tf!(
                            "Vorsortiert aus {} Entscheidungen. Die Reihenfolge ändert nur die Ansicht; offene Kandidaten bleiben in der Liste.",
                            "Pre-sorted from {} decisions. The order only changes the view; open candidates stay in the list.",
                            self.learning.count()
                        ))
                        .small()
                        .weak(),
                    );
                }
                if !report.image_warnings.is_empty() {
                    for warning in &report.image_warnings {
                        ui.label(
                            RichText::new(format!("! {warning}"))
                                .small()
                                .color(Color32::from_rgb(196, 140, 30)),
                        );
                    }
                }
                ui.separator();
                if candidates.is_empty() {
                    ui.label(
                        RichText::new(tf!(
                            "Alle Objekte sind sicher. Es gibt nichts zu prüfen.",
                            "All objects are sure. There is nothing to review."
                        ))
                        .strong(),
                    );
                    if ui.button(tf!("Schließen", "Close")).clicked() {
                        close = true;
                    }
                    return;
                }
                if self.review_index >= candidates.len() {
                    ui.label(
                        RichText::new(tf!(
                            "Prüfung abgeschlossen. Die endgültige Zahl steht oben.",
                            "Review complete. The final number is shown above."
                        ))
                        .strong(),
                    );
                    ui.label(tf!(
                        "Offene Kandidaten zählen nicht. Nur sichere und bestätigte Objekte gehen in die endgültige Zahl ein.",
                        "Open candidates are not counted. Only sure and confirmed objects enter the final number."
                    ));
                    if ui.button(tf!("Fertig", "Done")).clicked() {
                        close = true;
                    }
                    return;
                }
                let candidate = &candidates[self.review_index];
                let blob = blobs.iter().find(|blob| blob.id == candidate.blob_id);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tf!(
                            "Kandidat {} von {}",
                            "Candidate {} of {}",
                            self.review_index + 1,
                            candidates.len()
                        ))
                        .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Nr. {}", candidate.blob_id))
                                .monospace()
                                .strong(),
                        );
                    });
                });
                if let Some(blob) = blob {
                    let texture_size = texture.size_vec2();
                    let preview_scale = self
                        .image
                        .as_ref()
                        .map(|image| image.preview_scale.max(1e-6))
                        .unwrap_or(1.0);
                    let cx = blob.cx * preview_scale;
                    let cy = blob.cy * preview_scale;
                    let radius = (blob.d_eq * preview_scale * 1.7).max(20.0);
                    let min_x = (cx - radius).max(0.0);
                    let min_y = (cy - radius).max(0.0);
                    let max_x = (cx + radius).min(texture_size.x.max(1.0));
                    let max_y = (cy + radius).min(texture_size.y.max(1.0));
                    let uv = egui::Rect::from_min_max(
                        egui::pos2(min_x / texture_size.x.max(1.0), min_y / texture_size.y.max(1.0)),
                        egui::pos2(max_x / texture_size.x.max(1.0), max_y / texture_size.y.max(1.0)),
                    );
                    let response = ui.add(
                        egui::Image::new(&texture)
                            .uv(uv)
                            .fit_to_exact_size(egui::vec2(320.0, 260.0))
                            .maintain_aspect_ratio(true),
                    );
                    let center = response.rect.center();
                    let ring = (blob.d_eq * preview_scale / (radius * 2.0)).clamp(0.05, 0.5)
                        * response.rect.width().min(response.rect.height());
                    ui.painter().circle_stroke(
                        center,
                        ring,
                        Stroke::new(1.5, Color32::from_rgb(240, 170, 30)),
                    );
                    ui.label(
                        RichText::new(tf!(
                            "Ø {} {} · Fläche {} {}² · Rundheit {} · Solidität {}",
                            "Ø {} {} · area {} {}² · roundness {} · solidity {}",
                            fmt_de(blob.d_eq * self.image.as_ref().map(|i| i.factor()).unwrap_or(1.0), 2),
                            self.image.as_ref().map(|i| i.unit()).unwrap_or("px"),
                            fmt_de(blob.area * self.image.as_ref().map(|i| i.factor()).unwrap_or(1.0).powi(2), 1),
                            self.image.as_ref().map(|i| i.unit()).unwrap_or("px"),
                            fmt_de(blob.roundness, 2),
                            fmt_de(blob.solidity, 2)
                        ))
                        .small(),
                    );
                }
                for reason in &candidate.reasons {
                    ui.label(RichText::new(format!("• {}", if lang == analizez_core::Lang::De { reason.de() } else { reason.en() })).small());
                }
                if learning_active {
                    let score = self
                        .review_priority
                        .get(candidate.blob_id)
                        .copied()
                        .unwrap_or(0.0);
                    ui.label(
                        RichText::new(if score >= 0.0 {
                            tf!(
                                "Vorsortierung: eher Objekt",
                                "Pre-sort: likely an object"
                            )
                        } else {
                            tf!(
                                "Vorsortierung: eher kein Objekt",
                                "Pre-sort: likely not an object"
                            )
                        })
                        .small()
                        .weak(),
                    );
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(
                            RichText::new(tf!("Objekt", "Object"))
                                .strong()
                                .color(Color32::WHITE),
                        ).fill(Color32::from_rgb(16, 150, 120)))
                        .clicked()
                    {
                        decision = Some((candidate.blob_id, true));
                    }
                    if ui
                        .add(egui::Button::new(
                            RichText::new(tf!("Kein Objekt", "Not an object"))
                                .strong(),
                        ))
                        .clicked()
                    {
                        decision = Some((candidate.blob_id, false));
                    }
                    if ui.button(tf!("Später", "Later")).clicked() {
                        next = true;
                    }
                    if ui.button(tf!("Schließen", "Close")).clicked() {
                        close = true;
                    }
                });
                ui.label(
                    RichText::new(tf!(
                        "Nur sichere und bestätigte Objekte zählen. Ein offener Kandidat wird nicht mitgezählt.",
                        "Only sure and confirmed objects count. An open candidate is not counted."
                    ))
                    .small()
                    .weak(),
                );
            });
        if let Some((id, accepted)) = decision {
            if decisions.len() <= id {
                decisions.resize(id + 1, None);
            }
            decisions[id] = Some(accepted);
            self.review_decisions = decisions;
            if let Some(blob) = blobs.iter().find(|blob| blob.id == id) {
                self.learning.record(
                    &image_name,
                    id,
                    analizez_core::review_features(blob),
                    accepted,
                );
                if self.review_times.len() <= id {
                    self.review_times.resize(id + 1, None);
                }
                self.review_times[id] = Some(now_secs());
            }
            summary = analizez_core::review_summary(&report, &self.review_decisions);
            if let Some(image) = &mut self.image {
                image.selected = Some(id);
                image.focus_request = Some(id);
            }
            self.zoom = self.zoom.max(160.0);
            let next_open = candidates.iter().position(|candidate| {
                candidate.blob_id != id
                    && self
                        .review_decisions
                        .get(candidate.blob_id)
                        .copied()
                        .flatten()
                        .is_none()
            });
            self.review_index = next_open.unwrap_or(candidates.len());
            self.status = tf!(
                "Prüfung: {} sicher, {} bestätigt, {} aussortiert, {} offen.",
                "Review: {} sure, {} confirmed, {} rejected, {} open.",
                summary.sure,
                summary.confirmed,
                summary.rejected,
                summary.open
            );
        } else if next {
            let next_open = candidates
                .iter()
                .enumerate()
                .find_map(|(index, candidate)| {
                    (index != self.review_index
                        && self
                            .review_decisions
                            .get(candidate.blob_id)
                            .copied()
                            .flatten()
                            .is_none())
                    .then_some(index)
                });
            self.review_index = next_open.unwrap_or(candidates.len());
        }
        if !open || close {
            self.review_open = false;
        }
    }

    fn measurement_panel(&mut self, ctx: &egui::Context) {
        if self.tab != Tab::Analyse {
            return;
        }
        let mut open_review = false;
        egui::SidePanel::right("measurement")
            .resizable(true)
            .default_width(300.0)
            .min_width(260.0)
            .max_width(380.0)
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        section_title(ui, crate::text::t("MESSUNG"));
                        let Some(image) = self.image.as_ref() else {
                            ui.label(crate::text::t("Bild laden, um zu messen."));
                            return;
                        };
                        let Some(result) = image.result.as_ref() else {
                            ui.label(crate::text::t("Noch keine Messung."));
                            return;
                        };
                        let report = analizez_core::review(
                            result,
                            &self.params,
                            self.threshold_uniformity.as_ref(),
                        );
                        let summary =
                            analizez_core::review_summary(&report, &self.review_decisions);
                        let stats = image_stats(
                            &result.blobs,
                            result.width,
                            result.height,
                            image
                                .scale_file
                                .map(|scale| scale * image.file_per_analysis),
                        );
                        egui::Grid::new("measurement-summary")
                            .num_columns(2)
                            .spacing([10.0, 3.0])
                            .show(ui, |ui| {
                                ui.label(tf!("Kandidaten", "Candidates"));
                                ui.label(
                                    RichText::new(result.blobs.len().to_string())
                                        .monospace()
                                        .strong(),
                                );
                                ui.end_row();
                                ui.label(tf!("Sicher", "Sure"));
                                ui.label(RichText::new(summary.sure.to_string()).monospace());
                                ui.end_row();
                                ui.label(tf!("Bestätigt", "Confirmed"));
                                ui.label(RichText::new(summary.confirmed.to_string()).monospace());
                                ui.end_row();
                                ui.label(tf!("Aussortiert", "Rejected"));
                                ui.label(RichText::new(summary.rejected.to_string()).monospace());
                                ui.end_row();
                                ui.label(tf!("Offen", "Open"));
                                ui.label(
                                    RichText::new(summary.open.to_string()).monospace().color(
                                        if summary.open > 0 {
                                            Color32::from_rgb(196, 140, 30)
                                        } else {
                                            ui.visuals().text_color()
                                        },
                                    ),
                                );
                                ui.end_row();
                                ui.label(tf!("Endgültige Zahl", "Final count"));
                                ui.label(
                                    RichText::new(summary.final_count().to_string())
                                        .monospace()
                                        .strong()
                                        .size(16.0),
                                );
                                ui.end_row();
                                ui.label("Ø");
                                ui.label(format!(
                                    "{} {}",
                                    fmt_de(stats.mean_d * image.factor(), 2),
                                    image.unit()
                                ));
                                ui.end_row();
                            });
                        if summary.open > 0 || !report.uncertain.is_empty() {
                            ui.add_space(4.0);
                            if ui
                                .add(egui::Button::new(
                                    RichText::new(tf!(
                                        "Überprüfen ({})",
                                        "Review ({})",
                                        report.uncertain.len()
                                    ))
                                    .strong(),
                                ))
                                .clicked()
                            {
                                open_review = true;
                            }
                        }
                        if !report.image_warnings.is_empty() {
                            ui.add_space(4.0);
                            for warning in &report.image_warnings {
                                ui.label(
                                    RichText::new(format!("! {warning}"))
                                        .small()
                                        .color(Color32::from_rgb(196, 140, 30)),
                                );
                            }
                        }
                        if let Some(qc) = image.qc.as_ref() {
                            let color = match qc.grade {
                                0 => Color32::from_rgb(16, 150, 120),
                                1 => Color32::from_rgb(196, 140, 30),
                                _ => Color32::from_rgb(200, 70, 60),
                            };
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(tf!(
                                    "QC: {}",
                                    "QC: {}",
                                    crate::text::grade(qc.grade)
                                ))
                                .strong()
                                .color(color),
                            );
                            ui.label(
                                RichText::new(
                                    qc.flags
                                        .iter()
                                        .map(|flag| crate::text::qc_flag(flag))
                                        .collect::<Vec<_>>()
                                        .join(", "),
                                )
                                .small()
                                .weak(),
                            );
                        }
                        if let Some(selected) = image.selected {
                            if let Some(blob) = result.blobs.iter().find(|blob| blob.id == selected)
                            {
                                ui.separator();
                                section_title(ui, &tf!("AUSGEWÄHLT", "SELECTED"));
                                ui.label(
                                    RichText::new(format!(
                                        "Nr. {} · Ø {} {}",
                                        blob.id,
                                        fmt_de(blob.d_eq * image.factor(), 2),
                                        image.unit()
                                    ))
                                    .strong(),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "Fläche {} {}² · Rundheit {}",
                                        fmt_de(blob.area * image.factor() * image.factor(), 1),
                                        image.unit(),
                                        fmt_de(blob.roundness, 2)
                                    ))
                                    .small(),
                                );
                            }
                        }
                    });
            });
        if open_review {
            self.review_open = true;
            self.review_index = 0;
        }
    }

    fn bottom_bars(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("statusbar")
            .exact_height(22.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if let Some(image) = &self.image {
                        ui.label(
                            RichText::new(format!(
                                "{} × {} px",
                                image.original.0, image.original.1
                            ))
                            .small(),
                        );
                        ui.separator();
                        if image.scale_file.is_some() {
                            ui.label(
                                RichText::new(format!(
                                    "{:.3} µm/px",
                                    image.scale_file.unwrap_or(1.0)
                                ))
                                .small(),
                            );
                        } else {
                            ui.label(
                                RichText::new(tf!("kein Maßstab", "no scale"))
                                    .small()
                                    .color(Color32::from_rgb(196, 120, 30)),
                            );
                        }
                        ui.separator();
                        ui.label(RichText::new(format!("Zoom {:.0} %", self.zoom)).small());
                        ui.separator();
                        if let Some(result) = image.result.as_ref() {
                            let report = analizez_core::review(
                                result,
                                &self.params,
                                self.threshold_uniformity.as_ref(),
                            );
                            let summary =
                                analizez_core::review_summary(&report, &self.review_decisions);
                            if summary.open > 0 {
                                ui.label(
                                    RichText::new(format!(
                                        "{} endgültig · {} offen",
                                        summary.final_count(),
                                        summary.open
                                    ))
                                    .small()
                                    .color(Color32::from_rgb(196, 140, 30)),
                                );
                            } else {
                                ui.label(
                                    RichText::new(format!("{} Objekte", summary.final_count()))
                                        .small(),
                                );
                            }
                        }
                    } else {
                        ui.label(RichText::new(tf!("Bereit", "Ready")).small());
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(&self.status).small().weak());
                    });
                });
            });

        if self.image.is_none() {
            return;
        }
        let histogram = self.image.as_ref().map(|image| {
            let pixels = image.image.as_raw();
            let step = (pixels.len() / 4 / 160_000).max(1);
            let mut bins = [0u32; 64];
            let mut index = 0usize;
            while index + 2 < pixels.len() {
                let luma = 0.299 * pixels[index] as f32
                    + 0.587 * pixels[index + 1] as f32
                    + 0.114 * pixels[index + 2] as f32;
                let bin = ((luma / 256.0) * 64.0).floor().clamp(0.0, 63.0) as usize;
                bins[bin] += 1;
                index += 4 * step;
            }
            bins
        });
        egui::TopBottomPanel::bottom("histoband")
            .exact_height(84.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(tf!("HISTOGRAMM", "HISTOGRAM"))
                                .size(9.5)
                                .strong()
                                .color(ui.visuals().weak_text_color()),
                        );
                        if let Some(bins) = histogram {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(260.0, 54.0), Sense::hover());
                            let painter = ui.painter_at(rect);
                            painter.rect_filled(rect, 0.0, ui.visuals().extreme_bg_color);
                            let peak = bins.iter().copied().max().unwrap_or(1).max(1) as f32;
                            let width = rect.width() / bins.len() as f32;
                            for (index, value) in bins.iter().enumerate() {
                                let height = (*value as f32 / peak) * (rect.height() - 2.0);
                                painter.rect_filled(
                                    egui::Rect::from_min_size(
                                        egui::pos2(
                                            rect.left() + index as f32 * width,
                                            rect.bottom() - height,
                                        ),
                                        egui::vec2(width.max(1.0), height),
                                    ),
                                    0.0,
                                    Color32::from_rgb(70, 120, 105),
                                );
                            }
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(tf!("ANZEIGE", "DISPLAY"))
                                .size(9.5)
                                .strong()
                                .color(ui.visuals().weak_text_color()),
                        );
                        ui.add(
                            egui::Slider::new(&mut self.zoom, 100.0..=400.0)
                                .text(tf!("Zoom", "Zoom")),
                        );
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.show_mask, tf!("Schwelle", "Threshold"));
                            ui.checkbox(&mut self.show_cloud, tf!("Wolke", "Cloud"));
                            ui.checkbox(&mut self.show_ids, tf!("Nummern", "Numbers"));
                        });
                    });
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
            ui.label(
                RichText::new(crate::text::t("QC-Übersicht"))
                    .size(20.0)
                    .strong(),
            );
            if !self.batch_items.is_empty() {
                let red = self
                    .batch_items
                    .iter()
                    .filter(|item| item.grade >= 2)
                    .count();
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
            RichText::new(crate::text::t(
                "Ampel pro Bild. Klick auf den Namen öffnet das Bild.",
            ))
            .small()
            .weak(),
        );
        if self.batch_items.is_empty() {
            ui.add_space(12.0);
            ui.label(crate::text::t(
                "Noch keine Stapelauswertung. Links unter Stapelverarbeitung einen Ordner starten.",
            ));
            return;
        }
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.qc_only_problems,
                crate::text::t("Nur problematische Bilder"),
            );
            if ui.button(crate::text::t("Alle anzeigen")).clicked() {
                self.qc_only_problems = false;
            }
        });
        ui.separator();
        let mut open: Option<PathBuf> = None;
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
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
                RichText::new(crate::text::t(
                    "JPEG, PNG oder WebP · bleibt lokal im Programm",
                ))
                .small()
                .weak(),
            );
            if !self.status.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(&self.status).small());
            }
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
            ui.label(
                RichText::new(crate::text::t("ROI-Werkzeug"))
                    .small()
                    .strong(),
            );
            if ui
                .selectable_label(
                    image.roi_tool == Some(RoiTool::Rect),
                    crate::text::t("Rechteck"),
                )
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Rect);
            }
            if ui
                .selectable_label(
                    image.roi_tool == Some(RoiTool::Ellipse),
                    crate::text::t("Ellipse"),
                )
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Ellipse);
            }
            if ui
                .selectable_label(
                    image.roi_tool == Some(RoiTool::Freehand),
                    crate::text::t("Freihand"),
                )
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
                RichText::new(tf!("{} Region(en)", "{} region(s)", image.rois.len()))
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
            let picking = image.profile_pick;
            let mut want_profile = false;
            if ui
                .selectable_label(picking, tf!("Linienprofil", "Line profile"))
                .on_hover_text(tf!(
                    "Zwei Punkte setzen; das Profil zeigt die Distanz in µm",
                    "Place two points; the profile shows distance in µm"
                ))
                .clicked()
            {
                image.profile_pick = !picking;
                if image.profile_pick {
                    image.profile_points.clear();
                    image.profile_dirty = false;
                }
                want_profile = true;
            }
            self.profile_window |= want_profile;
        });
        if image.scale_file.is_none() {
            ui.colored_label(
                Color32::from_rgb(196, 120, 30),
                advice::text(Problem::MissingScale, self.lang),
            );
        }
        if image
            .intensity
            .as_ref()
            .is_some_and(|values| values.iter().any(|value| *value > 255.0))
        {
            ui.label(
                RichText::new(tf!(
                    "16-Bit-Bild: Intensitäten sind Rohwerte, die Segmentierung nutzt die 8-Bit-Vorschau. Schwellenwerte sind deshalb 8-Bit.",
                    "16-bit image: intensities are raw values; segmentation uses the 8-bit preview. Thresholds are therefore 8-bit."
                ))
                .small()
                .color(Color32::from_rgb(196, 120, 30)),
            );
        }
        if image
            .result
            .as_ref()
            .is_some_and(|result| result.blobs.len() < 3)
        {
            ui.colored_label(
                Color32::from_rgb(196, 120, 30),
                advice::text(Problem::TooFewObjects, self.lang),
            );
        }
        let channel_tex = image.channel_tex.clone();
        let enhanced = if self.enhance_preview {
            self.enhance_tex.clone()
        } else {
            None
        };
        let difference = if self.enhance_difference {
            self.enhance_diff_tex.clone()
        } else {
            None
        };
        let display = difference.as_ref().or(enhanced.as_ref()).or(channel_tex.as_ref());
        image.stage(
            ui,
            &result.blobs,
            self.zoom / 100.0,
            self.show_mask,
            self.show_cloud,
            self.show_ids,
            &self.status,
            self.blind,
            display,
        );
        if self.enhance.active() && (self.enhance_preview || self.enhance_difference) {
            ui.label(
                RichText::new(tf!(
                    "Bildvorschau verbessert. Messung und Export nutzen das Originalbild.",
                    "Image preview enhanced. Measurement and export use the original image."
                ))
                .small()
                .weak(),
            );
        }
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
        let mut table_state = std::mem::take(&mut self.table);
        let focus = render_results(
            ui,
            &result.blobs,
            &summaries,
            &cloud,
            &ripley,
            image.qc.as_ref(),
            uniformity,
            factor,
            unit,
            &self.group,
            &mut table_state,
        );
        self.table = table_state;
        if let Some(id) = focus {
            image.selected = Some(id);
            image.focus_request = Some(id);
            self.zoom = self.zoom.max(160.0);
        }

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
        let review_report =
            analizez_core::review(&result, &params, self.threshold_uniformity.as_ref());
        let review_states = analizez_core::review_states(&review_report, &self.review_decisions);
        let review_times = self.review_times.clone();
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
                    match export::csv(
                        &path,
                        &result.blobs,
                        factor,
                        unit,
                        &self.group,
                        &review_states,
                        &review_times,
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
            if ui
                .button(tf!("Objekte als Excel", "Objects as Excel"))
                .on_hover_text(tf!("Echte .xlsx-Datei mit Einheiten und Nachbarabstand", "Real .xlsx file with units and nearest-neighbour distance"))
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_objekte.xlsx"))
                    .add_filter("Excel", &["xlsx"])
                    .save_file()
                {
                    match export::xlsx_objects(
                        &path,
                        &result.blobs,
                        factor,
                        unit,
                        &self.group,
                        &review_states,
                        &review_times,
                    ) {
                        Ok(()) => self.status = tf!("Gespeichert: {}", "Saved: {}", path.display()),
                        Err(error) => self.status = crate::text::error(&error),
                    }
                }
            }
            if ui
                .button(tf!("Abbildung PDF", "Figure PDF"))
                .on_hover_text(tf!("Titel, Objektkreise und Maßstabsbalken", "Title, object circles and scale bar"))
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_abbildung.pdf"))
                    .add_filter("PDF", &["pdf"])
                    .save_file()
                {
                    self.status = export_figure_file(image, &result.blobs, self.figure_labels, &path, false);
                }
            }
            if ui
                .button(tf!("Abbildung SVG", "Figure SVG"))
                .on_hover_text(tf!("Vektorabbildung mit Maßstabsbalken", "Vector figure with scale bar"))
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_abbildung.svg"))
                    .add_filter("SVG", &["svg"])
                    .save_file()
                {
                    self.status = export_figure_file(image, &result.blobs, self.figure_labels, &path, true);
                }
            }
            if ui.button(crate::text::t("PDF-Bericht")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{base}_bericht.pdf"))
                    .add_filter(crate::text::t("PDF"), &["pdf"])
                    .save_file()
                {
                    let review_report = analizez_core::review(
                        &result,
                        &params,
                        self.threshold_uniformity.as_ref(),
                    );
                    let review_summary =
                        analizez_core::review_summary(&review_report, &self.review_decisions);
                    let accepted_ids: Vec<usize> = review_report
                        .sure_ids
                        .iter()
                        .copied()
                        .chain(
                            review_report
                                .uncertain
                                .iter()
                                .filter(|candidate| {
                                    self.review_decisions
                                        .get(candidate.blob_id)
                                        .copied()
                                        .flatten()
                                        == Some(true)
                                })
                                .map(|candidate| candidate.blob_id),
                        )
                        .collect();
                    let accepted_blobs: Vec<Blob> = result
                        .blobs
                        .iter()
                        .filter(|blob| accepted_ids.contains(&blob.id))
                        .cloned()
                        .collect();
                    let accepted_stats = image_stats(
                        &accepted_blobs,
                        result.width,
                        result.height,
                        image.scale_file.map(|scale| scale * image.file_per_analysis),
                    );
                    let methods = analizez_core::methods_text_lang(
                        &params,
                        image.scale_file,
                        accepted_blobs.len(),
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
                        let area: f32 = accepted_blobs.iter().map(|blob| blob.area).sum();
                        let area_um2 = area * image.factor() * image.factor();
                        Some((area_um2, self.pages.max(1), area_um2 * slice))
                    } else {
                        None
                    };
                    let group_labels = if parse_values(&self.group_c_text).is_empty() {
                        vec!["A".to_string(), "B".to_string()]
                    } else {
                        vec!["A".to_string(), "B".to_string(), "C".to_string()]
                    };
                    let stats_a = analizez_core::stats::boxplot_stats(&a_values);
                    let stats_b = analizez_core::stats::boxplot_stats(&b_values);
                    let image_ref = self
                        .source_path
                        .as_ref()
                        .and_then(|path| project::ImageRef::from_path(path).ok());
                    let extras = report::ReportExtras {
                        comparison,
                        multi: self.multi.clone(),
                        paired: self.paired_result.clone(),
                        group_labels,
                        label_a: "A".to_string(),
                        label_b: "B".to_string(),
                        repeat,
                        fingerprint: Some(analizez_core::fingerprint(&params, image.scale_file)),
                        volume,
                        flat_field: self.flat_field,
                        boxplot,
                        app_version: alpha().to_string(),
                        saved_at: project::utc_now(),
                        image_path: image_ref
                            .as_ref()
                            .map(|reference| reference.path.clone())
                            .unwrap_or_default(),
                        image_checksum: image_ref
                            .as_ref()
                            .map(|reference| reference.checksum.clone())
                            .unwrap_or_default(),
                        threshold_method: params.threshold_method.label().to_string(),
                        fill_holes: params.fill_holes,
                        roi_count: image.rois.len(),
                        coloc: self.coloc_result.clone(),
                        review: Some(review_summary),
                        q1_a: stats_a.q1,
                        q3_a: stats_a.q3,
                        q1_b: stats_b.q1,
                        q3_b: stats_b.q3,
                    };
                    match report::pdf(
                        &path,
                        &image.name,
                        &image.image,
                        &accepted_blobs,
                        &accepted_stats,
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
            ui.label(
                RichText::new(crate::text::t("ROI-Werkzeug"))
                    .small()
                    .strong(),
            );
            if ui
                .selectable_label(
                    image.roi_tool == Some(RoiTool::Rect),
                    crate::text::t("Rechteck"),
                )
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Rect);
            }
            if ui
                .selectable_label(
                    image.roi_tool == Some(RoiTool::Ellipse),
                    crate::text::t("Ellipse"),
                )
                .clicked()
            {
                image.roi_tool = Some(RoiTool::Ellipse);
            }
            if ui
                .selectable_label(
                    image.roi_tool == Some(RoiTool::Freehand),
                    crate::text::t("Freihand"),
                )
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
                RichText::new(tf!("{} Region(en)", "{} region(s)", image.rois.len()))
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
        let channel_tex = image.channel_tex.clone();
        image.stage(
            ui,
            &blobs,
            self.zoom / 100.0,
            self.show_mask,
            self.show_cloud,
            self.show_ids,
            &self.status,
            self.blind,
            channel_tex.as_ref(),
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

    /// Recompute the display textures for the preview. The original image and
    /// the measurement result are not touched.
    fn refresh_enhance(&mut self, ctx: &egui::Context) {
        self.enhance_dirty = false;
        if !self.enhance.active() || (!self.enhance_preview && !self.enhance_difference) {
            self.enhance_tex = None;
            self.enhance_diff_tex = None;
            return;
        }
        let Some(image) = &self.image else {
            self.enhance_tex = None;
            self.enhance_diff_tex = None;
            return;
        };
        let (width, height) = image.image.dimensions();
        let preview_w = ((width as f32 * image.preview_scale).round() as u32).clamp(1, width.max(1));
        let preview_h =
            ((height as f32 * image.preview_scale).round() as u32).clamp(1, height.max(1));
        let preview = if preview_w < width || preview_h < height {
            image::imageops::resize(
                &image.image,
                preview_w,
                preview_h,
                image::imageops::FilterType::Triangle,
            )
        } else {
            image.image.clone()
        };
        let enhanced = analizez_core::enhance(&preview, &self.enhance);
        let difference = analizez_core::enhance_difference(&preview, &enhanced);
        self.enhance_tex = Some(ctx.load_texture(
            "enhanced",
            ColorImage::from_rgba_unmultiplied(
                [preview_w as usize, preview_h as usize],
                enhanced.as_raw(),
            ),
            TextureOptions::LINEAR,
        ));
        self.enhance_diff_tex = Some(ctx.load_texture(
            "enhanced-difference",
            ColorImage::from_rgba_unmultiplied(
                [preview_w as usize, preview_h as usize],
                difference.as_raw(),
            ),
            TextureOptions::LINEAR,
        ));
    }

    /// Recompute the learned order for the current run. Called after a new
    /// measurement and when the switch is used, not after every decision, so
    /// the list does not jump while the sister works.
    fn refresh_learning_order(&mut self) {
        let priority = if self.learning.enabled() {
            match (self.learning.model(), self.image.as_ref()) {
                (Some(model), Some(image)) => image
                    .result
                    .as_ref()
                    .map(|result| {
                        result
                            .blobs
                            .iter()
                            .map(|blob| model.score(analizez_core::review_features(blob)))
                            .collect()
                    })
                    .unwrap_or_default(),
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        };
        self.review_priority = priority;
    }

    fn scale_window(&mut self, ctx: &egui::Context) {
        if !self.scale_prompt {
            return;
        }
        if self
            .image
            .as_ref()
            .map_or(true, |image| image.scale_file.is_some())
        {
            self.scale_prompt = false;
            return;
        }

        let mut open = true;
        let mut apply = false;
        let mut pixels = false;
        let mut draw = false;
        egui::Window::new(tf!("Maßstab fehlt", "Scale missing"))
            .anchor(Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .collapsible(false)
            .resizable(false)
            .default_width(470.0)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(tf!(
                        "Diese Datei bringt keinen Maßstab mit.",
                        "This file has no scale."
                    ))
                    .strong(),
                );
                ui.label(tf!(
                    "Ohne Maßstab rechnet das Programm in Pixeln. Durchmesser und Fläche bleiben vergleichbar, aber Dichte, Volumen und µm-Angaben sind nicht möglich.",
                    "Without a scale the program calculates in pixels. Diameter and area stay comparable, but density, volume and µm values are not possible."
                ));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(tf!("µm pro Pixel", "µm per pixel"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.scale_input)
                            .desired_width(90.0),
                    );
                    if ui.button(tf!("Übernehmen", "Apply")).clicked() {
                        apply = true;
                    }
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tf!("Maßstab zeichnen", "Draw scale")).clicked() {
                        draw = true;
                    }
                    if ui
                        .button(tf!(
                            "Ohne Maßstab in Pixeln rechnen",
                            "Calculate in pixels without a scale"
                        ))
                        .clicked()
                    {
                        pixels = true;
                    }
                });
            });

        if apply {
            self.apply_scale_text(ctx);
            if self
                .image
                .as_ref()
                .is_some_and(|image| image.scale_file.is_some())
            {
                self.scale_prompt = false;
                self.scale_pixels_ack = false;
            }
        } else if draw {
            self.scale_prompt = false;
            self.start_calibration();
        } else if pixels {
            self.scale_prompt = false;
            self.scale_pixels_ack = true;
            self.status = tf!(
                "Kein Maßstab: Werte in Pixeln. Für µm-Angaben Maßstab eintragen.",
                "No scale: values in pixels. Enter a scale for µm values."
            )
            .to_string();
        } else if !open {
            self.scale_prompt = false;
        }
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
            Some(mask) => {
                analizez_core::analyze_with_roi(&image.image, intensity, &self.params, mask)
            }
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
                let uniformity = {
                    let values = channel_values(
                        &image.image,
                        self.params.channel,
                        image.intensity.as_deref(),
                    );
                    analizez_core::background_uniformity(
                        &values,
                        result.width as usize,
                        result.height as usize,
                        self.params.threshold_method,
                        result.polarity == Polarity::Dark,
                    )
                };
                let review_len = result.blobs.len() + 1;
                let priority = if self.learning.enabled() {
                    self.learning
                        .model()
                        .map(|model| {
                            result
                                .blobs
                                .iter()
                                .map(|blob| model.score(analizez_core::review_features(blob)))
                                .collect()
                        })
                        .unwrap_or_default()
                } else {
                    Vec::new()
                };
                image.result = Some(result);
                self.review_priority = priority;
                image.cloud = Some(cloud);
                image.qc = Some(qc);
                self.review_decisions = vec![None; review_len];
                self.review_times = vec![None; review_len];
                self.review_index = 0;
                self.review_open = false;
                image.ai_flags.clear();
                image.refresh_textures(ctx);
                self.protein = None;
                self.threshold_uniformity = Some(uniformity);
                self.coloc_result = None;
                self.coloc_objects.clear();
                self.coloc_pixels.clear();
                self.coloc_hist.clear();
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
        if self.channel_mode != ChannelMode::Original {
            self.refresh_channel(ctx);
        }
    }

    fn channel_ui(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.separator();
        section_title(ui, crate::text::t("KANALANSICHT"));
        let mut changed = false;
        let before_settings = self.channel_settings;
        let before_math = (self.math_a, self.math_b, self.math_op);
        let mut mode = self.channel_mode;
        ui.label(RichText::new(crate::text::t("Vorschau")).small().weak());
        ui.horizontal_wrapped(|ui| {
            for (choice, label) in [
                (ChannelMode::Original, crate::text::t("Original")),
                (ChannelMode::Composite, "LUT"),
                (ChannelMode::Single(Channel::Red), crate::text::t("Rot")),
                (ChannelMode::Single(Channel::Green), crate::text::t("Grün")),
                (ChannelMode::Single(Channel::Blue), crate::text::t("Blau")),
                (ChannelMode::Single(Channel::Luma), crate::text::t("Grau")),
                (ChannelMode::Math, crate::text::t("A−B / A÷B")),
            ] {
                ui.selectable_value(&mut mode, choice, label);
            }
        });
        ui.label(RichText::new(channel_mode_label(mode)).small().weak());
        if mode != self.channel_mode {
            self.channel_mode = mode;
            changed = true;
        }
        if self.channel_mode != ChannelMode::Original {
            for (index, channel) in [Channel::Red, Channel::Green, Channel::Blue]
                .into_iter()
                .enumerate()
            {
                ui.horizontal(|ui| {
                    ui.checkbox(
                        &mut self.channel_settings[index].enabled,
                        channel_label(&channel),
                    );
                    egui::ComboBox::from_id_salt(format!("lut-{index}"))
                        .selected_text(lut_label(self.channel_settings[index].lut))
                        .show_ui(ui, |ui| {
                            for lut in [
                                Lut::Gray,
                                Lut::Red,
                                Lut::Green,
                                Lut::Blue,
                                Lut::Magenta,
                                Lut::Cyan,
                                Lut::Yellow,
                            ] {
                                if ui
                                    .selectable_value(
                                        &mut self.channel_settings[index].lut,
                                        lut,
                                        lut_label(lut),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("0").small().weak());
                    if ui
                        .add(
                            egui::Slider::new(&mut self.channel_settings[index].low, 0.0..=254.0)
                                .show_value(false),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .add(
                            egui::Slider::new(&mut self.channel_settings[index].high, 1.0..=255.0)
                                .show_value(false),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    ui.label(RichText::new("255").small().weak());
                });
            }
        }
        if self.channel_mode == ChannelMode::Math {
            ui.horizontal(|ui| {
                ui.label("A");
                math_channel_combo(ui, "math-a", &mut self.math_a);
                ui.label("B");
                math_channel_combo(ui, "math-b", &mut self.math_b);
                egui::ComboBox::from_id_salt("math-op")
                    .selected_text(match self.math_op {
                        MathOp::Subtract => crate::text::t("A − B"),
                        MathOp::Ratio => crate::text::t("A / B"),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.math_op,
                            MathOp::Subtract,
                            crate::text::t("A − B"),
                        );
                        ui.selectable_value(
                            &mut self.math_op,
                            MathOp::Ratio,
                            crate::text::t("A / B"),
                        );
                    });
            });
            ui.label(
                RichText::new(crate::text::t(
                    "A − B: orange = A größer, blau = B größer. A / B: hell = mehr A pro B.",
                ))
                .small()
                .weak(),
            );
        }
        changed |= before_settings != self.channel_settings;
        changed |= before_math != (self.math_a, self.math_b, self.math_op);
        if changed {
            self.refresh_channel(ctx);
        }
    }

    fn refresh_channel(&mut self, ctx: &egui::Context) {
        let Some(image) = &mut self.image else {
            return;
        };
        if self.channel_mode == ChannelMode::Original {
            image.channel_tex = None;
            return;
        }
        let [preview_w, preview_h] = image.texture.size();
        let source = if image.image.dimensions() == (preview_w as u32, preview_h as u32) {
            image.image.clone()
        } else {
            image::imageops::resize(
                &image.image,
                preview_w as u32,
                preview_h as u32,
                image::imageops::FilterType::Triangle,
            )
        };
        let rendered = channels::render(
            &source,
            self.channel_mode,
            &self.channel_settings,
            self.math_a,
            self.math_b,
            self.math_op,
        );
        image.channel_tex = Some(ctx.load_texture(
            "channel-preview",
            egui::ColorImage::from_rgba_unmultiplied(
                [rendered.width() as usize, rendered.height() as usize],
                rendered.as_raw(),
            ),
            egui::TextureOptions::LINEAR,
        ));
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
        if ui
            .button(crate::text::t("Protein im Tröpfchen messen"))
            .clicked()
        {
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
        if ui
            .button(crate::text::t("Kolokalisation berechnen"))
            .clicked()
        {
            self.measure_coloc();
        }
        if ui
            .button(tf!(
                "Kolokalisation im Detail …",
                "Colocalization in detail …"
            ))
            .on_hover_text(tf!(
                "Costes-p, Streudiagramm, 2D-Histogramm und Pearson pro Objekt",
                "Costes p, scatter plot, 2D histogram and Pearson per object"
            ))
            .clicked()
        {
            self.coloc_window = true;
            if self.coloc_result.is_none() {
                self.compute_coloc();
            }
        }
        if ui
            .button(crate::text::t("Kanäle ausrichten"))
            .on_hover_text(crate::text::t(
                "Verschiebt Grün per Kreuzkorrelation auf Rot",
            ))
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
        let values = channel_values(
            &image.image,
            self.protein_channel,
            image.intensity.as_deref(),
        );
        self.protein = Some(protein_stats(
            &values,
            result.width,
            result.height,
            &result.blobs,
            self.protein_threshold,
        ));
    }

    fn measure_coloc(&mut self) {
        self.coloc_options.threshold_a = self.coloc_threshold_a;
        self.coloc_options.threshold_b = self.coloc_threshold_b;
        self.compute_coloc();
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
                .on_hover_text(crate::text::t(
                    "Alle Bilder im Ordner mit den aktuellen Einstellungen messen",
                ))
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
                if ui.button(crate::text::t("Start")).clicked()
                    && !self.batch_folder.trim().is_empty()
                {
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
                self.batch_message =
                    tf!("Starte Ordner: {}", "Starting folder: {}", folder.display());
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
            RichText::new(crate::text::t(
                "Einstellungen als JSON sichern, damit eine Auswertung reproduzierbar bleibt.",
            ))
            .small()
            .weak(),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(crate::text::t("Vorlagen:")).small().weak());
            for (kind, label) in [
                (Template::Droplets, crate::text::t("Tröpfchen")),
                (Template::Protein, crate::text::t("Protein")),
                (Template::Colocalization, crate::text::t("Kolokalisation")),
            ] {
                if ui.small_button(label).clicked() {
                    let mut protocol = Protocol::template(kind);
                    if let Some(image) = &self.image {
                        protocol.scale_um_per_px = image.scale_file;
                        protocol.scale_source = image.scale_source.clone();
                    }
                    self.apply_protocol(protocol, ctx);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(
                &mut self.blind,
                crate::text::t("Blindmodus (Name verbergen)"),
            );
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
                    match Protocol::load_checked(&path) {
                        Ok(loaded) => {
                            self.pending_protocol = Some(loaded);
                            self.status =
                                crate::text::t("Protokoll geprüft. Vorschau ansehen.").to_string();
                        }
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
                        self.fiji_area_col =
                            pick_column(&table.header, &["area", "fläche", "flaeche"], 0);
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
                ui.horizontal(|ui| {
                    ui.label(tf!("Einheit der Fiji-Werte", "Unit of the Fiji values"));
                    egui::ComboBox::from_id_salt("fiji-unit")
                        .selected_text(&self.fiji_unit)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.fiji_unit, "px".to_string(), "px");
                            ui.selectable_value(&mut self.fiji_unit, "µm".to_string(), "µm");
                        });
                    ui.label(tf!("µm/px", "µm/px"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.fiji_scale_input)
                            .desired_width(64.0)
                            .hint_text(
                                self.image
                                    .as_ref()
                                    .and_then(|image| image.scale_file)
                                    .map(|scale| format!("{scale:.4}"))
                                    .unwrap_or_default(),
                            ),
                    );
                });
                let own_um = self.image.as_ref().is_some_and(|image| image.scale_file.is_some());
                let scale = parse_number(&self.fiji_scale_input)
                    .max(0.0)
                    .max(self.image.as_ref().and_then(|image| image.scale_file).unwrap_or(0.0));
                let convert = |value: f32| fiji_value_to_own_unit(value, &self.fiji_unit, own_um, scale);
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
                            let fiji = convert(median(&fiji_diam));
                            ui.label(fmt_de(d.median, 3));
                            ui.label(fmt_de(fiji, 3));
                            ui.label(format!("{:+.3} ({:+.1} %)", fiji - d.median, relative(fiji, d.median)));
                        } else {
                            ui.label("—");
                            ui.label(fmt_de(convert(median(&fiji_diam)), 3));
                            ui.label(crate::text::t("kein eigenes Ergebnis"));
                        }
                        ui.end_row();
                        ui.label(crate::text::t("Fläche"));
                        if let Some((_, area)) = &own {
                            let factor = if self.fiji_unit == "px" && own_um { scale } else { 1.0 };
                            let fiji = median(&fiji_area) * factor * factor;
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
                    RichText::new(tf!(
                        "Die Werte werden in die eigene Einheit umgerechnet. Die Segmentierung bleibt anders als das MorphoLibJ-Makro; die Abweichung ist kein Fehler der Umrechnung.",
                        "Values are converted to the app unit. The segmentation still differs from the MorphoLibJ macro; the difference is not a conversion error."
                    ))
                    .small()
                    .weak(),
                );
            });
        }
        egui::CollapsingHeader::new(crate::text::t("Gruppenvergleich"))
            .default_open(true)
            .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(
                    &mut self.paired_mode,
                    false,
                    crate::text::t("Unabhängig (2–3 Gruppen)"),
                );
                ui.selectable_value(
                    &mut self.paired_mode,
                    true,
                    crate::text::t("Gepaart (2 Messreihen)"),
                );
            });
            ui.label(
                RichText::new(if self.paired_mode {
                    crate::text::t("Wertepaare in gleicher Reihenfolge: A1/B1, A2/B2 …")
                } else {
                    crate::text::t("Werte je Gruppe, getrennt durch Komma, Semikolon oder Leerzeichen.")
                })
                .small()
                .weak(),
            );
            ui.add(
                egui::TextEdit::multiline(&mut self.group_a_text)
                    .desired_rows(2)
                    .hint_text(if self.paired_mode {
                        crate::text::t("Messreihe A")
                    } else {
                        crate::text::t("Gruppe A")
                    }),
            );
            ui.add(
                egui::TextEdit::multiline(&mut self.group_b_text)
                    .desired_rows(2)
                    .hint_text(if self.paired_mode {
                        crate::text::t("Messreihe B")
                    } else {
                        crate::text::t("Gruppe B")
                    }),
            );
            if !self.paired_mode {
                ui.add(
                    egui::TextEdit::multiline(&mut self.group_c_text)
                        .desired_rows(2)
                        .hint_text(crate::text::t("Gruppe C (optional)")),
                );
            }
            if ui.button(crate::text::t("Vergleichen")).clicked() {
                let a = parse_values(&self.group_a_text);
                let b = parse_values(&self.group_b_text);
                if self.paired_mode {
                    if a.is_empty() || b.is_empty() {
                        self.status = crate::text::t(
                            "Bitte zwei Messreihen mit Werten eingeben.",
                        )
                        .to_string();
                    } else {
                        self.paired_result = Some(analizez_core::stats::paired(&a, &b));
                        self.multi = None;
                        self.comparison = None;
                        self.status = crate::text::t("Gepaarter Test berechnet.").to_string();
                    }
                } else {
                    let c = parse_values(&self.group_c_text);
                    let mut groups = vec![a.clone(), b.clone()];
                    if !c.is_empty() {
                        groups.push(c);
                    }
                    self.multi = Some(analizez_core::stats::kruskal_wallis(&groups));
                    self.paired_result = None;
                    self.comparison = if groups.len() == 2 && groups.iter().all(|values| values.len() >= 2)
                    {
                        Some(analizez_core::compare_groups(&a, &b))
                    } else {
                        None
                    };
                    self.status = if groups.iter().any(|values| values.len() < 2) {
                        crate::text::t(
                            "Mindestens eine Gruppe ist zu klein. Der Test braucht zwei Werte pro Gruppe.",
                        )
                        .to_string()
                    } else {
                        crate::text::t("Kruskal-Wallis berechnet.").to_string()
                    };
                }
            }
            if let Some(result) = &self.multi {
                let labels = if parse_values(&self.group_c_text).is_empty() {
                    vec!["A", "B"]
                } else {
                    vec!["A", "B", "C"]
                };
                for (index, group) in result.groups.iter().enumerate() {
                    let label = labels.get(index).copied().unwrap_or("?");
                    ui.label(
                        RichText::new(format!(
                            "{label}: n={} · Mittel {:.2} · Median {:.2} · SD {:.2}",
                            group.n, group.mean, group.median, group.sd
                        ))
                        .small(),
                    );
                }
                ui.label(
                    RichText::new(format!(
                        "Kruskal-Wallis: H {:.3} · df {} · p {:.4}",
                        result.kruskal_h, result.kruskal_df, result.kruskal_p
                    ))
                    .small()
                    .strong(),
                );
                for pair in &result.pairs {
                    let a = labels.get(pair.a).copied().unwrap_or("?");
                    let b = labels.get(pair.b).copied().unwrap_or("?");
                    ui.label(
                        RichText::new(format!(
                            "{}–{}: z {:.2} · p roh {:.4} · p Holm {:.4}{}",
                            a,
                            b,
                            pair.z,
                            pair.p_raw,
                            pair.p_adjusted,
                            if pair.significant {
                                " *"
                            } else {
                                ""
                            }
                        ))
                        .small()
                        .monospace(),
                    );
                }
                if let Some(warning) = &result.warning {
                    ui.colored_label(
                        Color32::from_rgb(196, 120, 30),
                        stats_warning(warning),
                    );
                }
                ui.label(
                    RichText::new(crate::text::t(
                        "* = nach Holm-Korrektur p < 0,05. Die Korrektur gilt für alle Paare zusammen.",
                    ))
                    .small()
                    .weak(),
                );
            }
            if let Some(result) = &self.paired_result {
                ui.label(
                    RichText::new(format!(
                        "n = {} Paare · A {:.2} · B {:.2} · Differenz {:.2} ± {:.2}",
                        result.n, result.mean_a, result.mean_b, result.mean_diff, result.sd_diff
                    ))
                    .small(),
                );
                ui.label(
                    RichText::new(format!(
                        "Gepaarter t-Test: t {:.3} · p {:.4} · Wilcoxon W {:.1} · p {:.4}",
                        result.t, result.p, result.wilcoxon_w, result.wilcoxon_p
                    ))
                    .small()
                    .strong(),
                );
                if let Some(warning) = &result.warning {
                    ui.colored_label(
                        Color32::from_rgb(196, 120, 30),
                        stats_warning(warning),
                    );
                }
            }
            if self.multi.is_some() || self.paired_result.is_some() {
                if ui.button(crate::text::t("Statistik als CSV")).clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name("analizez_statistik.csv")
                        .add_filter(crate::text::t("CSV-Tabelle"), &["csv"])
                        .save_file()
                    {
                        let a = parse_values(&self.group_a_text);
                        let b = parse_values(&self.group_b_text);
                        let c = parse_values(&self.group_c_text);
                        let mut groups = vec![("A".to_string(), a.clone()), ("B".to_string(), b.clone())];
                        if !c.is_empty() {
                            groups.push(("C".to_string(), c));
                        }
                        match export::stats_csv(
                            &path,
                            &groups,
                            self.multi.as_ref(),
                            self.paired_result.as_ref(),
                        ) {
                            Ok(()) => {
                                self.status = tf!(
                                    "Gespeichert: {}",
                                    "Saved: {}",
                                    path.display()
                                )
                            }
                            Err(error) => self.status = crate::text::error(&error),
                        }
                    }
                }
            }
            if !self.paired_mode {
                if let (Some(result), true) = (&self.comparison, self.multi.is_some()) {
                    ui.label(
                        RichText::new(format!(
                            "Cohen d {:.2} · Hedges g {:.2} · Mann-Whitney p {:.4} · Welch p {:.4}",
                            result.cohen_d, result.hedges_g, result.mann_whitney_p, result.welch_p
                        ))
                        .small(),
                    );
                    for (index, group) in [&result.a, &result.b].iter().enumerate() {
                        ui.label(
                            RichText::new(format!(
                                "{}: n={} · 95-%-CI {:.2}–{:.2}",
                                if index == 0 { "A" } else { "B" },
                                group.n,
                                group.ci_low,
                                group.ci_high
                            ))
                            .small(),
                        );
                    }
                    let _ = &self.multi;
                    if ui.button(crate::text::t("Boxplot als PNG")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("analizez_boxplot.png")
                            .add_filter("PNG", &["png"])
                            .save_file()
                        {
                            let a = parse_values(&self.group_a_text);
                            let b = parse_values(&self.group_b_text);
                            match analizez_core::boxplot_png(&path, &a, &b, "A", "B") {
                                Ok(()) => {
                                    self.status = tf!(
                                        "Boxplot: {}",
                                        "Box plot: {}",
                                        path.display()
                                    )
                                }
                                Err(error) => self.status = crate::text::error(&error),
                            }
                        }
                    }
                    if ui.button(tf!("Violin als PNG", "Violin as PNG")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("analizez_violin.png")
                            .add_filter("PNG", &["png"])
                            .save_file()
                        {
                            let a = parse_values(&self.group_a_text);
                            let b = parse_values(&self.group_b_text);
                            let groups: Vec<(&str, &[f32])> =
                                vec![("A", a.as_slice()), ("B", b.as_slice())];
                            match analizez_core::violin_image(&groups, "") {
                                Ok(image) => match image.save(&path) {
                                    Ok(()) => {
                                        self.status = tf!("Violin: {}", "Violin: {}", path.display())
                                    }
                                    Err(error) => {
                                        self.status = crate::text::error(&format!(
                                            "Speichern fehlgeschlagen: {error}"
                                        ))
                                    }
                                },
                                Err(error) => self.status = crate::text::error(&error),
                            }
                        }
                    }
                }
            }
        });
    }

    fn protocol_preview_window(&mut self, ctx: &egui::Context) {
        if self.pending_protocol.is_none() {
            return;
        }
        let mut apply = false;
        let mut cancel = false;
        if let Some(pending) = &self.pending_protocol {
            let protocol = &pending.protocol;
            egui::Window::new(crate::text::t("Protokoll laden: Vorschau"))
                .collapsible(false)
                .resizable(true)
                .default_width(520.0)
                .show(ctx, |ui| {
                    if pending.warnings.is_empty() {
                        ui.label(
                            RichText::new(crate::text::t(
                                "Protokoll ist vollständig und die Prüfsumme stimmt.",
                            ))
                            .small()
                            .color(Color32::from_rgb(16, 150, 120)),
                        );
                    } else {
                        for warning in &pending.warnings {
                            ui.colored_label(
                                Color32::from_rgb(196, 120, 30),
                                protocol_warning_text(warning),
                            );
                        }
                    }
                    if advice::scale_mismatch(
                        protocol.scale_um_per_px,
                        self.image.as_ref().and_then(|image| image.scale_file),
                    ) {
                        ui.colored_label(
                            Color32::from_rgb(196, 120, 30),
                            advice::text(Problem::ProtocolMismatch, self.lang),
                        );
                    }
                    ui.separator();
                    ui.label(RichText::new(crate::text::t("Übernommene Werte")).strong());
                    egui::Grid::new("protocol-preview-grid")
                        .num_columns(2)
                        .striped(true)
                        .spacing([12.0, 4.0])
                        .show(ui, |ui| {
                            let scale = protocol
                                .scale_um_per_px
                                .map(|value| format!("{value:.5} µm/px"))
                                .unwrap_or_else(|| crate::text::t("kein Maßstab").to_string());
                            preview_row(ui, crate::text::t("Maßstab"), &scale);
                            preview_row(
                                ui,
                                crate::text::t("Schwelle"),
                                &format!("{}", protocol.params.threshold_offset),
                            );
                            preview_row(
                                ui,
                                crate::text::t("Min. / Max."),
                                &format!("{} / {}", protocol.params.min_d, protocol.params.max_d),
                            );
                            preview_row(
                                ui,
                                crate::text::t("Polarität"),
                                polarity_label(&protocol.params.polarity),
                            );
                            preview_row(
                                ui,
                                crate::text::t("Kanal"),
                                channel_label(&protocol.params.channel),
                            );
                            preview_row(
                                ui,
                                crate::text::t("Protein-Kanal"),
                                &format!(
                                    "{} · {:.2}×",
                                    channel_label(&protocol.protein_channel),
                                    protocol.protein_threshold
                                ),
                            );
                            preview_row(
                                ui,
                                "A / B",
                                &format!(
                                    "{} / {} · {:.0} / {:.0}",
                                    channel_label(&protocol.coloc_channel_a),
                                    channel_label(&protocol.coloc_channel_b),
                                    protocol.coloc_threshold_a,
                                    protocol.coloc_threshold_b
                                ),
                            );
                            preview_row(
                                ui,
                                crate::text::t("Gruppe"),
                                &format!(
                                    "{} · {}",
                                    protocol.group,
                                    if protocol.blind {
                                        crate::text::t("blind")
                                    } else {
                                        crate::text::t("nicht blind")
                                    }
                                ),
                            );
                        });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(crate::text::t("Übernehmen")).clicked() {
                            apply = true;
                        }
                        if ui.button(crate::text::t("Abbrechen")).clicked() {
                            cancel = true;
                        }
                    });
                });
        }
        if apply {
            if let Some(loaded) = self.pending_protocol.take() {
                self.apply_protocol(loaded.protocol, ctx);
            }
        } else if cancel {
            self.pending_protocol = None;
            self.status = crate::text::t("Protokoll laden abgebrochen.").to_string();
        }
    }

    fn apply_protocol(&mut self, protocol: Protocol, ctx: &egui::Context) {
        let mismatch = advice::scale_mismatch(
            protocol.scale_um_per_px,
            self.image.as_ref().and_then(|image| image.scale_file),
        );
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
        self.status = if mismatch {
            advice::text(Problem::ProtocolMismatch, self.lang).to_string()
        } else {
            crate::text::t("Protokoll geladen.").to_string()
        };
    }

    fn apply_assistant_template(&mut self, kind: Template, ctx: &egui::Context) {
        let mut protocol = Protocol::template(kind);
        if let Some(image) = &self.image {
            protocol.scale_um_per_px = image.scale_file;
            protocol.scale_source = image.scale_source.clone();
        }
        self.apply_protocol(protocol, ctx);
    }

    fn assistant_window(&mut self, ctx: &egui::Context) {
        if !self.assistant.open {
            return;
        }
        let step = self.assistant.step;
        let dark = self.dark;
        let mut action = None;
        let image_name = self.image.as_ref().map(|image| image.name.clone());
        let scale_source = self
            .image
            .as_ref()
            .map(|image| scale_source_label(&image.scale_source))
            .unwrap_or_default();
        let result = self.image.as_ref().and_then(|image| {
            image.result.as_ref().map(|result| {
                let mean_px = if result.blobs.is_empty() {
                    0.0
                } else {
                    result.blobs.iter().map(|blob| blob.d_eq).sum::<f32>()
                        / result.blobs.len() as f32
                };
                (
                    result.blobs.len(),
                    mean_px * image.factor(),
                    image.unit(),
                    image.qc.as_ref().map(|qc| qc.grade),
                )
            })
        });
        let suggestion = recommended_template(image_name.as_deref().unwrap_or(""));
        let suggestion_label = match suggestion {
            Template::Droplets => tf!("Tröpfchen", "Droplets"),
            Template::Protein => tf!("Protein", "Protein"),
            Template::Colocalization => tf!("Kolokalisation", "Colocalization"),
        };

        egui::Window::new(tf!("Erste Schritte", "First steps"))
            .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .collapsible(false)
            .resizable(false)
            .default_width(500.0)
            .show(ctx, |ui| {
                ui.set_max_width(480.0);
                ui.horizontal(|ui| {
                    draw_logo_size(ui, dark, 38.0);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("analizez").size(16.0).strong());
                        ui.label(
                            RichText::new(tf!(
                                "Schritt {} von 4",
                                "Step {} of 4",
                                step + 1
                            ))
                            .small()
                            .strong()
                            .color(Color32::from_rgb(16, 150, 120)),
                        );
                    });
                });
                ui.add_space(4.0);
                ui.add_space(4.0);
                match step {
                    0 => {
                        ui.label(
                            RichText::new(tf!(
                                "Willkommen. In vier kurzen Schritten kommen Sie zum ersten Ergebnis.",
                                "Welcome. Four short steps bring you to your first result."
                            ))
                            .size(18.0)
                            .strong(),
                        );
                        ui.add_space(4.0);
                        ui.label(tf!(
                            "1. Bild laden. Sie können ein eigenes Bild wählen oder das Beispiel nehmen.",
                            "1. Load an image. Choose your own image or use the demo."
                        ));
                        if let Some(name) = &image_name {
                            ui.colored_label(
                                Color32::from_rgb(16, 150, 120),
                                tf!("Geladen: {}", "Loaded: {}", name),
                            );
                        } else {
                            ui.horizontal(|ui| {
                                if ui.button(tf!("Bild laden …", "Load image …")).clicked() {
                                    action = Some(AssistantAction::Pick);
                                }
                                if ui.button(tf!("Beispiel laden", "Load demo")).clicked() {
                                    action = Some(AssistantAction::Demo);
                                }
                            });
                        }
                    }
                    1 => {
                        ui.label(
                            RichText::new(tf!(
                                "2. Maßstab setzen. Ohne Maßstab sind alle Werte in Pixel.",
                                "2. Set the scale. Without a scale all values are in pixels."
                            ))
                            .size(18.0)
                            .strong(),
                        );
                        ui.add_space(4.0);
                        if image_name.is_none() {
                            ui.label(tf!(
                                "Noch kein Bild geladen. Sie können diesen Schritt überspringen.",
                                "No image loaded yet. You can skip this step."
                            ));
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(tf!("µm pro Pixel", "µm per pixel"));
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.scale_input)
                                        .desired_width(90.0),
                                );
                                if ui.button(tf!("Übernehmen", "Apply")).clicked() {
                                    action = Some(AssistantAction::ApplyScale);
                                }
                                if ui.button(tf!("Maßstab zeichnen", "Draw scale")).clicked() {
                                    action = Some(AssistantAction::DrawScale);
                                }
                            });
                            if !scale_source.is_empty() {
                                ui.label(
                                    RichText::new(tf!(
                                        "Aktuell: {}",
                                        "Current: {}",
                                        scale_source
                                    ))
                                    .small()
                                    .weak(),
                                );
                            }
                        }
                    }
                    2 => {
                        ui.label(
                            RichText::new(tf!(
                                "3. Passendes Protokoll. Eine Vorlage setzt Kanal, Schwelle und Gruppe.",
                                "3. Matching protocol. A template sets channel, threshold and group."
                            ))
                            .size(18.0)
                            .strong(),
                        );
                        ui.add_space(4.0);
                        ui.colored_label(
                            Color32::from_rgb(16, 150, 120),
                            tf!("Vorschlag: {}", "Suggested: {}", suggestion_label),
                        );
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tf!("Vorschlag übernehmen", "Use suggestion")).clicked() {
                                action = Some(AssistantAction::Template(suggestion));
                            }
                            if ui.button(tf!("Tröpfchen", "Droplets")).clicked() {
                                action = Some(AssistantAction::Template(Template::Droplets));
                            }
                            if ui.button(tf!("Protein", "Protein")).clicked() {
                                action = Some(AssistantAction::Template(Template::Protein));
                            }
                            if ui.button(tf!("Kolokalisation", "Colocalization")).clicked() {
                                action =
                                    Some(AssistantAction::Template(Template::Colocalization));
                            }
                        });
                        ui.label(
                            RichText::new(tf!(
                                "Die Vorlage ist ein Startpunkt. Sie können später jede Einstellung ändern.",
                                "The template is a starting point. You can change every setting later."
                            ))
                            .small()
                            .weak(),
                        );
                    }
                    _ => {
                        ui.label(
                            RichText::new(tf!(
                                "4. Auswerten. Das Ergebnis steht direkt hier.",
                                "4. Analyse. The result appears right here."
                            ))
                            .size(18.0)
                            .strong(),
                        );
                        ui.add_space(4.0);
                        if image_name.is_none() {
                            ui.label(tf!(
                                "Für das Ergebnis fehlt noch ein Bild.",
                                "A result still needs an image."
                            ));
                            if ui
                                .button(tf!(
                                    "Beispiel laden und auswerten",
                                    "Load demo and analyse"
                                ))
                                .clicked()
                            {
                                action = Some(AssistantAction::DemoEvaluate);
                            }
                        } else if let Some((count, mean, unit, grade)) = result {
                            ui.label(
                                RichText::new(tf!(
                                    "Fertig: {} Objekte · Mittelwert Ø {:.2} {} · QC {}",
                                    "Done: {} objects · mean Ø {:.2} {} · QC {}",
                                    count,
                                    mean,
                                    unit,
                                    crate::text::grade(grade.unwrap_or(0))
                                ))
                                .strong(),
                            );
                            ui.label(tf!(
                                "Prüfen Sie die gelben Ringe am Bild. Dann können Sie den Bericht speichern.",
                                "Check the yellow rings on the image. Then you can save the report."
                            ));
                        } else {
                            ui.label(tf!(
                                "Das Bild ist geladen, aber noch nicht ausgewertet.",
                                "The image is loaded but not analysed yet."
                            ));
                            if ui.button(tf!("Jetzt auswerten", "Analyse now")).clicked() {
                                action = Some(AssistantAction::Evaluate);
                            }
                        }
                    }
                }
                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(tf!("Überspringen", "Skip")).clicked() {
                        action = Some(AssistantAction::Skip);
                    }
                    if step + 1 < crate::assistant::STEP_COUNT {
                        if ui.button(tf!("Weiter", "Next")).clicked() {
                            action = Some(AssistantAction::Next);
                        }
                    } else if ui.button(tf!("Fertig", "Finish")).clicked() {
                        action = Some(AssistantAction::Finish);
                    }
                });
            });

        match action {
            Some(AssistantAction::Pick) => self.pick_image(ctx),
            Some(AssistantAction::Demo) => {
                self.load_demo(ctx);
                self.assistant.next();
            }
            Some(AssistantAction::ApplyScale) => self.apply_scale_text(ctx),
            Some(AssistantAction::DrawScale) => {
                self.assistant.finish();
                self.start_calibration();
            }
            Some(AssistantAction::Template(kind)) => {
                self.apply_assistant_template(kind, ctx);
                self.assistant.next();
            }
            Some(AssistantAction::Evaluate) => self.run_analysis(ctx),
            Some(AssistantAction::DemoEvaluate) => self.load_demo(ctx),
            Some(AssistantAction::Skip) => self.assistant.skip(),
            Some(AssistantAction::Next) => self.assistant.next(),
            Some(AssistantAction::Finish) => self.assistant.finish(),
            None => {}
        }
    }

    fn pick_image(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                crate::text::t("Bilder"),
                &["png", "jpg", "jpeg", "webp", "tif", "tiff"],
            )
            .pick_file()
        {
            self.load_path(ctx, &path);
        }
    }

    fn load_path(&mut self, ctx: &egui::Context, path: &Path) {
        self.channel_mode = ChannelMode::Original;
        self.table = ObjectTableState::default();
        let loaded = match import::load(path, 0) {
            Ok(loaded) => loaded,
            Err(_) => {
                self.status = advice::text(Problem::UnreadableImage, self.lang).to_string();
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
            pre_flat_intensity: None,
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
            channel_tex: None,
            focus_request: None,
            profile_points: Vec::new(),
            profile_pick: false,
            profile_dirty: false,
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
        self.enhance_dirty = true;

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
        let has_scale = self
            .image
            .as_ref()
            .is_some_and(|image| image.scale_file.is_some());
        self.scale_prompt = !has_scale;
        self.scale_pixels_ack = false;
        self.run_analysis(ctx);
    }

    fn reload_page(&mut self, ctx: &egui::Context) {
        let Some(path) = self.source_path.clone() else {
            return;
        };
        let loaded = match import::load(&path, self.page) {
            Ok(loaded) => loaded,
            Err(_) => {
                self.status = advice::text(Problem::UnreadableImage, self.lang).to_string();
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
            state.channel_tex = None;
            state.focus_request = None;
        }
        self.protein = None;
        self.coloc = None;
        self.enhance_dirty = true;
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
        self.channel_mode = ChannelMode::Original;
        self.table = ObjectTableState::default();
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
            pre_flat_intensity: None,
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
            channel_tex: None,
            focus_request: None,
            profile_points: Vec::new(),
            profile_pick: false,
            profile_dirty: false,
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
        self.enhance_dirty = true;
        self.scale_prompt = false;
        self.scale_pixels_ack = false;
        self.run_analysis(ctx);
    }

    fn load_demo(&mut self, ctx: &egui::Context) {
        self.channel_mode = ChannelMode::Original;
        self.table = ObjectTableState::default();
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
            pre_flat_intensity: None,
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
            channel_tex: None,
            focus_request: None,
            profile_points: Vec::new(),
            profile_pick: false,
            profile_dirty: false,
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
        self.scale_prompt = false;
        self.scale_pixels_ack = false;
        self.enhance_dirty = true;
        self.run_analysis(ctx);
    }

    fn clear(&mut self) {
        self.channel_mode = ChannelMode::Original;
        self.table = ObjectTableState::default();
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
        self.scale_prompt = false;
        self.scale_pixels_ack = false;
        self.enhance_tex = None;
        self.enhance_diff_tex = None;
        self.review_priority.clear();
        self.review_times.clear();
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
            if value.is_some() {
                self.scale_pixels_ack = false;
            }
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
            self.status =
                crate::text::t("Maßstab: zwei Punkte auf einer bekannten Strecke anklicken.")
                    .to_string();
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
            self.status =
                crate::text::t("Die Strecke ist zu kurz. Bitte weiter auseinander klicken.")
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
            self.status =
                crate::text::t("Keine ROI gesetzt. Bitte zuerst eine Region zeichnen.").to_string();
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
                self.status =
                    crate::text::error(&format!("Maske speichern fehlgeschlagen: {error}"))
            }
        }
    }

    fn export_roi_zip(&mut self) {
        let Some(image) = &self.image else {
            self.status = crate::text::t("Bitte zuerst ein Bild laden.").to_string();
            return;
        };
        if image.rois.is_empty() {
            self.status =
                crate::text::t("Keine ROI gesetzt. Bitte zuerst eine Region zeichnen.").to_string();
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
                self.status =
                    crate::text::error(&format!("ROI-ZIP speichern fehlgeschlagen: {error}"))
            }
        }
    }

    fn open_flat_preview(&mut self, ctx: &egui::Context) {
        let Some(image) = &self.image else {
            self.status = crate::text::t("Bitte zuerst ein Bild laden.").to_string();
            return;
        };
        let source = image
            .pre_flat
            .clone()
            .unwrap_or_else(|| image.image.clone());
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
        if let Some(values) = image.intensity.clone() {
            if image.pre_flat_intensity.is_none() {
                image.pre_flat_intensity = Some(values.clone());
            }
            if let Ok(corrected_values) = analizez_core::flat_field_gray(
                &values,
                image.original.0,
                image.original.1,
                self.flat_radius.max(1),
            ) {
                image.intensity = Some(corrected_values);
            }
        }
        let (texture, _) = preview_texture(ctx, &corrected);
        image.image = corrected;
        image.texture = texture;
        image.result = None;
        self.flat_field = true;
        self.enhance_dirty = true;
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
        if let Some(values) = image.pre_flat_intensity.take() {
            image.intensity = Some(values);
        }
        image.texture = texture;
        image.result = None;
        self.flat_field = false;
        self.enhance_dirty = true;
        self.run_analysis(ctx);
        self.status = crate::text::t("Flat-Field aus: Originalbild wiederhergestellt.").to_string();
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
                    RichText::new(crate::text::t(
                        "Links Original, rechts mit Hintergrundausgleich.",
                    ))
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
            if self
                .image
                .as_ref()
                .is_none_or(|image| image.pre_flat.is_none())
            {
                self.flat_field = false;
            }
        }
    }

    fn project_stack(&mut self, ctx: &egui::Context, mode: analizez_core::Projection) {
        let Some(path) = self.source_path.clone() else {
            self.status =
                crate::text::t("Für die Projektion wird eine Bilddatei gebraucht.").to_string();
            return;
        };
        let mut images = Vec::new();
        for page in 0..self.pages {
            match import::load(&path, page) {
                Ok(loaded) => images.push(loaded.image),
                Err(error) => {
                    self.status =
                        crate::text::error(&format!("Ebene {} nicht lesbar: {error}", page + 1));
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

    fn help_window(&mut self, ctx: &egui::Context) {
        if !self.help_open {
            return;
        }
        let mut open = self.help_open;
        egui::Window::new(tf!("Hilfe", "Help"))
            .open(&mut open)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(560.0)
            .default_height(520.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tf!("Suchen", "Search")).strong());
                    ui.add(
                        egui::TextEdit::singleline(&mut self.help_query)
                            .desired_width(360.0)
                            .hint_text(tf!("z. B. Costes, ROI, Statistik, F1", "e.g. Costes, ROI, statistics, F1")),
                    );
                });
                ui.label(
                    RichText::new(tf!(
                        "Kurze Antworten für die Arbeit. Das vollständige Handbuch liegt als PDF neben dem Programm.",
                        "Short answers for the work. The full handbook is a PDF next to the program."
                    ))
                    .small()
                    .weak(),
                );
                ui.separator();
                ScrollArea::vertical().show(ui, |ui| {
                    let topics = help::filter(&self.help_query);
                    if topics.is_empty() {
                        ui.label(tf!("Kein Thema gefunden.", "No topic found."));
                    }
                    for topic in topics {
                        let title = if self.lang == analizez_core::Lang::En {
                            topic.title_en
                        } else {
                            topic.title_de
                        };
                        let body = if self.lang == analizez_core::Lang::En {
                            topic.body_en
                        } else {
                            topic.body_de
                        };
                        egui::CollapsingHeader::new(title)
                            .default_open(!self.help_query.trim().is_empty())
                            .show(ui, |ui| {
                                ui.label(body);
                            });
                    }
                });
            });
        self.help_open = open;
    }

    fn confirm_reset_window(&mut self, ctx: &egui::Context) {
        if !self.confirm_reset {
            return;
        }
        egui::Window::new(tf!("Bild zurücksetzen?", "Reset image?"))
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.label(tf!(
                    "Bild, ROIs und Einstellungen werden aus der Ansicht entfernt. Die Bilddatei bleibt unverändert.",
                    "Image, ROIs and settings are removed from the view. The image file stays unchanged."
                ));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(tf!("Zurücksetzen", "Reset")).clicked() {
                        self.confirm_reset = false;
                        self.clear();
                    }
                    if ui.button(tf!("Abbrechen", "Cancel")).clicked() {
                        self.confirm_reset = false;
                    }
                });
            });
    }

    fn save_project(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("analizez_projekt.json")
            .add_filter(tf!("Projekt", "Project"), &["json"])
            .save_file()
        else {
            return;
        };
        let project = self.current_project();
        match project.save(&path) {
            Ok(()) => {
                self.project_path = Some(path.clone());
                self.status = tf!(
                    "Projekt gespeichert: {}",
                    "Project saved: {}",
                    path.display()
                );
            }
            Err(error) => self.status = crate::text::error(&error),
        }
    }

    fn load_project(&mut self, ctx: &egui::Context) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(tf!("Projekt", "Project"), &["json"])
            .pick_file()
        else {
            return;
        };
        match Project::load(&path) {
            Ok(project) => {
                self.project_path = Some(path);
                self.apply_project(project, ctx);
            }
            Err(error) => self.status = crate::text::error(&error),
        }
    }

    fn current_project(&self) -> Project {
        let mut project = Project::default();
        project.app_version = alpha().to_string();
        project.params = self.params.clone();
        project.group = self.group.clone();
        project.blind = self.blind;
        project.protein_channel = self.protein_channel;
        project.protein_threshold = self.protein_threshold;
        project.coloc_a = self.coloc_a;
        project.coloc_b = self.coloc_b;
        project.coloc_threshold_a = self.coloc_threshold_a;
        project.coloc_threshold_b = self.coloc_threshold_b;
        project.coloc_options = self.coloc_options.clone();
        project.channel_mode = channel_mode_key(self.channel_mode).to_string();
        for index in 0..3 {
            project.channel_enabled[index] = self.channel_settings[index].enabled;
            project.channel_luts[index] = lut_key(self.channel_settings[index].lut).to_string();
            project.channel_low[index] = self.channel_settings[index].low;
            project.channel_high[index] = self.channel_settings[index].high;
        }
        project.math_a = format!("{:?}", self.math_a);
        project.math_b = format!("{:?}", self.math_b);
        project.math_op = format!("{:?}", self.math_op);
        project.roi_exclude = self.roi_exclude;
        project.slice_um = self.slice_input.clone();
        project.flat_field = self.flat_field;
        project.flat_radius = self.flat_radius;
        project.stats_a = self.group_a_text.clone();
        project.stats_b = self.group_b_text.clone();
        project.stats_c = self.group_c_text.clone();
        project.paired_mode = self.paired_mode;
        project.zoom = self.zoom;
        project.tab = match self.tab {
            Tab::Analyse => "Analyse".to_string(),
            Tab::Ki => "Ki".to_string(),
            Tab::Qc => "Qc".to_string(),
        };
        if let Some(image) = &self.image {
            project.scale_um_per_px = image.scale_file;
            project.scale_source = image.scale_source.clone();
            project.rois = image.rois.clone();
            if let Some(path) = &self.source_path {
                project.image = project::ImageRef::from_path(path).ok();
            }
        }
        project
    }

    fn apply_project(&mut self, project: Project, ctx: &egui::Context) {
        let image_missing = project
            .image
            .as_ref()
            .map(|image| !std::path::Path::new(&image.path).exists())
            .unwrap_or(false);
        let checksum_changed = project
            .image
            .as_ref()
            .map(|image| !image.still_matches())
            .unwrap_or(false);
        if let Some(image_ref) = &project.image {
            if !image_missing {
                let path = PathBuf::from(&image_ref.path);
                if self.source_path.as_ref() != Some(&path) {
                    self.load_path(ctx, &path);
                }
            }
        }
        self.params = project.params.clone();
        self.group = project.group.clone();
        self.blind = project.blind;
        self.protein_channel = project.protein_channel;
        self.protein_threshold = project.protein_threshold;
        self.coloc_a = project.coloc_a;
        self.coloc_b = project.coloc_b;
        self.coloc_threshold_a = project.coloc_threshold_a;
        self.coloc_threshold_b = project.coloc_threshold_b;
        self.coloc_options = project.coloc_options.clone();
        self.channel_mode = channel_mode_from_key(&project.channel_mode);
        for index in 0..3 {
            self.channel_settings[index].enabled = project.channel_enabled[index];
            self.channel_settings[index].lut = lut_from_key(&project.channel_luts[index]);
            self.channel_settings[index].low = project.channel_low[index];
            self.channel_settings[index].high = project.channel_high[index];
        }
        self.math_a = math_channel_from_key(&project.math_a);
        self.math_b = math_channel_from_key(&project.math_b);
        self.math_op = if project.math_op == "Ratio" {
            MathOp::Ratio
        } else {
            MathOp::Subtract
        };
        self.roi_exclude = project.roi_exclude;
        self.slice_input = project.slice_um.clone();
        self.flat_field = project.flat_field;
        self.flat_radius = project.flat_radius.max(1);
        self.group_a_text = project.stats_a.clone();
        self.group_b_text = project.stats_b.clone();
        self.group_c_text = project.stats_c.clone();
        self.paired_mode = project.paired_mode;
        self.zoom = project.zoom.clamp(100.0, 400.0);
        self.tab = match project.tab.as_str() {
            "Ki" => Tab::Ki,
            "Qc" => Tab::Qc,
            _ => Tab::Analyse,
        };
        if let Some(image) = &mut self.image {
            image.rois = project.rois.clone();
            image.roi_areas = image
                .rois
                .iter()
                .map(|roi| roi.area_px(image.original.0, image.original.1))
                .collect();
            image.selected_roi = None;
            image.roi_dirty = false;
        }
        self.apply_scale(
            project.scale_um_per_px,
            if project.scale_source.is_empty() {
                "aus Projekt"
            } else {
                "aus Projekt"
            },
            ctx,
            false,
        );
        self.set_size_fields();
        self.run_analysis(ctx);
        self.status = if image_missing {
            tf!(
                "Projekt geladen. Die Bilddatei fehlt; Einstellungen und ROIs sind trotzdem da.",
                "Project loaded. The image file is missing; settings and ROIs are still here."
            )
            .to_string()
        } else if checksum_changed {
            tf!(
                "Projekt geladen. Achtung: Die Bilddatei hat eine andere Prüfsumme als beim Speichern.",
                "Project loaded. Warning: the image file checksum differs from the saved project."
            )
            .to_string()
        } else {
            tf!(
                "Projekt geladen: {}",
                "Project loaded: {}",
                project.saved_at
            )
            .to_string()
        };
    }

    fn compute_thresholds(&mut self) {
        let Some(image) = &self.image else {
            self.status = tf!("Erst ein Bild laden.", "Load an image first.").to_string();
            return;
        };
        let (w, h) = image.image.dimensions();
        let values = channel_values(
            &image.image,
            self.params.channel,
            image.intensity.as_deref(),
        );
        let dark = match &self.params.polarity {
            Polarity::Dark => true,
            Polarity::Bright => false,
            Polarity::Auto => image
                .result
                .as_ref()
                .map(|result| result.polarity == Polarity::Dark)
                .unwrap_or(true),
        };
        self.threshold_compare =
            analizez_core::threshold::compare(&values, w as usize, h as usize, dark);
        self.threshold_uniformity = Some(analizez_core::background_uniformity(
            &values,
            w as usize,
            h as usize,
            self.params.threshold_method,
            dark,
        ));
        self.threshold_window = true;
    }

    fn threshold_window(&mut self, ctx: &egui::Context) {
        if !self.threshold_window {
            return;
        }
        let mut open = self.threshold_window;
        egui::Window::new(tf!("Schwellenverfahren vergleichen", "Compare threshold methods"))
            .open(&mut open)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(640.0)
            .min_height(300.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(tf!(
                        "Alle Verfahren laufen auf demselben Bild und derselben Polarität. Otsu ist die Referenz für IoU und Dice. Kein Verfahren ist automatisch richtig.",
                        "All methods use the same image and polarity. Otsu is the reference for IoU and Dice. No method is automatically correct."
                    ))
                    .small()
                    .weak(),
                );
                if self.threshold_compare.is_empty() {
                    ui.label(tf!(
                        "Noch kein Vergleich berechnet.",
                        "No comparison computed yet."
                    ));
                    if ui.button(tf!("Jetzt vergleichen", "Compare now")).clicked() {
                        self.compute_thresholds();
                    }
                } else {
                    egui::Grid::new("threshold-grid")
                        .striped(true)
                        .num_columns(6)
                        .min_col_width(64.0)
                        .show(ui, |ui| {
                            ui.strong(tf!("Verfahren", "Method"));
                            ui.strong(tf!("Schwelle", "Threshold"));
                            ui.strong(tf!("Objekte", "Objects"));
                            ui.strong(tf!("Fläche %", "Area %"));
                            ui.strong("IoU");
                            ui.strong("Dice");
                            ui.end_row();
                            for row in &self.threshold_compare {
                                ui.label(row.method.label());
                                ui.label(format!("{:.1}", row.threshold));
                                ui.label(row.objects.to_string());
                                ui.label(format!("{:.2}", row.area_percent));
                                ui.label(format!("{:.3}", row.iou_otsu));
                                ui.label(format!("{:.3}", row.dice_otsu));
                                ui.end_row();
                            }
                        });
                    if ui.button(tf!("Neu berechnen", "Recalculate")).clicked() {
                        self.compute_thresholds();
                    }
                }
                if let Some(uniformity) = &self.threshold_uniformity {
                    ui.separator();
                    ui.label(
                        RichText::new(format!(
                            "{}
CV {:.1} % · max/min {:.2}",
                            if uniformity.warning.is_some() {
                                tf!("Hintergrund ungleichmäßig", "Background is uneven")
                            } else {
                                tf!("Hintergrund gleichmäßig", "Background is even")
                            },
                            uniformity.cv_percent,
                            uniformity.ratio
                        ))
                        .small()
                        .color(if uniformity.warning.is_some() {
                            Color32::from_rgb(196, 120, 30)
                        } else {
                            Color32::from_rgb(16, 150, 120)
                        }),
                    );
                    if let Some(warning) = &uniformity.warning {
                        ui.colored_label(Color32::from_rgb(196, 120, 30), warning);
                    }
                }
            });
        self.threshold_window = open;
    }

    fn compute_coloc(&mut self) {
        let Some(image) = &self.image else {
            self.status = tf!("Erst ein Bild laden.", "Load an image first.").to_string();
            return;
        };
        if self.coloc_a == self.coloc_b {
            self.status = crate::text::t("Bitte zwei verschiedene Kanäle wählen.").to_string();
            return;
        }
        let Some(result) = &image.result else {
            self.status = crate::text::t("Erst analysieren, dann Protein messen.").to_string();
            return;
        };
        let a = channel_values(&image.image, self.coloc_a, image.intensity.as_deref());
        let b = channel_values(&image.image, self.coloc_b, image.intensity.as_deref());
        let coloc = analizez_core::coloc::colocalization(&a, &b, &self.coloc_options);
        self.coloc_objects =
            analizez_core::coloc::per_object(&a, &b, &result.mask, result.width, result.height, 30);
        self.coloc_pixels = analizez_core::coloc::scatter(&a, &b, 3000);
        self.coloc_hist = analizez_core::coloc::histogram_2d(&a, &b, 64);
        self.coloc = Some(ColocStats {
            pearson: coloc.pearson,
            manders_m1: coloc.manders_m1,
            manders_m2: coloc.manders_m2,
            overlap: coloc.overlap,
            pixels: coloc.pixels,
        });
        self.coloc_threshold_a = coloc.threshold_a;
        self.coloc_threshold_b = coloc.threshold_b;
        self.coloc_result = Some(coloc);
        self.status = tf!(
            "Kolokalisation berechnet: {} Pixel, {} Zufallstests.",
            "Colocalization computed: {} pixels, {} randomizations.",
            self.coloc_result
                .as_ref()
                .map(|value| value.pixels)
                .unwrap_or(0),
            self.coloc_options.permutations
        );
    }

    fn coloc_window(&mut self, ctx: &egui::Context) {
        if !self.coloc_window {
            return;
        }
        let mut open = self.coloc_window;
        egui::Window::new(tf!("Kolokalisation im Detail", "Colocalization in detail"))
            .open(&mut open)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(700.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut self.coloc_options.auto_thresholds,
                        tf!("Costes-Schwellen automatisch", "Automatic Costes thresholds"),
                    );
                    ui.label(tf!("Zufallstests", "Randomizations"));
                    ui.add(egui::DragValue::new(&mut self.coloc_options.permutations).range(10..=1000));
                    ui.label(tf!("Startwert", "Seed"));
                    ui.add(egui::DragValue::new(&mut self.coloc_options.seed).range(0..=u64::MAX));
                });
                if !self.coloc_options.auto_thresholds {
                    ui.horizontal(|ui| {
                        ui.label("A");
                        ui.add(egui::Slider::new(&mut self.coloc_options.threshold_a, 0.0..=255.0).max_decimals(0));
                        ui.label("B");
                        ui.add(egui::Slider::new(&mut self.coloc_options.threshold_b, 0.0..=255.0).max_decimals(0));
                    });
                }
                ui.horizontal(|ui| {
                    if ui.button(tf!("Berechnen", "Compute")).clicked() {
                        self.compute_coloc();
                    }
                    if ui.button(tf!("Als CSV", "As CSV")).clicked() {
                        self.export_coloc_csv();
                    }
                });
                if let Some(result) = self.coloc_result.clone() {
                    ui.separator();
                    egui::Grid::new("coloc-numbers").num_columns(4).show(ui, |ui| {
                        ui.label("Pearson");
                        ui.label(format!("{:.3}", result.pearson));
                        ui.label(tf!("Pearson über Schwelle", "Pearson above threshold"));
                        ui.label(format!("{:.3}", result.pearson_thresholded));
                        ui.end_row();
                        ui.label("Manders M1");
                        ui.label(format!("{:.3}", result.manders_m1));
                        ui.label("Manders M2");
                        ui.label(format!("{:.3}", result.manders_m2));
                        ui.end_row();
                        ui.label("Overlap");
                        ui.label(format!("{:.3}", result.overlap));
                        ui.label("Costes p");
                        ui.label(format!("{:.4} ({} Tests)", result.costes_p, result.permutations));
                        ui.end_row();
                        ui.label(tf!("Schwelle A", "Threshold A"));
                        ui.label(format!("{:.1}", result.threshold_a));
                        ui.label(tf!("Schwelle B", "Threshold B"));
                        ui.label(format!("{:.1}", result.threshold_b));
                        ui.end_row();
                    });
                    if result.costes_p > 0.05 {
                        ui.colored_label(
                            Color32::from_rgb(196, 120, 30),
                            tf!(
                                "p > 0,05: Die Kolokalisation lässt sich mit Zufallsdaten vereinbaren. Nicht als Nachweis lesen.",
                                "p > 0.05: the colocalization is compatible with random data. Do not read it as proof."
                            ),
                        );
                    }
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(tf!("Streudiagramm", "Scatter plot")).strong());
                            let (response, painter) =
                                ui.allocate_painter(egui::vec2(300.0, 260.0), Sense::hover());
                            let rect = response.rect;
                            painter.rect_filled(rect, 3.0, Color32::from_rgb(245, 243, 236));
                            let plot = rect.shrink(12.0);
                            painter.line_segment([plot.left_bottom(), plot.right_bottom()], Stroke::new(1.0_f32, Color32::from_gray(90)));
                            painter.line_segment([plot.left_bottom(), plot.left_top()], Stroke::new(1.0_f32, Color32::from_gray(90)));
                            for (a, b) in &self.coloc_pixels {
                                let x = plot.left() + plot.width() * (*a / 255.0).clamp(0.0, 1.0);
                                let y = plot.bottom() - plot.height() * (*b / 255.0).clamp(0.0, 1.0);
                                painter.circle_filled(egui::pos2(x, y), 1.0, Color32::from_rgba_unmultiplied(30, 90, 90, 120));
                            }
                            let tx = plot.left() + plot.width() * (result.threshold_a / 255.0).clamp(0.0, 1.0);
                            let ty = plot.bottom() - plot.height() * (result.threshold_b / 255.0).clamp(0.0, 1.0);
                            painter.line_segment([egui::pos2(tx, plot.top()), egui::pos2(tx, plot.bottom())], Stroke::new(1.4_f32, Color32::from_rgb(210, 90, 50)));
                            painter.line_segment([egui::pos2(plot.left(), ty), egui::pos2(plot.right(), ty)], Stroke::new(1.4_f32, Color32::from_rgb(210, 90, 50)));
                        });
                        ui.vertical(|ui| {
                            ui.label(RichText::new(tf!("2D-Histogramm", "2D histogram")).strong());
                            let (response, painter) =
                                ui.allocate_painter(egui::vec2(260.0, 260.0), Sense::hover());
                            let rect = response.rect;
                            painter.rect_filled(rect, 3.0, Color32::from_rgb(18, 22, 20));
                            if !self.coloc_hist.is_empty() {
                                let bins = 64usize;
                                let max = self.coloc_hist.iter().copied().max().unwrap_or(1).max(1) as f32;
                                let cell = rect.width() / bins as f32;
                                for y in 0..bins {
                                    for x in 0..bins {
                                        let value = self.coloc_hist[y * bins + x] as f32 / max;
                                        if value <= 0.0 {
                                            continue;
                                        }
                                        let color = Color32::from_rgb(
                                            (20.0 + 120.0 * value) as u8,
                                            (40.0 + 170.0 * value) as u8,
                                            (30.0 + 90.0 * value) as u8,
                                        );
                                        painter.rect_filled(
                                            Rect::from_min_size(
                                                egui::pos2(rect.left() + x as f32 * cell, rect.bottom() - (y + 1) as f32 * cell),
                                                egui::vec2(cell + 0.5, cell + 0.5),
                                            ),
                                            0.0,
                                            color,
                                        );
                                    }
                                }
                            }
                        });
                    });
                    ui.separator();
                    ui.label(
                        RichText::new(tf!(
                            "Pearson pro Objekt (Maske, mindestens 30 Pixel). Bei wenigen Pixeln ist r unsicher.",
                            "Pearson per object (mask, at least 30 pixels). With few pixels r is uncertain."
                        ))
                        .small()
                        .weak(),
                    );
                    ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                        egui::Grid::new("coloc-objects").striped(true).show(ui, |ui| {
                            ui.strong("Objekt");
                            ui.strong("x");
                            ui.strong("y");
                            ui.strong("Pixel");
                            ui.strong("r");
                            ui.end_row();
                            for row in &self.coloc_objects {
                                ui.label(row.object.to_string());
                                ui.label(format!("{:.1}", row.cx));
                                ui.label(format!("{:.1}", row.cy));
                                ui.label(row.pixels.to_string());
                                ui.label(format!("{:.3}", row.pearson));
                                ui.end_row();
                            }
                        });
                    });
                }
            });
        self.coloc_window = open;
    }

    fn export_coloc_csv(&mut self) {
        let Some(result) = &self.coloc_result else {
            self.status = tf!(
                "Erst die Kolokalisation berechnen.",
                "Compute the colocalization first."
            )
            .to_string();
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("analizez_kolokalisation.csv")
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        let mut text = String::from("\u{FEFF}Kennzahl;Wert\r\n");
        for (key, value) in [
            ("Pearson", result.pearson),
            ("Pearson_ueber_Schwelle", result.pearson_thresholded),
            ("Manders_M1", result.manders_m1),
            ("Manders_M2", result.manders_m2),
            ("Overlap", result.overlap),
            ("Costes_p", result.costes_p),
            ("Schwelle_A", result.threshold_a),
            ("Schwelle_B", result.threshold_b),
        ] {
            text.push_str(&format!("{key};{value:.6}\r\n"));
        }
        text.push_str(&format!(
            "Permutationen;{}\r\nSeed;{}\r\n",
            result.permutations, result.seed
        ));
        text.push_str("\r\nObjekt;x;y;Pixel;Pearson\r\n");
        for row in &self.coloc_objects {
            text.push_str(&format!(
                "{};{:.2};{:.2};{};{:.6}\r\n",
                row.object, row.cx, row.cy, row.pixels, row.pearson
            ));
        }
        match std::fs::write(&path, text) {
            Ok(()) => self.status = tf!("Gespeichert: {}", "Saved: {}", path.display()),
            Err(error) => {
                self.status = crate::text::error(&format!("Speichern fehlgeschlagen: {error}"))
            }
        }
    }

    fn profile_window(&mut self, ctx: &egui::Context) {
        if !self.profile_window {
            return;
        }
        let mut open = self.profile_window;
        egui::Window::new(tf!("Linienprofil", "Line profile"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .open(&mut open)
            .default_width(520.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(tf!("Breite", "Width"));
                    ui.add(
                        egui::Slider::new(&mut self.profile_width, 1.0..=21.0)
                            .suffix(" px")
                            .max_decimals(0),
                    );
                    ui.label(tf!(
                        "Zwei Punkte im Bild setzen.",
                        "Place two points on the image."
                    ));
                });
                let dirty = self
                    .image
                    .as_ref()
                    .map(|image| image.profile_dirty && image.profile_points.len() == 2)
                    .unwrap_or(false);
                if dirty {
                    let image = self.image.as_mut().unwrap();
                    let a = image.profile_points[0];
                    let b = image.profile_points[1];
                    let (w, h) = image.image.dimensions();
                    let values = channel_values(
                        &image.image,
                        self.params.channel,
                        image.intensity.as_deref(),
                    );
                    let um = image
                        .scale_file
                        .map(|scale| scale * image.file_per_analysis);
                    self.profile_points = analizez_core::line_profile(
                        &values,
                        w,
                        h,
                        a.x,
                        a.y,
                        b.x,
                        b.y,
                        self.profile_width,
                        um,
                    );
                    image.profile_dirty = false;
                }
                if self.profile_points.is_empty() {
                    ui.label(tf!("Noch keine Linie gesetzt.", "No line set yet."));
                } else {
                    let unit = if self
                        .image
                        .as_ref()
                        .is_some_and(|image| image.scale_file.is_some())
                    {
                        "µm"
                    } else {
                        "px"
                    };
                    let max_distance = self
                        .profile_points
                        .last()
                        .map(|point| point.distance_um)
                        .unwrap_or(1.0);
                    let max_value = self
                        .profile_points
                        .iter()
                        .map(|point| point.value)
                        .fold(0.0f32, f32::max)
                        .max(1.0);
                    let min_value = self
                        .profile_points
                        .iter()
                        .map(|point| point.value)
                        .fold(max_value, f32::min);
                    let (response, painter) =
                        ui.allocate_painter(egui::vec2(480.0, 240.0), Sense::hover());
                    let rect = response.rect.shrink(14.0);
                    painter.rect_filled(response.rect, 3.0, Color32::from_rgb(245, 243, 236));
                    painter.line_segment(
                        [rect.left_bottom(), rect.right_bottom()],
                        Stroke::new(1.0_f32, Color32::from_gray(80)),
                    );
                    painter.line_segment(
                        [rect.left_bottom(), rect.left_top()],
                        Stroke::new(1.0_f32, Color32::from_gray(80)),
                    );
                    let mut points = Vec::new();
                    for point in &self.profile_points {
                        let x = rect.left()
                            + rect.width()
                                * (point.distance_um / max_distance.max(1e-6)).clamp(0.0, 1.0);
                        let y = rect.bottom()
                            - rect.height()
                                * ((point.value - min_value) / (max_value - min_value).max(1e-6))
                                    .clamp(0.0, 1.0);
                        points.push(egui::pos2(x, y));
                    }
                    painter.add(egui::Shape::line(
                        points,
                        Stroke::new(1.8_f32, Color32::from_rgb(16, 120, 105)),
                    ));
                    ui.label(
                        RichText::new(format!(
                            "{} {:.2} {unit} · min {:.0} · max {:.0} · {} Punkte",
                            tf!("Länge", "Length"),
                            max_distance,
                            min_value,
                            max_value,
                            self.profile_points.len()
                        ))
                        .small(),
                    );
                    if ui.button(tf!("Profil als CSV", "Profile as CSV")).clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_file_name("analizez_profil.csv")
                            .add_filter("CSV", &["csv"])
                            .save_file()
                        {
                            let mut text = String::from("\u{FEFF}Distanz;Intensitaet\r\n");
                            for point in &self.profile_points {
                                text.push_str(&format!(
                                    "{:.6};{:.4}\r\n",
                                    point.distance_um, point.value
                                ));
                            }
                            match std::fs::write(&path, text) {
                                Ok(()) => {
                                    self.status =
                                        tf!("Gespeichert: {}", "Saved: {}", path.display())
                                }
                                Err(error) => {
                                    self.status = crate::text::error(&format!(
                                        "Speichern fehlgeschlagen: {error}"
                                    ))
                                }
                            }
                        }
                    }
                }
            });
        self.profile_window = open;
    }

    fn series_window(&mut self, ctx: &egui::Context) {
        if !self.series_window {
            return;
        }
        let mut open = self.series_window;
        egui::Window::new(tf!("Zeitreihe und Tracking", "Time series and tracking"))
            .id(egui::Id::new("analizez-series-view"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .open(&mut open)
            .default_size(egui::vec2(720.0, 360.0))
            .min_width(700.0)
            .min_height(320.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button(tf!("Ordner wählen …", "Choose folder …"))
                        .clicked()
                    {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            self.series_folder = folder.to_string_lossy().to_string();
                        }
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut self.series_folder)
                            .desired_width(300.0)
                            .hint_text(tf!("Ordner mit Frames", "Folder with frames")),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label(tf!("Zeit zwischen Frames", "Time between frames"));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.series_interval).desired_width(50.0),
                    );
                    ui.label("s");
                    ui.label(tf!("Max. Sprung", "Max. shift"));
                    ui.add(egui::TextEdit::singleline(&mut self.series_shift).desired_width(50.0));
                    ui.label("px");
                    if ui.button(tf!("Starten", "Start")).clicked() {
                        let folder = PathBuf::from(self.series_folder.trim());
                        let interval = parse_number(&self.series_interval).max(0.001);
                        let shift = parse_number(&self.series_shift).max(0.0);
                        let scale = self.image.as_ref().and_then(|image| image.scale_file);
                        match series::analyze_folder(&folder, &self.params, scale, interval, shift)
                        {
                            Ok(result) => {
                                self.series_message = tf!(
                                    "{} Frames, {} Spuren, längste Spur {} Frames.",
                                    "{} frames, {} tracks, longest track {} frames.",
                                    result.frames,
                                    result.tracks.len(),
                                    result.longest_track()
                                );
                                self.series = Some(result);
                            }
                            Err(error) => self.series_message = crate::text::error(&error),
                        }
                    }
                    if ui.button(tf!("Als CSV", "As CSV")).clicked() {
                        self.export_series_csv();
                    }
                });
                ui.label(RichText::new(&self.series_message).small().weak());
                if let Some(result) = &self.series {
                    ui.label(
                        RichText::new(format!(
                            "{} · {} {}",
                            result.folder.display(),
                            result.failed.len(),
                            tf!("Fehler", "errors")
                        ))
                        .small()
                        .weak(),
                    );
                    ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                        egui::Grid::new("track-grid").striped(true).show(ui, |ui| {
                            ui.strong("Track");
                            ui.strong(tf!("Frames", "Frames"));
                            ui.strong(tf!("Strecke", "Path"));
                            ui.strong(tf!("Verschiebung", "Displacement"));
                            ui.strong(tf!("Tempo", "Speed"));
                            ui.strong(tf!("Fläche %", "Area %"));
                            ui.end_row();
                            for track in &result.tracks {
                                ui.label(track.id.to_string());
                                ui.label(track.points.len().to_string());
                                ui.label(format!(
                                    "{:.2} µm",
                                    track.path_length
                                        * self
                                            .image
                                            .as_ref()
                                            .and_then(|image| image.scale_file)
                                            .unwrap_or(1.0)
                                ));
                                ui.label(format!("{:.2} px", track.displacement));
                                ui.label(format!("{:.3} µm/s", track.speed_um_per_s));
                                ui.label(format!("{:+.1}", track.area_change_percent));
                                ui.end_row();
                            }
                        });
                    });
                }
            });
        self.series_window = open;
    }

    fn export_series_csv(&mut self) {
        let Some(result) = &self.series else {
            self.status = tf!(
                "Erst eine Zeitreihe auswerten.",
                "Analyse a time series first."
            )
            .to_string();
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("analizez_zeitreihe.csv")
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        let mut text =
            String::from("\u{FEFF}Track;Frame;X_px;Y_px;Flaeche_px2;D_eq_px;Mittelwert\r\n");
        for track in &result.tracks {
            for point in &track.points {
                text.push_str(&format!(
                    "{};{};{:.2};{:.2};{:.1};{:.2};{:.2}\r\n",
                    track.id,
                    point.frame,
                    point.x,
                    point.y,
                    point.area,
                    point.d_eq,
                    point.mean_intensity
                ));
            }
        }
        match std::fs::write(&path, text) {
            Ok(()) => self.status = tf!("Gespeichert: {}", "Saved: {}", path.display()),
            Err(error) => {
                self.status = crate::text::error(&format!("Speichern fehlgeschlagen: {error}"))
            }
        }
    }

    fn open_stack(&mut self, ctx: &egui::Context) {
        let Some(path) = self.source_path.clone() else {
            self.status = tf!(
                "Für die Orthogonalansicht eine Bilddatei öffnen.",
                "Open an image file for the orthogonal view."
            )
            .to_string();
            return;
        };
        if self.pages <= 1 {
            self.status = tf!(
                "Dieses Bild hat nur eine Ebene.",
                "This image has only one plane."
            )
            .to_string();
            return;
        }
        let mut images = Vec::new();
        for page in 0..self.pages {
            match import::load(&path, page) {
                Ok(loaded) => images.push(loaded.image),
                Err(error) => {
                    self.status = crate::text::error(&error);
                    return;
                }
            }
        }
        self.stack_cursor = [
            images.first().map(|image| image.width() / 2).unwrap_or(0),
            images.first().map(|image| image.height() / 2).unwrap_or(0),
        ];
        // Start at the first detected object, not at an empty centre.
        if let Some(image) = &self.image {
            if let Some(blob) = image
                .result
                .as_ref()
                .and_then(|result| result.blobs.first())
            {
                let scale = image.preview_scale.max(1e-6);
                let width = images.first().map(|image| image.width()).unwrap_or(1);
                let height = images.first().map(|image| image.height()).unwrap_or(1);
                self.stack_cursor = [
                    ((blob.cx / scale).round() as u32).min(width.saturating_sub(1)),
                    ((blob.cy / scale).round() as u32).min(height.saturating_sub(1)),
                ];
            }
        }
        self.stack_images = images;
        self.refresh_orthogonal(ctx);
        self.stack_open = true;
    }

    fn refresh_orthogonal(&mut self, ctx: &egui::Context) {
        if self.stack_images.is_empty() {
            return;
        }
        match analizez_core::orthogonal(
            &self.stack_images,
            self.stack_cursor[0],
            self.stack_cursor[1],
        ) {
            Ok(views) => {
                self.stack_xz = Some(ctx.load_texture(
                    "stack-xz",
                    egui::ColorImage::from_rgba_unmultiplied(
                        [views.xz.width() as usize, views.xz.height() as usize],
                        views.xz.as_raw(),
                    ),
                    egui::TextureOptions::NEAREST,
                ));
                self.stack_yz = Some(ctx.load_texture(
                    "stack-yz",
                    egui::ColorImage::from_rgba_unmultiplied(
                        [views.yz.width() as usize, views.yz.height() as usize],
                        views.yz.as_raw(),
                    ),
                    egui::TextureOptions::NEAREST,
                ));
            }
            Err(error) => self.status = crate::text::error(&error),
        }
    }

    fn stack_window(&mut self, ctx: &egui::Context) {
        if !self.stack_open {
            return;
        }
        let mut open = self.stack_open;
        let mut changed = false;
        egui::Window::new(tf!("Orthogonalansicht", "Orthogonal view"))
            .id(egui::Id::new("analizez-ortho-view"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .open(&mut open)
            .default_size(egui::vec2(760.0, 340.0))
            .min_height(340.0)
            .show(ctx, |ui| {
                ui.label(tf!(
                    "XZ und YZ an der gewählten Position. Die Ansicht ist eine einzelne Linie durch den Stapel, keine Projektion.",
                    "XZ and YZ at the chosen position. The view is one line through the stack, not a projection."
                ));
                let max_x = self.stack_images.first().map(|image| image.width().saturating_sub(1)).unwrap_or(0);
                let max_y = self.stack_images.first().map(|image| image.height().saturating_sub(1)).unwrap_or(0);
                ui.horizontal(|ui| {
                    ui.label("X");
                    changed |= ui.add(egui::Slider::new(&mut self.stack_cursor[0], 0..=max_x)).changed();
                    ui.label("Y");
                    changed |= ui.add(egui::Slider::new(&mut self.stack_cursor[1], 0..=max_y)).changed();
                });
                ui.horizontal(|ui| {
                    if let Some(texture) = &self.stack_xz {
                        ui.vertical(|ui| {
                            ui.set_min_size(egui::vec2(330.0, 246.0));
                            ui.label(RichText::new("XZ").strong().small());
                            ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(330.0, 220.0)));
                        });
                    }
                    if let Some(texture) = &self.stack_yz {
                        ui.vertical(|ui| {
                            ui.set_min_size(egui::vec2(330.0, 246.0));
                            ui.label(RichText::new("YZ").strong().small());
                            ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(330.0, 220.0)));
                        });
                    }
                });
            });
        if changed {
            self.refresh_orthogonal(ctx);
        }
        self.stack_open = open;
    }

    fn save_roi_set(&mut self) {
        let Some(image) = &self.image else {
            return;
        };
        if image.rois.is_empty() {
            self.roi_set_message = tf!("Keine Region gesetzt.", "No region set.").to_string();
            return;
        }
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("analizez_rois.json")
            .add_filter("ROI", &["json"])
            .save_file()
        else {
            return;
        };
        let set = RoiSet::new(image.original.0, image.original.1, &image.rois);
        match set.save(&path) {
            Ok(()) => {
                self.roi_set = Some(set);
                self.roi_set_message = tf!(
                    "ROI-Satz gespeichert: {}",
                    "ROI set saved: {}",
                    path.display()
                );
            }
            Err(error) => self.roi_set_message = crate::text::error(&error),
        }
    }

    fn load_roi_set(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("ROI", &["json"])
            .pick_file()
        else {
            return;
        };
        match RoiSet::load(&path) {
            Ok(set) => {
                self.roi_set_message = tf!(
                    "ROI-Satz geladen: {} Regionen aus {}×{} px. Mit „Auf Bild übertragen“ einsetzen.",
                    "ROI set loaded: {} regions from {}×{} px. Use “Transfer to image” to apply.",
                    set.rois.len(),
                    set.width,
                    set.height
                );
                self.roi_set = Some(set);
            }
            Err(error) => self.roi_set_message = crate::text::error(&error),
        }
    }

    fn transfer_roi_set(&mut self, ctx: &egui::Context) {
        let Some(set) = &self.roi_set else {
            self.roi_set_message =
                tf!("Erst einen ROI-Satz laden.", "Load an ROI set first.").to_string();
            return;
        };
        let Some(image) = &mut self.image else {
            return;
        };
        let (rois, warning) = set.fit_to(image.original.0, image.original.1);
        image.record_roi_state();
        image.rois = rois;
        image.roi_areas = image
            .rois
            .iter()
            .map(|roi| roi.area_px(image.original.0, image.original.1))
            .collect();
        image.selected_roi = None;
        image.roi_dirty = true;
        self.roi_set_message = warning.unwrap_or_else(|| {
            tf!(
                "ROI-Satz auf das Bild übertragen.",
                "ROI set transferred to the image."
            )
            .to_string()
        });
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
                Err(error) => tf!("Stapel abgebrochen: {error}", "Batch cancelled: {error}"),
            };
        }

        let dropped = ctx.input(|input| input.raw.dropped_files.clone());
        if let Some(path) = dropped.iter().find_map(|file| file.path.clone()) {
            if path.is_dir() {
                self.status = tf!(
                    "Ordner können hier nicht als Bild geöffnet werden. Bitte eine Bilddatei ablegen.",
                    "A folder cannot be opened as an image here. Drop an image file."
                )
                .to_string();
            } else {
                if dropped.len() > 1 {
                    self.status = tf!(
                        "{} Dateien abgelegt. Die erste wird geöffnet.",
                        "{} files dropped. The first one is opened.",
                        dropped.len()
                    )
                    .to_string();
                }
                self.load_path(ctx, &path);
            }
        }
        if ctx.input(|input| !input.raw.hovered_files.is_empty()) {
            egui::Area::new(egui::Id::new("drop-hint"))
                .anchor(Align2::CENTER_TOP, egui::vec2(0.0, 92.0))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.label(
                            RichText::new(tf!("Bild hier ablegen", "Drop image here")).strong(),
                        );
                    });
                });
        }

        let command = ctx.input(|input| input.modifiers.command);
        if ctx.input(|input| input.key_pressed(egui::Key::F1)) {
            self.help_open = true;
        }
        if command && ctx.input(|input| input.key_pressed(egui::Key::O)) {
            self.pick_image(ctx);
        }
        if command && ctx.input(|input| input.key_pressed(egui::Key::S)) {
            if ctx.input(|input| input.modifiers.shift) {
                self.load_project(ctx);
            } else {
                self.save_project();
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            if let Some(image) = &mut self.image {
                image.roi_tool = None;
                image.roi_freehand_clear();
                image.calibrating = false;
            }
            self.profile_pick = false;
            self.help_open = false;
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Delete)) {
            if let Some(image) = &mut self.image {
                if let Some(index) = image.selected_roi {
                    image.record_roi_state();
                    if index < image.rois.len() {
                        image.deleted_rois.push(image.rois.remove(index));
                    }
                    if index < image.roi_areas.len() {
                        image.roi_areas.remove(index);
                    }
                    image.selected_roi = None;
                    image.roi_dirty = true;
                }
            }
        }
        if ctx.input(|input| {
            input.key_pressed(egui::Key::Plus) || input.key_pressed(egui::Key::Equals)
        }) {
            self.zoom = (self.zoom + 25.0).min(400.0);
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Minus)) {
            self.zoom = (self.zoom - 25.0).max(100.0);
        }

        self.help_window(ctx);
        self.threshold_window(ctx);
        self.coloc_window(ctx);
        self.profile_window(ctx);
        self.series_window(ctx);
        self.stack_window(ctx);
        self.flat_preview_window(ctx);
        self.protocol_preview_window(ctx);
        self.confirm_reset_window(ctx);
        self.scale_window(ctx);
        self.review_window(ctx);
        self.top_bar(ctx);
        match self.tab {
            Tab::Analyse => self.left_panel(ctx),
            Tab::Ki => self.ai_panel(ctx),
            Tab::Qc => {}
        }
        if self.enhance_dirty {
            self.refresh_enhance(ctx);
        }
        self.measurement_panel(ctx);
        self.bottom_bars(ctx);
        self.central_panel(ctx);
        self.assistant_window(ctx);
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
            tab: match self.tab {
                Tab::Analyse => "Analyse".to_string(),
                Tab::Ki => "Ki".to_string(),
                Tab::Qc => "Qc".to_string(),
            },
            zoom: self.zoom,
            channel_mode: channel_mode_key(self.channel_mode).to_string(),
            coloc_options: self.coloc_options.clone(),
            enhance: self.enhance,
            enhance_preview: self.enhance_preview,
            enhance_difference: self.enhance_difference,
        };
        if let Ok(text) = serde_json::to_string(&session) {
            storage.set_string(SESSION_KEY, text);
        }
        storage.set_string(ASSISTANT_KEY, self.assistant.to_json());
    }
}

fn export_figure_file(
    image: &ImageState,
    blobs: &[Blob],
    labels: bool,
    path: &Path,
    svg: bool,
) -> String {
    let options = analizez_core::FigureOptions {
        title: image.name.clone(),
        scale_um_per_px: image
            .scale_file
            .map(|scale| scale * image.file_per_analysis),
        object_color: [255, 178, 72],
        label_objects: labels,
    };
    let outcome = if svg {
        analizez_core::figure::svg(path, &image.image, blobs, &options)
    } else {
        analizez_core::figure::pdf(path, &image.image, blobs, &options)
    };
    match outcome {
        Ok(()) => tf!(
            "Abbildung gespeichert: {}",
            "Figure saved: {}",
            path.display()
        ),
        Err(error) => crate::text::error(&error),
    }
}

fn fiji_value_to_own_unit(value: f32, fiji_unit: &str, own_um: bool, scale: f32) -> f32 {
    if !value.is_finite() {
        return value;
    }
    match (fiji_unit, own_um) {
        ("px", true) => value * scale,
        ("µm", false) if scale > 0.0 => value / scale,
        _ => value,
    }
}

fn channel_mode_key(mode: ChannelMode) -> &'static str {
    match mode {
        ChannelMode::Original => "original",
        ChannelMode::Composite => "composite",
        ChannelMode::Single(Channel::Red) => "red",
        ChannelMode::Single(Channel::Green) => "green",
        ChannelMode::Single(Channel::Blue) => "blue",
        ChannelMode::Single(Channel::Luma) => "luma",
        ChannelMode::Math => "math",
    }
}

fn channel_mode_from_key(value: &str) -> ChannelMode {
    match value {
        "composite" => ChannelMode::Composite,
        "red" => ChannelMode::Single(Channel::Red),
        "green" => ChannelMode::Single(Channel::Green),
        "blue" => ChannelMode::Single(Channel::Blue),
        "luma" => ChannelMode::Single(Channel::Luma),
        "math" => ChannelMode::Math,
        _ => ChannelMode::Original,
    }
}

fn lut_key(lut: Lut) -> &'static str {
    match lut {
        Lut::Gray => "Gray",
        Lut::Red => "Red",
        Lut::Green => "Green",
        Lut::Blue => "Blue",
        Lut::Magenta => "Magenta",
        Lut::Cyan => "Cyan",
        Lut::Yellow => "Yellow",
    }
}

fn lut_from_key(value: &str) -> Lut {
    match value {
        "Red" => Lut::Red,
        "Green" => Lut::Green,
        "Blue" => Lut::Blue,
        "Magenta" => Lut::Magenta,
        "Cyan" => Lut::Cyan,
        "Yellow" => Lut::Yellow,
        _ => Lut::Gray,
    }
}

fn math_channel_from_key(value: &str) -> MathChannel {
    match value {
        "Red" => MathChannel::Red,
        "Blue" => MathChannel::Blue,
        _ => MathChannel::Green,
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

fn preview_row(ui: &mut Ui, label: &str, value: &str) {
    ui.label(RichText::new(label).small().weak());
    ui.label(RichText::new(value).small().monospace());
    ui.end_row();
}

fn protocol_warning_text(warning: &ProtocolWarning) -> String {
    match warning {
        ProtocolWarning::OldVersion { found, expected } => tf!(
            "Protokoll aus Version {} statt {}. Werte prüfen.",
            "Protocol from version {} instead of {}. Check the values.",
            found,
            expected
        ),
        ProtocolWarning::MissingFields(fields) => tf!(
            "Fehlende Felder: {}. Es gelten die Standardwerte.",
            "Missing fields: {}. Defaults are used.",
            fields.join(", ")
        ),
        ProtocolWarning::ChecksumMissing => tf!(
            "Das Protokoll hat keine Prüfsumme. Es kann aus einer alten Version stammen.",
            "The protocol has no checksum. It may come from an old version."
        )
        .to_string(),
        ProtocolWarning::ChecksumMismatch => tf!(
            "Die Prüfsumme stimmt nicht. Die Datei wurde nach dem Speichern verändert.",
            "The checksum does not match. The file changed after it was saved."
        )
        .to_string(),
    }
}

fn tab_button(ui: &mut Ui, current: &mut Tab, value: Tab, label: impl Into<String>) {
    let selected = *current == value;
    let text = RichText::new(label.into()).size(13.0);
    if ui
        .add(egui::Button::new(if selected { text.strong() } else { text }).frame(selected))
        .clicked()
    {
        *current = value;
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
    draw_logo_size(ui, dark, 40.0);
}

fn draw_logo_size(ui: &mut Ui, dark: bool, size: f32) {
    let source = if dark {
        egui::include_image!("../assets/logo-on-dark.png")
    } else {
        egui::include_image!("../assets/logo-on-light.png")
    };
    ui.add(egui::Image::new(source).fit_to_exact_size(egui::vec2(size, size)));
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
    experiment_group: &str,
    table_state: &mut ObjectTableState,
) -> Option<usize> {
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
    object_table(ui, blobs, factor, unit, experiment_group, table_state)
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
                RichText::new(crate::text::t(
                    "Keine Werte. Schwelle oder Mindestgröße ändern.",
                ))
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

fn object_table(
    ui: &mut Ui,
    blobs: &[Blob],
    factor: f32,
    unit: &str,
    experiment_group: &str,
    state: &mut ObjectTableState,
) -> Option<usize> {
    state
        .selected
        .retain(|id| blobs.iter().any(|blob| blob.id == *id));
    let mut focus = None;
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
        ui.horizontal_wrapped(|ui| {
            ui.label(crate::text::t("Filter"));
            ui.add(
                egui::TextEdit::singleline(&mut state.query)
                    .desired_width(90.0)
                    .hint_text(crate::text::t("Nr. suchen")),
            );
            ui.label(crate::text::t("Ø von"));
            ui.add(
                egui::TextEdit::singleline(&mut state.min_d)
                    .desired_width(58.0)
                    .hint_text(unit),
            );
            ui.label(crate::text::t("bis"));
            ui.add(
                egui::TextEdit::singleline(&mut state.max_d)
                    .desired_width(58.0)
                    .hint_text(unit),
            );
            ui.label(tf!("Rundheit ab", "Roundness min"));
            ui.add(
                egui::TextEdit::singleline(&mut state.min_round)
                    .desired_width(42.0)
                    .hint_text("0–1"),
            );
            ui.label(tf!("Mittel ab", "Mean min"));
            ui.add(
                egui::TextEdit::singleline(&mut state.min_mean)
                    .desired_width(48.0),
            );
            let groups: Vec<usize> = blobs
                .iter()
                .map(|blob| blob.group)
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect();
            egui::ComboBox::from_id_salt("blob-group-filter")
                .selected_text(
                    state
                        .group
                        .map(|group| format!("Cluster {group}"))
                        .unwrap_or_else(|| crate::text::t("alle Gruppen").to_string()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut state.group,
                        None,
                        crate::text::t("alle Gruppen"),
                    );
                    for group in groups {
                        ui.selectable_value(
                            &mut state.group,
                            Some(group),
                            format!("Cluster {group}"),
                        );
                    }
                });
        });
        let min = parse_number(&state.min_d) * factor;
        let max = parse_number(&state.max_d) * factor;
        let min_round = parse_number(&state.min_round);
        let min_mean = parse_number(&state.min_mean);
        let query = state.query.trim().to_string();
        let mut visible: Vec<&Blob> = blobs
            .iter()
            .filter(|blob| {
                let searchable = format!(
                    "{} {:.2} {:.2} {:.2} {} {}",
                    blob.id,
                    blob.d_eq * factor,
                    blob.area * factor * factor,
                    blob.mean_intensity,
                    experiment_group,
                    blob.group
                );
                (query.is_empty() || searchable.contains(&query))
                    && (state.group.is_none() || state.group == Some(blob.group))
                    && (!min.is_finite() || blob.d_eq >= min)
                    && (!max.is_finite() || blob.d_eq <= max)
                    && (!min_round.is_finite() || blob.roundness >= min_round)
                    && (!min_mean.is_finite() || blob.mean_intensity >= min_mean)
            })
            .collect();
        let neighbours: std::collections::HashMap<usize, f32> = blobs
            .iter()
            .map(|blob| {
                let mut best = f32::INFINITY;
                for other in blobs {
                    if other.id == blob.id {
                        continue;
                    }
                    let dx = other.cx - blob.cx;
                    let dy = other.cy - blob.cy;
                    best = best.min((dx * dx + dy * dy).sqrt());
                }
                (blob.id, best)
            })
            .collect();
        visible.sort_by(|a, b| {
            let order = match state.sort {
                BlobSort::Id => a.id.cmp(&b.id),
                BlobSort::Diameter => a
                    .d_eq
                    .partial_cmp(&b.d_eq)
                    .unwrap_or(Ordering::Equal),
                BlobSort::Area => a.area.partial_cmp(&b.area).unwrap_or(Ordering::Equal),
                BlobSort::Roundness => a
                    .roundness
                    .partial_cmp(&b.roundness)
                    .unwrap_or(Ordering::Equal),
                BlobSort::Mean => a
                    .mean_intensity
                    .partial_cmp(&b.mean_intensity)
                    .unwrap_or(Ordering::Equal),
                BlobSort::Group => a.group.cmp(&b.group).then(a.id.cmp(&b.id)),
            };
            if state.descending {
                order.reverse()
            } else {
                order
            }
        });

        ui.horizontal(|ui| {
            if ui
                .small_button(tf!(
                    "Alle sichtbaren auswählen",
                    "Select all visible"
                ))
                .clicked()
            {
                state.selected = visible.iter().map(|blob| blob.id).collect();
            }
        });
        if !state.selected.is_empty() {
            let selected: Vec<&Blob> = blobs
                .iter()
                .filter(|blob| state.selected.contains(&blob.id))
                .collect();
            let count = selected.len();
            let area: f32 = selected.iter().map(|blob| blob.area).sum::<f32>() * factor * factor;
            let mean = if count > 0 {
                selected.iter().map(|blob| blob.d_eq).sum::<f32>() / count as f32 * factor
            } else {
                0.0
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tf!(
                        "Auswahl: {} · Fläche {} {}² · Mittel Ø {} {}",
                        "Selection: {} · area {} {}² · mean Ø {} {}",
                        count,
                        fmt_de(area, 1),
                        unit,
                        fmt_de(mean, 2),
                        unit
                    ))
                    .small()
                    .strong(),
                );
                if ui.button(crate::text::t("Auswahl aufheben")).clicked() {
                    state.selected.clear();
                }
            });
        }
        ui.label(
            RichText::new(tf!(
                "{} von {} Zeilen · Spaltenkopf sortiert · Zeile anklicken springt ins Bild",
                "{} of {} rows · click a column head to sort · click a row to jump to the object",
                visible.len(),
                blobs.len()
            ))
            .small()
            .weak(),
        );
        ui.add_space(4.0);
        ScrollArea::vertical()
            .max_height(300.0)
            .min_scrolled_height(240.0)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ScrollArea::horizontal().show(ui, |ui| {
                    egui::Grid::new("blob-table")
                        .striped(true)
                        .num_columns(14)
                        .spacing([10.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("");
                            sort_header(ui, state, BlobSort::Id, crate::text::t("Nr."));
                            sort_header(ui, state, BlobSort::Diameter, "Ø");
                            ui.strong("Feret min–max");
                            ui.strong(crate::text::t("Umfang"));
                            sort_header(ui, state, BlobSort::Area, crate::text::t("Fläche"));
                            sort_header(
                                ui,
                                state,
                                BlobSort::Roundness,
                                crate::text::t("Rundheit"),
                            );
                            ui.strong(crate::text::t("Solidität"));
                            ui.strong(crate::text::t("Aspekt"));
                            sort_header(ui, state, BlobSort::Mean, crate::text::t("Mittel"));
                            ui.strong(crate::text::t("Max"));
                            ui.strong(tf!("Nachbar", "Neighbour"));
                            ui.strong(tf!("Gruppe", "Group"));
                            sort_header(ui, state, BlobSort::Group, tf!("Cluster", "Cluster").as_str());
                            ui.end_row();

                            for blob in visible.iter().take(2000) {
                                let mut checked = state.selected.contains(&blob.id);
                                if ui.checkbox(&mut checked, "").changed() {
                                    if checked {
                                        state.selected.push(blob.id);
                                    } else {
                                        state.selected.retain(|id| *id != blob.id);
                                    }
                                }
                                let cells = [
                                    blob.id.to_string(),
                                    format!(
                                        "{}{} {}",
                                        if blob.estimated { "≈ " } else { "" },
                                        fmt_de(blob.d_eq * factor, 2),
                                        unit
                                    ),
                                    format!(
                                        "{}–{} {}",
                                        fmt_de(blob.feret_min * factor, 2),
                                        fmt_de(blob.feret_max * factor, 2),
                                        unit
                                    ),
                                    format!("{:.1} {}", blob.perimeter * factor, unit),
                                    format!(
                                        "{} {}²",
                                        fmt_de(blob.area * factor * factor, 1),
                                        unit
                                    ),
                                    fmt_de(blob.roundness, 2),
                                    fmt_de(blob.solidity, 2),
                                    fmt_de(blob.aspect, 2),
                                    fmt_de(blob.mean_intensity, 1),
                                    fmt_de(blob.max_intensity, 1),
                                    format!(
                                        "{} {}",
                                        neighbours
                                            .get(&blob.id)
                                            .copied()
                                            .filter(|value| value.is_finite())
                                            .map(|value| fmt_de(value * factor, 2))
                                            .unwrap_or_else(|| "—".to_string()),
                                        unit
                                    ),
                                    experiment_group.to_string(),
                                    blob.group.to_string(),
                                ];
                                let mut row_clicked = false;
                                for cell in cells {
                                    row_clicked |= ui
                                        .add(
                                            egui::Label::new(RichText::new(cell).monospace())
                                                .sense(Sense::click()),
                                        )
                                        .clicked();
                                }
                                if row_clicked {
                                    focus = Some(blob.id);
                                }
                                ui.end_row();
                            }
                        });
                });
            });
        if visible.len() > 2000 {
            ui.label(
                RichText::new(tf!(
                    "Nur die ersten 2000 Zeilen werden angezeigt. Filter einschränken.",
                    "Only the first 2000 rows are shown. Narrow the filter."
                ))
                .small()
                .weak(),
            );
        }
        ui.label(
            RichText::new(crate::text::t(
                "≈ bedeutet: Das Kügelchen steckte in einem Klumpen. Der Durchmesser ist geschätzt.",
            ))
            .small()
            .weak(),
        );
    });
    focus
}

fn sort_header(ui: &mut Ui, state: &mut ObjectTableState, sort: BlobSort, label: &str) {
    let arrow = if state.sort == sort {
        if state.descending {
            " ↓"
        } else {
            " ↑"
        }
    } else {
        ""
    };
    if ui
        .add(egui::Button::new(RichText::new(format!("{label}{arrow}")).strong()).frame(false))
        .clicked()
    {
        if state.sort == sort {
            state.descending = !state.descending;
        } else {
            state.sort = sort;
            state.descending = false;
        }
    }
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

fn denoise_label(value: Denoise, lang: analizez_core::Lang) -> &'static str {
    match lang {
        analizez_core::Lang::De => value.de(),
        analizez_core::Lang::En => value.en(),
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn polarity_label(value: &Polarity) -> &'static str {
    match value {
        Polarity::Auto => crate::text::t("Automatisch"),
        Polarity::Dark => crate::text::t("Dunkle Kügelchen auf hell"),
        Polarity::Bright => crate::text::t("Helle Kügelchen auf dunkel"),
    }
}

fn channel_mode_label(mode: ChannelMode) -> &'static str {
    match mode {
        ChannelMode::Original => crate::text::t("Original"),
        ChannelMode::Composite => crate::text::t("Alle Kanäle (LUT)"),
        ChannelMode::Single(Channel::Red) => crate::text::t("Nur Rot"),
        ChannelMode::Single(Channel::Green) => crate::text::t("Nur Grün"),
        ChannelMode::Single(Channel::Blue) => crate::text::t("Nur Blau"),
        ChannelMode::Single(Channel::Luma) => crate::text::t("Graustufen"),
        ChannelMode::Math => crate::text::t("Kanalrechnung"),
    }
}

fn lut_label(lut: Lut) -> &'static str {
    match lut {
        Lut::Gray => crate::text::t("Grau"),
        Lut::Red => crate::text::t("Rot"),
        Lut::Green => crate::text::t("Grün"),
        Lut::Blue => crate::text::t("Blau"),
        Lut::Magenta => crate::text::t("Magenta"),
        Lut::Cyan => crate::text::t("Cyan"),
        Lut::Yellow => crate::text::t("Gelb"),
    }
}

fn math_channel_combo(ui: &mut Ui, id: &str, value: &mut MathChannel) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(match value {
            MathChannel::Red => crate::text::t("Rot"),
            MathChannel::Green => crate::text::t("Grün"),
            MathChannel::Blue => crate::text::t("Blau"),
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(value, MathChannel::Red, crate::text::t("Rot"));
            ui.selectable_value(value, MathChannel::Green, crate::text::t("Grün"));
            ui.selectable_value(value, MathChannel::Blue, crate::text::t("Blau"));
        });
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

fn channel_values(image: &image::RgbaImage, channel: Channel, raw: Option<&[f32]>) -> Vec<f32> {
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

fn preview_texture(ctx: &egui::Context, image: &image::RgbaImage) -> (egui::TextureHandle, f32) {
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
            rois: vec![Roi::unnamed(
                analizez_core::Shape::Ellipse {
                    cx: 5.0,
                    cy: 6.0,
                    rx: 2.0,
                    ry: 3.0,
                },
                false,
            )],
            roi_exclude: false,
            slice_um: "1,5".to_string(),
            flat_field: true,
            flat_radius: 40,
            tab: "Analyse".to_string(),
            zoom: 100.0,
            channel_mode: "original".to_string(),
            coloc_options: ColocOptions::default(),
            enhance: EnhanceSettings::default(),
            enhance_preview: true,
            enhance_difference: false,
        };
        let text = serde_json::to_string(&session).expect("session");
        let back: Session = serde_json::from_str(&text).expect("session back");
        assert_eq!(back.image_path.as_deref(), Some("/tmp/bild.png"));
        assert_eq!(back.rois.len(), 1);
        assert!(back.flat_field);
    }

    #[test]
    fn fiji_units_are_converted_only_when_needed() {
        assert!((fiji_value_to_own_unit(10.0, "px", true, 0.5) - 5.0).abs() < 1e-6);
        assert!((fiji_value_to_own_unit(10.0, "µm", true, 0.5) - 10.0).abs() < 1e-6);
        assert!((fiji_value_to_own_unit(10.0, "µm", false, 0.5) - 20.0).abs() < 1e-6);
        assert!((fiji_value_to_own_unit(10.0, "px", false, 0.5) - 10.0).abs() < 1e-6);
    }

    #[test]
    fn assistant_suggests_a_protocol_from_the_file_name() {
        assert_eq!(
            recommended_template("Perilipin_protein.tif"),
            Template::Protein
        );
        assert_eq!(
            recommended_template("coloc_01.png"),
            Template::Colocalization
        );
        assert_eq!(
            recommended_template("colok_02.png"),
            Template::Colocalization
        );
        assert_eq!(recommended_template("droplet_01.png"), Template::Droplets);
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
    let mut values = Vec::new();
    for raw in text
        .replace(';', " ")
        .split_whitespace()
        .map(|value| value.trim_matches(','))
    {
        if raw.is_empty() {
            continue;
        }
        let comma_count = raw.matches(',').count();
        let parts: Vec<String> = if comma_count == 1 {
            let (left, right) = raw.split_once(',').unwrap_or((raw, ""));
            if !left.is_empty() && !right.is_empty() && right.len() <= 3 {
                vec![format!("{left}.{right}")]
            } else {
                vec![left.to_string(), right.to_string()]
            }
        } else if comma_count > 1 {
            raw.split(',').map(str::to_string).collect()
        } else {
            vec![raw.to_string()]
        };
        for part in parts {
            if let Ok(value) = part.trim().parse::<f32>() {
                if value.is_finite() {
                    values.push(value);
                }
            }
        }
    }
    values
}

fn stats_warning(text: &str) -> String {
    match text {
        "Mindestens zwei Gruppen sind nötig." => {
            tf!("Mindestens zwei Gruppen sind nötig.", "At least two groups are needed.").to_string()
        }
        "Mindestens eine Gruppe hat weniger als zwei Werte. Der Test braucht mindestens zwei Werte pro Gruppe." => {
            tf!(
                "Mindestens eine Gruppe hat weniger als zwei Werte. Der Test braucht mindestens zwei Werte pro Gruppe.",
                "At least one group has fewer than two values. The test needs at least two values per group."
            )
            .to_string()
        }
        "Keine vollständigen Wertepaare gefunden." => {
            tf!("Keine vollständigen Wertepaare gefunden.", "No complete pairs found.").to_string()
        }
        "Weniger als sechs Paare: Der Test ist wenig aussagekräftig. Die p-Werte sind unsicher." => {
            tf!(
                "Weniger als sechs Paare: Der Test ist wenig aussagekräftig. Die p-Werte sind unsicher.",
                "Fewer than six pairs: the test has little power. The p-values are uncertain."
            )
            .to_string()
        }
        other => other.to_string(),
    }
}
