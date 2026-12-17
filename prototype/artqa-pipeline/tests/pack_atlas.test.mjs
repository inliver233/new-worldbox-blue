import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { generateJob } from '../tools/lib/artgen.mjs';
import { encodePng, decodePng } from '../tools/lib/png.mjs';
import {
  packFrames,
  validateAtlas,
  checkLayout,
  extractFrame,
  buildLock,
  toRon,
  frameHashes,
  atlasSourceHash,
  BUDGETS_MIB,
} from '../tools/lib/packer.mjs';
import { tmpDir, cleanup, runCli, loadSpec } from './helpers.mjs';

let sampleFrames = null;
function frames() {
  if (!sampleFrames) {
    const spec = loadSpec();
    sampleFrames = spec.jobs.flatMap((j) => generateJob(j).frames);
  }
  return sampleFrames;
}

function mkAtlas(frameList, { pageSize = 64, gutter = 2, border = 2, pages = 1 } = {}) {
  const outPages = Array.from({ length: pages }, (_, i) => ({
    index: i,
    file: pages === 1 ? 'atlas.png' : `atlas_${i}.png`,
    width: pageSize,
    height: pageSize,
    frame_count: frameList.filter((f) => f.page === i).length,
    used_px: frameList.filter((f) => f.page === i).reduce((s, f) => s + f.frame.w * f.frame.h, 0),
    utilization: 0.5,
  }));
  return {
    tool: 'test',
    version: 1,
    name: 'atlas',
    page_size: [pageSize, pageSize],
    gutter,
    border,
    algo: 'skyline',
    source_hash: 'sha256:test',
    pages: outPages,
    frames: frameList,
  };
}

function mkFrame(name, x, y, w, h, extra = {}) {
  return {
    name,
    page: 0,
    group: 'g',
    anim: 'idle',
    dir: 'e',
    index: 0,
    frame: { x, y, w, h },
    rotated: false,
    trimmed: false,
    spriteSourceSize: { x: 0, y: 0, w, h },
    sourceSize: { w, h },
    duration: 100,
    loop: true,
    anchor: { x: Math.floor(w / 2), y: h - 2 },
    events: [],
    flip_of: null,
    hashes: { frameHash: 'h', silhouetteHash: 's', paletteHash: 'p' },
    ...extra,
  };
}

test('packFrames + validateAtlas on the 232-frame sample: valid, all frames placed, no layout errors', () => {
  const src = frames();
  const { atlas, pages } = packFrames(src, { pageSize: 2048, gutter: 2, border: 2, algo: 'skyline', tier: 'high' });
  const v = validateAtlas(atlas, pages, { tier: 'high', pngBytesByPage: pages.map(() => 0), frames: src });
  assert.equal(v.ok, true, JSON.stringify(v.errors.slice(0, 3)));
  assert.equal(atlas.frames.length, 232);
  assert.equal(pages.length, 1);
  assert.equal(pages[0].file, 'atlas.png');
  assert.equal(new Set(atlas.frames.map((f) => f.name)).size, 232);
  assert.ok(atlas.frames.every((f) => f.rotated === false && f.trimmed === false));
  assert.equal(checkLayout(atlas, pages).length, 0);
  assert.equal(atlas.source_hash, atlasSourceHash(src));
  assert.equal(v.totals.textureMiB, 16);
  assert.equal(v.totals.budgetOk, true);
});

test('atlas roundtrip: decoding atlas PNG and extracting each frame equals the source pixels', () => {
  const src = frames();
  const { atlas, pages } = packFrames(src, { pageSize: 1024, gutter: 2, border: 2, algo: 'skyline' });
  assert.ok(pages.length >= 1);
  const decoded = pages.map((p) => decodePng(encodePng(p.width, p.height, p.pixels)));
  const byName = new Map(src.map((f) => [f.meta.name, f.data]));
  let checked = 0;
  for (const af of atlas.frames) {
    const page = decoded[af.page];
    const ex = extractFrame(page.data, page.width, af);
    const expected = byName.get(af.name);
    assert.ok(expected, `source frame ${af.name}`);
    assert.ok(ex.equals(expected), `roundtrip mismatch for ${af.name}`);
    checked++;
  }
  assert.equal(checked, 232);
});

test('packFrames is deterministic: same input -> identical atlas JSON and page pixels', () => {
  const src = frames();
  const a = packFrames(src, { pageSize: 1024, gutter: 2, algo: 'skyline' });
  const b = packFrames(src, { pageSize: 1024, gutter: 2, algo: 'skyline' });
  assert.equal(JSON.stringify(a.atlas), JSON.stringify(b.atlas));
  assert.equal(a.pages.length, b.pages.length);
  for (let i = 0; i < a.pages.length; i++) assert.ok(a.pages[i].pixels.equals(b.pages[i].pixels));
});

test('atlas metadata fields: frame rect, rotated/trimmed, spriteSourceSize, sourceSize, duration, anchor, events', () => {
  const src = frames();
  const { atlas } = packFrames(src, { pageSize: 1024, gutter: 2, border: 2, algo: 'skyline' });
  const srcBy = new Map(src.map((f) => [f.meta.name, f.meta]));
  for (const f of atlas.frames) {
    for (const k of ['name', 'page', 'group', 'anim', 'dir', 'index', 'frame', 'rotated', 'trimmed', 'spriteSourceSize', 'sourceSize', 'duration', 'anchor', 'events', 'loop']) {
      assert.ok(k in f, `${f.name} missing ${k}`);
    }
    assert.deepEqual(Object.keys(f.frame).sort(), ['h', 'w', 'x', 'y']);
    const m = srcBy.get(f.name);
    assert.equal(f.sourceSize.w, m.width);
    assert.equal(f.sourceSize.h, m.height);
    assert.equal(f.frame.w, m.width);
    assert.equal(f.frame.h, m.height);
    assert.deepEqual(f.spriteSourceSize, { x: 0, y: 0, w: m.width, h: m.height });
    assert.equal(f.duration, m.duration_ms);
    assert.deepEqual(f.events, m.events);
    assert.equal(f.loop, m.loop);
    if (m.anchor) assert.deepEqual(f.anchor, { x: m.anchor[0], y: m.anchor[1] });
    else assert.equal(f.anchor, null);
  }
  const ron = toRon(atlas);
  assert.match(ron, /^Atlas\(/);
  assert.match(ron, /Frame\(name: "tile_grass_v00"/);
  assert.match(ron, /rect: \(\d+, \d+, 16, 16\)/);
  assert.match(ron, /rotated: false, trimmed: false/);
  assert.match(ron, /anchor: Some\(\(16, 30\)\)/);
  assert.match(ron, /events: \[\(2, "hit"\)\]/);
});

test('multi-page packing with small pages: POT pages, sequential file names, all frames valid', () => {
  const src = frames();
  const { atlas, pages } = packFrames(src, { pageSize: 128, gutter: 2, border: 2, algo: 'skyline' });
  assert.ok(pages.length > 1, `expected multi-page, got ${pages.length}`);
  for (let i = 0; i < pages.length; i++) assert.equal(pages[i].file, `atlas_${i}.png`);
  assert.ok(atlas.pages.every((p) => (p.width & (p.width - 1)) === 0 && p.width === 128));
  const v = validateAtlas(atlas, pages, { tier: 'high', pngBytesByPage: pages.map(() => 0), frames: src });
  assert.equal(v.ok, true, JSON.stringify(v.errors.slice(0, 3)));
  assert.equal(v.totals.frames, 232);
  assert.equal(v.totals.pages, pages.length);
});

test('shelf and skyline algorithms both produce valid, complete atlases', () => {
  const src = frames();
  for (const algo of ['skyline', 'shelf']) {
    const { atlas, pages } = packFrames(src, { pageSize: 512, gutter: 2, border: 2, algo });
    const v = validateAtlas(atlas, pages, { tier: 'high', pngBytesByPage: pages.map(() => 0), frames: src });
    assert.equal(v.ok, true, `${algo}: ${JSON.stringify(v.errors.slice(0, 3))}`);
    assert.equal(atlas.frames.length, 232);
    assert.equal(checkLayout(atlas, pages).length, 0);
  }
});

test('checkLayout catches overlap, gutter violation and out-of-bounds', () => {
  const overlap = mkAtlas([mkFrame('a', 4, 4, 10, 10), mkFrame('b', 10, 10, 10, 10)]);
  assert.ok(checkLayout(overlap, null).some((e) => e.code === 'ATLAS-OVERLAP'));
  const gutter = mkAtlas([mkFrame('a', 4, 4, 10, 10), mkFrame('b', 15, 4, 10, 10)]); // gap 1 < 2
  assert.ok(checkLayout(gutter, null).some((e) => e.code === 'ATLAS-GUTTER'));
  const bounds = mkAtlas([mkFrame('a', 60, 4, 10, 10)]); // 60+10 > 64-2
  assert.ok(checkLayout(bounds, null).some((e) => e.code === 'ATLAS-BOUNDS'));
  const ok = mkAtlas([mkFrame('a', 2, 2, 10, 10), mkFrame('b', 14, 2, 10, 10), mkFrame('c', 2, 14, 10, 10)]);
  assert.equal(checkLayout(ok, null).length, 0);
});

test('budget checks: low 16 / medium 64 / high 128 MiB boundaries', () => {
  assert.deepEqual(BUDGETS_MIB, { low: 16, medium: 64, high: 128 });
  const p2048 = (n) => Array.from({ length: n }, (_, i) => ({ index: i, width: 2048, height: 2048 }));
  const a4 = mkAtlas([], { pageSize: 2048, pages: 4 });
  assert.equal(validateAtlas(a4, p2048(4), { tier: 'medium' }).totals.totalMiB, 64);
  assert.equal(validateAtlas(a4, p2048(4), { tier: 'medium' }).ok, true);
  const over = validateAtlas(a4, p2048(4), { tier: 'medium', normalsBytes: 1 });
  assert.equal(over.ok, false);
  assert.ok(over.errors.some((e) => e.code === 'ATLAS-BUDGET'));
  assert.equal(validateAtlas(a4, p2048(4), { tier: 'low' }).ok, false);
  const p4096 = [{ index: 0, width: 4096, height: 4096 }, { index: 1, width: 4096, height: 4096 }];
  const a2 = mkAtlas([], { pageSize: 4096, pages: 2 });
  assert.equal(validateAtlas(a2, p4096, { tier: 'high' }).totals.totalMiB, 128);
  assert.equal(validateAtlas(a2, p4096, { tier: 'high' }).ok, true);
  assert.equal(validateAtlas(a2, p4096, { tier: 'high', fontsBytes: 1 }).ok, false);
});

test('validateAtlas catches metadata violations (rotated, trimmed, duplicate name, bad anchor, missing field)', () => {
  const bad = mkAtlas([
    mkFrame('a', 2, 2, 10, 10, { rotated: true }),
    mkFrame('a', 14, 2, 10, 10, { trimmed: true }),
    mkFrame('c', 2, 14, 10, 10, { anchor: { x: 12, y: 5 } }),
  ]);
  const v = validateAtlas(bad, null, { tier: 'high' });
  assert.equal(v.ok, false);
  const codes = new Set(v.errors.map((e) => e.code));
  for (const c of ['ATLAS-ROTATED', 'ATLAS-TRIMMED', 'ATLAS-DUP-NAME', 'ATLAS-ANCHOR']) assert.ok(codes.has(c), `expected ${c}`);
  const missingField = mkAtlas([mkFrame('d', 2, 2, 10, 10)]);
  delete missingField.frames[0].duration;
  const v2 = validateAtlas(missingField, null, { tier: 'high' });
  assert.ok(v2.errors.some((e) => e.code === 'ATLAS-FIELD' || e.code === 'ATLAS-DURATION'));
});

test('art.lock.json entries: hashes match frameHashes and fields follow ch.25 schema', () => {
  const src = frames();
  const { atlas } = packFrames(src, { pageSize: 1024, gutter: 2 });
  const lock = buildLock(atlas);
  assert.equal(Object.keys(lock).length, 232);
  const f = src.find((x) => x.meta.name === 'wolf_attack_e_02');
  const h = frameHashes(f.meta, f.data);
  const e = lock['wolf_attack_e_02'];
  assert.equal(e.w, 32);
  assert.equal(e.h, 32);
  assert.equal(e.rect.length, 4);
  assert.deepEqual(e.anchor, [16, 30]);
  assert.equal(e.duration_ms, 60);
  assert.deepEqual(e.events, [[2, 'hit']]);
  assert.equal(e.frame_hash, h.frameHash);
  assert.equal(e.silhouette_hash, h.silhouetteHash);
  assert.equal(e.palette_hash, h.paletteHash);
  assert.equal(e.ai_assisted, false);
});

test('pack_atlas CLI: exit 0 on success, 1 on budget failure, 2 on usage error', () => {
  const out = tmpDir('pack-cli');
  try {
    const run = runCli('tools/artgen/cli.mjs', ['run', '--spec', 'jobs/sample-jobs.json', '--out', out]);
    assert.equal(run.status, 0, run.stderr);
    const atlasDir = path.join(out, 'atlas');
    const pack = runCli('tools/pack_atlas/cli.mjs', ['pack', '--jobs', path.join(out, 'jobs.json'), '--out', atlasDir, '--page', '2048', '--algo', 'skyline']);
    assert.equal(pack.status, 0, pack.stdout + pack.stderr);
    for (const f of ['atlas.png', 'atlas.json', 'atlas.ron', 'art.lock.json', 'atlas_report.json']) {
      assert.ok(fs.existsSync(path.join(atlasDir, f)), `missing ${f}`);
    }
    const rep = JSON.parse(fs.readFileSync(path.join(atlasDir, 'atlas_report.json'), 'utf8'));
    assert.equal(rep.ok, true);
    assert.equal(rep.frames, 232);
    assert.equal(rep.pages.length, 1);
    assert.equal(rep.totals.budgetOk, true);

    // 4096^2 page = 64 MiB > low 16 MiB budget -> exit 1
    const fail = runCli('tools/pack_atlas/cli.mjs', ['pack', '--jobs', path.join(out, 'jobs.json'), '--out', path.join(out, 'atlas_fail'), '--page', '4096', '--tier', 'low']);
    assert.equal(fail.status, 1);
    const frep = JSON.parse(fs.readFileSync(path.join(out, 'atlas_fail', 'atlas_report.json'), 'utf8'));
    assert.equal(frep.ok, false);
    assert.ok(frep.errors.some((e) => e.code === 'ATLAS-BUDGET'));

    assert.equal(runCli('tools/pack_atlas/cli.mjs', ['pack']).status, 2);
    assert.equal(runCli('tools/pack_atlas/cli.mjs', ['bogus']).status, 2);
  } finally {
    cleanup(out);
  }
});
