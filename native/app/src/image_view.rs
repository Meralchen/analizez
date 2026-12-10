use analizez_core::{AnalysisResult, Blob, CloudStats, Metadata, Qc, Roi, Shape as RoiShape};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, FontId, Frame, Layout, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, TextureHandle, TextureOptions, Ui,
};
use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoiTool {
    Rect,
    Ellipse,
    Freehand,
}

pub struct ImageState {
    pub image: RgbaImage,
    /// Image before flat-field correction, kept so the correction can be undone.
    pub pre_flat: Option<RgbaImage>,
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
}

impl ImageState {
    pub fn factor(&self) -> f32 {
        self.scale_file.unwrap_or(1.0)
    }

    pub fn roi_freehand_clear(&mut self) {
        self.roi_freehand.clear();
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
    ) {
        let stage_bg = Color32::from_rgb(12, 17, 16);
        Frame::none().fill(stage_bg).show(ui, |ui| {
            ui.visuals_mut().override_text_color = Some(Color32::from_rgb(226, 232, 224));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(if blind { "Bild (blind)" } else { &self.name })
                        .strong()
                        .color(Color32::from_rgb(226, 232, 224)),
                );
                ui.label(
                    RichText::new(format!(
                        "{} × {} px · Vorschau {} × {} px",
                        self.original.0,
                        self.original.1,
                        self.image.width(),
                        self.image.height()
                    ))
                    .monospace()
                    .small()
                    .color(Color32::from_rgb(168, 180, 172)),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(format!("{:.0} %", zoom * 100.0)).monospace());
                });
            });
            ui.add_space(6.0);

            let available = ui.available_size();
            let stage_height = (available.y * 0.62).clamp(300.0, 660.0);
            let preview = self.texture.size();
            let fit = ((available.x - 8.0) / preview[0] as f32)
                .min((stage_height - 8.0) / preview[1] as f32)
                .max(0.02);
            let scale = fit * zoom;
            let to_screen = scale * self.preview_scale;
            let size = egui::vec2(
                preview[0] as f32 * scale,
                preview[1] as f32 * scale,
            );

            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ScrollArea::both()
                .id_salt("stage-image")
                .max_height(stage_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (response, painter) = ui.allocate_painter(size, Sense::click_and_drag());
                    let rect = response.rect;
                    painter.image(self.texture.id(), rect, uv, Color32::WHITE);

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
                    }
                    if let Some((a, b)) = self.roi_draft {
                        let min = rect.min + egui::vec2(a.x.min(b.x) * to_screen, a.y.min(b.y) * to_screen);
                        let max = rect.min + egui::vec2(a.x.max(b.x) * to_screen, a.y.max(b.y) * to_screen);
                        let stroke = Stroke::new(1.8_f32, Color32::from_rgb(255, 245, 170));
                        if self.roi_tool == Some(RoiTool::Ellipse) {
                            draw_ellipse(&painter, Rect::from_min_max(min, max), stroke);
                        } else {
                            painter.rect_stroke(Rect::from_min_max(min, max), egui::Rounding::same(2.0), stroke);
                        }
                    }
                    if self.roi_tool == Some(RoiTool::Freehand) && self.roi_freehand.len() > 1 {
                        let points: Vec<Pos2> = self
                            .roi_freehand
                            .iter()
                            .map(|point| rect.min + egui::vec2(point.x * to_screen, point.y * to_screen))
                            .collect();
                        painter.add(egui::Shape::line(points, Stroke::new(1.8_f32, Color32::from_rgb(255, 245, 170))));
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
                            let text = format!(
                                "Nr. {} · Ø {:.2} {}",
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
                    if response.drag_started() {
                        if let Some(pointer) = response.interact_pointer_pos() {
                            if self.roi_tool == Some(RoiTool::Rect)
                                || self.roi_tool == Some(RoiTool::Ellipse)
                            {
                                let point = pointer_to_image(pointer);
                                self.roi_draft = Some((point, point));
                            }
                        }
                    }
                    if response.dragged() {
                        if let (Some(pointer), Some((a, _))) =
                            (response.interact_pointer_pos(), self.roi_draft)
                        {
                            let point = pointer_to_image(pointer);
                            self.roi_draft = Some((a, point));
                        }
                    }
                    if response.drag_stopped() {
                        if let Some((a, b)) = self.roi_draft.take() {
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
                                let roi = Roi {
                                    shape,
                                    exclude: self.roi_exclude,
                                };
                                self.roi_areas
                                    .push(roi.area_px(self.original.0, self.original.1));
                                self.rois.push(roi);
                                self.selected_roi = Some(self.rois.len() - 1);
                                self.roi_dirty = true;
                            }
                        }
                    }
                    if response.clicked() {
                        if let Some(pointer) = response.interact_pointer_pos() {
                            let point = pointer_to_image(pointer);
                            if self.calibrating {
                                if self.calib_points.len() >= 2 {
                                    self.calib_points.clear();
                                }
                                self.calib_points.push(point);
                            } else if self.roi_tool == Some(RoiTool::Freehand) {
                                self.roi_freehand.push(point);
                                if response.double_clicked() && self.roi_freehand.len() >= 3 {
                                    let points = std::mem::take(&mut self.roi_freehand);
                                    let roi = Roi {
                                        shape: RoiShape::Polygon(
                                            points.iter().map(|p| (p.x, p.y)).collect(),
                                        ),
                                        exclude: self.roi_exclude,
                                    };
                                    self.roi_areas
                                        .push(roi.area_px(self.original.0, self.original.1));
                                    self.rois.push(roi);
                                    self.selected_roi = Some(self.rois.len() - 1);
                                    self.roi_dirty = true;
                                }
                            } else {
                                self.selected = blob_at(blobs, point);
                            }
                        }
                    }
                });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(status).small());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.colored_label(Color32::from_rgb(86, 200, 232), "● Wolke");
                    ui.colored_label(Color32::from_rgb(255, 178, 72), "● Kügelchen");
                    ui.colored_label(Color32::from_rgb(255, 190, 90), "● Fläche");
                });
            });
            ui.add_space(6.0);
        });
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
            painter.rect_stroke(Rect::from_min_max(min, max), egui::Rounding::same(2.0), stroke);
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
