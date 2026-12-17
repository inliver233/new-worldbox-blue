// artqa core — automated pixel-art QA checks Q1–Q17 (prototype of ch.25 §6.6 / AP §5.3).
// Hard failures -> errors[] (block merge); advisory -> warnings[] (must be recorded, never silent).
// Output shape: { ok, summary, errors[], warnings[], files[] }.

import { sha256Hex } from './prng.mjs';
import { PALETTE, PALETTE_BY_RGB, OUTLINE } from './palette.mjs';
import { rgbToLab, deltaE76, luma } from './color.mjs';
import { flipHorizontal } from './artgen.mjs';

export const DEFAULTS = {
  allowPaletteClosure: true,
  maxColors: 64,
  warnColors: 24,
  kindColorLimits: { tile: 8, creature: 16, icon: 16 },
  deltaETol: 5,
  paletteSharedMin: 0.75,
  foreignPixelMax: 0.15,
  seamMax: 1.5,
  isolatedWarn: 0.05,
  coverageMax: 0.92,
  outlineMin: 0.9,
  outlineErrorOnT0: false,
  footDriftMax: 1,
  loopPopMax: 1.5,
  strictNoW: false,
  includeFiles: true,
  lumaTolerance: 20,
  tileVariantMeanDiffWarn: 40,
  allowedAnims: ['idle', 'walk', 'attack'],
};

const CREATURE_ANIMS = new Set(['idle', 'walk', 'attack']);
const OUTLINE_PACKED = (OUTLINE.rgb[0] << 16) | (OUTLINE.rgb[1] << 8) | OUTLINE.rgb[2];

function kindCategory(kind) {
  if (kind === 'Tile' || kind === 'TileFamily') return 'tile';
  if (kind === 'Icon') return 'icon';
  return 'creature';
}

function issue(level, code, rule, jobId, file, name, expected, actual, message) {
  return {
    level,
    code,
    rule,
    job: jobId,
    file,
    name,
    expected: String(expected),
    actual: String(actual),
    message,
    text: `ARTQA ${code} ${name || file} ${expected} ${actual}`,
  };
}

/** Pixel-level analysis shared by all checks. `actual` carries real PNG dimensions. */
export function analyzeFrame(meta, actual, data, opt) {
  const W = actual.width;
  const H = actual.height;
  const expectedLen = W * H * 4;
  const valid = data.length === expectedLen;
  const colorCounts = new Map(); // packed rgb -> count
  let opaqueCount = 0;
  let partialAlpha = 0;
  let transparentBadRgb = 0;
  let alphaZero = 0;
  const alphaValues = new Set();
  for (let i = 0; i < data.length; i += 4) {
    const a = data[i + 3];
    alphaValues.add(a);
    if (a === 0) {
      alphaZero++;
      const r = data[i];
      const g = data[i + 1];
      const b = data[i + 2];
      if (!((r === 0 && g === 0 && b === 0) || (r === OUTLINE.rgb[0] && g === OUTLINE.rgb[1] && b === OUTLINE.rgb[2]))) transparentBadRgb++;
    } else if (a === 255) {
      opaqueCount++;
      const key = (data[i] << 16) | (data[i + 1] << 8) | data[i + 2];
      colorCounts.set(key, (colorCounts.get(key) || 0) + 1);
    } else {
      partialAlpha++;
    }
  }
  const colors = [...colorCounts.keys()].sort((a, b) => a - b);
  const colorHex = colors.map((c) => '#' + c.toString(16).padStart(6, '0'));
  const outOfPalette = opt.allowPaletteClosure ? colorHex.filter((hex) => !PALETTE_BY_RGB.has(parseInt(hex.slice(1), 16))) : [];
  const total = W * H;
  const opaqueRatio = total ? opaqueCount / total : 0;

  // edges (four-side transparency)
  const cat = kindCategory(meta.kind);
  const border = cat === 'icon' ? 2 : 1;
  let edgeOpaque = 0;
  if (cat !== 'tile') {
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        if (x < border || y < border || x >= W - border || y >= H - border) {
          if (data[(y * W + x) * 4 + 3] !== 0) edgeOpaque++;
        }
      }
    }
  }

  // isolated pixels (3x3 no same color) among opaque
  let isolated = 0;
  if (opaqueCount > 0) {
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W; x++) {
        const i = (y * W + x) * 4;
        if (data[i + 3] !== 255) continue;
        const key = (data[i] << 16) | (data[i + 1] << 8) | data[i + 2];
        let same = false;
        for (let dy = -1; dy <= 1 && !same; dy++) {
          for (let dx = -1; dx <= 1; dx++) {
            if (dx === 0 && dy === 0) continue;
            const nx = x + dx;
            const ny = y + dy;
            if (nx < 0 || ny < 0 || nx >= W || ny >= H) continue;
            const j = (ny * W + nx) * 4;
            if (data[j + 3] !== 255) continue;
            if (((data[j] << 16) | (data[j + 1] << 8) | data[j + 2]) === key) {
              same = true;
              break;
            }
          }
        }
        if (!same) isolated++;
      }
    }
  }
  const isolatedRatio = opaqueCount ? isolated / opaqueCount : 0;

  // luma + mean rgb over opaque
  let lumaSum = 0;
  let rSum = 0;
  let gSum = 0;
  let bSum = 0;
  for (const [key, cnt] of colorCounts) {
    const rgb = [(key >> 16) & 255, (key >> 8) & 255, key & 255];
    lumaSum += luma(rgb) * cnt;
    rSum += rgb[0] * cnt;
    gSum += rgb[1] * cnt;
    bSum += rgb[2] * cnt;
  }
  const lumaMean = opaqueCount ? lumaSum / opaqueCount : 0;
  const meanRgb = opaqueCount ? [rSum / opaqueCount, gSum / opaqueCount, bSum / opaqueCount] : [0, 0, 0];

  // seam ratio (tiles): wrap-edge ΔRGB vs internal adjacent ΔRGB
  let seamRatio = null;
  if (cat === 'tile' && valid) {
    let seamSum = 0;
    let seamN = 0;
    let intSum = 0;
    let intN = 0;
    const px = (x, y) => (y * W + x) * 4;
    for (let y = 0; y < H; y++) {
      const a = px(0, y);
      const b = px(W - 1, y);
      seamSum += Math.abs(data[a] - data[b]) + Math.abs(data[a + 1] - data[b + 1]) + Math.abs(data[a + 2] - data[b + 2]);
      seamN += 3;
    }
    for (let x = 0; x < W; x++) {
      const a = px(x, 0);
      const b = px(x, H - 1);
      seamSum += Math.abs(data[a] - data[b]) + Math.abs(data[a + 1] - data[b + 1]) + Math.abs(data[a + 2] - data[b + 2]);
      seamN += 3;
    }
    for (let y = 0; y < H; y++) {
      for (let x = 0; x < W - 1; x++) {
        const a = px(x, y);
        const b = px(x + 1, y);
        intSum += Math.abs(data[a] - data[b]) + Math.abs(data[a + 1] - data[b + 1]) + Math.abs(data[a + 2] - data[b + 2]);
        intN += 3;
      }
    }
    for (let x = 0; x < W; x++) {
      for (let y = 0; y < H - 1; y++) {
        const a = px(x, y);
        const b = px(x, y + 1);
        intSum += Math.abs(data[a] - data[b]) + Math.abs(data[a + 1] - data[b + 1]) + Math.abs(data[a + 2] - data[b + 2]);
        intN += 3;
      }
    }
    const seam = seamSum / seamN;
    const internal = intSum / intN;
    seamRatio = internal === 0 ? (seam === 0 ? 1 : Infinity) : seam / internal;
  }

  // silhouette / boundary outline / foot line
  let topY = null;
  let footY = null;
  let boundaryCount = 0;
  let boundaryOutline = 0;
  const sil = Buffer.alloc(W * H);
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      const i = (y * W + x) * 4;
      const opaque = data[i + 3] > 0;
      if (opaque) {
        sil[y * W + x] = 1;
        if (topY === null) topY = y;
        footY = y;
        const boundary =
          x === 0 ||
          y === 0 ||
          x === W - 1 ||
          y === H - 1 ||
          data[(y * W + x - 1) * 4 + 3] === 0 ||
          data[(y * W + x + 1) * 4 + 3] === 0 ||
          data[((y - 1) * W + x) * 4 + 3] === 0 ||
          data[((y + 1) * W + x) * 4 + 3] === 0;
        if (boundary) {
          boundaryCount++;
          const key = (data[i] << 16) | (data[i + 1] << 8) | data[i + 2];
          if (key === OUTLINE_PACKED) boundaryOutline++;
        }
      }
    }
  }
  const boundaryOutlineRatio = boundaryCount ? boundaryOutline / boundaryCount : 1;

  const sortedHex = colorHex.join(',');
  return {
    width: W,
    height: H,
    valid,
    colors,
    colorHex,
    colorCount: colors.length,
    outOfPalette,
    opaqueCount,
    opaqueRatio,
    partialAlpha,
    transparentBadRgb,
    alphaZero,
    alphaValues: [...alphaValues].sort((a, b) => a - b),
    edgeOpaque,
    isolatedRatio,
    seamRatio,
    lumaMean,
    meanRgb,
    topY,
    footY,
    boundaryOutlineRatio,
    frameHash: 'sha256:' + sha256Hex(data),
    silhouetteHash: 'sha256:' + sha256Hex(sil),
    paletteHash: 'sha256:' + sha256Hex(sortedHex),
    colorCounts,
  };
}

function meanRgbDiff(a, b) {
  return Math.sqrt((a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2 + (a[2] - b[2]) ** 2);
}

function frameDiff(a, b) {
  if (a.length !== b.length) return Infinity;
  let sum = 0;
  for (let i = 0; i < a.length; i += 4) {
    sum += Math.abs(a[i] - b[i]) + Math.abs(a[i + 1] - b[i + 1]) + Math.abs(a[i + 2] - b[i + 2]) + Math.abs(a[i + 3] - b[i + 3]);
  }
  return sum / (a.length / 4) / 4;
}

/**
 * Run artqa over jobs.
 * @param {Array<{id,kind,manifest,frames:[{meta,actual?,data}],missing?:string[],extra?:string[]}>} jobsInput
 * @param {object} [options]
 */
export function checkFrames(jobsInput, options = {}) {
  const opt = { ...DEFAULTS, ...options };
  const errors = [];
  const warnings = [];
  const files = [];
  const jobSummaries = [];

  for (const job of jobsInput) {
    const jobId = job.id || job.manifest?.job_id || 'job';
    const manifest = job.manifest || { frames: [], frame_count: 0 };
    const kind = job.kind || manifest.kind || 'Creature';
    const cat = kindCategory(kind);
    const jobErrors = [];
    const jobWarnings = [];
    const pushErr = (code, rule, file, name, expected, actual, message) => {
      const it = issue('error', code, rule, jobId, file, name, expected, actual, message);
      errors.push(it);
      jobErrors.push(it);
    };
    const pushWarn = (code, rule, file, name, expected, actual, message) => {
      const it = issue('warning', code, rule, jobId, file, name, expected, actual, message);
      warnings.push(it);
      jobWarnings.push(it);
    };
    const relFile = (f) => `${job.dir ? job.dir.replace(/\/$/, '') + '/' : ''}${f}`;

    // ---- Q17: manifest vs files ----
    for (const m of job.missing || []) pushErr('Q17', 'Q17-missing', relFile(m), m, 'file present', 'missing', `missing frame file ${m} (manifest declares it)`);
    for (const e of job.extra || []) pushErr('Q17', 'Q17-extra', relFile(e), e, 'not in manifest', 'extra file', `extra frame file ${e} not declared in manifest`);
    if (manifest.frame_count !== manifest.frames.length) {
      pushErr('Q17', 'Q17-count', manifest.job_id || jobId, jobId, manifest.frames.length, manifest.frame_count, 'manifest.frame_count != manifest.frames.length');
    }
    if (typeof job.expected_frame_count === 'number' && job.expected_frame_count !== manifest.frames.length) {
      pushErr('Q17', 'Q17-count', manifest.job_id || jobId, jobId, job.expected_frame_count, manifest.frames.length, 'job frame_count != manifest frame count');
    }
    const manifestNames = manifest.frames.map((m) => m.name);
    const seenNames = new Set();
    for (const n of manifestNames) {
      if (seenNames.has(n)) pushErr('Q15', 'Q15-naming', relFile(`${n}.png`), n, 'unique name', 'duplicate', `duplicate frame name ${n}`);
      seenNames.add(n);
    }

    // ---- per-frame analysis + checks ----
    const frames = (job.frames || []).map((f) => {
      const actual = f.actual || { width: f.meta.width, height: f.meta.height };
      const a = analyzeFrame(f.meta, actual, f.data, opt);
      return { meta: f.meta, actual, data: f.data, a };
    });
    const nameMap = new Map(frames.map((f) => [f.meta.name, f]));

    for (const f of frames) {
      const { meta, actual, a } = f;
      const file = relFile(meta.file || `${meta.name}.png`);
      const beforeErr = jobErrors.length;
      const beforeWarn = jobWarnings.length;

      // Q1 size
      if (actual.width !== meta.width || actual.height !== meta.height) {
        pushErr('Q1', 'Q1-size', file, meta.name, `${meta.width}x${meta.height}`, `${actual.width}x${actual.height}`, 'PNG size != declared canvas size');
      }
      if (!a.valid) pushErr('Q1', 'Q1-size', file, meta.name, actual.width * actual.height * 4, f.data.length, 'pixel buffer length mismatch');
      // Q2 colors
      if (a.colorCount > opt.maxColors) pushErr('Q2', 'Q2-colors', file, meta.name, `<=${opt.maxColors}`, a.colorCount, `opaque colors ${a.colorCount} exceed palette max ${opt.maxColors}`);
      if (a.outOfPalette.length > 0) pushErr('Q2', 'Q2-palette', file, meta.name, 'P01-P64', a.outOfPalette.slice(0, 4).join(','), `${a.outOfPalette.length} opaque colors outside P01-P64`);
      if (a.colorCount > opt.warnColors) pushWarn('Q2', 'Q2-colors', file, meta.name, `<=${opt.warnColors}`, a.colorCount, `color count ${a.colorCount} > ${opt.warnColors}`);
      const kindLimit = opt.kindColorLimits[cat];
      if (kindLimit && a.colorCount > kindLimit) pushWarn('Q2', 'Q2-kind-colors', file, meta.name, `<=${kindLimit}`, a.colorCount, `${cat} per-kind color limit ${kindLimit} exceeded (M-01)`);
      // Q3 alpha / transparent rgb / edges
      if (a.partialAlpha > 0) pushErr('Q3', 'Q3-alpha', file, meta.name, 'alpha in {0,255}', `${a.partialAlpha} partial px`, `${a.partialAlpha} semi-transparent pixels found`);
      if (a.transparentBadRgb > 0) pushErr('Q3', 'Q3-rgb', file, meta.name, 'transparent RGB = 0 or P02', `${a.transparentBadRgb} px`, 'transparent pixels must have RGB 0 or outline color');
      if (cat !== 'tile' && a.edgeOpaque > 0) {
        const b = cat === 'icon' ? 2 : 1;
        pushErr('Q3', 'Q3-edge', file, meta.name, `border ${b}px transparent`, `${a.edgeOpaque} opaque border px`, `four-edge transparency violated (${b}px border)`);
      }
      // Q4 coverage (unkeyed background)
      if (cat !== 'tile' && a.opaqueRatio > opt.coverageMax) {
        pushErr('Q4', 'Q4-coverage', file, meta.name, `<=${opt.coverageMax}`, a.opaqueRatio.toFixed(3), `opaque coverage ${(a.opaqueRatio * 100).toFixed(1)}% > ${(opt.coverageMax * 100).toFixed(0)}% (background not keyed)`);
      }
      // Q5 outline
      if (cat !== 'tile' && a.boundaryOutlineRatio < opt.outlineMin) {
        const isT0 = (meta.tier || '') === 'T0' && opt.outlineErrorOnT0;
        const fn = isT0 ? pushErr : pushWarn;
        fn('Q5', 'Q5-outline', file, meta.name, `>=${opt.outlineMin} P02 boundary`, a.boundaryOutlineRatio.toFixed(3), `outer contour P02 ratio ${a.boundaryOutlineRatio.toFixed(3)}`);
      }
      // Q6 isolated noise
      if (a.isolatedRatio > opt.isolatedWarn) {
        pushWarn('Q6', 'Q6-isolated', file, meta.name, `<=${opt.isolatedWarn}`, a.isolatedRatio.toFixed(3), `isolated pixel ratio ${(a.isolatedRatio * 100).toFixed(1)}%`);
      }
      // Q7 seam
      if (cat === 'tile' && a.seamRatio !== null && a.seamRatio > opt.seamMax) {
        pushErr('Q7', 'Q7-seam', file, meta.name, `<=${opt.seamMax}`, Number.isFinite(a.seamRatio) ? a.seamRatio.toFixed(3) : 'Infinity', `tile seam ratio ${Number.isFinite(a.seamRatio) ? a.seamRatio.toFixed(3) : 'Infinity'} > ${opt.seamMax}`);
      }
      // Q8 luma
      const lumaTable = manifest.luma_table;
      if (lumaTable) {
        const key = meta.biome || meta.luma_key || meta.creature;
        if (key && typeof lumaTable[key] === 'number') {
          const d = Math.abs(a.lumaMean - lumaTable[key]);
          if (d > opt.lumaTolerance) pushWarn('Q8', 'Q8-luma', file, meta.name, `${lumaTable[key]}±${opt.lumaTolerance}`, a.lumaMean.toFixed(1), `mean luma deviates by ${d.toFixed(1)} from style_lock table`);
        }
      }
      // Q10 empty frame
      if (a.opaqueCount === 0) pushErr('Q10', 'Q10-empty', file, meta.name, 'non-empty frame', '0 opaque px', 'animation frame is fully transparent');

      // Q15 naming
      let nameRe;
      if (cat === 'tile') nameRe = /^tile_[a-z]+_v\d{2}$/;
      else if (cat === 'icon') nameRe = /^icon_[a-z]+_[a-z0-9_]+$/;
      else nameRe = /^[a-z][a-z0-9]*_([a-z_]+)_(e|n|s|w)_\d{2}$/;
      const nm = nameRe.exec(meta.name);
      if (!nm) pushErr('Q15', 'Q15-naming', file, meta.name, 'naming regex', 'no match', `frame name ${meta.name} does not match ${cat} naming rule`);
      if (cat === 'creature') {
        const anim = nm ? nm[1] : meta.anim;
        if (!opt.allowedAnims.includes(anim)) pushErr('Q15', 'Q15-naming', file, meta.name, opt.allowedAnims.join('|'), anim, `anim ${anim} not in AnimState whitelist`);
        const dir = nm ? nm[2] : meta.dir;
        if (dir === 'w') {
          if (opt.strictNoW) pushErr('Q15', 'Q15-dir', file, meta.name, 'dir in {e,n,s}', 'w', 'w frames must not be stored (ART-T16)');
          else if (!meta.flip_of) pushErr('Q15', 'Q15-dir', file, meta.name, 'flip_of declared', 'null', 'w frame requires flip_of reference to its e frame');
          else {
            const ref = nameMap.get(meta.flip_of);
            if (!ref) pushErr('Q15', 'Q15-dir', file, meta.name, `ref ${meta.flip_of} exists`, 'missing', `flip_of target ${meta.flip_of} not found`);
            else {
              const flipped = flipHorizontal(ref.data, ref.actual.width, ref.actual.height);
              if (!flipped.equals(Buffer.from(f.data))) pushErr('Q15', 'Q15-dir', file, meta.name, `pixels == hflip(${meta.flip_of})`, 'mismatch', `w frame pixels differ from horizontal flip of ${meta.flip_of}`);
            }
          }
        } else if (dir && !['e', 'n', 's'].includes(dir)) {
          pushErr('Q15', 'Q15-dir', file, meta.name, 'e|n|s', dir, `invalid dir ${dir}`);
        }
      }
      // Q16 anchor basic
      if (cat === 'creature') {
        if (!meta.anchor) pushErr('Q16', 'Q16-anchor', file, meta.name, 'anchor present', 'null', 'creature frame missing anchor');
        else {
          const [ax, ay] = meta.anchor;
          if (ax < 0 || ay < 0 || ax >= actual.width || ay >= actual.height) pushErr('Q16', 'Q16-anchor', file, meta.name, `anchor in [0,${actual.width - 1}]x[0,${actual.height - 1}]`, `${ax},${ay}`, 'anchor outside canvas');
          else if (a.topY !== null && ay < a.topY) pushErr('Q16', 'Q16-anchor', file, meta.name, `anchor.y >= content top ${a.topY}`, ay, 'anchor above content top');
        }
      }

      f.file = file;
      f.errors = jobErrors.length - beforeErr;
      f.warnings = jobWarnings.length - beforeWarn;
    }

    // ---- job-level checks ----
    // Q9 tile family consistency
    if (cat === 'tile') {
      const byGroup = new Map();
      for (const f of frames) {
        if (!byGroup.has(f.meta.group)) byGroup.set(f.meta.group, []);
        byGroup.get(f.meta.group).push(f);
      }
      for (const [group, list] of byGroup) {
        const base = list.find((f) => f.meta.index === 0) || list[0];
        for (const f of list) {
          if (f === base) continue;
          if (f.actual.width !== base.actual.width || f.actual.height !== base.actual.height) {
            pushErr('Q9', 'Q9-family', f.file, f.meta.name, `${base.actual.width}x${base.actual.height}`, `${f.actual.width}x${f.actual.height}`, `variant size differs from base in ${group}`);
          } else {
            const d = meanRgbDiff(f.a.meanRgb, base.a.meanRgb);
            if (d > opt.tileVariantMeanDiffWarn) pushWarn('Q9', 'Q9-family', f.file, f.meta.name, `meanRGB diff <=${opt.tileVariantMeanDiffWarn}`, d.toFixed(1), `variant mean color drift ${d.toFixed(1)} vs base ${base.meta.name}`);
          }
        }
      }
    }
    // Q14 duplicate frames (within job) + icon silhouette uniqueness
    const hashSeen = new Map();
    const silSeen = new Map();
    for (const f of frames) {
      if (hashSeen.has(f.a.frameHash)) {
        pushErr('Q14', 'Q14-duplicate', f.file, f.meta.name, 'unique RGBA frame', `duplicate of ${hashSeen.get(f.a.frameHash)}`, `frame ${f.meta.name} is pixel-identical to ${hashSeen.get(f.a.frameHash)}`);
      } else hashSeen.set(f.a.frameHash, f.meta.name);
      if (cat === 'icon') {
        if (silSeen.has(f.a.silhouetteHash)) {
          pushErr('Q14', 'Q14-silhouette', f.file, f.meta.name, 'unique silhouette', `duplicate of ${silSeen.get(f.a.silhouetteHash)}`, `icon silhouette identical to ${silSeen.get(f.a.silhouetteHash)}`);
        } else silSeen.set(f.a.silhouetteHash, f.meta.name);
      }
    }

    // animation groups (creature kinds): Q11 palette drift, Q12 footline, Q13 loop, Q15 events, Q17 anim counts
    if (cat === 'creature') {
      const groups = new Map();
      for (const f of frames) {
        const key = `${f.meta.group}|${f.meta.anim}|${f.meta.dir ?? ''}`;
        if (!groups.has(key)) groups.set(key, []);
        groups.get(key).push(f);
      }
      for (const [key, list] of groups) {
        list.sort((x, y) => x.meta.index - y.meta.index);
        const [group, anim, dir] = key.split('|');
        const first = list[0];
        // Q10 single-frame anim
        if (list.length < 2) pushErr('Q10', 'Q10-single', first.file, first.meta.name, '>=2 frames', list.length, `animation ${anim} has only ${list.length} frame(s)`);
        // Q17 anim frame counts vs manifest.anims
        if (manifest.anims) {
          const spec = manifest.anims[anim];
          if (!spec) pushErr('Q15', 'Q15-naming', first.file, first.meta.name, 'anim in manifest.anims', anim, `animation ${anim} not declared in manifest.anims`);
          else if (spec.frames !== list.length) pushErr('Q17', 'Q17-count', first.file, first.meta.name, spec.frames, list.length, `animation ${group}/${anim}/${dir} has ${list.length} frames, spec says ${spec.frames}`);
        }
        // Q11 palette drift vs frame 0
        const base = first;
        const baseLabs = base.a.colors.map((c) => ({ packed: c, lab: rgbToLab([(c >> 16) & 255, (c >> 8) & 255, c & 255]) }));
        let loopPop = null;
        for (let i = 0; i < list.length; i++) {
          const f = list[i];
          let foreignPixels = 0;
          let matchedColors = 0;
          for (const c of f.a.colors) {
            const rgb = [(c >> 16) & 255, (c >> 8) & 255, c & 255];
            const lab = rgbToLab(rgb);
            const matched = baseLabs.some((b) => b.packed === c || deltaE76(lab, b.lab) <= opt.deltaETol);
            if (matched) matchedColors++;
            else foreignPixels += f.a.colorCounts.get(c) || 0;
          }
          const paletteShared = f.a.colors.length ? matchedColors / f.a.colors.length : 1;
          const foreignPixelRatio = f.a.opaqueCount ? foreignPixels / f.a.opaqueCount : 0;
          f.paletteShared = paletteShared;
          f.foreignPixelRatio = foreignPixelRatio;
          if (i > 0 && (paletteShared < opt.paletteSharedMin || foreignPixelRatio > opt.foreignPixelMax)) {
            pushErr('Q11', 'Q11-drift', f.file, f.meta.name, `paletteShared>=${opt.paletteSharedMin} foreignPx<=${opt.foreignPixelMax}`, `shared=${paletteShared.toFixed(2)} foreignPx=${foreignPixelRatio.toFixed(2)}`, `palette drift vs ${base.meta.name}`);
          }
        }
        // Q12 foot line + Q16 anchor consistency
        const footYs = list.map((f) => f.a.footY).filter((v) => v !== null);
        if (footYs.length) {
          const drift = Math.max(...footYs) - Math.min(...footYs);
          for (const f of list) f.footDrift = drift;
          if (drift > opt.footDriftMax) {
            pushErr('Q12', 'Q12-footline', first.file, first.meta.name, `footline drift <=${opt.footDriftMax}px`, `${drift}px`, `foot line y range ${Math.min(...footYs)}..${Math.max(...footYs)} (drift ${drift}px) in ${group}/${anim}/${dir}`);
          }
        }
        const anchors = list.map((f) => JSON.stringify(f.meta.anchor ?? null));
        if (new Set(anchors).size > 1) pushErr('Q16', 'Q16-anchor', first.file, first.meta.name, 'constant anchor per anim', anchors.join(' / '), `anchor differs across ${group}/${anim}/${dir}`);
        // Q13 loop
        if (first.meta.loop && list.length >= 2) {
          let adjSum = 0;
          for (let i = 0; i < list.length - 1; i++) adjSum += frameDiff(list[i].data, list[i + 1].data);
          const adjMean = adjSum / (list.length - 1);
          const wrapDiff = frameDiff(list[list.length - 1].data, list[0].data);
          loopPop = adjMean === 0 ? (wrapDiff === 0 ? 1 : Infinity) : wrapDiff / adjMean;
          for (const f of list) f.loopPop = loopPop;
          if (loopPop > opt.loopPopMax) {
            pushWarn('Q13', 'Q13-loop', first.file, first.meta.name, `loopPop <=${opt.loopPopMax}`, Number.isFinite(loopPop) ? loopPop.toFixed(2) : 'Infinity', `loop pop ${Number.isFinite(loopPop) ? loopPop.toFixed(2) : 'Infinity'} (last->first diff vs adjacent mean)`);
          }
        }
        // Q15 events (only when manifest.anims declares the animation spec)
        if (manifest.anims && manifest.anims[anim]) {
          const events = first.meta.events || [];
          for (const ev of events) {
            if (!Array.isArray(ev) || ev.length !== 2 || !Number.isInteger(ev[0]) || ev[0] < 0 || ev[0] >= list.length) {
              pushErr('Q15', 'Q15-event', first.file, first.meta.name, `event frame in [0,${list.length - 1}]`, JSON.stringify(ev), 'event frame index out of range');
            }
          }
          const names = events.map((e) => (Array.isArray(e) ? e[1] : null));
          if (anim === 'attack') {
            const hits = names.filter((n) => n === 'hit').length;
            if (hits !== 1) pushErr('Q15', 'Q15-event', first.file, first.meta.name, 'exactly 1 hit event', hits, `attack anim in ${group}/${dir} has ${hits} hit events (ART-T13)`);
          }
          if (anim === 'walk') {
            const steps = names.filter((n) => n === 'footstep').length;
            if (steps !== 2) pushErr('Q15', 'Q15-event', first.file, first.meta.name, '2 footstep events', steps, `walk anim in ${group}/${dir} has ${steps} footstep events (ART-T13)`);
          }
        }
      }
    }

    // ---- file entries ----
    if (opt.includeFiles) {
      for (const f of frames) {
        files.push({
          job: jobId,
          file: f.file,
          name: f.meta.name,
          kind,
          ok: f.errors === 0,
          errors: f.errors,
          warnings: f.warnings,
          metrics: {
            width: f.actual.width,
            height: f.actual.height,
            colors: f.a.colorCount,
            opaqueRatio: +f.a.opaqueRatio.toFixed(4),
            alphaPartial: f.a.partialAlpha,
            isolatedRatio: +f.a.isolatedRatio.toFixed(4),
            seamRatio: f.a.seamRatio === null ? null : Number.isFinite(f.a.seamRatio) ? +f.a.seamRatio.toFixed(3) : 'Infinity',
            lumaMean: +f.a.lumaMean.toFixed(2),
            footY: f.a.footY,
            topY: f.a.topY,
            boundaryOutlineRatio: +f.a.boundaryOutlineRatio.toFixed(3),
            paletteShared: f.paletteShared === undefined ? null : +f.paletteShared.toFixed(3),
            foreignPixelRatio: f.foreignPixelRatio === undefined ? null : +f.foreignPixelRatio.toFixed(4),
            footDrift: f.footDrift === undefined ? null : f.footDrift,
            loopPop: f.loopPop === undefined || f.loopPop === null ? null : Number.isFinite(f.loopPop) ? +f.loopPop.toFixed(3) : 'Infinity',
            frameHash: f.a.frameHash,
            silhouetteHash: f.a.silhouetteHash,
            paletteHash: f.a.paletteHash,
          },
        });
      }
    }

    jobSummaries.push({
      id: jobId,
      kind,
      frames: frames.length,
      missing: (job.missing || []).length,
      extra: (job.extra || []).length,
      errors: jobErrors.length,
      warnings: jobWarnings.length,
      content_hash: manifest.content_hash || null,
    });
  }

  const byCode = {};
  const byRule = {};
  for (const it of errors) {
    byCode[it.code] = (byCode[it.code] || 0) + 1;
    byRule[it.rule] = (byRule[it.rule] || 0) + 1;
  }
  for (const it of warnings) {
    byCode[it.code + '!warn'] = (byCode[it.code + '!warn'] || 0) + 1;
    byRule[it.rule] = (byRule[it.rule] || 0) + 1;
  }
  return {
    tool: 'artqa-prototype',
    version: 1,
    ok: errors.length === 0,
    summary: {
      jobs: jobSummaries.length,
      frames: jobSummaries.reduce((s, j) => s + j.frames, 0),
      errors: errors.length,
      warnings: warnings.length,
      byCode,
      byRule,
    },
    errors,
    warnings,
    files: opt.includeFiles ? files : [],
    jobs: jobSummaries,
  };
}
