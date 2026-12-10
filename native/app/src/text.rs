//! Global UI language for widgets that do not receive the app state.
//!
//! German is the default. Tests of the catalogue itself live in the core crate.

use analizez_core::i18n;
use std::sync::atomic::{AtomicU8, Ordering};

static UI_LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_lang(lang: Lang) {
    UI_LANG.store(
        match lang {
            Lang::De => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn lang() -> Lang {
    if UI_LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::De
    }
}

pub fn t(de: &'static str) -> &'static str {
    i18n::tr(lang(), de)
}

pub fn qc_flag(flag: &str) -> String {
    i18n::qc_flag(lang(), flag)
}

pub fn grade(value: u8) -> &'static str {
    i18n::grade(lang(), value)
}

/// Translate a runtime error. Exact messages come from the catalogue; known
/// prefixed errors keep their dynamic detail.
pub fn error(text: &str) -> String {
    if lang() == Lang::De {
        return text.to_string();
    }
    if let Some(translated) = i18n::english(text) {
        return translated.to_string();
    }
    for key in [
        "Das Bild ist leer.",
        "Die ROI-Maske passt nicht zur Bildgröße.",
        "Die Intensitätsdaten passen nicht zur Bildgröße.",
        "Zu wenig Kontrast. Bitte ein anderes Bild oder eine andere Schwelle probieren.",
        "Der Stapel ist leer.",
        "Alle Ebenen müssen gleich groß sein.",
        "Keine Werte für den Boxplot.",
        "Keine Spalte für Durchmesser oder Fläche gefunden.",
        "Die Fiji-Tabelle enthält keine Zahlen.",
        "Leeres TIFF.",
        "Dieses TIFF-Farbformat wird nicht unterstützt.",
        "Dieses TIFF-Datenformat wird nicht unterstützt.",
        "Keine Bilddateien im Ordner gefunden.",
        "Die Update-Prüfung wurde beendet.",
        "Kein öffentliches Release gefunden. Ist das Repository öffentlich?",
        "GitHub hat die Anfrage begrenzt. Bitte später erneut versuchen.",
        "Keine Verbindung zu GitHub.",
        "Die GitHub-Antwort war nicht lesbar.",
        "Die eigene Alpha-Version ist ungültig.",
        "Das neueste Release enthält keine Download-Adresse.",
        "Kein Datenordner gefunden.",
        "Noch kein Modell trainiert.",
        "Dieses TIFF-Farbformat wird nicht unterstützt.",
        "Dieses TIFF-Datenformat wird nicht unterstützt.",
    ] {
        if text == key {
            return i18n::tr(Lang::En, key).to_string();
        }
    }
    for (de, en) in [
        ("Ordner nicht lesbar: ", "Folder cannot be read: "),
        ("Bild nicht lesbar: ", "Image cannot be read: "),
        (
            "Bild konnte nicht gelesen werden: ",
            "Image could not be read: ",
        ),
        (
            "Ebene konnte nicht gelesen werden: ",
            "Plane could not be read: ",
        ),
        ("CSV schreiben fehlgeschlagen: ", "Writing CSV failed: "),
        (
            "Maske speichern fehlgeschlagen: ",
            "Mask could not be saved: ",
        ),
        (
            "ROI-ZIP speichern fehlgeschlagen: ",
            "ROI ZIP could not be saved: ",
        ),
        ("PDF schreiben fehlgeschlagen: ", "Writing PDF failed: "),
        (
            "Boxplot speichern fehlgeschlagen: ",
            "Saving the box plot failed: ",
        ),
        ("Speichern fehlgeschlagen: ", "Saving failed: "),
        ("Lesen fehlgeschlagen: ", "Reading failed: "),
        ("JSON-Fehler: ", "JSON error: "),
        ("JPEG für PDF fehlgeschlagen: ", "JPEG for PDF failed: "),
        (
            "Boxplot für PDF fehlgeschlagen: ",
            "Box plot for PDF failed: ",
        ),
        ("Protokoll ungültig: ", "Invalid protocol: "),
        ("GitHub antwortet mit Fehler ", "GitHub returned error "),
        ("Protokoll ", "Protocol "),
    ] {
        if let Some(detail) = text.strip_prefix(de) {
            return format!("{en}{detail}");
        }
    }
    text.to_string()
}

#[macro_export]
macro_rules! tf {
    ($de:literal, $en:literal $(, $arg:expr)*) => {
        if $crate::text::lang() == $crate::text::Lang::De {
            format!($de $(, $arg)*)
        } else {
            format!($en $(, $arg)*)
        }
    };
}

pub use analizez_core::Lang;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_switch_changes_visible_text_and_defaults_back_to_german() {
        set_lang(Lang::En);
        assert_eq!(t("Bild wählen …"), "Choose image …");
        assert_eq!(t("QC-Übersicht"), "QC overview");
        assert_eq!(qc_flag("Maßstab fehlt"), "Scale missing");
        assert_eq!(grade(2), "red");
        set_lang(Lang::De);
        assert_eq!(t("Bild wählen …"), "Bild wählen …");
        assert_eq!(qc_flag("Maßstab fehlt"), "Maßstab fehlt");
        assert_eq!(grade(2), "rot");
    }
}
