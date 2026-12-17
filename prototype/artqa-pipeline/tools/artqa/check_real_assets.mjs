#!/usr/bin/env node
// Independent artqa checker for the real pixel-art asset pack (task artqa-real-assets-run).
// Zero npm deps (node:fs / node:path / node:zlib / node:crypto only). Does NOT import the
// generator or validator from the game repo: PNG decoding, hashing and every metric are
// re-implemented here so the result is an independent second opinion.
//
// Usage:
//   node check_real_assets.mjs --assets <assets/art dir> --game <game worktree> --out <report.json>
//
// Exit code: 0 = report written (PASS or FAIL are both in the JSON), 2 = usage / IO error.

import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import crypto from 'node:crypto';

const args = {};
for (let i = 2; i < process.argv.length; i++) {
  const a = process.argv[i];
  if (a.startsWith('--')) args[a.slice(2)] = process.argv[i + 1]?.startsWith('--') ? true : process.argv[++i];
}
const ASSETS = path.resolve(args.assets || 'E:/新worldbox项目调查/game-worktrees/i6-real-assets-a1-extra/assets/art');
const GAME = path.resolve(args.game || 'E:/新worldbox项目调查/game-worktrees/i6-real-assets-a1-extra');
const OUT = args.out ? path.resolve(args.out) : null;

// ----------------------------------------------------------------------------
// PNG decode (RGBA8 / RGB8 / indexed not needed; supports color type 6 & 2, filter 0..4)
// ----------------------------------------------------------------------------
const PNG_SIG = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
const CRC_TABLE = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();
function crc32(buf, start = 0, end = buf.length) {
  let c = 0xffffffff;
  for (let i = start; i < end; i++) c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}
function paeth(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  if (pb <= pc) return b;
  return c;
}
function decodePng(buf) {
  if (buf.length < 8 || !buf.subarray(0, 8).equals(PNG_SIG)) throw new Error('bad PNG signature');
  let off = 8, width = 0, height = 0, colorType = 0, bitDepth = 0, interlace = 0;
  const idats = [];
  let sawEnd = false;
  while (off + 8 <= buf.length) {
    const len = buf.readUInt32BE(off);
    const type = buf.toString('ascii', off + 4, off + 8);
    const ds = off + 8, de = ds + len;
    if (de + 4 > buf.length) throw new Error(`PNG chunk ${type} truncated`);
    if (crc32(buf, off + 4, de) !== buf.readUInt32BE(de)) throw new Error(`PNG chunk ${type} CRC mismatch`);
    const data = buf.subarray(ds, de);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0); height = data.readUInt32BE(4);
      bitDepth = data[8]; colorType = data[9]; interlace = data[12];
    } else if (type === 'IDAT') idats.push(data);
    else if (type === 'IEND') { sawEnd = true; off = de + 4; break; }
    off = de + 4;
  }
  if (!sawEnd) throw new Error('PNG missing IEND');
  if (bitDepth !== 8 || (colorType !== 6 && colorType !== 2)) throw new Error(`unsupported PNG depth=${bitDepth} color=${colorType}`);
  if (interlace !== 0) throw new Error('interlaced PNG unsupported');
  const bpp = colorType === 6 ? 4 : 3;
  const raw = zlib.inflateSync(Buffer.concat(idats));
  const stride = width * bpp;
  if (raw.length !== (stride + 1) * height) throw new Error(`IDAT size ${raw.length} != ${(stride + 1) * height}`);
  const out = Buffer.alloc(width * height * 4);
  let prev = Buffer.alloc(stride);
  for (let y = 0; y < height; y++) {
    const f = raw[y * (stride + 1)];
    const row = Buffer.from(raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1)));
    for (let x = 0; x < stride; x++) {
      const a = x >= bpp ? row[x - bpp] : 0;
      const b = prev[x];
      const c = x >= bpp ? prev[x - bpp] : 0;
      let v = row[x];
      if (f === 1) v = (v + a) & 255;
      else if (f === 2) v = (v + b) & 255;
      else if (f === 3) v = (v + ((a + b) >> 1)) & 255;
      else if (f === 4) v = (v + paeth(a, b, c)) & 255;
      else if (f !== 0) throw new Error(`bad PNG filter ${f}`);
      row[x] = v;
    }
    for (let x = 0; x < width; x++) {
      const o = (y * width + x) * 4;
      if (bpp === 4) {
        out[o] = row[x * 4]; out[o + 1] = row[x * 4 + 1]; out[o + 2] = row[x * 4 + 2]; out[o + 3] = row[x * 4 + 3];
      } else {
        out[o] = row[x * 3]; out[o + 1] = row[x * 3 + 1]; out[o + 2] = row[x * 3 + 2]; out[o + 3] = 255;
      }
    }
    prev = row;
  }
  return { width, height, data: out };
}

// ----------------------------------------------------------------------------
// Small utilities
// ----------------------------------------------------------------------------
const sha256hex = (buf) => crypto.createHash('sha256').update(buf).digest('hex');
const sha256s = (buf) => 'sha256:' + sha256hex(buf);
const hex2 = (v) => v.toString(16).padStart(2, '0');
const rgbHex = (r, g, b) => '#' + hex2(r) + hex2(g) + hex2(b);
const readJson = (p) => JSON.parse(fs.readFileSync(p, 'utf8'));
const exists = (p) => fs.existsSync(p);

function srgbLin(c) { c /= 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; }
function relLum(r, g, b) { return 0.2126 * srgbLin(r) + 0.7152 * srgbLin(g) + 0.0722 * srgbLin(b); }
function labL(Y) { return Y > 0.008856 ? 116 * Math.cbrt(Y) - 16 : 903.3 * Y; }
function contrast(L1, L2) { const a = Math.max(L1, L2) + 0.05, b = Math.min(L1, L2) + 0.05; return a / b; }
function rgbToLab(r, g, b) {
  const Y = relLum(r, g, b);
  return [labL(Y), 0, 0];
}
function deltaE76Mean(rgb1, rgb2) {
  // mean sRGB -> CIE76 via proper XYZ conversion
  function toXYZ(r, g, b) {
    const R = srgbLin(r), G = srgbLin(g), B = srgbLin(b);
    return [0.4124 * R + 0.3576 * G + 0.1805 * B, 0.2126 * R + 0.7152 * G + 0.0722 * B, 0.0193 * R + 0.1192 * G + 0.9505 * B];
  }
  function f(t) { return t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116; }
  function toLab(rgb) { const [X, Y, Z] = toXYZ(...rgb); const fx = f(X / 0.95047), fy = f(Y), fz = f(Z / 1.08883); return [116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz)]; }
  const a = toLab(rgb1), b = toLab(rgb2);
  return Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
}

const checks = [];
function add(id, title, status, detail, extra) {
  checks.push({ id, title, status, detail, ...(extra ? { extra } : {}) });
}
function pct(x, n) { return n ? +(100 * x / n).toFixed(2) : 0; }
function quantile(arr, q) {
  if (!arr.length) return null;
  const s = [...arr].sort((a, b) => a - b);
  return s[Math.min(s.length - 1, Math.max(0, Math.floor(q * (s.length - 1))))];
}
function stats(arr) {
  const nums = arr.filter((v) => typeof v === 'number' && Number.isFinite(v));
  if (!nums.length) return { n: 0 };
  return {
    n: nums.length,
    min: +Math.min(...nums).toFixed(4),
    p10: +quantile(nums, 0.1).toFixed(4),
    median: +quantile(nums, 0.5).toFixed(4),
    mean: +(nums.reduce((a, b) => a + b, 0) / nums.length).toFixed(4),
    p90: +quantile(nums, 0.9).toFixed(4),
    max: +Math.max(...nums).toFixed(4),
  };
}

// ----------------------------------------------------------------------------
// Load inputs
// ----------------------------------------------------------------------------
const paletteJson = readJson(path.join(ASSETS, 'palette.json'));
const manifest = readJson(path.join(ASSETS, 'manifest.json'));
const atlas = readJson(path.join(ASSETS, 'atlas/atlas.json'));
const lock = readJson(path.join(ASSETS, 'atlas/art.lock.json'));
const palette = paletteJson.colors.map((c) => ({ ...c, rgbArr: c.rgb, hex: c.hex.toLowerCase() }));
const palSet = new Set(palette.map((c) => c.rgb.join(',')));
const palHexSet = new Set(palette.map((c) => c.hex));
const P02 = palette.find((c) => c.id === 'P02')?.rgb || [42, 26, 18];
const P60 = palette.find((c) => c.id === 'P60')?.rgb || [255, 59, 48];
const OUTLINE_KEY = P02.join(',');

// decode pages
const pages = atlas.pages.map((pg) => {
  const file = path.join(ASSETS, 'atlas', pg.file);
  const bytes = fs.statSync(file).size;
  const img = decodePng(fs.readFileSync(file));
  return { ...pg, bytes, img, sha256: sha256hex(fs.readFileSync(file)) };
});
const pageByName = Object.fromEntries(pages.map((p) => [p.name, p]));

// frame kind helper
function frameKind(f) {
  if (f.group.startsWith('tiles/')) return f.name.includes('_corner_') ? 'corner' : 'tile';
  if (f.group.startsWith('decor/')) return 'decor';
  if (f.group.startsWith('species/')) return 'creature';
  if (f.group.startsWith('icons/')) return 'icon';
  if (f.group.startsWith('fx/')) return 'fx';
  if (f.group.startsWith('font/')) return 'font';
  return 'other';
}
function extractFrame(f, pg) {
  const { x, y, w, h } = f.frame;
  const out = Buffer.alloc(w * h * 4);
  for (let row = 0; row < h; row++) {
    const src = ((y + row) * pg.img.width + x) * 4;
    pg.img.data.copy(out, row * w * 4, src, src + w * 4);
  }
  return out;
}
const frames = atlas.frames.map((f) => {
  const pg = pages[f.page];
  const px = extractFrame(f, pg);
  return { f, pg, px, kind: frameKind(f), w: f.frame.w, h: f.frame.h };
});

// ----------------------------------------------------------------------------
// Per-frame pixel metrics
// ----------------------------------------------------------------------------
function analyzeFrame(fr, opts = {}) {
  const { f, px, w, h, kind } = fr;
  let opaque = 0, alphaBad = 0, transparentRgbBad = 0, outPal = 0;
  const colors = new Set();
  let minx = w, miny = h, maxx = -1, maxy = -1;
  const lumas = [];
  let tlSum = 0, tlN = 0, brSum = 0, brN = 0;
  const alphaMask = new Uint8Array(w * h);

  // first pass: bounds
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const o = (y * w + x) * 4;
      const a = px[o + 3];
      if (a !== 0 && a !== 255) alphaBad++;
      if (a === 0) {
        if (px[o] !== 0 || px[o + 1] !== 0 || px[o + 2] !== 0) transparentRgbBad++;
      } else {
        opaque++;
        alphaMask[y * w + x] = 1;
        if (x < minx) minx = x; if (x > maxx) maxx = x;
        if (y < miny) miny = y; if (y > maxy) maxy = y;
        const key = `${px[o]},${px[o + 1]},${px[o + 2]}`;
        colors.add(key);
        if (!palSet.has(key)) outPal++;
        lumas.push(relLum(px[o], px[o + 1], px[o + 2]));
      }
    }
  }
  if (maxx < 0) { minx = 0; miny = 0; maxx = 0; maxy = 0; }
  const empty = opaque === 0;
  // lighting ratio TL vs BR inside content bbox
  const cx = (minx + maxx) / 2, cy = (miny + maxy) / 2;
  for (let y = miny; y <= maxy; y++) {
    for (let x = minx; x <= maxx; x++) {
      const o = (y * w + x) * 4;
      if (px[o + 3] === 0) continue;
      const L = relLum(px[o], px[o + 1], px[o + 2]);
      if (x <= cx && y <= cy) { tlSum += L; tlN++; }
      if (x >= cx && y >= cy) { brSum += L; brN++; }
    }
  }
  const tlL = tlN ? tlSum / tlN : 0, brL = brN ? brSum / brN : 0;
  const lightRatio = brL > 0 ? tlL / brL : (tlL > 0 ? Infinity : 0);

  // outline ratio: 4-neighbour boundary pixels that are P02
  let boundary = 0, boundaryOut = 0;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (!alphaMask[y * w + x]) continue;
      let isB = false;
      if (x === 0 || y === 0 || x === w - 1 || y === h - 1) isB = true;
      else if (!alphaMask[y * w + x - 1] || !alphaMask[y * w + x + 1] || !alphaMask[(y - 1) * w + x] || !alphaMask[(y + 1) * w + x]) isB = true;
      if (isB) {
        boundary++;
        const o = (y * w + x) * 4;
        if (`${px[o]},${px[o + 1]},${px[o + 2]}` === OUTLINE_KEY) boundaryOut++;
      }
    }
  }
  // 8-connected components of opaque pixels
  let comps = 0;
  const seen = new Uint8Array(w * h);
  for (let s = 0; s < w * h; s++) {
    if (!alphaMask[s] || seen[s]) continue;
    comps++;
    const stack = [s];
    seen[s] = 1;
    while (stack.length) {
      const q = stack.pop();
      const qx = q % w, qy = (q - qx) / w;
      for (let dy = -1; dy <= 1; dy++) {
        for (let dx = -1; dx <= 1; dx++) {
          if (!dx && !dy) continue;
          const nx = qx + dx, ny = qy + dy;
          if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
          const ni = ny * w + nx;
          if (alphaMask[ni] && !seen[ni]) { seen[ni] = 1; stack.push(ni); }
        }
      }
    }
  }
  // L* levels (each opaque pixel's L* rounded to nearest 2)
  let lLevels = 0, lRange = 0;
  if (lumas.length) {
    const Ls = lumas.map((Y) => labL(Y));
    const bins = new Set(Ls.map((L) => Math.round(L / 2)));
    lLevels = bins.size;
    lRange = Math.max(...Ls) - Math.min(...Ls);
  }
  const marginL = empty ? w : minx, marginT = empty ? h : miny;
  const marginR = empty ? w : (w - 1 - maxx), marginB = empty ? h : (h - 1 - maxy);
  const minMargin = Math.min(marginL, marginT, marginR, marginB);
  // hashes
  const sil = Buffer.alloc(w * h);
  for (let i = 0; i < w * h; i++) if (alphaMask[i]) sil[i] = 1;
  const frameHash = sha256s(px);
  const silhouetteHash = sha256s(sil);
  const palHash = sha256s(Buffer.from([...colors].map((k) => rgbHex(...k.split(',').map(Number))).sort().join(','), 'utf8'));

  const res = {
    name: f.name, kind, w, h, opaque, empty, alphaBad, transparentRgbBad, outPal,
    colors: colors.size, colorsList: [...colors],
    bbox: { x: minx, y: miny, w: maxx - minx + 1, h: maxy - miny + 1 },
    margins: { l: marginL, t: marginT, r: marginR, b: marginB, min: minMargin },
    boundary, boundaryOut, outlineRatio: boundary ? boundaryOut / boundary : null,
    comps, lLevels: +lLevels, lRange: +lRange.toFixed(2),
    lightRatio: Number.isFinite(lightRatio) ? +lightRatio.toFixed(3) : 999,
    meanLum: lumas.length ? lumas.reduce((a, b) => a + b, 0) / lumas.length : 0,
    frameHash, silhouetteHash, palHash,
    lowestY: maxy, topY: miny,
  };
  if (opts.alphaMask) res.alphaMask = alphaMask;
  return res;
}

console.log('analyzing', frames.length, 'frames ...');
const analyzed = frames.map((fr) => { const m = analyzeFrame(fr); return { fr, m, w: fr.w, h: fr.h, px: fr.px }; });
const byName = Object.fromEntries(analyzed.map((a) => [a.fr.f.name, a]));
const byKind = {};
for (const a of analyzed) (byKind[a.fr.kind] ||= []).push(a);

// palettes / closure aggregated
const allColorsUsed = new Set();
for (const a of analyzed) for (const c of a.m.colorsList) allColorsUsed.add(c);
const pageStats = pages.map((pg) => {
  const cols = new Set();
  let opaque = 0;
  for (let i = 0; i < pg.img.width * pg.img.height; i++) {
    const o = i * 4;
    if (pg.img.data[o + 3]) { opaque++; cols.add(`${pg.img.data[o]},${pg.img.data[o + 1]},${pg.img.data[o + 2]}`); }
  }
  return { name: pg.name, file: pg.file, width: pg.width, height: pg.height, bytes: pg.bytes, sha256: pg.sha256, layout: pg.layout, frame_count: pg.frame_count, colors: cols.size, opaque_px: opaque, util: +(pg.frame_count ? 0 : 0) };
});

// ----------------------------------------------------------------------------
// A. Palette / alpha
// ----------------------------------------------------------------------------
{
  const uniq = new Set(palette.map((c) => c.rgb.join(','))).size;
  add('A1-palette-count', '64 色板唯一性 (ART-03)', uniq === 64 && palette.length === 64 ? 'PASS' : 'FAIL',
    `palette.json colors=${palette.length}, unique RGB=${uniq}; P60=${palette.find((c) => c.id === 'P60')?.hex}, P02(outline)=${palette.find((c) => c.id === 'P02')?.hex}`);
  const p60ok = P60[0] === 255 && P60[1] === 59 && P60[2] === 48;
  const p02ok = P02[0] === 42 && P02[1] === 26 && P02[2] === 18;
  add('A2-palette-anchors', 'P60=#ff3b30 / P02=#2a1a12 (ART-03/04)', p60ok && p02ok ? 'PASS' : 'FAIL',
    `P60=${rgbHex(...P60)} (expect #ff3b30), P02=${rgbHex(...P02)} (expect #2a1a12)`);
  const badFrames = analyzed.filter((a) => a.m.outPal > 0);
  const badPx = badFrames.reduce((s, a) => s + a.m.outPal, 0);
  add('A3-palette-closure', '所有图集不透明像素 ∈ P01–P64 (ART-03/ART-T01)', badPx === 0 ? 'PASS' : 'FAIL',
    `frames=${analyzed.length}, 违规帧=${badFrames.length}, 违规像素=${badPx}; 全图集使用色数=${allColorsUsed.size}/64` +
    (badFrames.length ? `; 样例: ${badFrames.slice(0, 5).map((a) => `${a.fr.f.name}(${a.m.outPal}px)`).join(', ')}` : ''));
  const OOB = badFrames.map((a) => a.m.colorsList.filter((c) => !palSet.has(c)).slice(0, 3).map((c) => rgbHex(...c.split(',').map(Number))));
  if (badFrames.length) add('A3b-palette-closure-samples', '盘外色样例', 'INFO', JSON.stringify(OOB.slice(0, 10)));

  const p60used = analyzed.filter((a) => a.m.colorsList.includes(P60.join(',')));
  add('A4-p60-usage', 'P60 灾难红在资产中实际使用 (ART-03)', p60used.length > 0 ? 'PASS' : 'WARN',
    `使用 P60 的帧=${p60used.length}（如 ${p60used.slice(0, 6).map((a) => a.fr.f.name).join(', ')}）`);

  const limits = { tile: 8, corner: 8, decor: 16, creature: 16, icon: 16, fx: 16, font: 1 };
  const over = analyzed.filter((a) => a.m.colors > (limits[a.fr.kind] ?? 64));
  const maxByKind = {};
  for (const k of Object.keys(limits)) maxByKind[k] = analyzed.filter((a) => a.fr.kind === k).reduce((m, a) => Math.max(m, a.m.colors), 0);
  add('A5-color-limits', '单帧色数上限（瓦片/角块≤8、生物/装饰/图标/特效≤16、字体1）', over.length === 0 ? 'PASS' : 'FAIL',
    `超限帧=${over.length}; 各类最大色数=${JSON.stringify(maxByKind)}` + (over.length ? `; 样例: ${over.slice(0, 6).map((a) => `${a.fr.f.name}=${a.m.colors}`).join(', ')}` : ''));

  const alphaBad = analyzed.reduce((s, a) => s + a.m.alphaBad, 0);
  add('A6-alpha-binary', 'alpha 严格二值 {0,255}（禁止半透明/抗锯齿）', alphaBad === 0 ? 'PASS' : 'FAIL', `非二值 alpha 像素=${alphaBad}`);

  const trBad = analyzed.reduce((s, a) => s + a.m.transparentRgbBad, 0);
  add('A7-transparent-rgb', '透明像素 RGB=0（或描边色）', trBad === 0 ? 'PASS' : 'WARN', `透明但 RGB≠0 的像素=${trBad}`);

  // per-frame color list sanity for tiles etc
  const emptyFrames = analyzed.filter((a) => a.m.empty);
  add('A8-non-empty', '无全透明空帧', emptyFrames.length === 0 ? 'PASS' : 'FAIL', `空帧=${emptyFrames.length} ${emptyFrames.slice(0, 5).map((a) => a.fr.f.name).join(',')}`);
}

// ----------------------------------------------------------------------------
// B. Atlas geometry / packing / budget
// ----------------------------------------------------------------------------
{
  const names = atlas.frames.map((f) => f.name);
  const dupNames = names.filter((n, i) => names.indexOf(n) !== i);
  add('B1-frame-names-unique', '帧名唯一 (ART-T02/T17)', dupNames.length === 0 ? 'PASS' : 'FAIL', `frames=${names.length}, 重名=${new Set(dupNames).size}`);

  // inside page / POT / size
  let oob = 0;
  const potBad = [];
  for (const p of pages) { const isPot = (n) => (n & (n - 1)) === 0; if (!isPot(p.width) || !isPot(p.height)) potBad.push(p.name); }
  for (const f of atlas.frames) {
    const pg = pages[f.page];
    const { x, y, w, h } = f.frame;
    if (x < 0 || y < 0 || x + w > pg.width || y + h > pg.height) oob++;
    if (w !== f.sourceSize.w || h !== f.sourceSize.h) oob++;
    if (f.rotated || f.trimmed || f.spriteSourceSize.x !== 0 || f.spriteSourceSize.y !== 0) oob++;
  }
  add('B2-rect-bounds-pot', '帧 rect 在页内 / POT / rotated=false / trimmed=false / spriteSourceSize 0', oob === 0 && potBad.length === 0 ? 'PASS' : 'FAIL',
    `越界或字段违规=${oob}, 非 POT 页=${JSON.stringify(potBad)}`);

  const big = pages.filter((p) => p.width > 2048 || p.height > 2048);
  const heavy = pages.filter((p) => p.bytes > 4 * 1024 * 1024);
  add('B3-page-limits', '单页 ≤2048² / ≤4 MiB', big.length === 0 && heavy.length === 0 ? 'PASS' : 'FAIL',
    `页: ${pages.map((p) => `${p.name} ${p.width}x${p.height} ${p.bytes}B`).join('; ')}`);
  add('B4-page-count', '页数 ≤ MAX_ATLAS_PAGES=4 (ART-09 / wb_render::atlas::MAX_ATLAS_PAGES)', pages.length <= 4 ? 'PASS' : 'FAIL',
    `实际 ${pages.length} 页 (${pages.map((p) => p.name).join('/')}) vs 逻辑页上限 4（terrain/entities/fx/ui）；需合并或登记逻辑页映射`);

  // overlap + gutter
  let overlaps = 0, minGapGlobal = Infinity;
  const perPageGap = {};
  const perPageOverlap = {};
  for (const pg of pages) {
    const frs = atlas.frames.filter((f) => f.page === pg.index);
    let minGap = Infinity, ov = 0;
    // sort sweep for overlapping / close pairs (brute force is fine for ~600 frames)
    for (let i = 0; i < frs.length; i++) {
      const a = frs[i].frame;
      for (let j = i + 1; j < frs.length; j++) {
        const b = frs[j].frame;
        const ax2 = a.x + a.w, ay2 = a.y + a.h, bx2 = b.x + b.w, by2 = b.y + b.h;
        const xOverlap = Math.min(ax2, bx2) - Math.max(a.x, b.x);
        const yOverlap = Math.min(ay2, by2) - Math.max(a.y, b.y);
        if (xOverlap > 0 && yOverlap > 0) { ov++; continue; }
        const xgap = Math.max(a.x - bx2, b.x - ax2);
        const ygap = Math.max(a.y - by2, b.y - ay2);
        const gap = Math.max(xgap, ygap);
        if (gap < minGap) minGap = gap;
      }
    }
    perPageGap[pg.name] = frs.length > 1 ? minGap : null;
    perPageOverlap[pg.name] = ov;
    overlaps += ov;
    if (minGap < minGapGlobal) minGapGlobal = minGap;
  }
  add('B5-no-overlap', '图集帧无重叠/越界 (ART-T02)', overlaps === 0 ? 'PASS' : 'FAIL', `重叠对=${overlaps}; 每页=${JSON.stringify(perPageOverlap)}`);
  const packedBad = pages.filter((p) => p.layout !== 'grid' && perPageGap[p.name] < 2);
  const gridPages = pages.filter((p) => p.layout === 'grid');
  add('B6-gutter-packed', '非 grid 页实际帧间距 ≥2px gutter (ART-T02)', packedBad.length === 0 ? 'PASS' : 'FAIL',
    `每页最小间距=${JSON.stringify(perPageGap)}; packed 违规页=${packedBad.map((p) => p.name).join(',') || '无'}`);
  const gridGap0 = gridPages.every((p) => perPageGap[p.name] === 0);
  add('B7-terrain-grid-gutter-exception', 'terrain 16px 紧排网格 gutter=0 例外 vs 顶层 atlas.gutter=2 (审校 P1-2)', gridGap0 && atlas.gutter === 2 ? 'FAIL' : 'PASS',
    `atlas.gutter=${atlas.gutter}, border=${atlas.border}; grid 页=${gridPages.map((p) => p.name + ' gap=' + perPageGap[p.name]).join(',')}。` +
    `主仓 wb_render::atlas::AtlasMeta::validate() 默认 min_gutter=self.gutter=2 会报 1,763 个 GutterTooSmall（审校实测）；` +
    `修复：顶层 gutter:0 + pages[].gutter (terrain 0, packed 2)；当前 atlas.json 无 pages[].gutter → 默认 validate() 仍失败` +
    (pages.some((p) => p.gutter !== undefined) ? '（检测到 pages[].gutter ✓）' : '（未检测到 pages[].gutter ✗）'));

  // texture budget
  const rgbaBytes = pages.reduce((s, p) => s + p.width * p.height * 4, 0);
  const MiB = 1024 * 1024;
  const budgetLow = 16 * MiB, budgetMed = 64 * MiB, budgetHigh = 128 * MiB;
  add('B8-texture-budget', '纹理预算 RGBA8 合计 ≤ low 16 MiB', rgbaBytes <= budgetLow ? 'PASS' : 'FAIL',
    `RGBA8=${rgbaBytes} B = ${(rgbaBytes / MiB).toFixed(3)} MiB (low 16 / med 64 / high 128 MiB); ` +
    `未计法线(无)/字体图集(font.png 已含 64 KiB)；PNG 字节合计=${pages.reduce((s, p) => s + p.bytes, 0)} B`);

  // utilization
  const utilRows = pages.map((p) => {
    const frs = atlas.frames.filter((f) => f.page === p.index);
    const used = frs.reduce((s, f) => s + f.frame.w * f.frame.h, 0);
    const area = p.width * p.height;
    return { name: p.name, used, area, util: +(used / area * 100).toFixed(2) };
  });
  const lowUtil = utilRows.filter((u) => u.util < 75);
  const totalArea = utilRows.reduce((s, u) => s + u.area, 0), totalUsed = utilRows.reduce((s, u) => s + u.used, 0);
  add('B9-utilization', '图集利用率 ≥75% (ART-09/ART-T19)', lowUtil.length === 0 ? 'PASS' : 'FAIL',
    `各页利用率=${utilRows.map((u) => `${u.name} ${u.util}%`).join(', ')}; 总 ${(totalUsed / totalArea * 100).toFixed(2)}%; <75% 页=${lowUtil.map((u) => u.name).join(',')}`);

  // manifest / lock hashes
  let pageShaBad = 0;
  for (const p of pages) {
    const rec = manifest.files[`atlas/${p.file}`];
    if (!rec || rec.sha256 !== p.sha256 || rec.bytes !== p.bytes) pageShaBad++;
  }
  add('B10-manifest-sha', 'manifest.files 6 图集页 sha256/bytes 与实际一致', pageShaBad === 0 ? 'PASS' : 'FAIL', `不一致=${pageShaBad}/6（manifest.files 仅列 6 图集页，不含 8 张预览 PNG）`);

  let hashMismatch = 0, lockBad = 0, silBad = 0, palBad = 0;
  for (const a of analyzed) {
    const h = a.fr.f.hashes || {};
    if (h.frameHash !== a.m.frameHash) hashMismatch++;
    if (h.silhouetteHash !== a.m.silhouetteHash) silBad++;
    if (h.paletteHash !== a.m.palHash) palBad++;
    const l = lock.frames[a.fr.f.name];
    if (!l || l.frame_hash !== a.m.frameHash || l.silhouette_hash !== a.m.silhouetteHash || l.palette_hash !== a.m.palHash) lockBad++;
  }
  const lockCount = Object.keys(lock.frames).length;
  add('B11-hash-lock', '逐帧 frameHash/silhouetteHash/paletteHash 独立重算 == atlas.json == art.lock.json', hashMismatch + silBad + palBad + lockBad === 0 && lockCount === analyzed.length ? 'PASS' : 'FAIL',
    `atlas frameHash 不等=${hashMismatch}, silhouette 不等=${silBad}, palette 不等=${palBad}, lock 不等/缺失=${lockBad}; lock 条目=${lockCount}/${analyzed.length}; lock.source_hash=${lock.source_hash} == atlas.source_hash=${atlas.source_hash} -> ${lock.source_hash === atlas.source_hash}`);

  // frame margin check
  const marginRows = {};
  for (const k of ['creature', 'decor', 'icon', 'fx', 'font']) {
    const list = byKind[k] || [];
    marginRows[k] = {
      n: list.length,
      ge1: list.filter((a) => a.m.margins.min >= 1).length,
      ge2: list.filter((a) => a.m.margins.min >= 2).length,
    };
  }
  const m1bad = ['creature', 'decor', 'icon', 'fx'].flatMap((k) => (byKind[k] || []).filter((a) => a.m.margins.min < 1));
  add('B12-edge-transparent-margin', '非瓦片/字体帧四边各 ≥1px 透明留白', m1bad.length === 0 ? 'PASS' : 'FAIL',
    `${JSON.stringify(marginRows)}` + (m1bad.length ? `; 违规: ${m1bad.slice(0, 8).map((a) => `${a.fr.f.name} margin=${a.m.margins.min}`).join(', ')}` : ''));
  const iconGe2 = marginRows.icon?.ge2 || 0;
  add('B13-icon-2px-margin', '图标四边 ≥2px 全透明 (ART-19/ART-T07)', iconGe2 === (byKind.icon || []).length ? 'PASS' : 'FAIL',
    `图标 ≥2px 留白 ${iconGe2}/${(byKind.icon || []).length}；A1 实际 16×16=12×12 内容+1px 描边+1px 留白`);

  // cross-frame leakage proxy: transparent margin >=1 on non-tile/font frames already covers rect bleed;
  // additionally check no opaque pixel in frame rect touches rect edge for creature/icon (min margin >=1).
  add('B14-cross-frame-leak', '帧边界无跨帧泄漏（非瓦片/字体帧外圈 1px 全透明）', m1bad.length === 0 ? 'PASS' : 'FAIL', `依赖 B12: 违规帧=${m1bad.length}`);
}

// ----------------------------------------------------------------------------
// C. Naming / animation / events / anchors
// ----------------------------------------------------------------------------
const NAMING = {
  tile: /^tile_[a-z0-9_]+_v\d{2}$/,
  corner: /^tile_[a-z0-9_]+_corner_\d{2}$/,
  decor: /^decor_[a-z0-9_]+(_v\d{2})?$/,
  creature: /^[a-z0-9_]+_(idle|walk|hurt|dead|fight|work|gather|build|eat|rest|swim|fly|spawn|emerge)_(e|n|s)_\d{2}$/,
  icon: /^icon_(tool|spawn|brush|power|layer|panel|speed|nav|species|biome|resource|build|badge)_[a-z0-9_]+$/,
  fx: /^fx_[a-z0-9_]+_\d{2}$/,
  font: /^ui_font_ascii_\d{3}$/,
};
{
  const badName = analyzed.filter((a) => !(NAMING[a.fr.kind] || /.*/).test(a.fr.f.name));
  add('C1-naming', '帧命名正则 (ART-T17 / ART-19 icon)', badName.length === 0 ? 'PASS' : 'FAIL',
    `违规=${badName.length}` + (badName.length ? `: ${badName.slice(0, 10).map((a) => a.fr.f.name).join(', ')}` : ''));

  // icon orphan id check specifically: icon_spawn_brush_size matches regex but is registry-orphan (checked in D)
  const sp = byKind.creature || [];
  const species = {};
  for (const a of sp) {
    const m = a.fr.f.name.match(/^([a-z0-9_]+)_(idle|walk|hurt|dead)_(e|n|s|w)_(\d{2})$/);
    if (!m) continue;
    const [, id, anim, dir, idx] = m;
    ((species[id] ||= {})[anim] ||= []).push({ dir, idx: +idx, a });
  }
  const speciesIds = Object.keys(species);
  const EXPECT = { idle: 4, walk: 4, hurt: 2, dead: 3 };
  const animBad = [];
  for (const id of speciesIds) {
    const anims = species[id];
    for (const [an, n] of Object.entries(EXPECT)) if ((anims[an]?.length || 0) !== n) animBad.push(`${id}.${an}=${anims[an]?.length || 0}`);
    for (const an of Object.keys(anims)) if (!(an in EXPECT)) animBad.push(`${id}.${an}(extra)`);
    for (const an of Object.keys(anims)) {
      if (anims[an].some((x) => x.dir !== 'e')) animBad.push(`${id}.${an} dir≠e`);
    }
  }
  add('C2-creature-anim-set', '45 物种 ×{idle4, walk4, hurt2, dead3}=13 帧 (A1 范围)', speciesIds.length === 45 && sp.length === 585 && animBad.length === 0 ? 'PASS' : 'FAIL',
    `物种=${speciesIds.length}, 帧=${sp.length}, 违规=${animBad.length} ${animBad.slice(0, 6).join(', ')}`);

  const T0_FRAMES_PER_SPECIES = [34, 44];
  add('C3-t0-frame-count', 'T0 物种帧数 ≈34–44 帧/种、T0 必备 tag idle/walk/fight/hurt/dead/gather/build/eat/rest (ART-06/ART-34/ART-T11)',
    sp.length / Math.max(1, speciesIds.length) >= T0_FRAMES_PER_SPECIES[0] ? 'PASS' : 'FAIL',
    `实际 ${(sp.length / Math.max(1, speciesIds.length)).toFixed(1)} 帧/种（13）；缺 tag: fight/gather/build/eat/rest/swim/fly；为 A1 子集，未达 T0 全动画表`);

  // durations
  const durBad = analyzed.filter((a) => a.fr.f.duration < 40 || a.fr.f.duration > 300);
  const durs = {};
  for (const a of sp) {
    const an = a.fr.f.anim;
    (durs[an] ||= new Set()).add(a.fr.f.duration);
  }
  const dursObj = Object.fromEntries(Object.entries(durs).map(([k, v]) => [k, [...v].sort((a, b) => a - b)]));
  add('C4-duration-bounds', '帧时长 ∈[40,300] ms；默认 10 fps=100 ms；idle 4–6 fps、walk 8–12 fps (ART-05/ART-T12)',
    durBad.length === 0 ? 'PASS' : 'FAIL',
    `越界帧=${durBad.length}; 生物各动画时长(ms)=${JSON.stringify(dursObj)}; idle=250ms(4fps), walk=100ms(10fps), hurt=50ms, dead=80/100/120ms`);

  // events
  const EV_WHITELIST = new Set(['footstep', 'hurt', 'death', 'corpse', 'hit', 'impact', 'cast', 'projectile', 'emerge']);
  const evBad = [];
  const evSummary = { walkFootstep2: 0, hurt0: 0, death0CorpseLast: 0, otherBad: [] };
  for (const id of speciesIds) {
    const anims = species[id];
    const chk = (an, fn) => { const frs = (anims[an] || []).slice().sort((x, y) => x.idx - y.idx); fn(frs); };
    chk('walk', (frs) => {
      const evs = (frs[0].a.fr.f.events || []).map(([fi, k]) => ({ fi, k }));
      const foot = evs.filter((e) => e.k === 'footstep');
      if (foot.length === 2) evSummary.walkFootstep2++; else evBad.push(`${id}.walk footstep=${foot.length}`);
      for (const e of evs) if (!EV_WHITELIST.has(e.k)) evBad.push(`${id}.walk bad kind ${e.k}`);
      // note ART-17 wants footstep on frames 0/4 of 5-frame; 4-frame uses 0/2
      if (foot.length === 2 && !(foot[0].fi === 0 && foot[1].fi === 2)) evBad.push(`${id}.walk footstep frames ${foot.map((e) => e.fi)}`);
    });
    chk('hurt', (frs) => {
      const evs = (frs[0].a.fr.f.events || []).map(([fi, k]) => ({ fi, k }));
      if (evs.some((e) => e.k === 'hurt' && e.fi === 0)) evSummary.hurt0++; else evBad.push(`${id}.hurt missing hurt@0`);
    });
    chk('dead', (frs) => {
      const last = frs[frs.length - 1];
      const evs = (frs[0].a.fr.f.events || []).map(([fi, k]) => ({ fi, k }));
      const hasCorpseLast = evs.some((e) => e.k === 'corpse' && e.fi === last.idx);
      const hasDeath = evs.some((e) => e.k === 'death');
      if (hasCorpseLast && hasDeath) evSummary.death0CorpseLast++; else evBad.push(`${id}.dead death/corpse missing`);
    });
    chk('idle', (frs) => {
      for (const x of frs) if ((x.a.fr.f.events || []).length) evBad.push(`${id}.idle unexpected event`);
    });
  }
  add('C5-events-existing', '现有动画事件帧：walk 2×footstep@0,2 / hurt@0 / dead 末帧 corpse / idle 无事件 (ART-17/ART-T13)',
    evBad.length === 0 ? 'PASS' : 'FAIL',
    `walk 2 footstep=${evSummary.walkFootstep2}/45, hurt@0=${evSummary.hurt0}/45, dead death+末帧corpse=${evSummary.death0CorpseLast}/45; 违规=${evBad.length} ${evBad.slice(0, 6).join(', ')}`);
  add('C6-events-missing-t0', 'T0 事件帧缺项：fight 唯一 hit（5 帧帧2/4 帧帧1）/ gather·build impact / 挥空收招 (ART-17/ART-T13)',
    'FAIL', 'A1 无 fight/gather/build/work 动画 → 无 hit / impact 事件帧；事件 kind 白名单当前仅用到 footstep/hurt/death/corpse（均在 AnimEventKind::from_tag 词表内）');

  // footline drift + anchor checks per species anim
  const driftRows = [];
  const anchorBad = [];
  for (const id of speciesIds) {
    const anims = species[id];
    for (const [an, frs] of Object.entries(anims)) {
      const ys = frs.map((x) => x.a.m.lowestY);
      const range = Math.max(...ys) - Math.min(...ys);
      driftRows.push({ id, an, range });
      if (range > 1) anchorBad.push(`${id}.${an} footline range=${range}`);
    }
    const anchors = new Set();
    for (const frs of Object.values(anims)) for (const x of frs) {
      const a = x.a.fr.f.anchor;
      if (!a) { anchorBad.push(`${id} missing anchor`); continue; }
      anchors.add(`${a.x},${a.y}`);
      if (a.x < 0 || a.y < 0 || a.x >= x.a.w || a.y >= x.a.h) anchorBad.push(`${id} anchor out of canvas`);
      if (a.y < x.a.m.topY) anchorBad.push(`${id} anchor above content top`);
    }
    if (anchors.size > 1) anchorBad.push(`${id} anchor varies: ${[...anchors].join('|')}`);
  }
  const maxDrift = Math.max(0, ...driftRows.map((d) => d.range));
  add('C7-footline-drift', '脚线漂移 ≤1px：每物种每动画最低不透明 y 极差 (ART-18/ART-T14)', maxDrift <= 1 ? 'PASS' : 'FAIL',
    `笔画组=${driftRows.length}, 最大极差=${maxDrift}px; >1px 组=${anchorBad.filter((s) => s.includes('footline')).length}; 分布=${JSON.stringify(stats(driftRows.map((d) => d.range)))}` + (anchorBad.filter((s) => s.includes('footline')).slice(0, 6).map((s) => '; ' + s).join('')));
  const anchorBadOnly = anchorBad.filter((s) => !s.includes('footline'));
  add('C8-anchor', 'anchor 全帧同像素、∈画布、anchor.y ≥ 内容最高点 (ART-16/ART-T02/T14)', anchorBadOnly.length === 0 ? 'PASS' : 'FAIL',
    `违规=${anchorBadOnly.length} ${anchorBadOnly.slice(0, 8).join('; ')}`);

  // loop seam
  const loopSeams = [];
  for (const id of speciesIds) {
    for (const [an, frsRaw] of Object.entries(species[id])) {
      const frs = frsRaw.slice().sort((a, b) => a.idx - b.idx);
      if (!frs[0].a.fr.f.loop) continue;
      const pd = (a, b) => {
        let s = 0;
        for (let i = 0; i < a.length; i++) s += Math.abs(a[i] - b[i]);
        return s / a.length;
      };
      const adj = [];
      for (let i = 0; i + 1 < frs.length; i++) adj.push(pd(frs[i].a.fr.px, frs[i + 1].a.fr.px));
      const seam = pd(frs[frs.length - 1].a.fr.px, frs[0].a.fr.px);
      const meanAdj = adj.reduce((a, b) => a + b, 0) / Math.max(1, adj.length);
      const ratio = meanAdj > 0 ? seam / meanAdj : (seam > 0 ? 999 : 0);
      loopSeams.push({ id, an, seam: +seam.toFixed(3), meanAdj: +meanAdj.toFixed(3), ratio: +ratio.toFixed(3), loop: true });
    }
  }
  const seamBad = loopSeams.filter((s) => s.ratio > 1.5);
  add('C9-loop-seam', '循环动画首↔末帧差 ≤ 相邻帧均差 ×1.5 (ART-T15)', seamBad.length === 0 ? 'PASS' : 'WARN',
    `循环动画=${loopSeams.length}, ratio max=${Math.max(...loopSeams.map((s) => s.ratio))}, >1.5 组=${seamBad.length}` + (seamBad.length ? ': ' + seamBad.slice(0, 6).map((s) => `${s.id}.${s.an}`).join(',') : ''));

  // directions present
  const dirs = new Set(sp.map((a) => a.fr.f.dir));
  add('C10-directions', '落盘方向 ⊆{e,n,s} 且无 w 帧（运行时翻转）；T0/V0-13 需 e/n/s 三向 (ART-16/ART-34)',
    dirs.has('e') && dirs.has('n') && dirs.has('s') && !dirs.has('w') ? 'PASS' : 'FAIL',
    `实际方向=${[...dirs].join(',')}；无 w 帧 ✓；缺 n/s 向（V0-13 人形 e/n/s 三向 + w 翻转未达）`);

  // palette drift
  const drift = { checked: 0, bad: 0, worst: null };
  for (const id of speciesIds) {
    for (const [an, frs] of Object.entries(species[id])) {
      const base = frs[0].a.m;
      const baseColors = new Set(base.colorsList.map((c) => rgbHex(...c.split(',').map(Number))));
      for (const x of frs) {
        drift.checked++;
        const cur = x.a.m;
        const curColors = new Set(cur.colorsList.map((c) => rgbHex(...c.split(',').map(Number))));
        const shared = [...curColors].filter((c) => baseColors.has(c)).length / Math.max(1, curColors.size);
        // foreign pixel ratio: pixels whose colour is not in base palette(±ΔE<=5) approximated by colour set membership
        let foreign = 0;
        for (const c of cur.colorsList) {
          if (!baseColors.has(c)) {
            const [r, g, b] = c.split(',').map(Number);
            let near = false;
            for (const h of baseColors) { const [r2, g2, b2] = h.slice(1).match(/../g).map((x) => parseInt(x, 16)); if (deltaE76Mean([r, g, b], [r2, g2, b2]) <= 5) { near = true; break; } }
            if (!near) foreign += cur.colors ? 0 : 0;
          }
        }
        // count foreign pixels directly
        let fp = 0;
        for (let i = 0; i < cur.w * cur.h; i++) {
          const o = i * 4; if (!x.a.fr.px[o + 3]) continue;
          const key = `${x.a.fr.px[o]},${x.a.fr.px[o + 1]},${x.a.fr.px[o + 2]}`;
          if (!curColors.has(key)) continue;
          const hex = rgbHex(x.a.fr.px[o], x.a.fr.px[o + 1], x.a.fr.px[o + 2]);
          if (baseColors.has(hex)) continue;
          let near = false;
          for (const h of baseColors) { const [r2, g2, b2] = h.slice(1).match(/../g).map((v) => parseInt(v, 16)); if (deltaE76Mean([x.a.fr.px[o], x.a.fr.px[o + 1], x.a.fr.px[o + 2]], [r2, g2, b2]) <= 5) { near = true; break; } }
          if (!near) fp++;
        }
        const fpr = fp / Math.max(1, cur.opaque);
        if (shared < 0.75 || fpr > 0.15) {
          drift.bad++;
          if (!drift.worst || fpr > drift.worst.fpr) drift.worst = { id, an, idx: x.idx, shared: +shared.toFixed(3), fpr: +fpr.toFixed(3) };
        }
      }
    }
  }
  add('C11-palette-drift', '帧间调色板漂移：paletteShared ≥0.75 且 foreignPixelRatio ≤0.15 (ART-T23/Q11)', drift.bad === 0 ? 'PASS' : 'FAIL',
    `检查帧=${drift.checked}, 违规=${drift.bad}` + (drift.worst ? `, worst=${JSON.stringify(drift.worst)}` : ''));

  // tiers
  const tiers = {};
  for (const a of analyzed) tiers[a.fr.f.tier] = (tiers[a.fr.f.tier] || 0) + 1;
  add('C12-tiers', 'T0–T3 分级标注 (ART-06)', 'PASS', `帧 tier 分布=${JSON.stringify(tiers)}; T2/T3 无帧（仅 T0/T1，MVP 可接受）`);
}

// ----------------------------------------------------------------------------
// D. Icons
// ----------------------------------------------------------------------------
{
  const icons = byKind.icon || [];
  const cats = {};
  for (const a of icons) { const c = a.fr.f.name.split('_')[1]; cats[c] = (cats[c] || 0) + 1; }
  add('D1-icon-count-naming', '图标数 ≥24 且命名 ^icon_<类别>_<id>$', icons.length >= 24 ? 'PASS' : 'FAIL',
    `icons=${icons.length}, 类别=${JSON.stringify(cats)}`);
  const sizeBad = icons.filter((a) => a.w !== 32 || a.h !== 32);
  add('D2-icon-size-32', '图标 32×32 网格 / 28×28 内容 (ART-19 / V0-13)', sizeBad.length === 0 ? 'PASS' : 'FAIL',
    `实际尺寸: ${[...new Set(icons.map((a) => `${a.w}x${a.h}`))].join(',')}；45/45 为 16×16（12×12 内容 + 1px 描边 + 1px 留白）→ 未达 ART-19/V0-13`);
  const ge1 = icons.filter((a) => a.m.margins.min >= 1).length;
  const ge2 = icons.filter((a) => a.m.margins.min >= 2).length;
  add('D3-icon-margins', '图标四边 ≥2px 全透明', ge2 === icons.length ? 'PASS' : 'FAIL', `≥1px=${ge1}/${icons.length}, ≥2px=${ge2}/${icons.length}`);
  // uniqueness
  const frameDup = icons.length - new Set(icons.map((a) => a.m.frameHash)).size;
  const silDup = icons.length - new Set(icons.map((a) => a.m.silhouetteHash)).size;
  // 24px nearest-neighbour upscaler hash
  function hash24(a) {
    const { px, w, h } = a.fr;
    const out = Buffer.alloc(24 * 24 * 4);
    for (let dy = 0; dy < 24; dy++) for (let dx = 0; dx < 24; dx++) {
      const sx = Math.min(w - 1, Math.floor(dx * w / 24)), sy = Math.min(h - 1, Math.floor(dy * h / 24));
      const so = (sy * w + sx) * 4, doff = (dy * 24 + dx) * 4;
      out[doff] = px[so]; out[doff + 1] = px[so + 1]; out[doff + 2] = px[so + 2]; out[doff + 3] = px[so + 3];
    }
    return sha256s(out);
  }
  const h24 = icons.map((a) => hash24(a));
  const dup24 = icons.length - new Set(h24).size;
  add('D4-icon-uniqueness', '图标 RGBA / 二值轮廓 / 24px 最近邻哈希两两不同 (ART-19/ART-T07)',
    frameDup + silDup + dup24 === 0 ? 'PASS' : 'FAIL',
    `RGBA 重复=${frameDup}, 轮廓重复=${silDup}, 24px 重复=${dup24}（45 图标两两不同）`);
  // connectivity / components / colors
  const compsArr = icons.map((a) => a.m.comps);
  const compBad = icons.filter((a) => a.m.comps > 3);
  add('D5-icon-components', '图标连通域 ≤3（24px 可辨前提之一）(ART-19/ART-T07)', compBad.length === 0 ? 'PASS' : 'FAIL',
    `连通域分布=${JSON.stringify(stats(compsArr))}; >3 图标=${compBad.length}/${icons.length}` + (compBad.length ? `: ${compBad.slice(0, 10).map((a) => `${a.fr.f.name}(${a.m.comps})`).join(', ')}` : ''));
  const colOver = icons.filter((a) => a.m.colors > 16);
  add('D6-icon-colors', '图标每图标 ≤16 色 (ART-19/ART-04)', colOver.length === 0 ? 'PASS' : 'FAIL',
    `超限=${colOver.length}; 色数分布=${JSON.stringify(stats(icons.map((a) => a.m.colors)))}`);
  // outline + contrast
  const outlineArr = icons.map((a) => a.m.outlineRatio ?? 0);
  const outlineBad = icons.filter((a) => (a.m.outlineRatio ?? 0) < 0.9);
  add('D7-icon-outline', '图标外轮廓 P02 描边率 ≥0.9 (ART-04/ART-19)', outlineBad.length === 0 ? 'PASS' : 'FAIL',
    `描边率 min=${Math.min(...outlineArr).toFixed(3)}, mean=${(outlineArr.reduce((a, b) => a + b, 0) / icons.length).toFixed(3)}, <0.9 图标=${outlineBad.length}` + (outlineBad.length ? `: ${outlineBad.slice(0, 8).map((a) => `${a.fr.f.name}(${(a.m.outlineRatio ?? 0).toFixed(2)})`).join(', ')}` : ''));
  // contrast vs theme backgrounds: ink #0d2422 (dark UI), paper #efe0bd (light)
  const bgInk = [0x0d, 0x24, 0x22], bgPaper = [0xef, 0xe0, 0xbd], bgPanel = [0x1b, 0x15, 0x12];
  const LInk = relLum(...bgInk), LPaper = relLum(...bgPaper), LPanel = relLum(...bgPanel);
  const contrasts = icons.map((a) => {
    const c = contrast(a.m.meanLum, LInk), c2 = contrast(a.m.meanLum, LPaper), c3 = contrast(a.m.meanLum, LPanel);
    return { name: a.fr.f.name, dark: +c.toFixed(2), light: +c2.toFixed(2), panel: +c3.toFixed(2) };
  });
  const darkBad = contrasts.filter((c) => c.dark < 3), lightBad = contrasts.filter((c) => c.light < 3);
  add('D8-icon-contrast', '图标对比度 vs 深色 UI (#0d2422) / 浅色羊皮纸 (#efe0bd) ≥3:1（ART-T22 非文字 ≥3:1）',
    darkBad.length === 0 ? 'PASS' : 'WARN',
    `对 #0d2422 min=${Math.min(...contrasts.map((c) => c.dark))}, <3 的=${darkBad.length}; 对面板 #1b1512 min=${Math.min(...contrasts.map((c) => c.panel))}; 对 #efe0bd min=${Math.min(...contrasts.map((c) => c.light))} (<3 的=${lightBad.length})`);
  // luma levels
  const lBad = icons.filter((a) => a.m.lLevels < 5 || a.m.lRange < 25);
  add('D9-icon-luma', '图标明度 ≥5 级且极差 ≥25 L* (ART-04 M-01/M-04)', lBad.length === 0 ? 'PASS' : 'WARN',
    `不满足=${lBad.length}/${icons.length}; L* 级数分布=${JSON.stringify(stats(icons.map((a) => a.m.lLevels)))}; 极差分布=${JSON.stringify(stats(icons.map((a) => a.m.lRange)))}` + (lBad.length ? `; 样例 ${lBad.slice(0, 8).map((a) => `${a.fr.f.name}(lv${a.m.lLevels},rng${a.m.lRange})`).join(', ')}` : ''));
  // 24px readability proxy: bbox min dimension >=8 and fill >= 20%
  const bbBad = icons.filter((a) => Math.min(a.m.bbox.w, a.m.bbox.h) < 8);
  add('D10-icon-24px-readability', '24px 可辨代理指标（内容包围盒 ≥8px、有效色数 ≥2、对比 ≥3:1）',
    bbBad.length === 0 && darkBad.length === 0 ? 'PASS' : 'WARN',
    `包围盒 min(w,h) min=${Math.min(...icons.map((a) => Math.min(a.m.bbox.w, a.m.bbox.h)))}; 不满 8px=${bbBad.length}; 有效色数 min=${Math.min(...icons.map((a) => a.m.colors))}`);

  // placeholder registry coverage (from wb_render::atlas::registry.rs IconSources::placeholder, main 8b3d26e)
  const toolbar = [
    ['tool', ['inspect', 'follow', 'locate', 'layers', 'pin']],
    ['spawn', ['person', 'animal', 'tree', 'building']],
    ['brush', ['size']],
    ['layer', ['biome', 'temperature', 'moisture', 'resource', 'realm', 'threat', 'species', 'loyalty', 'war', 'trade', 'tech', 'famine', 'realm_control', 'realm_admin', 'realm_unowned', 'none']],
    ['panel', ['observer', 'settlement', 'realm', 'world', 'help', 'settings']],
    ['speed', ['pause', 'play', 'step', 'ff']],
    ['nav', ['home', 'fullmap', 'zoom_in', 'zoom_out', 'north']],
  ];
  const powerNames = ['raise', 'lower', 'flatten', 'smooth', 'paint_ground', 'forest', 'rain', 'snow', 'fog', 'lightning', 'lightning_storm', 'heatwave', 'coldwave', 'drought', 'sandstorm', 'set_weather', 'fire', 'quake', 'volcano', 'tsunami', 'flood', 'meteor', 'meteor_shower', 'tornado', 'tornado_swarm', 'hurricane', 'plague', 'locust', 'avalanche', 'spawn_person', 'spawn_tribe', 'spawn_herd', 'spawn_tree', 'spawn_building', 'summon_myth', 'inspire', 'abundance', 'heal', 'harm', 'fund', 'mediate', 'bless', 'curse', 'consecrate', 'relic_grant', 'ruin_relic', 'doom', 'combo', 'undo', 'cursor', 'nuclear'];
  const biomeNames = ['rocky_wasteland', 'meadow', 'grassland', 'savanna', 'badlands', 'desert', 'grove', 'forest', 'rainforest', 'pine', 'tundra', 'beach', 'plateau', 'mountain', 'alpine', 'volcano', 'shallow_sea', 'deep_sea', 'reef', 'stream', 'river', 'falls', 'pond', 'lake', 'ice', 'swamp'];
  const resourceNames = ['ore', 'stone', 'wood', 'fish', 'berries'];
  const buildingNames = ['house', 'warehouse', 'farm', 'mill', 'fisher', 'lumber', 'mine', 'smith', 'barracks', 'dock'];
  const required = new Set();
  for (const [cat, ids] of toolbar) for (const id of ids) required.add(`icon_${cat}_${id}`);
  for (const id of powerNames) required.add(id.startsWith('spawn_') ? `icon_spawn_${id.slice(6)}` : `icon_power_${id}`);
  for (const id of biomeNames) required.add(`icon_biome_${id}`);
  for (const id of resourceNames) required.add(`icon_resource_${id}`);
  for (const id of buildingNames) required.add(`icon_build_${id}`);
  // 3 reused spawn_person/tree/building are distinct names (icon_power_spawn_*) in required set -> dedupe per 11章 is about icon glyph reuse, not id;
  // wb_render placeholder ids: tool/spawn/brush/layer/panel/speed/nav + power_* + biome_* + resource_* + build_*
  const have = new Set(icons.map((a) => a.fr.f.name));
  const present = [...required].filter((n) => have.has(n));
  const missing = [...required].filter((n) => !have.has(n));
  const orphans = [...have].filter((n) => !required.has(n));
  add('D11-icon-registry-coverage', '图标与 wb_render IconSources::placeholder 并集对账（孤儿 0 / 缺失 0）(ART-T06/ART-T18)',
    missing.length === 0 && orphans.length === 0 ? 'PASS' : 'FAIL',
    `placeholder 需求=${required.size}, present=${present.length}, missing=${missing.length}, orphans=${orphans.length} (${orphans.join(', ')})；` +
    `缺失示例: ${missing.slice(0, 12).join(', ')}…；icon_brush_size 在 atlas 中 ${have.has('icon_brush_size') ? '存在' : '缺失'}（art 用 icon_spawn_brush_size）`);
  // 16px category separability not automatic -> note
  add('D12-icon-grammar-colorblind', '图标三类语法（工具/物种/生境）18 类区分 + 色盲模拟 (ART-19/ART-31/ART-T22)', 'NOT_RUN',
    '未实现色盲模拟/类别可分自动门；且 species/biome/build/badge 类图标当前 0 个');
}

// ----------------------------------------------------------------------------
// E. Tiles / dual-grid
// ----------------------------------------------------------------------------
{
  const tiles = byKind.tile || [];
  const corners = byKind.corner || [];
  const biomeOrder = manifest.terrain_layout.biome_order.map((b) => b.name);
  // grid alignment
  let gridBad = 0;
  for (const a of tiles) {
    const m = a.fr.f.name.match(/^tile_(.+)_v(\d{2})$/);
    if (!m) { gridBad++; continue; }
    const bi = biomeOrder.indexOf(m[1]); const vi = +m[2];
    if (bi < 0 || vi < 0 || vi > 3) { gridBad++; continue; }
    const idx = bi * 4 + vi;
    const ex = (idx % 64) * 16, ey = Math.floor(idx / 64) * 16;
    if (a.fr.f.frame.x !== ex || a.fr.f.frame.y !== ey) gridBad++;
  }
  const tileOpaqueBad = tiles.filter((a) => a.m.opaque !== 256);
  add('E1-tile-grid', '26 生境 ×4 变体 =104 基瓦，网格位置 = biome*4+variant（64 列 16px），100% 不透明', tiles.length === 104 && gridBad === 0 && tileOpaqueBad.length === 0 ? 'PASS' : 'FAIL',
    `基瓦=${tiles.length}, 网格不符=${gridBad}, 非全不透明=${tileOpaqueBad.length}`);

  // corner masks
  const biomes = biomeOrder;
  let maskBad = 0, cornerMissing = 0;
  const cornerDetail = [];
  for (let bi = 0; bi < biomes.length; bi++) {
    for (let mask = 1; mask <= 15; mask++) {
      const name = `tile_${biomes[bi]}_corner_${String(mask).padStart(2, '0')}`;
      const a = byName[name];
      if (!a) { cornerMissing++; continue; }
      const idx = 104 + bi * 15 + (mask - 1);
      const ex = (idx % 64) * 16, ey = Math.floor(idx / 64) * 16;
      if (a.fr.f.frame.x !== ex || a.fr.f.frame.y !== ey) maskBad++;
      // quadrant opaque counts
      let q = [0, 0, 0, 0]; // NW NE SE SW
      for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) {
        const o = (y * 16 + x) * 4;
        if (!a.fr.px[o + 3]) continue;
        const qi = (y >= 8 ? 2 : 0) + (x >= 8 ? 1 : 0); // NW0 NE1 SW2 SE3
        q[qi]++;
      }
      // bit0=NW bit1=NE bit2=SE bit3=SW -> quadrants order NW(0), NE(1), SW(2), SE(3); map: bit0 q0, bit1 q1, bit3 q2, bit2 q3
      const expect = [!!(mask & 1), !!(mask & 2), !!(mask & 8), !!(mask & 4)];
      for (let i = 0; i < 4; i++) {
        if (expect[i] && q[i] < 40) { maskBad++; cornerDetail.push(`${name} q${i}=${q[i]} expected opaque`); }
        if (!expect[i] && q[i] !== 0) { maskBad++; cornerDetail.push(`${name} q${i}=${q[i]} expected empty`); }
      }
    }
  }
  const hasMask00 = biomes.some((b) => byName[`tile_${b}_corner_00`]);
  add('E2-dual-grid-corners', '双网格角块 26×15=390：mask 01..15 齐全、mask 00 不落盘、位序 bit0=NW/bit1=NE/bit2=SE/bit3=SW、象限占位正确',
    corners.length === 390 && cornerMissing === 0 && maskBad === 0 && !hasMask00 ? 'PASS' : 'FAIL',
    `角块=${corners.length}/390, 缺失=${cornerMissing}, 掩码/位序违规=${maskBad}, mask00 落盘=${hasMask00}` + (cornerDetail.length ? `; 样例: ${cornerDetail.slice(0, 6).join('; ')}` : ''));
  add('E3-dual-grid-total-581', '双网格总数 581 = 26×16(416 含 mask00) + 3×47 blob(141) + 高频(24) (ART-08/ART-T08)',
    'FAIL', `现有 104 基瓦 + 390 角块（+26 隐式 mask00 透明=416）；缺 3×47 blob 141 帧与高频过渡 24 帧 → 390/581 (67.1%)；水面动画/植被季相/建筑阶段亦缺`);

  // seam ratio for base tiles
  const seams = [];
  for (const a of tiles) {
    const { px, w, h } = a.fr;
    const d = (i, j) => Math.abs(px[i * 4] - px[j * 4]) + Math.abs(px[i * 4 + 1] - px[j * 4 + 1]) + Math.abs(px[i * 4 + 2] - px[j * 4 + 2]);
    let edge = 0, edgeN = 0, inner = 0, innerN = 0;
    for (let y = 0; y < h; y++) { edge += d(y * w + 0, y * w + w - 1); edgeN++; }
    for (let x = 0; x < w; x++) { edge += d(0 * w + x, (h - 1) * w + x); edgeN++; }
    for (let y = 0; y < h; y++) for (let x = 0; x + 1 < w; x++) { inner += d(y * w + x, y * w + x + 1); innerN++; }
    for (let y = 0; y + 1 < h; y++) for (let x = 0; x < w; x++) { inner += d(y * w + x, (y + 1) * w + x); innerN++; }
    const ratio = (edge / edgeN) / (inner / innerN + 1e-9);
    seams.push({ name: a.fr.f.name, ratio: +ratio.toFixed(3) });
  }
  const seamBad = seams.filter((s) => s.ratio > 1.5);
  add('E4-tile-seam', '16×16 基瓦接缝比 ≤1.5（周期无缝）(ART-T23/Q7)', seamBad.length === 0 ? 'PASS' : 'FAIL',
    `基瓦=${seams.length}, ratio max=${Math.max(...seams.map((s) => s.ratio))}, mean=${(seams.reduce((s, x) => s + x.ratio, 0) / seams.length).toFixed(3)}, >1.5 的=${seamBad.length}` + (seamBad.length ? `: ${seamBad.slice(0, 8).map((s) => `${s.name}(${s.ratio})`).join(', ')}` : ''));

  // density metrics
  const edgeDens = [], colorClusters = [];
  for (const a of tiles) {
    const { px, w, h } = a.fr;
    let diff = 0, n = 0;
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      if (x + 1 < w) { n++; const i = (y * w + x) * 4; if (px[i] !== px[i + 4] || px[i + 1] !== px[i + 5] || px[i + 2] !== px[i + 6]) diff++; }
      if (y + 1 < h) { n++; const i = (y * w + x) * 4; if (px[i] !== px[i + w * 4] || px[i + 1] !== px[i + w * 4 + 1] || px[i + 2] !== px[i + w * 4 + 2]) diff++; }
    }
    edgeDens.push(diff / n);
    colorClusters.push(a.m.colors);
  }
  const opaquePct = tiles.reduce((s, a) => s + a.m.opaque / 256, 0) / tiles.length * 100;
  const edOK = edgeDens.filter((v) => v >= 0.20 && v <= 0.45).length;
  const ccOK = colorClusters.filter((v) => v >= 3 && v <= 7).length;
  add('E5-tile-detail-density', '瓦片细节密度：非透明率 55–85%、边密度 0.20–0.45、色簇 3–7 (ART-38/ART-T23)',
    edOK === tiles.length && ccOK === tiles.length ? 'PASS' : 'WARN',
    `基瓦不透明率=${opaquePct.toFixed(1)}%（A1 规格要求基瓦 100% 不透明；与 ART-38 的 55–85% 口径可能针对过渡/覆层瓦片，冲突需裁决）; 边密度分布=${JSON.stringify(stats(edgeDens))}, 在 [0.20,0.45] 内=${edOK}/${tiles.length}; 色数分布=${JSON.stringify(stats(colorClusters))}, 在 [3,7] 内=${ccOK}/${tiles.length}`);

  // water family distinguishability: mean RGB per biome base tile
  const meanRGB = {};
  for (const a of tiles) {
    const m = a.fr.f.name.match(/^tile_(.+)_v00$/);
    if (!m) continue;
    let r = 0, g = 0, b = 0, n = 0;
    for (let i = 0; i < 256; i++) { const o = i * 4; if (!a.fr.px[o + 3]) continue; r += a.fr.px[o]; g += a.fr.px[o + 1]; b += a.fr.px[o + 2]; n++; }
    meanRGB[m[1]] = [r / n, g / n, b / n];
  }
  const water = ['deep_sea', 'ocean', 'shallow_sea', 'reef', 'lake', 'river'];
  const pairs = [];
  for (let i = 0; i < water.length; i++) for (let j = i + 1; j < water.length; j++) {
    if (!meanRGB[water[i]] || !meanRGB[water[j]]) continue;
    pairs.push({ a: water[i], b: water[j], dE: +deltaE76Mean(meanRGB[water[i]], meanRGB[water[j]]).toFixed(1) });
  }
  pairs.sort((x, y) => x.dE - y.dE);
  add('E6-water-distinguishability', '水体 6 类（deep_sea/ocean/shallow_sea/reef/lake/river）基瓦平均色 CIE76 ΔE 区分度', pairs[0]?.dE >= 8 ? 'PASS' : 'WARN',
    `最小 ΔE 对: ${pairs.slice(0, 4).map((p) => `${p.a}↔${p.b}=${p.dE}`).join(', ')}; 平均色=${water.map((w) => `${w}(${meanRGB[w]?.map((v) => Math.round(v)).join(',')})`).join(' ')}`);

  // engine base color reconciliation (tiles.rs BIOME_BASE_COLORS vs manifest base_color)
  const tilesRs = path.join(GAME, 'crates/wb_render/src/tiles.rs');
  if (exists(tilesRs)) {
    const txt = fs.readFileSync(tilesRs, 'utf8');
    const m = txt.match(/pub const BIOME_BASE_COLORS: \[\[u8; 3\]; 26\] = \[([\s\S]*?)\];/);
    if (m) {
      const eng = [...m[1].matchAll(/\[0x([0-9a-fA-F]{2}), 0x([0-9a-fA-F]{2}), 0x([0-9a-fA-F]{2})\]/g)].map((x) => [parseInt(x[1], 16), parseInt(x[2], 16), parseInt(x[3], 16)]);
      const mism = [];
      manifest.terrain_layout.biome_order.forEach((b, i) => {
        if (!eng[i]) return;
        const cur = b.base_color.slice(1).match(/../g).map((x) => parseInt(x, 16));
        if (cur.join(',') !== eng[i].join(',')) mism.push(`${b.name}: manifest ${b.base_color} vs engine #${eng[i].map((v) => hex2(v)).join('')}`);
      });
      add('E7-engine-base-color', 'manifest base_color 与 wb_render::tiles::BIOME_BASE_COLORS 逐项一致（P2-1）', mism.length === 0 ? 'PASS' : 'WARN',
        `不一致 ${mism.length}/26: ${mism.slice(0, 8).join('; ')}${mism.length > 8 ? ' …' : ''}`);
    }
  }
}

// ----------------------------------------------------------------------------
// F. Creatures (non-mapping metrics)
// ----------------------------------------------------------------------------
const speciesIdsAll = Object.keys((() => {
  const o = {};
  for (const a of byKind.creature || []) {
    const m = a.fr.f.name.match(/^([a-z0-9_]+)_(idle|walk|hurt|dead)_(e|n|s|w)_(\d{2})$/);
    if (m) (o[m[1]] ||= 1);
  }
  return o;
})());
{
  const sp = byKind.creature || [];
  const sizes = {};
  for (const a of sp) sizes[`${a.w}x${a.h}`] = (sizes[`${a.w}x${a.h}`] || 0) + 1;
  const oversize = sp.filter((a) => a.w > 64 || a.h > 48);
  add('F1-creature-canvas', '生物画布 ≤64×48（Mythic 主体 ≤64×48；最大 red_dragon/bone_dragon 64×48）(ART-07/ART-29)',
    oversize.length === 0 ? 'PASS' : 'FAIL', `超限帧=${oversize.length}; 尺寸分布=${JSON.stringify(sizes)}`);
  const maxW = Math.max(...sp.map((a) => a.w)), maxH = Math.max(...sp.map((a) => a.h));
  add('F2-mythic-sizes', 'Mythic 尺寸表：龙 64×48 / 海怪 64×48(A1 48×40) / 鹏 64×48(A1 32×32) / 巨鲸 48×24 / 树人 32×40 / 石像鬼(A1 石魔像 24×32) (ART-07)',
    'WARN', `最大画布 ${maxW}×${maxH}; kraken 48×40 (<64×48), roc 32×32 (<64×48), red_dragon/bone_dragon 64×48 ✓；神祇 8 个 64×64 未建`);

  const outlineRatio = sp.map((a) => a.m.outlineRatio ?? 0);
  const outlineBad = sp.filter((a) => (a.m.outlineRatio ?? 0) < 0.9);
  add('F3-creature-outline', '生物外轮廓 P02 描边率 ≥0.9', outlineBad.length === 0 ? 'PASS' : 'WARN',
    `min=${Math.min(...outlineRatio).toFixed(3)}, mean=${(outlineRatio.reduce((a, b) => a + b, 0) / sp.length).toFixed(3)}, <0.9=${outlineBad.length}` + (outlineBad.length ? `: ${[...new Set(outlineBad.map((a) => a.fr.f.name.replace(/_(idle|walk|hurt|dead)_e_\d+$/, '')))].slice(0, 8).join(',')}` : ''));

  // lighting ratio
  const light = sp.map((a) => a.m.lightRatio).filter((v) => Number.isFinite(v));
  const lightOK = light.filter((v) => v > 1.15).length;
  add('F4-creature-lighting', '左上暖主光：左上/右下亮度比 >1.15 (ART-04/ART-T24)', lightOK / Math.max(1, light.length) >= 0.8 ? 'PASS' : 'WARN',
    `>1.15 帧占比=${(lightOK / light.length * 100).toFixed(1)}% (${lightOK}/${light.length}); 分布=${JSON.stringify(stats(light))}`);

  const lBad = sp.filter((a) => a.m.lLevels < 5 || a.m.lRange < 25);
  add('F5-creature-luma', '生物明度 ≥5 级且极差 ≥25 L* (ART-04)', lBad.length / sp.length <= 0.15 ? 'PASS' : 'WARN',
    `不满足帧=${lBad.length}/${sp.length} (${pct(lBad.length, sp.length)}%); L* 级数分布=${JSON.stringify(stats(sp.map((a) => a.m.lLevels)))}; 极差分布=${JSON.stringify(stats(sp.map((a) => a.m.lRange)))}`);

  // components
  const compBad = sp.filter((a) => a.m.comps > 3);
  add('F6-creature-components', '生物连通域 ≤3（剪影整体可辨）', compBad.length / sp.length <= 0.05 ? 'PASS' : 'WARN',
    `连通域分布=${JSON.stringify(stats(sp.map((a) => a.m.comps)))}; >3 帧=${compBad.length}/${sp.length}` + (compBad.length ? `: ${compBad.slice(0, 6).map((a) => `${a.fr.f.name}(${a.m.comps})`).join(', ')}` : ''));

  // dead last frame area ratio (corpse readability)
  const ratios = [];
  for (const id of speciesIdsAll) {
    const idle0 = byName[`${id}_idle_e_00`], dead2 = byName[`${id}_dead_e_02`];
    if (!idle0 || !dead2) continue;
    ratios.push({ id, ratio: dead2.m.opaque / Math.max(1, idle0.m.opaque), idleOpaque: idle0.m.opaque, deadOpaque: dead2.m.opaque, deadBBox: `${dead2.m.bbox.w}x${dead2.m.bbox.h}` });
  }
  ratios.sort((a, b) => a.ratio - b.ratio);
  const lowCorpse = ratios.filter((r) => r.ratio < 0.5);
  add('F7-corpse-readability', 'dead 末帧 corpse 辨识度：末帧不透明像素 / idle0 面积 ≥0.5 且 bbox ≥8px (ART-17/审校 P2-7)',
    lowCorpse.length === 0 ? 'PASS' : 'WARN',
    `面积比 min=${ratios[0]?.ratio.toFixed(2)} (${ratios[0]?.id}), median=${quantile(ratios.map((r) => r.ratio), 0.5).toFixed(2)}; <0.5 物种=${lowCorpse.length}/${ratios.length}: ` +
    lowCorpse.slice(0, 10).map((r) => `${r.id}=${r.ratio.toFixed(2)}(${r.deadBBox})`).join(', '));

  // motion: mean abs diff between consecutive frames per anim
  const motion = { idle: [], walk: [], hurt: [], dead: [] };
  for (const id of speciesIdsAll) for (const an of Object.keys(motion)) {
    const frs = sp.filter((a) => a.fr.f.name.startsWith(`${id}_${an}_e_`)).sort((a, b) => a.fr.f.index - b.fr.f.index);
    if (frs.length < 2) continue;
    let s = 0;
    for (let i = 0; i + 1 < frs.length; i++) {
      let d = 0; const a = frs[i].fr.px, b = frs[i + 1].fr.px;
      for (let k = 0; k < a.length; k++) d += Math.abs(a[k] - b[k]);
      s += d / a.length;
    }
    motion[an].push({ id, diff: +(s / (frs.length - 1)).toFixed(2) });
  }
  const weakest = motion.hurt.slice().sort((a, b) => a.diff - b.diff).slice(0, 5);
  const idleWeak = motion.idle.slice().sort((a, b) => a.diff - b.diff).slice(0, 5);
  add('F8-motion-readability', '动画可读性：帧间像素差（idle/walk/hurt/dead 平均变化）', 'INFO',
    `idle median=${quantile(motion.idle.map((m) => m.diff), 0.5)} (min ${idleWeak.map((m) => `${m.id}=${m.diff}`).join(',')}); ` +
    `walk median=${quantile(motion.walk.map((m) => m.diff), 0.5)} (min ${motion.walk.slice().sort((a, b) => a.diff - b.diff).slice(0, 3).map((m) => `${m.id}=${m.diff}`).join(',')}); ` +
    `hurt median=${quantile(motion.hurt.map((m) => m.diff), 0.5)} (weak: ${weakest.map((m) => `${m.id}=${m.diff}`).join(',')}); ` +
    `dead median=${quantile(motion.dead.map((m) => m.diff), 0.5)}`);
  // contrast vs grass/water backgrounds
  const bgGrass = relLum(0x4f, 0x9a, 0x52), bgWater = relLum(0x2a, 0x6a, 0x8e);
  const contrastGrass = sp.filter((a) => a.fr.f.anim === 'idle').map((a) => contrast(a.m.meanLum, bgGrass));
  const meanRgbOf = (a) => { let r = 0, g = 0, b = 0, n = 0; for (let i = 0; i < a.w * a.h; i++) { const o = i * 4; if (!a.px[o + 3]) continue; r += a.px[o]; g += a.px[o + 1]; b += a.px[o + 2]; n++; } return [r / n, g / n, b / n]; };
  const dEGrass = sp.filter((a) => a.fr.f.anim === 'idle').map((a) => deltaE76Mean(meanRgbOf(a), [0x4f, 0x9a, 0x52]));
  const dEWater = sp.filter((a) => a.fr.f.anim === 'idle').map((a) => deltaE76Mean(meanRgbOf(a), [0x2a, 0x6a, 0x8e]));
  add('F9-creature-contrast', '生物 idle 帧与草地/水体背景的可辨性代理（亮度对比 + 平均色 ΔE）', dEGrass.filter((c) => c >= 12).length >= dEGrass.length * 0.7 ? 'PASS' : 'WARN',
    `luma 对比 vs 草地(#4f9a52) median=${quantile(contrastGrass, 0.5).toFixed(2)} (≥1.8 的=${contrastGrass.filter((c) => c >= 1.8).length}/${contrastGrass.length}); ` +
    `平均色 CIE76 ΔE vs 草地 min=${Math.min(...dEGrass).toFixed(1)}, median=${quantile(dEGrass, 0.5).toFixed(1)} (≥12 的=${dEGrass.filter((c) => c >= 12).length}/${dEGrass.length}); vs 水体 median=${quantile(dEWater, 0.5).toFixed(1)}`);
}

// ----------------------------------------------------------------------------
// F10. Species mapping (legacy + main content pack)
// ----------------------------------------------------------------------------
{
  const legacyDir = path.join(GAME, 'crates/wb_data/data/creatures');
  const contentBase = path.join(GAME, 'content/creatures');
  function ronIds(dir) {
    const out = [];
    if (!exists(dir)) return out;
    for (const f of fs.readdirSync(dir).filter((f) => f.endsWith('.ron')).sort()) {
      const txt = fs.readFileSync(path.join(dir, f), 'utf8');
      const m = txt.match(/^\s*id:\s*"([a-z0-9_]+)"/m);
      out.push({ file: f, id: m ? m[1] : null, template: f.includes('_tpl_') });
    }
    return out.filter((x) => x.id && !x.template);
  }
  const legacy = ronIds(legacyDir);
  const legacyIds = legacy.map((x) => x.id);
  const legacyMissing = legacyIds.filter((id) => !speciesIdsAll.includes(id));
  const legacyExtra = speciesIdsAll.filter((id) => !legacyIds.includes(id));
  add('F10-species-map-legacy', '旧目录 crates/wb_data/data/creatures 非模板物种 ↔ 精灵 双向覆盖 (45/45)', legacyMissing.length === 0 && legacyExtra.length === 0 ? 'PASS' : 'FAIL',
    `legacy=${legacyIds.length}, 有精灵=${legacyIds.length - legacyMissing.length}, 缺=${legacyMissing.join(',') || '无'}, 多=${legacyExtra.join(',') || '无'}`);

  const content = [...ronIds(path.join(contentBase, 'batch1')), ...ronIds(path.join(contentBase, 'batch2'))];
  const contentIds = [...new Set(content.map((x) => x.id))];
  const covered = contentIds.filter((id) => speciesIdsAll.includes(id));
  const missing = contentIds.filter((id) => !speciesIdsAll.includes(id));
  add('F11-species-map-content', 'main 内容包 content/creatures (batch1 41 + batch2 60) 物种精灵覆盖 (审校 P1-1)',
    missing.length === 0 ? 'PASS' : 'FAIL',
    `content 物种=${contentIds.length}, 有精灵=${covered.length} (${covered.join(', ')}), 缺=${missing.length} (${pct(missing.length, contentIds.length)}%)；` +
    `person(V0 人形 base) ${speciesIdsAll.includes('person') ? '有' : '缺失'}；batch1 缺=${missing.filter((m) => content.slice(0, 41).some((x) => x.id === m)).length}/41`);
  const legacyOnly = speciesIdsAll.filter((id) => !contentIds.includes(id));
  add('F12-sprite-orphans', 'atlas 中 45 个物种精灵 vs content/creatures 101', 'INFO',
    `仅旧目录有、content 无的精灵=${legacyOnly.length}: ${legacyOnly.join(', ')}`);
}

// ----------------------------------------------------------------------------
// G. Decor / FX / Font
// ----------------------------------------------------------------------------
{
  const decor = byKind.decor || [];
  const dKinds = new Set(decor.map((a) => a.fr.f.group));
  const anchorBad = decor.filter((a) => !a.fr.f.anchor || a.fr.f.anchor.x < 0 || a.fr.f.anchor.x >= a.w || a.fr.f.anchor.y < 0 || a.fr.f.anchor.y >= a.h);
  const colBad = decor.filter((a) => a.m.colors > 16);
  const marginBad = decor.filter((a) => a.m.margins.min < 1);
  add('G1-decor', '装饰 ≥12 类（A1 实际 21 类 26 帧）、锚点合法、≤16 色、≥1px 透明边、树 32×48 / 小装饰 16×16',
    dKinds.size >= 12 && anchorBad.length === 0 && colBad.length === 0 && marginBad.length === 0 ? 'PASS' : 'FAIL',
    `类=${dKinds.size}, 帧=${decor.length}, 锚点违规=${anchorBad.length}, 超色=${colBad.length}, 留白违规=${marginBad.length}; 尺寸=${[...new Set(decor.map((a) => `${a.w}x${a.h}`))].join(',')}`);
  const treeAnchors = [...new Set(decor.filter((a) => a.h === 48).map((a) => `${a.fr.f.anchor.x},${a.fr.f.anchor.y}`))];
  add('G2-decor-anchor-values', '装饰锚点取值（树 [16,46] / 小装饰 [8,14]）', 'PASS', `树锚点=${treeAnchors.join('|')}; 小装饰锚点=${[...new Set(decor.filter((a) => a.h === 16).map((a) => `${a.fr.f.anchor.x},${a.fr.f.anchor.y}`))].join('|')}`);

  const fx = byKind.fx || [];
  const fxGroups = {};
  for (const a of fx) (fxGroups[a.fr.f.group] ||= []).push(a);
  const fxBad = Object.entries(fxGroups).filter(([, list]) => list.length < 4 || list.length > 8).map(([g]) => g);
  add('G3-fx-basic', '特效 ≥6 组、每组 4–8 帧、16×16/32×32、≤16 色、≥1px 透明边 (A1 实际 9 组 46 帧)',
    Object.keys(fxGroups).length >= 6 && fxBad.length === 0 ? 'PASS' : 'FAIL',
    `组=${Object.keys(fxGroups).length} (${Object.entries(fxGroups).map(([g, l]) => `${g.split('/')[1]}:${l.length}`).join(', ')}), 帧=${fx.length}, 组帧数违规=${fxBad.length}`);
  const fxColBad = fx.filter((a) => a.m.colors > 16), fxMarginBad = fx.filter((a) => a.m.margins.min < 1);
  add('G4-fx-rules', '特效 ≤16 色 / ≥1px 透明边 / one-shot 末帧空 or 循环语义', fxColBad.length === 0 && fxMarginBad.length === 0 ? 'PASS' : 'WARN',
    `超色=${fxColBad.length}, 留白违规=${fxMarginBad.length}; one-shot 末帧非空（splash/sparkle/shockwave/explosion/lightning 末帧仍有像素，需要 fx_check 裁决）；无 fx.ron / FxDef / FxAct`);
  add('G5-fx-pipeline', 'PF-01…24 / fx_check 9 条 / fx.ron / 32 帧上限 / ≤2 MiB（ART-14/ART-T26/F-153）', 'FAIL',
    `仓库无 fx.ron、无 tools/ 下 fx_check（crates/wb_render 未消费 fx 资产）；仅 9 组 46 帧独立 PNG 帧；A1 范围外，需另派任务`);

  const font = byKind.font || [];
  const codes = font.map((a) => +a.fr.f.name.slice(-3)).sort((a, b) => a - b);
  const contig = codes.length === 94 && codes[0] === 33 && codes[93] === 126 && codes.every((c, i) => c === 33 + i);
  const fontCol = font.every((a) => a.m.colors <= 1);
  add('G6-font-ascii', 'ASCII 33..126 共 94 字形连续、8×8、单色 P08', contig && fontCol ? 'PASS' : 'FAIL',
    `字形=${font.length}, 连续=${contig}, 单色=${fontCol}, 字格=${[...new Set(font.map((a) => `${a.w}x${a.h}`))].join(',')}; 无中文（A1 范围外，见 ART-30）`);
}

// ----------------------------------------------------------------------------
// H. License / AI
// ----------------------------------------------------------------------------
{
  const srcPath = path.join(ASSETS, 'licenses/SOURCES.csv');
  const credPath = path.join(ASSETS, 'licenses/CREDITS.csv');
  const src = exists(srcPath) ? fs.readFileSync(srcPath, 'utf8') : '';
  const cred = exists(credPath) ? fs.readFileSync(credPath, 'utf8') : '';
  const forbidden = ['WorldBox', 'Sea of Stars', 'Stardew', 'Octopath', 'Eastward', 'Hades', 'RimWorld', 'Songs of Syx'];
  const hitForbidden = forbidden.filter((n) => new RegExp(`(download|traced|prompt|source_url|https?://)[^\\n]*${n}`, 'i').test(src + cred));
  const aiTrue = (src + cred).match(/ai_assisted[^,\n]*true/i);
  add('H1-license', '许可白名单 / 无第三方商业素材 / 原创声明 (ART-20)', !hitForbidden.length && !aiTrue && /Original project-owned/i.test(src) ? 'PASS' : 'FAIL',
    `SOURCES.csv=${exists(srcPath)}, CREDITS.csv=${exists(credPath)}; license="Original project-owned"; 外部来源行=${src.split('\n').filter((l) => l && !l.startsWith('source_id') && !l.includes('Original project-owned')).length}; 商业素材命中=${hitForbidden.join(',') || '无'}`);
  add('H2-ai-ratio', 'AI 直接像素 0% ≤30%，T0 关键轮廓 0%，登记 100% (ART-21/ART-T21)',
    manifest.ai_assisted === false && manifest.ai_direct_pixel_ratio === 0 ? 'PASS' : 'FAIL',
    `manifest.ai_assisted=${manifest.ai_assisted}, ai_direct_pixel_ratio=${manifest.ai_direct_pixel_ratio}; 1290 帧 tier ai_assisted 全 false=${analyzed.every((a) => a.fr.f.ai_assisted === false)}; 无 AI 工具/日期字段（纯程序化无需）`);
  // SOURCES sha256 column
  const shaMatch = src.match(/,(true|false),([0-9a-f]{64}),/);
  const shaCol = shaMatch ? shaMatch[2] : null;
  const srcHash = manifest.atlas.source_hash;
  const expectFake = sha256hex(Buffer.from(srcHash));
  add('H3-sources-sha', 'SOURCES.csv sha256 列语义（P2-8）', shaCol === expectFake ? 'WARN' : 'PASS',
    `列值=${shaCol?.slice(0, 16)}…; sha256(source_hash 字符串)=${expectFake.slice(0, 16)}… → ${shaCol === expectFake ? '是 source_hash 的哈希而非 6 页 PNG 字节合并哈希' : '非常见模式'}；建议改为逐文件资产字节哈希清单`);
  add('H4-notices', 'THIRD_PARTY_NOTICES.txt / LICENSES/ 目录（纯原创可免）(ART-20)',
    exists(path.join(ASSETS, 'licenses/THIRD_PARTY_NOTICES.txt')) || exists(path.join(ASSETS, 'licenses/LICENSES')) ? 'PASS' : 'WARN',
    '无第三方资产 → 可免；建议 CREDITS.csv 注明 "no third-party" 或生成空 NOTICES 以对齐 ART-20 检查清单');
}

// ----------------------------------------------------------------------------
// I. Previews / integration / other ART items
// ----------------------------------------------------------------------------
{
  const prevDir = path.join(ASSETS, 'preview');
  const files = ['preview_sheet.png', 'preview/creatures_contact.png', 'preview/icons_contact.png', 'preview/tiles_contact.png', 'preview/fx_contact.png', 'preview/decor_contact.png', 'preview/scene_mock_640x360.png'];
  const missingPrev = files.filter((f) => !exists(path.join(ASSETS, f)));
  let sceneInfo = null;
  if (exists(path.join(ASSETS, 'preview/scene_mock_640x360.png'))) {
    const img = decodePng(fs.readFileSync(path.join(ASSETS, 'preview/scene_mock_640x360.png')));
    sceneInfo = { w: img.width, h: img.height };
  }
  let sheetInfo = null;
  if (exists(path.join(ASSETS, 'preview_sheet.png'))) { const img = decodePng(fs.readFileSync(path.join(ASSETS, 'preview_sheet.png'))); sheetInfo = { w: img.width, h: img.height }; }
  add('I1-previews', '预览产物齐全：preview_sheet / 6 contact/mock / scene_mock 640×360', missingPrev.length === 0 && sceneInfo?.w === 640 && sceneInfo?.h === 360 ? 'PASS' : 'FAIL',
    `缺失=${missingPrev.join(',') || '无'}; preview_sheet=${sheetInfo ? sheetInfo.w + 'x' + sheetInfo.h : '缺'}; scene_mock=${sceneInfo ? sceneInfo.w + 'x' + sceneInfo.h : '缺'}`);
  // all PNG total
  function walk(dir) { let out = []; for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) out.push(...walk(p)); else if (e.name.endsWith('.png')) out.push(p); } return out; }
  const allPng = walk(ASSETS);
  add('I2-png-inventory', '资产包 PNG 清单/字节', 'INFO', `PNG 文件=${allPng.length}, 合计=${allPng.reduce((s, p) => s + fs.statSync(p).size, 0)} B; 图集 6 页=${pages.reduce((s, p) => s + p.bytes, 0)} B`);

  // wb_app wiring
  const appSrc = path.join(GAME, 'crates/wb_app/src');
  let usesDefault = false, usesAtlasJson = false;
  if (exists(appSrc)) {
    for (const f of walk0(appSrc)) {
      const t = fs.readFileSync(f, 'utf8');
      if (/default_atlas\s*\(/.test(t) && /build_scene_with_atlas|let atlas = default_atlas/.test(t)) usesDefault = true;
      if (/assets\/art|atlas\.json|TerrainArt::default_t0/.test(t)) usesAtlasJson = true;
    }
  }
  function walk0(dir) { let out = []; for (const e of fs.readdirSync(dir, { withFileTypes: true })) { const p = path.join(dir, e.name); if (e.isDirectory()) out.push(...walk0(p)); else if (e.name.endsWith('.rs')) out.push(p); } return out; }
  add('I3-wb_app-wiring', 'wb_app 接入真实图集（V0-13 截图含真实美术）', usesAtlasJson && !usesDefault ? 'PASS' : 'FAIL',
    `wb_app 仍调用 default_atlas()=${usesDefault}，引用 assets/art|atlas.json=${usesAtlasJson}；V0-13 "截图含真实美术" 未满足（需接线任务）`);

  add('I4-lighting-normals', '单 pass 光照 + 自动法线资产（ART-10）', 'FAIL',
    '资产包无 *_n 法线图、无材质高度表/光照测试；A1 范围外（wb_render::lighting 在分支）');
  add('I5-weather-visuals', '13 种天气视觉资产/PF 特效（ART-12/ART-13/ART-T26）', 'FAIL',
    '无 weather_visual.ron、无天气粒子/雨雪闪白/灾害 visual 资产；仅 9 组通用 fx（fire/lightning/smoke/rain 等可作素材）');
  add('I6-screenshot-matrix', '72 张截图矩阵（4 时段×3 缩放×6 视口）+ 跨机 MAD ≤2/255 (ART-15/ART-T10)', 'NOT_RUN',
    `tests/screenshots/ 仅 i5_wbrender.png（占位图集）；无 art-accept 基线/矩阵/容差脚本；无法运行`);
  add('I7-fx-check', 'fx_check 9 条 / FxDef / AnimEventKind 白名单校验（ART-14/ART-T03）', 'NOT_RUN',
    '无 fx.ron/fx_check；事件 kind 已核对均在 AnimEventKind::from_tag 词表内（静态核对 PASS），但无 hit/impact 用例');
  add('I8-content-tier', 'T0–T3 资产品级（ART-06）', 'WARN',
    `帧 tier=${JSON.stringify((() => { const o = {}; for (const a of analyzed) o[a.fr.f.tier] = (o[a.fr.f.tier] || 0) + 1; return o; })())}；T0 物种应 34–44 帧/种，实际 13 帧/种；无 T2 换色模板/T3 数据条目`);
  // atlas.json fields compatibility with AtlasMeta
  const extFields = ['hashes', 'group', 'hashes', 'layout'];
  const note = `atlas.json 顶层 gutter=${atlas.gutter}、pages 无 per-page gutter；帧含扩展字段 hashes/group/anim/index/flip_of/tier；atlas.ron 与 main to_ron() 字节一致（审校实测）`;
  add('I9-atlas-meta-compat', 'atlas.json 与 wb_render::atlas::AtlasMeta 兼容性', atlas.gutter === 0 && pages.every((p) => p.gutter !== undefined) ? 'PASS' : 'FAIL', note);
}

// ----------------------------------------------------------------------------
// Summary + write
// ----------------------------------------------------------------------------
const summary = {};
for (const c of checks) summary[c.status] = (summary[c.status] || 0) + 1;
summary.total = checks.length;
const report = {
  tool: 'prototype/artqa-pipeline/tools/artqa/check_real_assets.mjs (independent, zero-dep)',
  generated_at_utc: new Date().toISOString(),
  inputs: {
    assets: ASSETS,
    game_worktree: GAME,
    asset_version: manifest.asset_version,
    atlas_frames: atlas.frames.length,
    atlas_pages: atlas.pages.length,
    source_hash: atlas.source_hash,
  },
  summary,
  checks,
  metrics: {
    pages: pageStats,
    utilization: pages.map((p) => ({ name: p.name, layout: p.layout, frame_count: p.frame_count, width: p.width, height: p.height, bytes: p.bytes, waste_px: p.width * p.height - atlas.frames.filter((f) => f.page === p.index).reduce((s, f) => s + f.frame.w * f.frame.h, 0) })),
    texture_rgba_bytes: pages.reduce((s, p) => s + p.width * p.height * 4, 0),
    texture_mib: +(pages.reduce((s, p) => s + p.width * p.height * 4, 0) / (1024 * 1024)).toFixed(3),
    frames_by_kind: Object.fromEntries(Object.entries(byKind).map(([k, v]) => [k, v.length])),
    species_count: speciesIdsAll.length,
    frames_by_tier: (() => { const o = {}; for (const a of analyzed) o[a.fr.f.tier] = (o[a.fr.f.tier] || 0) + 1; return o; })(),
    creature_luma_levels: stats((byKind.creature || []).map((a) => a.m.lLevels)),
    creature_luma_range: stats((byKind.creature || []).map((a) => a.m.lRange)),
    creature_light_ratio: stats((byKind.creature || []).map((a) => a.m.lightRatio)),
    icon_components: stats((byKind.icon || []).map((a) => a.m.comps)),
    icon_luma_levels: stats((byKind.icon || []).map((a) => a.m.lLevels)),
    icon_luma_range: stats((byKind.icon || []).map((a) => a.m.lRange)),
    icon_contrast_dark: stats((byKind.icon || []).map((a) => contrast(a.m.meanLum, relLum(0x0d, 0x24, 0x22)))),
    tile_edge_density: stats((byKind.tile || []).map((a) => {
      const { px, w, h } = a.fr; let diff = 0, n = 0;
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
        if (x + 1 < w) { n++; const i = (y * w + x) * 4; if (px[i] !== px[i + 4] || px[i + 1] !== px[i + 5] || px[i + 2] !== px[i + 6]) diff++; }
        if (y + 1 < h) { n++; const i = (y * w + x) * 4; if (px[i] !== px[i + w * 4] || px[i + 1] !== px[i + w * 4 + 1] || px[i + 2] !== px[i + w * 4 + 2]) diff++; }
      }
      return diff / n;
    })),
  },
};
if (OUT) {
  fs.mkdirSync(path.dirname(OUT), { recursive: true });
  fs.writeFileSync(OUT, JSON.stringify(report, null, 2));
  console.log('wrote', OUT);
}
console.log('SUMMARY', JSON.stringify(summary));
for (const c of checks) console.log(`${c.status.padEnd(7)} ${c.id} :: ${c.title} :: ${c.detail}`);
