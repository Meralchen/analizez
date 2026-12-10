# Kacheln: Messung und Grenze

Die Messung läuft auf den Originalpixeln. Ab **24 Megapixel** teilt das Programm
das Bild in Kacheln von 768 Zeilen. Jede Kachel wird gegen die Nachbarn
überlappt, damit Objekte an der Kante vollständig gemessen werden. Die
Reihenfolge der Objekte und die Summen bleiben gleich.

## Messung

Rechner: Linux-VM, Rust-Release-Build. Bild: synthetische helle Kügelchen,
Durchmesser 20 px. Gemessen wurde die reine Auswertung ohne Fenster
(`native/core/examples/bench.rs`), Speicher als Spitzenwert (VmHWM).

| Bild | Zeit | Kacheln | Speicher |
| --- | ---: | ---: | ---: |
| 2000 × 2000 | 0,14 s | 1 | 78 MB |
| 4000 × 4000 | 0,65 s | 1 | 307 MB |
| 8000 × 8000 | 2,96 s | 11 | 1223 MB |
| 12000 × 12000 | 7,23 s | 16 | 2748 MB |

Ohne Kacheln waren es bei 12000 px 7,37 s und 2,81 GB. Die Kacheln sparen hier
also vor allem Speicher; schneller wird die Auswertung auf diesem Rechner nicht.

## Grenze

`AUTO_TILE_PIXELS = 24_000_000` in `native/core/src/analysis.rs`.

- 4000 × 4000 (16 MP): ungekachelt
- 8000 × 8000 (64 MP): gekachelt
- 12000 × 12000 (144 MP): gekachelt

Der Test `tiled_analysis_is_identical_to_the_full_image` vergleicht eine
gekachelte und eine ungekachelte Auswertung desselben Bildes: Zahl, Position,
Fläche und Durchmesser müssen gleich sein.

## Selbst messen

```bash
cargo run --release --manifest-path native/Cargo.toml \
  -p analizez-core --example bench -- 12000
```

Die Ausgabe nennt Bildgröße, Zahl der Objekte, Kacheln und Zeit.
