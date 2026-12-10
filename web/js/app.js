import { analyzeImageData } from './analyze.js';
import { cloudStats } from './cloud.js';
import { parseImageMetadata } from './metadata.js';
import { createDemoImage } from './demo.js';

const $ = (id) => document.getElementById(id);
const i18n = window.AnalizezI18n;
const t = (key, vars) => i18n.t(key, vars);
const language = () => i18n.lang;
let nf = new Intl.NumberFormat(language() === 'en' ? 'en-US' : 'de-DE');
const formatters = new Map();
const tauri = window.__TAURI__ && window.__TAURI__.core ? window.__TAURI__.core : null;
let pendingUpdate = null;

const DEFAULTS = {
  polarity: 'auto',
  thresholdOffset: 0,
  minDpx: 4,
  maxDpx: 100000,
  minRound: 0.55,
  split: true,
  flatten: true,
  excludeBorder: true,
};

const state = {
  imageCanvas: null,
  imageCtx: null,
  fileW: 0,
  fileH: 0,
  fileName: '',
  meta: null,
  scale: { umPerPx: null, source: null },
  params: { ...DEFAULTS },
  result: null,
  maskCanvas: null,
  cloudCanvas: null,
  selectedId: null,
  calib: { active: false, points: [] },
  display: { showMask: true, showCloud: true, showIds: false, zoom: 1 },
  timer: 0,
  hint: { key: 'stage.start', vars: null },
  calibReadout: { key: null, vars: null },
  appStatus: { key: 'app.detected', vars: null },
  updateText: { key: null, vars: null },
  isDemo: false,
};

init();

function init() {
  bindEvents();
  window.addEventListener('analizez-language-changed', refreshLanguage);
  syncParamsToUi();
  updateScaleUi();
  updateStageText();
  renderHint();
  applyZoom();
  renderMetadata(null);
  drawStage();
  initDesktop();
}

function refreshLanguage() {
  nf = new Intl.NumberFormat(language() === 'en' ? 'en-US' : 'de-DE');
  formatters.clear();
  syncParamsToUi();
  updateScaleUi();
  renderMetadata(state.meta);
  updateStageText();
  renderHint();
  applyCalibReadout();
  applyAppStatus();
  applyUpdateText();
  if (state.result) {
    renderStats(
      state.result,
      state.imageCanvas ? state.imageCanvas.width : 0,
      state.imageCanvas ? state.imageCanvas.height : 0
    );
  }
  drawStage();
}

function updateStageText() {
  if (!state.imageCanvas) {
    $('stageName').textContent = t('stage.noImage');
    $('stageMeta').textContent = '–';
    return;
  }
  $('stageName').textContent = state.isDemo ? t('stage.demoName') : state.fileName;
  const suffix = state.isDemo ? ` ${t('stage.exampleSuffix')}` : '';
  $('stageMeta').textContent = `${nf.format(state.fileW)} × ${nf.format(state.fileH)} px${suffix}`;
}

function setCalibReadout(key, vars) {
  state.calibReadout = { key, vars: vars || null };
  applyCalibReadout();
}

function applyCalibReadout() {
  const node = $('calibReadout');
  if (!node || !state.calibReadout.key) return;
  node.textContent = t(state.calibReadout.key, state.calibReadout.vars);
}

function setHintKey(key, vars) {
  state.hint = { key, vars: vars || null };
  renderHint();
}

function renderHint() {
  if (!state.hint.key) return;
  $('stageHint').textContent = t(state.hint.key, state.hint.vars);
}

function setAppStatus(key, vars) {
  state.appStatus = { key, vars: vars || null };
  applyAppStatus();
}

function applyAppStatus() {
  const node = $('appStatus');
  if (!node || !state.appStatus.key) return;
  node.textContent = t(state.appStatus.key, state.appStatus.vars);
}

function setUpdateText(key, vars) {
  state.updateText = { key, vars: vars || null };
  applyUpdateText();
}

function applyUpdateText() {
  if (!state.updateText.key) return;
  $('updateText').textContent = t(state.updateText.key, state.updateText.vars);
}

// ---------------------------------------------------------------- events

function bindEvents() {
  $('fileInput').addEventListener('change', (event) => {
    const file = event.target.files && event.target.files[0];
    if (file) loadFile(file);
    event.target.value = '';
  });
  $('pickBtn').addEventListener('click', () => $('fileInput').click());
  $('demoBtn').addEventListener('click', loadDemo);
  $('emptyDemo').addEventListener('click', loadDemo);
  $('clearBtn').addEventListener('click', clearAll);

  $('scaleApply').addEventListener('click', () => {
    const raw = $('scaleInput').value.trim();
    if (!raw) {
      applyScale(null, null);
      return;
    }
    const value = parseNumber(raw);
    if (!(value > 0)) {
      setHintKey('status.invalidScale');
      return;
    }
    applyScale(value, '@manual');
  });
  $('scaleInput').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') $('scaleApply').click();
  });
  $('scaleHints').addEventListener('click', (event) => {
    const button = event.target.closest('[data-scale]');
    if (!button || !state.meta) return;
    const candidate = state.meta.candidates[Number(button.dataset.scale)];
    if (candidate) applyScale(candidate.umPerPx, candidate.source);
  });

  $('calibrateBtn').addEventListener('click', startCalibration);
  $('calibCancel').addEventListener('click', stopCalibration);
  $('calibApply').addEventListener('click', applyCalibration);
  $('calibLength').addEventListener('keydown', (event) => {
    if (event.key === 'Enter') applyCalibration();
  });

  $('polarity').addEventListener('change', (event) => {
    state.params.polarity = event.target.value;
    schedule();
  });
  $('threshold').addEventListener('input', (event) => {
    state.params.thresholdOffset = Number(event.target.value);
    $('thresholdVal').textContent =
      (state.params.thresholdOffset > 0 ? '+' : '') + state.params.thresholdOffset;
    schedule();
  });
  $('minRound').addEventListener('input', (event) => {
    state.params.minRound = Number(event.target.value);
    $('roundVal').textContent = fmt(state.params.minRound, 2);
    schedule();
  });
  $('minSize').addEventListener('change', readSizeInputs);
  $('maxSize').addEventListener('change', readSizeInputs);
  $('split').addEventListener('change', (event) => {
    state.params.split = event.target.checked;
    schedule();
  });
  $('flatten').addEventListener('change', (event) => {
    state.params.flatten = event.target.checked;
    schedule();
  });
  $('excludeBorder').addEventListener('change', (event) => {
    state.params.excludeBorder = event.target.checked;
    schedule();
  });
  $('resetParams').addEventListener('click', resetParams);

  $('showMask').addEventListener('change', (event) => {
    state.display.showMask = event.target.checked;
    drawStage();
  });
  $('showCloud').addEventListener('change', (event) => {
    state.display.showCloud = event.target.checked;
    drawStage();
  });
  $('showIds').addEventListener('change', (event) => {
    state.display.showIds = event.target.checked;
    drawStage();
  });
  $('zoom').addEventListener('input', applyZoom);
  $('zoomIn').addEventListener('click', () => {
    $('zoom').value = String(Math.min(400, Number($('zoom').value) + 25));
    applyZoom();
  });
  $('zoomOut').addEventListener('click', () => {
    $('zoom').value = String(Math.max(100, Number($('zoom').value) - 25));
    applyZoom();
  });

  $('exportPng').addEventListener('click', exportPng);
  $('exportCsv').addEventListener('click', exportCsv);
  $('updateCheck').addEventListener('click', () => checkForUpdates(true));
  $('updateInstall').addEventListener('click', installUpdate);
  $('updateLater').addEventListener('click', () => {
    $('updateBanner').hidden = true;
  });

  $('stage').addEventListener('click', onStageClick);
  $('stage').addEventListener('mousemove', onStageMove);
  $('stage').addEventListener('mouseleave', hideTooltip);
  $('blobBody').addEventListener('click', onTableClick);

  const scroll = $('stageScroll');
  ['dragenter', 'dragover'].forEach((name) => {
    scroll.addEventListener(name, (event) => {
      event.preventDefault();
      scroll.classList.add('drag');
    });
  });
  ['dragleave', 'dragend', 'drop'].forEach((name) => {
    scroll.addEventListener(name, (event) => {
      event.preventDefault();
      scroll.classList.remove('drag');
    });
  });
  scroll.addEventListener('drop', (event) => {
    const file = event.dataTransfer && event.dataTransfer.files && event.dataTransfer.files[0];
    if (file) loadFile(file);
  });

  window.addEventListener('dragover', (event) => event.preventDefault());
  window.addEventListener('drop', (event) => event.preventDefault());
  window.addEventListener('paste', (event) => {
    const active = document.activeElement;
    if (active && (active.tagName === 'INPUT' || active.tagName === 'TEXTAREA')) return;
    const items = event.clipboardData ? event.clipboardData.items : [];
    for (const item of items) {
      if (item.type && item.type.startsWith('image/')) {
        const file = item.getAsFile();
        if (file) {
          event.preventDefault();
          loadFile(file);
        }
        break;
      }
    }
  });
}

// ---------------------------------------------------------------- loading

async function loadFile(file) {
  const looksLikeImage = file.type
    ? file.type.startsWith('image/')
    : /\.(jpe?g|png|webp|avif|bmp)$/i.test(file.name);
  if (!looksLikeImage) {
    setHintKey('status.wrongFile');
    return;
  }

  setHintKey('status.loading');
  let bitmap;
  try {
    bitmap = await createImageBitmap(file);
  } catch (err) {
    setHintKey('status.unreadableFormat');
    return;
  }

  const fileW = bitmap.width;
  const fileH = bitmap.height;
  const maxSide = 1600;
  const factor = Math.min(1, maxSide / Math.max(fileW, fileH));
  const cw = Math.max(1, Math.round(fileW * factor));
  const ch = Math.max(1, Math.round(fileH * factor));

  const canvas = document.createElement('canvas');
  canvas.width = cw;
  canvas.height = ch;
  const ctx = canvas.getContext('2d', { willReadFrequently: true });
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = 'high';
  ctx.drawImage(bitmap, 0, 0, cw, ch);
  if (bitmap.close) bitmap.close();

  resetForImage(canvas, fileW, fileH, file.name);
  updateStageText();
  setHintKey('status.loaded');

  try {
    const meta = await parseImageMetadata(file);
    meta.rows.unshift(['Maße', `${nf.format(fileW)} × ${nf.format(fileH)} px`]);
    meta.rows.unshift(['Datei', file.name]);
    if (file.size) meta.rows.push(['Dateigröße', `${fmt(file.size / 1024, 0)} KB`]);
    state.meta = meta;
    renderMetadata(meta);
    const auto = meta.candidates.find((candidate) => candidate.confidence === 'high');
    if (auto && !state.scale.umPerPx) applyScale(auto.umPerPx, auto.source, false);
  } catch (err) {
    state.meta = null;
    renderMetadata(null);
  }

  runAnalysis();
}

function loadDemo() {
  const canvas = createDemoImage();
  resetForImage(canvas, canvas.width, canvas.height, t('stage.demoName'));
  state.meta = null;
  renderMetadata(null);
  applyScale(0.45, '@demo', false);
  state.isDemo = true;
  updateStageText();
  setHintKey('status.demo');
  runAnalysis();
}

function resetForImage(canvas, fileW, fileH, name) {
  state.imageCanvas = canvas;
  state.imageCtx = canvas.getContext('2d', { willReadFrequently: true });
  state.fileW = fileW;
  state.fileH = fileH;
  state.fileName = name;
  state.meta = null;
  state.result = null;
  state.maskCanvas = null;
  state.cloudCanvas = null;
  state.selectedId = null;
  state.scale = { umPerPx: null, source: null };
  state.calib = { active: false, points: [] };
  state.params = { ...DEFAULTS };
  state.params.minDpx = Math.min(12, Math.max(3, fileW * 0.005));

  $('calibPanel').hidden = true;
  state.calibReadout = { key: null, vars: null };
  $('calibReadout').textContent = '';
  $('calibLength').value = '';
  $('stage').hidden = false;
  $('stage').width = canvas.width;
  $('stage').height = canvas.height;
  $('stage').style.cursor = '';
  $('emptyState').style.display = 'none';
  $('results').hidden = true;
  state.isDemo = false;
  $('stageName').textContent = name;
  $('stageMeta').textContent = `${nf.format(fileW)} × ${nf.format(fileH)} px`;
  $('stageDot').classList.add('on');
  $('metaBox').open = false;
  $('exportPng').disabled = false;
  $('exportCsv').disabled = true;
  $('tooltip').hidden = true;

  state.display.zoom = 1;
  $('zoom').value = '100';
  applyZoom();
  syncParamsToUi();
  updateScaleUi();
  drawStage();
}

function clearAll() {
  state.imageCanvas = null;
  state.imageCtx = null;
  state.fileW = 0;
  state.fileH = 0;
  state.fileName = '';
  state.meta = null;
  state.scale = { umPerPx: null, source: null };
  state.params = { ...DEFAULTS };
  state.result = null;
  state.maskCanvas = null;
  state.cloudCanvas = null;
  state.selectedId = null;
  state.calib = { active: false, points: [] };
  state.display.zoom = 1;
  state.isDemo = false;

  $('stage').hidden = true;
  $('stage').style.cursor = '';
  $('emptyState').style.display = '';
  $('results').hidden = true;
  $('stageName').textContent = t('stage.noImage');
  $('stageMeta').textContent = '–';
  $('stageDot').classList.remove('on');
  $('calibPanel').hidden = true;
  state.calibReadout = { key: null, vars: null };
  $('calibReadout').textContent = '';
  $('calibLength').value = '';
  $('zoom').value = '100';
  $('metaBox').open = false;
  $('tooltip').hidden = true;
  $('exportPng').disabled = true;
  $('exportCsv').disabled = true;

  applyZoom();
  syncParamsToUi();
  updateScaleUi();
  renderMetadata(null);
  setHintKey('stage.start');
  drawStage();
}

// ---------------------------------------------------------------- scale

function getFilePxPerAnalysisPx() {
  return state.fileW / state.imageCanvas.width;
}

function applyScale(umPerPx, source, rerun = true) {
  if (!(umPerPx > 0)) {
    state.scale = { umPerPx: null, source: null };
  } else {
    state.scale = { umPerPx, source: source || '@manual' };
  }
  updateScaleUi();
  if (rerun && state.imageCanvas) runAnalysis();
}

function updateScaleUi() {
  const value = state.scale.umPerPx;
  const unit = value ? 'µm' : 'px';
  document.querySelectorAll('.unit').forEach((node) => {
    node.textContent = unit;
  });

  $('scaleInput').value = value ? fmtInput(value) : '';
  $('scaleSource').textContent = value ? sourceLabel(state.scale.source) : t('scale.none');
  $('scaleSource').classList.toggle('is-set', !!value);
  $('scaleHelp').textContent = value
    ? t('scale.help.set', { value: fmt(value, 4) })
    : t('scale.help.none');
  setSizeInputs();
}

function sourceLabel(source) {
  if (source === '@manual' || source === 'manuell') return t('source.manual');
  if (source === '@demo' || source === 'Beispiel-Maßstab') return t('source.demoScale');
  if (source === '@drawn' || source === 'aus gezeichneter Strecke') return t('source.drawn');
  return i18n.source(source) || t('source.manual');
}

function setSizeInputs() {
  const factor = state.scale.umPerPx || 1;
  $('minSize').value = fmtInput(state.params.minDpx * factor);
  $('maxSize').value =
    state.params.maxDpx >= 99000 ? '' : fmtInput(state.params.maxDpx * factor);
}

function readSizeInputs() {
  const scale = state.scale.umPerPx;
  const toFilePx = (value) => (scale ? value / scale : value);
  const minValue = parseNumber($('minSize').value);
  const maxValue = parseNumber($('maxSize').value);

  if (minValue > 0) state.params.minDpx = toFilePx(minValue);
  if (maxValue > 0) state.params.maxDpx = toFilePx(maxValue);
  else state.params.maxDpx = 100000;
  if (state.params.maxDpx <= state.params.minDpx) state.params.maxDpx = 100000;

  setSizeInputs();
  schedule();
}

// ---------------------------------------------------------------- metadata

function renderMetadata(meta) {
  if (!meta) {
    $('metaCount').textContent = '';
    $('metaRows').innerHTML = `<p class="hint">${esc(t('meta.none'))}</p>`;
    $('scaleHints').innerHTML = '';
    return;
  }

  $('metaCount').textContent = meta.rows.length ? `(${meta.rows.length})` : '';
  $('metaRows').innerHTML = meta.rows.length
    ? meta.rows
        .map(
          (row) =>
            `<div class="meta-row"><span>${esc(i18n.label(row[0]))}</span><b>${esc(row[1])}</b></div>`
        )
        .join('')
    : `<p class="hint">${esc(t('status.noDetails'))}</p>`;

  let html = '';
  for (let i = 0; i < meta.candidates.length; i++) {
    const candidate = meta.candidates[i];
    const badge = candidate.confidence === 'high' ? t('status.autoScale') : t('status.checkScale');
    html += `<div class="scale-hint">
      <span>${esc(i18n.source(candidate.source))}<small>${fmt(candidate.umPerPx, 4)} µm/px · ${badge}</small></span>
      <button class="btn ghost small" type="button" data-scale="${i}">${esc(t('action.apply'))}</button>
    </div>`;
  }
  if (meta.magnification) {
    html += `<p class="hint">${esc(t('status.magnification', { value: meta.magnification }))}</p>`;
  }
  if (!meta.candidates.length) {
    html += `<p class="hint">${esc(t('status.noScaleCandidate'))}</p>`;
  } else if (meta.candidates.every((candidate) => candidate.confidence !== 'high')) {
    html += `<p class="hint">${esc(t('status.lowConfidence'))}</p>`;
  }
  $('scaleHints').innerHTML = html;
}

// ---------------------------------------------------------------- calibration

function startCalibration() {
  if (!state.imageCanvas) {
    setHintKey('status.noImage');
    return;
  }
  state.calib.active = true;
  state.calib.points = [];
  $('calibPanel').hidden = false;
  setCalibReadout('status.point1');
  $('stage').style.cursor = 'crosshair';
  $('stage').scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  setHintKey('status.scaleInstruction');
  drawStage();
}

function stopCalibration() {
  state.calib.active = false;
  state.calib.points = [];
  $('calibPanel').hidden = true;
  state.calibReadout = { key: null, vars: null };
  $('calibReadout').textContent = '';
  $('stage').style.cursor = '';
  drawStage();
}

function applyCalibration() {
  if (state.calib.points.length < 2) {
    setCalibReadout('status.needPoints');
    return;
  }
  const um = parseNumber($('calibLength').value);
  if (!(um > 0)) {
    setCalibReadout('status.needLength');
    return;
  }
  const [a, b] = state.calib.points;
  const analysisDistance = Math.hypot(b.x - a.x, b.y - a.y);
  const fileDistance = analysisDistance * getFilePxPerAnalysisPx();
  if (fileDistance < 1) {
    setCalibReadout('status.tooShort');
    return;
  }
  const umPerPx = um / fileDistance;
  stopCalibration();
  applyScale(umPerPx, '@drawn');
}

function handleCalibrationPoint(point) {
  if (state.calib.points.length >= 2) state.calib.points = [];
  state.calib.points.push(point);
  drawStage();

  if (state.calib.points.length === 1) {
    setCalibReadout('status.point1Set');
  } else {
    const [a, b] = state.calib.points;
    const distance = Math.hypot(b.x - a.x, b.y - a.y);
    setCalibReadout('status.distance', { value: fmt(distance, 1) });
    $('calibLength').focus();
  }
}

// ---------------------------------------------------------------- analysis

function schedule() {
  clearTimeout(state.timer);
  state.timer = setTimeout(runAnalysis, 140);
}

function runAnalysis() {
  if (!state.imageCanvas) return;
  hideTooltip();

  const canvas = state.imageCanvas;
  const aw = canvas.width;
  const ah = canvas.height;
  let imageData;
  try {
    imageData = state.imageCtx.getImageData(0, 0, aw, ah);
  } catch (err) {
    setHintKey('status.analysisError');
    return;
  }

  const filePerAnalysis = getFilePxPerAnalysisPx();
  const result = analyzeImageData(imageData, {
    polarity: state.params.polarity,
    thresholdOffset: state.params.thresholdOffset,
    flatten: state.params.flatten,
    split: state.params.split,
    excludeBorder: state.params.excludeBorder,
    minD: state.params.minDpx / filePerAnalysis,
    maxD: state.params.maxDpx / filePerAnalysis,
    minRound: state.params.minRound,
    minSolidity: 0.78,
  });

  if (result.error) {
    state.result = null;
    state.maskCanvas = null;
    state.cloudCanvas = null;
    $('results').hidden = true;
    $('exportCsv').disabled = true;
    drawStage();
    setHintKey(
      /Zu wenig Kontrast/i.test(result.error) ? 'status.lowContrast' : 'status.analysisError'
    );
    return;
  }

  const umPerAnalysisPx = state.scale.umPerPx ? state.scale.umPerPx * filePerAnalysis : null;
  const cloud = cloudStats(result.blobs, aw, ah);
  result.blobs.forEach((blob, index) => {
    blob.group = cloud.groupOf[index] || 0;
  });
  result.umPerAnalysisPx = umPerAnalysisPx;
  result.cloud = cloud;
  result.uniformity = computeUniformity(result.blobs, aw, ah);

  state.result = result;
  state.maskCanvas = buildMaskCanvas(result.mask, aw, ah);
  state.cloudCanvas = buildCloudCanvas(cloud.density);
  if (state.selectedId != null && !result.blobs.some((blob) => blob.id === state.selectedId)) {
    state.selectedId = null;
  }

  renderStats(result, aw, ah);
  $('results').hidden = false;
  $('exportCsv').disabled = result.blobs.length === 0;
  $('exportPng').disabled = false;
  drawStage();

  const unit = umPerAnalysisPx ? 'µm' : 'px';
  const splitText = result.splitCount
    ? t('status.split', { n: nf.format(result.splitCount) })
    : '';
  setHintKey('status.analyzing', {
    n: nf.format(result.blobs.length),
    threshold: Math.round(result.threshold),
    polarity: t(result.polarity === 'dark' ? 'status.polarity.dark' : 'status.polarity.bright'),
    unit,
    split: splitText,
  });
}

function computeUniformity(blobs, aw, ah) {
  if (!blobs.length) return 0;
  const cells = 8;
  const sums = new Float64Array(cells * cells);
  for (const blob of blobs) {
    const gx = Math.min(cells - 1, Math.max(0, Math.floor((blob.cx / aw) * cells)));
    const gy = Math.min(cells - 1, Math.max(0, Math.floor((blob.cy / ah) * cells)));
    sums[gy * cells + gx] += blob.area;
  }
  const tileArea = (aw / cells) * (ah / cells);
  const cover = [];
  let mean = 0;
  for (const sum of sums) {
    const value = (sum / tileArea) * 100;
    cover.push(value);
    mean += value;
  }
  mean /= cover.length;
  let variance = 0;
  for (const value of cover) variance += (value - mean) * (value - mean);
  return Math.sqrt(variance / cover.length);
}

// ---------------------------------------------------------------- results view

function renderStats(result, aw, ah) {
  const unit = result.umPerAnalysisPx ? 'µm' : 'px';
  const factor = result.umPerAnalysisPx || 1;
  const values = result.blobs
    .map((blob) => blob.dEq * factor)
    .sort((a, b) => a - b);

  const count = values.length;
  const mean = count ? values.reduce((sum, value) => sum + value, 0) / count : 0;
  const medianValue = percentile(values, 0.5);
  const d10 = percentile(values, 0.1);
  const d90 = percentile(values, 0.9);
  let covered = 0;
  if (result.mask) {
    for (let i = 0; i < result.mask.length; i++) covered += result.mask[i];
  }
  const coverage = (covered / (aw * ah)) * 100;

  $('mCount').textContent = nf.format(count);
  $('mMean').innerHTML = `${fmtSize(mean, unit)} <em>${unit}</em>`;
  $('mMedian').innerHTML = `${fmtSize(medianValue, unit)} <em>${unit}</em>`;
  $('mD10').innerHTML = `${fmtSize(d10, unit)} <em>${unit}</em>`;
  $('mD90').innerHTML = `${fmtSize(d90, unit)} <em>${unit}</em>`;
  $('mCover').innerHTML = `${fmt(coverage, 1)} <em>%</em>`;
  $('histUnit').textContent = unit;

  renderHistogram(values, unit, count);
  renderCloud(result, unit, factor);
  renderTable(result, unit, factor);
  updateTableSelection();
}

function renderHistogram(values, unit, count) {
  const host = $('histogram');
  if (!values.length) {
    host.innerHTML = `<p class="hint">${esc(t('status.analysis.empty'))}</p>`;
    $('histNote').textContent = '';
    return;
  }

  const bins = 14;
  const min = values[0];
  const max = values[values.length - 1];
  const span = max - min || 1;
  const counts = new Array(bins).fill(0);
  for (const value of values) {
    let index = Math.floor(((value - min) / span) * bins);
    if (index >= bins) index = bins - 1;
    if (index < 0) index = 0;
    counts[index]++;
  }
  const peak = Math.max(...counts);

  host.innerHTML = counts
    .map((binCount, index) => {
      const from = min + (span * index) / bins;
      const to = min + (span * (index + 1)) / bins;
      const height = binCount ? Math.max(4, (binCount / peak) * 100) : 1;
      return `<div class="hist-bar" style="height:${height}%" title="${fmt(from, 1)}–${fmt(
        to,
        1
      )} ${unit}: ${binCount}"></div>`;
    })
    .join('');

  $('histNote').textContent = t('hist.note', {
    n: nf.format(count),
    median: fmtSize(percentile(values, 0.5), unit),
    unit,
    class: fmt(span / bins, 2),
  });
}

function renderCloud(result, unit, factor) {
  const cloud = result.cloud;
  const count = result.blobs.length;
  const tag = $('cloudTag');
  let label = t('cloud.tag.few');
  let className = 'tag';
  if (count >= 8 && cloud) {
    if (cloud.clarkEvans < 0.95) {
      label = t('cloud.tag.clustered');
      className = 'tag warm';
    } else if (cloud.clarkEvans < 1.1) {
      label = t('cloud.tag.random');
      className = 'tag';
    } else {
      label = t('cloud.tag.uniform');
      className = 'tag cool';
    }
  }
  tag.textContent = label;
  tag.className = className;

  $('cR').textContent = cloud && count >= 3 ? fmt(cloud.clarkEvans, 2) : '–';
  $('cClusters').textContent = cloud ? nf.format(cloud.clusterCount) : '–';
  $('cShare').innerHTML =
    cloud && cloud.clusteredShare
      ? `${fmt(cloud.largestShare * 100, 0)} <em>%</em>`
      : '–';
  $('cUniform').innerHTML = `${fmt(result.uniformity, 1)} <em>%</em>`;

  const parts = [];
  if (cloud && count >= 3) {
    parts.push(
      t('status.cloud.mean', { value: fmtSize(cloud.meanNN * factor, unit), unit })
    );
  }
  parts.push(t('status.cloud.rule'));
  parts.push(t('status.cloud.spread'));
  if (cloud && cloud.clusterCount) {
    parts.push(
      t('status.cloud.clusters', {
        groups: nf.format(cloud.clusterCount),
        n: nf.format(cloud.largestClusterSize),
      })
    );
  }
  $('cloudNote').textContent = parts.join(' ');
}

function renderTable(result, unit, factor) {
  const sorted = result.blobs.slice().sort((a, b) => b.dEq - a.dEq);
  const shown = sorted.slice(0, 300);
  $('blobBody').innerHTML = shown
    .map(
      (blob) =>
        `<tr data-id="${blob.id}">
          <td>${blob.id}</td>
          <td>${blob.estimated ? '≈ ' : ''}${fmtSize(blob.dEq * factor, unit)} ${unit}</td>
          <td>${fmt(blob.area * factor * factor, 0)} ${unit}²</td>
          <td>${blob.estimated ? '–' : fmt(blob.roundness, 2)}</td>
          <td>${blob.group || '–'}</td>
        </tr>`
    )
    .join('');
  $('tableNote').textContent =
    sorted.length > 300
      ? t('table.limited', { n: nf.format(sorted.length) })
      : t('table.rows', { n: nf.format(sorted.length) });
}

function updateTableSelection() {
  const rows = document.querySelectorAll('#blobBody tr');
  rows.forEach((row) => {
    row.classList.toggle('selected', Number(row.dataset.id) === state.selectedId);
  });
}

// ---------------------------------------------------------------- stage drawing

function drawStage() {
  const canvas = $('stage');
  if (!state.imageCanvas) return;
  const ctx = canvas.getContext('2d');
  const aw = canvas.width;
  const ah = canvas.height;

  ctx.clearRect(0, 0, aw, ah);
  ctx.drawImage(state.imageCanvas, 0, 0);

  const result = state.result;
  if (result && result.mask && state.display.showMask && state.maskCanvas) {
    ctx.drawImage(state.maskCanvas, 0, 0);
  }
  if (result && result.cloud && state.display.showCloud && state.cloudCanvas) {
    ctx.save();
    ctx.globalAlpha = 0.62;
    ctx.drawImage(state.cloudCanvas, 0, 0, aw, ah);
    ctx.restore();
  }

  if (result) {
    ctx.lineWidth = 1.2;
    for (const blob of result.blobs) {
      ctx.beginPath();
      ctx.arc(blob.cx, blob.cy, Math.max(2, blob.dEq / 2), 0, Math.PI * 2);
      ctx.strokeStyle =
        blob.id === state.selectedId ? 'rgba(255, 240, 200, 0.98)' : 'rgba(255, 178, 72, 0.85)';
      ctx.stroke();
    }

    if (state.display.showIds && result.blobs.length <= 200) {
      ctx.save();
      ctx.font = '500 9px ui-monospace, monospace';
      ctx.textAlign = 'center';
      ctx.fillStyle = 'rgba(255, 246, 226, 0.92)';
      for (const blob of result.blobs) {
        ctx.fillText(String(blob.id), blob.cx, blob.cy + 3);
      }
      ctx.restore();
    }

    const selected = result.blobs.find((blob) => blob.id === state.selectedId);
    if (selected) {
      const unit = result.umPerAnalysisPx ? 'µm' : 'px';
      const factor = result.umPerAnalysisPx || 1;
      const text = t('status.selected', {
        id: selected.id,
        diameter: fmtSize(selected.dEq * factor, unit),
        unit,
      });
      ctx.save();
      ctx.beginPath();
      ctx.arc(selected.cx, selected.cy, Math.max(3, selected.dEq / 2), 0, Math.PI * 2);
      ctx.fillStyle = 'rgba(255, 196, 120, 0.22)';
      ctx.fill();
      ctx.lineWidth = 2.2;
      ctx.strokeStyle = 'rgba(255, 240, 200, 0.98)';
      ctx.stroke();
      ctx.font = '600 12px ui-monospace, monospace';
      const width = ctx.measureText(text).width;
      const left = Math.max(4, Math.min(aw - width - 18, selected.cx - width / 2 - 7));
      const top = Math.max(4, selected.cy - selected.dEq / 2 - 30);
      ctx.fillStyle = 'rgba(12, 17, 15, 0.88)';
      ctx.fillRect(left, top, width + 14, 20);
      ctx.fillStyle = '#ffe9c8';
      ctx.fillText(text, left + 7, top + 14);
      ctx.restore();
    }
  }

  if (state.calib.points.length) {
    const points = state.calib.points;
    ctx.save();
    ctx.strokeStyle = 'rgba(125, 236, 255, 0.95)';
    ctx.fillStyle = 'rgba(125, 236, 255, 0.95)';
    ctx.lineWidth = 2;
    for (const point of points) {
      ctx.beginPath();
      ctx.arc(point.x, point.y, 5, 0, Math.PI * 2);
      ctx.fill();
    }
    if (points.length === 2) {
      ctx.beginPath();
      ctx.moveTo(points[0].x, points[0].y);
      ctx.lineTo(points[1].x, points[1].y);
      ctx.stroke();
      const mx = (points[0].x + points[1].x) / 2;
      const my = (points[0].y + points[1].y) / 2;
      const distance = Math.hypot(points[1].x - points[0].x, points[1].y - points[0].y);
      const label = `${fmt(distance, 0)} px`;
      ctx.font = '600 12px ui-monospace, monospace';
      const width = ctx.measureText(label).width;
      ctx.fillStyle = 'rgba(8, 14, 16, 0.85)';
      ctx.fillRect(mx - width / 2 - 6, my - 24, width + 12, 18);
      ctx.fillStyle = 'rgba(190, 246, 255, 1)';
      ctx.fillText(label, mx - width / 2, my - 10);
    }
    ctx.restore();
  }
}

function buildMaskCanvas(mask, aw, ah) {
  const canvas = document.createElement('canvas');
  canvas.width = aw;
  canvas.height = ah;
  const ctx = canvas.getContext('2d');
  const image = ctx.createImageData(aw, ah);
  const data = image.data;

  for (let y = 0, i = 0; y < ah; y++) {
    for (let x = 0; x < aw; x++, i++) {
      if (!mask[i]) continue;
      const edge =
        x === 0 ||
        y === 0 ||
        x === aw - 1 ||
        y === ah - 1 ||
        !mask[i - 1] ||
        !mask[i + 1] ||
        !mask[i - aw] ||
        !mask[i + aw];
      const p = i * 4;
      data[p] = 255;
      data[p + 1] = 186;
      data[p + 2] = 76;
      data[p + 3] = edge ? 205 : 92;
    }
  }
  ctx.putImageData(image, 0, 0);
  return canvas;
}

function buildCloudCanvas(density) {
  if (!density) return null;
  const { gw, gh, data } = density;
  const canvas = document.createElement('canvas');
  canvas.width = gw;
  canvas.height = gh;
  const ctx = canvas.getContext('2d');
  const image = ctx.createImageData(gw, gh);
  const out = image.data;

  for (let i = 0; i < data.length; i++) {
    const value = data[i];
    if (value <= 0.015) continue;
    const t = Math.pow(value, 0.72);
    const p = i * 4;
    out[p] = Math.round(112 - 54 * t);
    out[p + 1] = Math.round(192 - 52 * t);
    out[p + 2] = Math.round(230 - 15 * t);
    out[p + 3] = Math.round(200 * t);
  }
  ctx.putImageData(image, 0, 0);
  return canvas;
}

// ---------------------------------------------------------------- interaction

function toImagePoint(event) {
  const canvas = $('stage');
  const rect = canvas.getBoundingClientRect();
  return {
    x: (event.clientX - rect.left) * (canvas.width / rect.width),
    y: (event.clientY - rect.top) * (canvas.height / rect.height),
  };
}

function onStageClick(event) {
  if (!state.imageCanvas) return;
  const point = toImagePoint(event);
  if (state.calib.active) {
    handleCalibrationPoint(point);
    return;
  }
  const blob = blobAt(point.x, point.y);
  state.selectedId = blob ? blob.id : null;
  drawStage();
  updateTableSelection();
}

function onStageMove(event) {
  if (!state.result || state.calib.active) {
    hideTooltip();
    return;
  }
  const point = toImagePoint(event);
  const blob = blobAt(point.x, point.y);
  if (!blob) {
    hideTooltip();
    return;
  }
  const tip = $('tooltip');
  const rect = $('stage').getBoundingClientRect();
  const unit = state.result.umPerAnalysisPx ? 'µm' : 'px';
  const factor = state.result.umPerAnalysisPx || 1;
  tip.innerHTML = `<b>${esc(t('status.selected', { id: blob.id, diameter: fmtSize(blob.dEq * factor, unit), unit }))}</b>${blob.estimated ? esc(t('status.estimated')) : ''}<br>
    ${esc(t('status.area', { area: fmt(blob.area * factor * factor, 0), unit, roundness: blob.estimated ? '–' : fmt(blob.roundness, 2) }))}`;
  tip.hidden = false;
  tip.style.left = `${event.clientX - rect.left}px`;
  tip.style.top = `${event.clientY - rect.top - 10}px`;
}

function hideTooltip() {
  $('tooltip').hidden = true;
}

function blobAt(x, y) {
  const result = state.result;
  if (!result) return null;
  let best = null;
  let bestDistance = Infinity;
  for (const blob of result.blobs) {
    const distance = Math.hypot(blob.cx - x, blob.cy - y);
    if (distance < Math.max(4, blob.dEq / 2 + 1) && distance < bestDistance) {
      best = blob;
      bestDistance = distance;
    }
  }
  return best;
}

function onTableClick(event) {
  const row = event.target.closest('tr[data-id]');
  if (!row) return;
  const id = Number(row.dataset.id);
  state.selectedId = state.selectedId === id ? null : id;
  drawStage();
  updateTableSelection();
}

function applyZoom() {
  const percent = Number($('zoom').value);
  state.display.zoom = percent / 100;
  $('zoomVal').textContent = `${percent} %`;
  $('stageInner').style.width = `${percent}%`;
}

// ---------------------------------------------------------------- exports

function exportPng() {
  if (!state.imageCanvas) return;
  drawStage();
  $('stage').toBlob((blob) => {
    if (blob) download(blob, `${baseName()}_${language() === 'en' ? 'measurement' : 'messung'}.png`);
  }, 'image/png');
}

function exportCsv() {
  const result = state.result;
  if (!result || !result.blobs.length) {
    setHintKey('status.noExport');
    return;
  }
  const unit = result.umPerAnalysisPx ? 'µm' : 'px';
  const factor = result.umPerAnalysisPx || 1;
  const lines = [t('csv.header')];
  for (const blob of result.blobs) {
    lines.push(
      [
        blob.id,
        decimal(blob.cx * factor),
        decimal(blob.cy * factor),
        decimal(blob.dEq * factor),
        decimal(blob.area * factor * factor),
        blob.estimated ? '' : decimal(blob.roundness),
        blob.estimated ? '' : decimal(blob.solidity),
        blob.group || 0,
        blob.estimated ? 1 : 0,
        unit,
      ].join(';')
    );
  }
  const csv = new Blob(['\uFEFF' + lines.join('\r\n')], { type: 'text/csv;charset=utf-8' });
  download(csv, `${baseName()}_${language() === 'en' ? 'measurements' : 'messwerte'}.csv`);
}

async function download(blob, name) {
  if (tauri) {
    try {
      const bytes = Array.from(new Uint8Array(await blob.arrayBuffer()));
      const path = await tauri.invoke('save_file', { name, bytes });
      if (path) setHintKey('status.saved', { path });
    } catch (err) {
      setHintKey('status.saveError', { error: cleanError(err) });
    }
    return;
  }

  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
}

function baseName() {
  const fallback = language() === 'en' ? 'measurement' : 'messung';
  const raw = (state.fileName || fallback).replace(/\.[^.]+$/, '');
  return raw.replace(/[^a-zA-Z0-9äöüÄÖÜß._-]+/g, '_').slice(0, 60) || fallback;
}

// ---------------------------------------------------------------- desktop app

async function initDesktop() {
  if (!tauri) return;

  document.body.classList.add('tauri');
  $('appCard').hidden = false;
  const downloadLink = document.querySelector('.app-link');
  if (downloadLink) downloadLink.hidden = true;

  try {
    const info = await tauri.invoke('app_info');
    $('appVersion').textContent = `v${info.version}`;
    setAppStatus('app.status');
  } catch {
    setAppStatus('app.windows');
  }

  window.setTimeout(() => checkForUpdates(false), 900);
}

async function checkForUpdates(manual) {
  if (!tauri) return;
  const status = $('appStatus');
  const button = $('updateCheck');

  if (manual) {
    setAppStatus('update.searching');
    button.disabled = true;
  }

  try {
    const update = await tauri.invoke('check_update');
    if (update) {
      pendingUpdate = update;
      setUpdateText('update.available', { version: update.version });
      $('updateBanner').hidden = false;
      setAppStatus('update.available.short', { version: update.version });
    } else {
      setAppStatus(manual ? 'update.latest' : 'update.current');
    }
  } catch (err) {
    if (manual) {
      state.appStatus = { key: null, vars: null };
      status.textContent = cleanError(err);
    }
  } finally {
    if (manual) button.disabled = false;
  }
}

async function installUpdate() {
  if (!tauri || !pendingUpdate) return;
  const button = $('updateInstall');
  button.disabled = true;
  button.textContent = t('update.loading');
  setUpdateText('update.downloading');

  try {
    await tauri.invoke('install_update', { url: pendingUpdate.url });
    button.disabled = false;
    button.textContent = t('update.install');
  } catch (err) {
    button.disabled = false;
    button.textContent = t('update.install');
    state.updateText = { key: null, vars: null };
    $('updateText').textContent = cleanError(err);
  }
}

function cleanError(err) {
  if (typeof err === 'string') return err;
  if (err && typeof err.message === 'string') return err.message;
  return t('status.errorFallback');
}

// ---------------------------------------------------------------- UI helpers

function syncParamsToUi() {
  $('polarity').value = state.params.polarity;
  $('threshold').value = String(state.params.thresholdOffset);
  $('thresholdVal').textContent =
    (state.params.thresholdOffset > 0 ? '+' : '') + state.params.thresholdOffset;
  $('minRound').value = String(state.params.minRound);
  $('roundVal').textContent = fmt(state.params.minRound, 2);
  $('split').checked = state.params.split;
  $('flatten').checked = state.params.flatten;
  $('excludeBorder').checked = state.params.excludeBorder;
  $('showMask').checked = state.display.showMask;
  $('showCloud').checked = state.display.showCloud;
  $('showIds').checked = state.display.showIds;
  setSizeInputs();
}

function resetParams() {
  state.params = { ...DEFAULTS };
  if (state.fileW) state.params.minDpx = Math.min(12, Math.max(3, state.fileW * 0.005));
  syncParamsToUi();
  schedule();
}

function fmt(value, digits = 1) {
  if (!isFinite(value)) return '–';
  const key = Math.max(0, Math.min(6, digits));
  if (!formatters.has(key)) {
    formatters.set(
      key,
      new Intl.NumberFormat(language() === 'en' ? 'en-US' : 'de-DE', {
        maximumFractionDigits: key,
      })
    );
  }
  return formatters.get(key).format(value);
}

function fmtSize(value, unit) {
  if (!isFinite(value)) return '–';
  if (unit === 'µm') return fmt(value, value < 10 ? 2 : 1);
  return fmt(value, value < 10 ? 1 : 0);
}

function fmtInput(value) {
  if (!isFinite(value)) return '';
  const text = String(Number(value.toFixed(4)));
  return language() === 'en' ? text : text.replace('.', ',');
}

function parseNumber(value) {
  if (value === null || value === undefined) return NaN;
  const text = String(value).trim().replace(/\s/g, '').replace(',', '.');
  if (!text) return NaN;
  return Number(text);
}

function decimal(value) {
  const text = String(Number(value.toFixed(3)));
  return language() === 'en' ? text : text.replace('.', ',');
}

function percentile(sorted, fraction) {
  if (!sorted.length) return 0;
  const position = (sorted.length - 1) * fraction;
  const lower = Math.floor(position);
  const upper = Math.ceil(position);
  if (lower === upper) return sorted[lower];
  return sorted[lower] + (sorted[upper] - sorted[lower]) * (position - lower);
}

function esc(value) {
  return String(value).replace(/[&<>"']/g, (character) => {
    if (character === '&') return '&amp;';
    if (character === '<') return '&lt;';
    if (character === '>') return '&gt;';
    if (character === '"') return '&quot;';
    return '&#39;';
  });
}
