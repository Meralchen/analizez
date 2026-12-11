## analizez Alpha v0.r2

Fettkugeln und Partikel in Mikroskopbildern messen. Ruhiger, klarer und mit
Belegen für die Auswertung.

### Neu seit v0.r

- **Aufgeräumte Oberfläche:** Menü, linkes Arbeitspanel, Bild, Ergebnisleiste und
  Statuszeile. Helles und dunkles Design. Das Logo bleibt in jeder Fenstergröße
  vollständig sichtbar.
- **900 × 600 geprüft:** Die Mindestgröße ist bedienbar. Die Ergebnisleiste klappt
  dort weg; Bild und Arbeitsschritte bleiben sichtbar.
- **Onboarding und Hilfe:** vier kurze Schritte beim ersten Start, eigener
  Hilfe-Tab mit Suche und Glossar. Über „Erste Schritte wiederholen“ jederzeit
  erneut aufrufbar.
- **Einfach-Modus:** Arbeit/Mehr und „Alle Parameter“ räumen die linke Leiste auf.
  Die vier Auswertungswerkzeuge bleiben sichtbar.
- **Auswertung mit vier Karten:**
  - Methoden-Absatz für die Publikation, Deutsch oder Englisch, kopieren oder als
    Datei speichern.
  - Reproduzierbarkeit mit Bildprüfsumme und Ergebnis-Fingerabdruck. Die Vorschau
    sagt, ob ein geladenes Protokoll noch zum Lauf passt.
  - Verteilung mit Kontrolle: Kontroll-CSV laden und beide Verteilungen
    vergleichen.
  - Fiji-Vergleich: CSV laden, Spalten zuordnen, Anzahl, Median, Differenz und
    Bins je Seite sehen.
- **Erkennung:** Schwellenvergleich, Trennschärfe für die Wasserscheide und eine
  Warnung bei ungleichmäßigem Hintergrund.
- **Prüfliste:** Filter nach Grund, klare Zählung von sicher, bestätigt,
  aussortiert und offen. Nur sichere und bestätigte Objekte zählen.
- **Export:** Messwerte als CSV, echte Excel-Datei und PDF-Bericht. Optional über
  einen Export-Pfad, wenn kein Dateidialog verfügbar ist. Projekt speichern und
  laden geht ebenfalls über das Menü oder einen Pfad.
- **Handbuch:** neu geschrieben, kurze Sprache, neue Bilder aus einem Lauf, PDF
  neben dem Programm.

### Windows

- `analizez-windows-x86_64.exe` – portable App ohne Konsolenfenster.
- `analizez-windows-x86_64-console.exe` – gleiche App mit Konsole.
- `analizez-handbuch.pdf` – Handbuch für die Auswertung.
- Kein Installer. SmartScreen kann beim ersten Start warnen.

### Bilder

![Hauptfenster hell](https://github.com/Meralchen/analizez/releases/download/v0.r2/haupt-hell.png)

![Hauptfenster dunkel](https://github.com/Meralchen/analizez/releases/download/v0.r2/haupt-dunkel.png)

![Onboarding](https://github.com/Meralchen/analizez/releases/download/v0.r2/onboarding.png)

![Auswertung mit vier Karten](https://github.com/Meralchen/analizez/releases/download/v0.r2/auswertung.png)

![Prüfliste](https://github.com/Meralchen/analizez/releases/download/v0.r2/pruefliste.png)

### Web-App

https://meralchen.github.io/analizez/

### Noch offen

- Die Windows-Dateien sind nicht signiert. SmartScreen bleibt ein Hinweis.
- Die Beispielbilder prüfen die Rechnung, nicht die Biologie.
- Der Fiji-Abgleich zeigt die Abweichung. Er behauptet keine identische
  Segmentierung.
- Unter Xvfb ohne Desktop-Portal öffnen die Dateidialoge nicht. Dafür sind die
  Pfadfelder da; auf einem normalen Desktop bleiben die Dialoge der Standard.
