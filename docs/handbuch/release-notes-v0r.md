## analizez Alpha v0.r

Fettkugeln und Partikel in Mikroskopbildern messen.

### Neu in dieser Alpha

- **Bild verbessern:** Schärfen mit Regler, Entrauschen in zwei Stufen und ein Differenzbild als reine Vorschau. Messung und Export nutzen immer das Originalbild.
- **Lernen aus der Prüfliste:** Entscheidungen bauen ein einfaches Modell aus Durchmesser, Rundheit, Solidität und Helligkeit. Es sortiert neue Kandidaten vor und löscht nichts. Schalter, Anzahl und Zurücksetzen stehen links.
- **Prüfung im Export:** CSV und Excel tragen die Spalten Prüfung (sicher, bestätigt, aussortiert, offen) und Prüfzeit.
- **Maßstab geprüft:** Fehlt der Maßstab, fragt die App nach dem Laden ausdrücklich nach und warnt im Bericht. Ohne Maßstab stehen alle Werte in Pixeln.
- **Neue Oberfläche:** dichte Arbeitsfläche mit Menüleiste, linken Panels, Bildfläche, Messpanel, Histogramm und Statuszeile. Helles und dunkles Design.
- **Neues Zeichen:** Logo in Fenster, Startassistent, Handbuch, Webseite und als Windows-Symbol in acht Größen.
- **Prüfliste:** unsichere Kandidaten werden markiert, nicht gelöscht. „Objekt“ bestätigt, „Kein Objekt“ sortiert aus. Nur sichere und bestätigte Objekte zählen.
- **Bericht:** PDF nennt sicher, bestätigt, aussortiert, offen und endgültig getrennt.
- **Sicherheit:** offene Kandidaten zählen nicht. Geteilte, randnahe, grenzwertige und kontrastschwache Objekte landen in der Prüfliste.
- Dazu die bewährten Werkzeuge: Kolokalisation, Schwellenvergleich, Linienprofil, Zeitreihe, Z-Stapel, Statistik, Projektdatei, Excel, Abbildung und Hilfe in Deutsch und Englisch.

### Windows

- `analizez-windows-x86_64.exe` – portable App ohne Konsolenfenster.
- `analizez-windows-x86_64-console.exe` – gleiche App mit Konsole.
- `analizez-handbuch.pdf` – Handbuch für die Auswertung, elf Seiten.
- Kein Installer. SmartScreen kann beim ersten Start warnen.

### Bilder

![Fenster hell](https://github.com/Meralchen/analizez/releases/download/v0.r/fenster-hell.png)

![Fenster dunkel](https://github.com/Meralchen/analizez/releases/download/v0.r/fenster-dunkel.png)

![Startassistent Schritt 1](https://github.com/Meralchen/analizez/releases/download/v0.r/assistent-1.png)

![Startassistent Schritt 4](https://github.com/Meralchen/analizez/releases/download/v0.r/assistent-2.png)

![Prüfliste](https://github.com/Meralchen/analizez/releases/download/v0.r/pruefliste.png)

### Web-App

https://meralchen.github.io/analizez/

### Noch offen

- Die Windows-Dateien sind nicht signiert. SmartScreen bleibt ein Hinweis.
- Die Beispielbilder prüfen die Rechnung, nicht die Biologie.
- Der Fiji-Abgleich zeigt die Abweichung. Er behauptet keine identische Segmentierung.
