# analizez – Handbuch für die Auswertung (Alpha v0.l)

Die fertige PDF liegt unter [`analizez-handbuch.pdf`](analizez-handbuch.pdf).
Sie hat neun Seiten und wird mit `build_handbuch.py` erzeugt.

## Inhalt

1. Schnellstart und der Weg durch das Programm
2. Der erste Start: vier überspringbare Schritte bis zum Ergebnis
3. Bild laden, Maßstab setzen und die wichtigsten Fehlermeldungen
4. Objekttabelle: sortieren, filtern, zum Objekt springen, Summen
5. Kanäle: LUT, eigener Kontrast, A−B und A÷B als Vorschau
6. Statistik in einfachen Worten: Kruskal-Wallis, Dunn, Holm, gepaarte Tests
7. Protokolle: Version, Prüfsumme, Warnungen, Vorschau, Vorlagen, Blindmodus
8. Stapel über Ordner: Unterordner als Gruppen, drei CSVs, gemischte Maßstäbe,
   Kommandozeile
9. Fehlermeldungen mit Rat und Glossar

## Grundsätze

- Zuerst den Maßstab prüfen, dann messen. Ohne Maßstab sind alle Werte in Pixel.
- Kanäle und Kanalrechnung sind Vorschauen. Gemessen wird mit dem Originalbild.
- Die Statistik beschreibt die Stichprobe. Sie ersetzt keine biologische Prüfung.
- Das Programm stellt keine Diagnose. Die gelben Ringe immer am Bild kontrollieren.
