#!/usr/bin/env node
// Aggregate 3 benchmark runs (results/run{1,2,3}.json) into median table -> results/median.json + median.txt
// Usage: node tools/median.mjs [--inputs results/run1.json,results/run2.json,results/run3.json]

import path from 'node:path';
import fs from 'node:fs';
import { parseArgs, readJson, writeJson, PROJECT_ROOT } from './lib/fsutil.mjs';

const args = parseArgs(process.argv.slice(2));
const inputs = (args.inputs || 'results/run1.json,results/run2.json,results/run3.json').split(',').map((p) => path.resolve(PROJECT_ROOT, p));
const runs = inputs.map((p) => readJson(p));
const med = (vals) => {
  const s = [...vals].sort((a, b) => a - b);
  const n = s.length;
  return n % 2 ? s[(n - 1) / 2] : +((s[n / 2 - 1] + s[n / 2]) / 2).toFixed(2);
};
const pick = (fn) => med(runs.map(fn));
const lines = [];
const out = { runs: runs.map((r) => r.label), medians: {}, hashes: {}, constants: {} };
const add = (key, vals, unit = 'ms') => {
  const m = med(vals);
  out.medians[key] = m;
  lines.push(`${key.padEnd(34)} ${String(m).padStart(9)} ${unit}   [${vals.map((v) => (typeof v === 'number' ? v.toFixed(1) : v)).join(' / ')}]`);
};

const p = (r) => r.phases;
// sample
add('sample.gen', runs.map((r) => p(r).sample.genMs));
add('sample.png_encode', runs.map((r) => p(r).sample.pngMs));
add('sample.write_files', runs.map((r) => p(r).sample.writeMs));
add('sample.artqa_file', runs.map((r) => p(r).sample.checkMs));
add('sample.pack_skyline_2048', runs.map((r) => p(r).sample.pack.packMs));
add('sample.validate', runs.map((r) => p(r).sample.pack.validateMs));
// n300
add('n300.gen', runs.map((r) => p(r).n300.genMs));
add('n300.png_encode', runs.map((r) => p(r).n300.pngMs));
add('n300.write_files', runs.map((r) => p(r).n300.writeMs));
add('n300.artqa_file', runs.map((r) => p(r).n300.checkMs));
add('n300.pack_skyline_2048', runs.map((r) => p(r).n300.skyline.packMs));
add('n300.pack_shelf_2048', runs.map((r) => p(r).n300.shelf.packMs));
add('n300.pack_skyline_2048_validate', runs.map((r) => p(r).n300.skyline.validateMs));
add('n300.ci_total(gen+png+write+check+pack+png+val)', runs.map((r) => {
  const x = p(r).n300;
  return x.genMs + x.pngMs + x.writeMs + x.checkMs + x.skyline.packMs + x.skyline.atlasPngMs + x.skyline.validateMs;
}));
// n4060
add('n4060.gen', runs.map((r) => p(r).n4060.genMs));
add('n4060.png_encode', runs.map((r) => p(r).n4060.pngMs));
add('n4060.artqa_inmem', runs.map((r) => p(r).n4060.checkMs));
for (const k of ['skyline1024', 'shelf1024', 'skyline2048', 'shelf2048', 'skyline4096', 'shelf4096']) {
  add(`n4060.pack_${k}`, runs.map((r) => p(r).n4060[k].packMs));
  add(`n4060.validate_${k}`, runs.map((r) => p(r).n4060[k].validateMs));
}
add('n4060.pipeline(gen+png+check+sky2048+val)', runs.map((r) => {
  const x = p(r).n4060;
  return x.genMs + x.pngMs + x.checkMs + x.skyline2048.packMs + x.skyline2048.validateMs;
}));
add('n4060.rss', runs.map((r) => p(r).n4060.rssMiB), 'MiB');

for (const k of ['sample', 'n300', 'n4060']) {
  const hashes = runs.map((r) => p(r)[k].contentHash || p(r)[k].content_hash);
  out.hashes[k] = hashes[0];
  out.hashes[k + '_consistent'] = hashes.every((h) => h === hashes[0]);
}
const r0 = p(runs[0]).n4060;
out.constants = {
  sample_frames: p(runs[0]).sample.frames,
  n300_frames: p(runs[0]).n300.frames,
  n4060_frames: r0.frames,
  n4060_frame_px: r0.totalPx,
  n4060_cell_px: r0.cellArea,
  n4060_png_total_bytes: r0.pngBytes,
  n4060_skyline1024: { pages: r0.skyline1024.pages, utilMax: r0.skyline1024.utilizationMax, utilMean: r0.skyline1024.utilizationMean, textureMiB: r0.skyline1024.textureMiB, budgetTier: r0.skyline1024.budgetTier, budgetMiB: r0.skyline1024.budgetMiB, ok: r0.skyline1024.ok },
  n4060_shelf1024: { pages: r0.shelf1024.pages, utilMax: r0.shelf1024.utilizationMax, utilMean: r0.shelf1024.utilizationMean },
  n4060_skyline2048: { pages: r0.skyline2048.pages, utilMax: r0.skyline2048.utilizationMax, utilMean: r0.skyline2048.utilizationMean, textureMiB: r0.skyline2048.textureMiB, budgetTier: r0.skyline2048.budgetTier, budgetMiB: r0.skyline2048.budgetMiB, ok: r0.skyline2048.ok },
  n4060_shelf2048: { pages: r0.shelf2048.pages, utilMax: r0.shelf2048.utilizationMax, utilMean: r0.shelf2048.utilizationMean },
  n4060_skyline4096: { pages: r0.skyline4096.pages, utilMax: r0.skyline4096.utilizationMax, utilMean: r0.skyline4096.utilizationMean, textureMiB: r0.skyline4096.textureMiB, budgetTier: r0.skyline4096.budgetTier, budgetMiB: r0.skyline4096.budgetMiB, ok: r0.skyline4096.ok },
  n4060_shelf4096: { pages: r0.shelf4096.pages, utilMax: r0.shelf4096.utilizationMax, utilMean: r0.shelf4096.utilizationMean },
};

const text = [
  '[artqa-pipeline] 3-run median (results/run1..3.json)',
  `host: ${runs[0].host.cpu} | cores=${runs[0].host.cores} | mem=${runs[0].host.memGiB} GiB | os=${runs[0].host.os} | node=${runs[0].host.node}`,
  'note: single-process Node/V8; PNG encode uses node:zlib deflate L9; timings vary with background load (see per-run values in brackets)',
  '',
  ...lines,
  '',
  `content_hash consistency: sample=${out.hashes.sample_consistent} n300=${out.hashes.n300_consistent} n4060=${out.hashes.n4060_consistent}`,
  `n4060 content_hash: ${out.hashes.n4060}`,
  `n4060 frames=${r0.frames}, frame_px=${r0.totalPx} (${(r0.totalPx / 1e6).toFixed(2)} M), cell_px=${r0.cellArea} (${(r0.cellArea / 1e6).toFixed(2)} M), png_total=${(r0.pngBytes / 1024 / 1024).toFixed(2)} MiB`,
  `n4060 skyline@1024: ${r0.skyline1024.pages} pages, util max ${(r0.skyline1024.utilizationMax * 100).toFixed(1)}% / mean ${(r0.skyline1024.utilizationMean * 100).toFixed(1)}%, texture ${r0.skyline1024.textureMiB} MiB (${r0.skyline1024.budgetTier} budget ${r0.skyline1024.budgetMiB} MiB ok=${r0.skyline1024.budgetOk})`,
  `n4060 skyline@2048: ${r0.skyline2048.pages} page, util max ${(r0.skyline2048.utilizationMax * 100).toFixed(1)}%, texture ${r0.skyline2048.textureMiB} MiB (${r0.skyline2048.budgetTier} budget ${r0.skyline2048.budgetMiB} MiB ok=${r0.skyline2048.budgetOk})`,
  `n4060 skyline@4096: ${r0.skyline4096.pages} page, util max ${(r0.skyline4096.utilizationMax * 100).toFixed(1)}%, texture ${r0.skyline4096.textureMiB} MiB (${r0.skyline4096.budgetTier} budget ${r0.skyline4096.budgetMiB} MiB ok=${r0.skyline4096.budgetOk})`,
].join('\n') + '\n';

fs.writeFileSync(path.resolve(PROJECT_ROOT, 'results/median.txt'), text);
writeJson(path.resolve(PROJECT_ROOT, 'results/median.json'), out);
console.log(text);
