# analizez – Handbuch für die Auswertung (Alpha v0.r)

Die fertige PDF liegt unter [`analizez-handbuch.pdf`](analizez-handbuch.pdf).
Sie wird mit `build_handbuch.py` erzeugt.
Die Screenshots zeigen die Oberfläche von Alpha v0.r. Kein Bild in diesem
Handbuch ist erfunden; fehlende Bilder werden durch Text ersetzt.

## Inhalt

1. Schnellstart und der rote Faden
2. Der erste Start, Hilfe, Tastenkürzel und die letzte Sitzung
3. Bild laden, Maßstab setzen und die wichtigsten Fehlermeldungen
4. Erkennen: Schwellenverfahren, Hintergrund und Shading
5. Objekttabelle: Größe, Form, Intensität, Nachbarschaft, Filter, Excel
   und die Prüfliste für unsichere Objekte
6. Bild verbessern, aus Entscheidungen lernen und Prüfspalten im Export
7. Kanäle, Kolokalisation, Streudiagramm und Costes-Test
8. Linienprofil, ROI-Verwaltung und Z-Stapel
9. Zeitreihen und Statistik mit Effektgröße und Konfidenzintervall
10. Protokoll, Projektdatei, Bericht, Abbildung und Fiji-Abgleich
11. Stapel, Kommandozeile und Glossar

## Grundsätze

- Zuerst den Maßstab prüfen, dann messen. Ohne Maßstab sind alle Werte in Pixel.
- Jede Zahl kommt aus dem Bild. Das Programm erfindet keine Werte.
- Kanäle und Kanalrechnung sind Vorschauen. Gemessen wird mit dem Originalbild.
- „Bild verbessern“ ist eine Vorschau. Messung und Export nutzen immer das
  Originalbild.
- Die Statistik beschreibt die Stichprobe. Sie ersetzt keine biologische Prüfung.
- Das Programm stellt keine Diagnose. Die gelben Ringe immer am Bild kontrollieren.
- Wenn eine Berechnung unsicher ist, steht das in der Oberfläche. Nicht jede
  Zahl ist für eine Publikation geeignet.

## 1. Schnellstart

1. **Bild laden.** Eigenes Bild wählen, ins Fenster ziehen oder „Beispiel laden“.
2. **Maßstab setzen.** Wert aus der Datei prüfen oder µm pro Pixel eintragen.
   Fehlt er, „Maßstab zeichnen“ verwenden.
3. **Erkennen prüfen.** Polarität, Schwellenverfahren und Mindestgröße passen.
   Die gelben Ringe am Bild kontrollieren.
4. **Tabelle prüfen.** Sortieren, filtern, Zeile anklicken. Bei „≈“ ist ein
   Objekt geschätzt.
5. **Auswerten.** Kolokalisation, Linienprofil oder Statistik nur dann einschalten,
   wenn die Frage es braucht.
6. **Speichern.** Projektdatei für später, CSV oder Excel für die Tabelle,
   PDF-Bericht für die Dokumentation, SVG oder PDF für die Abbildung.

Der rote Faden: **Bild → Maßstab → Erkennen → Tabelle → Auswertung → Bericht.**

## 2. Der erste Start, Hilfe und Kürzel

Beim ersten Öffnen erscheint der Assistent. Er stellt vier kurze Fragen: Bild
laden, Maßstab setzen, passendes Protokoll vorschlagen, auswerten. Jeder Schritt
lässt sich überspringen. Der Zustand bleibt gespeichert. Wer den Assistenten
beendet hat, sieht ihn beim nächsten Start nicht wieder. Über „Erste Schritte“
links im Bildbereich öffnet man ihn erneut.

Der Vorschlag richtet sich nach dem Dateinamen: „protein“ schlägt Protein vor,
„coloc“ oder „colok“ schlägt Kolokalisation vor, sonst Tröpfchen. Die Vorlage ist
ein Startpunkt; jede Einstellung lässt sich später ändern.

### Hilfe mit Suche

Der Knopf „Hilfe“ oben rechts oder die Taste **F1** öffnet die Hilfe. Das Suchfeld
durchsucht die Themen und die Kürzel. Ein Treffer öffnet den passenden Abschnitt.
Die Hilfe erklärt auch die Begriffe, die in der Oberfläche klein erscheinen.

### Tastenkürzel

| Kürzel | Wirkung |
|---|---|
| Strg+O | Bild öffnen |
| Strg+S | Projekt speichern |
| Strg+Umschalt+S | Projekt speichern unter |
| F1 | Hilfe öffnen oder schließen |
| Esc | Werkzeug abbrechen, Fenster schließen |
| Entf | ausgewählte Region löschen |
| + / − | Zoom vergrößern oder verkleinern |
| Strg+F | Suche in der Objekttabelle |

### Letzte Sitzung

Beim Beenden merkt sich das Programm Bild, Maßstab, Erkennung, ROIs, Kanäle,
offene Auswertung und die Ansicht. Beim nächsten Start werden sie
wiederhergestellt. Fehlt die Bilddatei, sagt die Meldung das. Die letzte Sitzung
ist kein Ersatz für eine Projektdatei: Wer eine Auswertung weitergeben will,
speichert ein Projekt.

## 3. Bild und Maßstab

„Bild wählen …“ öffnet den Dateidialog. Man kann die Datei auch ins Fenster
ziehen. PNG, JPEG, TIFF und WebP werden gelesen. Bei einem Z-Stapel oder mehreren
Kanälen wählt man links die Ebene. Mehrere Dateien auf einmal werden als
Zeitreihe angeboten; ein Ordner wird als Stapel angeboten.

Steht ein µm/px-Wert in den Bilddetails, prüft man ihn und klickt „Übernehmen“.
Sonst trägt man den Wert von Hand ein oder zeichnet eine bekannte Strecke:
„Maßstab zeichnen“, zwei Punkte setzen, Länge in µm eintragen, „Setzen“.

Bringt eine Datei keinen Maßstab mit, öffnet sich nach dem Laden das Fenster
**„Maßstab fehlt“**. Es verlangt eine Eingabe oder die bewusste Wahl „Ohne
Maßstab in Pixeln rechnen“. Diese Wahl steht danach in der Statuszeile, als
Einheit px in den Exporten und als Warnung im Bericht. Das Programm rechnet
nicht still mit einem erfundenen µm-Wert.

**Fehlermeldungen mit Rat**

| Meldung | Was zu tun ist |
|---|---|
| Kein Maßstab gesetzt | µm pro Pixel eintragen oder Maßstab zeichnen. Sonst sind alle Werte in Pixel. |
| Bild lässt sich nicht lesen | Format prüfen (PNG, JPEG, TIFF, WebP) und Datei erneut öffnen. |
| Zu wenige Objekte | Helligkeit, Mindestgröße und Ausschnitt prüfen, dann erneut messen. |
| Protokoll passt nicht zum Bild | Maßstab und Kanal prüfen, passendes Protokoll laden. |
| Verschiedene Maßstäbe im Ordner | Gruppen getrennt auswerten oder einen gemeinsamen Maßstab setzen. |

## 4. Erkennen: Schwelle und Hintergrund

Die Erkennung trennt Objekte vom Hintergrund. Sie ist der empfindlichste Schritt.
Ein falscher Hintergrund verschiebt jede Zahl danach.

### Schwellenverfahren

| Verfahren | Gut für | Vorsicht |
|---|---|---|
| Otsu | zwei klare Bereiche, gleichmäßiger Hintergrund | bei kleinen Objektanteilen unsicher |
| Triangle | dunkle Objekte auf hellem Grund, schmale Verteilung | wenig robust bei starkem Rauschen |
| Yen | Bilder mit sehr hellem Hintergrund | kann zu streng sein |
| Li | schwache Objekte, ungleichmäßige Helligkeit | langsam auf großen Bildern |
| Huang | weiche Übergänge | wenige Objekte können verschwinden |

„Schwellen vergleichen“ zeigt für alle fünf Verfahren: Schwelle, Objektzahl,
Fläche und die Übereinstimmung der Masken (IoU und Dice). Kein Verfahren ist
automatisch richtig. Die Vergleichstabelle hilft, den Einfluss zu sehen. Die
gewählte Methode steht im Protokoll und im Bericht.

### Ungleichmäßiger Hintergrund

Das Programm teilt das Bild in Kacheln und berechnet die Schwelle je Kachel.
Streuen die Kacheln stark, erscheint die Warnung „Hintergrund ungleichmäßig“.
Dann zuerst das Flat-Field einschalten oder den Ausschnitt ändern. Die Schwelle
lässt sich zusätzlich mit dem Regler verschieben; das ist eine bewusste
Entscheidung und wird im Bericht dokumentiert.

### Flat-Field und Shading

„Hintergrund beleuchten (Flat-Field)“ schätzt eine glatte Helligkeitsfläche und
teilt jedes Pixel durch sie. Die Vorschau zeigt vorher/nachher. Das Verfahren ist
eine Näherung, kein kalibrierter Referenzabgleich. Für eine Publikation mit
strenger Photometrie ein Referenzbild und ein Dark-Frame aufnehmen und den
Vorgang im Methodentext nennen. Das Flat-Field ändert die Anzeige und die
Messung; die Vorschau ist kein neues Bild auf der Festplatte.

## 5. Objekttabelle

Unter dem Bild steht die Tabelle aller Objekte. Jede Zeile ist ein Kandidat.
Die Spalten lassen sich sortieren: auf den Spaltenkopf klicken, ein zweiter
Klick dreht die Reihenfolge.

Die Tabelle zeigt Größe und Form: Nr., Ø, Feret min–max, Umfang, Fläche,
Rundheit, Solidität und Aspekt. Dazu kommen Intensität (Mittel, Minimum, Maximum,
Median, SD, integriert) und Nachbarschaft (Abstand zum nächsten Objekt, Zahl der
Nachbarn im eingestellten Radius, lokale Dichte). Alle Längen tragen die Einheit
µm oder px; Flächen tragen µm² oder px².

Filter: Nummer oder Text suchen, Durchmesser von/bis, Rundheit, mittlere
Intensität und Gruppe. „Alle sichtbaren auswählen“ markiert die gefilterten
Zeilen. Unten steht die Summe: Anzahl, Fläche und mittlerer Durchmesser. Ein Klick
auf eine Zeile springt zum Objekt im Bild. Die Ansicht zeigt höchstens 2000
Zeilen; bei sehr vielen Objekten grenzt man mit dem Filter ein. Der Export ist
immer vollständig.

### Prüfliste für unsichere Objekte

Nicht jedes erkannte Objekt ist sicher. Geteilte Objekte, Objekte am Bildrand,
Kandidaten nahe einer Größen- oder Formgrenze und schwache Kontraste kommen in
die Prüfliste. „Überprüfen“ zeigt einen vergrößerten Ausschnitt mit gelbem Ring
und dem Grund. „Objekt“ bestätigt den Fund, „Kein Objekt“ sortiert ihn aus,
„Später“ lässt ihn offen.

Offene Kandidaten zählen nicht. Die endgültige Zahl ist **sicher plus
bestätigt**. Der PDF-Bericht nennt sicher, bestätigt, aussortiert und offen
getrennt. Die Prüfung ändert keine Messwerte; sie entscheidet nur, welche
Kandidaten in die endgültige Zahl eingehen. Die Entscheidungen können außerdem
die Reihenfolge der nächsten Prüfliste vorsortieren (Abschnitt 6).

**Export:** „Messwerte als CSV“ für Excel mit Semikolon, „Messwerte als Excel“
für eine echte .xlsx-Datei mit Zahlen, Einheiten und Spaltenbreiten. Beide
Exporte enthalten dieselben Zeilen und die Spalten **Prüfung** und **Prüfzeit**.
In der Excel-Datei steht die Objekttabelle auf dem Blatt „Objekte“; die
Kennzahlen stehen im PDF-Bericht.

## 6. Bild verbessern, Lernen und Export

### Bild verbessern (nur Vorschau)

Die Bilder sind oft weich oder verrauscht. Links unter „Bild verbessern“ gibt es:

- **Schärfen** mit einem Regler von 0 bis 100 %.
- **Entrauschen** in den Stufen Leicht und Mittel. Entrauschen läuft vor dem
  Schärfen.
- **Vorschau** an oder aus.
- **Differenzbild**: zeigt hell, was die Verbesserung am Bild ändert.

Das Originalbild bleibt unverändert. Messung, Tabelle, Export und Bericht nutzen
immer das Original. Die Verbesserung hilft beim Beurteilen der gelben Ringe; sie
erzeugt keine anderen Messwerte. Das Differenzbild ohne Schärfen und ohne
Entrauschen ist schwarz.

### Aus Entscheidungen lernen

Jede Entscheidung in der Prüfliste wird lokal gespeichert. Ab vier bestätigten
und vier aussortierten Objekten baut das Programm ein einfaches Modell aus
Durchmesser, Rundheit, Solidität und Helligkeit. Der Schalter „Aus meinen
Entscheidungen vorsortieren“ stellt wahrscheinliche Objekte nach oben. Die
Anzeige nennt die Zahl der gelernten Entscheidungen. „Lernen zurücksetzen“ löscht
sie. Die Vorsortierung ändert nur die Reihenfolge: kein Objekt wird gelöscht, und
offene Kandidaten bleiben in der Prüfliste. Die Zählung ändert sich nicht.

Die Datei `review-learning.json` liegt im lokalen Datenordner von analizez. Sie
wird nicht hochgeladen. Ändert man eine Entscheidung, ersetzt die neue Angabe
die alte.

### Prüfspalten in CSV und Excel

Beide Objektexporte haben die Spalten **Prüfung** und **Prüfzeit**:

| Wert | Bedeutung |
|---|---|
| sicher | Das Objekt war nie fraglich und zählt. |
| bestätigt | Sie haben „Objekt“ gesagt; es zählt. |
| aussortiert | Sie haben „Kein Objekt“ gesagt; es zählt nicht. |
| offen | Noch nicht entschieden; es zählt nicht. |

Die Prüfzeit ist der Zeitpunkt der Entscheidung in UTC. Ohne Entscheidung bleibt
das Feld leer. In Excel lässt sich nach „Prüfung“ filtern und die Prüfzeit
sortieren.

## 7. Kanäle und Kolokalisation

Die Kanalansicht ist eine Vorschau. Gemessen wird weiter mit dem Originalbild.
Man wählt Original, LUT (alle Kanäle), Rot, Grün, Blau, Grau oder A−B/A÷B. LUT
und Kontrast ändern nur die Anzeige.

### Kolokalisation richtig lesen

A und B sind zwei Kanäle. Die Schwellen lassen sich von Hand setzen oder
automatisch nach Costes bestimmen. Die automatische Suche senkt beide Schwellen,
bis der Pearson-Wert oberhalb der Schwellen nicht mehr positiv ist. Das ist die
klassische Costes-Idee; sie ist eine Heuristik, keine Wahrheit.

Das Programm zeigt:

- **Pearson** über alle Pixel und **Pearson oberhalb der Schwellen**.
- **Manders M1 und M2**: Anteil von A, der in B liegt, und umgekehrt.
- **Manders-Overlap**: immer zwischen 0 und 1.
- **Costes-Randomisierung**: Kanal B wird in Blöcken verschoben, der Pearson neu
  berechnet. Aus vielen Wiederholungen entsteht der p-Wert. Seed und Zahl der
  Wiederholungen stehen im Ergebnis.
- **Streudiagramm** A gegen B mit senkrechten und waagerechten Schwellenlinien.
- **2D-Histogramm**: wie häufig Paare in einem Helligkeitsbereich vorkommen.
- **Pearson pro Objekt**: für jedes Objekt auf seiner Maske, mit Pixelzahl. Bei
  weniger als 30 Pixeln ist der Wert unsicher und wird markiert.

Der globale Pearson enthält Hintergrund und Beleuchtung. Für eine Aussage über
Tröpfchen die Schwellen oder die Objektwerte verwenden. Ein kleiner p-Wert sagt:
Die beobachtete Ähnlichkeit ist mit zufälliger Anordnung selten. Er sagt nicht,
dass die Färbungen biologisch kolokalisieren. Negative Kontrolle und visuelle
Prüfung bleiben nötig.

## 8. Linienprofil, ROI und Z-Stapel

### Linienprofil

„Linienprofil“ einschalten, zwei Punkte im Bild setzen. Das Profil läuft entlang
der Linie. Die Distanz steht in µm, die Werte sind die Rohwerte des gewählten
Kanals. Eine einstellbare Breite mittelt senkrecht zur Linie; die Breite steht im
Ergebnis. Sättigung wird markiert. Das Profil lässt sich als CSV speichern.
Ohne Maßstab steht die Distanz in Pixel. Das Profil ist eine Stichprobe entlang
einer Linie, keine Flächenmessung.

### ROI-Verwaltung

ROIs sind Ausschnitte oder Ausschlussflächen. Jede Region bekommt einen Namen.
„ROI-Satz speichern“ legt alle Regionen als JSON ab, „ROI-Satz laden“ holt sie
zurück. „Auf nächstes Bild übertragen“ setzt denselben Satz auf ein anderes Bild.
Passt die Bildgröße nicht, fragt das Programm und skaliert nur nach Bestätigung.
Ausschlussflächen gewinnen immer. Die ROI-Fläche wird bei Dichte und Bedeckung
berücksichtigt.

### Z-Stapel

Bei einem Stapel wählt man die Ebene mit dem Regler. Max-, Summen- und
Mittelwert-Projektion fassen alle Ebenen zusammen. Die Orthogonalansicht zeigt
XZ und YZ am Cursor; so sieht man, ob ein Objekt wirklich rund ist oder nur in
der Projektion. Die Volumenschätzung aus projizierter Fläche × Schichtdicke ist
eine Schätzung, kein Voxelvolumen. Das steht im Bericht.

## 9. Zeitreihen und Statistik

### Zeitreihen

Eine Zeitreihe ist ein Ordner mit Frames oder eine Datei mit mehreren
Zeitpunkten. Das Programm misst jeden Frame mit denselben Einstellungen und
verfolgt die Objekte über die Frames. Der maximale Versatz und das
Frame-Intervall werden eingestellt. Die Tabelle zeigt pro Track: Start, Länge,
zurückgelegte Strecke, Geschwindigkeit und Änderung der Fläche. Lücken und
Teilungen werden markiert. Bei dichten Objekten oder großem Versatz ist die
Zuordnung unsicher; dann den maximalen Versatz kleiner setzen. Tracking ist eine
Zuordnung, keine biologische Identität.

### Statistik

Der Gruppenvergleich beantwortet zwei Fragen: Unterscheiden sich Gruppen? Und
unterscheiden sich zwei Messungen am selben Objekt?

- **Drei oder mehr unabhängige Gruppen:** Kruskal-Wallis, danach paarweise Dunn
  mit Holm-Korrektur. Nur korrigierte p-Werte zählen.
- **Zwei Messreihen am selben Objekt:** gepaarter t-Test und Wilcoxon. Beide
  brauchen vollständige Paare.
- **Effektgröße:** Cohen d und Hedges g für zwei Gruppen, Epsilon² für
  Kruskal-Wallis. Die Effektgröße sagt, wie groß der Unterschied ist, nicht nur
  ob er statistisch auffällt.
- **95-%-Konfidenzintervall** für den Mittelwert. Bei kleinen Gruppen ist es
  breit; das ist ehrlich.
- **Boxplot und Violin** zeigen Verteilung, Median, Quartile und Ausreißer.
- **Warnung bei zu kleinen Gruppen:** unter fünf Werten pro Gruppe erscheint ein
  Hinweis. Unter zwei Werten wird nicht gerechnet.

Werte kann man von Hand eintragen oder mit „Aus aktueller Messung übernehmen“ aus
der Objekttabelle holen. Die Herkunft steht daneben. Alte Statistikwerte werden
bei einem Bildwechsel geleert. Für eine Publikation die Testwahl mit einer
Statistikerin prüfen.

## 10. Protokoll, Projekt, Bericht und Abbildung

### Protokoll

Ein Protokoll speichert Einstellungen als JSON: Kanal, Schwelle, Größe, Protein,
Kolokalisation, Gruppe und Blindmodus. Jedes Protokoll trägt eine Version und eine
Prüfsumme. Beim Laden erscheint eine Vorschau mit Warnungen. Erst „Übernehmen“
ändert die Messung. Vorlagen: Tröpfchen, Protein, Kolokalisation. Blindmodus:
Dateinamen werden zu „Bild 01“, „Bild 02“.

### Projektdatei

Die Projektdatei ist die vollständige Sitzung: Bildpfade mit Prüfsumme,
Einstellungen, Maßstab, ROIs mit Namen, Kanäle, Schwellen, Statistik-Eingaben,
Zeitreihe und Datum. „Projekt speichern“ und „Projekt laden“ stehen oben. Fehlt
ein Bild, sagt das Programm es und misst die übrigen Bilder weiter. Die
Projektdatei ist die richtige Datei zum Weitergeben; das Protokoll ist die
schmale Variante für den Stapel.

### Bericht

Der PDF-Bericht enthält Datum, Version, Bilddateien mit Prüfsumme, alle
Einstellungen, QC, Tabelle der Kennzahlen, Statistik und den Boxplot. Das Bild
trägt einen Maßstabsbalken. Fehlt der Maßstab, steht eine Warnung im Bericht:
Alle Längen sind Pixel, Dichte und Volumen sind nicht berechenbar. Der Bericht ist für die Dokumentation gedacht, nicht
als Publikationsabbildung.

### Abbildung als PDF oder SVG

„Abbildung als SVG“ und „Abbildung als PDF“ erzeugen eine Abbildung mit Titel,
Maßstabsbalken, Objektumrissen und optionalen Nummern. Der Maßstabsbalken wählt
eine runde Länge (1, 2, 5 × 10ⁿ µm), die ins Bild passt. Die Beschriftung nennt
die Länge. Das Bild selbst bleibt ein Rasterbild; Rahmen, Balken und Text sind
vektoriell. Für eine Zeitschrift die Auflösung und Schriftgröße prüfen.

### Fiji-Abgleich

„Fiji-CSV laden“ liest eine Tabelle aus Fiji. Man ordnet die Spalten für Fläche,
D_eq und Gruppe zu. Der Abgleich zeigt Median, Differenz und Prozent für beide
Seiten. Einheiten müssen zusammenpassen: Fiji liefert oft Pixel, analizez µm.
Das Programm rechnet nicht stillschweigend um; es zeigt die Einheit und warnt.
Die Segmentierung folgt nicht dem MorphoLibJ-Watershed des Makros. Gleiche Zahlen
sind deshalb nicht garantiert. Der Abgleich ist ein ehrlicher Differenzbericht,
keine Übereinstimmungsbescheinigung.

## 11. Stapel, Kommandozeile und Glossar

„Ganzen Ordner auswerten …“ misst alle Bilder im Ordner und in den Unterordnern.
Jeder Unterordner wird eine Gruppe. Dateien direkt im Hauptordner bekommen die
Gruppe aus dem Protokoll. Vor dem Start prüft das Programm die Maßstäbe. Bei
verschiedenen Maßstäben startet es nicht und sagt, was zu tun ist.

| Datei | Inhalt |
|---|---|
| analizez_objekte.csv | eine Zeile pro Objekt, mit Gruppe und Einheit |
| analizez_bilder.csv | eine Zeile pro Bild, mit Gruppe und QC |
| analizez_gruppen.csv | eine Zeile pro Gruppe: Bilder, Objekte, Mittelwerte, SD, Bedeckung |

Kommandozeile: `analizez --batch <ordner> --protocol <json> --out <csv>`.
Der Befehl wertet rekursiv aus und schreibt eine CSV. Die Gruppe kommt aus dem
Unterordner.

### Kurzes Glossar

| Begriff | Bedeutung |
|---|---|
| ROI | Ausschnitt oder Ausschlussfläche. Ohne ROI wird das ganze Bild gemessen. |
| D_eq | Durchmesser eines Kreises mit derselben Fläche. |
| Feret | größter und kleinster Abstand zweier paralleler Tangenten. |
| Rundheit | 1 ist ein Kreis; kleinere Werte sind unregelmäßig. |
| Solidität | 1 ist kompakt; kleinere Werte haben Einbuchtungen. |
| LUT | Farbtabelle für die Anzeige. Ändert nicht die Messung. |
| Manders M1/M2 | Anteil von A in B und umgekehrt, oberhalb der Schwellen. |
| Costes-p | Zufallstest für die Ähnlichkeit zweier Kanäle. Klein heißt selten zufällig. |
| IoU / Dice | Übereinstimmung zweier Masken. 1 ist gleich, 0 ist verschieden. |
| Effektgröße | Größe eines Unterschieds in Einheiten der Streuung. |
| Konfidenzintervall | Bereich, in dem der wahre Mittelwert wahrscheinlich liegt. |
| Projektdatei | JSON mit allen Einstellungen, ROIs und Bildpfaden. |
| QC | technische Qualitätskontrolle mit der Ampel. |

**Kontrolle bleibt Pflicht.** Gelbe Ringe sind Kandidaten, keine Diagnose. Bei
Unsicherheit Bildname, Screenshot und Schritte notieren und an Meralchen schicken.
