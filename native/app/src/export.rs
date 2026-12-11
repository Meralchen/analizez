use analizez_core::{Blob, ImageStats, MultiComparison, PairedComparison, ReviewState};
use image::{Rgba, RgbaImage};
use std::path::Path;

pub fn csv(
    path: &Path,
    blobs: &[Blob],
    factor: f32,
    unit: &str,
    group_name: &str,
    states: &[ReviewState],
    reasons: &[Vec<String>],
    times: &[Option<u64>],
) -> Result<(), String> {
    let en = crate::text::lang() == crate::text::Lang::En;
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str(if en {
        "No;X;Y;Diameter;Feret_min;Feret_max;Perimeter;Area;Roundness;Solidity;Aspect;Mean;Maximum;Integrated;Group;Cluster;Estimated;Neighbor_contact;Uncertainty;Unit;Review;Review_time\r\n"
    } else {
        "Nr;X;Y;Durchmesser;Feret_min;Feret_max;Umfang;Flaeche;Rundheit;Soliditaet;Seitenverhaeltnis;Mittelwert;Maximum;Integriert;Gruppe;Cluster;Schaetzung;Nachbarkontakt;Unsicherheit;Einheit;Pruefung;Pruefzeit\r\n"
    });
    for blob in blobs {
        let roundness = if blob.estimated {
            String::new()
        } else {
            fmt_num(blob.roundness, 3)
        };
        let solidity = if blob.estimated {
            String::new()
        } else {
            fmt_num(blob.solidity, 3)
        };
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
            blob.id,
            fmt_num(blob.cx * factor, 3),
            fmt_num(blob.cy * factor, 3),
            fmt_num(blob.d_eq * factor, 3),
            fmt_num(blob.feret_min * factor, 3),
            fmt_num(blob.feret_max * factor, 3),
            fmt_num(blob.perimeter * factor, 3),
            fmt_num(blob.area * factor * factor, 1),
            roundness,
            solidity,
            fmt_num(blob.aspect, 3),
            fmt_num(blob.mean_intensity, 2),
            fmt_num(blob.max_intensity, 2),
            fmt_num(blob.integrated_intensity, 1),
            csv_text(group_name),
            blob.group,
            if blob.estimated { 1 } else { 0 },
            if blob.neighbor_contact { 1 } else { 0 },
            csv_text(
                &reasons
                    .get(blob.id)
                    .map(|items| items.join(" | "))
                    .unwrap_or_default()
            ),
            unit,
            review_state(states, blob.id, en),
            review_time(times, blob.id)
        ));
    }
    std::fs::write(path, out).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

/// GraphPad/Prism-friendly CSV: object values and image values in separate
/// blocks, one column per group.
pub fn prism_csv(
    path: &Path,
    image_name: &str,
    group_name: &str,
    blobs: &[Blob],
    factor: f32,
    unit: &str,
) -> Result<(), String> {
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str(&if crate::text::lang() == crate::text::Lang::En {
        format!("Object values\r\nGroup;Object;Diameter_{unit};Area_{unit}2\r\n")
    } else {
        format!("Objektwerte\r\nGruppe;Objekt;Durchmesser_{unit};Flaeche_{unit}2\r\n")
    });
    for blob in blobs {
        out.push_str(&format!(
            "{};{};{};{}\r\n",
            csv_text(group_name),
            blob.id,
            fmt_num(blob.d_eq * factor, 3),
            fmt_num(blob.area * factor * factor, 1)
        ));
    }
    out.push_str("\r\n");
    out.push_str(&if crate::text::lang() == crate::text::Lang::En {
        format!("Image values\r\nImage;Group;Count;Mean_{unit};Median_{unit};SD_{unit};Minimum_{unit};Maximum_{unit}\r\n")
    } else {
        format!("Bildwerte\r\nBild;Gruppe;Anzahl;Mittelwert_{unit};Median_{unit};SD_{unit};Minimum_{unit};Maximum_{unit}\r\n")
    });
    if !blobs.is_empty() {
        let values: Vec<f32> = blobs.iter().map(|blob| blob.d_eq * factor).collect();
        let stats = analizez_core::stats::group(&values);
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{}\r\n",
            csv_text(image_name),
            csv_text(group_name),
            stats.n,
            fmt_num(stats.mean, 3),
            fmt_num(stats.median, 3),
            fmt_num(stats.sd, 3),
            fmt_num(stats.min, 3),
            fmt_num(stats.max, 3)
        ));
    }
    std::fs::write(path, out).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

/// Statistics for independent groups (Kruskal-Wallis/Dunn/Holm) and for a
/// paired two-series test. All sections are in one file.
pub fn stats_csv(
    path: &Path,
    groups: &[(String, Vec<f32>)],
    multi: Option<&MultiComparison>,
    paired: Option<&PairedComparison>,
) -> Result<(), String> {
    let en = crate::text::lang() == crate::text::Lang::En;
    let mut out = String::new();
    out.push('\u{FEFF}');
    if en {
        out.push_str("Groups\r\nGroup;n;Mean;Median;SD\r\n");
    } else {
        out.push_str("Gruppen\r\nGruppe;n;Mittelwert;Median;SD\r\n");
    }
    for (label, values) in groups {
        let stats = analizez_core::stats::group(values);
        out.push_str(&format!(
            "{};{};{};{};{}\r\n",
            csv_text(label),
            stats.n,
            fmt_num(stats.mean, 3),
            fmt_num(stats.median, 3),
            fmt_num(stats.sd, 3)
        ));
    }
    if let Some(result) = multi {
        out.push_str("\r\n");
        if en {
            out.push_str("Kruskal-Wallis\r\nH;df;p\r\n");
        } else {
            out.push_str("Kruskal-Wallis\r\nH;df;p\r\n");
        }
        out.push_str(&format!(
            "{};{};{}\r\n",
            fmt_num(result.kruskal_h, 4),
            result.kruskal_df,
            fmt_num(result.kruskal_p, 5)
        ));
        if en {
            out.push_str(
                "\r\nPairwise (Dunn, Holm adjusted)\r\nPair;z;p_raw;p_Holm;significant\r\n",
            );
        } else {
            out.push_str(
                "\r\nPaarweise (Dunn, Holm-korrigiert)\r\nPaar;z;p_roh;p_Holm;signifikant\r\n",
            );
        }
        for pair in &result.pairs {
            out.push_str(&format!(
                "{}-{};{};{};{};{}\r\n",
                pair.a + 1,
                pair.b + 1,
                fmt_num(pair.z, 3),
                fmt_num(pair.p_raw, 5),
                fmt_num(pair.p_adjusted, 5),
                if pair.significant { 1 } else { 0 }
            ));
        }
        if let Some(warning) = &result.warning {
            out.push_str(&format!("{}\r\n", csv_text(warning)));
        }
    }
    if let Some(result) = paired {
        out.push_str("\r\n");
        if en {
            out.push_str("Paired test\r\nn;Mean_A;Mean_B;Mean_difference;SD_difference;t;p;Wilcoxon_W;p_Wilcoxon\r\n");
        } else {
            out.push_str("Gepaarter Test\r\nn;Mittel_A;Mittel_B;Differenz;SD_Differenz;t;p;Wilcoxon_W;p_Wilcoxon\r\n");
        }
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{};{}\r\n",
            result.n,
            fmt_num(result.mean_a, 3),
            fmt_num(result.mean_b, 3),
            fmt_num(result.mean_diff, 3),
            fmt_num(result.sd_diff, 3),
            fmt_num(result.t, 3),
            fmt_num(result.p, 5),
            fmt_num(result.wilcoxon_w, 2),
            fmt_num(result.wilcoxon_p, 5)
        ));
        if let Some(warning) = &result.warning {
            out.push_str(&format!("{}\r\n", csv_text(warning)));
        }
    }
    std::fs::write(path, out).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

pub fn summary_csv(
    path: &Path,
    image_name: &str,
    stats: &ImageStats,
    factor: f32,
    unit: &str,
) -> Result<(), String> {
    let mut out = String::new();
    out.push('\u{FEFF}');
    out.push_str(if crate::text::lang() == crate::text::Lang::En {
        "Image;Count;Mean;Median;SD;CV_percent;D10;D50;D90;Coverage_percent;Density_per_mm2;Unit\r\n"
    } else {
        "Bild;Anzahl;Mittelwert;Median;SD;CV_Prozent;D10;D50;D90;Bedeckung_Prozent;Dichte_pro_mm2;Einheit\r\n"
    });
    out.push_str(&format!(
        "{};{};{};{};{};{};{};{};{};{};{};{}\r\n",
        csv_text(image_name),
        stats.count,
        fmt_num(stats.mean_d * factor, 3),
        fmt_num(stats.median_d * factor, 3),
        fmt_num(stats.sd_d * factor, 3),
        fmt_num(stats.cv_percent, 2),
        fmt_num(stats.d10 * factor, 3),
        fmt_num(stats.d50 * factor, 3),
        fmt_num(stats.d90 * factor, 3),
        fmt_num(stats.coverage_percent, 2),
        fmt_num(stats.density_per_mm2, 1),
        unit
    ));
    std::fs::write(path, out).map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
}

/// Object table as a real Excel workbook. Headers carry the unit.
pub fn xlsx_objects(
    path: &Path,
    blobs: &[Blob],
    factor: f32,
    unit: &str,
    group_name: &str,
    states: &[ReviewState],
    reasons: &[Vec<String>],
    times: &[Option<u64>],
) -> Result<(), String> {
    let en = crate::text::lang() == crate::text::Lang::En;
    let headers: Vec<String> = if en {
        vec![
            "No".into(),
            "X".into(),
            "Y".into(),
            format!("Diameter_{unit}"),
            format!("Feret_min_{unit}"),
            format!("Feret_max_{unit}"),
            format!("Perimeter_{unit}"),
            format!("Area_{unit}2"),
            "Roundness".into(),
            "Solidity".into(),
            "Aspect".into(),
            "Mean_intensity".into(),
            "Max_intensity".into(),
            "Integrated".into(),
            format!("Nearest_neighbour_{unit}"),
            "Group".into(),
            "Cluster".into(),
            "Estimated".into(),
            "Neighbor_contact".into(),
            "Uncertainty".into(),
            "Unit".into(),
            "Review".into(),
            "Review_time".into(),
        ]
    } else {
        vec![
            "Nr".into(),
            "X".into(),
            "Y".into(),
            format!("Durchmesser_{unit}"),
            format!("Feret_min_{unit}"),
            format!("Feret_max_{unit}"),
            format!("Umfang_{unit}"),
            format!("Flaeche_{unit}2"),
            "Rundheit".into(),
            "Soliditaet".into(),
            "Aspekt".into(),
            "Mittelwert".into(),
            "Maximum".into(),
            "Integriert".into(),
            format!("Abstand_zum_naechsten_{unit}"),
            "Gruppe".into(),
            "Cluster".into(),
            "Schaetzung".into(),
            "Nachbarkontakt".into(),
            "Unsicherheit".into(),
            "Einheit".into(),
            "Prüfung".into(),
            "Prüfzeit".into(),
        ]
    };
    let mut rows = Vec::with_capacity(blobs.len());
    for blob in blobs {
        let neighbour = nearest_neighbour(blobs, blob)
            .map(|distance| distance * factor)
            .unwrap_or(f32::NAN);
        rows.push(vec![
            crate::xlsx::Cell::Number(blob.id as f64),
            crate::xlsx::Cell::Number((blob.cx * factor) as f64),
            crate::xlsx::Cell::Number((blob.cy * factor) as f64),
            crate::xlsx::Cell::Number((blob.d_eq * factor) as f64),
            crate::xlsx::Cell::Number((blob.feret_min * factor) as f64),
            crate::xlsx::Cell::Number((blob.feret_max * factor) as f64),
            crate::xlsx::Cell::Number((blob.perimeter * factor) as f64),
            crate::xlsx::Cell::Number((blob.area * factor * factor) as f64),
            crate::xlsx::Cell::Number(blob.roundness as f64),
            crate::xlsx::Cell::Number(blob.solidity as f64),
            crate::xlsx::Cell::Number(blob.aspect as f64),
            crate::xlsx::Cell::Number(blob.mean_intensity as f64),
            crate::xlsx::Cell::Number(blob.max_intensity as f64),
            crate::xlsx::Cell::Number(blob.integrated_intensity as f64),
            crate::xlsx::Cell::Number(if neighbour.is_finite() {
                neighbour as f64
            } else {
                f64::NAN
            }),
            crate::xlsx::Cell::Text(group_name.to_string()),
            crate::xlsx::Cell::Number(blob.group as f64),
            crate::xlsx::Cell::Number(if blob.estimated { 1.0 } else { 0.0 }),
            crate::xlsx::Cell::Number(if blob.neighbor_contact { 1.0 } else { 0.0 }),
            crate::xlsx::Cell::Text(
                reasons
                    .get(blob.id)
                    .map(|items| items.join(" | "))
                    .unwrap_or_default(),
            ),
            crate::xlsx::Cell::Text(unit.to_string()),
            crate::xlsx::Cell::Text(review_state(states, blob.id, en).to_string()),
            crate::xlsx::Cell::Text(review_time(times, blob.id)),
        ]);
    }
    crate::xlsx::write(path, "Objekte", &headers, &rows)
}

fn nearest_neighbour(blobs: &[Blob], blob: &Blob) -> Option<f32> {
    let mut best = f32::INFINITY;
    for other in blobs {
        if other.id == blob.id {
            continue;
        }
        let dx = other.cx - blob.cx;
        let dy = other.cy - blob.cy;
        let distance = (dx * dx + dy * dy).sqrt();
        if distance < best {
            best = distance;
        }
    }
    best.is_finite().then_some(best)
}

fn csv_text(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn review_state(states: &[ReviewState], id: usize, en: bool) -> &'static str {
    let state = states.get(id).copied().unwrap_or_default();
    if en {
        state.en()
    } else {
        state.de()
    }
}

fn review_time(times: &[Option<u64>], id: usize) -> String {
    times
        .get(id)
        .copied()
        .flatten()
        .map(format_utc)
        .unwrap_or_default()
}

/// `2026-12-10 14:33` in UTC. Exports stay readable in Excel without a macro.
fn format_utc(seconds: u64) -> String {
    let seconds = seconds.min(i64::MAX as u64) as i64;
    let days = seconds.div_euclid(86_400);
    let time = seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        time / 3600,
        time % 3600 / 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    (year, month as u32, day as u32)
}

pub fn png(path: &Path, image: &RgbaImage, blobs: &[Blob]) -> Result<(), String> {
    let mut out = image.clone();
    for blob in blobs {
        draw_circle(
            &mut out,
            blob.cx,
            blob.cy,
            (blob.d_eq * 0.5).max(2.0),
            Rgba([255, 178, 72, 235]),
        );
    }
    out.save(path)
        .map_err(|error| format!("Speichern fehlgeschlagen: {error}"))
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

    fn blob(id: usize, d: f32) -> Blob {
        Blob {
            id,
            cx: 1.0,
            cy: 1.0,
            area: d * d * 0.785,
            d_eq: d,
            feret_min: d,
            feret_max: d,
            perimeter: d * 3.14,
            roundness: 1.0,
            solidity: 1.0,
            aspect: 1.0,
            mean_intensity: 10.0,
            max_intensity: 20.0,
            integrated_intensity: 100.0,
            border: false,
            estimated: false,
            neighbor_contact: false,
            group: 0,
        }
    }

    #[test]
    fn stats_csv_has_kruskal_and_pairwise_rows() {
        let path = std::env::temp_dir().join(format!("analizez-stats-{}.csv", std::process::id()));
        let groups = vec![
            ("A".to_string(), vec![1.0, 2.0, 3.0]),
            ("B".to_string(), vec![4.0, 5.0, 6.0]),
            ("C".to_string(), vec![7.0, 8.0, 9.0]),
        ];
        let result = analizez_core::stats::kruskal_wallis(
            &groups
                .iter()
                .map(|(_, values)| values.clone())
                .collect::<Vec<_>>(),
        );
        stats_csv(&path, &groups, Some(&result), None).expect("stats csv");
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(text.contains("Kruskal-Wallis"));
        assert!(text.contains("p_Holm") || text.contains("p Holm"));
        assert!(text.contains("1-2"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn xlsx_objects_writes_a_real_workbook_with_units() {
        let path =
            std::env::temp_dir().join(format!("analizez-objects-{}.xlsx", std::process::id()));
        xlsx_objects(
            &path,
            &[blob(1, 4.0), blob(2, 6.0)],
            0.5,
            "µm",
            "A",
            &[],
            &[],
            &[],
        )
        .expect("xlsx");
        let bytes = std::fs::read(&path).expect("read");
        assert_eq!(&bytes[..2], b"PK");
        assert!(bytes.len() > 1000);
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("Objekte"));
        assert!(text.contains("Durchmesser"));
        assert!(text.contains("Prüfung") || text.contains("Review"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn object_csv_has_review_state_and_time() {
        let path =
            std::env::temp_dir().join(format!("analizez-objects-{}.csv", std::process::id()));
        let states = vec![
            ReviewState::Open,
            ReviewState::Sure,
            ReviewState::Rejected,
        ];
        let times = vec![None, None, Some(1_765_000_000u64)];
        csv(
            &path,
            &[blob(1, 4.0), blob(2, 6.0)],
            1.0,
            "px",
            "A",
            &states,
            &[],
            &times,
        )
        .expect("objects csv");
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(text.contains("Pruefung") || text.contains("Review"));
        assert!(text.contains("Pruefzeit") || text.contains("Review_time"));
        assert!(text.contains("2025-12"));
        assert!(text.contains("aussortiert") || text.contains("rejected"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn prism_csv_has_object_and_image_blocks() {
        let path = std::env::temp_dir().join(format!("analizez-prism-{}.csv", std::process::id()));
        prism_csv(
            &path,
            "bild.png",
            "A",
            &[blob(1, 4.0), blob(2, 6.0)],
            1.0,
            "px",
        )
        .expect("prism csv");
        let text = std::fs::read_to_string(&path).expect("read");
        assert!(text.contains("Object values") || text.contains("Objektwerte"));
        assert!(text.contains("\"bild.png\";\"A\";2"));
        let _ = std::fs::remove_file(path);
    }
}

fn fmt_num(value: f32, digits: usize) -> String {
    if crate::text::lang() == crate::text::Lang::En {
        if !value.is_finite() {
            return String::new();
        }
        format!("{value:.digits$}")
    } else {
        fmt_de(value, digits)
    }
}

fn fmt_de(value: f32, digits: usize) -> String {
    if !value.is_finite() {
        return String::new();
    }
    format!("{value:.digits$}").replace('.', ",")
}
