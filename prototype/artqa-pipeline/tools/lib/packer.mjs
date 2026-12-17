// pack_atlas core — shelf / skyline bin packing, multi-page atlas build, validation, RON/JSON
// metadata, art.lock.json and pixel round-trip extraction. No rotation, no trimming (per ch.25 §6.3).

import { sha256Hex } from './prng.mjs';
import { OUTLINE } from './palette.mjs';

export const BUDGETS_MIB = { low: 16, medium: 64, high: 128 };
export const PNG_PAGE_LIMIT_BYTES = 4 * 1024 * 1024;
export const UTILIZATION_TARGET = 0.75;

function isPOT(n) {
  return Number.isInteger(n) && n > 0 && (n & (n - 1)) === 0;
}

/** Deterministic order: group (optional affinity), then height desc, width desc, name asc. */
function orderFrames(frames, groupAffinity) {
  return [...frames].sort((a, b) => {
    const ma = a.meta;
    const mb = b.meta;
    if (groupAffinity) {
      const ga = ma.group || '';
      const gb = mb.group || '';
      if (ga !== gb) return ga < gb ? -1 : 1;
    }
    if (mb.height !== ma.height) return mb.height - ma.height;
    if (mb.width !== ma.width) return mb.width - ma.width;
    return ma.name < mb.name ? -1 : ma.name > mb.name ? 1 : 0;
  });
}

// ---------- skyline ----------

function newSkyline(U, border) {
  return [{ x: 0, y: 0, w: U }];
}
function skylineFit(skyline, i, cw, ch, U) {
  const x = skyline[i].x;
  if (x + cw > U) return null;
  let y = skyline[i].y;
  let left = cw;
  let j = i;
  while (left > 0) {
    if (j >= skyline.length) return null;
    if (skyline[j].y > y) y = skyline[j].y;
    left -= skyline[j].w;
    j++;
  }
  if (y + ch > U) return null;
  return { x, y };
}
function skylineAdd(skyline, idx, x, y, cw, ch) {
  skyline.splice(idx, 0, { x, y: y + ch, w: cw });
  let i = idx + 1;
  const right = x + cw;
  while (i < skyline.length) {
    const s = skyline[i];
    if (s.x >= right) break;
    const overlap = right - s.x;
    if (s.w <= overlap) {
      skyline.splice(i, 1);
      continue;
    }
    s.x += overlap;
    s.w -= overlap;
    break;
  }
  for (let k = 0; k < skyline.length - 1; ) {
    if (skyline[k].y === skyline[k + 1].y && skyline[k].x + skyline[k].w === skyline[k + 1].x) {
      skyline[k].w += skyline[k + 1].w;
      skyline.splice(k + 1, 1);
    } else k++;
  }
}
function trySkyline(page, cw, ch, U) {
  let best = null;
  for (let i = 0; i < page.skyline.length; i++) {
    const fit = skylineFit(page.skyline, i, cw, ch, U);
    if (!fit) continue;
    if (!best || fit.y < best.y || (fit.y === best.y && fit.x < best.x)) best = { ...fit, idx: i };
  }
  if (!best) return null;
  skylineAdd(page.skyline, best.idx, best.x, best.y, cw, ch);
  return { x: best.x, y: best.y };
}

// ---------- shelf ----------

function newShelfPage() {
  return { shelves: [], nextY: 0 };
}
function tryShelf(page, cw, ch, U) {
  for (const sh of page.shelves) {
    if (ch <= sh.h && sh.x + cw <= U) {
      const pos = { x: sh.x, y: sh.y };
      sh.x += cw;
      return pos;
    }
  }
  if (page.nextY + ch > U) return null;
  const sh = { y: page.nextY, h: ch, x: cw };
  page.shelves.push(sh);
  page.nextY += ch;
  return { x: 0, y: sh.y };
}

/**
 * Pack frames into one or more POT atlas pages.
 * @param {Array<{meta, data}>} frames
 * @param {{pageSize?:number, gutter?:number, border?:number, algo?:'skyline'|'shelf', groupAffinity?:boolean, maxPages?:number}} [opts]
 */
export function packFrames(frames, opts = {}) {
  const pageSize = opts.pageSize ?? 2048;
  const gutter = opts.gutter ?? 2;
  const border = opts.border ?? gutter;
  const algo = opts.algo ?? 'skyline';
  const groupAffinity = opts.groupAffinity ?? true;
  const maxPages = opts.maxPages ?? Infinity;
  if (!isPOT(pageSize)) throw new Error(`packFrames: pageSize ${pageSize} is not a power of two`);
  if (algo !== 'skyline' && algo !== 'shelf') throw new Error(`packFrames: unknown algo ${algo}`);
  const U = pageSize - 2 * border;

  const ordered = orderFrames(frames, groupAffinity);
  const pages = [];
  const placements = [];
  const groupPage = new Map();
  const openPage = () => {
    if (pages.length >= maxPages) throw new Error(`packFrames: exceeded maxPages ${maxPages}`);
    const p = algo === 'skyline' ? { skyline: newSkyline(U, border), frames: [] } : { ...newShelfPage(), frames: [] };
    pages.push(p);
    return pages.length - 1;
  };

  for (const f of ordered) {
    const w = f.meta.width;
    const h = f.meta.height;
    const cw = w + gutter;
    const ch = h + gutter;
    if (cw > U || ch > U) throw new Error(`packFrames: frame ${f.meta.name} (${w}x${h}) does not fit page ${pageSize} with border ${border} gutter ${gutter}`);
    const group = f.meta.group || '';
    let placed = null;
    // candidate page order: group's page first (affinity), then remaining pages
    const order = [];
    if (groupAffinity && groupPage.has(group)) order.push(groupPage.get(group));
    for (let i = 0; i < pages.length; i++) if (!order.includes(i)) order.push(i);
    for (const pi of order) {
      const pos = algo === 'skyline' ? trySkyline(pages[pi], cw, ch, U) : tryShelf(pages[pi], cw, ch, U);
      if (pos) {
        placed = { pi, x: pos.x, y: pos.y };
        break;
      }
    }
    if (!placed) {
      const pi = openPage();
      const pos = algo === 'skyline' ? trySkyline(pages[pi], cw, ch, U) : tryShelf(pages[pi], cw, ch, U);
      if (!pos) throw new Error(`packFrames: frame ${f.meta.name} failed to place on a fresh page`);
      placed = { pi, x: pos.x, y: pos.y };
    }
    if (!groupPage.has(group)) groupPage.set(group, placed.pi);
    placements.push({ frame: f, page: placed.pi, x: border + placed.x, y: border + placed.y, w, h });
    pages[placed.pi].frames.push(placements[placements.length - 1]);
  }

  // build pixel buffers and metadata
  const pageBuffers = pages.map(() => Buffer.alloc(pageSize * pageSize * 4));
  for (const pl of placements) {
    const buf = pageBuffers[pl.page];
    const src = pl.frame.data;
    for (let y = 0; y < pl.h; y++) {
      src.copy(buf, ((pl.y + y) * pageSize + pl.x) * 4, y * pl.w * 4, (y + 1) * pl.w * 4);
    }
  }

  const singlePage = pages.length === 1;
  const outPages = pages.map((p, i) => {
    const usedPx = p.frames.reduce((s, pl) => s + pl.w * pl.h, 0);
    return {
      index: i,
      file: singlePage ? 'atlas.png' : `atlas_${i}.png`,
      width: pageSize,
      height: pageSize,
      frame_count: p.frames.length,
      used_px: usedPx,
      utilization: +(usedPx / (pageSize * pageSize)).toFixed(4),
      pixels: pageBuffers[i],
    };
  });

  const atlasFrames = placements.map((pl) => {
    const m = pl.frame.meta;
    const data = pl.frame.data;
    const hashes = frameHashes(m, data);
    return {
      name: m.name,
      page: pl.page,
      group: m.group,
      anim: m.anim,
      dir: m.dir ?? null,
      index: m.index,
      frame: { x: pl.x, y: pl.y, w: pl.w, h: pl.h },
      rotated: false,
      trimmed: false,
      spriteSourceSize: { x: 0, y: 0, w: pl.w, h: pl.h },
      sourceSize: { w: pl.w, h: pl.h },
      duration: m.duration_ms ?? 100,
      loop: !!m.loop,
      anchor: m.anchor ? { x: m.anchor[0], y: m.anchor[1] } : null,
      events: m.events || [],
      flip_of: m.flip_of ?? null,
      tier: m.tier ?? null,
      hashes,
    };
  });

  const atlas = {
    tool: 'pack_atlas-prototype',
    version: 1,
    name: opts.name || 'atlas',
    page_size: [pageSize, pageSize],
    gutter,
    border,
    algo,
    source_hash: atlasSourceHash(frames),
    pages: outPages.map(({ pixels, ...rest }) => rest),
    frames: atlasFrames,
  };
  return { atlas, pages: outPages, placements };
}

export function atlasSourceHash(frames) {
  const lines = frames
    .map((f) => `${f.meta.name}:${sha256Hex(f.data)}`)
    .sort();
  return 'sha256:' + sha256Hex(lines.join('\n'));
}

export function frameHashes(meta, data) {
  const W = meta.width;
  const H = meta.height;
  const colorSet = new Set();
  const sil = Buffer.alloc(W * H);
  for (let i = 0, p = 0; i < data.length; i += 4, p++) {
    if (data[i + 3] > 0) {
      sil[p] = 1;
      colorSet.add('#' + ((data[i] << 16) | (data[i + 1] << 8) | data[i + 2]).toString(16).padStart(6, '0'));
    }
  }
  return {
    frameHash: 'sha256:' + sha256Hex(data),
    silhouetteHash: 'sha256:' + sha256Hex(sil),
    paletteHash: 'sha256:' + sha256Hex([...colorSet].sort().join(',')),
  };
}

/** Extract one frame's pixels from a decoded page buffer. */
export function extractFrame(pagePixels, pageWidth, frameEntry) {
  const { x, y, w, h } = frameEntry.frame;
  const out = Buffer.alloc(w * h * 4);
  for (let row = 0; row < h; row++) {
    pagePixels.copy(out, row * w * 4, ((y + row) * pageWidth + x) * 4, ((y + row) * pageWidth + x + w) * 4);
  }
  return out;
}

/** Sweep-line layout check: bounds, no overlap, gutter >= requested. */
export function checkLayout(atlas, pages, opts = {}) {
  const errors = [];
  const gutter = atlas.gutter ?? 2;
  const border = atlas.border ?? gutter;
  for (const page of atlas.pages) {
    const pageFrames = atlas.frames.filter((f) => f.page === page.index);
    const rects = pageFrames
      .map((f) => ({ name: f.name, x: f.frame.x, y: f.frame.y, w: f.frame.w, h: f.frame.h }))
      .sort((a, b) => a.x - b.x || a.y - b.y || (a.name < b.name ? -1 : 1));
    for (const r of rects) {
      if (r.x < border || r.y < border || r.x + r.w > page.width - border || r.y + r.h > page.height - border) {
        errors.push({ code: 'ATLAS-BOUNDS', name: r.name, msg: `rect (${r.x},${r.y},${r.w},${r.h}) outside page ${page.index} border ${border}` });
      }
    }
    for (let i = 0; i < rects.length; i++) {
      const a = rects[i];
      for (let j = i + 1; j < rects.length; j++) {
        const b = rects[j];
        if (b.x >= a.x + a.w + gutter) break; // x separated by >= gutter: safe
        const yOverlapOrClose = !(b.y >= a.y + a.h + gutter || b.y + b.h + gutter <= a.y);
        if (yOverlapOrClose) {
          const overlap = b.x < a.x + a.w && b.y < a.y + a.h && b.x + b.w > a.x && b.y + b.h > a.y;
          errors.push({
            code: overlap ? 'ATLAS-OVERLAP' : 'ATLAS-GUTTER',
            name: `${a.name} / ${b.name}`,
            msg: overlap ? `frames overlap on page ${page.index}` : `gutter < ${gutter}px between ${a.name} and ${b.name} on page ${page.index}`,
          });
        }
      }
    }
  }
  return errors;
}

/**
 * Validate atlas metadata + budget. `opts`: {tier:'low'|'medium'|'high', normalsBytes, fontsBytes, pngBytesByPage?, frames? (source frames for roundtrip)}
 */
export function validateAtlas(atlas, pages, opts = {}) {
  if (!pages) pages = atlas.pages;
  const errors = [];
  const warnings = [];
  const tier = opts.tier || 'high';
  const budgetMiB = opts.budgetMiB ?? BUDGETS_MIB[tier];
  const normalsBytes = opts.normalsBytes ?? 0;
  const fontsBytes = opts.fontsBytes ?? 0;
  const pngBytesByPage = opts.pngBytesByPage || null;
  const frames = opts.frames || null;

  // page checks
  for (const page of atlas.pages) {
    if (!isPOT(page.width) || !isPOT(page.height)) errors.push({ code: 'ATLAS-POT', msg: `page ${page.index} size ${page.width}x${page.height} is not power-of-two` });
    if (page.width > atlas.page_size[0] || page.height > atlas.page_size[1]) errors.push({ code: 'ATLAS-PAGE-SIZE', msg: `page ${page.index} exceeds page_size cap` });
    if (pngBytesByPage && pngBytesByPage[page.index] > PNG_PAGE_LIMIT_BYTES) {
      errors.push({ code: 'ATLAS-PNG-SIZE', msg: `page ${page.index} PNG ${pngBytesByPage[page.index]} B > ${PNG_PAGE_LIMIT_BYTES} B` });
    }
  }
  // frame checks
  const names = new Set();
  for (const f of atlas.frames) {
    if (names.has(f.name)) errors.push({ code: 'ATLAS-DUP-NAME', name: f.name, msg: 'duplicate frame name' });
    names.add(f.name);
    if (f.rotated !== false) errors.push({ code: 'ATLAS-ROTATED', name: f.name, msg: 'rotated must be false' });
    if (f.trimmed !== false) errors.push({ code: 'ATLAS-TRIMMED', name: f.name, msg: 'trimmed must be false' });
    if (f.frame.w !== f.sourceSize.w || f.frame.h !== f.sourceSize.h || f.spriteSourceSize.x !== 0 || f.spriteSourceSize.y !== 0) {
      errors.push({ code: 'ATLAS-SOURCE-SIZE', name: f.name, msg: 'untrimmed frame must have sourceSize == frame size and spriteSourceSize offset 0' });
    }
    if (f.anchor) {
      if (f.anchor.x < 0 || f.anchor.y < 0 || f.anchor.x >= f.sourceSize.w || f.anchor.y >= f.sourceSize.h) {
        errors.push({ code: 'ATLAS-ANCHOR', name: f.name, msg: `anchor (${f.anchor.x},${f.anchor.y}) outside source rect ${f.sourceSize.w}x${f.sourceSize.h}` });
      }
    }
    if (!Array.isArray(f.events)) errors.push({ code: 'ATLAS-EVENTS', name: f.name, msg: 'events must be an array' });
    if (typeof f.duration !== 'number') errors.push({ code: 'ATLAS-DURATION', name: f.name, msg: 'duration must be a number' });
    for (const key of ['frame', 'rotated', 'trimmed', 'spriteSourceSize', 'sourceSize', 'duration', 'anchor', 'events']) {
      if (!(key in f)) errors.push({ code: 'ATLAS-FIELD', name: f.name, msg: `missing field ${key}` });
    }
  }
  // layout
  errors.push(...checkLayout(atlas, pages, opts));

  // frame count / roundtrip
  if (frames) {
    if (frames.length !== atlas.frames.length) errors.push({ code: 'ATLAS-COUNT', msg: `atlas has ${atlas.frames.length} frames, source has ${frames.length}` });
    const byName = new Map(atlas.frames.map((f) => [f.name, f]));
    const pageByIndex = new Map(pages.map((p) => [p.index, p]));
    for (const f of frames) {
      const af = byName.get(f.meta.name);
      if (!af) {
        errors.push({ code: 'ATLAS-MISSING-FRAME', name: f.meta.name, msg: 'source frame missing from atlas' });
        continue;
      }
      const page = pageByIndex.get(af.page);
      const extracted = extractFrame(page.pixels, page.width, af);
      if (!extracted.equals(Buffer.from(f.data))) errors.push({ code: 'ATLAS-ROUNDTRIP', name: f.meta.name, msg: 'extracted pixels differ from source frame' });
      if (af.anchor && f.meta.anchor) {
        if (af.anchor.x !== f.meta.anchor[0] || af.anchor.y !== f.meta.anchor[1]) errors.push({ code: 'ATLAS-ANCHOR-META', name: f.meta.name, msg: 'anchor metadata mismatch' });
      }
      if (af.duration !== (f.meta.duration_ms ?? 100)) errors.push({ code: 'ATLAS-DURATION-META', name: f.meta.name, msg: 'duration metadata mismatch' });
      if (JSON.stringify(af.events) !== JSON.stringify(f.meta.events || [])) errors.push({ code: 'ATLAS-EVENTS-META', name: f.meta.name, msg: 'events metadata mismatch' });
    }
  }

  // budget
  const textureBytes = pages.reduce((s, p) => s + p.width * p.height * 4, 0);
  const totalBytes = textureBytes + normalsBytes + fontsBytes;
  const budgetBytes = budgetMiB * 1024 * 1024;
  if (totalBytes > budgetBytes) {
    errors.push({ code: 'ATLAS-BUDGET', msg: `texture total ${(totalBytes / 1024 / 1024).toFixed(2)} MiB exceeds ${tier} budget ${budgetMiB} MiB` });
  }
  const maxUtil = Math.max(0, ...atlas.pages.map((p) => p.utilization || 0));
  if (maxUtil < UTILIZATION_TARGET) {
    warnings.push({ code: 'ATLAS-UTIL', msg: `max page utilization ${(maxUtil * 100).toFixed(1)}% < target ${(UTILIZATION_TARGET * 100).toFixed(0)}% (warn only for small samples)` });
  }

  const totals = {
    frames: atlas.frames.length,
    pages: atlas.pages.length,
    textureBytes,
    textureMiB: +(textureBytes / 1024 / 1024).toFixed(3),
    normalsBytes,
    fontsBytes,
    totalBytes,
    totalMiB: +(totalBytes / 1024 / 1024).toFixed(3),
    budgetTier: tier,
    budgetMiB,
    budgetOk: totalBytes <= budgetBytes,
    utilizationMax: +maxUtil.toFixed(4),
    utilizationMean: +(atlas.pages.reduce((s, p) => s + (p.utilization || 0), 0) / Math.max(1, atlas.pages.length)).toFixed(4),
  };
  return { ok: errors.length === 0, errors, warnings, totals };
}

/** art.lock.json — per-frame lock entries (ch.25 §2.3 / fusion-notes §7.9). */
export function buildLock(atlas) {
  const lock = {};
  for (const f of [...atlas.frames].sort((a, b) => (a.name < b.name ? -1 : 1))) {
    lock[f.name] = {
      w: f.frame.w,
      h: f.frame.h,
      rect: [f.frame.x, f.frame.y, f.frame.w, f.frame.h],
      anchor: f.anchor ? [f.anchor.x, f.anchor.y] : null,
      duration_ms: f.duration,
      events: f.events,
      palette_hash: f.hashes.paletteHash,
      silhouette_hash: f.hashes.silhouetteHash,
      frame_hash: f.hashes.frameHash,
      ai_assisted: false,
    };
  }
  return lock;
}

/** Serialize atlas metadata to a RON-like text (field names mirror ch.25 §2.3 Atlas/Frame). */
export function toRon(atlas) {
  const q = (s) => JSON.stringify(s);
  const opt = (v) => (v === null || v === undefined ? 'None' : `Some(${v})`);
  const lines = [];
  lines.push('Atlas(');
  lines.push(`  name: ${q(atlas.name)},`);
  lines.push('  version: 1,');
  lines.push(`  page_size: (${atlas.page_size[0]}, ${atlas.page_size[1]}),`);
  lines.push(`  gutter: ${atlas.gutter},`);
  lines.push(`  border: ${atlas.border},`);
  lines.push(`  algo: ${q(atlas.algo)},`);
  lines.push(`  source_hash: ${q(atlas.source_hash)},`);
  lines.push('  pages: [');
  for (const p of atlas.pages) {
    lines.push(`    Page(index: ${p.index}, file: ${q(p.file)}, width: ${p.width}, height: ${p.height}, frame_count: ${p.frame_count}, utilization: ${p.utilization}),`);
  }
  lines.push('  ],');
  lines.push('  frames: [');
  for (const f of atlas.frames) {
    const rect = `(${f.frame.x}, ${f.frame.y}, ${f.frame.w}, ${f.frame.h})`;
    const canvas = `(${f.sourceSize.w}, ${f.sourceSize.h})`;
    const anchor = f.anchor ? `Some((${f.anchor.x}, ${f.anchor.y}))` : 'None';
    const events = '[' + f.events.map(([i, k]) => `(${i}, ${q(k)})`).join(', ') + ']';
    lines.push(
      `    Frame(name: ${q(f.name)}, page: ${f.page}, group: ${q(f.group)}, anim: ${q(f.anim)}, dir: ${f.dir === null ? 'None' : `Some(${q(f.dir)})`}, index: ${f.index}, ` +
        `rect: ${rect}, rotated: false, trimmed: false, canvas: ${canvas}, anchor: ${anchor}, duration_ms: ${f.duration}, loop: ${f.loop}, events: ${events}, ` +
        `flip_of: ${f.flip_of === null ? 'None' : `Some(${q(f.flip_of)})`}, ai_assisted: false),`
    );
  }
  lines.push('  ],');
  lines.push(')');
  return lines.join('\n') + '\n';
}

export { OUTLINE };
