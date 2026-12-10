<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="web/logo-dark.svg">
    <img src="web/logo-light.svg" alt="analizez Logo" width="96" height="96">
  </picture>
</p>

<h1 align="center">analizez</h1>

<p align="center">
  Fettkugeln und Partikel in Mikroskopbildern finden, messen und verstehen.
  <br>
  <strong>Alpha</strong> · nativer Rust-Client · KI-Tab
</p>

<p align="center">
  <a href="https://github.com/Meralchen/analizez/releases/latest"><strong>Windows-App herunterladen</strong></a>
  ·
  <a href="https://meralchen.github.io/analizez/"><strong>Im Browser öffnen</strong></a>
</p>

---

## Worum geht es?

Meine Schwester untersucht Fetttröpfchen und andere helle oder dunkle Kügelchen in
Mikroskopbildern. Sie hat dafür zuerst ein Makro für Fiji/ImageJ geschrieben. Das
Makro ist ein guter Anfang, aber es ist eine Diagnosehilfe: Es zeigt Kandidaten und
schreibt Tabellen, es zählt und misst nicht vollständig.

**analizez** macht daraus ein eigenes Programm:

- nativer Windows-Client mit Rust und egui, ohne WebView und ohne Electron
- portables Programm (`.exe`); ein Installer ist in dieser nativen Alpha noch
  nicht enthalten
- dichte Arbeitsfläche mit Menüleiste, linken Panels, Bildfläche, Messpanel,
  Histogramm und Statuszeile; helles und dunkles Design
- drei Tabs: **Analyse**, **KI** und **Stapel-QC**
- dieselbe Auswertung als Web-App
- automatische Alpha-Releases und eine Update-Prüfung
- eine Oberfläche auf Deutsch oder Englisch, ohne Fachchinesisch

Die ursprüngliche Arbeit meiner Schwester bleibt erhalten:
[`legacy/CLSM_MorphoKandidaten_v02c_Radialkontrast.ijm`](legacy/CLSM_MorphoKandidaten_v02c_Radialkontrast.ijm).
Die neue App baut auf derselben Idee auf.

## Was kann das Programm?

- **Bild laden:** JPEG, PNG, WebP oder TIFF per Dateidialog oder Drag and Drop
- **Sprache:** Deutsch oder Englisch über den Schalter oben rechts; Bericht,
  Methodentext, QC-Gründe und Meldungen wechseln mit. Deutsch ist voreingestellt.
- **Beispiel laden:** drei eingebaute Bilder mit bekannter Tröpfchenzahl und
  Größe. Das Panel vergleicht Erwartung und Messung auf dem eigenen Rechner.
- **Große Bilder:** ab 24 Megapixel läuft die Messung in Kacheln. Das Ergebnis
  ist pixelgleich zur vollen Auswertung; Zeit und Speicher stehen in
  [`docs/kacheln-benchmark.md`](docs/kacheln-benchmark.md).
- **Maßstab:** aus EXIF/PNG und OME-TIFF lesen (mit Einheit), von Hand eintragen
  oder als Linie ins Bild zeichnen. Fehlt er, fragt die App nach dem Laden
  ausdrücklich nach und bietet „Ohne Maßstab in Pixeln rechnen“ an. Im Stapel
  gilt der Maßstab pro Datei, sonst der Protokollwert.
- **Volle Auflösung:** Die Messung läuft auf den Originalpixeln. Nur die Vorschau
  wird für die Anzeige verkleinert.
- **ROI:** Rechteck, Ellipse oder Freihand; mehrere Regionen und
  Ausschlussflächen. Regionen lassen sich mit der Maus verschieben und an den
  Griffen ändern. **Rückgängig** (Strg+Z) nimmt die letzte ROI-Aktion zurück.
  Messung nur innerhalb, Maske als PNG/TIFF exportierbar.
- **QC:** Fokus, Belichtung, Maßstab, Objektzahl und Randobjekte pro Bild, mit
  Ampel und Zusammenfassung im PDF-Bericht.
- **Prüfliste:** unsichere Kandidaten werden markiert, nicht gelöscht. Geteilte,
  randnahe, grenzwertige und kontrastschwache Objekte lassen sich als Objekt
  bestätigen oder aussortieren. Nur sichere und bestätigte Objekte zählen; der
  Bericht nennt sicher, bestätigt, aussortiert und offen getrennt.
- **Bild verbessern:** Schärfen mit Regler, Entrauschen in zwei Stufen und ein
  Differenzbild. Alles nur als Vorschau; Messung, Tabelle und Export nutzen
  weiter das Originalbild.
- **Aus Entscheidungen lernen:** Ab vier bestätigten und vier aussortierten
  Objekten baut die App ein einfaches Modell aus Durchmesser, Rundheit,
  Solidität und Helligkeit. Es sortiert die nächste Prüfliste vor, löscht aber
  nichts. Der Schalter lässt sich jederzeit aus- und zurücksetzen.
- **Prüfung im Export:** CSV und Excel tragen die Spalten „Prüfung“ (sicher,
  bestätigt, aussortiert, offen) und „Prüfzeit“ (UTC).
- **Z-Stapel:** Maximum-, Summen- oder Mittelwertprojektion und
  Orthogonalansicht XZ/YZ an der Mausposition.
- **Kanäle:** Rot, Grün und Blau einzeln mit eigener Farbe (LUT) und eigenem
  Kontrast, alle Kanäle als Composite sowie Kanalrechnung A−B und A/B als
  Vorschau. Die Messung nutzt weiter das Originalbild. Einfache Verschiebung
  per Kreuzkorrelation bleibt erhalten.
- **Objekttabelle:** nach Nummer, Durchmesser, Fläche, Rundheit, Mittelwert und
  Gruppe sortieren; nach Nummer, Größe und Gruppe filtern; Klick auf eine Zeile
  springt zum Objekt; Mehrfachauswahl zeigt Fläche und mittleren Durchmesser.
- **Protokolle:** Version und Prüfsumme, Warnung bei alten oder unvollständigen
  Dateien, Vorschau der übernommenen Werte und Vorlagen für Tröpfchen, Protein
  und Kolokalisation.
- **Erste Schritte:** vier überspringbare Schritte vom Bild bis zum Ergebnis.
  Der Zustand bleibt beim nächsten Start erhalten.
- **Fehlermeldungen mit Rat:** fehlender Maßstab, unlesbares Bild, zu wenige
  Objekte, unpassendes Protokoll und gemischte Maßstäbe nennen direkt die
  nächste Handlung.
- **Gruppen im Stapel:** Unterordner werden automatisch zu Gruppen. Eine dritte
  CSV fasst Bilder, Objekte und Mittelwerte je Gruppe zusammen.
- **Browser:** Sprachschalter Deutsch/Englisch wie in der nativen App.
- **Statistik:** zwei oder drei Gruppen mit Kruskal-Wallis, paarweisen
  Dunn-Vergleichen und Holm-Korrektur; Stichprobengröße je Gruppe und Hinweis,
  wenn eine Gruppe zu klein ist. Zwei Messreihen am selben Objekt mit gepaartem
  t-Test und Wilcoxon. Alles im PDF-Bericht und als CSV, Boxplot als PNG.
- **Blindmodus:** Bildnamen verbergen, Gruppen als A/B führen.
- **Wiederholbarkeit:** zweiter Lauf mit denselben Einstellungen, Prüfsumme und
  Abweichung im Bericht.
- **Methodentext:** deutschen Absatz aus den Einstellungen erzeugen und kopieren.
- **Fiji-Abgleich:** Fiji-Ergebnis-CSV importieren und die Zahlen gegenüberstellen.
- **Kommandozeile:** `analizez --batch <ordner> --protocol <json> --out <csv>`
  wertet einen ganzen Ordner ohne Fenster aus.
- **Kügelchen finden:** helle und dunkle Kügelchen, mit einstellbarer Größe,
  Rundheit und Schwelle; optional Rot-, Grün- oder Blaukanal
- **Zusammenklebende Kügelchen trennen:** damit aus einem Klumpen mehrere
  Messwerte werden
- **Messen:** Durchmesser, Fläche, Rundheit, Größenverteilung und Bedeckung
- **Wolkenstruktur:** Wie sind die Kügelchen verteilt? Gleichmäßig, zufällig oder
  in Gruppen?
- **KI-Tab:** Kandidaten als Tröpfchen, kein Tröpfchen, Kern oder Artefakt
  markieren. Ein kleines Modell lernt aus diesen Markierungen und filtert die
  Kandidaten. Die Markierungen lassen sich als CSV exportieren. Größere Modelle
  werden später außerhalb des Programms trainiert.
- **Export:** Messwerte als CSV, Objekte als echtes Excel, Statistik als CSV,
  kontrolliertes Bild als PNG, PDF-Bericht mit Prüfzahlen und Abbildung als PDF
  oder SVG mit Maßstabsbalken. CSV und Excel enthalten Prüfung und Prüfzeit.
- **Release:** Jeder Push auf `main` baut automatisch die nächste Alpha mit
  beiden EXEs und dem Handbuch.
- **Alles lokal:** Die Bilder und Markierungen werden nicht hochgeladen.

Das KI-Modell zählt nicht automatisch und ersetzt keine Messung. Es sortiert nur
Kandidaten. Die Messung muss immer am Kontrollbild geprüft werden. Das Programm
ist kein Medizinprodukt und trifft keine biologische Aussage.

## Download

### Windows

1. [Neueste Version öffnen](https://github.com/Meralchen/analizez/releases/latest).
2. `analizez-windows-x86_64.exe` herunterladen und starten. Das ist die portable
   native App ohne Konsolenfenster, sie braucht keine Installation.
3. `analizez-windows-x86_64-console.exe` ist dieselbe App mit Konsolenfenster.
   Diese Variante zeigt Meldungen im Terminal und hilft bei der Fehlersuche.
4. Das **Handbuch** liegt als eigene PDF am selben Release:
   `analizez-handbuch.pdf`.
5. Ein Installer ist in dieser nativen Alpha noch nicht enthalten. Die alte
   Tauri-Hülle wird nicht mehr als Windows-Download ausgeliefert.

Windows zeigt beim ersten Start möglicherweise einen SmartScreen-Hinweis, weil
die App nicht signiert ist. Mit **Weitere Informationen → Trotzdem ausführen**
startet sie.

Die App hat einen Knopf **Nach Update suchen**. Er liest das neueste
Alpha-Release und öffnet die Release-Seite. Ein automatisches Ersetzen der EXE
ist in dieser Alpha noch nicht eingebaut.

### Geprüfte Dateien

Die SHA256-Prüfsummen der aktuellen EXEs und des Handbuchs stehen auf der
Release-Seite. Die Windows-Dateien werden unter Linux gebaut und dort nicht
gestartet; der Start wird nur unter Windows geprüft.

### Browser und Android

Die Web-App liegt unter **https://meralchen.github.io/analizez/**.

Auf Android in Chrome öffnen und **Zum Startbildschirm hinzufügen** wählen. Dann
startet die Auswertung wie eine kleine App. Ein natives Android-Paket (`.apk`)
gibt es in dieser Version noch nicht. Der KI-Tab ist Teil des nativen Clients.

### Wichtig für Pages und Updates

GitHub Pages und der öffentliche Update-Abruf funktionieren nur, wenn das
Repository **öffentlich** ist. Bei einem privaten Repository wird die Web-App
nicht veröffentlicht und die Update-Prüfung meldet einen Fehler. Die
Windows-Datei kann trotzdem als Release gebaut werden.

## So benutzt man es

1. **Bild laden** – Datei hineinziehen, „Beispiel ansehen“ oder „Beispiel laden“
   drücken. Beim Beispiel steht neben dem Bild, ob Zahl und Größe zur bekannten
   Wahrheit passen.
2. **Maßstab prüfen** – Der Maßstab steht oft schon in den Bilddetails. Sonst
   `µm pro Pixel` eintragen oder „Maßstab zeichnen“ benutzen.
3. **Analyse** – Im Tab **Analyse** mit Kontrast, Größe und Rundheit die
   Kügelchen auswählen. Die gelbe Fläche zeigt, was erkannt wird.
4. **Ergebnis prüfen** – Im Bild stehen die Nummern. Die Tabelle zeigt die
   Messwerte. Bei „≈“ steckte das Kügelchen in einem Klumpen; der Durchmesser
   ist geschätzt.
5. **KI** – Im Tab **KI** einen Kandidaten anklicken und markieren. Ab sechs
   Tröpfchen und sechs Gegenbeispielen lässt sich ein kleines Modell trainieren.
   „Modell aktiv“ filtert die Kandidaten in der Analyse.
6. **Exportieren** – CSV für Excel, PNG als Kontrollbild. Im KI-Tab zusätzlich
   die Markierungen als CSV.

## Für die Entwicklung

Das Projekt hat diese Teile:

```text
native/                nativer Windows-Client
  core/                Bildauswertung, Wolken, Metadaten, kleiner Klassifikator
  app/                 egui-Oberfläche: Tabs Analyse und KI, Export, Update
web/                   Browser-Version und Logos
src-tauri/             alte Tauri-Hülle, nicht Teil des nativen Releases
legacy/                ursprüngliches Fiji-Makro, unverändert
VERSION                Alpha-Version (0.a, 0.b, …)
scripts/gen_icons.py   Icons für Web und alte Tauri-Hülle
scripts/next_alpha.py  nächste Alpha-Version
.github/workflows/     nativer Alpha-Release und GitHub Pages
```

### Voraussetzungen

- [Rust](https://rustup.rs/) (stable) für den nativen Client
- auf Linux die üblichen Fenster-Bibliotheken für egui (X11 oder Wayland)
- Python 3 mit Pillow nur für die Web-Icons
- Node.js und die Tauri-Voraussetzungen nur für die alte Hülle; die Web-App
  braucht keinen Build

Der native Client braucht weder Node.js noch Tauri, WebView2 oder einen Browser.

### Native App starten

```bash
cargo run --manifest-path native/Cargo.toml -p analizez
```

Die App liest die Alpha-Version aus `VERSION` und zeigt sie oben an.

### Native App bauen

```bash
cargo build --release --manifest-path native/Cargo.toml -p analizez
```

Die portable Datei liegt danach unter:

```text
native/target/release/analizez.exe
```

### Tests

```bash
cargo test --manifest-path native/Cargo.toml
cargo check --manifest-path native/Cargo.toml -p analizez
```

### Web-App starten

```bash
cd web
python3 -m http.server 3000
```

Dann `http://localhost:3000` öffnen. Die Web-App braucht keinen Build-Schritt.

### Alte Tauri-Hülle

`src-tauri/` bleibt als alte Hülle im Repository. Sie wird nicht mehr im
Alpha-Release gebaut. Für sie gelten weiter die Tauri-Voraussetzungen und die
alten Befehle; der native Client ist der empfohlene Windows-Weg.

### Icons

`python scripts/gen_icons.py` schreibt die Icons für Web, Handbuch und die
native App aus denselben SVG-Quellen. `scripts/check_logo.py` prüft Maße,
Transparenz und die acht ICO-Größen 16 bis 512. Die native App nutzt die PNG-
und ICO-Dateien unter `native/app/assets/`.

## Versionen (Alpha)

Die App ist im Alpha-Stadium. Die erste Version ist **Alpha v0.a**. Danach
zählt der Buchstabe weiter: `v0.b`, … `v0.z`, dann `v1.a`, … `v1.z`, `v2.a` …

Der Workflow **Alpha Release** macht das automatisch:

1. Bei jedem Push auf `main` liest er `VERSION`.
2. Ist der Tag der aktuellen Version schon vorhanden, erhöht er die Version um
   den nächsten Buchstaben: a → b … z → nächste Zahl .a.
3. Er schreibt `VERSION`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`,
   `src-tauri/src/version.rs` und `web/js/version.js`, committet als Meralchen
   und schiebt den Commit auf `main`.
4. Er baut die native App mit
   `cargo build --release --manifest-path native/Cargo.toml` und
   erstellt das Release `v<Version>` mit den beiden EXEs, dem Handbuch und
   Bildern:
   - `analizez-windows-x86_64.exe` (portable, native App ohne Konsole)
   - `analizez-windows-x86_64-console.exe` (gleiche App mit Konsolenfenster)
   - `analizez-handbuch.pdf` (deutsches Handbuch, elf Seiten)
5. Er stößt den Workflow **Web-App** an, damit die Browser-Version dieselbe
   Nummer bekommt.

Die native App liest die Alpha-Version beim Bauen aus `VERSION` und zeigt sie als
`Alpha v…` an. Die alten Tauri- und Web-Dateien werden weiter geschrieben, damit
die Browser-Version und die alte Hülle dieselbe Nummer tragen. Ein Installer ist
nicht Teil dieses nativen Releases.

Der Workflow **Web-App** veröffentlicht den Ordner `web/` auf GitHub Pages.
Bei einem privaten Repository wird dieser Job übersprungen.

## Technik

- **Rust + egui/eframe** für den nativen Windows-Client. Kein WebView, kein
  Electron, kein JavaScript in der EXE.
- **Rust-Core** für Bildauswertung, Wolkenstruktur, Metadaten und den kleinen
  Kandidaten-Klassifikator.
- **Kleines Modell:** logistische Regression auf Größe, Form, Kontrast und
  Randnähe. Es filtert nur Kandidaten; die klassische Maskenmessung bleibt.
- **Web-App** aus HTML/CSS/JavaScript bleibt für den Browser erhalten.
- Die Bilder und Markierungen bleiben lokal. Keine Cloud, keine Datenbank,
  keine Telemetrie.
- Die Update-Prüfung liest nur das neueste GitHub-Release von
  `Meralchen/analizez` und öffnet die Release-Seite.

## Herkunft und Rechte

Die Idee, das Fiji-Makro und die fachlichen Anforderungen kommen von meiner
Schwester. Das Projekt wird unter dem GitHub-Konto **Meralchen** veröffentlicht.
Es wird nicht unter einem Bot- oder Agenten-Konto veröffentlicht.

Die beiden Logo-Versionen (hell und dunkel) liegen als SVG in `web/`; der
native Client nutzt daraus erzeugte PNG- und ICO-Dateien. Die Form wird beim
Skalieren nicht verändert.

Der Code steht unter der [MIT-Lizenz](LICENSE). Das ursprüngliche Makro bleibt
als Referenz erhalten.
