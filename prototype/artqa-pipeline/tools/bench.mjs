#!/usr/bin/env node
// Performance benchmark for the artqa-pipeline prototype:
//   generate N frames -> PNG encode -> artqa check -> pack_atlas (skyline/shelf) -> validate.
// Workloads: sample (232), N=300, N=4060 (ch.25 §9.1 profile: 40x34 + 80x18 + 180x7).
// Usage: node tools/bench.mjs [--json results/run1.json] [--label run1] [--keep-tmp]

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseArgs, readJson, writeJson, ensureDir, writeFileEnsured, rmrf, hostBanner, PROJECT_ROOT } from './lib/fsutil.mjs';
import { generateJob, generateSyntheticFrames, contentHash } from './lib/artgen.mjs';
import { encodePng, decodePng } from './lib/png.mjs';
import { checkFrames } from './lib/artqa.mjs';
import { packFrames, validateAtlas } from './lib/packer.mjs';

const ms = (t0) => +(performance.now() - t0).toFixed(2);

function loadFramesFileBased(root, index) {
  const jobInputs = [];
  for (const entry of index.jobs || []) {
    const jobDir = path.join(root, entry.dir);
    const manifest = readJson(path.join(root, entry.manifest));
    const frames = [];
    const missing = [];
    for (const meta of manifest.frames) {
      const file = path.join(jobDir, meta.file || `${meta.name}.png`);
      if (!fs.existsSync(file)) {
        missing.push(meta.file || `${meta.name}.png`);
        continue;
      }
      const d = decodePng(fs.readFileSync(file));
      frames.push({ meta, actual: { width: d.width, height: d.height }, data: d.data });
    }
    const declared = new Set(manifest.frames.map((m) => m.file || `${m.name}.png`));
    const extra = fs
      .readdirSync(jobDir)
      .filter((f) => f.toLowerCase().endsWith('.png') && !declared.has(f))
      .sort();
    jobInputs.push({ id: entry.id, kind: entry.kind || manifest.kind, dir: entry.dir, manifest, frames, missing, extra, expected_frame_count: entry.frame_count });
  }
  return jobInputs;
}

function benchPack(frames, opts) {
  const t0 = performance.now();
  const { atlas, pages } = packFrames(frames, opts);
  const packMs = ms(t0);
  const te0 = performance.now();
  let pngBytes = 0;
  for (const p of pages) pngBytes += encodePng(p.width, p.height, p.pixels, { mode: 'deflate' }).length;
  const pngMs = ms(te0);
  const tv0 = performance.now();
  const v = validateAtlas(atlas, pages, { tier: opts.tier || 'high', pngBytesByPage: pages.map(() => 0), frames });
  const valMs = ms(tv0);
  return {
    algo: opts.algo,
    pageSize: opts.pageSize,
    packMs,
    atlasPngMs: pngMs,
    atlasPngBytes: pngBytes,
    validateMs: valMs,
    pages: pages.length,
    frames: atlas.frames.length,
    utilizationMax: v.totals.utilizationMax,
    utilizationMean: v.totals.utilizationMean,
    textureMiB: v.totals.textureMiB,
    budgetTier: v.totals.budgetTier,
    budgetMiB: v.totals.budgetMiB,
    budgetOk: v.totals.budgetOk,
    ok: v.ok,
    errors: v.errors.length,
    warnings: v.warnings.length,
    sourceHash: atlas.source_hash,
  };
}

function benchPipeline(jobList, opts = {}) {
  // jobList: [{id, kind, manifest, frames}] — times PNG encode + (optional) disk write + artqa
  const allFrames = jobList.flatMap((j) => j.frames);
  const te0 = performance.now();
  const pngByJob = jobList.map((j) => j.frames.map((f) => encodePng(f.meta.width, f.meta.height, f.data)));
  const pngBytes = pngByJob.flat().reduce((s, b) => s + b.length, 0);
  const pngMs = ms(te0);
  let writeMs = null;
  let checkMs = null;
  let checkResult = null;
  let tmpRoot = null;
  if (opts.fileBased) {
    tmpRoot = path.join(PROJECT_ROOT, 'out', opts.tmpName || '_bench_tmp');
    rmrf(tmpRoot);
    const tw = performance.now();
    const entries = [];
    jobList.forEach((j, ji) => {
      const jobDir = path.join(tmpRoot, 'raw', j.id);
      ensureDir(jobDir);
      j.frames.forEach((f, i) => fs.writeFileSync(path.join(jobDir, f.meta.file), pngByJob[ji][i]));
      writeJson(path.join(jobDir, 'manifest.json'), j.manifest);
      entries.push({ id: j.id, kind: j.kind, tier: j.manifest.tier || 'T1', dir: `raw/${j.id}`, manifest: `raw/${j.id}/manifest.json`, spec_hash: j.manifest.spec_hash, content_hash: j.manifest.content_hash, frame_count: j.manifest.frame_count, expected_frame_count: j.manifest.frame_count, size: j.manifest.size, seed: 135 });
    });
    writeJson(path.join(tmpRoot, 'jobs.json'), { version: 1, seed: 135, jobs: entries });
    writeMs = ms(tw);
    const tc = performance.now();
    const jobInputs = loadFramesFileBased(tmpRoot, readJson(path.join(tmpRoot, 'jobs.json')));
    checkResult = checkFrames(jobInputs, { includeFiles: false });
    checkMs = ms(tc);
  } else {
    const tc = performance.now();
    checkResult = checkFrames(
      jobList.map((j) => ({ id: j.id, kind: j.kind, manifest: j.manifest, frames: j.frames.map((f) => ({ meta: f.meta, data: f.data })), missing: [], extra: [], expected_frame_count: j.manifest.frame_count })),
      { includeFiles: false }
    );
    checkMs = ms(tc);
  }
  return { frames: allFrames.length, pngMs, pngBytes, writeMs, checkMs, checkOk: checkResult.ok, checkErrors: checkResult.summary.errors, checkWarnings: checkResult.summary.warnings, tmpRoot };
}

function main() {
  const args = parseArgs(process.argv.slice(2));
  const label = args.label || 'run';
  const banner = hostBanner();
  const out = { label, started: new Date().toISOString(), host: banner, phases: {} };
  const lines = [];
  const log = (s) => {
    lines.push(s);
    console.log(s);
  };
  log(`[artqa-pipeline bench] label=${label}`);
  log(`host: cpu=${banner.cpu} | cores=${banner.cores} | mem=${banner.memGiB} GiB | os=${banner.os} | node=${banner.node} (v8 ${banner.v8})`);
  log(`note: single-process Node/V8; timings include PNG encode (node:zlib deflate L9); [prototype measured on dev machine]`);

  // ---- [0] sample 232 frames ----
  {
    const spec = readJson(path.join(PROJECT_ROOT, 'jobs', 'sample-jobs.json'));
    const t0 = performance.now();
    const jobs = spec.jobs.map((j) => generateJob(j));
    const genMs = ms(t0);
    const frames = jobs.flatMap((j) => j.frames);
    const jobList = jobs.map((j) => ({ id: j.job.id, kind: j.job.kind, manifest: j.manifest, frames: j.frames }));
    const p = benchPipeline(jobList, { fileBased: true, tmpName: '_bench_sample' });
    const pk = benchPack(frames, { pageSize: 2048, gutter: 2, border: 2, algo: 'skyline', tier: 'high' });
    out.phases.sample = { frames: frames.length, genMs, ...p, pack: pk };
    log(`[0] sample: frames=${frames.length} (tiles 32 / creatures 192 / icons 8)`);
    log(`    gen ${genMs} ms | png encode ${p.pngMs} ms (${(p.pngBytes / 1024).toFixed(1)} KiB) | write ${p.writeMs} ms | artqa(file) ${p.checkMs} ms (errors=${p.checkErrors} warnings=${p.checkWarnings})`);
    log(`    pack skyline@2048 ${pk.packMs} ms -> ${pk.pages} page(s), util max ${(pk.utilizationMax * 100).toFixed(1)}%, texture ${pk.textureMiB} MiB (budget ${pk.budgetTier} ${pk.budgetMiB} MiB ok=${pk.budgetOk}), atlas png ${(pk.atlasPngBytes / 1024).toFixed(1)} KiB, validate ${pk.validateMs} ms ok=${pk.ok}`);
    if (p.tmpRoot && !args['keep-tmp']) rmrf(p.tmpRoot);
  }

  // ---- [1] N=300 synthetic ----
  {
    const t0 = performance.now();
    const w = generateSyntheticFrames({ t0: 4, t1: 5, t2: 11, seed: 135, maxFrames: 300 });
    const genMs = ms(t0);
    const p = benchPipeline([{ id: 'bench/synthetic300', kind: 'Creature', manifest: w.manifest, frames: w.frames }], { fileBased: true, tmpName: '_bench300' });
    const sky = benchPack(w.frames, { pageSize: 2048, gutter: 2, border: 2, algo: 'skyline', tier: 'high' });
    const shelf = benchPack(w.frames, { pageSize: 2048, gutter: 2, border: 2, algo: 'shelf', tier: 'high' });
    out.phases.n300 = { frames: w.frames.length, genMs, contentHash: w.manifest.content_hash, ...p, skyline: sky, shelf };
    log(`[1] N=300 synthetic: frames=${w.frames.length} content_hash=${w.manifest.content_hash.slice(0, 23)}...`);
    log(`    gen ${genMs} ms | png encode ${p.pngMs} ms (${(p.pngBytes / 1024).toFixed(1)} KiB) | write ${p.writeMs} ms | artqa(file) ${p.checkMs} ms (errors=${p.checkErrors} warnings=${p.checkWarnings})`);
    log(`    pack skyline@2048 ${sky.packMs} ms -> ${sky.pages} page(s), util max ${(sky.utilizationMax * 100).toFixed(1)}% / mean ${(sky.utilizationMean * 100).toFixed(1)}%, texture ${sky.textureMiB} MiB, atlas png ${(sky.atlasPngBytes / 1024).toFixed(1)} KiB, validate ${sky.validateMs} ms ok=${sky.ok}`);
    log(`    pack shelf@2048   ${shelf.packMs} ms -> ${shelf.pages} page(s), util max ${(shelf.utilizationMax * 100).toFixed(1)}% / mean ${(shelf.utilizationMean * 100).toFixed(1)}%, ok=${shelf.ok}`);
    if (p.tmpRoot && !args['keep-tmp']) rmrf(p.tmpRoot);
  }

  // ---- [2] N=4060 synthetic (ch.25 §9.1 profile) ----
  {
    const t0 = performance.now();
    const w = generateSyntheticFrames({ t0: 40, t1: 80, t2: 180, seed: 135 });
    const genMs = ms(t0);
    const totalPx = w.frames.reduce((s, f) => s + f.meta.width * f.meta.height, 0);
    const te0 = performance.now();
    let pngBytes = 0;
    for (const f of w.frames) pngBytes += encodePng(f.meta.width, f.meta.height, f.data).length;
    const pngMs = ms(te0);
    const tc = performance.now();
    const cr = checkFrames([{ id: 'bench/synthetic4060', kind: 'Creature', manifest: w.manifest, frames: w.frames.map((f) => ({ meta: f.meta, data: f.data })), missing: [], extra: [], expected_frame_count: w.frames.length }], { includeFiles: false });
    const checkMs = ms(tc);
    const sky2048 = benchPack(w.frames, { pageSize: 2048, gutter: 2, border: 2, algo: 'skyline', tier: 'high' });
    const shelf2048 = benchPack(w.frames, { pageSize: 2048, gutter: 2, border: 2, algo: 'shelf', tier: 'high' });
    const sky4096 = benchPack(w.frames, { pageSize: 4096, gutter: 2, border: 2, algo: 'skyline', tier: 'high' });
    const shelf4096 = benchPack(w.frames, { pageSize: 4096, gutter: 2, border: 2, algo: 'shelf', tier: 'high' });
    const rss = process.memoryUsage();
    out.phases.n4060 = {
      frames: w.frames.length,
      totalPx,
      genMs,
      pngMs,
      pngBytes,
      checkMs,
      checkOk: cr.ok,
      checkErrors: cr.summary.errors,
      checkWarnings: cr.summary.warnings,
      contentHash: w.manifest.content_hash,
      skyline2048: sky2048,
      shelf2048,
      skyline4096: sky4096,
      shelf4096,
      rssMiB: +(rss.rss / 1024 / 1024).toFixed(1),
    };
    log(`[2] N=4060 synthetic (T0 40x34=1360 @32x32, T1 80x18=1440 @16x12, T2 180x7=1260 @16x16): content_hash=${w.manifest.content_hash.slice(0, 23)}...`);
    log(`    gen ${genMs} ms (${(totalPx / 1e6).toFixed(2)} M px) | png encode ${pngMs} ms (${(pngBytes / 1024 / 1024).toFixed(2)} MiB total) | artqa(in-mem) ${checkMs} ms (errors=${cr.summary.errors} warnings=${cr.summary.warnings})`);
    const fmtPack = (name, r) =>
      log(`    pack ${name.padEnd(14)} ${r.packMs} ms -> ${r.pages} page(s), util max ${(r.utilizationMax * 100).toFixed(1)}% / mean ${(r.utilizationMean * 100).toFixed(1)}%, texture ${r.textureMiB} MiB (budget ${r.budgetTier} ${r.budgetMiB} MiB ok=${r.budgetOk}), atlas png ${(r.atlasPngBytes / 1024 / 1024).toFixed(2)} MiB, validate(roundtrip) ${r.validateMs} ms ok=${r.ok}`);
    fmtPack('skyline@2048', sky2048);
    fmtPack('shelf@2048', shelf2048);
    fmtPack('skyline@4096', sky4096);
    fmtPack('shelf@4096', shelf4096);
    log(`    rss after phases: ${(rss.rss / 1024 / 1024).toFixed(1)} MiB (heapUsed ${(rss.heapUsed / 1024 / 1024).toFixed(1)} MiB)`);
  }

  out.lines = lines;
  if (args.json) {
    const p = path.resolve(args.json);
    ensureDir(path.dirname(p));
    writeJson(p, out);
  }
}

main();
