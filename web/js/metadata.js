// Reads image details and looks for a scale (µm per pixel).
// Supports JPEG/EXIF and PNG (pHYs, tEXt, iTXt, eXIf).

export async function parseImageMetadata(file) {
  const buffer = await file.arrayBuffer();
  const bytes = new Uint8Array(buffer);
  const out = {
    rows: [],
    candidates: [],
    texts: [],
    magnification: null,
    width: 0,
    height: 0,
  };

  try {
    if (bytes.length > 4 && bytes[0] === 0xff && bytes[1] === 0xd8) {
      parseJpeg(bytes, buffer, out);
    } else if (
      bytes.length > 8 &&
      bytes[0] === 0x89 &&
      bytes[1] === 0x50 &&
      bytes[2] === 0x4e &&
      bytes[3] === 0x47
    ) {
      parsePng(bytes, buffer, out);
    }
  } catch (err) {
    // Broken metadata must not stop the analysis.
  }

  // Text fields are the most reliable place for a written scale.
  for (const text of out.texts) {
    for (const candidate of findScaleInText(text)) addCandidate(out, candidate);
    const mag = findMagnification(text);
    if (mag && !out.magnification) out.magnification = mag;
  }

  const seenRows = new Set();
  const rows = [];
  for (const [key, value] of out.rows) {
    if (!value || seenRows.has(key)) continue;
    seenRows.add(key);
    rows.push([key, String(value).slice(0, 500)]);
  }
  out.rows = rows;

  out.candidates.sort(
    (a, b) => (a.confidence === 'high' ? 0 : 1) - (b.confidence === 'high' ? 0 : 1)
  );
  return out;
}

function addCandidate(out, candidate) {
  if (!(candidate.umPerPx > 0)) return;
  const existing = out.candidates.find(
    (item) => Math.abs(item.umPerPx - candidate.umPerPx) < 1e-9
  );
  if (existing) {
    if (candidate.confidence === 'high' && existing.confidence !== 'high') {
      existing.source = candidate.source;
      existing.confidence = candidate.confidence;
    }
    return;
  }
  out.candidates.push(candidate);
}

// ---------------------------------------------------------------- JPEG / EXIF

function parseJpeg(bytes, buffer, out) {
  const view = new DataView(buffer);
  let off = 2;
  while (off + 4 <= bytes.length) {
    if (bytes[off] !== 0xff) {
      off++;
      continue;
    }
    const marker = bytes[off + 1];
    if (marker === 0xff) {
      off++;
      continue;
    }
    if (marker === 0xd8 || marker === 0x01 || (marker >= 0xd0 && marker <= 0xd7)) {
      off += 2;
      continue;
    }
    if (marker === 0xda) break;
    const len = view.getUint16(off + 2, false);
    if (len < 2) break;
    if (marker === 0xe1 && off + 10 <= bytes.length && ascii(bytes, off + 4, 4) === 'Exif') {
      parseTiff(view, buffer, off + 10, out);
      return;
    }
    off += 2 + len;
  }
}

// ---------------------------------------------------------------- TIFF (EXIF)

const TYPE_SIZE = { 1: 1, 2: 1, 3: 2, 4: 4, 5: 8, 6: 1, 7: 1, 8: 2, 9: 4, 10: 8, 11: 4, 12: 8 };
const TEXT_TAGS = [0x010e, 0x9286, 0x9c9c, 0x0131, 0x010f, 0x0110];

function parseTiff(view, buffer, base, out) {
  if (base + 8 > buffer.byteLength) return;
  const little = view.getUint8(base) === 0x49;
  const u16 = (offset) => view.getUint16(offset, little);
  const u32 = (offset) => view.getUint32(offset, little);
  if (u16(base + 2) !== 42) return;

  const seen = new Set();
  const queue = [u32(base + 4)];
  const tags = {};
  let guard = 0;

  while (queue.length && guard++ < 16) {
    const rel = queue.shift();
    if (!rel || seen.has(rel)) continue;
    seen.add(rel);
    const ifd = base + rel;
    if (ifd + 2 > buffer.byteLength) continue;
    const count = u16(ifd);
    if (count > 400) continue;

    for (let i = 0; i < count; i++) {
      const entry = ifd + 2 + i * 12;
      if (entry + 12 > buffer.byteLength) break;
      const tag = u16(entry);
      const type = u16(entry + 2);
      const countValues = u32(entry + 4);
      if (tag === 0x8769) {
        const ptr = readTiffValue(view, buffer, base, entry + 8, type, countValues, little, tag);
        if (ptr && typeof ptr === 'number') queue.push(ptr);
        continue;
      }
      if (tag === 0x8825) continue; // GPS block
      const value = readTiffValue(
        view,
        buffer,
        base,
        entry + 8,
        type,
        countValues,
        little,
        tag
      );
      if (value === null || value === undefined || value === '') continue;
      tags[tag] = value;
    }
  }

  addTiffInfo(tags, out);
}

function readTiffValue(view, buffer, base, entry, type, count, little, tag) {
  const size = TYPE_SIZE[type];
  if (!size || !count || count > 200000) return null;
  const total = size * count;
  let offset = entry;
  if (total > 4) {
    offset = base + view.getUint32(entry, little);
  }
  if (offset < 0 || offset + total > buffer.byteLength) return null;
  const bytes = new Uint8Array(buffer, offset, total);

  switch (type) {
    case 2:
      return readText(bytes);
    case 1:
    case 7:
      if (tag === 0x9c9c) return readUtf16(bytes);
      if (tag === 0x9286) return readUserComment(bytes);
      return readText(bytes);
    case 3: {
      const list = [];
      for (let i = 0; i < count; i++) list.push(view.getUint16(offset + i * 2, little));
      return count === 1 ? list[0] : list;
    }
    case 4: {
      const list = [];
      for (let i = 0; i < count; i++) list.push(view.getUint32(offset + i * 4, little));
      return count === 1 ? list[0] : list;
    }
    case 5: {
      const list = [];
      for (let i = 0; i < count; i++) {
        const num = view.getUint32(offset + i * 8, little);
        const den = view.getUint32(offset + i * 8 + 4, little);
        list.push(den ? num / den : 0);
      }
      return count === 1 ? list[0] : list;
    }
    case 9: {
      const list = [];
      for (let i = 0; i < count; i++) list.push(view.getInt32(offset + i * 4, little));
      return count === 1 ? list[0] : list;
    }
    case 10: {
      const list = [];
      for (let i = 0; i < count; i++) {
        const num = view.getInt32(offset + i * 8, little);
        const den = view.getInt32(offset + i * 8 + 4, little);
        list.push(den ? num / den : 0);
      }
      return count === 1 ? list[0] : list;
    }
    default:
      return null;
  }
}

function addTiffInfo(tags, out) {
  const push = (label, value) => {
    const text = formatValue(value);
    if (text) out.rows.push([label, text]);
  };

  push('Beschreibung', tags[0x010e]);
  push('Kamera', tags[0x010f]);
  push('Modell', tags[0x0110]);
  push('Software', tags[0x0131]);
  push('Aufgenommen', tags[0x9003] || tags[0x0132]);
  push('Objektiv', tags[0xa432]);
  push('Kommentar', tags[0x9286] || tags[0x9c9c]);
  push('Copyright', tags[0x8298]);

  for (const tag of TEXT_TAGS) {
    if (tags[tag]) {
      const text = formatValue(tags[tag]);
      if (text) out.texts.push(text);
    }
  }

  const xResolution = Number(tags[0x011a]);
  const unit = Number(tags[0x0128]);
  if (xResolution > 0) {
    const unitName = unit === 3 ? 'cm' : unit === 2 ? 'inch' : 'Einheit';
    push('Auflösung', `${trimNum(xResolution)} px pro ${unitName}`);
    if (unit === 2 || unit === 3) {
      const umPerPx = (unit === 3 ? 10000 : 25400) / xResolution;
      if (umPerPx >= 0.01 && umPerPx <= 200) {
        addCandidate(out, {
          umPerPx,
          source: `Datei-Auflösung: ${trimNum(xResolution)} px/${unitName}`,
          confidence: unit === 3 ? 'low' : 'low',
        });
      }
    }
  }

  if (tags[0xa002] && tags[0xa003]) {
    push('Pixelmaße', `${tags[0xa002]} × ${tags[0xa003]}`);
  }

  out.width = Number(tags[0xa002]) || out.width;
  out.height = Number(tags[0xa003]) || out.height;
}

// ---------------------------------------------------------------- PNG

function parsePng(bytes, buffer, out) {
  const view = new DataView(buffer);
  let off = 8;
  let guard = 0;

  while (off + 8 <= buffer.byteLength && guard++ < 1000) {
    const len = view.getUint32(off);
    const type = ascii(bytes, off + 4, 4);
    const start = off + 8;
    if (start + len + 4 > buffer.byteLength) break;

    if (type === 'IHDR') {
      out.width = view.getUint32(start);
      out.height = view.getUint32(start + 4);
    } else if (type === 'pHYs') {
      const ppm = view.getUint32(start);
      const unit = view.getUint8(start + 8);
      if (unit === 1 && ppm > 0) {
        out.rows.push(['PNG-Auflösung', `${ppm} px pro Meter`]);
        const umPerPx = 1e6 / ppm;
        if (umPerPx >= 0.01 && umPerPx <= 200) {
          addCandidate(out, {
            umPerPx,
            source: `PNG-Auflösung: ${trimNum(ppm)} px/m`,
            confidence: 'low',
          });
        }
      }
    } else if (type === 'tEXt' || type === 'iTXt') {
      const data = new Uint8Array(buffer, start, len);
      const zero = data.indexOf(0);
      let key = '';
      let text = '';
      if (type === 'tEXt' && zero >= 0) {
        key = readText(data.subarray(0, zero));
        text = readText(data.subarray(zero + 1));
      } else if (type === 'iTXt' && zero >= 0) {
        key = readText(data.subarray(0, zero));
        const compressed = data[zero + 1];
        if (!compressed) {
          let pos = zero + 3;
          const languageEnd = data.indexOf(0, pos);
          const translatedEnd = languageEnd >= 0 ? data.indexOf(0, languageEnd + 1) : -1;
          if (translatedEnd >= 0) text = readText(data.subarray(translatedEnd + 1));
        }
      }
      if (key && text) {
        out.rows.push([key, text.slice(0, 400)]);
        out.texts.push(text);
      }
    } else if (type === 'eXIf') {
      parseTiff(view, buffer, start, out);
    } else if (type === 'IEND') {
      break;
    }

    off = start + len + 4;
  }
}

// ---------------------------------------------------------------- helpers

function findScaleInText(text) {
  const source = String(text)
    .replace(/\u0000/g, ' ')
    .replace(/(\d),(\d)/g, '$1.$2');
  const found = [];

  const push = (value, unit, match) => {
    let um = parseFloat(String(value).replace(',', '.'));
    if (!isFinite(um)) return;
    if (String(unit).toLowerCase() === 'nm') um /= 1000;
    if (um < 0.001 || um > 100) return;
    found.push({
      umPerPx: um,
      source: `Bilddetails: „${match.trim().slice(0, 90)}“`,
      confidence: 'high',
    });
  };

  let match;
  const perPixel = /(\d+(?:\.\d+)?)\s*(nm|µm|μm|um)\s*(?:\/|per|pro|je)\s*(?:px|pixel|pixels?|bildpunkt(?:e)?)/gi;
  while ((match = perPixel.exec(source))) push(match[1], match[2], match[0]);

  const pixelValue = /(?:px|pixel|pixels?|bildpunkt(?:e)?)\s*(?:=|:|\/|pro|per)\s*(\d+(?:\.\d+)?)\s*(nm|µm|μm|um)/gi;
  while ((match = pixelValue.exec(source))) push(match[1], match[2], match[0]);

  const labelled = /(?:pixel\s*(?:size|größe|groesse|abstand)|pixelgröße|pixelgroesse|auflösung|resolution)\s*[:=]?\s*(\d+(?:\.\d+)?)\s*(nm|µm|μm|um)/gi;
  while ((match = labelled.exec(source))) push(match[1], match[2], match[0]);

  return found;
}

function findMagnification(text) {
  const match = String(text).match(/(?:^|\s)(\d{1,3})\s*[x×](?=[\s),.;:/]|$)/i);
  return match ? Number(match[1]) : null;
}

function readText(bytes) {
  let end = bytes.length;
  while (end > 0 && bytes[end - 1] === 0) end--;
  const slice = bytes.subarray(0, end);
  try {
    return new TextDecoder('utf-8', { fatal: false }).decode(slice).trim();
  } catch (err) {
    let text = '';
    for (const byte of slice) text += String.fromCharCode(byte);
    return text.trim();
  }
}

function readUserComment(bytes) {
  if (bytes.length <= 8) return '';
  const head = ascii(bytes, 0, 8).replace(/\0/g, '');
  const body = bytes.subarray(8);
  if (/^UNICODE/i.test(head)) return readUtf16(body);
  return readText(body);
}

function readUtf16(bytes) {
  let text = '';
  for (let i = 0; i + 1 < bytes.length; i += 2) {
    const code = bytes[i] | (bytes[i + 1] << 8);
    if (code === 0 || code === 0xfeff) continue;
    text += String.fromCharCode(code);
  }
  return text.trim();
}

function formatValue(value) {
  if (value === null || value === undefined) return '';
  if (Array.isArray(value)) {
    return value
      .map((item) => (typeof item === 'number' ? trimNum(item) : String(item)))
      .join(' · ')
      .slice(0, 400);
  }
  if (typeof value === 'number') return trimNum(value);
  return String(value).replace(/\s+/g, ' ').trim().slice(0, 400);
}

function trimNum(value) {
  if (!isFinite(value)) return String(value);
  return String(Number(value.toFixed(4)));
}

function ascii(bytes, offset, length) {
  let text = '';
  for (let i = 0; i < length; i++) text += String.fromCharCode(bytes[offset + i] || 0);
  return text;
}
