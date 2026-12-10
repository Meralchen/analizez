//! Small German/English text catalogue for the native app and the report.
//!
//! German is the source language. The UI passes the exact German string to
//! [`tr`]; English returns the table entry. Unknown strings fall back to German
//! so a missing translation is visible instead of empty.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    De,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Self::De => "de",
            Self::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Self {
        let code = code.trim().to_ascii_lowercase();
        if code == "en" || code.starts_with("en-") {
            Self::En
        } else {
            Self::De
        }
    }
}

/// Replace `{}` placeholders from left to right.
pub fn fill(lang: Lang, de: &'static str, en: &'static str, args: &[String]) -> String {
    let template = if lang == Lang::En { en } else { de };
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    for arg in args {
        if let Some(position) = rest.find("{}") {
            out.push_str(&rest[..position]);
            out.push_str(arg);
            rest = &rest[position + 2..];
        } else {
            break;
        }
    }
    out.push_str(rest);
    out
}

/// English entry for a runtime string, if the catalogue has one.
pub fn english(de: &str) -> Option<&'static str> {
    DICT.iter()
        .find(|(key, _)| *key == de)
        .map(|(_, value)| *value)
}

pub fn tr(lang: Lang, de: &'static str) -> &'static str {
    if lang == Lang::De {
        return de;
    }
    DICT.iter()
        .find(|(key, _)| *key == de)
        .map(|(_, value)| *value)
        .unwrap_or(de)
}

/// Translate one QC flag. A joined flag list is translated item by item.
pub fn qc_flag(lang: Lang, german_flag: &str) -> String {
    if lang == Lang::De {
        return german_flag.to_string();
    }
    if german_flag.contains("; ") {
        return german_flag
            .split("; ")
            .map(|part| qc_flag(lang, part))
            .collect::<Vec<_>>()
            .join("; ");
    }
    match german_flag {
        "Bild zu klein" => "Image too small".to_string(),
        "Maßstab fehlt" => "Scale missing".to_string(),
        "Bild unscharf" => "Image out of focus".to_string(),
        "Fokus prüfen" => "Check focus".to_string(),
        "Überbelichtet" => "Overexposed".to_string(),
        "Unterbelichtet" => "Underexposed".to_string(),
        "Zu wenige Objekte" => "Too few objects".to_string(),
        "Viele Objekte am Rand" => "Many objects at the edge".to_string(),
        "keine Warnung" => "no warning".to_string(),
        other => other.to_string(),
    }
}

pub fn grade(lang: Lang, grade: u8) -> &'static str {
    match (lang, grade) {
        (Lang::De, 0) => "grün",
        (Lang::De, 1) => "gelb",
        (Lang::De, _) => "rot",
        (Lang::En, 0) => "green",
        (Lang::En, 1) => "yellow",
        (Lang::En, _) => "red",
    }
}

/// Exact German string to natural lab English.
///
/// Keep placeholders (`{}`, `{name}`, `{:.2}`) unchanged. Entries with only
/// `{}` placeholders are checked in the tests.
static DICT: &[(&str, &str)] = &[
    // General, navigation and sidebar
    ("Fettkugeln und Partikel in Mikroskopbildern messen",
     "Measure fat droplets and particles in microscopy images"),
    ("analizez ist aus dem Fiji-Makro meiner Schwester entstanden. Ein Lichtmikroskop zeigt Fetttröpfchen und Partikel, keine einzelnen Moleküle. Alle Berechnungen laufen lokal, die Bilder bleiben auf diesem Gerät.",
     "analizez grew out of my sister's Fiji macro. A light microscope shows fat droplets and particles, not single molecules. All calculations run locally; the images stay on this device."),
    ("Alpha v{}", "Alpha v{}"),
    ("Analyse", "Analysis"),
    ("KI", "AI"),
    ("Stapel-QC", "Stack QC"),
    ("Helles Design", "Light theme"),
    ("Dunkles Design", "Dark theme"),
    ("BILD", "IMAGE"),
    ("Bild wählen …", "Choose image …"),
    ("Beispielbild laden", "Load demo image"),
    ("Zurücksetzen", "Reset"),
    ("Ebene", "Plane"),
    ("Z-Stapel oder Kanal: eine Ebene auswählen",
     "Z-stack or channel: select one plane"),
    ("{} Ebenen · Ebene {} von {}", "{} planes · plane {} of {}"),
    ("Max-Projektion", "Max projection"),
    ("Summen-Projektion", "Sum projection"),
    ("MASSSTAB", "SCALE"),
    ("µm pro Pixel", "µm per pixel"),
    ("Übernehmen", "Apply"),
    ("kein Maßstab", "no scale"),
    ("Maßstab zeichnen", "Draw scale"),
    ("Abbruch", "Cancel"),
    ("Zwei Punkte auf einer bekannten Strecke setzen.",
     "Place two points on a known distance."),
    ("Punkt 1 von 2 setzen.", "Place point 1 of 2."),
    ("Punkt 1 gesetzt. Jetzt Punkt 2 setzen.",
     "Point 1 placed. Now place point 2."),
    ("Strecke: {:.1} px. Länge in µm eintragen.",
     "Distance: {:.1} px. Enter the length in µm."),
    ("Strecke in µm", "Distance in µm"),
    ("Setzen", "Set"),
    (" · aus Text", " · from text"),
    (" · prüfen", " · check"),
    ("{} · {:.4} µm/px{}", "{} · {:.4} µm/px{}"),
    ("Bilddetails", "Image details"),
    ("Vergrößerung {magnification}×", "Magnification {magnification}×"),
    ("ROI", "ROI"),
    ("Rechteck", "Rectangle"),
    ("Ellipse", "Ellipse"),
    ("Freihand", "Freehand"),
    ("Als Ausschlussfläche", "As exclusion area"),
    ("Fertig", "Done"),
    ("Klicken setzt Punkte, Doppelklick schließt das Polygon.",
     "Click to add points; double-click closes the polygon."),
    ("Im Bild aufziehen. Mehrere Regionen sind möglich.",
     "Drag on the image. Multiple regions are possible."),
    ("Keine Region gesetzt.", "No region set."),
    ("{} {} · {} px²", "{} {} · {} px²"),
    ("Polygon", "Polygon"),
    ("Region löschen", "Delete region"),
    ("Loch", "Hole"),
    ("Region wiederherstellen", "Restore region"),
    ("Alle löschen", "Delete all"),
    ("Rückgängig", "Undo"),
    ("Maske PNG", "Mask PNG"),
    ("Maske TIFF", "Mask TIFF"),
    ("ROIs als ZIP", "ROIs as ZIP"),
    ("FLAT-FIELD", "FLAT-FIELD"),
    ("Hintergrund beleuchten (Flat-Field)",
     "Correct uneven background (flat-field)"),
    ("Vorschau vorher/nachher", "Before/after preview"),
    ("VOLUMEN (Z-STAPEL)", "VOLUME (Z-STACK)"),
    ("Ebenen in der Datei: {}", "Planes in the file: {}"),
    ("Schichtdicke", "Slice thickness"),
    ("aus Metadaten", "from metadata"),
    ("{:.1} µm² × {:.2} µm = {:.1} µm³",
     "{:.1} µm² × {:.2} µm = {:.1} µm³"),
    ("ERKENNUNG", "DETECTION"),
    ("Kontrast", "Contrast"),
    ("Automatisch", "Automatic"),
    ("Dunkle Kügelchen auf hell", "Dark droplets on light"),
    ("Helle Kügelchen auf dunkel", "Bright droplets on dark"),
    ("Schwelle", "Threshold"),
    ("Min.", "Min."),
    ("Max.", "Max."),
    ("Rundheit", "Roundness"),
    ("1 = Kreis; kleinere Werte lassen unregelmäßige Objekte zu",
     "1 = circle; lower values allow irregular objects"),
    ("Solidität", "Solidity"),
    ("Fläche geteilt durch die Fläche der konvexen Hülle; 1 = kompakt",
     "Area divided by convex hull area; 1 = compact"),
    ("Max. Verhältnis (0 = aus)", "Max ratio (0 = off)"),
    ("Feret max geteilt durch Feret min; kleine Werte fordern runde Objekte",
     "Feret max divided by Feret min; small values require round objects"),
    ("Kanal", "Channel"),
    ("Helligkeit", "Brightness"),
    ("Rot", "Red"),
    ("Grün", "Green"),
    ("Blau", "Blue"),
    ("Zusammenklebende Kügelchen trennen", "Separate touching droplets"),
    ("Unruhigen Hintergrund ausgleichen", "Correct uneven background"),
    ("Angeschnittene Kügelchen am Rand auslassen",
     "Exclude droplets cut at the edge"),
    ("Standard", "Default"),
    ("ANSICHT", "VIEW"),
    ("Schwellenfläche (gelb)", "Threshold area (yellow)"),
    ("Wolkenkarte (blau)", "Cloud map (blue)"),
    ("Nummern anzeigen", "Show numbers"),
    ("Zoom", "Zoom"),
    ("Bild laden, um zu starten.", "Load an image to start."),
    ("Sitzung wiederhergestellt: Bild und ROIs geladen.",
     "Session restored: image and ROIs loaded."),
    ("Sitzung wiederhergestellt: Bild und Einstellungen geladen.",
     "Session restored: image and settings loaded."),
    ("Beispielbild", "Demo image"),
    ("Beispiel-Maßstab", "Demo scale"),
    ("Beispielbild mit Wolken. Analyse läuft …",
     "Demo image with clouds. Analysis is running …"),
    ("Mikroskopbild hier ablegen", "Drop a microscopy image here"),
    ("Das Programm findet runde Kügelchen, misst sie und zeigt die Wolkenstruktur.",
     "The program finds round droplets, measures them and shows the cloud structure."),
    ("Bild wählen", "Choose image"),
    ("Beispiel ansehen", "View demo"),
    ("JPEG, PNG oder WebP · bleibt lokal im Programm",
     "JPEG, PNG or WebP · stays local in the program"),

    // QC view
    ("QC-Übersicht", "QC overview"),
    ("Ampel pro Bild. Klick auf den Namen öffnet das Bild.",
     "Traffic light per image. Click a name to open the image."),
    ("Noch keine Stapelauswertung. Links unter Stapelverarbeitung einen Ordner starten.",
     "No stack analysis yet. Start a folder under Batch processing on the left."),
    ("Nur problematische Bilder", "Only problematic images"),
    ("Alle anzeigen", "Show all"),
    ("Ampel", "Traffic light"),
    ("Bild", "Image"),
    ("Objekte", "Objects"),
    ("Grund / Warnung", "Reason / warning"),
    ("Ordner", "Folder"),
    ("{} Bilder · {} rot · {} gelb", "{} images · {} red · {} yellow"),
    ("rot: {}", "red: {}"),
    ("Bilder", "Images"),
    ("keine Warnung", "no warning"),
    ("Bild zu klein", "Image too small"),
    ("Maßstab fehlt", "Scale missing"),
    ("Bild unscharf", "Image out of focus"),
    ("Fokus prüfen", "Check focus"),
    ("Überbelichtet", "Overexposed"),
    ("Unterbelichtet", "Underexposed"),
    ("Zu wenige Objekte", "Too few objects"),
    ("Viele Objekte am Rand", "Many objects at the edge"),

    // Analysis toolbar, results and export
    ("ROI-Werkzeug", "ROI tool"),
    ("Ausschluss", "Exclude"),
    ("{} Region(en)", "{} region(s)"),
    ("Kandidat im Bild anklicken und rechts als Tröpfchen, Kern oder Artefakt labeln.",
     "Click a candidate in the image and label it on the right as droplet, nucleus or artefact."),
    ("dunkle", "dark"),
    ("helle", "bright"),
    ("automatische", "automatic"),
    ("{} Kügelchen · Schwelle {threshold:.0} · {polarity} Objekte · {unit} · {split} Klumpen getrennt",
     "{} droplets · threshold {threshold:.0} · {polarity} objects · {unit} · {split} clusters separated"),
    ("{} Kügelchen · Schwelle {threshold:.0} · {polarity} Objekte · {unit}",
     "{} droplets · threshold {threshold:.0} · {polarity} objects · {unit}"),
    ("{count} Kügelchen · Schwelle {threshold:.0} · {polarity} Objekte · {unit} · {split} Klumpen getrennt",
     "{count} droplets · threshold {threshold:.0} · {polarity} objects · {unit} · {split} clusters separated"),
    ("{count} Kügelchen · Schwelle {threshold:.0} · {polarity} Objekte · {unit}",
     "{count} droplets · threshold {threshold:.0} · {polarity} objects · {unit}"),
    ("PROTEIN & KOLOKALISATION", "PROTEIN & COLOCALISATION"),
    ("Protein-Kanal", "Protein channel"),
    ("Positiv ab Verhältnis", "Positive above ratio"),
    ("Tröpfchen ist positiv, wenn seine mittlere Intensität mindestens so viel Mal über dem Ring um das Tröpfchen liegt",
     "A droplet is positive when its mean intensity is at least this many times the ring around it"),
    ("Protein im Tröpfchen messen", "Measure protein in droplets"),
    ("Innen {:.0} · Hintergrund {:.0} · Verhältnis {:.2} · positiv {}/{} ({:.0} %)",
     "Inside {:.0} · background {:.0} · ratio {:.2} · positive {}/{} ({:.0} %)"),
    ("Schwelle A", "Threshold A"),
    ("Schwelle B", "Threshold B"),
    ("Kolokalisation berechnen", "Calculate colocalisation"),
    ("Kanäle ausrichten", "Align channels"),
    ("Verschiebt Grün per Kreuzkorrelation auf Rot",
     "Align green to red by cross-correlation"),
    ("Pearson {:.3} · M1 {:.2} · M2 {:.2} · Overlap {:.3}",
     "Pearson {:.3} · M1 {:.2} · M2 {:.2} · overlap {:.3}"),
    ("Erst analysieren, dann Protein messen.",
     "Analyse first, then measure protein."),
    ("Bitte zwei Messreihen mit Werten eingeben.",
     "Please enter two series with values."),
    ("Mindestens eine Gruppe ist zu klein. Der Test braucht zwei Werte pro Gruppe.",
     "At least one group is too small. The test needs two values per group."),
    ("Bitte zwei verschiedene Kanäle wählen.",
     "Please choose two different channels."),
    ("STAPELVERARBEITUNG", "BATCH PROCESSING"),
    ("Abbrechen", "Cancel"),
    ("Ganzen Ordner auswerten …", "Analyse whole folder …"),
    ("Alle Bilder im Ordner mit den aktuellen Einstellungen messen",
     "Measure all images in the folder with the current settings"),
    ("oder Ordnerpfad", "or folder path"),
    ("Start", "Start"),
    ("Starte Ordner: {}", "Starting folder: {}"),
    ("{done}/{total} · {current}", "{done}/{total} · {current}"),
    ("Fertig: {} Bilder, {} Objekte{} · CSVs im Ordner",
     "Done: {} images, {} objects{} · CSVs in the folder"),
    (", {} Fehler", ", {} errors"),
    ("Stapel abgebrochen: {error}", "Batch cancelled: {error}"),
    ("Einstellungen zurückgenommen.", "Settings restored."),
    ("PROTOKOLL", "PROTOCOL"),
    ("Einstellungen als JSON sichern, damit eine Auswertung reproduzierbar bleibt.",
     "Save settings as JSON so an analysis stays reproducible."),
    ("Blindmodus (Name verbergen)", "Blind mode (hide name)"),
    ("Gruppe", "Group"),
    ("Protokoll speichern …", "Save protocol …"),
    ("Protokoll gespeichert: {}", "Protocol saved: {}"),
    ("Protokoll laden …", "Load protocol …"),
    ("Protokoll geladen.", "Protocol loaded."),
    ("Fiji-CSV laden …", "Load Fiji CSV …"),
    ("Fiji-CSV", "Fiji CSV"),
    ("Fiji-CSV: {} Zeilen, {} Spalten. Spalten unten zuordnen.",
     "Fiji CSV: {} rows, {} columns. Assign columns below."),
    ("Fiji-Tabelle: {}", "Fiji table: {}"),
    ("Fläche", "Area"),
    ("D_eq", "D_eq"),
    ("keine", "none"),
    ("Kennzahl", "Metric"),
    ("analizez Median", "analizez median"),
    ("Fiji Median", "Fiji median"),
    ("Abweichung", "Difference"),
    ("kein eigenes Ergebnis", "no own result"),
    ("Fiji-Mittelwerte werden nicht automatisch umgerechnet. Maßstab und Einheit prüfen.",
     "Fiji means are not converted automatically. Check scale and unit."),
    ("Gruppenvergleich", "Group comparison"),
    ("Werte je Gruppe, getrennt durch Komma oder Leerzeichen.",
     "Values per group, separated by comma or space."),
    ("Gruppe A", "Group A"),
    ("Gruppe B", "Group B"),
    ("Vergleichen", "Compare"),
    ("Bitte mindestens zwei Werte je Gruppe eingeben.",
     "Please enter at least two values per group."),
    ("A: n={} · {:.2} ± {:.2} · Median {:.2}",
     "A: n={} · {:.2} ± {:.2} · median {:.2}"),
    ("B: n={} · {:.2} ± {:.2} · Median {:.2}",
     "B: n={} · {:.2} ± {:.2} · median {:.2}"),
    ("Cohen d {:.2} · Mann-Whitney p {:.4} · t-Test p {:.4}",
     "Cohen d {:.2} · Mann-Whitney p {:.4} · t-test p {:.4}"),
    ("Boxplot als PNG", "Box plot as PNG"),
    ("Boxplot: {}", "Box plot: {}"),
    ("aus Protokoll", "from protocol"),
    ("Bild konnte nicht gelesen werden: {error}",
     "Image could not be read: {error}"),
    ("Bild geladen. Suche Kügelchen …",
     "Image loaded. Searching for droplets …"),
    ("Ebene konnte nicht gelesen werden: {error}",
     "Plane could not be read: {error}"),
    ("manuell", "manual"),
    ("Maßstab: zwei Punkte auf einer bekannten Strecke anklicken.",
     "Scale: click two points on a known distance."),
    ("Maßstab abgebrochen.", "Scale cancelled."),
    ("Bitte zuerst zwei Punkte setzen.", "Please place two points first."),
    ("Bitte eine Länge in µm eintragen.", "Please enter a length in µm."),
    ("Die Strecke ist zu kurz. Bitte weiter auseinander klicken.",
     "The distance is too short. Click farther apart."),
    ("aus gezeichneter Strecke", "from drawn distance"),
    ("Bitte zuerst ein Bild laden.", "Please load an image first."),
    ("Keine ROI gesetzt. Bitte zuerst eine Region zeichnen.",
     "No ROI set. Please draw a region first."),
    ("ROI-Maske ({}): {}", "ROI mask ({}): {}"),
    ("Maske speichern fehlgeschlagen: {error}",
     "Mask could not be saved: {error}"),
    ("{} ROIs als ImageJ-ZIP: {}", "{} ROIs as ImageJ ZIP: {}"),
    ("ROI-ZIP speichern fehlgeschlagen: {error}",
     "ROI ZIP could not be saved: {error}"),
    ("Flat-Field angewendet (Radius {} px).",
     "Flat-field applied (radius {} px)."),
    ("Flat-Field aus: Originalbild wiederhergestellt.",
     "Flat-field off: original image restored."),
    ("Flat-Field: vorher / nachher", "Flat-field: before / after"),
    ("Links Original, rechts mit Hintergrundausgleich.",
     "Original on the left, corrected on the right."),
    ("Vorher", "Before"),
    ("Nachher", "After"),
    ("Für die Projektion wird eine Bilddatei gebraucht.",
     "An image file is needed for the projection."),
    ("Ebene {} nicht lesbar: {error}", "Plane {} cannot be read: {error}"),
    ("Projektion aus {} Ebenen.", "Projection from {} planes."),
    ("Kanäle stehen schon übereinander (Score {score:.3}).",
     "Channels are already aligned (score {score:.3})."),
    ("Grün um ({dx}, {dy}) px verschoben · Score {score:.3}",
     "Green shifted by ({dx}, {dy}) px · score {score:.3}"),
    ("Messwerte als CSV", "Measurements as CSV"),
    ("CSV-Tabelle", "CSV table"),
    ("CSV", "CSV"),
    ("Gespeichert: {}", "Saved: {}"),
    ("Kennzahlen als CSV", "Summary metrics as CSV"),
    ("GraphPad/Prism CSV", "GraphPad/Prism CSV"),
    ("Bild als PNG", "Image as PNG"),
    ("PNG-Bild", "PNG image"),
    ("PDF-Bericht", "PDF report"),
    ("PDF", "PDF"),
    ("PNG", "PNG"),
    ("TIFF", "TIFF"),
    ("ZIP", "ZIP"),
    ("Methodentext kopieren", "Copy methods text"),
    ("Methodentext in die Zwischenablage kopiert.",
     "Methods text copied to the clipboard."),
    ("Zweimal prüfen", "Check twice"),
    ("Wiederholung: {} / {} Objekte · max. Verschiebung {:.3} px · {} · Prüfsumme {}",
     "Repeat: {} / {} objects · max. shift {:.3} px · {} · checksum {}"),
    ("identisch", "identical"),
    ("abweichend", "different"),
    ("Kügelchen", "Droplets"),
    ("Ø Durchmesser", "Ø diameter"),
    ("Median", "Median"),
    ("D10 / D50 / D90", "D10 / D50 / D90"),
    ("Bedeckung", "Coverage"),
    ("Dichte", "Density"),
    ("QC: {}", "QC: {}"),
    ("Fokus {:.0} · gesättigt {:.1} % · Randobjekte {} · {}",
     "Focus {:.0} · saturated {:.1} % · edge objects {} · {}"),
    ("Größenverteilung", "Size distribution"),
    ("Keine Werte. Schwelle oder Mindestgröße ändern.",
     "No values. Change the threshold or minimum size."),
    ("n = {} · Median {} {} · Klasse {} {}",
     "n = {} · median {} {} · class {} {}"),
    ("Wolkenstruktur", "Cloud structure"),
    ("geklumpt", "clustered"),
    ("zufällig", "random"),
    ("gleichmäßig", "uniform"),
    ("zu wenige", "too few"),
    ("Clark-Evans (R)", "Clark-Evans (R)"),
    ("Gruppen", "Groups"),
    ("Größte Gruppe", "Largest group"),
    ("Streuung 8×8", "Spread 8×8"),
    ("Mittlerer Abstand {} {}. R < 0,95 = Wolken, R ≈ 1 = Zufall, R > 1,1 = gleichmäßig.",
     "Mean distance {} {}. R < 0.95 = clustered, R ≈ 1 = random, R > 1.1 = uniform."),
    ("Ripley's K", "Ripley's K"),
    ("L(r) − r über dem Abstand r: positiv = Klumpen, nahe 0 = zufällig, negativ = gleichmäßig.",
     "L(r) − r against distance r: positive = clusters, near 0 = random, negative = uniform."),
    ("Messwerte", "Measurements"),
    ("{} Zeilen", "{} rows"),
    ("Nr.", "No."),
    ("Feret min–max", "Feret min–max"),
    ("Umfang", "Perimeter"),
    ("Aspekt", "Aspect"),
    ("Mittel", "Mean"),
    ("Max", "Max"),
    ("≈ bedeutet: Das Kügelchen steckte in einem Klumpen. Der Durchmesser ist geschätzt.",
     "≈ means the droplet was inside a cluster. The diameter is estimated."),
    ("Ampel pro Bild", "Traffic light per image"),
    ("Pearson", "Pearson"),
    ("rot", "red"),
    ("gelb", "yellow"),
    ("grün", "green"),

    // AI panel
    ("Modell geladen. Markiere weitere Beispiele oder prüfe die Genauigkeit.",
     "Model loaded. Label more examples or check the accuracy."),
    ("Noch keine Markierungen. Klicke im Bild auf einen Kandidaten.",
     "No labels yet. Click a candidate in the image."),
    ("{} Markierungen geladen.", "{} labels loaded."),
    ("KI-Training", "AI training"),
    ("Kandidaten bewerten. Das Modell markiert nur Kandidaten; die Messung bleibt klassisch.",
     "Rate candidates. The model only flags candidates; measurement stays classical."),
    ("Kandidat Nr. {}", "Candidate No. {}"),
    ("Ø {:.1} px · Rundheit {:.2}{}", "Ø {:.1} px · roundness {:.2}{}"),
    (" · geschätzt", " · estimated"),
    ("Tröpfchen", "Droplet"),
    ("kein Tröpfchen", "No droplet"),
    ("Kern", "Nucleus"),
    ("Artefakt", "Artefact"),
    ("Klicke im Bild auf ein Kügelchen, um es zu bewerten.",
     "Click a droplet in the image to rate it."),
    ("Markiert: {positives} Tröpfchen · {negatives} andere",
     "Labelled: {positives} droplets · {negatives} other"),
    ("Für die Prüfung müssen die Beispiele aus mindestens zwei Bildern kommen.",
     "The examples for the test must come from at least two images."),
    ("Modell trainieren", "Train model"),
    ("Genauigkeit: {:.0} % (Training {:.0} %)",
     "Accuracy: {:.0} % (training {:.0} %)"),
    ("Prüfbilder: {} Tröpfchen, {} andere",
     "Test images: {} droplets, {} other"),
    ("Modell aktiv", "Model active"),
    ("Sicherheit", "Confidence"),
    ("Noch kein Modell trainiert.", "No model trained yet."),
    ("Daten als CSV exportieren", "Export data as CSV"),
    ("Modell speichern", "Save model"),
    ("Modell laden", "Load model"),
    ("Markiert: {kind} · {positives} Tröpfchen, {negatives} andere. Modell neu trainieren.",
     "Labelled: {kind} · {positives} droplets, {negatives} other. Train the model again."),
    ("{} Speichern fehlgeschlagen: {error}", "{} could not be saved: {error}"),
    ("Modell trainiert, aber nicht gespeichert: {error}",
     "Model trained but not saved: {error}"),
    ("Modell trainiert: {:.0} % Genauigkeit. Aktiviere es für den Filter.",
     "Model trained: {:.0} % accuracy. Activate it for the filter."),
    ("Export abgebrochen.", "Export cancelled."),
    ("CSV gespeichert: {}", "CSV saved: {}"),
    ("CSV nicht gespeichert: {error}", "CSV not saved: {error}"),
    ("Modell gespeichert.", "Model saved."),
    ("Kein Datenordner gefunden.", "No data folder found."),
    ("Modell geladen. Genauigkeit unbekannt; bitte neu prüfen.",
     "Model loaded. Accuracy unknown; please check again."),
    ("Modell nicht geladen: {error}", "Model not loaded: {error}"),
    ("Bild laden, um Kandidaten zu labeln.",
     "Load an image to label candidates."),
    ("Erst ein Bild analysieren.", "Analyse an image first."),
    ("KI-Vergleich: {accepted} von {} Kandidaten akzeptiert · grün = akzeptiert, rot = vom Modell verworfen",
     "AI comparison: {accepted} of {} candidates accepted · green = accepted, red = rejected by the model"),
    ("Protein Verhältnis", "Protein ratio"),
    ("Positive Tröpfchen", "Positive droplets"),
    ("Manders M1", "Manders M1"),
    ("Manders M2", "Manders M2"),
    ("Overlap", "Overlap"),

    // Update panel
    ("Die Update-Prüfung wurde beendet.", "The update check was stopped."),
    ("APP", "APP"),
    ("Alpha v{current} · nativ", "Alpha v{current} · native"),
    ("Suche …", "Searching …"),
    ("Nach Update suchen", "Check for update"),
    ("Noch nicht geprüft.", "Not checked yet."),
    ("Suche nach Update …", "Checking for update …"),
    ("Du hast die neueste Version.", "You have the latest version."),
    ("Version {} ist verfügbar.", "Version {} is available."),
    ("Release öffnen", "Open release"),
    ("Kein öffentliches Release gefunden. Ist das Repository öffentlich?",
     "No public release found. Is the repository public?"),
    ("GitHub hat die Anfrage begrenzt. Bitte später erneut versuchen.",
     "GitHub limited the request. Please try again later."),
    ("GitHub antwortet mit Fehler {code}.", "GitHub returned error {code}."),
    ("Keine Verbindung zu GitHub.", "No connection to GitHub."),
    ("Die GitHub-Antwort war nicht lesbar.", "The GitHub response was not readable."),
    ("Die eigene Alpha-Version ist ungültig.", "The own alpha version is invalid."),
    ("Das neueste Release enthält keine Download-Adresse.",
     "The latest release has no download address."),

    // Stage and batch status
    ("Bild (blind)", "Image (blind)"),
    ("{} × {} px · Vorschau {} × {} px", "{} × {} px · preview {} × {} px"),
    ("Nr. {} · Ø {:.2} {}", "No. {} · Ø {:.2} {}"),
    ("Wolke", "Cloud"),
    ("Werkzeuge", "Tools"),
    ("Schwellen vergleichen …", "Compare thresholds …"),
    ("Kolokalisation …", "Colocalization …"),
    ("Linienprofil …", "Line profile …"),
    ("Zeitreihe und Tracking …", "Time series and tracking …"),
    ("Orthogonalansicht …", "Orthogonal view …"),
    ("Flat-Field vorher/nachher …", "Flat-field before/after …"),
    ("Hilfe und Suche …", "Help and search …"),

    ("Ordner nicht lesbar: {error}", "Folder cannot be read: {error}"),
    ("Keine Bilddateien im Ordner gefunden.", "No image files found in the folder."),
    ("Protokoll", "Protocol"),
    ("{name}: {error}", "{name}: {error}"),
    ("CSV schreiben fehlgeschlagen: {error}", "Writing CSV failed: {error}"),
    ("Bild nicht lesbar: {error}", "Image cannot be read: {error}"),

    // Report and PDF
    ("analizez – Auswertungsbericht", "analizez – Evaluation report"),
    ("Bild: {image_name}", "Image: {image_name}"),
    ("Bildgröße: {} × {} px", "Image size: {} × {} px"),
    ("Maßstab: {:.5} µm pro Analyse-Pixel", "Scale: {:.5} µm per analysis pixel"),
    ("Maßstab: nicht gesetzt (Angaben in Pixel)",
     "Scale: not set (values in pixels)"),
    ("Schwelle: {} Offset | Polarität: {:?} | Kanal: {:?}",
     "Threshold: {} offset | polarity: {:?} | channel: {:?}"),
    ("Filter: min Ø {:.1} px, max Ø {:.1} px, Rundheit {:.2}, Solidität {:.2}",
     "Filter: min Ø {:.1} px, max Ø {:.1} px, roundness {:.2}, solidity {:.2}"),
    ("Objekte: {}", "Objects: {}"),
    ("Durchmesser: Mittel {:.2} | Median {:.2} | SD {:.2} | CV {:.1} %",
     "Diameter: mean {:.2} | median {:.2} | SD {:.2} | CV {:.1} %"),
    ("D10 {:.2} | D50 {:.2} | D90 {:.2}", "D10 {:.2} | D50 {:.2} | D90 {:.2}"),
    ("Bedeckung: {:.2} % | Dichte: {:.1} pro mm²",
     "Coverage: {:.2} % | density: {:.1} per mm²"),
    ("QC: {} | Fokus {:.0} | gesättigt {:.1} % | Randobjekte {} | {}",
     "QC: {} | focus {:.0} | saturated {:.1} % | edge objects {} | {}"),
    ("Flat-Field: Hintergrundausgleich vor der Messung angewendet.",
     "Flat-field: background correction applied before measurement."),
    ("Volumen: Fläche {:.1} µm² × {} Schichten × {:.2} µm = {:.1} µm³",
     "Volume: area {:.1} µm² × {} slices × {:.2} µm = {:.1} µm³"),
    ("Wiederholung: {} / {} Objekte | max. Verschiebung {:.3} px | {}",
     "Repeat: {} / {} objects | max. shift {:.3} px | {}"),
    ("Prüfsumme: {fingerprint}", "Checksum: {fingerprint}"),
    ("Gruppe {}: n={} Median {:.2} | Gruppe {}: n={} Median {:.2}",
     "Group {}: n={} median {:.2} | group {}: n={} median {:.2}"),
    ("Vergleich: Cohen d {:.2} | Mann-Whitney p {:.4} | Welch p {:.4}",
     "Comparison: Cohen d {:.2} | Mann-Whitney p {:.4} | Welch p {:.4}"),
    ("Methoden", "Methods"),
    ("Statistik und Boxplot", "Statistics and box plot"),
    ("Kein Gruppenvergleich gesetzt.", "No group comparison set."),
    ("Die Box zeigt Median und Quartile; Punkte sind Einzelwerte.",
     "The box shows median and quartiles; points are single values."),
    ("Das Programm misst Kandidaten. Es stellt keine biologische oder medizinische",
     "The program measures candidates. It makes no biological or medical"),
    ("Diagnose. Die Erkennung muss am Kontrollbild geprüft werden.",
     "diagnosis. The detection must be checked on a control image."),
    ("JPEG für PDF fehlgeschlagen: {error}", "JPEG for PDF failed: {error}"),
    ("Boxplot für PDF fehlgeschlagen: {error}", "Box plot for PDF failed: {error}"),
    ("PDF schreiben fehlgeschlagen: {error}", "Writing PDF failed: {error}"),
    ("{}: n={}, Median {:.2}, IQR {:.2} bis {:.2}",
     "{}: n={}, median {:.2}, IQR {:.2} to {:.2}"),

    // Methods text
    ("{value:.4} µm/Pixel", "{value:.4} µm/pixel"),
    ("ohne hinterlegten Maßstab (Angaben in Pixel)",
     "without a stored scale (values in pixels)"),
    ("dunkle Objekte auf hellem Grund", "dark objects on a light background"),
    ("helle Objekte auf dunklem Grund", "bright objects on a dark background"),
    ("automatisch bestimmte Objekte", "automatically detected objects"),
    ("Helligkeitskanal", "brightness channel"),
    ("Rotkanal", "red channel"),
    ("Grünkanal", "green channel"),
    ("Blaukanal", "blue channel"),
    (", nach Ausgleich des unruhigen Hintergrunds",
     ", after correction of the uneven background"),
    (" und zusammenhängende Objekte mit einer Wasserscheide getrennt",
     " and connected objects were separated by a watershed"),
    (" sowie einem Seitenverhältnis über {:.2}",
     " and an aspect ratio above {:.2}"),
    ("; angeschnittene Objekte am Bildrand wurden nicht gezählt",
     "; objects cut at the image edge were not counted"),
    ("; Objekte am Bildrand wurden mitgezählt",
     "; objects at the image edge were counted"),
    ("Die Bilder wurden mit analizez (Alpha) ausgewertet. Grundlage war der {channel} bei einem Maßstab von {scale}. Nach einer Otsu-Schwellenwertbestimmung wurden {polarity} segmentiert",
     "The images were analysed with analizez (Alpha). The basis was the {channel} at a scale of {scale}. After Otsu thresholding, {polarity} were segmented"),
    ("Gemessen wurden Fläche, äquivalenter Durchmesser, Feret-Durchmesser, Umfang, Rundheit und Solidität. Ausgeschlossen wurden Objekte mit einem Durchmesser unter {:.2} px, über {:.2} px, einer Rundheit unter {:.2} und einer Solidität unter {:.2}",
     "Area, equivalent diameter, Feret diameter, perimeter, roundness and solidity were measured. Objects were excluded below a diameter of {:.2} px, above {:.2} px, below a roundness of {:.2} and below a solidity of {:.2}"),
    ("Insgesamt gingen {count} Objekte in die Auswertung ein. Die Erkennung wurde am Kontrollbild geprüft; die Werte sind Messungen an Bilddaten und keine diagnostische Aussage.",
     "A total of {count} objects entered the analysis. Detection was checked on the control image; the values are measurements of image data and not a diagnostic statement."),

    // Core errors that can reach the UI or the report
    ("Das Bild ist leer.", "The image is empty."),
    ("Die ROI-Maske passt nicht zur Bildgröße.",
     "The ROI mask does not match the image size."),
    ("Die Intensitätsdaten passen nicht zur Bildgröße.",
     "The intensity data do not match the image size."),
    ("Zu wenig Kontrast. Bitte ein anderes Bild oder eine andere Schwelle probieren.",
     "Too little contrast. Please try another image or another threshold."),
    ("Der Stapel ist leer.", "The stack is empty."),
    ("Alle Ebenen müssen gleich groß sein.", "All planes must have the same size."),
    ("Keine Werte für den Boxplot.", "No values for the box plot."),
    ("Boxplot speichern fehlgeschlagen: {error}", "Saving the box plot failed: {error}"),
    ("Keine Spalte für Durchmesser oder Fläche gefunden.",
     "No column for diameter or area found."),
    ("Die Fiji-Tabelle enthält keine Zahlen.", "The Fiji table contains no numbers."),
    ("Flat-Field: Die Werte passen nicht zur Bildgröße.",
     "Flat-field: the values do not match the image size."),
    ("Flat-Field: Das Bild ist leer.", "Flat-field: the image is empty."),
    ("Leeres TIFF.", "Empty TIFF."),
    ("Dieses TIFF-Farbformat wird nicht unterstützt.",
     "This TIFF colour format is not supported."),
    ("Dieses TIFF-Datenformat wird nicht unterstützt.",
     "This TIFF data format is not supported."),
    ("Bitte mindestens 6 Tröpfchen und 6 andere Beispiele markieren (aktuell {positives} und {negatives}).",
     "Please label at least 6 droplets and 6 other examples (currently {positives} and {negatives})."),
    ("Bitte Beispiele aus mindestens zwei Bildern markieren. Sonst gibt es keine echte Prüfung.",
     "Please label examples from at least two images. Otherwise there is no real test."),
    ("Die Beispiele lassen sich nicht nach Bild in Training und Prüfung trennen. Bitte auf mindestens zwei Bildern beide Klassen markieren.",
     "The examples cannot be split by image into training and test. Please label both classes on at least two images."),
    ("Die Aufteilung in Training und Prüfung ist leer.",
     "The training and test split is empty."),
    ("Modellordner konnte nicht angelegt werden: {error}",
     "The model folder could not be created: {error}"),
    ("Modell konnte nicht geschrieben werden: {error}",
     "The model could not be written: {error}"),
    ("Modell konnte nicht gespeichert werden: {error}",
     "The model could not be saved: {error}"),
    ("Modell konnte nicht gelesen werden: {error}",
     "The model could not be read: {error}"),
    ("Modellformat ist ungültig: {error}", "The model format is invalid: {error}"),
    ("Maßstab ist keine Zahl: {value}", "Scale is not a number: {value}"),
    ("OME-Maßstab ist ungültig.", "The OME scale is invalid."),
    ("OME-Maßstab ohne Einheit. Bitte µm pro Pixel von Hand setzen.",
     "OME scale without a unit. Please set µm per pixel manually."),
    ("OME-Maßstab {value} {unit} liegt außerhalb des erwarteten Bereichs.",
     "OME scale {value} {unit} is outside the expected range."),
    ("OME-Schichtdicke ist keine Zahl: {value}",
     "OME slice thickness is not a number: {value}"),
    ("OME-Schichtdicke ist ungültig.", "The OME slice thickness is invalid."),
    ("OME-Schichtdicke ohne Einheit.", "OME slice thickness without a unit."),
    ("OME-Schichtdicke {value} {unit} liegt außerhalb des erwarteten Bereichs.",
     "OME slice thickness {value} {unit} is outside the expected range."),
    ("OME-Einheit „{other}“ ist unbekannt. Bitte µm von Hand setzen.",
     "OME unit “{other}” is unknown. Please set µm manually."),
    ("Bilddetails: „{source}“", "Image details: “{source}”"),
    ("Datei-Auflösung: {} px pro {}", "File resolution: {} px per {}"),
    ("PNG-Auflösung: {} px/m", "PNG resolution: {} px/m"),

    // Session, examples and language switch
    ("Sprache geändert.", "Language changed."),
    ("ROI zurückgenommen.", "ROI undone."),
    ("Beispiel laden", "Load example"),
    ("Der Beispielsatz fehlt.", "The example set is missing."),
    ("Bekannte Wahrheit: Anzahl und Größe sind fest hinterlegt.",
     "Known truth: count and size are fixed in the example."),
    ("Der Beispielsatz prüft Zählen und Größe auf diesem Rechner. Er ist kein Test Ihrer Probe.",
     "The example set checks counting and size on this computer. It is not a test of your sample."),
    ("Beispiel {} von {}: {} Tröpfchen erwartet.",
     "Example {} of {}: {} droplets expected."),

    // Channel view, object table, statistics and protocol preview
    ("KANALANSICHT", "CHANNEL VIEW"),
    ("Vorschau", "Preview"),
    ("Original", "Original"),
    ("Alle Kanäle (LUT)", "All channels (LUT)"),
    ("Nur Rot", "Red only"),
    ("Nur Grün", "Green only"),
    ("Nur Blau", "Blue only"),
    ("Graustufen", "Grayscale"),
    ("Kanalrechnung", "Channel math"),
    ("A − B", "A − B"),
    ("A / B", "A / B"),
    ("A − B: orange = A größer, blau = B größer. A / B: hell = mehr A pro B.",
     "A − B: orange = A larger, blue = B larger. A / B: bright = more A per B."),
    ("Grau", "Gray"),
    ("Magenta", "Magenta"),
    ("Cyan", "Cyan"),
    ("Gelb", "Yellow"),
    ("Filter", "Filter"),
    ("Nr. suchen", "Search no."),
    ("Ø von", "Ø from"),
    ("bis", "to"),
    ("alle Gruppen", "all groups"),
    ("Auswahl aufheben", "Clear selection"),
    ("Statistik als CSV", "Statistics as CSV"),
    ("Unabhängig (2–3 Gruppen)", "Independent (2–3 groups)"),
    ("Gepaart (2 Messreihen)", "Paired (2 series)"),
    ("Messreihe A", "Series A"),
    ("Messreihe B", "Series B"),
    ("Gruppe C (optional)", "Group C (optional)"),
    ("Wertepaare in gleicher Reihenfolge: A1/B1, A2/B2 …",
     "Value pairs in the same order: A1/B1, A2/B2 …"),
    ("Werte je Gruppe, getrennt durch Komma, Semikolon oder Leerzeichen.",
     "Values per group, separated by comma, semicolon or space."),
    ("Gepaarter Test berechnet.", "Paired test calculated."),
    ("Kruskal-Wallis berechnet.", "Kruskal-Wallis calculated."),
    ("Vorlagen:", "Templates:"),
    ("Protein", "Protein"),
    ("Kolokalisation", "Colocalization"),
    ("Protokoll geprüft. Vorschau ansehen.", "Protocol checked. Review the preview."),
    ("Protokoll laden: Vorschau", "Load protocol: preview"),
    ("Protokoll ist vollständig und die Prüfsumme stimmt.",
     "The protocol is complete and the checksum matches."),
    ("Übernommene Werte", "Applied values"),
    ("Maßstab", "Scale"),
    ("Polarität", "Polarity"),
    ("Min. / Max.", "Min. / max."),
    ("Protokoll laden abgebrochen.", "Protocol loading cancelled."),
    ("blind", "blind"),
    ("nicht blind", "not blind"),
];

/// Keys the UI and the report rely on. A missing entry fails the test below.
#[cfg(test)]
const REQUIRED: &[&str] = &[
    "Bild wählen …",
    "Beispielbild laden",
    "Zurücksetzen",
    "Übernehmen",
    "Maßstab zeichnen",
    "Rechteck",
    "Ellipse",
    "Freihand",
    "Ausschluss",
    "Keine Region gesetzt.",
    "Rückgängig",
    "Region wiederherstellen",
    "Alle löschen",
    "Maske PNG",
    "Vorschau vorher/nachher",
    "Schichtdicke",
    "Dunkle Kügelchen auf hell",
    "Zusammenklebende Kügelchen trennen",
    "Bilddetails",
    "QC-Übersicht",
    "Nur problematische Bilder",
    "Ampel",
    "Grund / Warnung",
    "Gruppenvergleich",
    "Kein Gruppenvergleich gesetzt.",
    "Messwerte als CSV",
    "PDF-Bericht",
    "Methodentext kopieren",
    "Zweimal prüfen",
    "identisch",
    "abweichend",
    "Größenverteilung",
    "Wolkenstruktur",
    "Clark-Evans (R)",
    "Tröpfchen",
    "kein Tröpfchen",
    "Kern",
    "Artefakt",
    "Modell trainieren",
    "Modell speichern",
    "Modell laden",
    "Du hast die neueste Version.",
    "Release öffnen",
    "Bild (blind)",
    "Wolke",
    "Keine Bilddateien im Ordner gefunden.",
    "analizez – Auswertungsbericht",
    "Maßstab: nicht gesetzt (Angaben in Pixel)",
    "Methoden",
    "Statistik und Boxplot",
    "ohne hinterlegten Maßstab (Angaben in Pixel)",
    "Das Bild ist leer.",
    "Maßstab fehlt",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_is_the_default_and_returns_the_source() {
        assert_eq!(Lang::default(), Lang::De);
        assert_eq!(Lang::De.code(), "de");
        assert_eq!(Lang::from_code("de-DE"), Lang::De);
        assert_eq!(tr(Lang::De, "Bild wählen …"), "Bild wählen …");
        assert_eq!(tr(Lang::De, "unknown"), "unknown");
    }

    #[test]
    fn language_code_round_trip() {
        for lang in [Lang::De, Lang::En] {
            assert_eq!(Lang::from_code(lang.code()), lang);
        }
        assert_eq!(Lang::from_code("EN"), Lang::En);
        assert_eq!(Lang::from_code("en-GB"), Lang::En);
        assert_eq!(Lang::from_code("fr"), Lang::De);
    }

    #[test]
    fn representative_english_text() {
        let cases = [
            ("Bild wählen …", "Choose image …"),
            ("Rechteck", "Rectangle"),
            ("Freihand", "Freehand"),
            ("Ausschluss", "Exclude"),
            ("Rückgängig", "Undo"),
            ("Vorschau vorher/nachher", "Before/after preview"),
            ("QC-Übersicht", "QC overview"),
            ("Nur problematische Bilder", "Only problematic images"),
            ("Ampel", "Traffic light"),
            ("Grund / Warnung", "Reason / warning"),
            ("Gruppenvergleich", "Group comparison"),
            ("Kein Gruppenvergleich gesetzt.", "No group comparison set."),
            ("Messwerte als CSV", "Measurements as CSV"),
            ("PDF-Bericht", "PDF report"),
            ("Methodentext kopieren", "Copy methods text"),
            ("Zweimal prüfen", "Check twice"),
            ("identisch", "identical"),
            ("abweichend", "different"),
            ("Größenverteilung", "Size distribution"),
            ("Wolkenstruktur", "Cloud structure"),
            ("Clark-Evans (R)", "Clark-Evans (R)"),
            ("Tröpfchen", "Droplet"),
            ("kein Tröpfchen", "No droplet"),
            ("Kern", "Nucleus"),
            ("Artefakt", "Artefact"),
            ("Modell trainieren", "Train model"),
            ("Modell speichern", "Save model"),
            ("Modell laden", "Load model"),
            (
                "Du hast die neueste Version.",
                "You have the latest version.",
            ),
            ("Release öffnen", "Open release"),
            ("Bild (blind)", "Image (blind)"),
            ("Wolke", "Cloud"),
            (
                "Keine Bilddateien im Ordner gefunden.",
                "No image files found in the folder.",
            ),
            (
                "analizez – Auswertungsbericht",
                "analizez – Evaluation report",
            ),
            (
                "Maßstab: nicht gesetzt (Angaben in Pixel)",
                "Scale: not set (values in pixels)",
            ),
            ("Methoden", "Methods"),
            ("Statistik und Boxplot", "Statistics and box plot"),
            ("Das Bild ist leer.", "The image is empty."),
            ("Bilddetails", "Image details"),
            ("Schichtdicke", "Slice thickness"),
            (
                "Hintergrund beleuchten (Flat-Field)",
                "Correct uneven background (flat-field)",
            ),
            (
                "Fettkugeln und Partikel in Mikroskopbildern messen",
                "Measure fat droplets and particles in microscopy images",
            ),
        ];
        for (de, en) in cases {
            assert_eq!(
                tr(Lang::En, de),
                en,
                "missing or wrong translation for {de}"
            );
        }
    }

    #[test]
    fn every_required_key_has_an_actual_english_entry() {
        for key in REQUIRED {
            assert!(
                DICT.iter().any(|(german, _)| german == key),
                "missing English entry for {key}"
            );
        }
    }

    #[test]
    fn dictionary_has_no_duplicate_keys_and_no_empty_values() {
        let mut seen = std::collections::HashSet::new();
        for (de, en) in DICT {
            assert!(!de.is_empty(), "empty key");
            assert!(!en.is_empty(), "empty value for {de}");
            assert!(seen.insert(*de), "duplicate key: {de}");
        }
    }

    #[test]
    fn placeholder_counts_match() {
        for (de, en) in DICT {
            // Only simple positional placeholders; formatted placeholders keep
            // their precision specifier and are not checked by `fill`.
            if !de.contains("{}") && !en.contains("{}") {
                continue;
            }
            assert_eq!(
                de.matches("{}").count(),
                en.matches("{}").count(),
                "placeholder mismatch for {de} -> {en}"
            );
        }
    }

    #[test]
    fn fill_replaces_placeholders_in_order() {
        let args = ["3".to_string(), "1".to_string(), "2".to_string()];
        assert_eq!(
            fill(
                Lang::En,
                "{} Bilder · {} rot · {} gelb",
                "{} images · {} red · {} yellow",
                &args
            ),
            "3 images · 1 red · 2 yellow"
        );
        assert_eq!(
            fill(Lang::De, "{} Bilder", "{} images", &args[..1]),
            "3 Bilder"
        );
        assert_eq!(
            fill(Lang::En, "{} und {}", "{} and {}", &args[..2]),
            "3 and 1"
        );
    }

    #[test]
    fn fill_keeps_missing_values_visible() {
        let args = ["3".to_string()];
        assert_eq!(fill(Lang::En, "{}, {}", "{}, {}", &args), "3, {}");
    }

    #[test]
    fn all_qc_reasons_are_translated() {
        let cases = [
            ("Bild zu klein", "Image too small"),
            ("Maßstab fehlt", "Scale missing"),
            ("Bild unscharf", "Image out of focus"),
            ("Fokus prüfen", "Check focus"),
            ("Überbelichtet", "Overexposed"),
            ("Unterbelichtet", "Underexposed"),
            ("Zu wenige Objekte", "Too few objects"),
            ("Viele Objekte am Rand", "Many objects at the edge"),
            ("keine Warnung", "no warning"),
        ];
        for (de, en) in cases {
            assert_eq!(qc_flag(Lang::En, de), en);
            assert_eq!(qc_flag(Lang::De, de), de);
        }
    }

    #[test]
    fn joined_qc_reasons_are_translated_one_by_one() {
        assert_eq!(
            qc_flag(Lang::En, "Maßstab fehlt; Bild unscharf"),
            "Scale missing; Image out of focus"
        );
    }

    #[test]
    fn grades_are_translated() {
        assert_eq!(grade(Lang::De, 0), "grün");
        assert_eq!(grade(Lang::En, 0), "green");
        assert_eq!(grade(Lang::En, 1), "yellow");
        assert_eq!(grade(Lang::En, 2), "red");
        assert_eq!(grade(Lang::En, 99), "red");
    }
}
