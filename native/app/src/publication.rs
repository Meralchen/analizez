//! Text and tables for the publication tools.
//!
//! These functions are pure so the wording can be tested without the GUI.

use analizez_core::{Channel, Counts, GroupStats, Lang, Params, Polarity};

/// Everything the methods paragraph needs from the current measurement.
pub struct MethodsFacts<'a> {
    pub version: &'a str,
    pub image_name: &'a str,
    pub image_format: &'a str,
    pub width: u32,
    pub height: u32,
    pub scale_um_per_px: Option<f32>,
    pub params: &'a Params,
    pub threshold: f32,
    pub count: usize,
    pub split_count: usize,
    pub excluded: &'a Counts,
    /// Candidates that are still open in the review list.
    pub review_open: usize,
    /// Candidates rejected by a person in the review list.
    pub review_rejected: usize,
}

/// A publication-ready methods paragraph in German or English.
///
/// The text names the program version, image, scale, background treatment,
/// threshold and its value, watershed, limits and the automatic exclusions.
pub fn methods_text(facts: &MethodsFacts<'_>, lang: Lang) -> String {
    let unit = if facts.scale_um_per_px.is_some() {
        "µm"
    } else {
        "px"
    };
    let scale = match facts.scale_um_per_px {
        Some(value) if value > 0.0 => format!(
            "{} {}",
            number(value, 4, lang),
            text(lang, "µm/Pixel", "µm/pixel")
        ),
        _ => text(
            lang,
            "ohne hinterlegten Maßstab (Angaben in Pixel)",
            "without a stored scale (values in pixels)",
        )
        .to_string(),
    };
    let channel = match facts.params.channel {
        Channel::Luma => text(lang, "Helligkeitskanal", "brightness channel"),
        Channel::Red => text(lang, "Rotkanal", "red channel"),
        Channel::Green => text(lang, "Grünkanal", "green channel"),
        Channel::Blue => text(lang, "Blaukanal", "blue channel"),
    };
    let polarity = match facts.params.polarity {
        Polarity::Dark => text(lang, "dunkle Objekte auf hellem Grund", "dark objects on a light background"),
        Polarity::Bright => text(lang, "helle Objekte auf dunklem Grund", "bright objects on a dark background"),
        Polarity::Auto => text(lang, "automatisch bestimmte Objekte", "automatically detected objects"),
    };
    let min_d = facts.params.min_d.max(0.0);
    let max_d = facts.params.max_d;
    let min_display = min_d * facts.scale_um_per_px.unwrap_or(1.0);
    let max_display = if max_d.is_finite() && max_d > 0.0 {
        max_d * facts.scale_um_per_px.unwrap_or(1.0)
    } else {
        f32::INFINITY
    };
    let max_text = if max_display.is_finite() {
        number(max_display, 2, lang)
    } else {
        "∞".to_string()
    };
    let excluded = facts.excluded.too_small
        + facts.excluded.too_big
        + facts.excluded.not_round
        + facts.excluded.border;
    let threshold = number(facts.threshold, 0, lang);
    let offset = facts.params.threshold_offset;

    match lang {
        Lang::De => {
            let mut text = format!(
                "Die Bilder wurden mit analizez Alpha {} ausgewertet. Das Bild {} ({}, {} × {} px) wurde im {} bei einem Maßstab von {} analysiert. ",
                facts.version,
                if facts.image_name.is_empty() { "unbenannt" } else { facts.image_name },
                if facts.image_format.is_empty() { "unbekanntes Format" } else { facts.image_format },
                facts.width,
                facts.height,
                channel,
                scale
            );
            if facts.params.flatten {
                text.push_str("Der unruhige Hintergrund wurde mit einem großen Gauß-Filter ausgeglichen. ");
            } else {
                text.push_str("Es wurde kein Hintergrundausgleich angewendet. ");
            }
            text.push_str(&format!(
                "Die Schwelle wurde mit {} bestimmt; der wirksame Wert betrug {} (Offset {}{}). ",
                facts.params.threshold_method.label(),
                threshold,
                if offset >= 0 { "+" } else { "" },
                offset
            ));
            if facts.params.split {
                text.push_str(&format!(
                    "Zusammenhängende Objekte wurden mit einer Wasserscheide getrennt (Trennschärfe {}; getrennte Klumpen: {}). ",
                    number(facts.params.split_sensitivity.clamp(0.0, 1.0), 2, lang),
                    facts.split_count
                ));
            } else {
                text.push_str("Zusammenhängende Objekte wurden nicht getrennt. ");
            }
            text.push_str(&format!(
                "Gezählt wurden {} mit einem äquivalenten Durchmesser von {} bis {} {}, einer Rundheit ab {} und einer Solidität ab {}. ",
                polarity,
                number(min_display, 2, lang),
                max_text,
                unit,
                number(facts.params.min_round, 2, lang),
                number(facts.params.min_solidity, 2, lang)
            ));
            if facts.params.max_aspect > 0.0 {
                text.push_str(&format!(
                    "Das Seitenverhältnis musste unter {} liegen. ",
                    number(facts.params.max_aspect, 2, lang)
                ));
            }
            if facts.params.fill_holes {
                text.push_str("Löcher in Objekten wurden gefüllt. ");
            }
            if facts.params.exclude_border {
                text.push_str("Angeschnittene Objekte am Bildrand wurden nicht gezählt. ");
            } else {
                text.push_str("Objekte am Bildrand wurden mitgezählt. ");
            }
            text.push_str(&format!(
                "Automatisch ausgeschlossen wurden {} Objekte ({} zu klein, {} zu groß, {} wegen der Form, {} am Rand). ",
                excluded,
                facts.excluded.too_small,
                facts.excluded.too_big,
                facts.excluded.not_round,
                facts.excluded.border
            ));
            if facts.review_open > 0 || facts.review_rejected > 0 {
                text.push_str(&format!(
                    "In der Prüfliste blieben {} Kandidaten offen; {} wurden manuell ausgeschlossen. ",
                    facts.review_open, facts.review_rejected
                ));
            }
            text.push_str(&format!(
                "Insgesamt gingen {} Objekte in die Auswertung ein. Gemessen wurden Fläche, äquivalenter Durchmesser, Feret-Durchmesser, Umfang, Rundheit und Solidität. Die Werte sind Messungen an Bilddaten und keine diagnostische Aussage.",
                facts.count
            ));
            text
        }
        Lang::En => {
            let mut text = format!(
                "The images were analysed with analizez Alpha {}. The image {} ({}, {} × {} px) was analysed in the {} at a scale of {}. ",
                facts.version,
                if facts.image_name.is_empty() { "unnamed" } else { facts.image_name },
                if facts.image_format.is_empty() { "unknown format" } else { facts.image_format },
                facts.width,
                facts.height,
                channel,
                scale
            );
            if facts.params.flatten {
                text.push_str("The uneven background was corrected with a large Gaussian filter. ");
            } else {
                text.push_str("No background correction was applied. ");
            }
            text.push_str(&format!(
                "The threshold was determined with {}; the effective value was {} (offset {}{}). ",
                facts.params.threshold_method.label(),
                threshold,
                if offset >= 0 { "+" } else { "" },
                offset
            ));
            if facts.params.split {
                text.push_str(&format!(
                    "Connected objects were separated by a watershed (split sensitivity {}; separated clumps: {}). ",
                    number(facts.params.split_sensitivity.clamp(0.0, 1.0), 2, lang),
                    facts.split_count
                ));
            } else {
                text.push_str("Connected objects were not separated. ");
            }
            text.push_str(&format!(
                "{} with an equivalent diameter from {} to {} {}, a roundness of at least {} and a solidity of at least {} were counted. ",
                polarity,
                number(min_display, 2, lang),
                max_text,
                unit,
                number(facts.params.min_round, 2, lang),
                number(facts.params.min_solidity, 2, lang)
            ));
            if facts.params.max_aspect > 0.0 {
                text.push_str(&format!(
                    "The aspect ratio had to stay below {}. ",
                    number(facts.params.max_aspect, 2, lang)
                ));
            }
            if facts.params.fill_holes {
                text.push_str("Holes inside objects were filled. ");
            }
            if facts.params.exclude_border {
                text.push_str("Objects cut at the image edge were not counted. ");
            } else {
                text.push_str("Objects at the image edge were counted. ");
            }
            text.push_str(&format!(
                "{} objects were excluded automatically ({} too small, {} too big, {} by shape, {} at the edge). ",
                excluded,
                facts.excluded.too_small,
                facts.excluded.too_big,
                facts.excluded.not_round,
                facts.excluded.border
            ));
            if facts.review_open > 0 || facts.review_rejected > 0 {
                text.push_str(&format!(
                    "In the review list {} candidates remained open; {} were rejected manually. ",
                    facts.review_open, facts.review_rejected
                ));
            }
            text.push_str(&format!(
                "A total of {} objects entered the analysis. Area, equivalent diameter, Feret diameter, perimeter, roundness and solidity were measured. The values are measurements of image data and not a diagnostic statement.",
                facts.count
            ));
            text
        }
    }
}

/// Counts and exact bin edges for a histogram.
#[derive(Clone, Debug, Default)]
pub struct Histogram {
    pub low: f32,
    pub high: f32,
    pub counts: Vec<usize>,
}

impl Histogram {
    pub fn bin_label(&self, index: usize, unit: &str) -> String {
        let bins = self.counts.len().max(1);
        let width = (self.high - self.low) / bins as f32;
        let low = self.low + width * index as f32;
        let high = if index + 1 == bins {
            self.high
        } else {
            low + width
        };
        format!("{low:.1}–{high:.1} {unit}")
    }
}

/// Ten equal bins over the range of the values. The last bin includes the
/// maximum. An empty or constant group gives one bin.
pub fn histogram(values: &[f32], bins: usize) -> Histogram {
    let mut values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if values.is_empty() {
        return Histogram::default();
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let low = values[0];
    let high = values[values.len() - 1];
    let bins = bins.max(1);
    if (high - low).abs() < 1e-9 {
        return Histogram {
            low,
            high,
            counts: vec![values.len()],
        };
    }
    let width = (high - low) / bins as f32;
    let mut counts = vec![0usize; bins];
    for value in values {
        let mut index = ((value - low) / width).floor() as usize;
        if index >= bins {
            index = bins - 1;
        }
        counts[index] += 1;
    }
    Histogram { low, high, counts }
}

/// Shared bins for two groups so the bars can be compared.
pub fn histogram_pair(a: &[f32], b: &[f32], bins: usize) -> (Histogram, Histogram) {
    let all: Vec<f32> = a.iter().chain(b.iter()).copied().collect();
    let shared = histogram(&all, bins);
    if shared.counts.len() <= 1 {
        return (histogram(a, 1), histogram(b, 1));
    }
    let bins_count = shared.counts.len();
    let count = |values: &[f32]| {
        let mut counts = vec![0usize; bins_count];
        let width = (shared.high - shared.low) / bins_count as f32;
        for value in values.iter().copied().filter(|v| v.is_finite()) {
            let mut index = ((value - shared.low) / width).floor() as usize;
            if index >= bins_count {
                index = bins_count - 1;
            }
            counts[index] += 1;
        }
        Histogram {
            low: shared.low,
            high: shared.high,
            counts,
        }
    };
    (count(a), count(b))
}

pub fn group_stats(values: &[f32]) -> GroupStats {
    analizez_core::stats::group(values)
}

pub fn percentile(values: &[f32], fraction: f32) -> f32 {
    let mut values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let position = (values.len() - 1) as f32 * fraction.clamp(0.0, 1.0);
    let low = position.floor() as usize;
    let high = position.ceil() as usize;
    values[low] + (values[high] - values[low]) * (position - low as f32)
}

/// Quoteable comparison sentence with effect size and both tests.
pub fn comparison_text(
    current: &[f32],
    control: &[f32],
    unit: &str,
    lang: Lang,
) -> String {
    let result = analizez_core::stats::compare(current, control);
    let p_mann = p_text(result.mann_whitney_p, lang);
    let p_welch = p_text(result.welch_p, lang);
    let significant = result.mann_whitney_p < 0.05 || result.welch_p < 0.05;
    let unit = if unit.is_empty() { "px" } else { unit };
    match lang {
        Lang::De => format!(
            "Die aktuelle Gruppe (n = {}, Median {} {}, Mittel {} ± {} {}, D10–D90 {}–{} {}) unterschied sich von der Kontrolle (n = {}, Median {} {}, Mittel {} ± {} {}). Hedges g = {}, Mann-Whitney p = {}, Welch p = {}. {} Die Werte sind Messungen an Bilddaten und keine diagnostische Aussage.",
            result.a.n,
            number(result.a.median, 2, lang),
            unit,
            number(result.a.mean, 2, lang),
            number(result.a.sd, 2, lang),
            unit,
            number(percentile(current, 0.10), 2, lang),
            number(percentile(current, 0.90), 2, lang),
            unit,
            result.b.n,
            number(result.b.median, 2, lang),
            unit,
            number(result.b.mean, 2, lang),
            number(result.b.sd, 2, lang),
            unit,
            number(result.hedges_g, 2, lang),
            p_mann,
            p_welch,
            if significant {
                "Mindestens ein Test ist bei p < 0,05 statistisch auffällig."
            } else {
                "Keiner der Tests ist bei p < 0,05 statistisch auffällig."
            }
        ),
        Lang::En => format!(
            "The current group (n = {}, median {} {}, mean {} ± {} {}, D10–D90 {}–{} {}) differed from the control (n = {}, median {} {}, mean {} ± {} {}). Hedges g = {}, Mann-Whitney p = {}, Welch p = {}. {} The values are measurements of image data and not a diagnostic statement.",
            result.a.n,
            number(result.a.median, 2, lang),
            unit,
            number(result.a.mean, 2, lang),
            number(result.a.sd, 2, lang),
            unit,
            number(percentile(current, 0.10), 2, lang),
            number(percentile(current, 0.90), 2, lang),
            unit,
            result.b.n,
            number(result.b.median, 2, lang),
            unit,
            number(result.b.mean, 2, lang),
            number(result.b.sd, 2, lang),
            unit,
            number(result.hedges_g, 2, lang),
            p_mann,
            p_welch,
            if significant {
                "At least one test is statistically noticeable at p < 0.05."
            } else {
                "Neither test is statistically noticeable at p < 0.05."
            }
        ),
    }
}

fn p_text(value: f32, lang: Lang) -> String {
    if !value.is_finite() {
        return "—".to_string();
    }
    if value < 0.001 {
        return if lang == Lang::De {
            "< 0,001".to_string()
        } else {
            "< 0.001".to_string()
        };
    }
    number(value, 4, lang)
}

fn number(value: f32, decimals: usize, lang: Lang) -> String {
    let mut text = format!("{value:.decimals$}");
    if lang == Lang::De {
        text = text.replace('.', ",");
    }
    text
}

fn text(lang: Lang, de: &'static str, en: &'static str) -> &'static str {
    if lang == Lang::De { de } else { en }
}

#[cfg(test)]
mod tests {
    use super::*;
    use analizez_core::Counts;

    fn facts() -> MethodsFacts<'static> {
        static PARAMS: std::sync::OnceLock<Params> = std::sync::OnceLock::new();
        let params = PARAMS.get_or_init(Params::default);
        static COUNTS: std::sync::OnceLock<Counts> = std::sync::OnceLock::new();
        let counts = COUNTS.get_or_init(|| Counts {
            too_small: 7,
            too_big: 2,
            not_round: 3,
            border: 1,
            ..Default::default()
        });
        MethodsFacts {
            version: "0.r",
            image_name: "probe.png",
            image_format: "PNG",
            width: 1440,
            height: 1000,
            scale_um_per_px: Some(0.45),
            params,
            threshold: 168.0,
            count: 65,
            split_count: 4,
            excluded: counts,
            review_open: 2,
            review_rejected: 1,
        }
    }

    #[test]
    fn methods_text_names_version_format_scale_threshold_and_exclusions() {
        let text = methods_text(&facts(), Lang::De);
        assert!(text.contains("analizez Alpha 0.r"));
        assert!(text.contains("probe.png (PNG, 1440 × 1000 px)"));
        assert!(text.contains("0,4500 µm/Pixel"));
        assert!(text.contains("Otsu"));
        assert!(text.contains("168"));
        assert!(text.contains("Wasserscheide"));
        assert!(text.contains("13 Objekte"));
        assert!(text.contains("2 Kandidaten offen"));
        assert!(text.contains("65 Objekte"));
        assert!(text.contains("keine diagnostische Aussage"));
    }

    #[test]
    fn english_methods_text_has_no_german_phrases() {
        let text = methods_text(&facts(), Lang::En);
        assert!(text.contains("analizez Alpha 0.r"));
        assert!(text.contains("PNG"));
        assert!(text.contains("0.4500 µm/pixel"));
        assert!(text.contains("watershed"));
        assert!(text.contains("13 objects"));
        assert!(text.contains("2 candidates remained open"));
        assert!(text.contains("not a diagnostic statement"));
        for german in ["Objekte", "Wasserscheide", "Maßstab", "diagnostische"] {
            assert!(!text.contains(german), "German word {german} in {text}");
        }
    }

    #[test]
    fn histogram_has_known_bin_counts() {
        let histogram = histogram(&[1.0, 2.0, 3.0, 4.0, 5.0], 2);
        assert_eq!(histogram.counts, vec![2, 3]);
        assert_eq!(histogram.low, 1.0);
        assert_eq!(histogram.high, 5.0);
        assert_eq!(histogram.bin_label(1, "µm"), "3.0–5.0 µm");
    }

    #[test]
    fn comparison_text_contains_effect_and_significance() {
        let text = comparison_text(
            &[1.0, 2.0, 3.0, 4.0, 5.0],
            &[11.0, 12.0, 13.0, 14.0, 15.0],
            "µm",
            Lang::De,
        );
        assert!(text.contains("n = 5"));
        assert!(text.contains("Hedges g"));
        assert!(text.contains("Mann-Whitney p"));
        assert!(text.contains("Welch p"));
        assert!(text.contains("statistisch auffällig"));
        assert!(text.contains("Hedges g = -"));
        assert!(text.contains("keine diagnostische Aussage"));
    }

    #[test]
    fn group_statistics_match_known_numbers() {
        let stats = group_stats(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(stats.n, 5);
        assert!((stats.mean - 3.0).abs() < 1e-6);
        assert!((stats.median - 3.0).abs() < 1e-6);
        assert!((stats.sd - 2.5_f32.sqrt()).abs() < 1e-6);
        let comparison = analizez_core::stats::compare(
            &[1.0, 2.0, 3.0],
            &[4.0, 5.0, 6.0],
        );
        assert!((comparison.welch_p - 0.0209).abs() < 1e-3);
        assert!((comparison.welch_t + 3.6742).abs() < 1e-3);
    }

    #[test]
    fn percentile_matches_known_quantiles() {
        let values = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert!((percentile(&values, 0.10) - 1.4).abs() < 1e-6);
        assert!((percentile(&values, 0.50) - 3.0).abs() < 1e-6);
        assert!((percentile(&values, 0.90) - 4.6).abs() < 1e-6);
    }
}
