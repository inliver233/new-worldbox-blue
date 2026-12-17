#!/usr/bin/env node
// tools/artqa CLI — CI gate for generated/exported pixel art.
// Usage:
//   node tools/artqa/cli.mjs check --jobs out/jobs.json --report out/report.json [--strict] [--no-w]
// Exit codes: 0 no errors (warnings allowed, recorded); 1 hard errors; 2 usage/IO error.

import fs from 'node:fs';
import path from 'node:path';
import { parseArgs, readJson, writeJson, ensureDir, listFiles } from '../lib/fsutil.mjs';
import { decodePng } from '../lib/png.mjs';
import { checkFrames } from '../lib/artqa.mjs';

export function loadJobsFromIndex(jobsPath, options = {}) {
  const root = path.resolve(options.root || path.dirname(path.resolve(jobsPath)));
  const index = readJson(jobsPath);
  const jobInputs = [];
  for (const entry of index.jobs || []) {
    const jobDir = path.join(root, entry.dir);
    const manifestPath = path.join(root, entry.manifest || path.join(entry.dir, 'manifest.json'));
    const manifest = readJson(manifestPath);
    const frames = [];
    const missing = [];
    for (const meta of manifest.frames) {
      const file = path.join(jobDir, meta.file || `${meta.name}.png`);
      if (!fs.existsSync(file)) {
        missing.push(meta.file || `${meta.name}.png`);
        continue;
      }
      const decoded = decodePng(fs.readFileSync(file));
      frames.push({ meta, actual: { width: decoded.width, height: decoded.height }, data: decoded.data });
    }
    const declared = new Set(manifest.frames.map((m) => m.file || `${m.name}.png`));
    const extra = listFiles(jobDir, (f) => f.toLowerCase().endsWith('.png'))
      .map((f) => path.basename(f))
      .filter((f) => !declared.has(f))
      .sort();
    jobInputs.push({ id: entry.id, kind: entry.kind || manifest.kind, dir: entry.dir, manifest, frames, missing, extra, expected_frame_count: entry.frame_count });
  }
  return jobInputs;
}

function main() {
  const args = parseArgs(process.argv.slice(2));
  const cmd = args._[0];
  if (cmd !== 'check') {
    console.error('usage: artqa check --jobs <out/jobs.json> --report <report.json> [--strict] [--no-w] [--tier-outline]');
    process.exitCode = 2;
    return;
  }
  if (!args.jobs) {
    console.error('artqa: --jobs is required');
    process.exitCode = 2;
    return;
  }
  const jobsPath = path.resolve(args.jobs);
  if (!fs.existsSync(jobsPath)) {
    console.error(`artqa: jobs index not found: ${jobsPath}`);
    process.exitCode = 2;
    return;
  }
  const jobInputs = loadJobsFromIndex(jobsPath, { root: args.root });
  const options = {
    strictNoW: !!args['no-w'] || !!args.strict,
    outlineErrorOnT0: !!args['tier-outline'],
  };
  const report = checkFrames(jobInputs, options);
  report.jobs_index = path.relative(process.cwd(), jobsPath).split(path.sep).join('/');
  if (args.report) {
    const reportPath = path.resolve(args.report);
    ensureDir(path.dirname(reportPath));
    writeJson(reportPath, report);
  }
  const s = report.summary;
  console.log(`artqa: jobs=${s.jobs} frames=${s.frames} errors=${s.errors} warnings=${s.warnings} ok=${report.ok}`);
  for (const e of report.errors.slice(0, 12)) console.log(`  ERROR ${e.text} :: ${e.message}`);
  if (report.errors.length > 12) console.log(`  ... ${report.errors.length - 12} more errors`);
  for (const w of report.warnings.slice(0, 6)) console.log(`  WARN  ${w.text} :: ${w.message}`);
  if (!args.report) console.log(JSON.stringify(report, null, 2));
  process.exitCode = report.ok ? 0 : 1;
}

main();
