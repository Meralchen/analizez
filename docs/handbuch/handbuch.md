# analizez – Handbuch für die Auswertung

**Von der Mikroskopaufnahme bis zur Zahl**

analizez misst Fetttröpfchen und Partikel in Mikroskopbildern. Das Programm schlägt Kandidaten vor. Sie prüfen das Ergebnis am Bild. Die Werte sind Messungen, keine Diagnose. Die Oberfläche spricht Deutsch oder Englisch; oben rechts umschalten. Deutsch ist voreingestellt.

## Schnellstart

1. **Bild laden:** „Bild wählen …“ anklicken oder die Datei ins Fenster ziehen. Zum Üben „Beispiel laden“ anklicken; die App prüft die bekannte Zahl.
2. **Maßstab setzen:** µm pro Pixel eintragen und „Übernehmen“ anklicken. Wenn der Maßstab fehlt: „Maßstab zeichnen“ und eine bekannte Strecke im Bild markieren.
3. **Ausschnitt wählen (optional):** Rechteck, Ellipse oder Freihand zeichnen. Mit „Ausschlussfläche“ entsteht ein Loch in der Messfläche.
4. **Einstellungen prüfen:** Für den ersten Lauf „Standard“ verwenden.
5. **Ergebnis kontrollieren:** Gelbe Ringe und die gelbe Fläche am Bild prüfen.
6. **Z-Stapel:** Schichtdicke eintragen. Das Volumen erscheint unter den Messwerten.
7. **Stapel:** Ordner auswerten und im Reiter „Stapel-QC“ die Ampel prüfen.
8. **Export:** CSV, GraphPad/Prism, PNG oder PDF-Bericht speichern.

**Wichtig:** Zuerst den Maßstab setzen, dann messen. Ohne Maßstab sind alle Werte in Pixel.

**Der Weg durch das Programm:** Bild laden → Maßstab setzen → ROI wählen → Messung starten → QC prüfen → Export speichern.

Alle Bilder und Messwerte bleiben auf diesem Rechner. Es gibt keine Cloud und keine Anmeldung. Das Programm stellt keine Diagnose.

---

## 1. Bild laden und Maßstab setzen

### Bild laden

- „Bild wählen …“ öffnet den Dateidialog.
- Sie können ein Bild auch mit der Maus ins leere Fenster ziehen.
- Unterstützt werden PNG, JPEG, TIFF und WebP.
- Bei einem Z-Stapel oder mehreren Kanälen erscheint links eine Ebenen-Auswahl. Wählen Sie die Ebene, die gemessen werden soll.
- „Zurücksetzen“ verwirft die aktuelle Messung und die Einstellungen.

### Maßstab

Der Maßstab steht in den Bilddetails, wenn die Datei ihn enthält. Prüfen Sie den Wert. „Übernehmen“ setzt ihn für die Messung.

Wenn kein Maßstab in der Datei steht:

1. „Maßstab zeichnen“ anklicken.
2. Zwei Punkte auf einer bekannten Strecke setzen, zum Beispiel auf dem Maßbalken.
3. Die Länge der Strecke in µm eintragen.
4. „Setzen“ anklicken.

Der Maßstab gilt für das ganze Bild. Ein falscher Maßstab macht Durchmesser, Fläche und Dichte falsch. Die Ampel zeigt „Maßstab fehlt“, wenn kein Maßstab gesetzt ist.

---

## 2. Ausschnitt (ROI) zeichnen

Die ROI bestimmt, wo gemessen wird. Ohne ROI wird das ganze Bild gemessen.

- **Rechteck:** Im Bild aufziehen.
- **Ellipse:** Im Bild aufziehen.
- **Freihand:** Punkte anklicken. Ein Doppelklick schließt die Fläche.
- **Mehrere Regionen:** Nach der ersten Region das Werkzeug erneut wählen und eine weitere Region zeichnen. Alle Regionen zusammen bilden die Messfläche.
- **Ausschlussfläche:** „Als Ausschlussfläche“ aktivieren. Die Region wird ein Loch in der Messfläche, zum Beispiel für ein Deckglas oder eine Luftblase.
- **Region löschen:** In der Liste auf „×“ klicken. „Region wiederherstellen“ holt die letzte gelöschte Region zurück.
- **Alle löschen:** Entfernt alle Regionen.
- **Verschieben und Größe ändern:** Die Region mit der Maus anklicken. An den Ecken und Kanten erscheinen Griffe. Ziehen verschiebt die Region oder ändert die Größe.
- **Rückgängig:** „Rückgängig“ oder Strg+Z nimmt die letzte ROI-Aktion zurück.

Die Liste zeigt jede Region mit Fläche in px². „Maske PNG“ und „Maske TIFF“ speichern die Messfläche als Schwarz-Weiß-Bild. „ROIs als ZIP“ speichert die Regionen im ImageJ-Format.

**Kontrolle:** Die Messung zählt nur Objekte, die vollständig in der ROI liegen. Objekte am ROI-Rand werden wie Objekte am Bildrand behandelt.

---

## 3. Messung einstellen

Die Voreinstellung „Standard“ ist für die meisten Bilder richtig. Ändern Sie nur, wenn das Ergebnis am Bild nicht passt.

| Einstellung | Bedeutung |
|---|---|
| Kontrast / Polarität | „Automatisch“ erkennt helle und dunkle Objekte. „Dunkle Kügelchen auf hell“ für dunkle Tröpfchen auf hellem Grund. „Helle Kügelchen auf dunkel“ für helle Objekte auf dunklem Grund. |
| Schwelle | Verschiebt die Trennlinie zwischen Objekt und Hintergrund. Kleine Werte ändern wenig. Erst prüfen, dann ändern. |
| Min. / Max. | Kleinste und größte erlaubte Größe. Zu kleine Splitter und zu große Artefakte ausschließen. |
| Rundheit | 1 ist ein Kreis. Kleinere Werte lassen unregelmäßige Objekte zu. |
| Solidität | Fläche geteilt durch die Fläche der konvexen Hülle. 1 ist kompakt. |
| Max. Seitenverhältnis | 0 schaltet den Filter aus. Kleine Werte fordern runde Objekte. |
| Kanal | Helligkeit, Rot, Grün oder Blau. Für Fettfärbungen oft Grün oder Helligkeit. |
| Zusammenklebende Kügelchen trennen | Trennt Klumpen mit einer Wasserscheide. Geschätzte Objekte sind mit „ca.“ markiert. |
| Unruhigen Hintergrund ausgleichen | Zieht einen ungleichmäßigen Hintergrund ab. |
| Angeschnittene Kügelchen am Rand auslassen | Objekte am Bildrand werden nicht gezählt. |

### Flat-Field

„Hintergrund beleuchten (Flat-Field)“ gleicht eine ungleichmäßige Ausleuchtung aus. „Vorschau vorher/nachher“ zeigt beide Bilder. „Übernehmen“ ändert die Messung. „Abbrechen“ lässt das Original.

---

## 4. Z-Stapel und Volumen

Bei einem Z-Stapel misst analizez die Fläche in der gewählten Ebene. Für das Volumen braucht das Programm die Schichtdicke.

- Steht die Schichtdicke in den Metadaten, erscheint sie im Feld.
- Sonst die Schichtdicke in µm eintragen.
- Die Anzeige rechnet: **Fläche × Schichtdicke × Anzahl der Schichten**.
- Das Volumen steht im PDF-Bericht.

Die Schichtdicke ist keine Objekthöhe. Das Ergebnis ist eine Schätzung aus der projizierten Fläche. Für eine echte 3D-Messung muss der ganze Stapel ausgewertet werden.

---

## 5. Ganzen Ordner auswerten

1. Links unter „Stapelverarbeitung“ „Ganzen Ordner auswerten …“ anklicken.
2. Ordner wählen. Alle Bilder darin werden mit den aktuellen Einstellungen gemessen.
3. Der Fortschritt zeigt Bild und Anzahl. „Abbrechen“ stoppt den Lauf.
4. Nach dem Lauf liegen `analizez_objekte.csv` und `analizez_bilder.csv` im Ordner.

Die Dateien enthalten Objektwerte und Bildwerte getrennt. Der Blindmodus ersetzt Dateinamen durch „Bild 01“, „Bild 02“ und so weiter.

**Vor dem Stapelstart:**

- Alle Bilder haben denselben Maßstab und dieselbe Färbung.
- Die Einstellungen sind an einem Kontrollbild geprüft.
- Der Zielordner ist bekannt. Dort entstehen die beiden CSV-Dateien.
- Der Blindmodus ist nur an, wenn die Auswertung verblindet sein soll.

### Stapel-QC

Der Reiter „Stapel-QC“ zeigt eine Ampel pro Bild.

- **Grün:** keine Warnung.
- **Gelb:** prüfen. Das Bild kann messbar sein, die Werte sind aber unsicher.
- **Rot:** nicht ohne Korrektur auswerten.

„Nur problematische Bilder“ blendet grüne Bilder aus. Ein Klick auf den Dateinamen öffnet das Bild in der Analyse.

| Ampel | Typischer Grund | Was tun |
|---|---|---|
| Rot | Maßstab fehlt | Maßstab setzen und erneut messen. |
| Rot | Bild unscharf | Fokus prüfen und neu aufnehmen. |
| Rot | Überbelichtet | Belichtung senken. |
| Rot | Unterbelichtet | Belichtung erhöhen oder Bild verwerfen. |
| Gelb | Fokus prüfen | Kontrollbild ansehen. |
| Gelb | Zu wenige Objekte | Ausschnitt, Schwelle und Färbung prüfen. |
| Gelb | Viele Objekte am Rand | Bildrand oder ROI prüfen. |
| Gelb | Maßstab unsicher | Maßstab von Hand setzen. |

Die Ampel ersetzt nicht den Blick ins Bild. Sie zeigt nur technische Probleme.

---

## 6. Ergebnisse exportieren

| Export | Inhalt | Ablage |
|---|---|---|
| Messwerte als CSV | Alle Objekte mit Größe, Form und Intensität | Dateidialog |
| Kennzahlen als CSV | Anzahl, Mittelwert, Median, SD, Perzentile, Dichte | Dateidialog |
| GraphPad/Prism CSV | Objektwerte und Bildwerte getrennt, Spalten pro Gruppe | Dateidialog |
| Bild als PNG | Bild mit Messoverlay | Dateidialog |
| PDF-Bericht | Bild, Einstellungen, Statistik, QC, Prüfsumme, Methoden | Dateidialog |
| Fiji-CSV | Tabelle mit Spaltenzuordnung und Abweichung | Dateidialog |

Der PDF-Bericht enthält eine zweite Seite mit Statistik und Boxplot, wenn ein Gruppenvergleich vorliegt. Prüfsumme und Wiederholungsabweichung stehen im Bericht. Der Methodentext kann über „Methodentext kopieren“ in ein Protokoll übernommen werden.

**Dateinamen:** Der Bericht übernimmt den Bildnamen, zum Beispiel `perilipin-a_bericht.pdf`. Prüfen Sie vor dem Speichern den Zielordner.

**Welcher Export passt?**

- **Für die weitere Statistik:** Messwerte oder Kennzahlen als CSV.
- **Für GraphPad/Prism:** GraphPad/Prism CSV. Objekt- und Bildwerte sind getrennt.
- **Für die Dokumentation:** PDF-Bericht mit Bild, QC und Methoden.
- **Für einen schnellen Blick:** Bild als PNG.

---

## 7. Beispiel laden und prüfen

„Beispiel laden“ öffnet einen kleinen Satz synthetischer Bilder. Die richtige Anzahl und die richtigen Größen sind bekannt. Nach der Messung zeigt die App einen Vergleich:

- **bestanden:** Anzahl und Größe passen zur bekannten Wahrheit.
- **nicht bestanden:** Das Programm rechnet auf diesem Rechner anders als erwartet.

Wenn die Prüfung nicht besteht:

1. Prüfen Sie, ob ein Maßstab gesetzt ist.
2. Klicken Sie auf „Standard“, damit keine alten Einstellungen gelten.
3. Sehen Sie sich das Kontrollbild an.
4. Prüfen Sie, ob die ROI das ganze Bild abdeckt.
5. Notieren Sie die angezeigte Zahl und die Abweichung. Schicken Sie einen Screenshot an Meralchen.

Der Beispielsatz ist kein biologisches Bild. Er prüft die Rechnung, nicht die Färbung.

---

## 8. Tipps und Grenzen

- **Immer am Bild kontrollieren.** Gelbe Ringe sind Kandidaten. Blaue Flächen sind Schwellenflächen. Die Wolkenkarte zeigt Cluster.
- **Keine Diagnose.** analizez beschreibt Bilddaten. Es sagt nichts über Krankheit oder Gesundheit.
- **Gleiche Einstellungen für gleiche Gruppen.** Vergleichen Sie nur Bilder mit gleichem Maßstab, gleicher Färbung und gleichen Einstellungen.
- **Randobjekte** können die Verteilung verschieben. Bei kleinen Bildern „Angeschnittene Kügelchen am Rand auslassen“ aktivieren.
- **Überbelichtete Bilder** liefern zu große Flächen. Die Ampel prüfen.
- **Klumpen** werden getrennt, aber die Trennung ist eine Schätzung. „≈“ bedeutet geschätzt.
- **Maßstab** immer in den Metadaten oder von Hand prüfen. Ein falscher Maßstab ist der häufigste Fehler.
- **Sitzung:** Bild, ROIs und Einstellungen werden gespeichert. Nach einem Absturz bietet das Programm die Wiederherstellung an.
- **Protokoll speichern:** Für eine reproduzierbare Auswertung die Einstellungen als JSON sichern.

### Wenn etwas nicht klappt

| Problem | Erste Prüfung |
|---|---|
| Keine Objekte | Schwelle, Polarität und Mindestgröße prüfen. |
| Zu viele kleine Punkte | Mindestgröße erhöhen und Rauschen prüfen. |
| Objekte fehlen | Maximale Größe, Randfilter und ROI prüfen. |
| Alle Ampeln rot | Maßstab und Belichtung prüfen. |
| Beispiel nicht bestanden | „Standard“ laden, Maßstab prüfen, Screenshot notieren. |
| PDF leer oder ohne Bild | Bild erneut laden und Bericht neu speichern. |

### Kurze Begriffe

| Begriff | Bedeutung |
|---|---|
| ROI | Ausschnitt, in dem gemessen wird. |
| D_eq | Durchmesser eines Kreises mit derselben Fläche. |
| Rundheit | 1 ist ein Kreis. Kleinere Werte sind unregelmäßig. |
| Solidität | 1 ist kompakt. Kleinere Werte haben Einbuchtungen. |
| Flat-Field | Ausgleich einer ungleichmäßigen Ausleuchtung. |
| QC | Technische Qualitätskontrolle mit der Ampel. |

**Kontakt:** Bitte Screenshot, Bildname und die Schritte notieren. So lässt sich der Fehler schneller finden.
