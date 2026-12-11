use analizez_core::{
    AnalysisResult, Blob, CloudStats, Metadata, Qc, Roi, RoiHistory, RoiSnapshot, Shape as RoiShape,
};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, FontId, Frame, Layout, Pos2, Rect, RichText,
    Sense, Stroke, TextureHandle, TextureOptions, Ui,
};
use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoiTool {
    Rect,
    Ellipse,
    Freehand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoiHandle {
    Move,
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

#[derive(Clone, Debug)]
pub struct RoiDrag {
    index: usize,
    handle: RoiHandle,
    start: Pos2,
    shape: RoiShape,
}

pub struct ImageState {
    pub image: RgbaImage,
    /// Image before flat-field correction, kept so the correction can be undone.
    pub pre_flat: Option<RgbaImage>,
    /// Raw intensities before flat-field correction.
    pub pre_flat_intensity: Option<Vec<f32>>,
    pub intensity: Option<Vec<f32>>,
    pub texture: TextureHandle,
    pub name: String,
    pub original: (u32, u32),
    /// Preview pixels per full-resolution pixel (<= 1).
    pub preview_scale: f32,
    pub file_per_analysis: f32,
    pub meta: Option<Metadata>,
    pub scale_file: Option<f32>,
    pub scale_source: String,
    pub result: Option<AnalysisResult>,
    pub cloud: Option<CloudStats>,
    pub qc: Option<Qc>,
    pub rois: Vec<Roi>,
    pub roi_areas: Vec<u32>,
    pub deleted_rois: Vec<Roi>,
    pub roi_tool: Option<RoiTool>,
    pub roi_exclude: bool,
    pub selected_roi: Option<usize>,
    pub roi_dirty: bool,
    pub roi_draft: Option<(Pos2, Pos2)>,
    pub roi_freehand: Vec<Pos2>,
    pub mask_tex: Option<TextureHandle>,
    pub cloud_tex: Option<TextureHandle>,
    pub selected: Option<usize>,
    pub ai_flags: Vec<bool>,
    pub calibrating: bool,
    pub calib_points: Vec<Pos2>,
    pub roi_drag: Option<RoiDrag>,
    pub roi_history: RoiHistory,
    /// Display-only channel composite. Measurement still uses `image`.
    pub channel_tex: Option<TextureHandle>,
    /// One-shot request from the object table to scroll to a blob.
    pub focus_request: Option<usize>,
    /// Pan offset in screen points, relative to the centered image.
    pub pan: egui::Vec2,
    /// Undo stack for zoom-to-object steps: (zoom percent, pan).
    pub view_history: Vec<(f32, egui::Vec2)>,
    /// Fit the image to the viewport on the next frame.
    pub fit_pending: bool,
    /// Absolute zoom request in percent, applied around the viewport center.
    pub zoom_request: Option<f32>,
    /// Pop one zoom step on the next frame (Backspace or the Back button).
    pub back_request: bool,
    /// Hand tool active: a primary drag pans instead of editing ROIs.
    pub pan_tool: bool,
    /// A pan drag is in progress.
    pub panning: bool,
    /// Show the first-use zoom hint until the user zooms or pans.
    pub zoom_hint: bool,
    /// Two points of the free line profile, in full-resolution pixels.
    pub profile_points: Vec<Pos2>,
    pub profile_pick: bool,
    /// Set when both points are new and the profile must be recomputed.
    pub profile_dirty: bool,
}

impl ImageState {
    pub fn factor(&self) -> f32 {
        self.scale_file.unwrap_or(1.0)
    }

    pub fn roi_freehand_clear(&mut self) {
        self.roi_freehand.clear();
    }

    pub fn record_roi_state(&mut self) {
        self.roi_history.record(RoiSnapshot {
            rois: self.rois.clone(),
            deleted: self.deleted_rois.clone(),
        });
    }

    pub fn undo_roi(&mut self) -> bool {
        let Some(previous) = self.roi_history.undo() else {
            return false;
        };
        self.rois = previous.rois;
        self.deleted_rois = previous.deleted;
        self.roi_areas = self
            .rois
            .iter()
            .map(|roi| roi.area_px(self.original.0, self.original.1))
            .collect();
        self.selected_roi = if self.rois.is_empty() {
            None
        } else {
            Some(self.rois.len() - 1)
        };
        self.roi_dirty = true;
        true
    }

    pub fn unit(&self) -> &'static str {
        if self.scale_file.is_some() {
            "µm"
        } else {
            "px"
        }
    }

    pub fn refresh_textures(&mut self, ctx: &egui::Context) {
        let Some(result) = &self.result else {
            self.mask_tex = None;
            self.cloud_tex = None;
            return;
        };

        let w = result.width;
        let h = result.height;
        let preview = self.texture.size();
        let pw = preview[0].max(1);
        let ph = preview[1].max(1);
        let mut mask = RgbaImage::new(pw as u32, ph as u32);
        for y in 0..ph {
            let sy = ((y as f32 + 0.5) / self.preview_scale) as u32;
            let sy = sy.min(h.saturating_sub(1));
            for x in 0..pw {
                let sx = ((x as f32 + 0.5) / self.preview_scale) as u32;
                let sx = sx.min(w.saturating_sub(1));
                let i = (sy * w + sx) as usize;
                if result.mask.get(i).copied().unwrap_or(0) == 0 {
                    continue;
                }
                let edge = sx == 0
                    || sy == 0
                    || sx == w - 1
                    || sy == h - 1
                    || result.mask.get(i - 1).copied().unwrap_or(0) == 0
                    || result.mask.get(i + 1).copied().unwrap_or(0) == 0
                    || result.mask.get(i - w as usize).copied().unwrap_or(0) == 0
                    || result.mask.get(i + w as usize).copied().unwrap_or(0) == 0;
                let alpha = if edge { 195 } else { 82 };
                mask.put_pixel(x as u32, y as u32, Rgba([255, 186, 76, alpha]));
            }
        }
        self.mask_tex = Some(ctx.load_texture(
            "mask",
            ColorImage::from_rgba_unmultiplied([pw, ph], mask.as_raw()),
            TextureOptions::LINEAR,
        ));

        self.cloud_tex = self
            .cloud
            .as_ref()
            .and_then(|cloud| cloud.density.as_ref())
            .map(|density| {
                let mut overlay = RgbaImage::new(density.gw as u32, density.gh as u32);
                for (index, value) in density.data.iter().copied().enumerate() {
                    if value <= 0.015 {
                        continue;
                    }
                    let t = value.powf(0.72);
                    let red = (112.0 - 54.0 * t).round().clamp(0.0, 255.0) as u8;
                    let green = (192.0 - 52.0 * t).round().clamp(0.0, 255.0) as u8;
                    let blue = (230.0 - 15.0 * t).round().clamp(0.0, 255.0) as u8;
                    let alpha = (200.0 * t).round().clamp(0.0, 255.0) as u8;
                    let x = index % density.gw;
                    let y = index / density.gw;
                    overlay.put_pixel(x as u32, y as u32, Rgba([red, green, blue, alpha]));
                }
                ctx.load_texture(
                    "cloud",
                    ColorImage::from_rgba_unmultiplied([density.gw, density.gh], overlay.as_raw()),
                    TextureOptions::LINEAR,
                )
            });
    }

    pub fn stage(
        &mut self,
        ui: &mut Ui,
        blobs: &[Blob],
        zoom: f32,
        show_mask: bool,
        show_cloud: bool,
        show_ids: bool,
        status: &str,
        blind: bool,
        display: Option<&TextureHandle>,
    ) -> f32 {
        Frame::none()
            .fill(crate::design::STAGE_BG)
            .stroke(Stroke::new(1.0, crate::design::STAGE_BORDER))
            .rounding(egui::Rounding::same(crate::design::RADIUS_LG))
            .inner_margin(egui::Margin::same(crate::design::SPACE_3))
            .show(ui, |ui| {
            ui.visuals_mut().override_text_color = Some(crate::design::STAGE_TEXT);
            ui.add_space(crate::design::SPACE_1);
            let available = ui.available_size();
            let stage_height = (available.y * 0.74).clamp(280.0, 620.0);
            let viewport_w = (available.x - 8.0).max(40.0);
            let viewport_h = (stage_height - 8.0).max(40.0);
            let fit = (viewport_w / self.original.0.max(1) as f32)
                .min(viewport_h / self.original.1.max(1) as f32)
                .max(0.001);
            let fit_zoom = (fit * 100.0).clamp(1.0, 1600.0);
            let mut zoom = zoom.clamp(1.0, 1600.0);
            if self.fit_pending {
                zoom = fit_zoom;
                self.pan = egui::Vec2::ZERO;
                self.fit_pending = false;
            }
            if let Some(target) = self.zoom_request.take() {
                let target = target.clamp(1.0, 1600.0);
                self.pan *= target / zoom;
                zoom = target;
            }
            if self.back_request {
                self.back_request = false;
                if let Some((z, p)) = self.view_history.pop() {
                    zoom = z.clamp(1.0, 1600.0);
                    self.pan = p;
                }
            }
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if blind {
                        crate::text::t("Bild (blind)")
                    } else {
                        &self.name
                    })
                    .size(14.5)
                    .strong()
                    .color(crate::design::STAGE_TEXT),
                );
                ui.label(
                    RichText::new(tf!(
                        "{} × {} px · Vorschau {} × {} px",
                        "{} × {} px · preview {} × {} px",
                        self.original.0,
                        self.original.1,
                        self.image.width(),
                        self.image.height()
                    ))
                    .monospace()
                    .size(crate::design::FONT_SMALL)
                    .color(crate::design::STAGE_MUTED),
                );
            });
            let button_text = crate::design::STAGE_TEXT;
            ui.scope(|ui| {
                ui.visuals_mut().widgets.inactive.weak_bg_fill = crate::design::STAGE_PANEL;
                ui.visuals_mut().widgets.inactive.bg_fill = crate::design::STAGE_PANEL;
                ui.visuals_mut().widgets.inactive.bg_stroke =
                    Stroke::new(1.0, crate::design::STAGE_BORDER);
                ui.visuals_mut().widgets.inactive.fg_stroke.color = crate::design::STAGE_TEXT;
                ui.visuals_mut().widgets.hovered.weak_bg_fill =
                    Color32::from_rgb(33, 41, 37);
                ui.visuals_mut().widgets.hovered.bg_fill = Color32::from_rgb(33, 41, 37);
                ui.visuals_mut().widgets.hovered.fg_stroke.color = Color32::WHITE;
                ui.visuals_mut().widgets.active.weak_bg_fill =
                    crate::design::palette(true).accent_soft;
                ui.visuals_mut().widgets.active.fg_stroke.color = Color32::WHITE;
            ui.horizontal(|ui| {
                if ui
                    .small_button(RichText::new("−").color(button_text))
                    .on_hover_text(crate::text::t("Verkleinern (−)"))
                    .clicked()
                {
                    let target = (zoom / 1.25).clamp(1.0, 1600.0);
                    self.pan *= target / zoom;
                    zoom = target;
                    self.zoom_hint = false;
                }
                if ui
                    .small_button(RichText::new("+").color(button_text))
                    .on_hover_text(crate::text::t("Vergrößern (+)"))
                    .clicked()
                {
                    let target = (zoom * 1.25).clamp(1.0, 1600.0);
                    self.pan *= target / zoom;
                    zoom = target;
                    self.zoom_hint = false;
                }
                if ui
                    .button(RichText::new(crate::text::t("Einpassen")).color(button_text))
                    .on_hover_text(crate::text::t("0: Bild einpassen"))
                    .clicked()
                {
                    zoom = fit_zoom;
                    self.pan = egui::Vec2::ZERO;
                    self.zoom_hint = false;
                }
                if ui
                    .button(RichText::new("100 %").color(button_text))
                    .on_hover_text(crate::text::t("1: Originalgröße"))
                    .clicked()
                {
                    let target = 100.0;
                    self.pan *= target / zoom;
                    zoom = target;
                    self.zoom_hint = false;
                }
                let hand = egui::Button::new(
                    RichText::new(crate::text::t("Hand"))
                        .color(Color32::from_rgb(226, 232, 224)),
                )
                .fill(if self.pan_tool {
                    crate::design::ACCENT
                } else {
                    crate::design::STAGE_PANEL
                })
                .stroke(Stroke::new(1.0, crate::design::STAGE_BORDER));
                if ui
                    .add(hand)
                    .on_hover_text(crate::text::t("Ziehen verschiebt das Bild"))
                    .clicked()
                {
                    self.pan_tool = !self.pan_tool;
                    if self.pan_tool {
                        self.roi_tool = None;
                        self.roi_freehand_clear();
                    }
                }
                if ui
                    .add_enabled(
                        !self.view_history.is_empty(),
                        egui::Button::new(
                            RichText::new(crate::text::t("Zurück")).color(button_text),
                        ),
                    )
                    .on_hover_text(crate::text::t("Letzten Zoom-Schritt zurück (Rücktaste)"))
                    .clicked()
                {
                    if let Some((z, p)) = self.view_history.pop() {
                        zoom = z.clamp(1.0, 1600.0);
                        self.pan = p;
                        self.zoom_hint = false;
                    }
                }
            });
            });
            if self.zoom_hint {
                ui.label(
                    RichText::new(crate::text::t(
                        "Mausrad zum Zoomen · Ziehen zum Verschieben",
                    ))
                    .size(crate::design::FONT_SMALL)
                    .color(crate::design::STAGE_MUTED),
                );
            }
            ui.add_space(crate::design::SPACE_2);

            let (response, painter) = ui.allocate_painter(
                egui::vec2(viewport_w, stage_height),
                Sense::click_and_drag(),
            );
            let viewport = response.rect;

            if response.hovered() {
                let smooth = ui.input(|input| input.smooth_scroll_delta.y);
                let wheel = ui.input(|input| {
                    input
                        .events
                        .iter()
                        .filter_map(|event| match event {
                            egui::Event::MouseWheel { unit, delta, .. } => Some(match unit {
                                egui::MouseWheelUnit::Line => delta.y * 50.0,
                                egui::MouseWheelUnit::Point => delta.y,
                                egui::MouseWheelUnit::Page => delta.y * 500.0,
                            }),
                            _ => None,
                        })
                        .sum::<f32>()
                });
                let scroll = if smooth.abs() > 0.01 { smooth } else { wheel };
                if scroll.abs() > 0.01 {
                    let old = zoom;
                    let target = (zoom * (scroll * 0.0025).exp()).clamp(1.0, 1600.0);
                    if let Some(pointer) = response.hover_pos() {
                        let rel = pointer - viewport.center();
                        let image_point = (rel - self.pan) / (old / 100.0).max(0.0001);
                        self.pan = rel - image_point * (target / 100.0);
                    }
                    zoom = target;
                    self.zoom_hint = false;
                }
            }

            if let Some(id) = self.focus_request.take() {
                if let Some(blob) = blobs.iter().find(|blob| blob.id == id) {
                    self.view_history.push((zoom, self.pan));
                    self.center_on_blob(blob, &mut zoom, viewport);
                }
            }

            if response.double_clicked() && self.roi_tool.is_none() && !self.pan_tool {
                if let Some(pointer) = response.interact_pointer_pos() {
                    let center = egui::vec2(
                        self.original.0 as f32 * 0.5,
                        self.original.1 as f32 * 0.5,
                    );
                    let scale = (zoom / 100.0).max(0.0001);
                    let point = egui::pos2(
                        center.x + (pointer.x - viewport.center().x - self.pan.x) / scale,
                        center.y + (pointer.y - viewport.center().y - self.pan.y) / scale,
                    );
                    if let Some(id) = blob_at(blobs, point) {
                        if let Some(blob) = blobs.iter().find(|blob| blob.id == id) {
                            self.view_history.push((zoom, self.pan));
                            self.center_on_blob(blob, &mut zoom, viewport);
                            self.selected = Some(id);
                        }
                    }
                }
            }

            let to_screen = zoom / 100.0;
            let size = egui::vec2(self.original.0 as f32, self.original.1 as f32) * to_screen;
            let max_x = ((size.x - viewport.width()) * 0.5).max(0.0);
            let max_y = ((size.y - viewport.height()) * 0.5).max(0.0);
            self.pan.x = self.pan.x.clamp(-max_x, max_x);
            self.pan.y = self.pan.y.clamp(-max_y, max_y);
            let image_rect = Rect::from_center_size(viewport.center() + self.pan, size);
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            let clipped = painter.with_clip_rect(viewport);
            self.draw_stage_image(
                ui,
                &response,
                &clipped,
                image_rect,
                viewport,
                blobs,
                show_mask,
                show_cloud,
                show_ids,
                display,
                to_screen,
                uv,
            );

            let badge = Rect::from_min_size(
                viewport.right_top() + egui::vec2(-92.0, 8.0),
                egui::vec2(84.0, 24.0),
            );
            painter.rect_filled(
                badge,
                egui::Rounding::same(6.0),
                Color32::from_black_alpha(150),
            );
            painter.text(
                badge.center(),
                Align2::CENTER_CENTER,
                format!("{:.0} %", zoom),
                FontId::monospace(12.0),
                Color32::from_rgb(240, 244, 238),
            );

            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(status).small()).selectable(false));
            ui.horizontal(|ui| {
                ui.colored_label(Color32::from_rgb(255, 190, 90), crate::text::t("Fläche"));
                ui.colored_label(Color32::from_rgb(255, 178, 72), crate::text::t("Kügelchen"));
                ui.colored_label(Color32::from_rgb(86, 200, 232), crate::text::t("Wolke"));
            });
            ui.add_space(6.0);
            zoom
        })
        .inner
    }

    fn center_on_blob(&mut self, blob: &Blob, zoom: &mut f32, viewport: Rect) {
        let target = (viewport.width().min(viewport.height()) * 0.32
            / blob.d_eq.max(1.0))
            .clamp(0.01, 16.0);
        let new_zoom = (target * 100.0).clamp(1.0, 1600.0);
        *zoom = new_zoom;
        let dx = blob.cx - self.original.0 as f32 * 0.5;
        let dy = blob.cy - self.original.1 as f32 * 0.5;
        self.pan = egui::vec2(-dx, -dy) * (new_zoom / 100.0);
        self.zoom_hint = false;
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_stage_image(
        &mut self,
        _ui: &mut Ui,
        response: &egui::Response,
        painter: &egui::Painter,
        rect: Rect,
        _viewport: Rect,
        blobs: &[Blob],
        show_mask: bool,
        show_cloud: bool,
        show_ids: bool,
        display: Option<&TextureHandle>,
        to_screen: f32,
        uv: Rect,
    ) {
        let texture_id = display.unwrap_or(&self.texture).id();
        painter.image(texture_id, rect, uv, Color32::WHITE);

        if show_mask {
            if let Some(texture) = &self.mask_tex {
                painter.image(texture.id(), rect, uv, Color32::WHITE);
            }
        }
        if show_cloud {
            if let Some(texture) = &self.cloud_tex {
                painter.image(texture.id(), rect, uv, Color32::WHITE);
            }
        }

        for (index, roi) in self.rois.iter().enumerate() {
            let selected = self.selected_roi == Some(index);
            let color = if roi.exclude {
                Color32::from_rgb(232, 110, 100)
            } else if selected {
                Color32::from_rgb(255, 245, 170)
            } else {
                Color32::from_rgb(125, 236, 255)
            };
            draw_roi(&painter, rect, &roi.shape, to_screen, color, selected);
            if selected && self.roi_tool.is_none() {
                draw_roi_handles(&painter, rect, &roi.shape, to_screen);
            }
        }
        if let Some((a, b)) = self.roi_draft {
            let min = rect.min + egui::vec2(a.x.min(b.x) * to_screen, a.y.min(b.y) * to_screen);
            let max = rect.min + egui::vec2(a.x.max(b.x) * to_screen, a.y.max(b.y) * to_screen);
            let stroke = Stroke::new(1.8_f32, Color32::from_rgb(255, 245, 170));
            if self.roi_tool == Some(RoiTool::Ellipse) {
                draw_ellipse(&painter, Rect::from_min_max(min, max), stroke);
            } else {
                painter.rect_stroke(
                    Rect::from_min_max(min, max),
                    egui::Rounding::same(2.0),
                    stroke,
                );
            }
        }
        if self.roi_tool == Some(RoiTool::Freehand) && self.roi_freehand.len() > 1 {
            let points: Vec<Pos2> = self
                .roi_freehand
                .iter()
                .map(|point| rect.min + egui::vec2(point.x * to_screen, point.y * to_screen))
                .collect();
            painter.add(egui::Shape::line(
                points,
                Stroke::new(1.8_f32, Color32::from_rgb(255, 245, 170)),
            ));
        }

        for blob in blobs {
            let center = rect.min + egui::vec2(blob.cx * to_screen, blob.cy * to_screen);
            let radius = (blob.d_eq * 0.5 * to_screen).max(2.0);
            let selected = self.selected == Some(blob.id);
            let color = if selected {
                Color32::from_rgb(255, 240, 200)
            } else {
                match self.ai_flags.get(blob.id.saturating_sub(1)) {
                    Some(false) => Color32::from_rgb(228, 92, 74),
                    Some(true) => Color32::from_rgb(74, 208, 132),
                    None => Color32::from_rgb(255, 178, 72),
                }
            };
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(if selected { 2.2_f32 } else { 1.2_f32 }, color),
            );
        }

        if show_ids && blobs.len() <= 200 {
            for blob in blobs {
                let center = rect.min + egui::vec2(blob.cx * to_screen, blob.cy * to_screen);
                painter.text(
                    center,
                    Align2::CENTER_CENTER,
                    blob.id.to_string(),
                    FontId::monospace(9.0),
                    Color32::from_rgb(255, 246, 226),
                );
            }
        }

        if let Some(selected) = self.selected {
            if let Some(blob) = blobs.iter().find(|blob| blob.id == selected) {
                let center = rect.min + egui::vec2(blob.cx * to_screen, blob.cy * to_screen);
                let radius = (blob.d_eq * 0.5 * to_screen).max(3.0);
                painter.circle_filled(
                    center,
                    radius,
                    Color32::from_rgba_unmultiplied(255, 196, 120, 56),
                );
                painter.circle_stroke(
                    center,
                    radius,
                    Stroke::new(2.2_f32, Color32::from_rgb(255, 240, 200)),
                );
                let factor = self.factor();
                let text = tf!(
                    "Nr. {} · Ø {:.2} {}",
                    "No. {} · Ø {:.2} {}",
                    blob.id,
                    blob.d_eq * factor,
                    self.unit()
                );
                let pos = egui::pos2(
                    (center.x - 60.0).max(rect.left() + 4.0),
                    (center.y - radius - 26.0).max(rect.top() + 4.0),
                );
                painter.text(
                    pos + egui::vec2(1.0, 1.0),
                    Align2::LEFT_TOP,
                    &text,
                    FontId::monospace(12.0),
                    Color32::from_black_alpha(210),
                );
                painter.text(
                    pos,
                    Align2::LEFT_TOP,
                    text,
                    FontId::monospace(12.0),
                    Color32::from_rgb(255, 233, 200),
                );
            }
        }

        if self.profile_points.len() == 2 {
            let a = self.profile_points[0];
            let b = self.profile_points[1];
            let screen_a = rect.min + egui::vec2(a.x * to_screen, a.y * to_screen);
            let screen_b = rect.min + egui::vec2(b.x * to_screen, b.y * to_screen);
            painter.line_segment(
                [screen_a, screen_b],
                Stroke::new(1.6_f32, Color32::from_rgb(120, 246, 210)),
            );
            painter.circle_filled(screen_a, 4.0, Color32::from_rgb(120, 246, 210));
            painter.circle_filled(screen_b, 4.0, Color32::from_rgb(120, 246, 210));
        } else if self.profile_pick {
            for point in &self.profile_points {
                let screen = rect.min + egui::vec2(point.x * to_screen, point.y * to_screen);
                painter.circle_filled(screen, 4.0, Color32::from_rgb(120, 246, 210));
            }
        }

        if !self.calib_points.is_empty() {
            for point in &self.calib_points {
                let screen = rect.min + egui::vec2(point.x * to_screen, point.y * to_screen);
                painter.circle_filled(screen, 5.0, Color32::from_rgb(125, 236, 255));
            }
            if self.calib_points.len() == 2 {
                let a = self.calib_points[0];
                let b = self.calib_points[1];
                let screen_a = rect.min + egui::vec2(a.x * to_screen, a.y * to_screen);
                let screen_b = rect.min + egui::vec2(b.x * to_screen, b.y * to_screen);
                painter.line_segment(
                    [screen_a, screen_b],
                    Stroke::new(2.0_f32, Color32::from_rgb(125, 236, 255)),
                );
                let distance = (b - a).length();
                let mid = screen_a + (screen_b - screen_a) * 0.5;
                painter.text(
                    mid + egui::vec2(0.0, -18.0),
                    Align2::CENTER_CENTER,
                    format!("{:.0} px", distance),
                    FontId::monospace(12.0),
                    Color32::from_rgb(190, 246, 255),
                );
            }
        }

        let pointer_to_image = |pointer: Pos2| {
            egui::pos2(
                (pointer.x - rect.left()) / to_screen,
                (pointer.y - rect.top()) / to_screen,
            )
        };
        let handle_tolerance = 10.0 / to_screen.max(0.01);
        if response.drag_started() {
            if self.pan_tool || self.roi_tool.is_none() {
                self.panning = true;
                self.zoom_hint = false;
            } else if let Some(pointer) = response.interact_pointer_pos() {
                let point = pointer_to_image(pointer);
                if self.roi_tool == Some(RoiTool::Rect) || self.roi_tool == Some(RoiTool::Ellipse) {
                    self.roi_draft = Some((point, point));
                } else if self.roi_tool.is_none() {
                    let hit = self.selected_roi.and_then(|index| {
                        self.rois.get(index).and_then(|roi| {
                            handle_at(&roi.shape, point, handle_tolerance)
                                .map(|handle| (index, handle))
                        })
                    });
                    let hit = hit.or_else(|| {
                        self.rois
                            .iter()
                            .enumerate()
                            .rev()
                            .find(|(_, roi)| roi_contains(&roi.shape, point))
                            .map(|(index, roi)| {
                                (
                                    index,
                                    handle_at(&roi.shape, point, handle_tolerance)
                                        .unwrap_or(RoiHandle::Move),
                                )
                            })
                    });
                    if let Some((index, handle)) = hit {
                        self.record_roi_state();
                        self.selected_roi = Some(index);
                        self.roi_drag = Some(RoiDrag {
                            index,
                            handle,
                            start: point,
                            shape: self.rois[index].shape.clone(),
                        });
                    }
                }
            }
        }
        if response.dragged() {
            if self.panning {
                self.pan += response.drag_delta();
            } else if let Some(pointer) = response.interact_pointer_pos() {
                let point = pointer_to_image(pointer);
                if let Some(drag) = &self.roi_drag {
                    let dx = point.x - drag.start.x;
                    let dy = point.y - drag.start.y;
                    if let Some(roi) = self.rois.get_mut(drag.index) {
                        roi.shape = transform_shape(
                            &drag.shape,
                            drag.handle,
                            dx,
                            dy,
                            self.original.0,
                            self.original.1,
                        );
                    }
                } else if let Some((a, _)) = self.roi_draft {
                    self.roi_draft = Some((a, point));
                }
            }
        }
        if response.drag_stopped() {
            self.panning = false;
            if let Some(drag) = self.roi_drag.take() {
                self.roi_areas[drag.index] =
                    self.rois[drag.index].area_px(self.original.0, self.original.1);
                self.roi_dirty = true;
            } else if let Some((a, b)) = self.roi_draft.take() {
                if (b - a).length() > 3.0 {
                    let shape = if self.roi_tool == Some(RoiTool::Ellipse) {
                        RoiShape::Ellipse {
                            cx: (a.x + b.x) * 0.5,
                            cy: (a.y + b.y) * 0.5,
                            rx: (b.x - a.x).abs() * 0.5,
                            ry: (b.y - a.y).abs() * 0.5,
                        }
                    } else {
                        RoiShape::Rect {
                            x0: a.x,
                            y0: a.y,
                            x1: b.x,
                            y1: b.y,
                        }
                    };
                    let roi = Roi::unnamed(shape, self.roi_exclude);
                    self.record_roi_state();
                    self.roi_areas
                        .push(roi.area_px(self.original.0, self.original.1));
                    self.rois.push(roi);
                    self.selected_roi = Some(self.rois.len() - 1);
                    self.roi_dirty = true;
                }
            }
        }
        if response.clicked() && !self.pan_tool {
            if let Some(pointer) = response.interact_pointer_pos() {
                let point = pointer_to_image(pointer);
                if self.profile_pick {
                    if self.profile_points.len() >= 2 {
                        self.profile_points.clear();
                    }
                    self.profile_points.push(point);
                    if self.profile_points.len() == 2 {
                        self.profile_pick = false;
                        self.profile_dirty = true;
                    }
                } else if self.calibrating {
                    if self.calib_points.len() >= 2 {
                        self.calib_points.clear();
                    }
                    self.calib_points.push(point);
                } else if self.roi_tool == Some(RoiTool::Freehand) {
                    self.roi_freehand.push(point);
                    if response.double_clicked() && self.roi_freehand.len() >= 3 {
                        let points = std::mem::take(&mut self.roi_freehand);
                        let roi = Roi::unnamed(
                            RoiShape::Polygon(points.iter().map(|p| (p.x, p.y)).collect()),
                            self.roi_exclude,
                        );
                        self.record_roi_state();
                        self.roi_areas
                            .push(roi.area_px(self.original.0, self.original.1));
                        self.rois.push(roi);
                        self.selected_roi = Some(self.rois.len() - 1);
                        self.roi_dirty = true;
                    }
                } else if self.roi_tool.is_none() {
                    self.selected_roi = self
                        .rois
                        .iter()
                        .enumerate()
                        .rev()
                        .find(|(_, roi)| roi_contains(&roi.shape, point))
                        .map(|(index, _)| index);
                    if self.selected_roi.is_none() {
                        self.selected = blob_at(blobs, point);
                    }
                } else {
                    self.selected = blob_at(blobs, point);
                }
            }
        }
    }
}

fn roi_bounds(shape: &RoiShape) -> (f32, f32, f32, f32) {
    match shape {
        RoiShape::Rect { x0, y0, x1, y1 } => (x0.min(*x1), y0.min(*y1), x0.max(*x1), y0.max(*y1)),
        RoiShape::Ellipse { cx, cy, rx, ry } => (cx - rx, cy - ry, cx + rx, cy + ry),
        RoiShape::Polygon(points) => {
            if points.is_empty() {
                return (0.0, 0.0, 0.0, 0.0);
            }
            let mut x0 = f32::INFINITY;
            let mut y0 = f32::INFINITY;
            let mut x1 = f32::NEG_INFINITY;
            let mut y1 = f32::NEG_INFINITY;
            for (x, y) in points {
                x0 = x0.min(*x);
                y0 = y0.min(*y);
                x1 = x1.max(*x);
                y1 = y1.max(*y);
            }
            (x0, y0, x1, y1)
        }
    }
}

fn roi_contains(shape: &RoiShape, point: Pos2) -> bool {
    let (x0, y0, x1, y1) = roi_bounds(shape);
    point.x >= x0 && point.x <= x1 && point.y >= y0 && point.y <= y1
}

fn handle_at(shape: &RoiShape, point: Pos2, tolerance: f32) -> Option<RoiHandle> {
    let (x0, y0, x1, y1) = roi_bounds(shape);
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let handles = [
        (RoiHandle::NorthWest, x0, y0),
        (RoiHandle::North, cx, y0),
        (RoiHandle::NorthEast, x1, y0),
        (RoiHandle::East, x1, cy),
        (RoiHandle::SouthEast, x1, y1),
        (RoiHandle::South, cx, y1),
        (RoiHandle::SouthWest, x0, y1),
        (RoiHandle::West, x0, cy),
    ];
    let mut best = None;
    let mut best_distance = tolerance.max(1.0);
    for (handle, x, y) in handles {
        let distance = ((point.x - x).powi(2) + (point.y - y).powi(2)).sqrt();
        if distance <= best_distance {
            best = Some(handle);
            best_distance = distance;
        }
    }
    if best.is_some() {
        return best;
    }
    if roi_contains(shape, point) {
        Some(RoiHandle::Move)
    } else {
        None
    }
}

fn transform_shape(
    shape: &RoiShape,
    handle: RoiHandle,
    dx: f32,
    dy: f32,
    width: u32,
    height: u32,
) -> RoiShape {
    let (x0, y0, x1, y1) = roi_bounds(shape);
    if handle == RoiHandle::Move {
        let dx = dx.clamp(-x0, width as f32 - x1);
        let dy = dy.clamp(-y0, height as f32 - y1);
        return match shape {
            RoiShape::Rect { .. } => RoiShape::Rect {
                x0: x0 + dx,
                y0: y0 + dy,
                x1: x1 + dx,
                y1: y1 + dy,
            },
            RoiShape::Ellipse { .. } => RoiShape::Ellipse {
                cx: (x0 + x1) * 0.5 + dx,
                cy: (y0 + y1) * 0.5 + dy,
                rx: (x1 - x0) * 0.5,
                ry: (y1 - y0) * 0.5,
            },
            RoiShape::Polygon(points) => {
                RoiShape::Polygon(points.iter().map(|(x, y)| (x + dx, y + dy)).collect())
            }
        };
    }

    let mut nx0 = x0;
    let mut ny0 = y0;
    let mut nx1 = x1;
    let mut ny1 = y1;
    match handle {
        RoiHandle::NorthWest => {
            nx0 += dx;
            ny0 += dy;
        }
        RoiHandle::North => ny0 += dy,
        RoiHandle::NorthEast => {
            nx1 += dx;
            ny0 += dy;
        }
        RoiHandle::East => nx1 += dx,
        RoiHandle::SouthEast => {
            nx1 += dx;
            ny1 += dy;
        }
        RoiHandle::South => ny1 += dy,
        RoiHandle::SouthWest => {
            nx0 += dx;
            ny1 += dy;
        }
        RoiHandle::West => nx0 += dx,
        RoiHandle::Move => unreachable!(),
    }
    nx0 = nx0.clamp(0.0, width as f32);
    nx1 = nx1.clamp(0.0, width as f32);
    ny0 = ny0.clamp(0.0, height as f32);
    ny1 = ny1.clamp(0.0, height as f32);
    if nx1 - nx0 < 4.0 {
        if matches!(
            handle,
            RoiHandle::West | RoiHandle::NorthWest | RoiHandle::SouthWest
        ) {
            nx0 = (nx1 - 4.0).max(0.0);
        } else {
            nx1 = (nx0 + 4.0).min(width as f32);
        }
    }
    if ny1 - ny0 < 4.0 {
        if matches!(
            handle,
            RoiHandle::North | RoiHandle::NorthWest | RoiHandle::NorthEast
        ) {
            ny0 = (ny1 - 4.0).max(0.0);
        } else {
            ny1 = (ny0 + 4.0).min(height as f32);
        }
    }

    match shape {
        RoiShape::Rect { .. } => RoiShape::Rect {
            x0: nx0,
            y0: ny0,
            x1: nx1,
            y1: ny1,
        },
        RoiShape::Ellipse { .. } => RoiShape::Ellipse {
            cx: (nx0 + nx1) * 0.5,
            cy: (ny0 + ny1) * 0.5,
            rx: (nx1 - nx0) * 0.5,
            ry: (ny1 - ny0) * 0.5,
        },
        RoiShape::Polygon(points) => {
            let sx = (nx1 - nx0) / (x1 - x0).max(1.0);
            let sy = (ny1 - ny0) / (y1 - y0).max(1.0);
            RoiShape::Polygon(
                points
                    .iter()
                    .map(|(x, y)| (nx0 + (x - x0) * sx, ny0 + (y - y0) * sy))
                    .collect(),
            )
        }
    }
}

fn draw_roi_handles(painter: &egui::Painter, rect: Rect, shape: &RoiShape, to_screen: f32) {
    let (x0, y0, x1, y1) = roi_bounds(shape);
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    for (x, y) in [
        (x0, y0),
        (cx, y0),
        (x1, y0),
        (x1, cy),
        (x1, y1),
        (cx, y1),
        (x0, y1),
        (x0, cy),
    ] {
        let center = rect.min + egui::vec2(x * to_screen, y * to_screen);
        let square = Rect::from_center_size(center, egui::vec2(7.0, 7.0));
        painter.rect_filled(
            square,
            egui::Rounding::same(1.0),
            Color32::from_rgb(20, 26, 24),
        );
        painter.rect_stroke(
            square,
            egui::Rounding::same(1.0),
            Stroke::new(1.5_f32, Color32::from_rgb(255, 245, 170)),
        );
    }
}

fn draw_roi(
    painter: &egui::Painter,
    rect: Rect,
    shape: &RoiShape,
    to_screen: f32,
    color: Color32,
    selected: bool,
) {
    let stroke = Stroke::new(if selected { 2.4_f32 } else { 1.8_f32 }, color);
    match shape {
        RoiShape::Rect { x0, y0, x1, y1 } => {
            let min = rect.min + egui::vec2(x0.min(*x1) * to_screen, y0.min(*y1) * to_screen);
            let max = rect.min + egui::vec2(x0.max(*x1) * to_screen, y0.max(*y1) * to_screen);
            painter.rect_stroke(
                Rect::from_min_max(min, max),
                egui::Rounding::same(2.0),
                stroke,
            );
        }
        RoiShape::Ellipse { cx, cy, rx, ry } => {
            let center = rect.min + egui::vec2(cx * to_screen, cy * to_screen);
            let ellipse = Rect::from_center_size(
                center,
                egui::vec2(rx * 2.0 * to_screen, ry * 2.0 * to_screen),
            );
            draw_ellipse(painter, ellipse, stroke);
        }
        RoiShape::Polygon(points) => {
            if points.is_empty() {
                return;
            }
            let mut screen: Vec<Pos2> = points
                .iter()
                .map(|(x, y)| rect.min + egui::vec2(x * to_screen, y * to_screen))
                .collect();
            if let Some(first) = screen.first().copied() {
                screen.push(first);
            }
            painter.add(egui::Shape::line(screen, stroke));
        }
    }
}

fn draw_ellipse(painter: &egui::Painter, rect: Rect, stroke: Stroke) {
    let center = rect.center();
    let radius = rect.size() * 0.5;
    let points: Vec<Pos2> = (0..=64)
        .map(|step| {
            let angle = step as f32 / 64.0 * std::f32::consts::TAU;
            center + egui::vec2(angle.cos() * radius.x, angle.sin() * radius.y)
        })
        .collect();
    painter.add(egui::Shape::line(points, stroke));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roi_can_be_moved_and_resized() {
        let rect = RoiShape::Rect {
            x0: 10.0,
            y0: 20.0,
            x1: 40.0,
            y1: 50.0,
        };
        let moved = transform_shape(&rect, RoiHandle::Move, 5.0, -4.0, 100, 100);
        match moved {
            RoiShape::Rect { x0, y0, x1, y1 } => {
                assert_eq!((x0, y0, x1, y1), (15.0, 16.0, 45.0, 46.0));
            }
            _ => panic!("rect expected"),
        }
        let resized = transform_shape(&rect, RoiHandle::SouthEast, 10.0, 10.0, 100, 100);
        match resized {
            RoiShape::Rect { x0, y0, x1, y1 } => {
                assert_eq!((x0, y0, x1, y1), (10.0, 20.0, 50.0, 60.0));
            }
            _ => panic!("rect expected"),
        }
        let ellipse = RoiShape::Ellipse {
            cx: 20.0,
            cy: 20.0,
            rx: 10.0,
            ry: 5.0,
        };
        let resized = transform_shape(&ellipse, RoiHandle::East, 10.0, 0.0, 100, 100);
        match resized {
            RoiShape::Ellipse { cx, rx, .. } => {
                assert_eq!((cx, rx), (25.0, 15.0));
            }
            _ => panic!("ellipse expected"),
        }
    }

    #[test]
    fn selected_roi_handles_are_hit() {
        let rect = RoiShape::Rect {
            x0: 10.0,
            y0: 10.0,
            x1: 50.0,
            y1: 30.0,
        };
        assert_eq!(
            handle_at(&rect, egui::pos2(11.0, 11.0), 4.0),
            Some(RoiHandle::NorthWest)
        );
        assert_eq!(
            handle_at(&rect, egui::pos2(30.0, 20.0), 4.0),
            Some(RoiHandle::Move)
        );
        assert_eq!(handle_at(&rect, egui::pos2(80.0, 80.0), 4.0), None);
    }
}

fn blob_at(blobs: &[Blob], point: Pos2) -> Option<usize> {
    let mut best = None;
    let mut best_distance = f32::INFINITY;
    for blob in blobs {
        let dx = blob.cx - point.x;
        let dy = blob.cy - point.y;
        let distance = (dx * dx + dy * dy).sqrt();
        let radius = (blob.d_eq * 0.5 + 1.0).max(4.0);
        if distance < radius && distance < best_distance {
            best = Some(blob.id);
            best_distance = distance;
        }
    }
    best
}
