# Ursprüngliche Fiji-Erweiterung

Diese Datei ist die erste Arbeit am Projekt:

`CLSM_MorphoKandidaten_v02c_Radialkontrast.ijm`

Sie ist ein Makro für Fiji/ImageJ. Es liest konfokale Mikroskopbilder (CLSM),
segmentiert sie mit MorphoLibJ und prüft runde Kandidaten mit lokalen
Kantenschwellen und einem radialen Helligkeitsabfall.

Wichtig: Das Makro ist eine **Diagnose**. Es zählt keine Fettkugeln und es
trifft keine endgültige Entscheidung. Es erzeugt Tabellen und Kontrollbilder für
die visuelle Prüfung.

Die Datei bleibt als Referenz erhalten. Die neue App `analizez` baut auf dieser
Idee auf und macht daraus eine messbare Auswertung für Windows und den Browser.

## Start in Fiji

1. Fiji öffnen.
2. `Plugins > Macros > Run…` wählen.
3. Diese `.ijm`-Datei auswählen.
4. Bild und Einstellungen im Dialog wählen.

Die Ergebnisse landen in einem neuen Ordner neben dem Bild.
