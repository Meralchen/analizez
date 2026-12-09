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
  <strong>Alpha</strong> · automatische Updates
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

- natives Fenster auf Windows
- portables Programm (`.exe`) und Installer
- dieselbe Auswertung als Web-App
- automatische Updates
- eine Oberfläche auf Deutsch, ohne Fachchinesisch

Die ursprüngliche Arbeit meiner Schwester bleibt erhalten:
[`legacy/CLSM_MorphoKandidaten_v02c_Radialkontrast.ijm`](legacy/CLSM_MorphoKandidaten_v02c_Radialkontrast.ijm).
Die neue App baut auf derselben Idee auf.

## Was kann das Programm?

- **Bild laden:** JPEG, PNG, WebP oder ein Bild aus der Zwischenablage
- **Maßstab:** aus den Bilddetails (EXIF/PNG) lesen, von Hand eintragen oder als
  Linie ins Bild zeichnen
- **Kügelchen finden:** helle und dunkle Kügelchen, mit einstellbarer Größe,
  Rundheit und Schwelle
- **Zusammenklebende Kügelchen trennen:** damit aus einem Klumpen mehrere
  Messwerte werden
- **Messen:** Durchmesser, Fläche, Rundheit, Größenverteilung und Bedeckung
- **Wolkenstruktur:** Wie sind die Kügelchen verteilt? Gleichmäßig, zufällig oder
  in Gruppen?
- **Export:** Messwerte als CSV, kontrolliertes Bild als PNG
- **Alles lokal:** Die Bilder werden nicht hochgeladen.

Das Programm ist kein Medizinprodukt und trifft keine biologische Aussage. Die
Messung muss immer am Kontrollbild geprüft werden.

## Download

### Windows

1. [Neueste Version öffnen](https://github.com/Meralchen/analizez/releases/latest).
2. `analizez-windows-x86_64.exe` herunterladen und starten. Das ist die portable
   Version, sie braucht keine Installation.
3. Oder `analizez-windows-x86_64-setup.exe` nehmen. Der Installer legt einen
   Eintrag im Startmenü an.

Windows zeigt beim ersten Start möglicherweise einen SmartScreen-Hinweis, weil
die App nicht signiert ist. Mit **Weitere Informationen → Trotzdem ausführen**
startet sie.

Die App prüft beim Start, ob es eine neuere Version gibt. Ein Klick auf
**Jetzt installieren** lädt die neue `.exe`, ersetzt die alte und startet das
Programm neu. Das funktioniert am besten, wenn die App in einem Ordner liegt, in
den der Benutzer schreiben darf (z. B. Downloads oder der per-Benutzer-Installer).

### Browser und Android

Die Web-App liegt unter **https://meralchen.github.io/analizez/**.

Auf Android in Chrome öffnen und **Zum Startbildschirm hinzufügen** wählen. Dann
startet die Auswertung wie eine kleine App. Ein natives Android-Paket (`.apk`)
gibt es in dieser Version noch nicht.

### Wichtig für Pages und Updates

GitHub Pages und der öffentliche Update-Abruf funktionieren nur, wenn das
Repository **öffentlich** ist. Bei einem privaten Repository werden die
Web-App nicht veröffentlicht und die Update-Prüfung meldet einen Fehler.
Die Windows-Dateien können trotzdem als Release gebaut werden.

## So benutzt man es

1. **Bild laden** – Datei hineinziehen oder „Beispielbild laden“ drücken.
2. **Maßstab prüfen** – Der Maßstab steht oft schon in den Bilddetails. Sonst
   `µm pro Pixel` eintragen oder „Maßstab zeichnen“ benutzen.
3. **Erkennung einstellen** – Mit Kontrast, Größe und Rundheit die Kügelchen
   auswählen. Die gelbe Fläche zeigt, was als Kügelchen erkannt wird.
4. **Ergebnis prüfen** – Im Bild stehen die Nummern. Die Tabelle zeigt die
   Messwerte. Bei „≈“ steckte das Kügelchen in einem Klumpen; der Durchmesser
   ist geschätzt.
5. **Exportieren** – CSV für Excel, PNG als Kontrollbild.

## Für die Entwicklung

Das Projekt hat zwei Teile:

```text
web/                 Oberfläche, Bildauswertung und helles/dunkles Design
src-tauri/           Rust: Fenster, Speichern, Update
legacy/              ursprüngliches Fiji-Makro, unverändert
VERSION              Alpha-Version (0.a, 0.b, …)
scripts/gen_icons.py Logo als PNG und ICO
scripts/next_alpha.py nächste Alpha-Version
.github/workflows/   Alpha-Release und GitHub Pages
```

### Voraussetzungen

- [Rust](https://rustup.rs/) (stable)
- [Tauri-Voraussetzungen](https://v2.tauri.app/start/prerequisites/) für das
  Betriebssystem
- Python 3 mit Pillow für die Icons (nur nötig, wenn sich das Logo ändert)
- optional: Node.js für die Tauri-CLI

### Web-App starten

```bash
cd web
python3 -m http.server 3000
```

Dann `http://localhost:3000` öffnen. Die Web-App braucht keinen Build-Schritt.

### Desktop-App starten

```bash
cd src-tauri
cargo install tauri-cli --version "^2"   # einmalig
cargo tauri dev
```

Alternativ ohne globale Installation:

```bash
cd src-tauri
npx @tauri-apps/cli@2 dev
```

### Windows-Programm bauen

Vor dem ersten Build die Icons erzeugen:

```bash
python -m pip install pillow
python scripts/gen_icons.py
```

Dann bauen:

```bash
cd src-tauri
npx @tauri-apps/cli@2 build --bundles nsis
```

Die fertige portable Datei liegt danach unter
`src-tauri/target/release/analizez.exe`. Der Installer liegt unter
`src-tauri/target/release/bundle/nsis/`.

### Icons neu erzeugen

```bash
python -m pip install pillow
python scripts/gen_icons.py
```

Das schreibt die Web-Icons und die Windows-Icons. Die GitHub-Workflows führen
diesen Schritt automatisch aus. Für einen lokalen Build müssen die Icons vorher
einmal erzeugt werden. Die erzeugten Dateien selbst werden nicht eingecheckt.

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
4. Er baut die Windows-App und erstellt das Release `v<Version>` mit den zwei
   Dateien:
   - `analizez-windows-x86_64.exe` (portable, auch für das Auto-Update)
   - `analizez-windows-x86_64-setup.exe` (Installer)
5. Er stößt den Workflow **Web-App** an, damit die Browser-Version dieselbe
   Nummer bekommt.

Die technische Semver für den Windows-Build wird abgeleitet: `0.a` → `0.1.0`,
`0.z` → `0.26.0`, `1.a` → `1.1.0`. Die App zeigt und vergleicht die Alpha-Tags
selbst (`0.a`, `0.b`, …); die portable EXE wird automatisch ersetzt. Die
ersten Alpha-Releases baut der Workflow aus dem Stand von `main`.

Der Workflow **Web-App** veröffentlicht den Ordner `web/` auf GitHub Pages.
Bei einem privaten Repository wird dieser Job übersprungen.

## Technik

- **Rust + Tauri 2** für das native Fenster und die Windows-Datei.
- **HTML/CSS/JavaScript** für die Oberfläche. Dadurch sind Desktop-App und
  Web-App identisch, und es gibt nur eine Auswertung.
- Die Bildauswertung läuft vollständig im Browser-Fenster. Rust übernimmt nur
  Dinge, die eine Webseite nicht darf: Datei-Dialog, Update und Neustart.
- Der Update-Abruf liest das neueste GitHub-Release und lädt nur die Datei
  `analizez-windows-x86_64.exe` von `github.com/Meralchen/analizez`.

## Herkunft und Rechte

Die Idee, das Fiji-Makro und die fachlichen Anforderungen kommen von meiner
Schwester. Das Projekt wird unter dem GitHub-Konto **Meralchen** veröffentlicht.
Es wird nicht unter einem Bot- oder Agenten-Konto veröffentlicht.

Die beiden Logo-Versionen (hell und dunkel) liegen als SVG in `web/`. Das
Programm wählt sie passend zum hellen oder dunklen Design.

Der Code steht unter der [MIT-Lizenz](LICENSE). Das ursprüngliche Makro bleibt
als Referenz erhalten.
