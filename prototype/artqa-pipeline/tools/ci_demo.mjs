#!/usr/bin/env node
// CI gate demo — runs the full pipeline with real exit codes:
//   artgen run -> artqa check (clean=0) -> pack_atlas (0)
//   bad fixtures -> artqa (bad frame = 1, missing frame = 1)
//   lint/budget reject -> artgen (1)
// Exit 0 only if every gate behaved exactly as expected.
// Usage: node tools/ci_demo.mjs [--out out]

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { parseArgs, readJson, writeJson, ensureDir, rmrf, PROJECT_ROOT } from './lib/fsutil.mjs';
import { writeBadFixtures } from './make_bad_fixtures.mjs';

const args = parseArgs(process.argv.slice(2));
const outDir = path.resolve(args.out || path.join(PROJECT_ROOT, 'out'));
const results = [];
let allOk = true;

function run(script, argv) {
  const res = spawnSync(process.execPath, [path.join(PROJECT_ROOT, script), ...argv], { cwd: PROJECT_ROOT, encoding: 'utf8', timeout: 180000 });
  return { status: res.status, stdout: res.stdout || '', stderr: res.stderr || '' };
}

function gate(name, expectStatus, fn, extraCheck) {
  const r = fn();
  let ok = r.status === expectStatus;
  let detail = `exit=${r.status} (expected ${expectStatus})`;
  if (ok && extraCheck) {
    const extra = extraCheck(r);
    if (extra !== true) {
      ok = false;
      detail += `; ${extra}`;
    }
  }
  if (!ok) {
    allOk = false;
    detail += `\n    stdout: ${r.stdout.trim().split('\n').slice(0, 4).join(' | ')}\n    stderr: ${r.stderr.trim().split('\n').slice(0, 4).join(' | ')}`;
  }
  results.push({ name, ok, detail });
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}  [${detail.split('\n')[0]}]`);
  if (!ok) console.log(detail.split('\n').slice(1).join('\n'));
}

// 0. clean generation (idempotent; rerun reuses raw/)
gate('artgen run (clean spec)', 0, () => run('tools/artgen/cli.mjs', ['run', '--spec', 'jobs/sample-jobs.json', '--out', outDir]), (r) => {
  const j = JSON.parse(r.stdout);
  return j.ok === true && j.jobs.every((x) => x.ok) ? true : 'artgen summary not ok';
});

// 1. artqa clean gate
gate('artqa check (clean 232 frames = 0)', 0, () => run('tools/artqa/cli.mjs', ['check', '--jobs', path.join(outDir, 'jobs.json'), '--report', path.join(outDir, 'report.json')]), (r) => {
  const rep = readJson(path.join(outDir, 'report.json'));
  return rep.ok === true && rep.summary.frames === 232 && rep.summary.errors === 0 ? true : `report ok=${rep.ok} frames=${rep.summary.frames} errors=${rep.summary.errors}`;
});

// 2. pack_atlas gate
gate('pack_atlas pack (2048 skyline = 0)', 0, () => run('tools/pack_atlas/cli.mjs', ['pack', '--jobs', path.join(outDir, 'jobs.json'), '--out', path.join(outDir, 'atlas'), '--page', '2048', '--algo', 'skyline']), (r) => {
  const rep = readJson(path.join(outDir, 'atlas', 'atlas_report.json'));
  return rep.ok === true && rep.frames === 232 && rep.totals.budgetOk === true ? true : `atlas report ok=${rep.ok}`;
});

// 3. bad fixtures -> artqa must fail (exit 1) and catch every expected rule
writeBadFixtures({ outDir: path.join(outDir, 'bad') });
gate('artqa check (bad fixtures => 坏帧=失败)', 1, () => run('tools/artqa/cli.mjs', ['check', '--jobs', path.join(outDir, 'bad', 'jobs.json'), '--report', path.join(outDir, 'bad', 'report.json')]), () => {
  const rep = readJson(path.join(outDir, 'bad', 'report.json'));
  const expected = readJson(path.join(outDir, 'bad', 'expected.json'));
  const rules = new Set([...rep.errors, ...rep.warnings].map((i) => i.rule));
  const missing = [];
  for (const [name, exp] of Object.entries(expected)) for (const rule of exp.expected) if (!rules.has(rule)) missing.push(`${name}:${rule}`);
  return missing.length === 0 ? true : `undetected: ${missing.join(', ')}`;
});

// 4. missing frame -> artqa must fail (exit 1)
gate('artqa check (missing frame => 漏图=失败)', 1, () => run('tools/artqa/cli.mjs', ['check', '--jobs', path.join(outDir, 'bad', 'missing_frame', 'jobs.json'), '--report', path.join(outDir, 'bad', 'missing_frame_report.json')]), () => {
  const rep = readJson(path.join(outDir, 'bad', 'missing_frame_report.json'));
  return rep.errors.some((e) => e.rule === 'Q17-missing') ? true : 'Q17-missing not reported';
});

// 5. lint/budget gate -> artgen must reject (exit 1)
{
  const tmp = path.join(outDir, '_tmp_ci');
  rmrf(tmp);
  ensureDir(tmp);
  const spec = readJson(path.join(PROJECT_ROOT, 'jobs', 'sample-jobs.json'));
  spec.jobs = [spec.jobs[2]];
  spec.jobs[0].prompt = 'pixel art icon, transparent background, 32x32';
  spec.jobs[0].budget_usd = 0.01;
  writeJson(path.join(tmp, 'bad-spec.json'), spec);
  gate('artgen run (lint/budget => reject)', 1, () => run('tools/artgen/cli.mjs', ['run', '--spec', path.join(tmp, 'bad-spec.json'), '--out', tmp]), () => {
    const j = JSON.parse(fs.readFileSync(path.join(tmp, 'bad-spec.json'), 'utf8'));
    const rejected = fs.existsSync(path.join(tmp, 'rejected', 'icons__basic.json'));
    const noRaw = !fs.existsSync(path.join(tmp, 'raw', 'icons', 'basic'));
    return rejected && noRaw ? true : `rejected=${rejected} noRaw=${noRaw} (job ${j.jobs[0].id})`;
  });
  rmrf(tmp);
}

writeJson(path.join(outDir, 'ci_demo.json'), { ok: allOk, gates: results });
console.log(`\nci_demo: ${results.filter((r) => r.ok).length}/${results.length} gates behaved as expected -> ${allOk ? 'PASS' : 'FAIL'}`);
process.exitCode = allOk ? 0 : 1;
