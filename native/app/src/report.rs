//! Short PDF report with the control image, settings and key numbers.

use analizez_core::{
    Blob, Channel, Comparison, ImageStats, Lang, MultiComparison, PairedComparison, Params,
    Polarity, Qc, RepeatReport,
};
use image::{Rgb, RgbImage, Rgba, RgbaImage};
use std::io::Write;
use std::path::Path;

#[derive(Clone, Debug, Default)]
pub struct FijiComparison {
    pub name: String,
    pub own_count: usize,
    pub fiji_count: usize,
    pub own_median_d: f32,
    pub fiji_median_d: f32,
    pub own_p10_d: f32,
    pub own_p90_d: f32,
    pub fiji_p10_d: f32,
    pub fiji_p90_d: f32,
    pub own_median_area: f32,
    pub fiji_median_area: f32,
    pub unit: String,
}

#[derive(Default)]
pub struct ReportExtras {
    pub comparison: Option<Comparison>,
    pub multi: Option<MultiComparison>,
    pub paired: Option<PairedComparison>,
    pub group_labels: Vec<String>,
    pub label_a: String,
    pub label_b: String,
    pub repeat: Option<RepeatReport>,
    pub fingerprint: Option<String>,
    /// `(Fläche µm², Schichten, Volumen µm³)`.
    pub volume: Option<(f32, usize, f32)>,
    pub flat_field: bool,
    pub boxplot: Option<RgbaImage>,
    pub app_version: String,
    pub saved_at: String,
    pub image_path: String,
    pub image_checksum: String,
    pub threshold_method: String,
    pub fill_holes: bool,
    pub roi_count: usize,
    pub coloc: Option<analizez_core::ColocResult>,
    /// Counts after the human review. `None` means the report was made without
    /// a review layer (legacy callers and tests).
    pub review: Option<analizez_core::ReviewSummary>,
    pub q1_a: f32,
    pub q3_a: f32,
    pub q1_b: f32,
    pub q3_b: f32,
    /// Values from the loaded Fiji CSV on the same image.
    pub fiji: Option<FijiComparison>,
    /// The blur warning belongs in the report, not only on screen.
    pub sharpness_warning: Option<String>,
    /// Selected threshold, Otsu suggestion and Triangle suggestion.
    pub threshold_values: Option<(f32, f32, f32)>,
    /// Reasons of open review candidates, with their counts.
    pub review_reasons: Vec<(String, usize)>,
}

pub fn pdf(
    path: &Path,
    image_name: &str,
    image: &RgbaImage,
    blobs: &[Blob],
    stats: &ImageStats,
    params: &Params,
    factor: f32,
    qc: Option<&Qc>,
    methods: &str,
    lang: Lang,
    extras: &ReportExtras,
) -> Result<(), String> {
    macro_rules! lf {
        ($de:literal, $en:literal $(, $arg:expr)*) => {
            if lang == Lang::De {
                format!($de $(, $arg)*)
            } else {
                format!($en $(, $arg)*)
            }
        };
    }
    let overlay = overlay(image, blobs);
    let scaled = fit(&overlay, 1000, 700);
    let (width, height) = scaled.dimensions();
    let mut jpeg = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 88);
    encoder
        .encode_image(&image::DynamicImage::ImageRgb8(scaled))
        .map_err(|error| format!("JPEG für PDF fehlgeschlagen: {error}"))?;
    let boxplot_jpeg = match &extras.boxplot {
        Some(boxplot) => {
            let scaled = fit_rgba(boxplot, 900, 560);
            let (bw, bh) = scaled.dimensions();
            let mut jpeg = Vec::new();
            let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 88);
            encoder
                .encode_image(&image::DynamicImage::ImageRgba8(scaled))
                .map_err(|error| format!("Boxplot für PDF fehlgeschlagen: {error}"))?;
            Some((jpeg, bw, bh))
        }
        None => None,
    };

    let mut lines: Vec<String> = Vec::new();
    lines.push(
        lf!(
            "analizez – Auswertungsbericht",
            "analizez – Evaluation report"
        )
        .to_string(),
    );
    lines.push(lf!("Bild: {image_name}", "Image: {image_name}"));
    lines.push(lf!(
        "Bildgröße: {} × {} px",
        "Image size: {} × {} px",
        image.width(),
        image.height()
    ));
    if !extras.app_version.is_empty() {
        lines.push(lf!(
            "Version: Alpha v{} | Datum: {}",
            "Version: Alpha v{} | date: {}",
            extras.app_version,
            extras.saved_at
        ));
    }
    if !extras.image_path.is_empty() {
        lines.push(lf!("Datei: {}", "File: {}", extras.image_path));
        lines.push(lf!("Prüfsumme: {}", "Checksum: {}", extras.image_checksum));
    }
    lines.push(lf!(
        "Schwellenverfahren: {} | Löcher füllen: {} | ROIs: {}",
        "Threshold method: {} | fill holes: {} | ROIs: {}",
        extras.threshold_method,
        if extras.fill_holes { "ja" } else { "nein" },
        extras.roi_count
    ));
    if let Some(coloc) = &extras.coloc {
        lines.push(lf!(
            "Kolokalisation: Pearson {:.3} | M1 {:.3} | M2 {:.3} | Overlap {:.3} | Costes p {:.4} ({} Tests, Seed {})",
            "Colocalization: Pearson {:.3} | M1 {:.3} | M2 {:.3} | overlap {:.3} | Costes p {:.4} ({} tests, seed {})",
            coloc.pearson,
            coloc.manders_m1,
            coloc.manders_m2,
            coloc.overlap,
            coloc.costes_p,
            coloc.permutations,
            coloc.seed
        ));
    }
    if factor != 1.0 {
        lines.push(lf!(
            "Maßstab: {:.5} µm pro Analyse-Pixel",
            "Scale: {:.5} µm per analysis pixel",
            factor
        ));
    } else {
        lines.push(
            lf!(
                "WARNUNG: Kein Maßstab in der Datei. Alle Längenwerte sind Pixel. Dichte, Volumen und µm-Angaben sind nicht berechenbar.",
                "WARNING: The file has no scale. All lengths are pixels. Density, volume and µm values cannot be calculated."
            )
            .to_string(),
        );
        lines.push(String::new());
    }
    lines.push(lf!(
        "Schwelle: {} Offset | Polarität: {} | Kanal: {}",
        "Threshold: {} offset | polarity: {} | channel: {}",
        params.threshold_offset,
        crate::text::t(polarity_label(&params.polarity)),
        crate::text::t(channel_label(&params.channel))
    ));
    lines.push(lf!(
        "Filter: min Ø {:.1} px, max Ø {:.1} px, Rundheit {:.2}, Solidität {:.2}",
        "Filter: min Ø {:.1} px, max Ø {:.1} px, roundness {:.2}, solidity {:.2}",
        params.min_d,
        params.max_d,
        params.min_round,
        params.min_solidity
    ));
    lines.push(lf!(
        "Hintergrundabzug: {} | Trennschärfe: {:.2}",
        "Background correction: {} | split sensitivity: {:.2}",
        if params.flatten { "ja" } else { "nein" },
        params.split_sensitivity.clamp(0.0, 1.0)
    ));
    if let Some((selected, otsu, triangle)) = extras.threshold_values {
        lines.push(lf!(
            "Schwellenwerte: gewählt {:.0} | Vorschlag Otsu {:.0} | Triangle {:.0}",
            "Threshold values: selected {:.0} | Otsu proposal {:.0} | Triangle {:.0}",
            selected,
            otsu,
            triangle
        ));
    }
    if let Some(warning) = &extras.sharpness_warning {
        lines.push(lf!("Schärfewarnung: {}", "Sharpness warning: {}", warning));
    }
    lines.push(String::new());
    lines.push(lf!("Objekte: {}", "Objects: {}", stats.count));
    if let Some(review) = extras.review {
        lines.push(lf!(
            "Prüfung: sicher {} | bestätigt {} | aussortiert {} | offen {} | endgültig {}",
            "Review: sure {} | confirmed {} | rejected {} | open {} | final {}",
            review.sure,
            review.confirmed,
            review.rejected,
            review.open,
            review.final_count()
        ));
    }
    lines.push(lf!(
        "Durchmesser: Mittel {:.2} | Median {:.2} | SD {:.2} | CV {:.1} %",
        "Diameter: mean {:.2} | median {:.2} | SD {:.2} | CV {:.1} %",
        stats.mean_d * factor,
        stats.median_d * factor,
        stats.sd_d * factor,
        stats.cv_percent
    ));
    lines.push(lf!(
        "D10 {:.2} | D50 {:.2} | D90 {:.2}",
        "D10 {:.2} | D50 {:.2} | D90 {:.2}",
        stats.d10 * factor,
        stats.d50 * factor,
        stats.d90 * factor
    ));
    lines.push(lf!(
        "Bedeckung: {:.2} % | Dichte: {:.1} pro mm²",
        "Coverage: {:.2} % | density: {:.1} per mm²",
        stats.coverage_percent,
        stats.density_per_mm2
    ));
    if !extras.review_reasons.is_empty() {
        let reasons = extras
            .review_reasons
            .iter()
            .map(|(label, count)| format!("{label} {count}"))
            .collect::<Vec<_>>()
            .join(" | ");
        lines.push(lf!(
            "Offene Prüfgründe: {}",
            "Open review reasons: {}",
            reasons
        ));
    }
    if let Some(fiji) = &extras.fiji {
        let unit = &fiji.unit;
        lines.push(lf!(
            "Fiji-Abgleich ({}): Objekte analizez {} / Fiji {} | D_eq Median {:.2} / {:.2} {} | D10–D90 {:.2}–{:.2} / {:.2}–{:.2} {} | Fläche Median {:.1} / {:.1} {}²",
            "Fiji comparison ({}): objects analizez {} / Fiji {} | D_eq median {:.2} / {:.2} {} | D10–D90 {:.2}–{:.2} / {:.2}–{:.2} {} | area median {:.1} / {:.1} {}²",
            fiji.name,
            fiji.own_count,
            fiji.fiji_count,
            fiji.own_median_d,
            fiji.fiji_median_d,
            unit,
            fiji.own_p10_d,
            fiji.own_p90_d,
            fiji.fiji_p10_d,
            fiji.fiji_p90_d,
            unit,
            fiji.own_median_area,
            fiji.fiji_median_area,
            unit
        ));
        lines.push(lf!(
            "Hinweis: Das Fiji-Makro liefert Segmente, keine Tropfen. Die Zahlen sind ein Differenzbericht, keine Übereinstimmungsbescheinigung.",
            "Note: the Fiji macro returns segments, not droplets. The numbers are a difference report, not a certificate of agreement."
        ));
    }
    if let Some(qc) = qc {
        let warnings = if qc.flags.is_empty() {
            lf!("keine Warnung", "no warning").to_string()
        } else {
            qc.flags
                .iter()
                .map(|flag| analizez_core::i18n::qc_flag(lang, flag))
                .collect::<Vec<_>>()
                .join(", ")
        };
        lines.push(lf!(
            "QC: {} | Fokus {:.0} | gesättigt {:.1} % | Randobjekte {} | {}",
            "QC: {} | focus {:.0} | saturated {:.1} % | edge objects {} | {}",
            qc.grade_label_lang(lang),
            qc.focus,
            qc.saturated_percent,
            qc.border_objects,
            warnings
        ));
    }
    if extras.flat_field {
        lines.push(
            lf!(
                "Flat-Field: Hintergrundausgleich vor der Messung angewendet.",
                "Flat-field: background correction applied before measurement."
            )
            .to_string(),
        );
    }
    if let Some((area, slices, volume)) = extras.volume {
        let thickness = if area > 0.0 {
            volume / (area * slices as f32)
        } else {
            0.0
        };
        lines.push(lf!(
            "Volumen: Fläche {:.1} µm² × {} Schichten × {:.2} µm = {:.1} µm³",
            "Volume: area {:.1} µm² × {} slices × {:.2} µm = {:.1} µm³",
            area,
            slices,
            thickness,
            volume
        ));
    }
    if let Some(repeat) = &extras.repeat {
        lines.push(lf!(
            "Wiederholung: {} / {} Objekte | max. Verschiebung {:.3} px | {}",
            "Repeat: {} / {} objects | max. shift {:.3} px | {}",
            repeat.count_a,
            repeat.count_b,
            repeat.max_center_shift,
            if repeat.identical {
                lf!("identisch", "identical")
            } else {
                lf!("abweichend", "different")
            }
        ));
        if let Some(fingerprint) = &extras.fingerprint {
            lines.push(lf!("Prüfsumme: {fingerprint}", "Checksum: {fingerprint}"));
        }
    }
    if let Some(comparison) = &extras.comparison {
        lines.push(lf!(
            "Gruppe {}: n={} Median {:.2} | Gruppe {}: n={} Median {:.2}",
            "Group {}: n={} median {:.2} | group {}: n={} median {:.2}",
            extras.label_a,
            comparison.a.n,
            comparison.a.median * factor,
            extras.label_b,
            comparison.b.n,
            comparison.b.median * factor
        ));
        lines.push(lf!(
            "Vergleich: Cohen d {:.2} | Mann-Whitney p {:.4} | Welch p {:.4}",
            "Comparison: Cohen d {:.2} | Mann-Whitney p {:.4} | Welch p {:.4}",
            comparison.cohen_d,
            comparison.mann_whitney_p,
            comparison.welch_p
        ));
    }
    if let Some(multi) = &extras.multi {
        for (index, group) in multi.groups.iter().enumerate() {
            let label = extras
                .group_labels
                .get(index)
                .map(String::as_str)
                .unwrap_or("?");
            lines.push(lf!(
                "Gruppe {label}: n={} | Mittel {:.2} | Median {:.2} | SD {:.2}",
                "Group {label}: n={} | mean {:.2} | median {:.2} | SD {:.2}",
                group.n,
                group.mean,
                group.median,
                group.sd
            ));
        }
        lines.push(lf!(
            "Kruskal-Wallis: H {:.3} | df {} | p {:.4}",
            "Kruskal-Wallis: H {:.3} | df {} | p {:.4}",
            multi.kruskal_h,
            multi.kruskal_df,
            multi.kruskal_p
        ));
        for pair in &multi.pairs {
            let a = extras
                .group_labels
                .get(pair.a)
                .map(String::as_str)
                .unwrap_or("?");
            let b = extras
                .group_labels
                .get(pair.b)
                .map(String::as_str)
                .unwrap_or("?");
            lines.push(lf!(
                "Paar {}-{}: z {:.2} | p roh {:.4} | p Holm {:.4} | signifikant: {}",
                "Pair {}-{}: z {:.2} | raw p {:.4} | Holm p {:.4} | significant: {}",
                a,
                b,
                pair.z,
                pair.p_raw,
                pair.p_adjusted,
                if pair.significant {
                    lf!("ja", "yes")
                } else {
                    lf!("nein", "no")
                }
            ));
        }
        if let Some(warning) = &multi.warning {
            lines.push(lf!(
                "Hinweis: {}",
                "Note: {}",
                stats_warning_text(lang, warning)
            ));
        }
    }
    if let Some(paired) = &extras.paired {
        lines.push(lf!(
            "Gepaart: n={} | Mittel A {:.2} | Mittel B {:.2} | Differenz {:.2} ± {:.2}",
            "Paired: n={} | mean A {:.2} | mean B {:.2} | difference {:.2} ± {:.2}",
            paired.n,
            paired.mean_a,
            paired.mean_b,
            paired.mean_diff,
            paired.sd_diff
        ));
        lines.push(lf!(
            "Gepaarter t-Test: t {:.3} | p {:.4} | Wilcoxon W {:.1} | p {:.4}",
            "Paired t-test: t {:.3} | p {:.4} | Wilcoxon W {:.1} | p {:.4}",
            paired.t,
            paired.p,
            paired.wilcoxon_w,
            paired.wilcoxon_p
        ));
        if let Some(warning) = &paired.warning {
            lines.push(lf!(
                "Hinweis: {}",
                "Note: {}",
                stats_warning_text(lang, warning)
            ));
        }
    }
    lines.push(String::new());
    lines.push(lf!("Methoden", "Methods").to_string());
    for chunk in wrap(methods, 92) {
        lines.push(chunk);
    }
    lines.push(String::new());
    lines.push(
        lf!(
            "Das Programm misst Kandidaten. Es stellt keine biologische oder medizinische",
            "The program measures candidates. It makes no biological or medical"
        )
        .to_string(),
    );
    lines.push(
        lf!(
            "Diagnose. Die Erkennung muss am Kontrollbild geprüft werden.",
            "diagnosis. The detection must be checked on a control image."
        )
        .to_string(),
    );

    let mut content = String::new();
    content.push_str("q\n");
    let draw_w = 500.0f32;
    let draw_h = draw_w * height as f32 / width as f32;
    let image_y = 380.0 - draw_h.min(300.0) + 20.0;
    let shown_h = draw_h.min(300.0);
    let shown_w = shown_h * width as f32 / height as f32;
    let image_x = (595.0 - shown_w) / 2.0;
    content.push_str(&format!(
        "{:.2} 0 0 {:.2} {:.2} {:.2} cm\n/Im1 Do\nQ\n",
        shown_w,
        shown_h,
        image_x,
        image_y.max(40.0)
    ));

    let mut y = 810.0;
    for line in &lines {
        if line.is_empty() {
            y -= 8.0;
            continue;
        }
        content.push_str(&format!(
            "BT /F1 10 Tf 1 0 0 1 47 {:.2} Tm ({}) Tj ET\n",
            y,
            escape(line)
        ));
        y -= 14.0;
    }

    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        if boxplot_jpeg.is_some() {
            b"<< /Type /Pages /Kids [3 0 R 7 0 R] /Count 2 >>".to_vec()
        } else {
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec()
        },
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> /XObject << /Im1 6 0 R >> >> /Contents 4 0 R >>".to_vec(),
        {
            let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
            stream.extend_from_slice(content.as_bytes());
            stream.extend_from_slice(b"endstream");
            stream
        },
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
        {
            let mut image_obj = format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                width,
                height,
                jpeg.len()
            )
            .into_bytes();
            image_obj.extend_from_slice(&jpeg);
            image_obj.extend_from_slice(b"\nendstream");
            image_obj
        },
    ];
    if let Some((boxplot, bw, bh)) = boxplot_jpeg {
        let mut content2 = String::from("q\n");
        let draw_w = 500.0f32;
        let draw_h = (draw_w * bh as f32 / bw as f32).min(470.0);
        let shown_w = draw_h * bw as f32 / bh as f32;
        let image_x = (595.0 - shown_w) / 2.0;
        content2.push_str(&format!(
            "{:.2} 0 0 {:.2} {:.2} 230 cm\n/Im2 Do\nQ\n",
            shown_w, draw_h, image_x
        ));
        content2.push_str(&format!(
            "BT /F1 11 Tf 1 0 0 1 47 780 Tm ({}) Tj ET\n",
            escape(&lf!("Statistik und Boxplot", "Statistics and box plot"))
        ));
        let mut y2 = 758.0;
        let mut stat_lines = Vec::new();
        if let Some(comparison) = &extras.comparison {
            stat_lines.push(lf!(
                "{}: n={}, Median {:.2}, IQR {:.2} bis {:.2}, 95-%-CI {:.2} bis {:.2}",
                "{}: n={}, median {:.2}, IQR {:.2} to {:.2}, 95% CI {:.2} to {:.2}",
                extras.label_a,
                comparison.a.n,
                comparison.a.median * factor,
                extras.q1_a * factor,
                extras.q3_a * factor,
                comparison.a.ci_low * factor,
                comparison.a.ci_high * factor
            ));
            stat_lines.push(lf!(
                "{}: n={}, Median {:.2}, IQR {:.2} bis {:.2}, 95-%-CI {:.2} bis {:.2}",
                "{}: n={}, median {:.2}, IQR {:.2} to {:.2}, 95% CI {:.2} to {:.2}",
                extras.label_b,
                comparison.b.n,
                comparison.b.median * factor,
                extras.q1_b * factor,
                extras.q3_b * factor,
                comparison.b.ci_low * factor,
                comparison.b.ci_high * factor
            ));
            stat_lines.push(lf!(
                "Cohen d {:.2} | Mann-Whitney p {:.4} | Welch p {:.4}",
                "Cohen d {:.2} | Mann-Whitney p {:.4} | Welch p {:.4}",
                comparison.cohen_d,
                comparison.mann_whitney_p,
                comparison.welch_p
            ));
        } else {
            stat_lines.push(
                lf!("Kein Gruppenvergleich gesetzt.", "No group comparison set.").to_string(),
            );
        }
        if let Some(multi) = &extras.multi {
            for (index, group) in multi.groups.iter().enumerate() {
                let label = extras
                    .group_labels
                    .get(index)
                    .map(String::as_str)
                    .unwrap_or("?");
                stat_lines.push(format!(
                    "{label}: n={} · Median {:.2} · 95-%-CI {:.2}–{:.2}",
                    group.n, group.median, group.ci_low, group.ci_high
                ));
            }
            stat_lines.push(lf!(
                "Kruskal-Wallis H {:.3} · df {} · p {:.4}",
                "Kruskal-Wallis H {:.3} · df {} · p {:.4}",
                multi.kruskal_h,
                multi.kruskal_df,
                multi.kruskal_p
            ));
            for pair in &multi.pairs {
                let a = extras
                    .group_labels
                    .get(pair.a)
                    .map(String::as_str)
                    .unwrap_or("?");
                let b = extras
                    .group_labels
                    .get(pair.b)
                    .map(String::as_str)
                    .unwrap_or("?");
                stat_lines.push(lf!(
                    "{a}-{b}: p roh {:.4} · p Holm {:.4}",
                    "{a}-{b}: raw p {:.4} · Holm p {:.4}",
                    pair.p_raw,
                    pair.p_adjusted
                ));
            }
        }
        if let Some(paired) = &extras.paired {
            stat_lines.push(lf!(
                "Gepaart n={} · t {:.3} · p {:.4} · Wilcoxon p {:.4}",
                "Paired n={} · t {:.3} · p {:.4} · Wilcoxon p {:.4}",
                paired.n,
                paired.t,
                paired.p,
                paired.wilcoxon_p
            ));
        }
        stat_lines.push(
            lf!(
                "Box: Median und Quartile, Whisker bis 1,5×IQR, Punkte sind Ausreißer.",
                "Box: median and quartiles, whiskers to 1.5×IQR, dots are outliers."
            )
            .to_string(),
        );
        for line in stat_lines {
            content2.push_str(&format!(
                "BT /F1 9 Tf 1 0 0 1 47 {:.2} Tm ({}) Tj ET\n",
                y2,
                escape(&line)
            ));
            y2 -= 13.0;
        }
        objects.push(b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> /XObject << /Im2 9 0 R >> >> /Contents 8 0 R >>".to_vec());
        objects.push({
            let mut stream = format!("<< /Length {} >>\nstream\n", content2.len()).into_bytes();
            stream.extend_from_slice(content2.as_bytes());
            stream.extend_from_slice(b"endstream");
            stream
        });
        objects.push({
            let mut image_obj = format!(
                "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
                bw,
                bh,
                boxplot.len()
            )
            .into_bytes();
            image_obj.extend_from_slice(&boxplot);
            image_obj.extend_from_slice(b"\nendstream");
            image_obj
        });
    }

    let mut out = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        writeln!(out, "{} 0 obj", index + 1).map_err(|error| error.to_string())?;
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    writeln!(out, "xref\n0 {}\n0000000000 65535 f ", objects.len() + 1)
        .map_err(|error| error.to_string())?;
    for offset in &offsets {
        writeln!(out, "{:010} 00000 n ", offset).map_err(|error| error.to_string())?;
    }
    writeln!(
        out,
        "trailer << /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF",
        objects.len() + 1,
        xref
    )
    .map_err(|error| error.to_string())?;

    std::fs::write(path, out).map_err(|error| format!("PDF schreiben fehlgeschlagen: {error}"))
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.len() + word.len() + 1 > width {
            lines.push(current);
            current = String::new();
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn overlay(image: &RgbaImage, blobs: &[Blob]) -> RgbImage {
    let mut out = image.clone();
    for blob in blobs {
        draw_circle(
            &mut out,
            blob.cx,
            blob.cy,
            (blob.d_eq * 0.5).max(2.0),
            Rgba([255, 178, 72, 255]),
        );
    }
    let mut rgb = RgbImage::new(out.width(), out.height());
    for (x, y, pixel) in out.enumerate_pixels() {
        rgb.put_pixel(x, y, Rgb([pixel[0], pixel[1], pixel[2]]));
    }
    rgb
}

fn fit(image: &RgbImage, max_w: u32, max_h: u32) -> RgbImage {
    let scale = (max_w as f32 / image.width() as f32)
        .min(max_h as f32 / image.height() as f32)
        .min(1.0);
    if scale >= 1.0 {
        return image.clone();
    }
    image::imageops::resize(
        image,
        (image.width() as f32 * scale) as u32,
        (image.height() as f32 * scale) as u32,
        image::imageops::FilterType::Triangle,
    )
}

fn fit_rgba(image: &RgbaImage, max_w: u32, max_h: u32) -> RgbaImage {
    let scale = (max_w as f32 / image.width() as f32)
        .min(max_h as f32 / image.height() as f32)
        .min(1.0);
    if scale >= 1.0 {
        return image.clone();
    }
    image::imageops::resize(
        image,
        (image.width() as f32 * scale) as u32,
        (image.height() as f32 * scale) as u32,
        image::imageops::FilterType::Triangle,
    )
}

fn draw_circle(image: &mut RgbaImage, cx: f32, cy: f32, radius: f32, color: Rgba<u8>) {
    let steps = ((radius * 8.0) as usize).max(48);
    let width = image.width() as i32;
    let height = image.height() as i32;
    for step in 0..steps {
        let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
        for offset in 0..2 {
            let r = radius - offset as f32;
            let x = (cx + r * angle.cos()).round() as i32;
            let y = (cy + r * angle.sin()).round() as i32;
            if x >= 0 && y >= 0 && x < width && y < height {
                image.put_pixel(x as u32, y as u32, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_second_page_with_the_boxplot() {
        let image = RgbaImage::from_pixel(20, 20, Rgba([250, 250, 250, 255]));
        let stats = ImageStats::default();
        let boxplot = analizez_core::boxplot_image(&[1.0, 2.0, 3.0], &[2.0, 3.0, 4.0], "A", "B")
            .expect("boxplot");
        let extras = ReportExtras {
            comparison: Some(analizez_core::compare_groups(
                &[1.0, 2.0, 3.0],
                &[2.0, 3.0, 4.0],
            )),
            label_a: "A".to_string(),
            label_b: "B".to_string(),
            boxplot: Some(boxplot),
            volume: Some((100.0, 3, 150.0)),
            ..Default::default()
        };
        let path =
            std::env::temp_dir().join(format!("analizez-report-box-{}.pdf", std::process::id()));
        pdf(
            &path,
            "test.png",
            &image,
            &[],
            &stats,
            &Params::default(),
            1.0,
            None,
            "Testmethoden.",
            Lang::De,
            &extras,
        )
        .expect("pdf");
        let data = std::fs::read(&path).expect("read pdf");
        assert!(data.windows(8).any(|window| window == b"/Count 2"));
        assert!(data.windows(11).any(|window| window == b"Statistik u"));
        assert!(data.windows(4).any(|window| window == b"/Im2"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn report_contains_fiji_comparison_thresholds_and_sharpness_warning() {
        let image = RgbaImage::from_pixel(20, 20, Rgba([250, 250, 250, 255]));
        let stats = ImageStats::default();
        let extras = ReportExtras {
            fiji: Some(FijiComparison {
                name: "Fiji-Lauf".to_string(),
                own_count: 95,
                fiji_count: 712,
                own_median_d: 6.1,
                fiji_median_d: 5.17,
                own_p10_d: 4.0,
                own_p90_d: 9.0,
                fiji_p10_d: 3.0,
                fiji_p90_d: 8.0,
                own_median_area: 30.0,
                fiji_median_area: 24.0,
                unit: "px".to_string(),
            }),
            sharpness_warning: Some("Blurred test image".to_string()),
            threshold_values: Some((57.0, 57.0, 125.0)),
            review_reasons: vec![("Rand".to_string(), 2)],
            ..Default::default()
        };
        let path = std::env::temp_dir()
            .join(format!("analizez-report-fiji-{}.pdf", std::process::id()));
        pdf(
            &path,
            "test.png",
            &image,
            &[],
            &stats,
            &Params::default(),
            1.0,
            None,
            "Testmethoden.",
            Lang::De,
            &extras,
        )
        .expect("pdf");
        let data = std::fs::read(&path).expect("read pdf");
        assert!(data.windows(13).any(|window| window == b"Fiji-Abgleich"));
        assert!(data.windows(14).any(|window| window == b"Schwellenwerte"));
        assert!(data.windows(18).any(|window| window == b"Blurred test image"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn report_contains_kruskal_wallis_and_paired_results() {
        let image = RgbaImage::from_pixel(20, 20, Rgba([250, 250, 250, 255]));
        let stats = ImageStats::default();
        let multi = analizez_core::stats::kruskal_wallis(&[
            vec![1.0, 2.0, 3.0],
            vec![4.0, 5.0, 6.0],
            vec![7.0, 8.0, 9.0],
        ]);
        let paired = analizez_core::stats::paired(&[1.0, 2.0, 3.0], &[2.0, 3.0, 4.0]);
        let extras = ReportExtras {
            multi: Some(multi),
            paired: Some(paired),
            group_labels: vec!["A".to_string(), "B".to_string(), "C".to_string()],
            ..Default::default()
        };
        let path =
            std::env::temp_dir().join(format!("analizez-report-stats-{}.pdf", std::process::id()));
        pdf(
            &path,
            "test.png",
            &image,
            &[],
            &stats,
            &Params::default(),
            1.0,
            None,
            "Testmethoden.",
            Lang::De,
            &extras,
        )
        .expect("pdf");
        let data = std::fs::read(&path).expect("read pdf");
        assert!(data.windows(14).any(|window| window == b"Kruskal-Wallis"));
        assert!(data.windows(7).any(|window| window == b"Gepaart"));
        assert!(data.windows(8).any(|window| window == b"Paar A-B"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn english_report_has_english_headings_and_methods() {
        let image = RgbaImage::from_pixel(20, 20, Rgba([250, 250, 250, 255]));
        let stats = ImageStats::default();
        let path =
            std::env::temp_dir().join(format!("analizez-report-en-{}.pdf", std::process::id()));
        pdf(
            &path,
            "test.png",
            &image,
            &[],
            &stats,
            &Params::default(),
            1.0,
            None,
            "The images were analysed with analizez.",
            Lang::En,
            &ReportExtras::default(),
        )
        .expect("pdf");
        let data = std::fs::read(&path).expect("read pdf");
        assert!(data
            .windows(17)
            .any(|window| window == b"Evaluation report"));
        assert!(data.windows(7).any(|window| window == b"Methods"));
        assert!(!data
            .windows(18)
            .any(|window| window == b"Auswertungsbericht"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn writes_a_valid_pdf_header() {
        let image = RgbaImage::from_pixel(20, 20, Rgba([250, 250, 250, 255]));
        let stats = ImageStats::default();
        let path = std::env::temp_dir().join(format!("analizez-report-{}.pdf", std::process::id()));
        pdf(
            &path,
            "test.png",
            &image,
            &[],
            &stats,
            &Params::default(),
            1.0,
            None,
            "Testmethoden.",
            Lang::De,
            &ReportExtras::default(),
        )
        .expect("pdf");
        let data = std::fs::read(&path).expect("read pdf");
        assert!(data.starts_with(b"%PDF-1.4"));
        assert!(data.ends_with(b"%%EOF\n"));
        assert!(data.windows(4).any(|window| window == b"xref"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn missing_scale_is_a_warning_in_the_report() {
        let image = RgbaImage::from_pixel(20, 20, Rgba([250, 250, 250, 255]));
        let stats = ImageStats::default();
        let path =
            std::env::temp_dir().join(format!("analizez-report-noscale-{}.pdf", std::process::id()));
        pdf(
            &path,
            "test.png",
            &image,
            &[],
            &stats,
            &Params::default(),
            1.0,
            None,
            "Testmethoden.",
            Lang::De,
            &ReportExtras::default(),
        )
        .expect("pdf");
        let data = std::fs::read(&path).expect("read pdf");
        assert!(data.windows(7).any(|window| window == b"WARNUNG"));
        assert!(data.windows(5).any(|window| window == b"Pixel"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn escape_writes_winansi_octal_instead_of_utf8() {
        let encoded = escape("Größe 15 µm – ±");
        assert!(encoded.is_ascii(), "PDF text stream must stay ASCII");
        assert!(encoded.contains("\\337e"), "{encoded}");
        assert!(encoded.contains("15 \\265m"), "{encoded}");
        assert!(encoded.contains("\\226"), "{encoded}");
        assert!(encoded.contains("\\261"), "{encoded}");
        assert_eq!(escape("a(b)c\\d"), "a\\(b\\)c\\\\d");
    }
}

fn polarity_label(value: &Polarity) -> &'static str {
    match value {
        Polarity::Auto => "Automatisch",
        Polarity::Dark => "Dunkle Kügelchen auf hell",
        Polarity::Bright => "Helle Kügelchen auf dunkel",
    }
}

fn stats_warning_text(lang: Lang, text: &str) -> String {
    match text {
        "Mindestens zwei Gruppen sind nötig." => {
            if lang == Lang::De {
                text.to_string()
            } else {
                "At least two groups are needed.".to_string()
            }
        }
        "Mindestens eine Gruppe hat weniger als zwei Werte. Der Test braucht mindestens zwei Werte pro Gruppe." => {
            if lang == Lang::De {
                text.to_string()
            } else {
                "At least one group has fewer than two values. The test needs at least two values per group.".to_string()
            }
        }
        "Keine vollständigen Wertepaare gefunden." => {
            if lang == Lang::De {
                text.to_string()
            } else {
                "No complete pairs found.".to_string()
            }
        }
        "Weniger als sechs Paare: Der Test ist wenig aussagekräftig. Die p-Werte sind unsicher." => {
            if lang == Lang::De {
                text.to_string()
            } else {
                "Fewer than six pairs: the test has little power. The p-values are uncertain.".to_string()
            }
        }
        other => other.to_string(),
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

fn escape(text: &str) -> String {
    let mut out = String::new();
    for character in text.chars() {
        match character {
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\\' => out.push_str("\\\\"),
            '→' => out.push('>'),
            // The PDF text stream is written as bytes, not UTF-8. Emit
            // non-ASCII characters as octal escapes for WinAnsiEncoding.
            '–' => out.push_str("\\226"),
            character if character.is_ascii() => out.push(character),
            character if (character as u32) <= 0xFF => {
                out.push_str(&format!("\\{:03o}", character as u32));
            }
            _ => out.push('?'),
        }
    }
    out
}
