# Abgleich mit dem Fiji-Makro

Stand: Alpha v0.f, 9. Dezember 2026.

## Aufbau

- Fiji portabel (ca. 674 MB) mit MorphoLibJ 1.6.5 unter `/tmp/fiji/Fiji`.
- Start headless über Xvfb `:99`.
- Das unveränderte Makro `legacy/CLSM_MorphoKandidaten_v02c_Radialkontrast.ijm`
  bleibt unangetastet. Es öffnet ein `GenericDialog`; headless bricht Fiji mit
  `Cannot instantiate headless dialog except in macro mode` ab.
- Für den Abgleich lief eine Kopie mit festen Werten (`rad=2`, `tol=5`,
  4-Konnektivität, 8-Bit-Graustufen). Die Perilipin-PNGs sind RGB; Fiji rechnete
  damit nicht zuverlässig. Deshalb liefen Graustufenkopien derselben Bilder.
- Der letzte Makro-Schritt (Galerie/PDF) scheiterte an
  `Fontconfig head is null`. DieCSV-Dateien 04, 06 und 07 wurden trotzdem
  geschrieben; sie enthalten die Zahlen dieses Abgleichs.
- Skalierung: 20 µm Maßstab, 195 px (perilipin-d) bzw. 178 px (perilipin-a),
  also 0,10256 bzw. 0,11236 µm pro Pixel.

Rohdaten: `/tmp/analizez_fiji_compare/summary.md`, `macro_results.json`,
CSV-Dateien daneben.

## Zahlen

Makro: 728 bzw. 712 **Segmente**, nicht Tröpfchen. Das Makro segmentiert mit
lokalem Radialkontrast fast das ganze Bild; Hintergrund und Rand gehören dazu.

| Kennzahl | perilipin-d Makro | perilipin-d analizez | perilipin-a Makro | perilipin-a analizez |
|---|---:|---:|---:|---:|
| Objekte | 728 Segmente | 104 Tröpfchen | 712 Segmente | 95 Tröpfchen |
| Mittlere Fläche | 1079,58 px² | 120,5 px² | 1090,52 px² | 69,2 px² |
| Median-Fläche | 26,0 px² | ca. 86 px² | 21,0 px² | ca. 55 px² |
| Bedeckung | 98,12 % | 1,56 % (Objekte), 3,10 % (Maske) | 98,47 % | 0,83 % (Objekte), 2,19 % (Maske) |
| Mittlerer D_eq | 9,22 px | 11,6 px (1,19 µm) | 8,55 px | 9,0 px (1,01 µm) |
| Median D_eq | 5,75 px | 10,46 px (1,07 µm) | 5,17 px | 8,37 px (0,94 µm) |
| Mittlere Intensität | 59,38 (8 Bit) | nicht direkt vergleichbar | 86,78 (8 Bit) | nicht direkt vergleichbar |

analizez-Zusatzwerte aus demselben Lauf:

| Kennzahl | perilipin-d | perilipin-a |
|---|---:|---:|
| D10 / D50 / D90 | 0,86 / 1,07 / 1,58 µm | 0,82 / 0,94 / 1,24 µm |
| CV | 36,8 % | 29,0 % |
| Dichte | 12 342 /mm² | 9 544 /mm² |
| Getrennte Klumpen | 26 | 56 |
| Zu klein / zu groß / nicht rund / Rand | 217 / 0 / 14 / 3 | 294 / 0 / 3 / 0 |

## Zweite Auswertung ohne Filter (Fiji-nah)

Damit die Erkennung selbst verglichen wird und nicht nur die Filter, lief
analizez ein zweites Mal mit `min_d = 0`, `max_d = ∞`, `min_round = 0`,
`min_solidity = 0`, `max_aspect = 0`, `split = false` und
`exclude_border = false`. Diese Auswertung zählt also alle Segmente inklusive
Rand, ohne Größen- oder Formfilter.

| Kennzahl | perilipin-d Makro | perilipin-d Fiji-nah | perilipin-a Makro | perilipin-a Fiji-nah |
|---|---:|---:|---:|---:|
| Segmente | 728 | 287 | 712 | 283 |
| Mittlere Fläche | 1079,58 px² | 85,5 px² | 1090,52 px² | 60,7 px² |
| Bedeckung | 98,12 % | 3,06 % | 98,47 % | 2,18 % |
| Mittlerer D_eq | 9,22 px | 7,64 px | 8,55 px | 7,00 px |
| Median D_eq | 5,75 px | 6,18 px | 5,17 px | 5,75 px |

Der Median-D_eq liegt jetzt dicht beieinander (6,18 vs. 5,75 px bzw. 5,75 vs.
5,17 px). Die Zahl der Segmente und die Bedeckung bleiben aber weit entfernt:
Das Makro markiert mit lokalem Radialkontrast fast das ganze Bild als
Vordergrund (98 %), analizez mit Otsu nur die dunklen Tröpfchen (2–3 %).
Selbst ohne Filter stimmt also die Segmentierung nicht überein. Die Erkennung
findet dieselbe Größenordnung von Objekten, aber nicht dieselbe Fläche. Das ist
der ehrliche Befund; ein manuell gezählter Goldstandard fehlt weiterhin.

## Erklärung der Abweichungen

1. **Andere Grundgesamtheit.** Das Makro liefert Segmente inklusive
   Hintergrundflächen. Deshalb 98 % Bedeckung und eine mittlere Fläche über
   1000 px². analizez filtert nach Größe, Rundheit und Solidität und trennt
   Klumpen per Wasserscheide. Die 104 bzw. 95 Objekte sind Tröpfchen, keine
   Segmente.
2. **Bedeckung ist anders definiert.** analizez rechnet die Summe der
   Objektflächen durch die Bildfläche. Die zusätzlich angegebene
   Maskenbedeckung (3,10 % / 2,19 %) zeigt, wie viel die Schwelle als
   Vordergrund markiert. Auch sie bleibt weit unter den 98 % des Makros.
3. **Median-Fläche.** Beim Makro ziehen riesige Hintergrundsegmente den
   Mittelwert hoch; der Median 26 px² ist kleiner als ein echtes Tröpfchen.
   analizez mittelt nur gefilterte Objekte.
4. **Durchmesser.** Beide Programme rechnen den äquivalenten Kreisdurchmesser
   aus der Fläche. Die Größenordnung stimmt (9–12 px), die genauen Werte
   unterscheiden sich durch Segmentation und Filter.
5. **Intensität.** Das Makro liest den 8-Bit-Grauwert aus Fiji. analizez nutzt
   bei 16-Bit-TIFF die Rohwerte. Ein Zahlenvergleich ist nur bei gleicher
   Bittiefe und gleichem Kanal sinnvoll.

Kurz: Die Makro-Zahlen lassen sich nicht 1:1 als Tröpfchenzahlen lesen. Der
Abgleich belegt, dass beide Programme dieselbe Größenordnung finden, aber
unterschiedliche Dinge zählen. Ein echter Tröpfchen-Goldstandard (manuell
gezählt) fehlt weiterhin.

## Synthetische Gegenprüfung

Diese Werte prüfen die Messlogik unabhängig von Fiji
(`cargo test -p analizez-core`):

| Prüfung | Vorgabe | Ergebnis |
|---|---|---|
| Gefüllter Kreis, r = 20 px | D_eq 40 px | 40 ± 2 px |
| Feret max/min | 40 px | 40 ± 3 px |
| Umfang | 2πr = 125,7 px | ±15 % |
| Rundheit | nahe 1 | > 0,75 |
| Solidität | nahe 1 | > 0,9 |
| 16-Bit-Intensität | 12 000 | Mittel 12 000 ± 60 |
| Verrauschtes Bild | 1 Kreis | 1 Objekt gefunden |
| Zwei überlappende Kreise | 2 Regionen | Wasserscheide trennt, Regionen gemessen |
| Leeres Bild | Fehler | Fehler gemeldet |
| Ein Objekt in 1500×1200 | 1 Objekt | 1 Objekt, D_eq 50 ± 3 px |

## Reproduktion

```bash
cargo test --manifest-path native/Cargo.toml -p analizez-core
cargo run --manifest-path native/Cargo.toml -p analizez-core --example check_real_images
```

Fiji-Abgleich: Makro-Kopie mit festen Werten headless über Xvfb starten und die
CSV-Ausgabe mit den Werten oben vergleichen. Das Originalmakro braucht weiter
eine interaktive Fiji-Sitzung.
