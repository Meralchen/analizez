//! Short, actionable messages for the five common lab problems.
//!
//! Each message says in one sentence what the user can do next. The tests
//! guard the five cases so a refactor cannot silently remove the advice.

use analizez_core::Lang;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    MissingScale,
    UnreadableImage,
    TooFewObjects,
    ProtocolMismatch,
    MixedScales,
}

pub const ALL: [Problem; 5] = [
    Problem::MissingScale,
    Problem::UnreadableImage,
    Problem::TooFewObjects,
    Problem::ProtocolMismatch,
    Problem::MixedScales,
];

pub fn text(problem: Problem, lang: Lang) -> &'static str {
    match (problem, lang) {
        (Problem::MissingScale, Lang::De) => {
            "Kein Maßstab gesetzt. Tragen Sie µm pro Pixel ein oder zeichnen Sie den Maßstab, sonst sind alle Werte in Pixel."
        }
        (Problem::MissingScale, Lang::En) => {
            "No scale is set. Enter µm per pixel or draw the scale; otherwise all values are in pixels."
        }
        (Problem::UnreadableImage, Lang::De) => {
            "Das Bild lässt sich nicht lesen. Prüfen Sie das Format (PNG, JPEG, TIFF, WebP) und öffnen Sie die Datei erneut."
        }
        (Problem::UnreadableImage, Lang::En) => {
            "The image cannot be read. Check the format (PNG, JPEG, TIFF, WebP) and open the file again."
        }
        (Problem::TooFewObjects, Lang::De) => {
            "Zu wenige Objekte gefunden. Prüfen Sie Helligkeit, Mindestgröße und den Ausschnitt und messen Sie erneut."
        }
        (Problem::TooFewObjects, Lang::En) => {
            "Too few objects were found. Check brightness, minimum size and the region, then measure again."
        }
        (Problem::ProtocolMismatch, Lang::De) => {
            "Das Protokoll passt nicht zum Bild. Prüfen Sie Maßstab und Kanal und laden Sie das passende Protokoll."
        }
        (Problem::ProtocolMismatch, Lang::En) => {
            "The protocol does not match the image. Check scale and channel, then load the matching protocol."
        }
        (Problem::MixedScales, Lang::De) => {
            "Im Ordner liegen verschiedene Maßstäbe. Werten Sie die Gruppen getrennt aus oder setzen Sie für alle Bilder denselben Maßstab."
        }
        (Problem::MixedScales, Lang::En) => {
            "The folder contains different scales. Analyse the groups separately or set the same scale for all images."
        }
    }
}

/// True when a protocol scale and the image scale differ by more than 5 %.
pub fn scale_mismatch(protocol: Option<f32>, image: Option<f32>) -> bool {
    match (protocol, image) {
        (Some(a), Some(b)) if a > 0.0 && b > 0.0 => ((a - b).abs() / b.max(a)) > 0.05,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_problem_has_a_german_action_sentence() {
        for problem in ALL {
            let text = text(problem, Lang::De);
            assert!(!text.is_empty());
            assert!(text.ends_with('.'), "{problem:?}: {text}");
            assert!(
                text.contains("Prüfen")
                    || text.contains("Tragen")
                    || text.contains("Werten")
                    || text.contains("setzen"),
                "{problem:?} has no action: {text}"
            );
        }
        assert_eq!(ALL.len(), 5);
    }

    #[test]
    fn every_problem_has_an_english_action_sentence() {
        for problem in ALL {
            let text = text(problem, Lang::En);
            assert!(!text.is_empty());
            assert!(text.ends_with('.'), "{problem:?}: {text}");
            assert!(
                text.contains("Check")
                    || text.contains("Enter")
                    || text.contains("Analyse")
                    || text.contains("set"),
                "{problem:?} has no action: {text}"
            );
        }
    }

    #[test]
    fn messages_are_distinct_and_name_the_problem() {
        let mut seen = Vec::new();
        for problem in ALL {
            let text = text(problem, Lang::De);
            assert!(!seen.contains(&text), "duplicate message: {text}");
            seen.push(text);
        }
        assert!(text(Problem::MissingScale, Lang::De).contains("Maßstab"));
        assert!(text(Problem::UnreadableImage, Lang::De).contains("lesen"));
        assert!(text(Problem::TooFewObjects, Lang::De).contains("Objekte"));
        assert!(text(Problem::ProtocolMismatch, Lang::De).contains("Protokoll"));
        assert!(text(Problem::MixedScales, Lang::De).contains("Maßstäbe"));
    }

    #[test]
    fn protocol_scale_mismatch_uses_a_five_percent_tolerance() {
        assert!(scale_mismatch(Some(0.45), Some(0.50)));
        assert!(!scale_mismatch(Some(0.45), Some(0.46)));
        assert!(!scale_mismatch(None, Some(0.45)));
        assert!(!scale_mismatch(Some(0.45), None));
    }
}
