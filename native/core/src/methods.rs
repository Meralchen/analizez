//! German methods paragraph generated from the analysis settings.

use crate::analysis::{Channel, Params, Polarity};

pub fn methods_text(params: &Params, scale_um_per_px: Option<f32>, count: usize) -> String {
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
    let mut text = format!(
        "Die Bilder wurden mit analizez (Alpha) ausgewertet. Grundlage war der {channel} bei einem Maßstab von {scale}. \
         Nach einer Otsu-Schwellenwertbestimmung wurden {polarity} segmentiert",
    );
    if params.flatten {
        text.push_str(", nach Ausgleich des unruhigen Hintergrunds");
    }
    if params.split {
        text.push_str(" und zusammenhängende Objekte mit einer Wasserscheide getrennt");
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
}
