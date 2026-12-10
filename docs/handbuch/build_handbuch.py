#!/usr/bin/env python3
"""Build the German analizez v0.r handbook.

Run from the repository root after the new screenshots exist:
    /tmp/hbvenv/bin/python docs/handbuch/build_handbuch.py
"""
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import cm
from reportlab.platypus import (
    BaseDocTemplate,
    Frame,
    Image,
    KeepTogether,
    PageBreak,
    PageTemplate,
    Paragraph,
    Spacer,
    Table,
    TableStyle,
)

HERE = Path(__file__).resolve().parent
IMG = HERE / "img"
OUT = HERE / "analizez-handbuch.pdf"

INK = colors.HexColor("#1E2A25")
MUTED = colors.HexColor("#5D6B63")
GREEN = colors.HexColor("#0C6B4F")
ACCENT = colors.HexColor("#10A36F")
CREAM = colors.HexColor("#F5F1E7")
LINE = colors.HexColor("#D9D4C6")
AMBER = colors.HexColor("#C98413")

styles = getSampleStyleSheet()
body = ParagraphStyle("body", parent=styles["BodyText"], fontName="Helvetica", fontSize=9.0, leading=11.7, textColor=INK, spaceAfter=4)
compact = ParagraphStyle("compact", parent=body, fontSize=8.2, leading=10.4, spaceAfter=2)
small = ParagraphStyle("small", parent=compact, fontSize=7.2, leading=8.9, textColor=MUTED)
h1 = ParagraphStyle("h1", parent=styles["Title"], fontName="Helvetica-Bold", fontSize=25, leading=28, textColor=INK, alignment=TA_LEFT, spaceAfter=4)
h2 = ParagraphStyle("h2", parent=styles["Heading2"], fontName="Helvetica-Bold", fontSize=13.4, leading=16, textColor=GREEN, spaceBefore=3, spaceAfter=5)
h3 = ParagraphStyle("h3", parent=styles["Heading3"], fontName="Helvetica-Bold", fontSize=9.8, leading=12, textColor=INK, spaceBefore=4, spaceAfter=2)
caption = ParagraphStyle("caption", parent=small, fontSize=6.9, leading=8.4, textColor=MUTED, spaceBefore=2)
box_title = ParagraphStyle("box_title", parent=body, fontName="Helvetica-Bold", fontSize=8.8, leading=10.6, textColor=GREEN, spaceAfter=2)
box_body = ParagraphStyle("box_body", parent=compact, textColor=INK)


def p(text, style=body):
    return Paragraph(text, style)


def picture(name, width_cm):
    path = IMG / name
    from PIL import Image as PILImage

    im = PILImage.open(path)
    w, h = im.size
    return Image(str(path), width=width_cm * cm, height=width_cm * h / w * cm)


def image(name, width_cm, text):
    return KeepTogether([picture(name, width_cm), p(text, caption)])


def box(title, text):
    table_obj = Table(
        [[[p(title, box_title), p(text, box_body)]]],
        colWidths=[17.4 * cm],
    )
    table_obj.setStyle(
        TableStyle(
            [
                ("BACKGROUND", (0, 0), (-1, -1), CREAM),
                ("BOX", (0, 0), (-1, -1), 0.6, LINE),
                ("LEFTPADDING", (0, 0), (-1, -1), 9),
                ("RIGHTPADDING", (0, 0), (-1, -1), 9),
                ("TOPPADDING", (0, 0), (-1, -1), 6),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 6),
            ]
        )
    )
    return table_obj


def table(rows, widths, header=True, font_size=7.5):
    data = []
    for row_index, row in enumerate(rows):
        cell_color = colors.white if header and row_index == 0 else INK
        data.append(
            [
                p(
                    cell,
                    ParagraphStyle(
                        "cell",
                        parent=compact,
                        fontSize=font_size,
                        leading=font_size + 2.0,
                        textColor=cell_color,
                    ),
                )
                for cell in row
            ]
        )
    table_obj = Table(data, colWidths=[w * cm for w in widths], repeatRows=1 if header else 0)
    style = [
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LEFTPADDING", (0, 0), (-1, -1), 4),
        ("RIGHTPADDING", (0, 0), (-1, -1), 4),
        ("TOPPADDING", (0, 0), (-1, -1), 3),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 3),
        ("LINEBELOW", (0, 0), (-1, -1), 0.35, LINE),
    ]
    if header:
        style += [("BACKGROUND", (0, 0), (-1, 0), GREEN)]
    table_obj.setStyle(TableStyle(style))
    return table_obj


def header_footer(canvas, doc):
    canvas.saveState()
    canvas.setFillColor(GREEN)
    canvas.rect(0, A4[1] - 9, A4[0], 9, stroke=0, fill=1)
    canvas.setFont("Helvetica", 7)
    canvas.setFillColor(MUTED)
    canvas.drawString(42, 24, "analizez · Handbuch für die Auswertung · Alpha v0.r")
    canvas.drawRightString(A4[0] - 42, 24, f"Seite {doc.page}")
    canvas.drawImage(
        str(IMG / "logo-on-light.png"),
        A4[0] - 76,
        18,
        width=9,
        height=9,
        mask="auto",
    )
    canvas.setStrokeColor(LINE)
    canvas.setLineWidth(0.5)
    canvas.line(42, 34, A4[0] - 42, 34)
    canvas.restoreState()


def build():
    doc = BaseDocTemplate(
        str(OUT),
        pagesize=A4,
        leftMargin=42,
        rightMargin=42,
        topMargin=56,
        bottomMargin=42,
        title="analizez – Handbuch für die Auswertung (Alpha v0.r)",
        author="analizez",
        subject="Arbeitsablauf für die Mikroskop-Auswertung",
    )
    frame = Frame(42, 42, A4[0] - 84, A4[1] - 98, id="main", showBoundary=0)
    doc.addPageTemplates([PageTemplate(id="page", frames=[frame], onPage=header_footer)])
    story = []

    # Page 1: cover, quick start, what is new.
    story += [
        picture("logo-on-light.png", 2.8),
        Spacer(1, 2),
        p("analizez · ALPHA v0.r", ParagraphStyle("brand", parent=small, textColor=ACCENT, fontSize=8.2, leading=10)),
        p("Handbuch für die<br/>Auswertung", h1),
        p("Von der Mikroskopaufnahme bis zur Zahl", ParagraphStyle("lead", parent=body, fontSize=12.2, leading=14.5, textColor=GREEN)),
        Spacer(1, 5),
        p(
            "Dieses Handbuch beschreibt den Arbeitsablauf im Labor. Sie brauchen keine "
            "Programmierkenntnisse. Die Oberfläche spricht Deutsch oder Englisch; oben rechts "
            "umschalten. Alle Bilder und Messwerte bleiben auf diesem Rechner. Das Programm "
            "stellt keine Diagnose.",
            compact,
        ),
        p("Schnellstart", h2),
    ]
    steps = [
        ("1. Bild laden", "Eigenes Bild wählen, ins Fenster ziehen oder „Beispiel laden“ anklicken."),
        ("2. Maßstab setzen", "Wert aus der Datei prüfen oder µm pro Pixel eintragen. Fehlt er, „Maßstab zeichnen“ verwenden."),
        ("3. Erkennen prüfen", "Polarität, Schwellenverfahren und Mindestgröße passen. Gelbe Ringe am Bild kontrollieren."),
        ("4. Tabelle prüfen", "Sortieren, filtern, Zeile anklicken. Bei „geschätzt“ ist ein Objekt geteilt."),
        ("5. Auswerten", "Kolokalisation, Linienprofil, Zeitreihe oder Statistik nur bei Bedarf einschalten."),
        ("6. Speichern", "Projekt für später, CSV oder Excel, PDF-Bericht, SVG oder PDF für die Abbildung."),
    ]
    story.append(table([[a, b] for a, b in steps], [4.2, 13.2], header=False, font_size=7.8))
    story += [
        Spacer(1, 5),
        box(
            "Zuerst der Maßstab, dann die Messung.",
            "Ohne Maßstab sind alle Werte in Pixel. Ein falscher Maßstab verändert Durchmesser, "
            "Fläche und Dichte. Die Ampel zeigt „Maßstab fehlt“ in Rot. Jede Zahl kommt aus dem "
            "Bild; das Programm erfindet keine Werte.",
        ),
        Spacer(1, 5),
        p("Neu in dieser Runde", h3),
        p(
            "Bild verbessern als reine Vorschau: Schärfen mit Regler, Entrauschen in zwei "
            "Stufen und ein Differenzbild. Die Messung läuft weiter auf dem Original. Die "
            "Prüfliste lernt aus „Objekt“ und „Kein Objekt“ und sortiert neue Kandidaten vor, "
            "ohne etwas zu löschen. CSV und Excel tragen jetzt Prüfung und Prüfzeit. Fehlt der "
            "Maßstab, fragt das Programm nach und warnt im Bericht. Dazu die bewährten Werkzeuge: "
            "Kolokalisation, Schwellenvergleich, Linienprofil, Zeitreihe, Z-Stapel, Statistik, "
            "Projektdatei, Excel, Abbildung und Hilfe in Deutsch und Englisch.",
            compact,
        ),
        p("Der rote Faden", h3),
        p("Bild, Maßstab, Erkennen, Tabelle, Auswertung, Bericht.", compact),
    ]
    story.append(PageBreak())

    # Page 2: assistant, help, shortcuts, session.
    story += [
        p("1. Der erste Start", h2),
        image("assistent.png", 12.6, "Der Assistent nach Schritt 4: oben das Ergebnis, unten „Fertig“. Jeder Schritt hat „Überspringen“."),
        p(
            "Beim ersten Öffnen erscheint der Assistent. Er stellt vier kurze Fragen: Bild laden, "
            "Maßstab setzen, passendes Protokoll vorschlagen, auswerten. Jeder Schritt lässt sich "
            "überspringen. Der Zustand bleibt gespeichert: Nach einem Neustart erscheint der "
            "Assistent nicht wieder, wenn Sie ihn beendet haben. Über „Erste Schritte“ öffnen Sie "
            "ihn erneut.",
            compact,
        ),
        table(
            [
                ["Schritt", "Was Sie tun", "Was das Programm tut"],
                ["1 Bild", "Datei wählen oder Beispiel laden", "Bild und Bilddetails laden"],
                ["2 Maßstab", "Wert übernehmen oder zeichnen", "Rechnet Pixel in µm um"],
                ["3 Protokoll", "Vorschlag annehmen oder ändern", "Setzt Kanal, Schwelle und Gruppe"],
                ["4 Auswerten", "„Jetzt auswerten“ anklicken", "Misst und zeigt Anzahl, Mittelwert und QC"],
            ],
            [2.0, 7.6, 7.8],
            font_size=7.3,
        ),
        p(
            "Der Vorschlag richtet sich nach dem Dateinamen: „protein“ schlägt Protein vor, "
            "„coloc“ oder „colok“ schlägt Kolokalisation vor, sonst Tröpfchen. Die Vorlage ist "
            "ein Startpunkt; jede Einstellung lässt sich später ändern.",
            small,
        ),
        p("Hilfe und Tastenkürzel", h3),
        p(
            "Der Knopf „Hilfe“ oben rechts oder die Taste F1 öffnet die Hilfe. Das Suchfeld "
            "durchsucht Themen und Kürzel. Ein Treffer öffnet den passenden Abschnitt.",
            compact,
        ),
        table(
            [
                ["Kürzel", "Wirkung"],
                ["Strg+O", "Bild öffnen"],
                ["Strg+S", "Projekt speichern"],
                ["F1", "Hilfe öffnen oder schließen"],
                ["Esc", "Werkzeug oder Fenster abbrechen"],
                ["Entf", "ausgewählte Region löschen"],
                ["+ / -", "Zoom vergrößern oder verkleinern"],
                ["Strg+F", "Suche in der Objekttabelle"],
            ],
            [3.0, 14.4],
            font_size=7.3,
        ),
        p(
            "Letzte Sitzung: Beim Beenden merkt sich das Programm Bild, Maßstab, Erkennung, ROIs, "
            "Kanäle, offene Auswertung und Ansicht. Fehlt die Bilddatei, sagt die Meldung das. "
            "Für eine Auswertung, die Sie weitergeben, ist die Projektdatei besser.",
            small,
        ),
    ]
    story.append(PageBreak())

    # Page 3: image, scale, errors.
    story += [
        p("2. Bild und Maßstab", h2),
        image("beispiel.png", 14.2, "Beispielbild mit bekannter Wahrheit. Oben rechts steht die Version."),
        p(
            "„Bild wählen …“ öffnet den Dateidialog. Sie können die Datei auch ins Fenster ziehen. "
            "PNG, JPEG, TIFF und WebP werden gelesen. Bei einem Z-Stapel oder mehreren Kanälen "
            "wählen Sie links die Ebene. Mehrere Dateien auf einmal werden als Zeitreihe angeboten; "
            "ein Ordner wird als Stapel angeboten. Ein falscher Dateityp erzeugt eine sichtbare "
            "Meldung, keinen stillen Abbruch.",
            compact,
        ),
        p("Maßstab prüfen", h3),
        p(
            "Steht ein µm/px-Wert in den Bilddetails, prüfen Sie ihn und klicken „Übernehmen“. "
            "Sonst tragen Sie den Wert von Hand ein oder zeichnen eine bekannte Strecke: "
            "„Maßstab zeichnen“, zwei Punkte setzen, Länge in µm eintragen, „Setzen“. Ohne Maßstab "
            "sind alle Längen in Pixel und die Dichte fehlt.",
            compact,
        ),
        p(
            "Bringt eine Datei keinen Maßstab mit, öffnet sich nach dem Laden das Fenster "
            "„Maßstab fehlt“. Es verlangt eine Eingabe oder die bewusste Wahl „Ohne Maßstab in "
            "Pixeln rechnen“. Diese Wahl steht danach in der Statuszeile, als Einheit px in den "
            "Exporten und als Warnung im Bericht.",
            compact,
        ),
        p("Fehlermeldungen mit Rat", h3),
        table(
            [
                ["Meldung", "Was zu tun ist"],
                ["Kein Maßstab gesetzt", "µm pro Pixel eintragen oder Maßstab zeichnen. Sonst sind alle Werte in Pixel."],
                ["Bild lässt sich nicht lesen", "Format prüfen (PNG, JPEG, TIFF, WebP) und Datei erneut öffnen."],
                ["Zu wenige Objekte", "Helligkeit, Mindestgröße und Ausschnitt prüfen, dann erneut messen."],
                ["Protokoll passt nicht zum Bild", "Maßstab und Kanal prüfen, passendes Protokoll laden."],
                ["Verschiedene Maßstäbe im Ordner", "Gruppen getrennt auswerten oder einen gemeinsamen Maßstab setzen."],
            ],
            [5.4, 12.0],
            font_size=7.3,
        ),
        p(
            "Jede Meldung sagt, was Sie als Nächstes tun können. Die Meldung bleibt sichtbar; "
            "sie verschwindet nicht hinter dem nächsten Klick.",
            small,
        ),
    ]
    story.append(PageBreak())

    # Page 4: thresholds and background.
    story += [
        p("3. Erkennen: Schwelle und Hintergrund", h2),
        p(
            "Die Erkennung trennt Objekte vom Hintergrund. Sie ist der empfindlichste Schritt. "
            "Ein falscher Hintergrund verschiebt jede Zahl danach. Die gewählte Methode steht im "
            "Protokoll und im Bericht.",
            compact,
        ),
        p("Fünf Schwellenverfahren", h3),
        table(
            [
                ["Verfahren", "Gut für", "Vorsicht"],
                ["Otsu", "zwei klare Bereiche, gleichmäßiger Hintergrund", "bei kleinen Objektanteilen unsicher"],
                ["Triangle", "dunkle Objekte auf hellem Grund", "wenig robust bei starkem Rauschen"],
                ["Yen", "sehr heller Hintergrund", "kann zu streng sein"],
                ["Li", "schwache Objekte, ungleichmäßige Helligkeit", "langsam auf großen Bildern"],
                ["Huang", "weiche Übergänge", "wenige Objekte können verschwinden"],
            ],
            [2.6, 7.8, 7.0],
            font_size=7.3,
        ),
        p(
            "„Schwellen vergleichen“ zeigt für alle fünf Verfahren: Schwelle, Objektzahl, Fläche "
            "und die Übereinstimmung der Masken (IoU und Dice). Kein Verfahren ist automatisch "
            "richtig. Die Tabelle hilft, den Einfluss zu sehen. Die gewählte Methode wird "
            "gespeichert und im Methodentext genannt.",
            compact,
        ),
        p("Ungleichmäßiger Hintergrund", h3),
        p(
            "Das Programm teilt das Bild in Kacheln und berechnet die Schwelle je Kachel. Streuen "
            "die Kacheln stark, erscheint die Warnung „Hintergrund ungleichmäßig“. Dann zuerst das "
            "Flat-Field einschalten oder den Ausschnitt ändern. Der Schwellenregler verschiebt die "
            "Grenze bewusst; auch das steht im Bericht.",
            compact,
        ),
        p("Flat-Field und Shading", h3),
        p(
            "„Hintergrund beleuchten (Flat-Field)“ schätzt eine glatte Helligkeitsfläche und teilt "
            "jedes Pixel durch sie. Die Vorschau zeigt vorher und nachher. Das Verfahren ist eine "
            "Näherung, kein kalibrierter Referenzabgleich. Für strenge Photometrie ein Referenzbild "
            "und ein Dark-Frame aufnehmen und den Vorgang im Methodentext nennen. Die Korrektur "
            "ändert Anzeige und Messung; sie speichert kein neues Bild auf der Festplatte.",
            compact,
        ),
        box(
            "Keine Scheinpräzision",
            "Wenn die Maske unsicher ist, zeigt das Programm das. Ein Vergleich der fünf "
            "Schwellen ist keine Bestätigung. Prüfen Sie die gelben Ringe am Bild und den "
            "Hintergrund in den Ecken.",
        ),
    ]
    story.append(PageBreak())

    # Page 5: object table.
    story += [
        p("4. Objekttabelle", h2),
        image("tabelle.png", 15.2, "Objekttabelle mit Sortierung, Filtern, Auswahlsumme und ausgewählten Objekten."),
        p(
            "Unter dem Bild steht die Tabelle aller Objekte. Jede Zeile ist ein Kandidat. Die "
            "Spalten lassen sich sortieren: auf den Spaltenkopf klicken, ein zweiter Klick dreht "
            "die Reihenfolge.",
            compact,
        ),
        p(
            "Die Tabelle zeigt Größe und Form: Nr., Ø, Feret min bis max, Umfang, Fläche, Rundheit, "
            "Solidität und Aspekt. Dazu kommen Intensität (Mittel, Minimum, Maximum, Median, SD, "
            "integriert) und Nachbarschaft (Abstand zum nächsten Objekt, Zahl der Nachbarn im "
            "Radius, lokale Dichte). Alle Längen tragen die Einheit µm oder px; Flächen tragen "
            "µm² oder px².",
            compact,
        ),
        p(
            "Filter: Nummer oder Text suchen, Durchmesser von/bis, Rundheit, mittlere Intensität "
            "und Gruppe. „Alle sichtbaren auswählen“ markiert die gefilterten Zeilen. Unten steht "
            "die Summe: Anzahl, Fläche und mittlerer Durchmesser. Ein Klick auf eine Zeile springt "
            "zum Objekt im Bild. Die Ansicht zeigt höchstens 2000 Zeilen; bei sehr vielen Objekten "
            "grenzen Sie mit dem Filter ein. Der Export ist immer vollständig.",
            compact,
        ),
        p("Prüfliste für unsichere Objekte", h3),
        p(
            "Nicht jedes erkannte Objekt ist sicher. Geteilte Objekte, Objekte am Bildrand, "
            "Kandidaten nahe einer Größen- oder Formgrenze und schwache Kontraste kommen in die "
            "Prüfliste. „Überprüfen“ zeigt einen vergrößerten Ausschnitt mit gelbem Ring und den "
            "Grund. „Objekt“ bestätigt, „Kein Objekt“ sortiert aus. Offene Kandidaten zählen "
            "nicht. Die endgültige Zahl ist sicher plus bestätigt; der Bericht nennt sicher, "
            "bestätigt, aussortiert und offen getrennt. Aus den Entscheidungen kann die nächste "
            "Prüfliste vorsortiert werden (Seite 6).",
            compact,
        ),
        p("CSV und Excel", h3),
        p(
            "„Messwerte als CSV“ schreibt eine Tabelle mit Semikolon für Excel. „Messwerte als "
            "Excel“ schreibt eine echte .xlsx-Datei mit Zahlen, Einheiten und Spaltenbreiten. "
            "Beide Exporte enthalten dieselben Zeilen und die Spalten Prüfung und Prüfzeit. "
            "Maßstab, Datum und Version stehen im PDF-Bericht; die Excel-Datei bleibt eine reine "
            "Objekttabelle.",
            compact,
        ),
        box(
            "Was die Gruppe bedeutet",
                                "Prüfen Sie, welche Gruppe in der Spalte steht. Eine Versuchsgruppe kommt aus "
            "dem Protokoll oder aus dem Unterordner. Räumliche Cluster der Wolkenkarte sind keine "
            "Behandlung. Wenn beides gemischt wird, ist der Gruppenvergleich nicht eindeutig.",
        ),
    ]
    story.append(PageBreak())

    # Page 6: improve image, learning, export columns.
    story += [
        p("5. Bild verbessern, Lernen und Export", h2),
        p("Bild verbessern (nur Vorschau)", h3),
        table(
            [
                ["Bedienelement", "Wirkung"],
                ["Schärfen 0–100 %", "Hebt Kanten in der Vorschau hervor."],
                ["Entrauschen Leicht/Mittel", "Entfernt einzelne helle und dunkle Störpixel; läuft vor dem Schärfen."],
                ["Vorschau an/aus", "Zeigt das verbesserte Bild oder das Original."],
                ["Differenzbild", "Zeigt hell, was die Verbesserung verändert hat."],
            ],
            [4.8, 12.6],
            font_size=7.3,
        ),
        p(
            "Das Originalbild bleibt unverändert. Messung, Tabelle, Export und Bericht nutzen "
            "immer das Original. Die Verbesserung hilft beim Beurteilen der gelben Ringe; sie "
            "erzeugt keine anderen Messwerte. Das Differenzbild ohne Schärfen und ohne "
            "Entrauschen ist schwarz.",
            compact,
        ),
        p("Aus Entscheidungen lernen", h3),
        p(
            "Jede Entscheidung in der Prüfliste wird lokal gespeichert. Ab vier bestätigten und "
            "vier aussortierten Objekten baut das Programm ein einfaches Modell aus Durchmesser, "
            "Rundheit, Solidität und Helligkeit. Der Schalter „Aus meinen Entscheidungen "
            "vorsortieren“ stellt wahrscheinliche Objekte nach oben. Die Anzeige nennt die Zahl "
            "der gelernten Entscheidungen. „Lernen zurücksetzen“ löscht sie.",
            compact,
        ),
        p(
            "Die Vorsortierung ändert nur die Reihenfolge: kein Objekt wird gelöscht, offene "
            "Kandidaten bleiben in der Prüfliste, und die Zählung ändert sich nicht. Die Datei "
            "review-learning.json liegt im lokalen Datenordner und wird nicht hochgeladen. Ändert "
            "man eine Entscheidung, ersetzt die neue Angabe die alte.",
            compact,
        ),
        p("Prüfspalten in CSV und Excel", h3),
        table(
            [
                ["Prüfung", "Bedeutung"],
                ["sicher", "war nie fraglich und zählt"],
                ["bestätigt", "„Objekt“ gesagt; zählt"],
                ["aussortiert", "„Kein Objekt“ gesagt; zählt nicht"],
                ["offen", "noch nicht entschieden; zählt nicht"],
            ],
            [3.6, 13.8],
            font_size=7.3,
        ),
        p(
            "Die Prüfzeit ist der Zeitpunkt der Entscheidung in UTC. Ohne Entscheidung bleibt das "
            "Feld leer. In Excel lässt sich nach Prüfung filtern und die Prüfzeit sortieren.",
            compact,
        ),
        box(
            "Vorsortierung ist keine Entscheidung",
            "Das Modell schlägt nur eine Reihenfolge vor. Es löscht nichts und zählt nichts. Die "
            "Sicherheit bleibt beim Blick auf das Bild und bei Ihrer Entscheidung.",
        ),
    ]
    story.append(PageBreak())

    # Page 7: channels and colocalization.
    story += [
        p("6. Kanäle und Kolokalisation", h2),
        image("kanal.png", 12.4, "Kanalansicht mit LUT. Jeder Kanal hat eigene Farbe und eigenen Kontrast."),
        p(
            "Die Kanalansicht ist eine Vorschau. Gemessen wird weiter mit dem Originalbild. Wählen "
            "Sie Original, LUT (alle Kanäle), Rot, Grün, Blau, Grau oder A-B/A:B. LUT und Kontrast "
            "ändern nur die Anzeige, nicht die Messung.",
            compact,
        ),
        p("Kolokalisation richtig lesen", h3),
        p(
            "A und B sind zwei Kanäle. Die Schwellen lassen sich von Hand setzen oder automatisch "
            "nach Costes bestimmen. Die Suche senkt beide Schwellen, bis der Pearson-Wert oberhalb "
            "der Schwellen nicht mehr positiv ist. Das ist eine Heuristik, keine Wahrheit.",
            compact,
        ),
        table(
            [
                ["Kennzahl", "Bedeutung"],
                ["Pearson", "lineare Ähnlichkeit. Enthält Hintergrund und Beleuchtung."],
                ["Manders M1 / M2", "Anteil von A in B und umgekehrt, oberhalb der Schwellen."],
                ["Manders-Overlap", "Überlappung zwischen 0 und 1."],
                ["Costes-p", "Zufallstest mit blockweise verschobenem Kanal B."],
                ["Pearson pro Objekt", "Wert auf der Objektmaske, mit Pixelzahl."],
            ],
            [4.0, 13.4],
            font_size=7.3,
        ),
        p(
            "Das Streudiagramm zeigt A gegen B mit senkrechten und waagerechten Schwellenlinien. "
            "Das 2D-Histogramm zeigt, wie häufig Helligkeitspaare vorkommen. Der Costes-Test nennt "
            "Zahl der Wiederholungen und Seed, damit er wiederholbar ist. Bei weniger als 30 Pixeln "
            "pro Objekt ist der Objekt-Pearson unsicher und wird markiert.",
            compact,
        ),
        p(
            "Ein kleiner p-Wert sagt: Die beobachtete Ähnlichkeit ist bei zufälliger Anordnung "
            "selten. Er sagt nicht, dass die Färbungen biologisch kolokalisieren. Eine negative "
            "Kontrolle und der Blick auf das Bild bleiben nötig.",
            small,
        ),
    ]
    story.append(PageBreak())

    # Page 7: line profile, ROI, Z-stack.
    story += [
        p("7. Linienprofil, ROI und Z-Stapel", h2),
        p("Linienprofil in µm", h3),
        p(
            "„Linienprofil“ einschalten, zwei Punkte im Bild setzen. Das Profil läuft entlang der "
            "Linie. Die Distanz steht in µm, die Werte sind die Rohwerte des gewählten Kanals. Eine "
            "einstellbare Breite mittelt senkrecht zur Linie; die Breite steht im Ergebnis. "
            "Sättigung wird markiert. Das Profil lässt sich als CSV speichern. Ohne Maßstab steht "
            "die Distanz in Pixel. Das Profil ist eine Stichprobe entlang einer Linie, keine "
            "Flächenmessung.",
            compact,
        ),
        p("ROI-Verwaltung", h3),
        p(
            "ROIs sind Ausschnitte oder Ausschlussflächen. Jede Region bekommt einen Namen. "
            "„ROI-Satz speichern“ legt alle Regionen als JSON ab, „ROI-Satz laden“ holt sie zurück. "
            "„Auf nächstes Bild übertragen“ setzt denselben Satz auf ein anderes Bild. Passt die "
            "Bildgröße nicht, fragt das Programm und skaliert nur nach Bestätigung. "
            "Ausschlussflächen gewinnen immer. Die ROI-Fläche wird bei Dichte und Bedeckung "
            "berücksichtigt.",
            compact,
        ),
        p("Z-Stapel und Orthogonalansicht", h3),
        p(
            "Bei einem Stapel wählen Sie die Ebene mit dem Regler. Max-, Summen- und "
            "Mittelwert-Projektion fassen alle Ebenen zusammen. Die Orthogonalansicht zeigt XZ und "
            "YZ am Cursor; so sehen Sie, ob ein Objekt wirklich rund ist oder nur in der Projektion. "
            "Die Volumenschätzung aus projizierter Fläche mal Schichtdicke ist eine Schätzung, kein "
            "Voxelvolumen. Das steht im Bericht.",
            compact,
        ),
        box(
            "Ein Bild, eine Frage",
            "Ein Linienprofil beantwortet eine Frage entlang einer Linie. Eine Projektion "
            "beantwortet eine Frage über alle Ebenen. Beides ersetzt keine Objektmessung. "
            "Für Zahlen in der Tabelle die passende Ebene oder das passende Objekt wählen.",
        ),
    ]
    story.append(PageBreak())

    # Page 8: time series and statistics.
    story += [
        p("8. Zeitreihen und Statistik", h2),
        p("Zeitreihen und Tracking", h3),
        p(
            "Eine Zeitreihe ist ein Ordner mit Frames oder eine Datei mit mehreren Zeitpunkten. "
            "Das Programm misst jeden Frame mit denselben Einstellungen und verfolgt die Objekte "
            "über die Frames. Der maximale Versatz und das Frame-Intervall werden eingestellt. "
            "Die Tabelle zeigt pro Track: Start, Länge, zurückgelegte Strecke, Geschwindigkeit und "
            "Änderung der Fläche. Lücken und Teilungen werden markiert. Bei dichten Objekten oder "
            "großem Versatz ist die Zuordnung unsicher; dann den maximalen Versatz kleiner setzen. "
            "Tracking ist eine Zuordnung, keine biologische Identität.",
            compact,
        ),
        p("Statistik in einfachen Worten", h3),
        p(
            "Der Gruppenvergleich beantwortet zwei Fragen: Unterscheiden sich Gruppen? Und "
            "unterscheiden sich zwei Messungen am selben Objekt?",
            compact,
        ),
        table(
            [
                ["Frage", "Test", "Was Sie zusätzlich sehen"],
                ["drei oder mehr unabhängige Gruppen", "Kruskal-Wallis, dann Dunn mit Holm", "Epsilon², korrigierte p-Werte, Violin"],
                ["zwei unabhängige Gruppen", "Mann-Whitney und Welch", "Cohen d, Hedges g, 95-%-CI"],
                ["zwei Messreihen am selben Objekt", "gepaarter t-Test und Wilcoxon", "Mittlere Differenz, p-Werte, n"],
            ],
            [5.0, 5.6, 6.8],
            font_size=7.3,
        ),
        p(
            "Die Effektgröße sagt, wie groß ein Unterschied ist, nicht nur ob er statistisch "
            "auffällt. Das 95-%-Konfidenzintervall zeigt die Unsicherheit des Mittelwerts. Bei "
            "kleinen Gruppen ist es breit; das ist ehrlich. Unter fünf Werten pro Gruppe erscheint "
            "ein Hinweis, unter zwei Werten wird nicht gerechnet. Boxplot und Violin zeigen "
            "Verteilung, Median, Quartile und Ausreißer. Der Boxplot nutzt 1,5 mal den "
            "Quartilsabstand; Punkte außerhalb sind Ausreißer.",
            compact,
        ),
        p(
            "Werte kann man von Hand eintragen oder mit „Aus aktueller Messung übernehmen“ aus der "
            "Objekttabelle holen. Die Herkunft steht daneben. Alte Statistikwerte werden bei einem "
            "Bildwechsel geleert. Für eine Publikation die Testwahl mit einer Statistikerin prüfen.",
            small,
        ),
    ]
    story.append(PageBreak())

    # Page 9: protocol, project, report, figure, Fiji.
    story += [
        p("9. Protokoll, Projekt und Bericht", h2),
        p("Protokoll", h3),
        p(
            "Ein Protokoll speichert Einstellungen als JSON: Kanal, Schwelle, Größe, Protein, "
            "Kolokalisation, Gruppe und Blindmodus. Jedes Protokoll trägt eine Version und eine "
            "Prüfsumme. Beim Laden erscheint eine Vorschau mit Warnungen. Erst „Übernehmen“ ändert "
            "die Messung. Vorlagen: Tröpfchen, Protein, Kolokalisation. Blindmodus: Dateinamen "
            "werden zu „Bild 01“, „Bild 02“.",
            compact,
        ),
        p("Projektdatei", h3),
        p(
            "Die Projektdatei ist die vollständige Sitzung: Bildpfade mit Prüfsumme, Einstellungen, "
            "Maßstab, ROIs mit Namen, Kanäle, Schwellen, Statistik-Eingaben, Zeitreihe und Datum. "
            "„Projekt speichern“ und „Projekt laden“ stehen oben. Fehlt ein Bild, sagt das Programm "
            "es und misst die übrigen Bilder weiter. Die Projektdatei ist die richtige Datei zum "
            "Weitergeben; das Protokoll ist die schmale Variante für den Stapel.",
            compact,
        ),
        p("Bericht und Abbildung", h3),
        p(
            "Der PDF-Bericht enthält Datum, Version, Bilddateien mit Prüfsumme, alle Einstellungen, "
            "QC, Tabelle der Kennzahlen, Statistik und den Boxplot. Das Bild trägt einen "
            "Maßstabsbalken. Fehlt der Maßstab, steht eine Warnung im Bericht: alle Längen sind "
            "Pixel, Dichte und Volumen sind nicht berechenbar. „Abbildung als SVG“ und „Abbildung als PDF“ erzeugen eine Abbildung "
            "mit Titel, Maßstabsbalken, Objektumrissen und optionalen Nummern. Der Balken wählt "
            "eine runde Länge (1, 2, 5 mal 10 hoch n µm), die ins Bild passt. Das Bild selbst "
            "bleibt ein Rasterbild; Rahmen, Balken und Text sind vektoriell. Für eine Zeitschrift "
            "Auflösung und Schriftgröße prüfen.",
            compact,
        ),
        p("Fiji-Abgleich", h3),
        p(
            "„Fiji-CSV laden“ liest eine Tabelle aus Fiji. Sie ordnen die Spalten für Fläche, D_eq "
            "und Gruppe zu. Der Abgleich zeigt Median, Differenz und Prozent für beide Seiten. "
            "Einheiten müssen zusammenpassen: Fiji liefert oft Pixel, analizez µm. Das Programm "
            "rechnet nicht stillschweigend um; es zeigt die Einheit und warnt. Die Segmentierung "
            "folgt nicht dem MorphoLibJ-Watershed des Makros. Gleiche Zahlen sind deshalb nicht "
            "garantiert. Der Abgleich ist ein ehrlicher Differenzbericht, keine "
            "Übereinstimmungsbescheinigung.",
            compact,
        ),
        box(
            "Was Sie weitergeben",
            "Projektdatei für die Wiederholung, PDF-Bericht für die Dokumentation, SVG oder PDF "
            "für die Abbildung, CSV oder Excel für die Zahlen. Der Rohbildordner gehört dazu, "
            "wenn jemand die Messung nachvollziehen will.",
        ),
    ]
    story.append(PageBreak())

    # Page 10: batch, CLI, glossary.
    story += [
        p("10. Stapel, Kommandozeile und Glossar", h2),
        p(
            "„Ganzen Ordner auswerten …“ misst alle Bilder im Ordner und in den Unterordnern. Jeder "
            "Unterordner wird eine Gruppe. Dateien direkt im Hauptordner bekommen die Gruppe aus "
            "dem Protokoll. Vor dem Start prüft das Programm die Maßstäbe. Bei verschiedenen "
            "Maßstäben startet es nicht und sagt, was zu tun ist.",
            compact,
        ),
        table(
            [
                ["Datei", "Inhalt"],
                ["analizez_objekte.csv", "eine Zeile pro Objekt, mit Gruppe und Einheit"],
                ["analizez_bilder.csv", "eine Zeile pro Bild, mit Gruppe und QC"],
                ["analizez_gruppen.csv", "eine Zeile pro Gruppe: Bilder, Objekte, Mittelwerte, SD, Bedeckung"],
            ],
            [5.2, 12.2],
            font_size=7.3,
        ),
        p(
            "Kommandozeile: analizez --batch &lt;ordner&gt; --protocol &lt;json&gt; --out &lt;csv&gt;. "
            "Der Befehl wertet rekursiv aus und schreibt eine CSV. Die Gruppe kommt aus dem "
            "Unterordner.",
            ParagraphStyle("code", parent=compact, fontName="Courier", fontSize=7.4, textColor=GREEN),
        ),
        Spacer(1, 4),
        p("Kurzes Glossar", h2),
        table(
            [
                ["Begriff", "Bedeutung"],
                ["ROI", "Ausschnitt oder Ausschlussfläche. Ohne ROI wird das ganze Bild gemessen."],
                ["D_eq", "Durchmesser eines Kreises mit derselben Fläche."],
                ["Feret", "größter und kleinster Abstand zweier paralleler Tangenten."],
                ["Rundheit", "1 ist ein Kreis; kleinere Werte sind unregelmäßig."],
                ["Solidität", "1 ist kompakt; kleinere Werte haben Einbuchtungen."],
                ["LUT", "Farbtabelle für die Anzeige. Ändert nicht die Messung."],
                ["Manders M1/M2", "Anteil von A in B und umgekehrt, oberhalb der Schwellen."],
                ["Costes-p", "Zufallstest für die Ähnlichkeit zweier Kanäle. Klein heißt selten zufällig."],
                ["IoU / Dice", "Übereinstimmung zweier Masken. 1 ist gleich, 0 ist verschieden."],
                ["Effektgröße", "Größe eines Unterschieds in Einheiten der Streuung."],
                ["Konfidenzintervall", "Bereich, in dem der wahre Mittelwert wahrscheinlich liegt."],
                ["Projektdatei", "JSON mit allen Einstellungen, ROIs und Bildpfaden."],
                ["QC", "technische Qualitätskontrolle mit der Ampel."],
            ],
            [3.6, 13.8],
            font_size=7.1,
        ),
        Spacer(1, 5),
        box(
            "Kontrolle bleibt Pflicht",
            "Gelbe Ringe sind Kandidaten, keine Diagnose. Prüfen Sie das Kontrollbild. Bei "
            "Unsicherheit Bildname, Screenshot und Schritte notieren und an Meralchen schicken.",
        ),
    ]

    doc.build(story)
    print(OUT)


if __name__ == "__main__":
    build()
