# analizez native client — build contract

This file is the fixed interface between the four work streams. Do not change a
public signature here without coordination. The goal is the Windows EXE: a pure
Rust desktop app (egui/eframe), no WebView, no Electron.

## Files and ownership

- Core analysis: `native/core/src/analysis.rs`, `cloud.rs`, `demo.rs`, `metadata.rs`
- Core classifier: `native/core/src/classifier.rs`
- Core exports: `native/core/src/lib.rs` (already written, do not rewrite)
- App shell and analysis tab: `native/app/src/main.rs`, `app.rs`, `export.rs`,
  `update.rs`, `image_view.rs` (optional), `theme.rs` (optional)
- App AI tab: `native/app/src/ai.rs`
- Build/release: `.github/workflows/alpha.yml`, `README.md`, `AGENTS.md`, `.gitignore`
- Cargo files and `native/API.md`: written by the lead, do not rewrite.

The legacy Fiji macro `legacy/CLSM_MorphoKandidaten_v02c_Radialkontrast.ijm`
must stay unchanged. The native app is the improved successor.

## Visual target

- German UI, quiet scientific look, warm off-white light theme and near-black
  dark theme, green accent `#10B981`.
- Top bar: small drawn “a.” logo (rounded square, dark/light “a”, green dot),
  title `analizez`, subtitle, two tabs **Analyse** and **KI**, an `Alpha v…`
  pill, a theme toggle.
- Analyse tab: left control panel, large image stage, results below (metrics,
  histogram, cloud stats, table). Image stage shows the image, yellow mask
  overlay, blue cloud overlay, orange candidate circles, selected candidate.
- KI tab: same image stage, right panel for labelling and training. Clicking a
  candidate selects it. The panel labels the selected candidate and trains a
  small model.
- Empty state: “Mikroskopbild hier ablegen”, buttons “Bild wählen” and
  “Beispiel ansehen”.
- No web fonts, no external assets, no network required for analysis.

## Core API (`analizez-core`)

```rust
pub enum Channel { Luma, Red, Green, Blue }
pub enum Polarity { Auto, Dark, Bright }

pub struct Params {
    pub polarity: Polarity,
    pub threshold_offset: i32,
    pub min_d: f32,          // analysis pixels
    pub max_d: f32,          // analysis pixels
    pub min_round: f32,
    pub min_solidity: f32,
    pub split: bool,
    pub flatten: bool,
    pub exclude_border: bool,
    pub channel: Channel,
}
impl Default for Params { /* auto, 0, 4.0, 100000.0, 0.55, 0.78, true, true, true, Luma */ }

pub struct Blob {
    pub id: usize,
    pub cx: f32,
    pub cy: f32,
    pub area: f32,
    pub d_eq: f32,
    pub roundness: f32,
    pub solidity: f32,
    pub border: bool,
    pub estimated: bool,
    pub group: usize,
}

pub struct Counts {
    pub too_small: usize,
    pub too_big: usize,
    pub not_round: usize,
    pub border: usize,
}

pub struct AnalysisResult {
    pub width: u32,
    pub height: u32,
    pub blobs: Vec<Blob>,
    pub mask: Vec<u8>,       // 0/1, width * height
    pub threshold: f32,
    pub polarity: Polarity,  // resolved Dark or Bright
    pub split_count: usize,
    pub counts: Counts,
}

pub fn analyze(image: &image::RgbaImage, params: &Params)
    -> Result<AnalysisResult, String>;
```

Port `web/js/analyze.js` as closely as possible: channel/luma → optional
background flatten → Otsu → polarity → mask with offset → fill holes →
8-connected components → measure → split touching components with the chamfer
distance-transform peaks → size/roundness/solidity/border filters. Keep the
`estimated` flag for split pieces. Use fast separable box blur for `flatten`.
Error text is German.

```rust
pub struct Density { pub gw: usize, pub gh: usize, pub data: Vec<f32> }
pub struct CloudStats {
    pub count: usize,
    pub mean_nn: f32,
    pub clark_evans: f32,
    pub cluster_count: usize,
    pub largest_share: f32,
    pub clustered_share: f32,
    pub largest_cluster_size: usize,
    pub labels: Vec<i32>,
    pub group_of: Vec<usize>,
    pub density: Option<Density>,
    pub eps: f32,
}
pub fn cloud_stats(blobs: &[Blob], width: u32, height: u32) -> CloudStats;
pub fn uniformity(blobs: &[Blob], width: u32, height: u32) -> f32;
```

Port `web/js/cloud.js`: nearest neighbour, Clark-Evans, DBSCAN, density map,
8×8 coverage standard deviation.

```rust
pub fn demo_image() -> image::RgbaImage;

pub struct ScaleCandidate {
    pub um_per_px: f32,
    pub source: String,
    pub high_confidence: bool,
}
pub struct Metadata {
    pub rows: Vec<(String, String)>,
    pub candidates: Vec<ScaleCandidate>,
    pub magnification: Option<f32>,
}
pub fn read_metadata(path: &std::path::Path) -> Metadata;
```

`read_metadata` reads common EXIF pixel size and PNG pHYs. It may return an empty
metadata set. Never panic on a malformed file.

## Classifier API (`analizez-core::classifier`)

```rust
pub const FEATURES: usize = 8;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Sample {
    pub features: [f32; FEATURES],
    pub label: bool,        // true = droplet
    pub image: String,
    pub kind: String,       // "Tröpfchen", "kein Tröpfchen", "Kern", "Artefakt"
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct LogisticModel {
    pub weights: [f32; FEATURES],
    pub bias: f32,
    pub mean: [f32; FEATURES],
    pub scale: [f32; FEATURES],
}
impl LogisticModel {
    pub fn predict(&self, features: &[f32; FEATURES]) -> f32; // 0..1
    pub fn save(&self, path: &std::path::Path) -> Result<(), String>;
    pub fn load(path: &std::path::Path) -> Result<Self, String>;
}

pub struct TrainReport {
    pub model: LogisticModel,
    pub accuracy: f32,
    pub train_accuracy: f32,
    pub positives: usize,
    pub negatives: usize,
    pub test_positives: usize,
    pub test_negatives: usize,
}

pub fn features(image: &image::RgbaImage, blob: &Blob) -> [f32; FEATURES];
// [area, d_eq, roundness, solidity, border, mean_inside, std_inside, ring_contrast]
pub fn train(samples: &[Sample]) -> Result<TrainReport, String>;
```

`train` uses a deterministic per-image split (do not split patches from the same
image across train and test), standardises features, fits L2 logistic regression
with gradient descent, and returns an error for fewer than 6 positives or 6
negatives. `features` samples a disk and a surrounding ring; cap sampling work.

## AI panel API (`analizez::ai`)

```rust
pub struct AiPanel {
    pub active: bool,
    pub threshold: f32,
    pub samples: Vec<analizez_core::Sample>,
    pub model: Option<analizez_core::LogisticModel>,
    pub report: Option<analizez_core::TrainReport>,
    pub status: String,
}
impl AiPanel {
    pub fn new() -> Self;
    pub fn ui(
        &mut self,
        ui: &mut eframe::egui::Ui,
        image_name: &str,
        image: &image::RgbaImage,
        result: &analizez_core::AnalysisResult,
        selected: &mut Option<usize>,
    );
    pub fn scores(
        &self,
        image: &image::RgbaImage,
        result: &analizez_core::AnalysisResult,
    ) -> Vec<f32>;
}
```

`ui` is shown inside a right-side panel. It must:

- show the selected candidate (number, size, roundness) and four label buttons:
  Tröpfchen / kein Tröpfchen / Kern / Artefakt;
- append or replace a `Sample` for the selected blob (key: image name + candidate
  id), with `classifier::features`;
- show label counts and the last accuracy;
- have “Modell trainieren” (disabled until enough labels), “Modell aktiv”,
  a confidence slider, “Daten als CSV exportieren”, “Modell speichern” and
  “Modell laden”;
- save/load samples and model under `dirs::data_dir()/analizez/` (JSON);
- never panic and never block the UI for long.

`scores` returns one probability per blob (1.0 when no model). In the Analyse
tab, when `active` and a model exists, the app keeps only blobs with
`score >= threshold` for the result list and reports “KI-Filter: n von m”.
In the KI tab, always show all candidates for labelling. The mask overlay stays
the raw classical mask.

## App shell requirements

- `main.rs`: `eframe` app, window title `analizez Alpha v…`, 1280×860, min
  980×700.
- Read the alpha version with:
  `const ALPHA: &str = include_str!("../../../VERSION").trim();` from
  `native/app/src/app.rs`.
- Load images with `rfd`, decode with `image`, cap the long side at 3000 px
  (keep the original dimensions for display). Build an egui texture.
- Controls: polarity combo, threshold offset slider (-40..40), min/max size,
  roundness, split/flatten/border checkboxes, channel combo, display toggles
  (mask, cloud, ids), zoom.
- Scale: manual µm/px field, metadata candidates, and two-click calibration
  with a known length in µm. All displayed lengths use µm when a scale exists.
- Results: count, mean, median, D10, D90, coverage; 14-bin histogram; cloud
  R / clusters / largest share / uniformity; table of up to 300 rows.
- Exports: CSV (semicolon, UTF-8 BOM, German decimal comma) and PNG with the
  candidate circles drawn on a copy of the image. Use `rfd` save dialogs.
- Drag and drop a file onto the window; handle decode errors with a German
  message.
- Theme toggle changes `egui::Visuals` and persists the choice with
  `eframe::get_value` / `eframe::set_value`.
- Update: a small “Nach Update suchen” button. Use `analizez_core`? No — app
  `update.rs` uses `ureq` to read
  `https://api.github.com/repos/Meralchen/analizez/releases/latest`, compares
  the alpha tag by number/letter, and opens the release page with
  `webbrowser`. It must not freeze the UI; use a thread and `mpsc`. A failed
  check shows a short German message (private repo → no public update).
- No web view, no Tauri, no JavaScript in the native app.

## Build and release

- Workspace at `native/Cargo.toml`; members `core` and `app`. The lockfile is
  generated by cargo; the native CI resolves it from `native/Cargo.toml` (no
  committed lockfile in this alpha).
- Binary name `analizez`; Windows path `native/target/release/analizez.exe`.
- Release workflow builds:
  `cargo build --release --manifest-path native/Cargo.toml`
  on `windows-latest`, then copies the exe to
  `dist/analizez-windows-x86_64.exe`. Release only that portable asset for now.
- Keep the automatic alpha bump and the Meralchen commit identity. Keep the
  Pages dispatch (it is skipped while the repo is private).
- The web app and the old `src-tauri` shell stay in the repo but are not part of
  the native release. The legacy macro stays untouched.

## Checks

- `cargo test --manifest-path native/Cargo.toml -p analizez-core` for analysis/cloud/classifier.
- `cargo check --manifest-path native/Cargo.toml -p analizez` on a machine with GUI libs; the Windows CI build is the final proof.
- Do not claim the Windows EXE runs if it was not started on Windows.
