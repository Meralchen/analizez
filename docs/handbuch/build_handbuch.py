#!/usr/bin/env python3
"""Build the German analizez v0.l handbook (at most ten pages).

Run from the repository root:
    /tmp/hbvenv/bin/python docs/handbuch/build_handbuch.py
"""
from pathlib import Path

from reportlab.lib import colors
from reportlab.lib.enums import TA_CENTER, TA_LEFT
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
body = ParagraphStyle("body", parent=styles["BodyText"], fontName="Helvetica", fontSize=9.2, leading=12.2, textColor=INK, spaceAfter=5)
compact = ParagraphStyle("compact", parent=body, fontSize=8.4, leading=10.8, spaceAfter=2)
small = ParagraphStyle("small", parent=compact, fontSize=7.4, leading=9.2, textColor=MUTED)
h1 = ParagraphStyle("h1", parent=styles["Title"], fontName="Helvetica-Bold", fontSize=26, leading=29, textColor=INK, alignment=TA_LEFT, spaceAfter=4)
h2 = ParagraphStyle("h2", parent=styles["Heading2"], fontName="Helvetica-Bold", fontSize=14, leading=17, textColor=GREEN, spaceBefore=4, spaceAfter=6)
h3 = ParagraphStyle("h3", parent=styles["Heading3"], fontName="Helvetica-Bold", fontSize=10.2, leading=12.5, textColor=INK, spaceBefore=5, spaceAfter=2)
caption = ParagraphStyle("caption", parent=small, fontSize=7.0, leading=8.6, textColor=MUTED, spaceBefore=3)
box_title = ParagraphStyle("box_title", parent=body, fontName="Helvetica-Bold", fontSize=9.0, leading=11, textColor=GREEN, spaceAfter=2)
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
    table = Table(
        [
            [
                [
                    p(title, box_title),
                    p(text, box_body),
                ]
            ]
        ],
        colWidths=[17.4 * cm],
    )
    table.setStyle(
        TableStyle(
            [
                ("BACKGROUND", (0, 0), (-1, -1), CREAM),
                ("BOX", (0, 0), (-1, -1), 0.6, LINE),
                ("LEFTPADDING", (0, 0), (-1, -1), 10),
                ("RIGHTPADDING", (0, 0), (-1, -1), 10),
                ("TOPPADDING", (0, 0), (-1, -1), 7),
                ("BOTTOMPADDING", (0, 0), (-1, -1), 7),
            ]
        )
    )
    return table


def table(rows, widths, header=True, font_size=7.8):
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
                        leading=font_size + 2.2,
                        textColor=cell_color,
                    ),
                )
                for cell in row
            ]
        )
    t = Table(data, colWidths=[w * cm for w in widths], repeatRows=1 if header else 0)
    style = [
        ("VALIGN", (0, 0), (-1, -1), "TOP"),
        ("LEFTPADDING", (0, 0), (-1, -1), 5),
        ("RIGHTPADDING", (0, 0), (-1, -1), 5),
        ("TOPPADDING", (0, 0), (-1, -1), 4),
        ("BOTTOMPADDING", (0, 0), (-1, -1), 4),
        ("LINEBELOW", (0, 0), (-1, -1), 0.35, LINE),
    ]
    if header:
        style += [("BACKGROUND", (0, 0), (-1, 0), GREEN)]
    t.setStyle(TableStyle(style))
    return t


def header_footer(canvas, doc):
    canvas.saveState()
    canvas.setFillColor(GREEN)
    canvas.rect(0, A4[1] - 9, A4[0], 9, stroke=0, fill=1)
    canvas.setFont("Helvetica", 7)
    canvas.setFillColor(MUTED)
    canvas.drawString(42, 24, "analizez · Handbuch für die Auswertung · Alpha v0.l")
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
        title="analizez – Handbuch für die Auswertung (Alpha v0.l)",
        author="analizez",
        subject="Arbeitsablauf für die Mikroskop-Auswertung",
    )
    frame = Frame(42, 42, A4[0] - 84, A4[1] - 98, id="main", showBoundary=0)
    doc.addPageTemplates([PageTemplate(id="page", frames=[frame], onPage=header_footer)])
    story = []

    # Page 1: cover and quick start.
    story += [
        p("analizez · ALPHA v0.l", ParagraphStyle("brand", parent=small, textColor=ACCENT, fontSize=8.2, leading=10)),
        p("Handbuch für die<br/>Auswertung", h1),
        p("Von der Mikroskopaufnahme bis zur Zahl", ParagraphStyle("lead", parent=body, fontSize=12.5, leading=15, textColor=GREEN)),
        Spacer(1, 6),
        p(
            "Dieses Handbuch beschreibt den Arbeitsablauf im Labor. Sie brauchen keine "
            "Programmierkenntnisse. Die Oberfläche spricht Deutsch oder Englisch; oben rechts "
            "umschalten. Deutsch ist voreingestellt. Alle Bilder und Messwerte bleiben auf "
            "diesem Rechner. Das Programm stellt keine Diagnose.",
        ),
        p("Schnellstart", h2),
    ]
    steps = [
        ("1. Bild laden", "Eigenes Bild wählen oder „Beispiel laden“ anklicken."),
        ("2. Maßstab setzen", "Wert aus der Datei prüfen oder µm pro Pixel eintragen. Fehlt er, „Maßstab zeichnen“ verwenden."),
        ("3. Vorlage wählen", "Tröpfchen, Protein oder Kolokalisation. Die Vorlage ist ein Startpunkt."),
        ("4. Auswerten", "Die gelben Ringe am Bild kontrollieren. Bei „≈“ ist ein Objekt geschätzt."),
        ("5. Tabelle prüfen", "Sortieren, filtern, Zeile anklicken. Mehrfachauswahl zeigt Summen."),
        ("6. Speichern", "CSV für Excel, PDF für die Dokumentation, Statistik-CSV für die Auswertung."),
    ]
    story.append(table([[a, b] for a, b in steps], [4.4, 13.0], header=False))
    story += [
        Spacer(1, 6),
        box(
            "Zuerst der Maßstab, dann die Messung.",
            "Ohne Maßstab sind alle Werte in Pixel. Ein falscher Maßstab verändert Durchmesser, "
            "Fläche und Dichte. Die Ampel zeigt „Maßstab fehlt“ in Rot.",
        ),
        Spacer(1, 8),
        p("Der Weg durch das Programm", h3),
        p("Bild → Maßstab → Vorlage → Auswerten → Tabelle → Export", compact),
        p(
            "Tipp: Beim ersten Öffnen führt der Assistent in vier Schritten durch genau diesen Weg. "
            "Jeden Schritt können Sie überspringen. Am Ende steht das Ergebnis. Über „Erste Schritte“ "
            "links im Bildbereich öffnen Sie den Assistenten erneut.",
            compact,
        ),
    ]
    story.append(PageBreak())

    # Page 2: assistant.
    story += [
        p("1. Der erste Start", h2),
        image("assistent.png", 15.4, "Der Assistent nach Schritt 4: oben das Ergebnis, unten „Fertig“. Jeder Schritt hat „Überspringen“."),
        p(
            "Beim ersten Öffnen erscheint der Assistent. Er stellt vier kurze Fragen: Bild laden, "
            "Maßstab setzen, passendes Protokoll vorschlagen, auswerten. Jeder Schritt lässt sich "
            "überspringen. Der Zustand bleibt gespeichert: Nach einem Neustart erscheint der "
            "Assistent nicht wieder, wenn Sie ihn beendet haben.",
            compact,
        ),
        p("Was macht der Assistent?", h3),
        (
            table(
                [
                    ["Schritt", "Was Sie tun", "Was das Programm tut"],
                    ["1 Bild", "Datei wählen oder Beispiel laden", "Bild und Bilddetails laden"],
                    ["2 Maßstab", "Wert übernehmen oder zeichnen", "Rechnet Pixel in µm um"],
                    ["3 Protokoll", "Vorschlag annehmen oder ändern", "Setzt Kanal, Schwelle und Gruppe"],
                    ["4 Auswerten", "„Jetzt auswerten“ anklicken", "Misst und zeigt Anzahl, Mittelwert und QC"],
                ],
                [2.2, 7.8, 7.4],
            )
        ),
        p(
            "Der Vorschlag richtet sich nach dem Dateinamen: „protein“ schlägt Protein vor, "
            "„coloc“ oder „colok“ schlägt Kolokalisation vor, sonst Tröpfchen. Sie können jede "
            "Vorlage mit einem Klick ändern.",
            small,
        ),
    ]
    story.append(PageBreak())

    # Page 3: image and scale, errors.
    story += [
        p("2. Bild und Maßstab", h2),
        image("beispiel.png", 15.4, "Beispielbild mit bekannter Wahrheit. Oben rechts steht die Version v0.l."),
        p(
            "„Bild wählen …“ öffnet den Dateidialog. Sie können die Datei auch ins Fenster ziehen. "
            "PNG, JPEG, TIFF und WebP werden gelesen. Bei einem Z-Stapel oder mehreren Kanälen "
            "wählen Sie links die Ebene.",
            compact,
        ),
        p("Maßstab prüfen", h3),
        p(
            "Steht ein µm/px-Wert in den Bilddetails, prüfen Sie ihn und klicken „Übernehmen“. "
            "Sonst tragen Sie den Wert von Hand ein oder zeichnen eine bekannte Strecke: "
            "„Maßstab zeichnen“, zwei Punkte setzen, Länge in µm eintragen, „Setzen“.",
            compact,
        ),
        box(
            "Fehlermeldungen mit Rat",
            "„Kein Maßstab gesetzt. Tragen Sie µm pro Pixel ein oder zeichnen Sie den Maßstab, "
            "sonst sind alle Werte in Pixel.“ Diese Meldung steht direkt über dem Bild.",
        ),
    ]
    story.append(PageBreak())

    # Page 4: object table.
    story += [
        p("3. Objekttabelle", h2),
        image("tabelle.png", 15.9, "Objekttabelle mit Sortierung, Filtern, Auswahlsumme und 12 ausgewählten Objekten."),
        p(
            "Unter dem Bild steht die Tabelle aller Objekte. Die Spalten Nr., Ø, Fläche, Rundheit, "
            "Mittel und Gruppe sind sortierbar: auf den Spaltenkopf klicken. Ein zweiter Klick "
            "dreht die Reihenfolge.",
            compact,
        ),
        p(
            "Filter: Nummer suchen, Durchmesser von/bis und Gruppe. „Alle sichtbaren auswählen“ "
            "markiert die gefilterten Zeilen. Unten steht dann die Summe: Anzahl, Fläche und "
            "mittlerer Durchmesser. „Auswahl aufheben“ löscht die Markierung.",
            compact,
        ),
        p(
            "Ein Klick auf eine Zeile springt zum Objekt im Bild und hebt es hervor. So finden Sie "
            "einen Ausreißer ohne Suchen. Die Tabelle zeigt höchstens 2000 Zeilen; bei sehr vielen "
            "Objekten grenzen Sie mit dem Filter ein.",
            compact,
        ),
    ]
    story.append(PageBreak())

    # Page 5: channels.
    story += [
        p("4. Kanäle und Kanalrechnung", h2),
        image("kanal.png", 15.4, "Kanalansicht mit LUT. Jeder Kanal hat eigene Farbe und eigenen Kontrast."),
        p(
            "Die Kanalansicht ist eine Vorschau. Gemessen wird weiter mit dem Originalbild. "
            "Wählen Sie oben in der Leiste: Original, LUT (alle Kanäle), Rot, Grün, Blau, Grau "
            "oder A−B/A÷B.",
            compact,
        ),
        (
            table(
                [
                    ["Anzeige", "Was sie zeigt", "Wann sie hilft"],
                    ["LUT", "Rot, Grün und Blau mit eigener Farbe und eigenem Kontrast", "Proteinverteilung und Überlagerung beurteilen"],
                    ["Rot / Grün / Blau", "Nur ein Kanal, mit LUT und Reglern", "Schwaches Signal in einem Kanal prüfen"],
                    ["A−B", "Orange: A größer. Blau: B größer", "Unterschied zwischen zwei Färbungen sehen"],
                    ["A÷B", "Hell: viel A pro B", "Verhältnis statt Differenz beurteilen"],
                ],
                [2.7, 7.5, 7.2],
            )
        ),
        p(
            "LUT und Kontrast ändern nur die Anzeige. Die Messwerte bleiben unverändert. "
            "A−B und A÷B sind ebenfalls Vorschauen; für die Statistik nutzen Sie die Kanaldaten "
            "im Bericht.",
            small,
        ),
    ]
    story.append(PageBreak())

    # Page 6: statistics.
    story += [
        p("5. Statistik in einfachen Worten", h2),
        p(
            "Die Statistik beantwortet zwei Fragen: Unterscheiden sich Gruppen? Und unterscheiden "
            "sich zwei Messungen am selben Objekt? Öffnen Sie links „Gruppenvergleich“.",
            compact,
        ),
        image("statistik_crop.png", 9.4, "Gruppenvergleich: Modus, Gruppen A/B/C und „Vergleichen“. Die Ergebnisse stehen darunter."),
        p("Drei oder mehr unabhängige Gruppen", h3),
        p(
            "Tragen Sie die Werte für Gruppe A, B und C ein, getrennt durch Komma oder Leerzeichen. "
            "Der Kruskal-Wallis-Test prüft, ob mindestens eine Gruppe anders liegt. Er sagt noch "
            "nicht, welche. Das macht der paarweise Dunn-Test. Weil mehrfach getestet wird, "
            "korrigiert Holm die p-Werte: nur korrigierte Werte zählen.",
            compact,
        ),
        p("Zwei Messreihen am selben Objekt", h3),
        p(
            "Wählen Sie „Gepaart (2 Messreihen)“. Der gepaarte t-Test vergleicht die Differenz "
            "vor/nach. Der Wilcoxon-Test ist die robuste Variante ohne Normalverteilungsannahme. "
            "Beide brauchen vollständige Paare; unvollständige Paare werden weggelassen.",
            compact,
        ),
        box(
            "Stichprobengröße und Warnungen",
            "Die App zeigt n pro Gruppe. Bei zu kleinen Gruppen erscheint ein Hinweis: "
            "Kruskal-Wallis braucht mindestens zwei Werte pro Gruppe, für einen sinnvollen "
            "paarweisen Vergleich besser drei. Der Test ersetzt nicht den Blick auf die Verteilung.",
        ),
        p(
            "Alles erscheint im PDF-Bericht und in der Statistik-CSV. Der Boxplot steht im "
            "Bericht. Für eine Publikation prüfen Sie die Testwahl mit einer Statistikerin.",
            small,
        ),
    ]
    story.append(PageBreak())

    # Page 7: protocols and blind mode.
    story += [
        p("6. Protokolle und Blindmodus", h2),
        image("protokoll.png", 10.2, "Protokollvorlagen, Blindmodus und Gruppenname. Darunter der Gruppenvergleich."),
        p(
            "Ein Protokoll speichert alle Einstellungen als JSON: Kanal, Schwelle, Größe, "
            "Protein- und Kolokalisation, Gruppe und Blindmodus. „Protokoll speichern …“ legt "
            "die Datei ab. „Protokoll laden …“ zeigt vor dem Übernehmen eine Vorschau.",
            compact,
        ),
        p("Version, Prüfsumme und Warnungen", h3),
        p(
            "Jedes Protokoll trägt Version 2 und eine Prüfsumme. Beim Laden prüft die App beides. "
            "Eine andere Version, fehlende Felder oder eine geänderte Datei erzeugen eine Warnung. "
            "Die Vorschau zeigt Maßstab, Schwelle, Größe, Polarität, Kanal, Protein, A/B und Gruppe. "
            "Erst „Übernehmen“ ändert die Messung.",
            compact,
        ),
        p("Vorlagen", h3),
        (
            table(
                [
                    ["Vorlage", "Gedacht für", "Setzt zum Beispiel"],
                    ["Tröpfchen", "Fettkugeln auf hellem Grund", "Standardkanal, Größe, Rundheit"],
                    ["Protein", "Protein im Tröpfchen", "Grün, positives Verhältnis 2,0"],
                    ["Kolokalisation", "zwei Färbungen im selben Bild", "A/B Grün/Rot, Schwelle 30"],
                ],
                [3.0, 7.0, 7.4],
            )
        ),
        p(
            "Blindmodus: Dateinamen werden zu „Bild 01“, „Bild 02“. Die Gruppen bleiben A/B. "
            "So können Sie auswerten, ohne die Behandlung zu kennen.",
            compact,
        ),
    ]
    story.append(PageBreak())

    # Page 8: folders, groups, CLI.
    story += [
        p("7. Stapel über Ordner", h2),
        p(
            "„Ganzen Ordner auswerten …“ misst alle Bilder im Ordner und in seinen Unterordnern. "
            "Jeder Unterordner wird eine Gruppe. Die Gruppe steht automatisch in der Gruppenspalte; "
            "Dateien direkt im Hauptordner bekommen die Gruppe aus dem Protokoll, standardmäßig A.",
            compact,
        ),
        p("Drei CSVs", h3),
        (
            table(
                [
                    ["Datei", "Inhalt"],
                    ["analizez_objekte.csv", "Eine Zeile pro Objekt, mit Gruppe"],
                    ["analizez_bilder.csv", "Eine Zeile pro Bild, mit Gruppe und QC"],
                    ["analizez_gruppen.csv", "Eine Zeile pro Gruppe: Bilder, Objekte, Mittelwerte, Bedeckung"],
                ],
                [5.6, 11.8],
            )
        ),
        p(
            "Vor dem Start prüft die App die Maßstäbe. Liegen verschiedene Maßstäbe im Ordner, "
            "startet sie nicht und sagt: „Im Ordner liegen verschiedene Maßstäbe. Werten Sie die "
            "Gruppen getrennt aus oder setzen Sie für alle Bilder denselben Maßstab.“ "
            "Das verhindert den häufigsten Stapelfehler.",
            compact,
        ),
        p("Kommandozeile ohne Fenster", h3),
        p(
            "analizez --batch &lt;ordner&gt; --protocol &lt;json&gt; --out &lt;csv&gt;",
            ParagraphStyle("code", parent=compact, fontName="Courier", fontSize=8.2, textColor=GREEN),
        ),
        p(
            "Der Befehl wertet den Ordner rekursiv aus und schreibt eine CSV. Die Gruppe kommt "
            "auch hier aus dem Unterordner. Nützlich für große Serien und für Skripte.",
            compact,
        ),
        Spacer(1, 6),
        box(
            "Beispiel für die Ordnerstruktur",
            "Versuch/ mit den Unterordnern Kontrolle/ und Behandlung/. Die CSV enthält dann "
            "die Gruppe Kontrolle für die Bilder aus Kontrolle/ und Behandlung für die Bilder "
            "aus Behandlung/. Bilder direkt in Versuch/ bekommen die Protokollgruppe, standardmäßig A.",
        ),
    ]
    story.append(PageBreak())

    # Page 9: errors and glossary.
    story += [
        p("8. Wenn etwas nicht klappt", h2),
        p("Jede Meldung sagt, was Sie als Nächstes tun können.", compact),
        (
            table(
                [
                    ["Meldung", "Was zu tun ist"],
                    ["Kein Maßstab gesetzt", "µm pro Pixel eintragen oder Maßstab zeichnen. Sonst sind alle Werte in Pixel."],
                    ["Bild lässt sich nicht lesen", "Format prüfen (PNG, JPEG, TIFF, WebP) und Datei erneut öffnen."],
                    ["Zu wenige Objekte", "Helligkeit, Mindestgröße und Ausschnitt prüfen, dann erneut messen."],
                    ["Protokoll passt nicht zum Bild", "Maßstab und Kanal prüfen, passendes Protokoll laden."],
                    ["Verschiedene Maßstäbe im Ordner", "Gruppen getrennt auswerten oder einen gemeinsamen Maßstab setzen."],
                ],
                [5.6, 11.8],
            )
        ),
        Spacer(1, 6),
        p("Kurzes Glossar", h2),
        (
            table(
                [
                    ["Begriff", "Bedeutung"],
                    ["ROI", "Ausschnitt, in dem gemessen wird. Ohne ROI: ganzes Bild."],
                    ["D_eq", "Durchmesser eines Kreises mit derselben Fläche."],
                    ["Rundheit", "1 ist ein Kreis. Kleinere Werte sind unregelmäßig."],
                    ["Solidität", "1 ist kompakt. Kleinere Werte haben Einbuchtungen."],
                    ["LUT", "Farbtabelle für die Anzeige eines Kanals. Ändert nicht die Messung."],
                    ["Kruskal-Wallis", "Test für drei oder mehr unabhängige Gruppen."],
                    ["Dunn", "Paarweiser Vergleich nach Kruskal-Wallis."],
                    ["Holm", "Korrektur für mehrere Tests. Verhindert zu viele Zufallstreffer."],
                    ["Gepaart", "Zwei Werte vom selben Objekt, zum Beispiel vor/nach."],
                    ["QC", "Technische Qualitätskontrolle mit der Ampel."],
                    ["Protokoll", "JSON-Datei mit allen Einstellungen und Prüfsumme."],
                ],
                [3.4, 14.0],
            )
        ),
        Spacer(1, 6),
        box(
            "Kontrolle bleibt Pflicht",
            "Gelbe Ringe sind Kandidaten, keine Diagnose. Prüfen Sie das Kontrollbild. "
            "Bei Unsicherheit: Screenshot, Bildname und Schritte notieren und an Meralchen schicken.",
        ),
    ]

    doc.build(story)
    print(OUT)


if __name__ == "__main__":
    build()
