#!/usr/bin/env node
// tools/pack_atlas CLI — shelf/skyline packer, multi-page POT atlas, atlas.json + atlas.ron +
// art.lock.json + atlas_report.json, budget/utilization/round-trip validation.
// Usage:
//   node tools/pack_atlas/cli.mjs pack --jobs out/jobs.json --out out/atlas [--page 2048] [--gutter 2]
//        [--border 2] [--algo skyline|shelf] [--tier high] [--name atlas] [--max-pages N]
// Exit codes: 0 ok; 1 validation/budget error; 2 usage/IO error.

import fs from 'node:fs';
import path from 'node:path';
import { parseArgs, readJson, writeJson, ensureDir, writeFileEnsured, listFiles } from '../lib/fsutil.mjs';
import { decodePng, encodePng } from '../lib/png.mjs';
import { packFrames, validateAtlas, buildLock, toRon, BUDGETS_MIB } from '../lib/packer.mjs';

function loadFramesFromJobs(jobsPath, rootOverride) {
  const root = path.resolve(rootOverride || path.dirname(path.resolve(jobsPath)));
  const index = readJson(jobsPath);
  const frames = [];
  for (const entry of index.jobs || []) {
    const jobDir = path.join(root, entry.dir);
    const manifest = readJson(path.join(root, entry.manifest || path.join(entry.dir, 'manifest.json')));
    for (const meta of manifest.frames) {
      const file = path.join(jobDir, meta.file || `${meta.name}.png`);
      const decoded = decodePng(fs.readFileSync(file));
      frames.push({ meta, data: decoded.data });
    }
  }
  return frames;
}

function cmdPack(args) {
  if (!args.jobs || !args.out) {
    console.error('usage: pack_atlas pack --jobs <out/jobs.json> --out <atlas-dir> [--page 2048] [--algo skyline|shelf]');
    return 2;
  }
  const jobsPath = path.resolve(args.jobs);
  const outDir = path.resolve(args.out);
  const pageSize = parseInt(args.page || '2048', 10);
  const gutter = parseInt(args.gutter || '2', 10);
  const border = parseInt(args.border || String(gutter), 10);
  const algo = args.algo || 'skyline';
  const tier = args.tier || 'high';
  if (!BUDGETS_MIB[tier]) throw new Error(`unknown tier ${tier} (use low|medium|high)`);
  const maxPages = args['max-pages'] ? parseInt(args['max-pages'], 10) : Infinity;
  const groupAffinity = !args['no-group-affinity'];
  const t0 = performance.now();
  const frames = loadFramesFromJobs(jobsPath, args.root);
  const tLoad = performance.now() - t0;
  const tp0 = performance.now();
  const { atlas, pages } = packFrames(frames, { pageSize, gutter, border, algo, groupAffinity, maxPages, name: args.name || 'atlas' });
  const tPack = performance.now() - tp0;
  // encode pages
  ensureDir(outDir);
  const te0 = performance.now();
  const pngBytesByPage = [];
  for (const page of pages) {
    const png = encodePng(page.width, page.height, page.pixels, { mode: args['png-mode'] || 'deflate' });
    writeFileEnsured(path.join(outDir, page.file), png);
    pngBytesByPage.push(png.length);
  }
  const tEncode = performance.now() - te0;
  const tv0 = performance.now();
  const validation = validateAtlas(atlas, pages, { tier, pngBytesByPage, frames });
  const tValidate = performance.now() - tv0;
  atlas.budget = validation.totals;
  atlas.page_png_bytes = pngBytesByPage;
  writeJson(path.join(outDir, 'atlas.json'), atlas);
  writeFileEnsured(path.join(outDir, 'atlas.ron'), toRon(atlas));
  writeJson(path.join(outDir, 'art.lock.json'), buildLock(atlas));
  const report = {
    ok: validation.ok,
    tool: 'pack_atlas-prototype',
    algo,
    page_size: [pageSize, pageSize],
    gutter,
    border,
    tier,
    frames: atlas.frames.length,
    pages: atlas.pages.map((p, i) => ({ ...p, png_bytes: pngBytesByPage[i] })),
    totals: validation.totals,
    errors: validation.errors,
    warnings: validation.warnings,
    timings_ms: {
      load: +tLoad.toFixed(2),
      pack: +tPack.toFixed(2),
      encode_png: +tEncode.toFixed(2),
      validate: +tValidate.toFixed(2),
      total: +(performance.now() - t0).toFixed(2),
    },
  };
  writeJson(path.join(outDir, 'atlas_report.json'), report);
  console.log(
    JSON.stringify(
      {
        ok: report.ok,
        frames: report.frames,
        pages: report.pages.length,
        utilization: report.totals.utilizationMax,
        texture_mib: report.totals.textureMiB,
        budget_mib: report.totals.budgetMiB,
        errors: report.errors.length,
        warnings: report.warnings.length,
        timings_ms: report.timings_ms,
      },
      null,
      2
    )
  );
  for (const e of validation.errors.slice(0, 10)) console.error(`  ERROR ${e.code} ${e.name || ''} ${e.msg}`);
  for (const w of validation.warnings.slice(0, 5)) console.error(`  WARN  ${w.code} ${w.msg}`);
  return validation.ok ? 0 : 1;
}

const args = parseArgs(process.argv.slice(2));
const cmd = args._[0];
try {
  if (cmd === 'pack') process.exitCode = cmdPack(args);
  else {
    console.error('usage: pack_atlas pack --jobs <out/jobs.json> --out <atlas-dir> [--page 2048] [--algo skyline|shelf]');
    process.exitCode = 2;
  }
} catch (e) {
  console.error(`pack_atlas: ${e.message}`);
  process.exitCode = 2;
}
