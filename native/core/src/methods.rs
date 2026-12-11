//! Methods paragraph generated from the analysis settings, German or English.

use crate::analysis::{Channel, Params, Polarity};
use crate::i18n::Lang;

pub fn methods_text(params: &Params, scale_um_per_px: Option<f32>, count: usize) -> String {
    methods_text_lang(params, scale_um_per_px, count, Lang::De)
}

pub fn methods_text_lang(
    params: &Params,
    scale_um_per_px: Option<f32>,
    count: usize,
    lang: Lang,
) -> String {
    match lang {
        Lang::De => german(params, scale_um_per_px, count),
        Lang::En => english(params, scale_um_per_px, count),
    }
}

fn german(params: &Params, scale_um_per_px: Option<f32>, count: usize) -> String {
    let scale = match scale_um_per_px {
        Some(value) if value > 0.0 => format!("{value:.4} µm/Pixel"),
        _ => "ohne hinterlegten Maßstab (Angaben in Pixel)".to_string(),
    };
    let polarity = match params.polarity {
        Polarity::Dark => "dunkle Objekte auf hellem Grund",
        Polarity::Bright => "helle Objekte auf dunklem Grund",
        Polarity::Auto => "automatisch bestimmte Objekte",
    };
    let channel = match params.channel {
        Channel::Luma => "Helligkeitskanal",
        Channel::Red => "Rotkanal",
        Channel::Green => "Grünkanal",
        Channel::Blue => "Blaukanal",
    };
    let method = params.threshold_method.label();
    let mut text = format!(
        "Die Bilder wurden mit analizez (Alpha) ausgewertet. Grundlage war der {channel} bei einem Maßstab von {scale}. \
         Nach einer {method}-Schwellenwertbestimmung wurden {polarity} segmentiert",
    );
    if params.flatten {
        text.push_str(", nach Ausgleich des unruhigen Hintergrunds mit einem großen Gauß-Filter");
    }
    if params.split {
        text.push_str(&format!(
            " und zusammenhängende Objekte mit einer Wasserscheide getrennt (Trennschärfe {:.2})",
            params.split_sensitivity.clamp(0.0, 1.0)
        ));
    }
    text.push_str(&format!(
        ". Gemessen wurden Fläche, äquivalenter Durchmesser, Feret-Durchmesser, Umfang, Rundheit und Solidität. \
         Ausgeschlossen wurden Objekte mit einem Durchmesser unter {:.2} px, über {:.2} px, einer Rundheit unter {:.2} und einer Solidität unter {:.2}",
        params.min_d, params.max_d, params.min_round, params.min_solidity
    ));
    if params.max_aspect > 0.0 {
        text.push_str(&format!(
            " sowie einem Seitenverhältnis über {:.2}",
            params.max_aspect
        ));
    }
    if params.exclude_border {
        text.push_str("; angeschnittene Objekte am Bildrand wurden nicht gezählt");
    } else {
        text.push_str("; Objekte am Bildrand wurden mitgezählt");
    }
    text.push_str(&format!(
        ". Insgesamt gingen {count} Objekte in die Auswertung ein. Die Erkennung wurde am Kontrollbild geprüft; \
         die Werte sind Messungen an Bilddaten und keine diagnostische Aussage."
    ));
    text
}

fn english(params: &Params, scale_um_per_px: Option<f32>, count: usize) -> String {
    let scale = match scale_um_per_px {
        Some(value) if value > 0.0 => format!("{value:.4} µm/pixel"),
        _ => "without a stored scale (values in pixels)".to_string(),
    };
    let polarity = match params.polarity {
        Polarity::Dark => "dark objects on a light background",
        Polarity::Bright => "bright objects on a dark background",
        Polarity::Auto => "automatically detected objects",
    };
    let channel = match params.channel {
        Channel::Luma => "brightness channel",
        Channel::Red => "red channel",
        Channel::Green => "green channel",
        Channel::Blue => "blue channel",
    };
    let method = params.threshold_method.label();
    let mut text = format!(
        "The images were analysed with analizez (Alpha). The basis was the {channel} at a scale of {scale}. \
         After {method} thresholding, {polarity} were segmented",
    );
    if params.flatten {
        text.push_str(", after correction of the uneven background with a large Gaussian filter");
    }
    if params.split {
        text.push_str(&format!(
            " and connected objects were separated by a watershed (split sensitivity {:.2})",
            params.split_sensitivity.clamp(0.0, 1.0)
        ));
    }
    text.push_str(&format!(
        ". Area, equivalent diameter, Feret diameter, perimeter, roundness and solidity were measured. \
         Objects were excluded below a diameter of {:.2} px, above {:.2} px, with a roundness below {:.2} and a solidity below {:.2}",
        params.min_d, params.max_d, params.min_round, params.min_solidity
    ));
    if params.max_aspect > 0.0 {
        text.push_str(&format!(
            " and an aspect ratio above {:.2}",
            params.max_aspect
        ));
    }
    if params.exclude_border {
        text.push_str("; objects cut at the image edge were not counted");
    } else {
        text.push_str("; objects at the image edge were counted");
    }
    text.push_str(&format!(
        ". A total of {count} objects entered the analysis. Detection was checked on the control image; \
         the values are measurements of image data and not a diagnostic statement."
    ));
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_contains_settings_and_count() {
        let params = Params::default();
        let text = methods_text(&params, Some(0.45), 42);
        assert!(text.contains("0.4500 µm/Pixel"));
        assert!(text.contains("42 Objekte"));
        assert!(text.contains("Wasserscheide"));
        assert!(text.contains("keine diagnostische Aussage"));
    }

    #[test]
    fn missing_scale_is_named() {
        let text = methods_text(&Params::default(), None, 0);
        assert!(text.contains("ohne hinterlegten Maßstab"));
    }

    #[test]
    fn english_methods_are_complete_and_have_no_german_phrases() {
        let text = methods_text_lang(&Params::default(), Some(0.45), 42, Lang::En);
        assert!(text.contains("0.4500 µm/pixel"));
        assert!(text.contains("42 objects"));
        assert!(text.contains("watershed"));
        assert!(text.contains("not a diagnostic statement"));
        for german in ["Objekte", "Wasserscheide", "Maßstab", "diagnostische"] {
            assert!(!text.contains(german), "German word {german} in {text}");
        }
    }
}
