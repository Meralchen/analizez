//! In-app help: short topics with a search over German and English text.
//!
//! The handbook stays the full reference. These topics answer the questions a
//! first-time user asks while working, without leaving the program.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Topic {
    pub title_de: &'static str,
    pub title_en: &'static str,
    pub body_de: &'static str,
    pub body_en: &'static str,
    pub keys: &'static str,
}

pub const TOPICS: &[Topic] = &[
    Topic {
        title_de: "Erste Schritte",
        title_en: "First steps",
        body_de: "1. Bild wählen oder hierher ziehen. 2. Maßstab setzen. 3. Protokoll wählen. 4. Auswerten. Jeder Schritt lässt sich überspringen. Der Assistent öffnet sich beim ersten Start und über „Erste Schritte“ erneut.",
        body_en: "1. Choose an image or drop it here. 2. Set the scale. 3. Choose a protocol. 4. Analyse. Every step can be skipped. The assistant opens on first start and again from “First steps”.",
        keys: "assistent erster start hilfe beginn guide first start assistant",
    },
    Topic {
        title_de: "Maßstab",
        title_en: "Scale",
        body_de: "Ohne Maßstab sind alle Längen Pixel. Der Maßstab kommt aus den Bilddetails (OME/TIFF) oder aus „Maßstab zeichnen“: zwei Punkte auf einer bekannten Strecke setzen und die Länge in µm eintragen. Ein falscher Maßstab macht Fläche, Dichte und Geschwindigkeit falsch.",
        body_en: "Without a scale all lengths are pixels. The scale comes from image metadata (OME/TIFF) or from “Draw scale”: place two points on a known distance and enter its length in µm. A wrong scale makes area, density and speed wrong.",
        keys: "maßstab scale µm pixel calibration kalibrierung",
    },
    Topic {
        title_de: "Schwellenverfahren",
        title_en: "Threshold methods",
        body_de: "Otsu ist der Standard. Triangle, Yen, Li und Huang können bei ungleichem Hintergrund oder schwachem Kontrast besser passen. „Verfahren vergleichen“ zeigt Schwelle, Objektzahl, Fläche und IoU/Dice gegen Otsu. Kein Verfahren wird automatisch als richtig gesetzt. Bei ungleichem Hintergrund erscheint eine Warnung.",
        body_en: "Otsu is the default. Triangle, Yen, Li and Huang can work better with uneven background or weak contrast. “Compare methods” shows threshold, object count, area and IoU/Dice against Otsu. No method is marked as correct automatically. An uneven background raises a warning.",
        keys: "schwelle threshold otsu triangle yen li huang hintergrund background iou dice",
    },
    Topic {
        title_de: "Bild verbessern",
        title_en: "Improve image",
        body_de: "„Bild verbessern“ schärft und entrauscht die Vorschau. Der Schärfen-Regler reicht von 0 bis 100 %, beim Entrauschen gibt es Leicht und Mittel. „Differenzbild“ zeigt, was sich ändert. Das Originalbild bleibt unverändert; Messung, Tabelle, Export und Bericht nutzen immer das Original. Die Verbesserung hilft nur beim Beurteilen der gelben Ringe, sie erzeugt keine besseren Messwerte.",
        body_en: "“Improve image” sharpens and denoises the preview. The sharpen slider goes from 0 to 100%; denoising has Light and Medium. “Difference image” shows what changes. The original image stays unchanged; measurement, table, export and report always use the original. The enhancement only helps to judge the yellow rings; it does not create better measurements.",
        keys: "bild verbessern schärfen schaerfen entrauschen denoise differenz difference vorschau preview unschärfe blur",
    },
    Topic {
        title_de: "Aus der Prüfliste lernen",
        title_en: "Learn from the review list",
        body_de: "Jede Entscheidung „Objekt“ oder „Kein Objekt“ wird lokal gespeichert. Ab vier bestätigten und vier aussortierten Objekten baut das Programm ein einfaches Modell aus Durchmesser, Rundheit, Solidität und Helligkeit. Der Schalter „Aus meinen Entscheidungen vorsortieren“ sortiert die Prüfliste: wahrscheinliche Objekte zuerst. Kein Objekt wird gelöscht, offene Kandidaten bleiben in der Liste, und die Zählung ändert sich nicht. „Lernen zurücksetzen“ löscht die Entscheidungen. Die Datei bleibt auf diesem Rechner.",
        body_en: "Every “Object” or “Not an object” decision is stored locally. From four confirmed and four rejected objects the program builds a simple model from diameter, roundness, solidity and brightness. The switch “Pre-sort from my decisions” orders the review list: likely objects first. No object is deleted, open candidates stay in the list and the count does not change. “Reset learning” deletes the decisions. The file stays on this computer.",
        keys: "lernen learning prüfliste review vorsortieren sort entscheidungen decisions modell model zurücksetzen reset",
    },
    Topic {
        title_de: "Hintergrund und Shading",
        title_en: "Background and shading",
        body_de: "Flat-Field gleicht eine unruhige Beleuchtung aus. Die Vorschau zeigt vorher/nachher. Das ist eine Näherung aus dem Bild selbst, kein kalibrierter Referenz- oder Dark-Frame-Abgleich. Für Publikationsdaten eine Referenzaufnahme verwenden.",
        body_en: "Flat-field corrects uneven illumination. The preview shows before/after. This is an estimate from the image itself, not a calibrated reference or dark-frame correction. Use a reference image for publication data.",
        keys: "flat field shading hintergrund beleuchtung background correction",
    },
    Topic {
        title_de: "Kolokalisation",
        title_en: "Colocalization",
        body_de: "Pearson beschreibt den Zusammenhang über alle Pixel. Manders M1/M2 beschreibt den Anteil eines Kanals über seiner Schwelle. Costes senkt die Schwellen automatisch und prüft mit zufällig verschobenen Blöcken, ob der Zusammenhang auch zufällig entstehen könnte. Der p-Wert ist klein, wenn die Kolokalisation nicht zufällig ist. Das Streudiagramm zeigt die Schwellenlinien, das 2D-Histogramm die Häufigkeit der Wertepaare.",
        body_en: "Pearson describes the relation over all pixels. Manders M1/M2 describes the fraction of one channel above its threshold. Costes lowers the thresholds automatically and tests with randomly shifted blocks whether the relation could arise by chance. The p-value is small when colocalization is not random. The scatter plot shows the threshold lines; the 2D histogram shows how often value pairs occur.",
        keys: "kolokalisation colocalization costes manders pearson scatter streudiagramm histogram p-wert",
    },
    Topic {
        title_de: "Linienprofil",
        title_en: "Line profile",
        body_de: "„Linienprofil“ wählen, zwei Punkte im Bild setzen. Das Profil zeigt die Intensität entlang der Linie, gemittelt über die eingestellte Breite. Die Distanz steht in µm, wenn ein Maßstab gesetzt ist, sonst in px. Das Profil wird nicht geglättet.",
        body_en: "Choose “Line profile” and place two points on the image. The profile shows intensity along the line, averaged over the set width. Distance is in µm when a scale is set, otherwise in px. The profile is not smoothed.",
        keys: "linie line profile profil intensität intensity µm distanz",
    },
    Topic {
        title_de: "Objekttabelle",
        title_en: "Object table",
        body_de: "Die Tabelle zeigt Größe, Form und Intensität pro Objekt. Spaltenkopf sortiert, Filter grenzen nach Nummer, Durchmesser, Gruppe und Form ein. „Excel“ schreibt eine echte .xlsx-Datei mit Einheiten. Die Anzeige ist auf 2000 Zeilen begrenzt; der Export ist vollständig.",
        body_en: "The table shows size, shape and intensity per object. Click a column head to sort; filters narrow by number, diameter, group and shape. “Excel” writes a real .xlsx file with units. The view stops at 2000 rows; the export is complete.",
        keys: "tabelle table objekte objects excel csv filter sortieren sort einheiten",
    },
    Topic {
        title_de: "ROIs speichern und übertragen",
        title_en: "Save and transfer ROIs",
        body_de: "Regionen können einen Namen bekommen. „ROI-Satz speichern“ legt alle Regionen als JSON ab, „ROI-Satz laden“ holt sie zurück. „Auf Bild übertragen“ skaliert den Satz auf die Größe des aktuellen Bildes und warnt bei stark abweichendem Seitenverhältnis.",
        body_en: "Regions can have a name. “Save ROI set” stores all regions as JSON; “Load ROI set” restores them. “Transfer to image” scales the set to the current image size and warns when the aspect ratio differs strongly.",
        keys: "roi regionen regionen speichern laden übertragen transfer name",
    },
    Topic {
        title_de: "Zeitreihe und Tracking",
        title_en: "Time series and tracking",
        body_de: "„Zeitreihe“ öffnet einen Ordner mit Frames in Namensreihenfolge. Jedes Frame wird mit den aktuellen Einstellungen gemessen. Objekte werden über Frames verfolgt, wenn sie sich höchstens um die eingestellte Strecke bewegen. Die Tabelle zeigt Strecke, Geschwindigkeit und Flächenänderung. Teilungen und Lücken sind als neue Spur sichtbar.",
        body_en: "“Time series” opens a folder of frames in name order. Each frame is measured with the current settings. Objects are tracked across frames when they move no more than the set distance. The table shows path length, speed and area change. Splits and gaps appear as a new track.",
        keys: "zeitreihe time series tracking track bewegung speed geschwindigkeit frames",
    },
    Topic {
        title_de: "Z-Stapel",
        title_en: "Z-stack",
        body_de: "Bei mehreren Ebenen zeigt der Ebenenregler eine einzelne Schicht. Max-, Summen- und Mittelwert-Projektion fassen den Stapel zusammen. Die Orthogonalansicht zeigt XZ und YZ an der Mausposition. Das Volumen aus Projektionsfläche mal Schichtdicke ist eine Schätzung, kein Voxelvolumen.",
        body_en: "With several planes the plane slider shows one slice. Max, sum and mean projections combine the stack. The orthogonal view shows XZ and YZ at the cursor. Volume from projected area times slice thickness is an estimate, not a voxel volume.",
        keys: "z-stapel stack orthogonal xz yz projektion projection ebene slice",
    },
    Topic {
        title_de: "Statistik",
        title_en: "Statistics",
        body_de: "Der Gruppenvergleich nutzt Kruskal-Wallis mit Dunn und Holm-Korrektur. Bei zwei Gruppen kommen Welch-t-Test und Mann-Whitney dazu. Angezeigt werden 95-%-Konfidenzintervall, Cohen d, Hedges g und Epsilon². Bei weniger als fünf Werten pro Gruppe warnt das Programm: der Test ist dann wenig belastbar.",
        body_en: "Group comparison uses Kruskal-Wallis with Dunn and Holm correction. For two groups the Welch t-test and Mann-Whitney are added. The program shows the 95% confidence interval, Cohen d, Hedges g and epsilon squared. With fewer than five values per group it warns that the test is weak.",
        keys: "statistik statistics kruskal dunn holm p wert konfidenz ci effektgröße violin boxplot",
    },
    Topic {
        title_de: "Projektdatei und Bericht",
        title_en: "Project file and report",
        body_de: "„Projekt speichern“ legt Bildpfad, Prüfsumme, alle Einstellungen, ROIs, Kanäle und Statistik-Eingaben in einer JSON-Datei ab. „Projekt laden“ stellt sie wieder her. Der PDF-Bericht enthält Datum, Version, Bilddatei, Prüfsumme und alle Messparameter.",
        body_en: "“Save project” stores image path, checksum, all settings, ROIs, channels and statistics input in one JSON file. “Load project” restores them. The PDF report contains date, version, image file, checksum and all measurement parameters.",
        keys: "projekt project speichern laden report bericht reproduzierbar datum version prüfsumme",
    },
    Topic {
        title_de: "Abbildung als PDF oder SVG",
        title_en: "Figure as PDF or SVG",
        body_de: "„Abbildung PDF“ und „Abbildung SVG“ schreiben eine Abbildung mit Titel, Objektkreisen und Maßstabsbalken. Der Balken nutzt eine 1-2-5-Reihe und höchstens 20 % der Bildbreite. Ohne Maßstab steht px am Balken.",
        body_en: "“Figure PDF” and “Figure SVG” write a figure with title, object circles and a scale bar. The bar uses a 1-2-5 series and at most 20% of the image width. Without a scale the bar says px.",
        keys: "abbildung figure pdf svg maßstabsbalken scale bar publikation",
    },
    Topic {
        title_de: "Fiji-Abgleich",
        title_en: "Fiji comparison",
        body_de: "Der Abgleich stellt die Mediane aus einer Fiji-CSV den eigenen Werten gegenüber. Die Segmentierung ist nicht das MorphoLibJ-Makro: Objektzahl und Fläche können stark abweichen. Einheiten werden nicht stillschweigend umgerechnet. Der Bericht zeigt die Abweichung, er behauptet keine Gleichheit.",
        body_en: "The comparison puts medians from a Fiji CSV next to the app values. The segmentation is not the MorphoLibJ macro: object count and area can differ strongly. Units are not converted silently. The report shows the difference; it does not claim equality.",
        keys: "fiji abgleich vergleich comparison morpholibj makro csv abweichung",
    },
    Topic {
        title_de: "Tastenkürzel",
        title_en: "Keyboard shortcuts",
        body_de: "Strg+O Bild öffnen · Strg+S Projekt speichern · Strg+Umschalt+S Projekt laden · F1 Hilfe · Esc Werkzeug abbrechen · Entf ausgewählte Region löschen · + und − Zoom · Strg+Z zurück.",
        body_en: "Ctrl+O open image · Ctrl+S save project · Ctrl+Shift+S load project · F1 help · Esc cancel tool · Delete selected region · + and − zoom · Ctrl+Z undo.",
        keys: "tastatur keyboard shortcuts kürzel hotkeys strg f1 esc entf",
    },
    Topic {
        title_de: "Letzte Sitzung",
        title_en: "Last session",
        body_de: "Das Programm merkt sich Bild, Maßstab, ROIs, Kanäle, Zoom und Sprache. Beim nächsten Start wird die letzte Sitzung wiederhergestellt, wenn die Bilddatei noch am selben Ort liegt. Fehlt sie, bleibt die Oberfläche leer und die Statuszeile sagt warum.",
        body_en: "The program remembers image, scale, ROIs, channels, zoom and language. On the next start it restores the last session if the image file is still in the same place. If it is missing, the view stays empty and the status line says why.",
        keys: "sitzung session wiederherstellen restore letzte last start",
    },
];

/// Case-insensitive search over titles, body and keywords. An empty query
/// returns every topic.
pub fn filter(query: &str) -> Vec<&'static Topic> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return TOPICS.iter().collect();
    }
    TOPICS
        .iter()
        .filter(|topic| {
            format!(
                "{} {} {} {} {}",
                topic.title_de, topic.title_en, topic.body_de, topic.body_en, topic.keys
            )
            .to_ascii_lowercase()
            .contains(&needle)
        })
        .collect()
}

/// Topics for the shortcut overview, in display order.
pub fn shortcut_topics() -> Vec<&'static Topic> {
    TOPICS
        .iter()
        .filter(|topic| topic.title_de == "Tastenkürzel")
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_topic_has_both_languages_and_keywords() {
        for topic in TOPICS {
            assert!(!topic.title_de.is_empty());
            assert!(!topic.title_en.is_empty());
            assert!(topic.body_de.len() > 40, "{}", topic.title_de);
            assert!(topic.body_en.len() > 40, "{}", topic.title_en);
            assert!(!topic.keys.is_empty());
        }
    }

    #[test]
    fn search_finds_costes_and_shortcuts() {
        let hits = filter("costes");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title_de, "Kolokalisation");
        assert!(filter("F1")
            .iter()
            .any(|topic| topic.title_de == "Tastenkürzel"));
        assert!(filter("z-stapel")
            .iter()
            .any(|topic| topic.title_de == "Z-Stapel"));
    }

    #[test]
    fn empty_search_returns_all_and_unknown_returns_none() {
        assert_eq!(filter("").len(), TOPICS.len());
        assert!(filter("gibt-es-nicht").is_empty());
    }

    #[test]
    fn english_words_find_the_topic() {
        let hits = filter("colocalization");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title_de, "Kolokalisation");
    }

    #[test]
    fn shortcut_helper_returns_one_topic() {
        assert_eq!(shortcut_topics().len(), 1);
    }
}
