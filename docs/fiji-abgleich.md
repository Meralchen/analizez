# Abgleich mit dem Fiji-Makro

Stand: Alpha v0.f, 10. Dezember 2026 (Etappe 4).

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
- Farbkanäle: perilipin-d wird im Rotkanal gemessen, perilipin-a im Grünkanal.
  Der Helligkeitskanal mischt Blau (Zellkerne) und Hintergrund und zählt die
  roten Tropfen nicht. Das war die Hauptursache für zu niedrige Zahlen.

Rohdaten: `/tmp/analizez_fiji_compare/summary.md`, `macro_results.json`,
CSV-Dateien daneben.

## Etappe 4: Was die Erkennung jetzt anders macht

- **Hintergrund:** drei Box-Durchgänge approximieren einen großen Gauß-Filter.
  Danach wird der Mittelwert wiederhergestellt, damit die Schwelle auf der
  gewohnten 0–255-Skala bleibt.
- **Schwelle:** Otsu und Triangle werden auf demselben korrigierten Bild
  berechnet. Beide Vorschläge stehen in der Oberfläche; der gewählte Wert lässt
  sich mit dem Regler verschieben. Die Schwellenfläche ist im Bild einblendbar.
- **Trennung:** Distanztransformation plus Wasserscheide. Die Trennschärfe
  steuert die Sattelprüfung. Bei schwacher Brücke bleibt ein Objekt stehen und
  wird als „berührt Nachbar“ geprüft, statt künstlich zerschnitten zu werden.
- **Unsicherheit:** Grenzfall, zu klein, zu groß, Nachbarkontakt und Bildrand
  stehen je Objekt in der Prüfliste, getrennt filterbar. Offene Kandidaten
  zählen nicht.
- **Unschärfe:** Ein Fokusmaß unter 10 setzt eine Warnung mit dem Vorschlag,
  zuerst das Bild zu verbessern. Die Warnung steht auch im Bericht.

## Zahlen

Makro: 728 bzw. 712 **Segmente**, nicht Tröpfchen. Das Makro segmentiert mit
lokalem Radialkontrast fast das ganze Bild; Hintergrund und Rand gehören dazu.

| Kennzahl | perilipin-d Makro | perilipin-d analizez | perilipin-a Makro | perilipin-a analizez |
|---|---:|---:|---:|---:|
| Objekte | 728 Segmente | 121 Tröpfchen | 712 Segmente | 98 Tröpfchen |
| Mittlere Fläche | 1079,58 px² | 193,3 px² | 1090,52 px² | 103,4 px² |
| Median-Fläche | 26,0 px² | ca. 95 px² | 21,0 px² | ca. 69 px² |
| Bedeckung | 98,12 % | 2,92 % (Objekte), 3,94 % (Maske) | 98,47 % | 1,29 % (Objekte), 2,31 % (Maske) |
| Mittlerer D_eq | 9,22 px | 13,7 px (1,41 µm) | 8,55 px | 10,7 px (1,20 µm) |
| Median D_eq | 5,75 px | 11,0 px (1,13 µm) | 5,17 px | 9,4 px (1,05 µm) |
| Mittlere Intensität | 59,38 (8 Bit) | nicht direkt vergleichbar | 86,78 (8 Bit) | nicht direkt vergleichbar |

analizez-Zusatzwerte aus demselben Lauf:

| Kennzahl | perilipin-d | perilipin-a |
|---|---:|---:|
| D10 / D50 / D90 | 0,86 / 1,13 / 2,20 µm | 0,83 / 1,05 / 1,65 µm |
| CV | 54,7 % | 39,4 % |
| Dichte | 14 360 /mm² | 9 845 /mm² |
| Getrennte Klumpen | 4 | 2 |
| Zu klein / zu groß / nicht rund / Rand | 156 / 0 / 9 / 2 | 180 / 0 / 4 / 0 |

Die Zahl der gefilterten Objekte stieg von 104/95 (Lauf vor Etappe 4) auf
121/98. Der frühere Lauf ist damit überholt. Ein Teil der 17 zusätzlichen
Objekte bei perilipin-d liegt nahe der Größen- oder Formgrenze und erscheint in
der Prüfliste; ohne manuell gezählten Goldstandard ist keine der beiden Zahlen
bewiesen. Die Segmentzahl des Makros (728/712) ist weiterhin keine
Tröpfchenzahl.

## Zweite Auswertung ohne Filter (Fiji-nah)

Damit die Erkennung selbst verglichen wird und nicht nur die Filter, lief
analizez ein zweites Mal mit `min_d = 0`, `max_d = ∞`, `min_round = 0`,
`min_solidity = 0`, `max_aspect = 0`, `split = false` und
`exclude_border = false`. Diese Auswertung zählt also alle Segmente inklusive
Rand, ohne Größen- oder Formfilter.

| Kennzahl | perilipin-d Makro | perilipin-d Fiji-nah | perilipin-a Makro | perilipin-a Fiji-nah |
|---|---:|---:|---:|---:|
| Segmente | 728 | 284 | 712 | 280 |
| Mittlere Fläche | 1079,58 px² | 110,8 px² | 1090,52 px² | 64,8 px² |
| Bedeckung | 98,12 % | 3,93 % | 98,47 % | 2,30 % |
| Mittlerer D_eq | 9,22 px | 8,72 px | 8,55 px | 7,27 px |
| Median D_eq | 5,75 px | 7,23 px | 5,17 px | 6,08 px |

Der Median-D_eq liegt jetzt dicht beieinander (7,23 vs. 5,75 px bzw. 6,08 vs.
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
   Klumpen per Wasserscheide. Die 121 bzw. 98 Objekte sind Tröpfchen, keine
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
| Zwei berührende Kreise, r = 12 px | 2 Objekte | 2 Objekte, beide als Nachbarkontakt markiert |
| Drei Kreise auf ungleich belichtetem Hintergrund | 3 Objekte | 3 Objekte mit Hintergrundausgleich |
| Drei Kreise, Gauß-Unschärfe σ = 3 | 3 Objekte + Warnung | 3 Objekte, Fokus 0,9, Schärfewarnung gesetzt |
| Stark überlappende Kreise, Standard-Trennschärfe | 1 unsicheres Objekt | 1 Objekt; erst Trennschärfe 1,0 trennt 2 |

## Reproduktion

```bash
cargo test --manifest-path native/Cargo.toml -p analizez-core
cargo run --manifest-path native/Cargo.toml -p analizez-core --example check_real_images
```

Fiji-Abgleich: Makro-Kopie mit festen Werten headless über Xvfb starten und die
CSV-Ausgabe mit den Werten oben vergleichen. Das Originalmakro braucht weiter
eine interaktive Fiji-Sitzung.
