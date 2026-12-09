// Finds round objects in a microscope image and measures them.
// All sizes are in pixels of the analysed image.

export function analyzeImageData(imageData, options = {}) {
  const w = imageData.width;
  const h = imageData.height;
  const n = w * h;
  const src = imageData.data;

  const gray = new Float32Array(n);
  for (let i = 0, p = 0; i < n; i++, p += 4) {
    gray[i] = 0.299 * src[p] + 0.587 * src[p + 1] + 0.114 * src[p + 2];
  }

  let field = gray;
  if (options.flatten !== false) {
    const radius = Math.max(5, Math.round(Math.min(w, h) / 10));
    const background = boxBlur(gray, w, h, radius);
    let mean = 0;
    for (let i = 0; i < n; i++) mean += gray[i];
    mean /= n;
    field = new Float32Array(n);
    for (let i = 0; i < n; i++) field[i] = gray[i] - background[i] + mean;
  }

  const hist = new Uint32Array(256);
  let min = Infinity;
  let max = -Infinity;
  for (let i = 0; i < n; i++) {
    const value = field[i];
    if (value < min) min = value;
    if (value > max) max = value;
    const bin = value <= 0 ? 0 : value >= 255 ? 255 : value | 0;
    hist[bin]++;
  }
  if (max - min < 5) {
    return emptyResult(w, h, 'Zu wenig Kontrast. Bitte ein anderes Bild oder eine andere Schwelle probieren.');
  }

  const threshold = otsu(hist, n);
  let darkPixels = 0;
  for (let i = 0; i <= threshold; i++) darkPixels += hist[i];
  const polarity =
    !options.polarity || options.polarity === 'auto'
      ? darkPixels <= n / 2
        ? 'dark'
        : 'bright'
      : options.polarity;

  const offset = Number(options.thresholdOffset) || 0;
  // Otsu threshold is a histogram bin. The dark class is bin 0..threshold.
  const mask = new Uint8Array(n);
  if (polarity === 'dark') {
    const limit = threshold + 1 + offset;
    for (let i = 0; i < n; i++) if (field[i] < limit) mask[i] = 1;
  } else {
    const limit = threshold - offset;
    for (let i = 0; i < n; i++) if (field[i] > limit) mask[i] = 1;
  }

  // Bright highlights inside a droplet make a ring. Fill the inside.
  fillHoles(mask, w, h);

  // 8-connected components.
  const labels = new Int32Array(n);
  const stack = new Int32Array(n);
  const comps = [];
  for (let i = 0; i < n; i++) {
    if (!mask[i] || labels[i]) continue;
    const id = comps.length + 1;
    let top = 0;
    stack[top++] = i;
    labels[i] = id;
    let area = 0;
    let sumX = 0;
    let sumY = 0;
    let minX = w;
    let minY = h;
    let maxX = -1;
    let maxY = -1;
    let border = false;

    while (top > 0) {
      const p = stack[--top];
      const x = p % w;
      const y = (p / w) | 0;
      area++;
      sumX += x;
      sumY += y;
      if (x < minX) minX = x;
      if (x > maxX) maxX = x;
      if (y < minY) minY = y;
      if (y > maxY) maxY = y;
      if (x === 0 || y === 0 || x === w - 1 || y === h - 1) border = true;

      for (let dy = -1; dy <= 1; dy++) {
        const yy = y + dy;
        if (yy < 0 || yy >= h) continue;
        const row = yy * w;
        for (let dx = -1; dx <= 1; dx++) {
          if (dx === 0 && dy === 0) continue;
          const xx = x + dx;
          if (xx < 0 || xx >= w) continue;
          const q = row + xx;
          if (mask[q] && labels[q] === 0) {
            labels[q] = id;
            stack[top++] = q;
          }
        }
      }
    }

    comps.push({ id, area, sumX, sumY, minX, minY, maxX, maxY, border });
  }

  // Measure every plausible component.
  const measured = [];
  for (const comp of comps) {
    if (comp.area < 4) continue;
    if (comp.area > n * 0.55) continue; // likely the background
    measured.push(measureGlobal(labels, w, h, comp));
  }
  const medianArea = median(measured.map((comp) => comp.area));

  // Split touching droplets before filtering.
  const pieces = [];
  let splitCount = 0;
  for (const comp of measured) {
    const shouldTry =
      options.split !== false &&
      comp.area >= 12 &&
      comp.bw >= 5 &&
      comp.bh >= 5 &&
      (comp.area > medianArea * 1.9 || comp.roundness < 0.78);
    if (shouldTry) {
      const parts = splitComponent(labels, w, h, comp);
      if (parts && parts.length >= 2) {
        pieces.push(...parts);
        splitCount++;
        continue;
      }
    }
    pieces.push(comp);
  }

  const minD = Number(options.minD) || 0;
  const maxD = Number(options.maxD) || Infinity;
  const minRound = options.minRound !== undefined ? Number(options.minRound) : 0.5;
  const minSolidity = options.minSolidity !== undefined ? Number(options.minSolidity) : 0.78;
  const excludeBorder = options.excludeBorder !== false;

  const blobs = [];
  const counts = { tooSmall: 0, tooBig: 0, notRound: 0, border: 0 };
  for (const piece of pieces) {
    if (piece.dEq < minD) {
      counts.tooSmall++;
      continue;
    }
    if (piece.dEq > maxD) {
      counts.tooBig++;
      continue;
    }
    if (!piece.estimated && (piece.roundness < minRound || piece.solidity < minSolidity)) {
      counts.notRound++;
      continue;
    }
    if (excludeBorder && piece.border) {
      counts.border++;
      continue;
    }
    blobs.push({
      id: blobs.length + 1,
      cx: piece.cx,
      cy: piece.cy,
      area: piece.area,
      dEq: piece.dEq,
      roundness: piece.roundness,
      solidity: piece.solidity,
      border: piece.border,
      estimated: piece.estimated === true,
      group: 0,
    });
  }

  return {
    w,
    h,
    blobs,
    mask,
    threshold,
    polarity,
    splitCount,
    counts,
    measuredCount: measured.length,
    error: null,
  };
}

// ---------------------------------------------------------------- measurement

function measureGlobal(labels, w, h, comp) {
  const { id, area, minX, minY, maxX, maxY } = comp;
  const points = [];

  for (let y = minY; y <= maxY; y++) {
    const row = y * w;
    for (let x = minX; x <= maxX; x++) {
      const p = row + x;
      if (labels[p] !== id) continue;
      const edge =
        x === 0 ||
        labels[p - 1] !== id ||
        x === w - 1 ||
        labels[p + 1] !== id ||
        y === 0 ||
        labels[p - w] !== id ||
        y === h - 1 ||
        labels[p + w] !== id;
      if (edge && points.length < 6000) points.push([x, y]);
    }
  }

  const cx = comp.sumX / area;
  const cy = comp.sumY / area;
  const metrics = finishMetrics({
    area,
    cx,
    cy,
    minX,
    minY,
    maxX,
    maxY,
    border: comp.border,
    points,
  });
  metrics.id = comp.id;
  return metrics;
}

function finishMetrics(data) {
  const { area, cx, cy, points } = data;
  const width = data.maxX - data.minX + 1;
  const height = data.maxY - data.minY + 1;

  let maxR2 = 0;
  for (const point of points) {
    const dx = point[0] - cx;
    const dy = point[1] - cy;
    const r2 = dx * dx + dy * dy;
    if (r2 > maxR2) maxR2 = r2;
  }
  const feret = Math.max(1, 2 * Math.sqrt(maxR2));
  const roundness = Math.max(0, Math.min(1, (4 * area) / (Math.PI * feret * feret)));

  const hull = Math.max(area, convexHullArea(points));
  const solidity = Math.max(0, Math.min(1, area / hull));

  return {
    area,
    cx,
    cy,
    minX: data.minX,
    minY: data.minY,
    maxX: data.maxX,
    maxY: data.maxY,
    bw: width,
    bh: height,
    border: data.border,
    roundness,
    solidity,
    dEq: 2 * Math.sqrt(area / Math.PI),
  };
}

function splitComponent(labels, w, h, comp) {
  const { id, minX, minY, maxX, maxY } = comp;
  const bw = maxX - minX + 1;
  const bh = maxY - minY + 1;
  if (bw * bh > 2500000) return null;
  const size = bw * bh;

  const local = new Uint8Array(size);
  for (let y = 0; y < bh; y++) {
    const srcRow = (minY + y) * w + minX;
    const dstRow = y * bw;
    for (let x = 0; x < bw; x++) {
      if (labels[srcRow + x] === id) local[dstRow + x] = 1;
    }
  }

  // Chamfer distance transform inside the component.
  const INF = 1e9;
  const dist = new Float32Array(size);
  for (let i = 0; i < size; i++) dist[i] = local[i] ? INF : 0;
  const D1 = 1;
  const D2 = Math.SQRT2;

  for (let y = 0; y < bh; y++) {
    for (let x = 0; x < bw; x++) {
      const i = y * bw + x;
      if (!local[i]) continue;
      let d = dist[i];
      if (x > 0 && dist[i - 1] + D1 < d) d = dist[i - 1] + D1;
      if (y > 0) {
        if (dist[i - bw] + D1 < d) d = dist[i - bw] + D1;
        if (x > 0 && dist[i - bw - 1] + D2 < d) d = dist[i - bw - 1] + D2;
        if (x < bw - 1 && dist[i - bw + 1] + D2 < d) d = dist[i - bw + 1] + D2;
      }
      dist[i] = d;
    }
  }
  for (let y = bh - 1; y >= 0; y--) {
    for (let x = bw - 1; x >= 0; x--) {
      const i = y * bw + x;
      if (!local[i]) continue;
      let d = dist[i];
      if (x < bw - 1 && dist[i + 1] + D1 < d) d = dist[i + 1] + D1;
      if (y < bh - 1) {
        if (dist[i + bw] + D1 < d) d = dist[i + bw] + D1;
        if (x < bw - 1 && dist[i + bw + 1] + D2 < d) d = dist[i + bw + 1] + D2;
        if (x > 0 && dist[i + bw - 1] + D2 < d) d = dist[i + bw - 1] + D2;
      }
      dist[i] = d;
    }
  }

  let maxDist = 0;
  for (let i = 0; i < size; i++) if (dist[i] > maxDist) maxDist = dist[i];
  if (maxDist < 3) return null;

  const minPeak = Math.max(2.2, maxDist * 0.2);

  // Find local maxima, then merge flat plateaus into one peak.
  const peakAt = new Int32Array(size).fill(-1);
  const peaks = [];
  for (let y = 0; y < bh; y++) {
    for (let x = 0; x < bw; x++) {
      const i = y * bw + x;
      if (!local[i]) continue;
      const d = dist[i];
      if (d < minPeak) continue;
      let isPeak = true;
      for (let dy = -1; dy <= 1 && isPeak; dy++) {
        const yy = y + dy;
        if (yy < 0 || yy >= bh) continue;
        for (let dx = -1; dx <= 1; dx++) {
          if (dx === 0 && dy === 0) continue;
          const xx = x + dx;
          if (xx < 0 || xx >= bw) continue;
          if (dist[yy * bw + xx] > d + 0.01) {
            isPeak = false;
            break;
          }
        }
      }
      if (isPeak) {
        peakAt[i] = peaks.length;
        peaks.push({ x, y, d });
      }
    }
  }

  const used = new Uint8Array(peaks.length);
  const plateaus = [];
  for (let start = 0; start < peaks.length; start++) {
    if (used[start]) continue;
    const todo = [start];
    used[start] = 1;
    let sumX = 0;
    let sumY = 0;
    let best = 0;
    let members = 0;
    while (todo.length) {
      const index = todo.pop();
      const peak = peaks[index];
      sumX += peak.x;
      sumY += peak.y;
      members++;
      if (peak.d > best) best = peak.d;
      for (let dy = -1; dy <= 1; dy++) {
        const yy = peak.y + dy;
        if (yy < 0 || yy >= bh) continue;
        for (let dx = -1; dx <= 1; dx++) {
          const xx = peak.x + dx;
          if (xx < 0 || xx >= bw) continue;
          const other = peakAt[yy * bw + xx];
          if (other >= 0 && !used[other] && Math.abs(peaks[other].d - peak.d) < 0.75) {
            used[other] = 1;
            todo.push(other);
          }
        }
      }
    }
    plateaus.push({ x: sumX / members, y: sumY / members, d: best });
  }

  plateaus.sort((a, b) => b.d - a.d);
  const keep = [];
  for (const peak of plateaus) {
    let ok = true;
    for (const other of keep) {
      const dx = other.x - peak.x;
      const dy = other.y - peak.y;
      if (Math.hypot(dx, dy) < Math.max(2.5, 0.9 * Math.max(other.d, peak.d))) {
        ok = false;
        break;
      }
    }
    if (ok) {
      keep.push(peak);
      if (keep.length >= 12) break;
    }
  }
  if (keep.length < 2) return null;

  return keep.map((peak) => ({
    cx: minX + peak.x + 0.5,
    cy: minY + peak.y + 0.5,
    area: Math.PI * peak.d * peak.d,
    dEq: peak.d * 2,
    roundness: 1,
    solidity: 1,
    bw: peak.d * 2,
    bh: peak.d * 2,
    border: comp.border,
    estimated: true,
  }));
}

// ---------------------------------------------------------------- geometry

function convexHullArea(points) {
  if (points.length < 3) return 0;
  const sorted = points
    .slice()
    .sort((a, b) => a[0] - b[0] || a[1] - b[1]);

  const cross = (o, a, b) =>
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);

  const lower = [];
  for (const p of sorted) {
    while (lower.length >= 2 && cross(lower[lower.length - 2], lower[lower.length - 1], p) <= 0) {
      lower.pop();
    }
    lower.push(p);
  }
  const upper = [];
  for (let i = sorted.length - 1; i >= 0; i--) {
    const p = sorted[i];
    while (upper.length >= 2 && cross(upper[upper.length - 2], upper[upper.length - 1], p) <= 0) {
      upper.pop();
    }
    upper.push(p);
  }
  lower.pop();
  upper.pop();
  const hull = lower.concat(upper);
  if (hull.length < 3) return 0;

  let area = 0;
  for (let i = 0, j = hull.length - 1; i < hull.length; j = i++) {
    area += hull[j][0] * hull[i][1] - hull[i][0] * hull[j][1];
  }
  return Math.abs(area) / 2;
}

// ---------------------------------------------------------------- image math

function fillHoles(mask, w, h) {
  const n = w * h;
  const outside = new Uint8Array(n);
  const stack = new Int32Array(n);
  let top = 0;

  const push = (index) => {
    if (!mask[index] && !outside[index]) {
      outside[index] = 1;
      stack[top++] = index;
    }
  };

  for (let x = 0; x < w; x++) {
    push(x);
    push((h - 1) * w + x);
  }
  for (let y = 0; y < h; y++) {
    push(y * w);
    push(y * w + w - 1);
  }

  while (top > 0) {
    const index = stack[--top];
    const x = index % w;
    const y = (index - x) / w;
    if (x > 0) push(index - 1);
    if (x < w - 1) push(index + 1);
    if (y > 0) push(index - w);
    if (y < h - 1) push(index + w);
  }

  for (let i = 0; i < n; i++) {
    if (!mask[i] && !outside[i]) mask[i] = 1;
  }
}

function boxBlur(src, w, h, radius) {
  const temp = new Float32Array(w * h);
  const out = new Float32Array(w * h);
  const norm = 1 / (2 * radius + 1);

  for (let y = 0; y < h; y++) {
    const row = y * w;
    let acc = 0;
    for (let x = -radius; x <= radius; x++) {
      acc += src[row + Math.min(w - 1, Math.max(0, x))];
    }
    for (let x = 0; x < w; x++) {
      temp[row + x] = acc * norm;
      const outIndex = Math.max(0, x - radius);
      const inIndex = Math.min(w - 1, x + radius + 1);
      acc += src[row + inIndex] - src[row + outIndex];
    }
  }

  for (let x = 0; x < w; x++) {
    let acc = 0;
    for (let y = -radius; y <= radius; y++) {
      acc += temp[Math.min(h - 1, Math.max(0, y)) * w + x];
    }
    for (let y = 0; y < h; y++) {
      out[y * w + x] = acc * norm;
      const outIndex = Math.max(0, y - radius);
      const inIndex = Math.min(h - 1, y + radius + 1);
      acc += temp[inIndex * w + x] - temp[outIndex * w + x];
    }
  }
  return out;
}

function otsu(hist, total) {
  let sum = 0;
  for (let i = 0; i < 256; i++) sum += i * hist[i];
  let sumB = 0;
  let weightB = 0;
  let best = -1;
  let start = 127;
  let end = 127;

  for (let i = 0; i < 256; i++) {
    weightB += hist[i];
    if (!weightB) continue;
    const weightF = total - weightB;
    if (!weightF) break;
    sumB += i * hist[i];
    const meanB = sumB / weightB;
    const meanF = (sum - sumB) / weightF;
    const between = weightB * weightF * (meanB - meanF) * (meanB - meanF);
    const tolerance = best > 0 ? best * 1e-12 : 0;
    if (between > best + tolerance) {
      best = between;
      start = i;
      end = i;
    } else if (between >= best - tolerance) {
      end = i;
    }
  }

  // With two narrow peaks the maximum is flat over the whole gap.
  // The middle of that gap is the safest threshold.
  return Math.round((start + end) / 2);
}

function median(values) {
  if (!values.length) return 0;
  const copy = values.slice().sort((a, b) => a - b);
  const middle = copy.length >> 1;
  return copy.length % 2 ? copy[middle] : (copy[middle - 1] + copy[middle]) / 2;
}

function emptyResult(w, h, message) {
  return {
    w,
    h,
    blobs: [],
    mask: null,
    threshold: 0,
    polarity: 'dark',
    splitCount: 0,
    counts: { tooSmall: 0, tooBig: 0, notRound: 0, border: 0 },
    measuredCount: 0,
    error: message,
  };
}
