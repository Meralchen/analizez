// Describes how the droplets are grouped: nearest neighbours, clusters and a density map.

export function cloudStats(blobs, width, height) {
  const count = blobs.length;
  const empty = {
    count,
    meanNN: 0,
    clarkEvans: 0,
    clusterCount: 0,
    largestShare: 0,
    clusteredShare: 0,
    largestClusterSize: 0,
    labels: [],
    groupOf: [],
    density: null,
    eps: 0,
  };
  if (!count) return empty;

  // Keep the neighbour search fast on very dense images.
  const limit = 2500;
  const step = count > limit ? Math.ceil(count / limit) : 1;
  const sample = step > 1 ? blobs.filter((_, index) => index % step === 0) : blobs;
  const m = sample.length;

  let nnSum = 0;
  for (let i = 0; i < m; i++) {
    const a = sample[i];
    let best = Infinity;
    for (let j = 0; j < m; j++) {
      if (i === j) continue;
      const dx = a.cx - sample[j].cx;
      const dy = a.cy - sample[j].cy;
      const d2 = dx * dx + dy * dy;
      if (d2 < best) best = d2;
    }
    if (best < Infinity) nnSum += Math.sqrt(best);
  }
  const meanNN = m > 1 ? nnSum / m : 0;
  const density = m / Math.max(1, width * height);
  const expected = density > 0 ? 0.5 / Math.sqrt(density) : 0;
  const clarkEvans = expected > 0 ? meanNN / expected : 0;

  const eps = Math.max(meanNN * 1.5, 4);
  const minPts = Math.max(2, Math.min(3, Math.floor(m / 2)));
  const labels = dbscan(sample, eps, minPts);

  const sizes = new Map();
  let clustered = 0;
  for (const label of labels) {
    if (label <= 0) continue;
    sizes.set(label, (sizes.get(label) || 0) + 1);
    clustered++;
  }
  let largestClusterSize = 0;
  for (const size of sizes.values()) {
    if (size > largestClusterSize) largestClusterSize = size;
  }

  const groupOf = new Array(count).fill(0);
  for (let i = 0; i < count; i++) {
    const sampleIndex = Math.min(m - 1, Math.round(i / step));
    groupOf[i] = labels[sampleIndex] || 0;
  }

  return {
    count,
    meanNN,
    clarkEvans,
    clusterCount: sizes.size,
    largestShare: clustered ? largestClusterSize / clustered : 0,
    clusteredShare: m ? clustered / m : 0,
    largestClusterSize,
    labels: Array.from(labels),
    groupOf,
    density: densityMap(blobs, width, height),
    eps,
  };
}

function dbscan(points, eps, minPts) {
  const n = points.length;
  const labels = new Int32Array(n).fill(-1);
  const eps2 = eps * eps;

  const query = (index) => {
    const result = [];
    const a = points[index];
    for (let j = 0; j < n; j++) {
      if (j === index) continue;
      const dx = a.cx - points[j].cx;
      const dy = a.cy - points[j].cy;
      if (dx * dx + dy * dy <= eps2) result.push(j);
    }
    return result;
  };

  let cluster = 0;
  for (let i = 0; i < n; i++) {
    if (labels[i] !== -1) continue;
    const neighbours = query(i);
    if (neighbours.length + 1 < minPts) {
      labels[i] = 0;
      continue;
    }
    cluster++;
    labels[i] = cluster;
    const queue = neighbours.slice();
    for (let qi = 0; qi < queue.length; qi++) {
      const j = queue[qi];
      if (labels[j] === -1) {
        labels[j] = cluster;
        const next = query(j);
        if (next.length + 1 >= minPts) {
          for (const k of next) {
            if (labels[k] === -1) queue.push(k);
          }
        }
      } else if (labels[j] === 0) {
        labels[j] = cluster;
      }
    }
  }
  return labels;
}

function densityMap(blobs, width, height) {
  const gw = 176;
  const gh = Math.max(32, Math.round((gw * height) / width));
  const grid = new Float32Array(gw * gh);

  for (const blob of blobs) {
    const cx = Math.round((blob.cx / width) * gw - 0.5);
    const cy = Math.round((blob.cy / height) * gh - 0.5);
    for (let dy = -4; dy <= 4; dy++) {
      const y = cy + dy;
      if (y < 0 || y >= gh) continue;
      for (let dx = -4; dx <= 4; dx++) {
        const x = cx + dx;
        if (x < 0 || x >= gw) continue;
        const weight = Math.exp(-(dx * dx + dy * dy) / 10);
        grid[y * gw + x] += weight;
      }
    }
  }

  const values = [];
  for (const value of grid) if (value > 0) values.push(value);
  values.sort((a, b) => a - b);
  const reference = values.length ? values[Math.floor(values.length * 0.97)] : 1;
  const max = Math.max(1e-6, reference);
  for (let i = 0; i < grid.length; i++) {
    grid[i] = Math.min(1, grid[i] / max);
  }

  return { gw, gh, data: grid };
}
