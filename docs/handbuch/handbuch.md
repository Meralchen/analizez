# analizez – Handbuch (Alpha 0.r2)

Dieses Handbuch beschreibt die neue Oberfläche in kurzen Schritten. Sie brauchen
keine Programmierkenntnisse. Alle Bilder und Messwerte bleiben auf Ihrem Rechner.
Das Programm stellt keine Diagnose.

![Hauptfenster hell](img/haupt-hell.png)

Der rote Faden: **Bild laden → Maßstab setzen → erkennen → Prüfliste → Auswertung
→ Bericht.** Die Statuszeile unten zeigt jederzeit Bildgröße, Maßstab, Zoom und
die endgültige Zahl.

## 1. Der erste Start

![Onboarding](img/onboarding.png)

Beim ersten Start führt der Assistent in vier Schritten durch die wichtigsten
Einstellungen: Bild laden, Maßstab, Protokoll und Auswertung. Jeder Schritt lässt
sich überspringen. Über **Hilfe → Erste Schritte wiederholen** holen Sie ihn
zurück.

Oben rechts finden Sie jederzeit:

- **Überprüfen** mit der Zahl der offenen Kandidaten.
- **Messen** für einen neuen Lauf.
- **D** für hell und dunkel.
- **?** für die Hilfe.

Die Sprache wechseln Sie im Menü **Einstellungen**. Die Oberfläche gibt es auf
Deutsch und Englisch.

## 2. Das Hauptfenster

![Einfach-Modus](img/einfach.png)

Das Fenster hat drei Bereiche:

- **Links** die Arbeitsschritte: Bild, Maßstab, Erkennen und die wichtigsten
  Regler.
- **In der Mitte** das Bild mit gelben Ringen um erkannte Objekte.
- **Rechts** die Ergebnisleiste mit Anzahl, Größe, QC und den nächsten Schritten.

Ganz unten steht die Statuszeile: Bildgröße, Maßstab, Zoom, endgültige Zahl und
die Zahl der offenen Kandidaten.

### Einfach und alle Parameter

Im linken Panel schalten Sie mit **Arbeit / Mehr** zwischen dem kurzen Weg und
den Zusatzwerkzeugen um. Ganz oben sitzt der Schalter **Alle Parameter**. Ist er
aus, sehen Sie nur die tägliche Arbeit. Ist er an, erscheinen alle Regler und
Werkzeuge auf einmal.

![Alle Parameter](img/alle-parameter.png)

![Mehr](img/mehr.png)

Unter **Mehr** liegen Schwellenvergleich, Kolokalisation, Linienprofil, Zeitreihe,
Z-Stapel, Flat-Field und das Protokoll. Sie müssen nichts davon einschalten, wenn
Ihre Frage es nicht braucht.

### Ergebnisleiste

Die rechte Leiste nennt die **endgültige Zahl** (sicher plus bestätigt), die
offenen Kandidaten, den mittleren Durchmesser, die Fläche und die QC-Ampel. Ein
Klick auf **Prüfliste** öffnet die unsicheren Kandidaten. **Details** zeigt alle
Kennzahlen. Die Leiste lässt sich einklappen, damit das Bild mehr Platz bekommt.

## 3. Bild und Maßstab

![Kleines Fenster](img/klein.png)

**Bild wählen …** öffnet den Dateidialog. Sie können eine Datei auch ins Fenster
ziehen oder den Pfad direkt in das Feld **Bildpfad** schreiben und **Öffnen**
klicken. Das ist praktisch, wenn kein Dateidialog verfügbar ist.

Prüfen Sie zuerst den Maßstab. Steht ein Wert in den Bilddetails, übernehmen Sie
ihn. Sonst tragen Sie **µm pro Pixel** ein oder zeichnen eine bekannte Strecke.
Fehlt der Maßstab, fragt das Fenster **Maßstab fehlt** nach. Ohne Maßstab sind
alle Werte in Pixel; Dichte und Volumen fehlen dann.

Das Programm rechnet nicht mit einem erfundenen µm-Wert. Die gewählte Einheit
steht in der Statuszeile, in den Exporten und im Bericht.

## 4. Erkennen

Die Erkennung trennt Objekte vom Hintergrund. Der wichtigste Regler ist die
**Schwelle**. Die Methode (Otsu, Triangle, Yen, Li, Huang) bestimmt den Startwert;
der Regler verschiebt ihn bewusst. Die gewählte Methode steht im Methodentext und
im Protokoll.

- **Mindestgröße** und **Höchstgröße** begrenzen die Kandidaten.
- **Rundheit** und **Solidität** filtern formfremde Objekte.
- **Trennschärfe** steuert die Wasserscheide für zusammenklebende Objekte. Mehr
  Trennschärfe trennt vorsichtiger; weniger trennt mehr Klumpen.
- **Hintergrund ungleichmäßig** erscheint als Warnung. Dann Flat-Field einschalten
  oder den Ausschnitt ändern.

Die gelben Ringe sind Kandidaten, keine Diagnose. Prüfen Sie das Bild und die
Prüfliste, bevor Sie die Zahl verwenden.

## 5. Prüfliste

![Prüfliste mit Filtern](img/pruefliste.png)

Die Prüfliste zeigt unsichere Kandidaten: am Rand, zu klein, zu groß, berührt,
kontrastschwach oder auffällig in der Form. Die Filter oben zählen jede Gruppe.
**Unsicherste zuerst** ändert nur die Reihenfolge.

- **Objekt** bestätigt den Fund.
- **Kein Objekt** sortiert ihn aus.
- **Später** lässt ihn offen.

Nur sichere und bestätigte Objekte zählen. Die endgültige Zahl ist **sicher plus
bestätigt**. Offene und aussortierte Kandidaten zählen nicht. Die Entscheidungen
werden lokal gespeichert; die nächste Prüfliste kann daraus vorsortieren.

## 6. Auswertung mit vier Karten

![Auswertung mit vier Karten](img/auswertung.png)

Der Tab **Auswertung** sammelt vier Werkzeuge für Publikation und Vergleich. Sie
bleiben auch im Einfach-Modus sichtbar.

### Methoden-Absatz

![Methodentext](img/methodentext.png)

Der fertige Text nennt Version, Bild, Maßstab, Schwellenverfahren, Trennschärfe,
Grenzen, Ausschlüsse und die endgültige Zahl. Sie können ihn kopieren oder als
`.txt` speichern. Mit **Pfad** und **Unter Pfad speichern** geht es ohne
Dateidialog.

### Reproduzierbarkeit

![Protokoll](img/protokoll.png)

Das Protokoll speichert alle Einstellungen als JSON, dazu die Prüfsumme der
Bilddatei und den Fingerabdruck des Ergebnisses. Beim Laden prüft die App beides.
Die Vorschau sagt, ob das Protokoll vollständig ist und ob der Fingerabdruck noch
übereinstimmt. Erst **Übernehmen** ändert die Messung.

### Verteilung und Kontrolle

![Verteilung mit Kontrolle](img/verteilung.png)

Das Histogramm zeigt die aktuelle Gruppe. Eine Kontrollmessung laden Sie als CSV
über den Pfad. Danach stehen beide Verteilungen nebeneinander, mit Kennzahlen,
Effektgröße und Test. Die Kontrolle ist eine zweite Messreihe, kein Beweis für
eine biologische Wirkung.

### Fiji-Vergleich

![Fiji-Vergleich](img/fiji.png)

Laden Sie eine Fiji-CSV über den Pfad. Ordnen Sie die Spalten für Fläche,
Durchmesser und Gruppe zu. Der Vergleich zeigt Anzahl, Median, Differenz und
Prozent je Seite. Einheiten müssen zusammenpassen. Der Abgleich zeigt die
Abweichung; er behauptet keine identische Segmentierung.

## 7. Speichern, Export und Bericht

Die Statuszeile und die Exportknöpfe arbeiten mit derselben Zahl. Im Bereich
**Export** können Sie einen **Export-Pfad** eintragen. Dann speichern die Knöpfe
ohne Dateidialog; die Endung wird automatisch ergänzt. Bleibt das Feld leer,
öffnet sich der normale Dateidialog.

- **Messwerte als CSV** – eine Zeile pro Objekt, mit Gruppe, Prüfung und Prüfzeit.
- **Objekte als Excel** – echte `.xlsx`-Datei mit Zahlen und Einheiten.
- **PDF-Bericht** – Datum, Version, Bild, Prüfsumme, Einstellungen, QC, Statistik
  und Bild mit Maßstabsbalken.
- **Abbildung PDF / SVG** – Titel, Objektkreise und Maßstabsbalken für die
  Publikation.

### Projekt speichern und laden

Im Menü **Datei** liegen **Projekt speichern …** und **Projekt laden …**. Die
Projektdatei enthält Bildpfad und Prüfsumme, Maßstab, Einstellungen, ROIs, Kanäle
und Statistik-Eingaben. Fehlt das Bild, sagt die App es und misst die übrigen
Daten weiter.

Für Systeme ohne Dateidialog gibt es **Projekt über Pfad …**. Dort tragen Sie den
JSON-Pfad ein und klicken **Speichern** oder **Laden**.

## 8. Dunkles Design, Hilfe und Grenzen

![Hauptfenster dunkel](img/haupt-dunkel.png)

**D** oben rechts wechselt zwischen hell und dunkel. Die Wahl bleibt gespeichert.
Das Logo bleibt in jeder Fenstergröße vollständig sichtbar.

![Hilfe](img/hilfe.png)

Die **Hilfe** ist ein eigener Tab. Das Suchfeld findet Begriffe und kurze
Erklärungen. Das vollständige Handbuch liegt als PDF neben dem Programm. **F1**
öffnet die Hilfe, **Esc** bricht ein Werkzeug ab.

Bei **900 × 600** bleibt die App bedienbar: Das linke Panel und das Bild bleiben,
die rechte Ergebnisleiste klappt weg. Ziehen Sie das Fenster größer, erscheint sie
wieder. Alle Dialoge haben dieselbe Titelleiste mit Schließen-Knopf.

### Was die App nicht tut

- Sie stellt keine Diagnose.
- Sie erfindet keine Werte und keine µm-Angaben.
- Sie löscht keine unsicheren Kandidaten; sie zeigt sie.
- Sie ersetzt keine biologische Kontrolle und keine Statistik-Beratung.

**Kontrolle bleibt Pflicht.** Bei Unsicherheit Bildname, Screenshot und Schritte
notieren und an Meralchen schicken.
