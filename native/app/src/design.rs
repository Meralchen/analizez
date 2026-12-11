//! Central design system for the native client.
//!
//! All colours, spacing, type sizes, radii and icon glyphs live here. Panels
//! and windows read these tokens instead of carrying their own values.

use eframe::egui::{
    self, Color32, FontFamily, FontId, Frame, Margin, Response, RichText, Rounding, Shadow, Stroke,
    TextStyle, Ui, Vec2,
};

// One accent only. Everything else is neutral, warning or error.
pub const ACCENT: Color32 = Color32::from_rgb(20, 184, 133); // #14b885
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(14, 164, 117);
pub const ON_ACCENT: Color32 = Color32::WHITE;
pub const WARNING: Color32 = Color32::from_rgb(166, 112, 30);
pub const DANGER: Color32 = Color32::from_rgb(183, 72, 62);
pub const STAGE_BG: Color32 = Color32::from_rgb(13, 17, 16);
pub const STAGE_PANEL: Color32 = Color32::from_rgb(20, 25, 23);
pub const STAGE_TEXT: Color32 = Color32::from_rgb(226, 232, 228);
pub const STAGE_MUTED: Color32 = Color32::from_rgb(151, 163, 156);

// Spacing scale. Use these instead of ad-hoc values in the shell.
pub const SPACE_1: f32 = 4.0;
pub const SPACE_2: f32 = 8.0;
pub const SPACE_3: f32 = 12.0;
pub const SPACE_4: f32 = 16.0;
pub const SPACE_5: f32 = 24.0;
pub const SPACE_6: f32 = 32.0;

// Type scale.
pub const FONT_CAPTION: f32 = 10.5;
pub const FONT_SMALL: f32 = 11.5;
pub const FONT_BODY: f32 = 13.0;
pub const FONT_LABEL: f32 = 13.5;
pub const FONT_TITLE: f32 = 18.0;
pub const FONT_HEADLINE: f32 = 24.0;
pub const FONT_DISPLAY: f32 = 32.0;

// Shape and metrics.
pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 7.0;
pub const RADIUS_LG: f32 = 10.0;
pub const BUTTON_HEIGHT: f32 = 30.0;
pub const HEADER_HEIGHT: f32 = 52.0;
pub const STATUS_HEIGHT: f32 = 26.0;
pub const LOGO_SIZE: f32 = 24.0;
pub const LOGO_BOX: f32 = 32.0;
pub const PANEL_LEFT: f32 = 308.0;
pub const PANEL_RIGHT: f32 = 304.0;
pub const STAGE_BORDER: Color32 = Color32::from_rgb(38, 46, 42);

pub mod icon {
    pub const LIGHT: &str = "H";
    pub const DARK: &str = "D";
    pub const HELP: &str = "?";
    pub const REVIEW: &str = "✓";
    pub const RUN: &str = "▶";
    pub const IMAGE: &str = "▣";
    pub const WARNING: &str = "!";
    pub const CLOSE: &str = "×";
    pub const COLLAPSE_RIGHT: &str = "›";
    pub const EXPAND_LEFT: &str = "‹";
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub window_bg: Color32,
    pub panel: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_faint: Color32,
    pub accent_soft: Color32,
    pub warning_soft: Color32,
    pub danger_soft: Color32,
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            window_bg: Color32::from_rgb(15, 18, 17),
            panel: Color32::from_rgb(21, 25, 23),
            surface: Color32::from_rgb(27, 32, 29),
            surface_alt: Color32::from_rgb(35, 41, 37),
            border: Color32::from_rgb(48, 56, 51),
            border_strong: Color32::from_rgb(67, 77, 71),
            text: Color32::from_rgb(232, 237, 233),
            text_muted: Color32::from_rgb(158, 169, 162),
            text_faint: Color32::from_rgb(116, 127, 120),
            accent_soft: Color32::from_rgb(18, 58, 44),
            warning_soft: Color32::from_rgb(58, 46, 25),
            danger_soft: Color32::from_rgb(60, 30, 27),
        }
    } else {
        Palette {
            window_bg: Color32::from_rgb(243, 245, 242),
            panel: Color32::from_rgb(248, 249, 247),
            surface: Color32::from_rgb(255, 255, 254),
            surface_alt: Color32::from_rgb(238, 241, 237),
            border: Color32::from_rgb(220, 225, 220),
            border_strong: Color32::from_rgb(196, 204, 197),
            text: Color32::from_rgb(28, 33, 30),
            text_muted: Color32::from_rgb(98, 108, 102),
            text_faint: Color32::from_rgb(137, 147, 140),
            accent_soft: Color32::from_rgb(227, 247, 239),
            warning_soft: Color32::from_rgb(251, 242, 226),
            danger_soft: Color32::from_rgb(251, 235, 232),
        }
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = p.panel;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.window_bg;
    visuals.faint_bg_color = p.surface_alt;
    visuals.code_bg_color = p.surface_alt;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_rounding = Rounding::same(RADIUS_LG);
    visuals.menu_rounding = Rounding::same(RADIUS_MD);
    visuals.window_shadow = Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 24.0,
        spread: 0.0,
        color: Color32::from_black_alpha(if dark { 110 } else { 28 }),
    };
    visuals.popup_shadow = visuals.window_shadow;
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = WARNING;
    visuals.error_fg_color = DANGER;
    visuals.override_text_color = Some(p.text);
    visuals.striped = false;
    visuals.button_frame = true;
    visuals.collapsing_header_frame = false;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = p.panel;
    widgets.noninteractive.weak_bg_fill = p.panel;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_muted);
    widgets.inactive.bg_fill = p.surface;
    widgets.inactive.weak_bg_fill = p.surface;
    widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    widgets.inactive.rounding = Rounding::same(RADIUS_MD);
    widgets.hovered.bg_fill = p.surface_alt;
    widgets.hovered.weak_bg_fill = p.surface_alt;
    widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    widgets.hovered.rounding = Rounding::same(RADIUS_MD);
    widgets.active.bg_fill = p.accent_soft;
    widgets.active.weak_bg_fill = p.accent_soft;
    widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    widgets.active.fg_stroke = Stroke::new(1.0, p.text);
    widgets.active.rounding = Rounding::same(RADIUS_MD);
    widgets.open.bg_fill = p.surface_alt;
    widgets.open.weak_bg_fill = p.surface_alt;
    widgets.open.bg_stroke = Stroke::new(1.0, p.border_strong);
    widgets.open.fg_stroke = Stroke::new(1.0, p.text);

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(SPACE_2, SPACE_2);
    style.spacing.button_padding = egui::vec2(10.0, 7.0);
    style.spacing.window_margin = Margin::same(SPACE_4);
    style.spacing.menu_margin = Margin::same(SPACE_2);
    style.spacing.interact_size = egui::vec2(32.0, BUTTON_HEIGHT);
    style.spacing.slider_width = 96.0;
    style.spacing.combo_width = 110.0;
    style.spacing.text_edit_width = 120.0;
    style.spacing.icon_width = 16.0;
    style.spacing.icon_width_inner = 10.0;
    style.spacing.icon_spacing = SPACE_2;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 2.0;
    style.spacing.scroll.bar_outer_margin = 0.0;
    style.spacing.indent = SPACE_4;
    style.spacing.menu_width = 280.0;
    style.spacing.tooltip_width = 340.0;
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(FONT_TITLE, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(FONT_BODY, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(FONT_BODY, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(FONT_SMALL, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(12.0, FontFamily::Monospace),
    );
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.set_style(style);
}

pub fn header_frame(dark: bool) -> Frame {
    let p = palette(dark);
    Frame::none()
        .fill(p.panel)
        .inner_margin(Margin::symmetric(SPACE_4, 0.0))
        .stroke(Stroke::new(1.0, p.border))
}

pub fn header_plain_frame(dark: bool) -> Frame {
    let p = palette(dark);
    Frame::none()
        .fill(p.panel)
        .inner_margin(Margin::symmetric(SPACE_4, 0.0))
}

pub fn side_frame(dark: bool) -> Frame {
    let p = palette(dark);
    Frame::none()
        .fill(p.panel)
        .inner_margin(Margin::symmetric(SPACE_4, SPACE_3))
        .stroke(Stroke::new(1.0, p.border))
}

pub fn status_frame(dark: bool) -> Frame {
    let p = palette(dark);
    Frame::none()
        .fill(p.panel)
        .inner_margin(Margin::symmetric(SPACE_4, SPACE_1))
        .stroke(Stroke::new(1.0, p.border))
}

pub fn window_frame(dark: bool) -> Frame {
    let p = palette(dark);
    Frame::none()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .rounding(Rounding::same(RADIUS_LG))
        .inner_margin(Margin::same(SPACE_4))
}

pub fn central_frame(dark: bool) -> Frame {
    Frame::none()
        .fill(palette(dark).window_bg)
        .inner_margin(Margin::same(SPACE_4))
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let p = palette(ui.visuals().dark_mode);
    Frame::none()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .rounding(Rounding::same(RADIUS_LG))
        .inner_margin(Margin::same(SPACE_3))
        .show(ui, add)
        .inner
}

pub fn toolbar_frame(ui: &Ui) -> Frame {
    let p = palette(ui.visuals().dark_mode);
    Frame::none()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .rounding(Rounding::same(RADIUS_MD))
        .inner_margin(Margin::symmetric(SPACE_2, SPACE_1))
}

pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(SPACE_3);
    ui.label(
        RichText::new(title.to_uppercase())
            .size(FONT_CAPTION)
            .strong()
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(SPACE_2);
}

pub fn caption(ui: &mut Ui, text: impl Into<String>) {
    ui.label(
        RichText::new(text.into())
            .size(FONT_SMALL)
            .color(ui.visuals().weak_text_color()),
    );
}

pub fn primary_button(ui: &mut Ui, text: impl Into<String>, enabled: bool) -> Response {
    let text = RichText::new(text.into()).color(ON_ACCENT).strong();
    ui.add_enabled(
        enabled,
        egui::Button::new(text)
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(RADIUS_MD))
            .min_size(egui::vec2(0.0, BUTTON_HEIGHT)),
    )
}

pub fn secondary_button(ui: &mut Ui, text: impl Into<String>, enabled: bool) -> Response {
    let p = palette(ui.visuals().dark_mode);
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text.into()).color(p.text))
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border_strong))
            .rounding(Rounding::same(RADIUS_MD))
            .min_size(egui::vec2(0.0, BUTTON_HEIGHT)),
    )
}

pub fn quiet_button(ui: &mut Ui, text: impl Into<String>, enabled: bool) -> Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(text.into())
            .frame(false)
            .min_size(egui::vec2(0.0, BUTTON_HEIGHT)),
    )
}

pub fn icon_button(ui: &mut Ui, glyph: &str, tooltip: impl Into<String>) -> Response {
    let response = ui
        .add(
            egui::Button::new(
                RichText::new(glyph)
                    .size(FONT_LABEL)
                    .color(ui.visuals().weak_text_color()),
            )
            .frame(false)
            .min_size(egui::vec2(BUTTON_HEIGHT, BUTTON_HEIGHT)),
        )
        .on_hover_text(tooltip.into());
    response
}

pub fn notice(ui: &mut Ui, text: impl Into<String>, warning: bool) {
    let p = palette(ui.visuals().dark_mode);
    let (fill, border, color, glyph) = if warning {
        (
            p.warning_soft,
            WARNING,
            ui.visuals().warn_fg_color,
            icon::WARNING,
        )
    } else {
        (
            p.accent_soft,
            ACCENT,
            ui.visuals().text_color(),
            icon::REVIEW,
        )
    };
    Frame::none()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .rounding(Rounding::same(RADIUS_MD))
        .inner_margin(Margin::symmetric(SPACE_2, SPACE_1))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(glyph).strong().color(color));
                ui.label(RichText::new(text.into()).size(FONT_SMALL).color(color));
            });
        });
}

/// One title row for every small window: same type size, same close button,
/// same divider. The caller owns the window and the close flag.
pub fn dialog_header(ui: &mut Ui, title: &str, close: &mut bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .size(FONT_TITLE)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if icon_button(ui, icon::CLOSE, "Schließen").clicked() {
                *close = true;
            }
        });
    });
    ui.separator();
}

pub fn logo(ui: &mut Ui, dark: bool, size: f32) {
    let source = if dark {
        egui::include_image!("../assets/logo-on-dark.png")
    } else {
        egui::include_image!("../assets/logo-on-light.png")
    };
    let (outer, _) = ui.allocate_exact_size(Vec2::splat(size + SPACE_2), egui::Sense::hover());
    let inner = egui::Rect::from_center_size(outer.center(), Vec2::splat(size));
    egui::Image::new(source).paint_at(ui, inner);
}

pub fn brand(ui: &mut Ui, dark: bool, version: &str) {
    logo(ui, dark, LOGO_SIZE);
    ui.add_space(SPACE_1);
    ui.vertical(|ui| {
        ui.add_space(2.0);
        ui.label(RichText::new("analizez").size(16.0).strong());
        ui.label(
            RichText::new(format!("ALPHA {version}"))
                .size(FONT_CAPTION)
                .color(ui.visuals().weak_text_color()),
        );
    });
}

pub fn divider(ui: &mut Ui) {
    ui.add_space(SPACE_1);
    ui.separator();
    ui.add_space(SPACE_1);
}

pub fn text_primary(ui: &Ui) -> Color32 {
    ui.visuals().text_color()
}

pub fn text_muted(ui: &Ui) -> Color32 {
    ui.visuals().weak_text_color()
}
