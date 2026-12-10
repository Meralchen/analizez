#!/usr/bin/env python3
"""Build the six-page German handbook for analizez.

Requires reportlab (tested with 5.1.3). Run from the repository root:
    /tmp/hbvenv/bin/python docs/handbuch/build_handbuch.py
"""
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER, TA_LEFT
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle, getSampleStyleSheet
from reportlab.lib.units import cm, mm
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
OUT = HERE / "analizez-handbuch.pdf"

INK = colors.HexColor("#1E2A25")
MUTED = colors.HexColor("#5D6B63")
GREEN = colors.HexColor("#0C6B4F")
ACCENT = colors.HexColor("#10A36F")
CREAM = colors.HexColor("#F5F1E7")
LINE = colors.HexColor("#D9D4C6")
RED = colors.HexColor("#B83A2E")
AMBER = colors.HexColor("#C98413")
GREEN_SOFT = colors.HexColor("#E4F2EA")

styles = getSampleStyleSheet()
body = ParagraphStyle(
    "body",
    parent=styles["BodyText"],
    fontName="Helvetica",
    fontSize=9.2,
    leading=12.3,
    textColor=INK,
    spaceAfter=5,
)
compact = ParagraphStyle(
    "compact",
    parent=body,
    fontSize=8.3,
    leading=10.6,
    spaceAfter=2,
)
small = ParagraphStyle(
    "small",
    parent=compact,
    fontSize=7.4,
    leading=9.3,
    textColor=MUTED,
)
step = ParagraphStyle(
    "step",
    parent=body,
    fontSize=8.7,
    leading=11.0,
    spaceAfter=3,
)
h1 = ParagraphStyle(
    "h1",
    parent=styles["Title"],
    fontName="Helvetica-Bold",
    fontSize=26,
    leading=29,
    textColor=INK,
    alignment=TA_LEFT,
    spaceAfter=4,
)
h2 = ParagraphStyle(
    "h2",
    parent=styles["Heading2"],
    fontName="Helvetica-Bold",
    fontSize=14,
    leading=17,
    textColor=GREEN,
    spaceBefore=4,
    spaceAfter=6,
)
h3 = ParagraphStyle(
    "h3",
    parent=styles["Heading3"],
    fontName="Helvetica-Bold",
    fontSize=10.2,
    leading=12.5,
    textColor=INK,
    spaceBefore=5,
    spaceAfter=2,
)
caption = ParagraphStyle(
    "caption",
    parent=small,
    fontSize=7.0,
    leading=8.6,
    textColor=MUTED,
    spaceBefore=3,
)
callout_title = ParagraphStyle(
    "callout_title",
    parent=body,
    fontName="Helvetica-Bold",
    fontSize=9.0,
    leading=11,
    textColor=GREEN,
    spaceAfter=2,
)
callout_body = ParagraphStyle(
    "callout_body",
    parent=compact,
    textColor=INK,
)


def p(text, style=body):
    return Paragraph(text, style)


def rule(color=LINE, width=1):
    table = Table([[""]], colWidths=[18.0 * cm], rowHeights=[0.01])
    table.setStyle(TableStyle([("LINEABOVE", (0, 0), (-1, -1), width, color)]))
    return table


def box(flowables, background=CREAM, border=LINE):
    table = Table([[flowables]], colWidths=[17.6 * cm])
    table.setStyle(
        TableStyle(
            [
                ("BACKGROUND", (0, 0), (-1, -1), background),
                ("BOX", (0, 0), (-1, -1), 0.6, border),
                ("LEFTPADDING", (0, 0), (-1, -1), 10),
                ("RIGHTPADDING", (0, 0), (-1, -1), 10),
                ("TOPPADDING", (0, 0), (-1, -1), 7),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 7),
            ]
        )
    )
    return table


def picture(path, width_cm):
    from PIL import Image as PILImage

    im = PILImage.open(path)
    w, h = im.size
    height_cm = width_cm * h / w
    return Image(str(path), width=width_cm * cm, height=height_cm * cm)


def image(path, width_cm, caption_text):
    return KeepTogether([picture(path, width_cm), p(caption_text, caption)])


def table(rows, widths_cm, header=True, colors_by_row=None, font_size=8.0):
    data = []
    for row in rows:
        data.append([p(cell, ParagraphStyle("cell", parent=compact, fontSize=font_size, leading=font_size + 2.3)) for cell in row])
    t = Table(data, colWidths=[w * cm for w in widths_cm], repeatRows=1 if header else 0)
    style = [
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LEFTPADDING", (0, 0), (-1, -1), 5),
        ("RIGHTPADDING", (0, 0), (-1, -1), 5),
        ("TOPPADDING", (0, 0), (-1, -1), 4),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 4),
        ("LINEBELOW", (0, 0), (-1, -1), 0.35, LINE),
    ]
    if header:
        style += [
            ("BACKGROUND", (0, 0), (-1, 0), GREEN),
            ("TEXTCOLOR", (0, 0), (-1, 0), colors.white),
        ]
    if colors_by_row:
        for row_index, color in colors_by_row.items():
            style.append(("BACKGROUND", (0, row_index), (-1, row_index), color))
    t.setStyle(TableStyle(style))
    return t


def header_footer(canvas, doc):
    canvas.saveState()
    canvas.setFillColor(GREEN)
    canvas.rect(0, A4[1] - 9, A4[0], 9, stroke=0, fill=1)
    canvas.setFont("Helvetica", 7)
    canvas.setFillColor(MUTED)
    canvas.drawString(42, 24, "analizez · Handbuch für die Auswertung")
    canvas.drawRightString(A4[0] - 42, 24, f"Seite {doc.page}")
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
        title="analizez – Handbuch für die Auswertung",
        author="analizez",
        subject="Arbeitsablauf für die Mikroskop-Auswertung",
    )
    frame = Frame(42, 42, A4[0] - 84, A4[1] - 98, id="main", showBoundary=0)
    doc.addPageTemplates([PageTemplate(id="page", frames=[frame], onPage=header_footer)])

    story = []

    # ---------------------------------------------------------------- page 1
    story.append(Spacer(1, 5))
    story.append(p("analizez · ALPHA", ParagraphStyle("brand", parent=small, textColor=ACCENT, fontSize=8.2, leading=10)))
    story.append(p("Handbuch für die<br/>Auswertung", h1))
    story.append(p("Von der Mikroskopaufnahme bis zur Zahl", ParagraphStyle("lead", parent=body, fontSize=12.5, leading=15, textColor=GREEN)))
    story.append(Spacer(1, 5))
    story.append(
        p(
            "Dieses Handbuch zeigt den Arbeitsablauf im Labor. Es erklärt die Schaltflächen, "
            "die Ampel und die Ausgabe. Sie brauchen keine Programmierkenntnisse. Die Oberfläche "
            "spricht Deutsch oder Englisch; oben rechts umschalten. Deutsch ist voreingestellt.",
            body,
        )
    )
    story.append(Spacer(1, 4))
    story.append(rule())
    story.append(p("Schnellstart", h2))

    quick = [
        "<b>1. Bild laden</b><br/>„Bild wählen …“ anklicken oder die Datei ins Fenster ziehen. Zum Üben „Beispiel laden“ anklicken; die App prüft die bekannte Zahl.",
        "<b>2. Maßstab setzen</b><br/>µm pro Pixel eintragen und „Übernehmen“ anklicken. Fehlt der Wert, „Maßstab zeichnen“ verwenden.",
        "<b>3. Ausschnitt wählen</b><br/>Rechteck, Ellipse oder Freihand. „Ausschlussfläche“ erzeugt ein Loch.",
        "<b>4. Einstellungen prüfen</b><br/>Für den ersten Lauf „Standard“ verwenden.",
        "<b>5. Ergebnis kontrollieren</b><br/>Gelbe Ringe, Fläche und QC-Zeile am Bild prüfen.",
        "<b>6. Z-Stapel</b><br/>Schichtdicke eintragen. Das Volumen erscheint unter den Messwerten.",
        "<b>7. Stapel und QC</b><br/>Ordner auswerten und im Reiter „Stapel-QC“ die Ampel prüfen.",
        "<b>8. Export</b><br/>CSV, GraphPad/Prism, PNG oder PDF-Bericht speichern.",
    ]
    quick_flow = [p(item, step) for item in quick]
    quick_table = Table(
        [[quick_flow, picture(HERE / "img" / "ergebnis.png", 7.6)]],
        colWidths=[9.9 * cm, 8.0 * cm],
    )
    quick_table.setStyle(
        TableStyle(
            [
                ("VALIGN", (0, 0), (-1, -1), "TOP"),
                ("LEFTPADDING", (0, 0), (0, 0), 0),
                ("RIGHTPADDING", (1, 0), (1, 0), 0),
                ("TOPPADDING", (0, 0), (-1, -1), 0),
            ]
        )
    )
    story.append(quick_table)
    story.append(Spacer(1, 8))
    story.append(
        box(
            [
                p("Zuerst der Maßstab, dann die Messung.", callout_title),
                p(
                    "Ohne Maßstab sind alle Werte in Pixel. Ein falscher Maßstab verändert Durchmesser, "
                    "Fläche und Dichte. Die Ampel zeigt „Maßstab fehlt“ in Rot.",
                    callout_body,
                ),
            ],
            GREEN_SOFT,
            ACCENT,
        )
    )
    story.append(Spacer(1, 10))
    story.append(p("Der Weg durch das Programm", h3))
    flow = [
        ("Bild", "laden"),
        ("Maßstab", "setzen"),
        ("ROI", "wählen"),
        ("Messung", "starten"),
        ("QC", "prüfen"),
        ("Export", "speichern"),
    ]
    flow_row = []
    flow_widths = []
    for index, (title, sub) in enumerate(flow):
        flow_row.append(p(f"<b>{title}</b><br/>{sub}", ParagraphStyle("flow", parent=small, alignment=TA_CENTER, textColor=GREEN)))
        flow_widths.append(2.55)
        if index < len(flow) - 1:
            flow_row.append(p(">", ParagraphStyle("arrow", parent=small, alignment=TA_CENTER, textColor=MUTED, fontSize=11)))
            flow_widths.append(0.45)
    flow_table = Table([flow_row], colWidths=[w * cm for w in flow_widths])
    flow_table.setStyle(
        TableStyle(
            [
                ("BACKGROUND", (0, 0), (-1, -1), GREEN_SOFT),
                ("BOX", (0, 0), (-1, -1), 0.5, ACCENT),
                ("INNERGRID", (0, 0), (-1, -1), 0.3, colors.white),
                ("VALIGN", (0, 0), (-1, -1), "MIDDLE"),
                ("TOPPADDING", (0, 0), (-1, -1), 5),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 5),
            ]
        )
    )
    story.append(flow_table)
    story.append(Spacer(1, 8))
    story.append(
        p(
            "Alle Bilder und Messwerte bleiben auf diesem Rechner. Es gibt keine Cloud und keine Anmeldung. "
            "Das Programm stellt keine Diagnose.",
            small,
        )
    )
    story.append(PageBreak())

    # ---------------------------------------------------------------- page 2
    story.append(image(HERE / "img" / "roi.png", 17.4, "ROI mit mehreren Regionen und einem Loch (Ausschlussfläche). Rechts in der Liste stehen die Flächen. Die Screenshots stammen aus einer früheren Alpha; einzelne Schaltflächen können anders aussehen."))
    story.append(Spacer(1, 4))
    story.append(p("1. Bild laden und Maßstab setzen", h2))
    story.append(
        p(
            "Laden Sie ein Bild über „Bild wählen …“ oder ziehen Sie die Datei in das Fenster. "
            "PNG, JPEG, TIFF und WebP werden unterstützt. Bei einem Z-Stapel oder mehreren Kanälen "
            "wählen Sie links die Ebene, die gemessen werden soll.",
            compact,
        )
    )
    story.append(p("<b>Maßstab aus der Datei:</b> Steht ein Wert in den Bilddetails, prüfen Sie ihn und klicken Sie „Übernehmen“.", compact))
    story.append(p("<b>Maßstab von Hand:</b> „Maßstab zeichnen“ anklicken. Zwei Punkte auf einer bekannten Strecke setzen. Länge in µm eintragen. „Setzen“ anklicken.", compact))
    story.append(p("<b>Kontrolle:</b> Der Maßstab gilt für das ganze Bild. Ein falscher Wert ist der häufigste Messfehler.", compact))

    story.append(Spacer(1, 4))
    story.append(p("2. Ausschnitt (ROI) zeichnen", h2))
    roi_left = [
        p("<b>Rechteck, Ellipse, Freihand:</b> Werkzeug wählen und im Bild zeichnen. Freihand mit Doppelklick schließen.", compact),
        p("<b>Mehrere Regionen:</b> Nach der ersten Region das Werkzeug erneut wählen. Alle Regionen zusammen messen.", compact),
        p("<b>Ausschlussfläche:</b> „Als Ausschlussfläche“ aktivieren. Die Region wird ein Loch, zum Beispiel für eine Luftblase.", compact),
        p("<b>Löschen:</b> In der Liste „×“ anklicken. „Region wiederherstellen“ holt die letzte Region zurück.", compact),
    ]
    roi_right = [
        p("<b>Verschieben:</b> Region anklicken und mit der Maus ziehen.", compact),
        p("<b>Größe ändern:</b> An den Ecken oder Kanten der Region ziehen.", compact),
        p("<b>Rückgängig:</b> „Rückgängig“ oder Strg+Z nimmt die letzte ROI-Aktion zurück.", compact),
        p("<b>Ausgabe:</b> „Maske PNG“, „Maske TIFF“ oder „ROIs als ZIP“ (ImageJ-Format). Die Liste zeigt jede Fläche in px².", compact),
    ]
    roi_table = Table(
        [[roi_left, roi_right]],
        colWidths=[8.9 * cm, 8.9 * cm],
    )
    roi_table.setStyle(
        TableStyle(
            [
                ("VALIGN", (0, 0), (-1, -1), "TOP"),
                ("LEFTPADDING", (0, 0), (0, 0), 0),
                ("RIGHTPADDING", (1, 0), (1, 0), 0),
                ("LEFTPADDING", (1, 0), (1, 0), 10),
            ]
        )
    )
    story.append(roi_table)
    story.append(Spacer(1, 4))
    story.append(
        box(
            [
                p("Messung nur im Ausschnitt", callout_title),
                p(
                    "Ohne ROI wird das ganze Bild gemessen. Mit ROI zählen nur Objekte, die vollständig "
                    "innerhalb der Messfläche liegen. Objekte am ROI-Rand werden wie Randobjekte behandelt.",
                    callout_body,
                ),
            ]
        )
    )
    story.append(PageBreak())

    # ---------------------------------------------------------------- page 3
    story.append(p("3. Messung einstellen", h2))
    story.append(
        p(
            "„Standard“ ist für die meisten Bilder richtig. Ändern Sie eine Einstellung nur, wenn das "
            "Ergebnis am Bild nicht passt. Nach jeder Änderung wird neu gemessen.",
            compact,
        )
    )
    settings = [
        ["Einstellung", "Bedeutung"],
        ["Kontrast / Polarität", "„Automatisch“ erkennt helle und dunkle Objekte. Sonst „Dunkle Kügelchen auf hell“ oder „Helle Kügelchen auf dunkel“ wählen."],
        ["Schwelle", "Verschiebt die Trennlinie zwischen Objekt und Hintergrund. Erst prüfen, dann ändern."],
        ["Min. / Max.", "Kleinste und größte erlaubte Größe. Splitter und große Artefakte ausschließen."],
        ["Rundheit", "1 ist ein Kreis. Kleinere Werte lassen unregelmäßige Objekte zu."],
        ["Solidität", "Fläche geteilt durch die Fläche der konvexen Hülle. 1 ist kompakt."],
        ["Max. Seitenverhältnis", "0 schaltet den Filter aus. Kleine Werte fordern runde Objekte."],
        ["Kanal", "Helligkeit, Rot, Grün oder Blau. Für Fettfärbungen oft Grün oder Helligkeit."],
        ["Klumpen trennen", "Trennt zusammenklebende Kügelchen mit einer Wasserscheide. Geschätzte Objekte tragen „ca.“."],
        ["Hintergrund ausgleichen", "Zieht einen unruhigen Hintergrund ab. Bei ungleichmäßiger Ausleuchtung."],
        ["Randobjekte auslassen", "Objekte am Bildrand werden nicht gezählt."],
    ]
    story.append(table(settings, [4.4, 13.2], font_size=7.8))
    story.append(Spacer(1, 6))
    story.append(p("Flat-Field: ungleichmäßiges Licht ausgleichen", h3))
    flat_text = [
        p("„Hintergrund beleuchten (Flat-Field)“ korrigiert eine ungleichmäßige Ausleuchtung.", compact),
        p("„Vorschau vorher/nachher“ zeigt beide Bilder. „Übernehmen“ ändert die Messung. „Abbrechen“ lässt das Original.", compact),
        p("Die Korrektur ist eine Bildvorbereitung. Sie ändert die Intensitäten. Deshalb im Bericht dokumentieren.", compact),
    ]
    flat_table = Table(
        [[flat_text, picture(HERE / "img" / "flat.png", 8.0)]],
        colWidths=[9.4 * cm, 8.4 * cm],
    )
    flat_table.setStyle(
        TableStyle(
            [
                ("VALIGN", (0, 0), (-1, -1), "TOP"),
                ("LEFTPADDING", (0, 0), (0, 0), 0),
                ("RIGHTPADDING", (1, 0), (1, 0), 0),
            ]
        )
    )
    story.append(flat_table)
    story.append(Spacer(1, 5))
    story.append(p("4. Z-Stapel und Volumen", h2))
    story.append(
        p(
            "Bei einem Z-Stapel misst analizez die Fläche in der gewählten Ebene. Für das Volumen "
            "braucht das Programm die Schichtdicke. Sie steht oft in den Metadaten. Sonst tragen Sie "
            "den Wert von Hand ein.",
            compact,
        )
    )
    story.append(
        box(
            [
                p("Volumen = Fläche × Schichtdicke × Anzahl der Schichten", callout_title),
                p(
                    "Das Ergebnis ist eine Schätzung aus der projizierten Fläche. Die Schichtdicke ist "
                    "keine Objekthöhe. Für eine echte 3D-Messung muss der ganze Stapel ausgewertet werden. "
                    "Das Volumen steht im PDF-Bericht.",
                    callout_body,
                ),
            ]
        )
    )
    story.append(PageBreak())

    # ---------------------------------------------------------------- page 4
    story.append(p("5. Ganzen Ordner auswerten", h2))
    story.append(
        p(
            "Die Stapelverarbeitung misst alle Bilder in einem Ordner mit denselben Einstellungen. "
            "Das spart Zeit und hält die Auswertung vergleichbar.",
            compact,
        )
    )
    story.append(p("<b>1.</b> Links unter „Stapelverarbeitung“ auf „Ganzen Ordner auswerten …“ klicken.", compact))
    story.append(p("<b>2.</b> Ordner wählen. Der Fortschritt zeigt das aktuelle Bild und die Anzahl.", compact))
    story.append(p("<b>3.</b> Mit „Abbrechen“ stoppen. Bereits fertige Bilder bleiben in der Übersicht.", compact))
    story.append(p("<b>4.</b> Nach dem Lauf liegen <b>analizez_objekte.csv</b> und <b>analizez_bilder.csv</b> im Ordner.", compact))
    story.append(Spacer(1, 3))
    story.append(image(HERE / "img" / "qc.png", 17.4, "Stapel-QC: eine Ampel pro Bild. Die Spalte „Grund / Warnung“ sagt, warum die Ampel rot oder gelb ist."))
    story.append(Spacer(1, 3))
    story.append(p("Stapel-QC lesen", h3))
    story.append(
        p(
            "Der Reiter „Stapel-QC“ zeigt alle Bilder als Tabelle. „Nur problematische Bilder“ blendet "
            "grüne Zeilen aus. Ein Klick auf den Dateinamen öffnet das Bild in der Analyse.",
            compact,
        )
    )
    story.append(
        table(
            [
                ["Ampel", "Bedeutung", "Typischer Grund und Maßnahme"],
                ["Grün", "Keine Warnung.", "Messen und visuell kontrollieren."],
                ["Gelb", "Prüfen. Die Werte können unsicher sein.", "Fokus prüfen, wenige Objekte, viele Randobjekte, Maßstab unsicher. Bild ansehen und Einstellungen prüfen."],
                ["Rot", "Nicht ohne Korrektur auswerten.", "Maßstab fehlt, Bild unscharf, über- oder unterbelichtet. Aufnahme oder Maßstab korrigieren."],
            ],
            [1.4, 3.2, 13.0],
            font_size=7.9,
            colors_by_row={1: GREEN_SOFT, 2: colors.HexColor("#FFF4DC"), 3: colors.HexColor("#FBE5E1")},
        )
    )
    story.append(Spacer(1, 6))
    story.append(p("Vor dem Stapelstart", h3))
    story.append(p("• Alle Bilder haben denselben Maßstab und dieselbe Färbung.", compact))
    story.append(p("• Die Einstellungen sind an einem Kontrollbild geprüft.", compact))
    story.append(p("• Der Zielordner ist bekannt. Dort entstehen die beiden CSV-Dateien.", compact))
    story.append(p("• Der Blindmodus ist nur an, wenn die Auswertung verblindet sein soll.", compact))
    story.append(Spacer(1, 5))
    story.append(p("Die Ampel ersetzt nicht den Blick ins Bild. Sie zeigt technische Probleme, nicht die biologische Richtigkeit.", small))
    story.append(Spacer(1, 6))
    story.append(
        box(
            [
                p("Blindmodus", callout_title),
                p(
                    "Im Protokoll können Sie „Blindmodus (Name verbergen)“ einschalten. Dann heißen die "
                    "Bilder „Bild 01“, „Bild 02“ und so weiter. Das hilft bei der verblindeten Auswertung.",
                    callout_body,
                ),
            ]
        )
    )
    story.append(PageBreak())

    # ---------------------------------------------------------------- page 5
    story.append(p("6. Ergebnisse exportieren", h2))
    story.append(
        p(
            "Alle Exporte öffnen einen Dateidialog. Prüfen Sie den Zielordner und den Dateinamen. "
            "Die Stapelverarbeitung schreibt ihre beiden CSV-Dateien direkt in den gewählten Ordner.",
            compact,
        )
    )
    exports = [
        ["Export", "Inhalt", "Ablage"],
        ["Messwerte als CSV", "Alle Objekte mit Größe, Form und Intensität.", "Dateidialog"],
        ["Kennzahlen als CSV", "Anzahl, Mittelwert, Median, SD, Perzentile, Dichte.", "Dateidialog"],
        ["GraphPad/Prism CSV", "Objektwerte und Bildwerte getrennt, Spalten pro Gruppe.", "Dateidialog"],
        ["Bild als PNG", "Bild mit Messoverlay.", "Dateidialog"],
        ["PDF-Bericht", "Bild, Einstellungen, Statistik, QC, Prüfsumme, Methoden.", "Dateidialog"],
        ["Fiji-CSV", "Tabelle mit Spaltenzuordnung und Abweichung.", "Dateidialog"],
    ]
    story.append(table(exports, [3.6, 10.4, 3.6], font_size=7.8))
    story.append(Spacer(1, 5))
    story.append(
        p(
            "Der PDF-Bericht enthält eine zweite Seite mit Statistik und Boxplot, wenn ein "
            "Gruppenvergleich vorliegt. Prüfsumme und Wiederholungsabweichung stehen im Bericht. "
            "„Methodentext kopieren“ übernimmt den Methodentext in ein Protokoll.",
            compact,
        )
    )
    story.append(Spacer(1, 5))
    story.append(
        box(
            [
                p("Welcher Export passt?", callout_title),
                p("<b>Für die weitere Statistik:</b> Messwerte oder Kennzahlen als CSV.", callout_body),
                p("<b>Für GraphPad/Prism:</b> GraphPad/Prism CSV. Objekt- und Bildwerte sind getrennt.", callout_body),
                p("<b>Für die Dokumentation:</b> PDF-Bericht mit Bild, QC und Methoden.", callout_body),
                p("<b>Für einen schnellen Blick:</b> Bild als PNG.", callout_body),
            ]
        )
    )
    story.append(Spacer(1, 5))
    story.append(p("7. Beispiel laden und prüfen", h2))
    story.append(
        p(
            "„Beispiel laden“ öffnet einen kleinen Satz synthetischer Bilder. Die richtige Anzahl und "
            "die richtigen Größen sind bekannt. Nach der Messung zeigt die App einen Vergleich. So "
            "prüfen Sie, ob analizez auf Ihrem Rechner richtig rechnet.",
            compact,
        )
    )
    story.append(p("<b>Bestanden:</b> Anzahl und Größe passen zur bekannten Wahrheit.", compact))
    story.append(p("<b>Nicht bestanden:</b> Das Programm rechnet auf diesem Rechner anders als erwartet.", compact))
    story.append(Spacer(1, 3))
    story.append(
        box(
            [
                p("Wenn die Beispielprüfung nicht besteht", callout_title),
                p("1. Prüfen Sie, ob ein Maßstab gesetzt ist.", callout_body),
                p("2. Klicken Sie „Standard“, damit keine alten Einstellungen gelten.", callout_body),
                p("3. Sehen Sie sich das Kontrollbild und die ROI an.", callout_body),
                p("4. Notieren Sie die angezeigte Zahl und die Abweichung.", callout_body),
                p("5. Schicken Sie einen Screenshot an Meralchen.", callout_body),
            ],
            colors.HexColor("#FBE5E1"),
            RED,
        )
    )
    story.append(Spacer(1, 5))
    story.append(
        p(
            "Der Beispielsatz ist kein biologisches Bild. Er prüft die Rechnung, nicht die Färbung "
            "und nicht die Biologie.",
            small,
        )
    )
    story.append(PageBreak())

    # ---------------------------------------------------------------- page 6
    story.append(p("8. Tipps und Grenzen", h2))
    tips = [
        "<b>Immer am Bild kontrollieren.</b> Gelbe Ringe sind Kandidaten. Blaue Flächen sind Schwellenflächen. Die Wolkenkarte zeigt Cluster.",
        "<b>Keine Diagnose.</b> analizez beschreibt Bilddaten. Es sagt nichts über Krankheit oder Gesundheit.",
        "<b>Gleiche Einstellungen für gleiche Gruppen.</b> Vergleichen Sie nur Bilder mit gleichem Maßstab, gleicher Färbung und gleichen Einstellungen.",
        "<b>Randobjekte</b> können die Verteilung verschieben. Bei kleinen Bildern „Angeschnittene Kügelchen am Rand auslassen“ aktivieren.",
        "<b>Überbelichtete Bilder</b> liefern zu große Flächen. Die Ampel prüfen.",
        "<b>Klumpen</b> werden getrennt, aber die Trennung ist eine Schätzung. „ca.“ bedeutet geschätzt.",
        "<b>Maßstab</b> immer prüfen. Ein falscher Maßstab ist der häufigste Fehler.",
        "<b>Sitzung:</b> Bild, ROIs und Einstellungen werden gespeichert. Nach einem Absturz bietet das Programm die Wiederherstellung an.",
        "<b>Protokoll speichern:</b> Für eine reproduzierbare Auswertung die Einstellungen als JSON sichern.",
    ]
    for item in tips:
        story.append(p("• " + item, compact))
    story.append(Spacer(1, 5))
    story.append(p("Kurze Begriffe", h3))
    story.append(
        table(
            [
                ["Begriff", "Bedeutung"],
                ["ROI", "Ausschnitt, in dem gemessen wird."],
                ["D_eq", "Durchmesser eines Kreises mit derselben Fläche."],
                ["Rundheit", "1 ist ein Kreis. Kleinere Werte sind unregelmäßig."],
                ["Solidität", "1 ist kompakt. Kleinere Werte haben Einbuchtungen."],
                ["Flat-Field", "Ausgleich einer ungleichmäßigen Ausleuchtung."],
                ["QC", "Technische Qualitätskontrolle mit der Ampel."],
            ],
            [3.0, 14.6],
            font_size=7.8,
        )
    )
    story.append(Spacer(1, 5))
    story.append(p("Wenn etwas nicht klappt", h3))
    problems = [
        ["Problem", "Erste Prüfung"],
        ["Keine Objekte", "Schwelle, Polarität und Mindestgröße prüfen."],
        ["Zu viele kleine Punkte", "Mindestgröße erhöhen und Rauschen prüfen."],
        ["Objekte fehlen", "Maximale Größe, Randfilter und ROI prüfen."],
        ["Alle Ampeln rot", "Maßstab und Belichtung prüfen."],
        ["Beispiel nicht bestanden", "„Standard“ laden, Maßstab prüfen, Screenshot notieren."],
        ["PDF ohne Bild", "Bild erneut laden und Bericht neu speichern."],
    ]
    story.append(table(problems, [4.7, 12.9], font_size=7.9))
    story.append(Spacer(1, 7))
    story.append(
        box(
            [
                p("Drei Regeln für jede Auswertung", callout_title),
                p("<b>1.</b> Maßstab prüfen. <b>2.</b> Ergebnis am Bild prüfen. <b>3.</b> Einstellungen im Protokoll sichern.", callout_body),
            ],
            GREEN_SOFT,
            ACCENT,
        )
    )
    story.append(Spacer(1, 7))
    story.append(rule())
    story.append(Spacer(1, 5))
    story.append(
        p(
            "Kontakt: Bitte Screenshot, Bildname und die Schritte notieren. So lässt sich ein Fehler "
            "schneller finden. Dieses Handbuch beschreibt analizez Alpha. Die Schaltflächen können "
            "sich in späteren Versionen ändern.",
            small,
        )
    )

    doc.build(story)
    print(OUT)


if __name__ == "__main__":
    build()
