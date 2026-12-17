#!/usr/bin/env node
// Build deliberate bad fixtures (>= 6; 14 cases) from the clean sample and verify each is
// caught by artqa. Output: out/bad/<case>/{jobs.json, raw/<job>/{manifest.json, *.png}},
// out/bad/jobs.json (all cases combined), out/bad/expected.json.
// Usage: node tools/make_bad_fixtures.mjs [--out out/bad]

import fs from 'node:fs';
import path from 'node:path';
import { parseArgs, readJson, writeJson, ensureDir, writeFileEnsured, rmrf, PROJECT_ROOT } from './lib/fsutil.mjs';
import { generateJob, specHashOf, contentHash, flipHorizontal } from './lib/artgen.mjs';
import { encodePng } from './lib/png.mjs';
import { PALETTE, OUTLINE } from './lib/palette.mjs';

function cloneFrames(frames) {
  return frames.map((f) => ({ meta: structuredClone(f.meta), data: Buffer.from(f.data) }));
}
function px(data, W, x, y) {
  return (y * W + x) * 4;
}
function setRgb(data, W, x, y, rgb, a = 255) {
  const i = px(data, W, x, y);
  data[i] = rgb[0];
  data[i + 1] = rgb[1];
  data[i + 2] = rgb[2];
  data[i + 3] = a;
}
function rgbOf(data, W, x, y) {
  const i = px(data, W, x, y);
  return [data[i], data[i + 1], data[i + 2]];
}
function isOutline(data, W, x, y) {
  const c = rgbOf(data, W, x, y);
  return c[0] === OUTLINE.rgb[0] && c[1] === OUTLINE.rgb[1] && c[2] === OUTLINE.rgb[2];
}

/**
 * @returns {Array<{case:string, job:object, frames:Array<{meta,data,actual?}>, manifest:object, expected:string[], expectOk:boolean, desc:string}>}
 */
export function buildBadCases(spec) {
  const specJobs = spec.jobs || [];
  const genCache = new Map();
  const getJob = (id) => {
    if (!genCache.has(id)) {
      const job = specJobs.find((j) => j.id === id);
      if (!job) throw new Error(`missing sample job ${id}`);
      genCache.set(id, generateJob(job));
    }
    const g = genCache.get(id);
    return { job: g.job, frames: cloneFrames(g.frames), manifest: structuredClone(g.manifest) };
  };
  const cases = [];
  const add = (c) => {
    // recompute manifest frame count after mutations
    c.manifest.frame_count = c.manifest.frames.length;
    c.manifest.content_hash = contentHash(c.frames.filter((f) => c.manifest.frames.some((m) => m.name === f.meta.name)));
    c.spec_hash = specHashOf(c.job);
    cases.push(c);
  };

  // 1. semi-transparent pixel
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const f = frames.find((x) => x.meta.name === 'slime_idle_e_01');
    const i = px(f.data, 32, 16, 20);
    f.data[i + 3] = 128;
    add({ case: 'alpha_partial', desc: 'one pixel alpha=128 (semi-transparent)', job, frames, manifest, expected: ['Q3-alpha'], expectOk: false });
  }
  // 2. 65 colors
  {
    const { job, frames, manifest } = getJob('tiles/terrain');
    const f = frames.find((x) => x.meta.name === 'tile_grass_v00');
    const extra = [0x12, 0x34, 0x56];
    for (let k = 0; k < 65; k++) {
      const x = k % 16;
      const y = Math.floor(k / 16);
      const rgb = k < 64 ? PALETTE[k].rgb : extra;
      setRgb(f.data, 16, x, y, rgb, 255);
    }
    add({ case: 'colors_65', desc: 'tile repainted with 65 unique colors (64 palette + #123456)', job, frames, manifest, expected: ['Q2-colors', 'Q2-palette'], expectOk: false });
  }
  // 3. wrong size
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const f = frames.find((x) => x.meta.name === 'goblin_walk_e_01');
    const cropped = Buffer.alloc(32 * 16 * 4);
    f.data.copy(cropped, 0, 0, 32 * 16 * 4);
    f.data = cropped;
    f.actual = { width: 32, height: 16 };
    add({ case: 'wrong_size', desc: 'goblin walk frame exported 32x16 while manifest says 32x32', job, frames, manifest, expected: ['Q1-size'], expectOk: false });
  }
  // 4. missing frame file (manifest keeps the entry, PNG deleted from disk)
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    frames.splice(frames.findIndex((x) => x.meta.name === 'wolf_idle_e_02'), 1);
    add({ case: 'missing_frame', desc: 'wolf_idle_e_02 declared in manifest but PNG deleted from disk', job, frames, manifest, expected: ['Q17-missing'], expectOk: false, expectedFrameCount: job.count });
  }
  // 5. extra file
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const extraFrame = { meta: structuredClone(frames[0].meta), data: Buffer.from(frames[0].data) };
    extraFrame.meta.name = 'wolf_extra_e_99';
    extraFrame.meta.file = 'wolf_extra_e_99.png';
    add({ case: 'extra_frame', desc: 'extra wolf_extra_e_99.png on disk, not declared in manifest', job, frames, manifest, expected: ['Q17-extra'], expectOk: false, extraFiles: ['wolf_extra_e_99.png'], writeExtra: extraFrame });
  }
  // 6. palette drift within animation
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const f = frames.find((x) => x.meta.name === 'wolf_walk_e_02');
    const foreign = [[0x16, 0x3f, 0x63], [0x1b, 0x4f, 0x6e], [0x2a, 0x6a, 0x8e], [0x8f, 0xd2, 0xf4]];
    for (let y = 0; y < 32; y++) {
      for (let x = 0; x < 32; x++) {
        const i = px(f.data, 32, x, y);
        if (f.data[i + 3] !== 255) continue;
        if (isOutline(f.data, 32, x, y)) continue;
        const lum = f.data[i] + f.data[i + 1] + f.data[i + 2];
        setRgb(f.data, 32, x, y, foreign[Math.min(3, Math.floor(lum / 200))], 255);
      }
    }
    add({ case: 'palette_drift', desc: 'wolf_walk_e_02 recolored with a foreign water ramp', job, frames, manifest, expected: ['Q11-drift'], expectOk: false });
  }
  // 7. seam bad tile
  {
    const { job, frames, manifest } = getJob('tiles/terrain');
    const f = frames.find((x) => x.meta.name === 'tile_stone_v00');
    const light = PALETTE[55].rgb; // P56
    const dark = PALETTE[48].rgb; // P49
    for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) setRgb(f.data, 16, x, y, x < 8 ? light : dark, 255);
    add({ case: 'seam_bad', desc: 'tile_stone_v00 hard left/right split (non-periodic wrap edge)', job, frames, manifest, expected: ['Q7-seam'], expectOk: false });
  }
  // 8. foot line jump
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const f = frames.find((x) => x.meta.name === 'bird_walk_e_01');
    const shifted = Buffer.alloc(32 * 32 * 4);
    for (let y = 3; y < 32; y++) f.data.copy(shifted, (y - 3) * 32 * 4, y * 32 * 4, (y + 1) * 32 * 4);
    f.data = shifted;
    add({ case: 'footline_jump', desc: 'bird_walk_e_01 shifted up 3px (foot line jumps 30 -> 27)', job, frames, manifest, expected: ['Q12-footline'], expectOk: false });
  }
  // 9. loop pop (warning only): shift last idle frame 4px right (same palette/edges/footline)
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const f = frames.find((x) => x.meta.name === 'slime_idle_s_03');
    const shifted = Buffer.alloc(32 * 32 * 4);
    for (let y = 0; y < 32; y++) {
      for (let x = 0; x < 32 - 4; x++) {
        f.data.copy(shifted, (y * 32 + (x + 4)) * 4, (y * 32 + x) * 4, (y * 32 + x + 1) * 4);
      }
    }
    f.data = shifted;
    add({ case: 'loop_pop', desc: 'slime_idle_s_03 shifted 4px right (loop seam pop)', job, frames, manifest, expected: ['Q13-loop'], expectOk: true, expectWarningsOnly: true });
  }
  // 10. duplicate frame
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const a = frames.find((x) => x.meta.name === 'goblin_idle_n_00');
    const b = frames.find((x) => x.meta.name === 'goblin_idle_n_01');
    b.data = Buffer.from(a.data);
    add({ case: 'duplicate_frame', desc: 'goblin_idle_n_01 pixels copied from goblin_idle_n_00', job, frames, manifest, expected: ['Q14-duplicate'], expectOk: false });
  }
  // 11. w direction without flip_of
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const m = manifest.frames.find((x) => x.name === 'wolf_walk_w_00');
    m.flip_of = null;
    add({ case: 'w_without_flip', desc: 'wolf_walk_w_00 has dir=w but flip_of=null', job, frames, manifest, expected: ['Q15-dir'], expectOk: false });
  }
  // 12. coverage / unkeyed background
  {
    const { job, frames, manifest } = getJob('icons/basic');
    const f = frames.find((x) => x.meta.name === 'icon_ui_heart');
    const rgb = PALETTE[16].rgb; // P17
    for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) setRgb(f.data, 32, x, y, rgb, 255);
    add({ case: 'coverage_unkeyed', desc: 'icon_ui_heart fully opaque 32x32 (background not keyed)', job, frames, manifest, expected: ['Q4-coverage', 'Q3-edge'], expectOk: false });
  }
  // 13. wrong outline color (warning at T1): all bird idle frames use P17 instead of P02
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const accent = PALETTE[16].rgb; // P17
    for (const f of frames) {
      if (f.meta.creature !== 'bird' || f.meta.anim !== 'idle') continue;
      for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) if (isOutline(f.data, 32, x, y)) setRgb(f.data, 32, x, y, accent, 255);
    }
    add({ case: 'outline_wrong', desc: 'bird idle frames outline recolored P17 instead of P02', job, frames, manifest, expected: ['Q5-outline'], expectOk: true, expectWarningsOnly: true });
  }
  // 14. missing hit event
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    for (const m of manifest.frames) if (m.creature === 'slime' && m.anim === 'attack' && m.dir === 'e') m.events = [];
    for (const f of frames) if (f.meta.creature === 'slime' && f.meta.anim === 'attack' && f.meta.dir === 'e') f.meta.events = [];
    add({ case: 'event_missing_hit', desc: 'slime attack e animation declares no hit event', job, frames, manifest, expected: ['Q15-event'], expectOk: false });
  }
  // 15. animation frame count mismatch (manifest + files 3 frames, spec says 4)
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const name = 'bird_walk_n_03';
    manifest.frames.splice(manifest.frames.findIndex((m) => m.name === name), 1);
    frames.splice(frames.findIndex((x) => x.meta.name === name), 1);
    add({ case: 'anim_short', desc: 'bird walk n has 3 frames instead of spec 4', job, frames, manifest, expected: ['Q17-count'], expectOk: false, expectedFrameCount: job.count });
  }
  // 16. anchor out of canvas
  {
    const { job, frames, manifest } = getJob('creatures/placeholders');
    const m = manifest.frames.find((x) => x.name === 'goblin_attack_s_00');
    m.anchor = [40, 30];
    add({ case: 'anchor_out', desc: 'goblin_attack_s_00 anchor [40,30] outside 32x32 canvas', job, frames, manifest, expected: ['Q16-anchor'], expectOk: false });
  }
  // 17. transparent pixel with non-zero RGB
  {
    const { job, frames, manifest } = getJob('icons/basic');
    const f = frames.find((x) => x.meta.name === 'icon_nature_droplet');
    setRgb(f.data, 32, 0, 0, [255, 0, 255], 0);
    add({ case: 'transparent_rgb', desc: 'icon_nature_droplet transparent pixel has RGB #ff00ff', job, frames, manifest, expected: ['Q3-rgb'], expectOk: false });
  }
  return cases;
}

export function writeBadFixtures({ outDir = path.join(PROJECT_ROOT, 'out', 'bad'), specPath = path.join(PROJECT_ROOT, 'jobs', 'sample-jobs.json') } = {}) {
  const spec = readJson(specPath);
  const cases = buildBadCases(spec);
  rmrf(outDir);
  ensureDir(outDir);
  const indexEntries = [];
  const expected = {};
  for (const c of cases) {
    const caseDir = path.join(outDir, c.case);
    const jobDir = path.join(caseDir, 'raw', c.job.id);
    ensureDir(jobDir);
    for (const f of c.frames) {
      const w = f.actual?.width ?? f.meta.width;
      const h = f.actual?.height ?? f.meta.height;
      writeFileEnsured(path.join(jobDir, f.meta.file), encodePng(w, h, f.data));
    }
    if (c.writeExtra) {
      const f = c.writeExtra;
      writeFileEnsured(path.join(jobDir, f.meta.file), encodePng(f.meta.width, f.meta.height, f.data));
    }
    const manifest = { ...c.manifest, frame_count: c.manifest.frames.length };
    writeJson(path.join(jobDir, 'manifest.json'), manifest);
    const entry = {
      id: c.job.id,
      kind: c.job.kind,
      tier: c.job.tier || 'T1',
      dir: `raw/${c.job.id}`,
      manifest: `raw/${c.job.id}/manifest.json`,
      spec_hash: c.spec_hash,
      content_hash: manifest.content_hash,
      frame_count: manifest.frame_count,
      expected_frame_count: c.expectedFrameCount ?? c.job.count,
      size: manifest.size,
      seed: c.job.seed,
    };
    writeJson(path.join(caseDir, 'jobs.json'), { version: 1, seed: spec.seed ?? 135, jobs: [entry] });
    indexEntries.push({ ...entry, dir: `${c.case}/${entry.dir}`, manifest: `${c.case}/${entry.manifest}`, id: c.case });
    expected[c.case] = { expected: c.expected, expectOk: c.expectOk, expectWarningsOnly: !!c.expectWarningsOnly, desc: c.desc };
  }
  writeJson(path.join(outDir, 'jobs.json'), { version: 1, seed: spec.seed ?? 135, jobs: indexEntries });
  writeJson(path.join(outDir, 'expected.json'), expected);
  return { outDir, cases: cases.map((c) => ({ case: c.case, expected: c.expected, expectOk: c.expectOk, desc: c.desc })), expected };
}

if (import.meta.url === `file://${process.argv[1].replace(/\\/g, '/')}` || process.argv[1].endsWith('make_bad_fixtures.mjs')) {
  const args = parseArgs(process.argv.slice(2));
  const outDir = path.resolve(args.out || path.join(PROJECT_ROOT, 'out', 'bad'));
  const res = writeBadFixtures({ outDir });
  console.log(JSON.stringify({ ok: true, out: outDir, cases: res.cases.length, expected: res.expected }, null, 2));
}
