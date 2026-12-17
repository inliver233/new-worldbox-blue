#!/usr/bin/env node
// tools/artgen CLI — procedural placeholder generator with idempotent job JSON, catalog lint,
// budget gate (check_cost), raw/approved separation, content hash and rejected/ logging.
// Usage:
//   node tools/artgen/cli.mjs run  --spec jobs/sample-jobs.json --out out [--force]
//   node tools/artgen/cli.mjs lint --spec jobs/sample-jobs.json
// Exit codes: 0 ok; 1 lint/budget rejection or error; 2 usage/IO error.

import fs from 'node:fs';
import path from 'node:path';
import { parseArgs, readJson, writeJson, ensureDir, writeFileEnsured, rmrf } from '../lib/fsutil.mjs';
import { lintJob, generateJob, estimateCostUsd, specHashOf } from '../lib/artgen.mjs';
import { encodePng } from '../lib/png.mjs';
import { sha256Hex } from '../lib/prng.mjs';

function safeName(id) {
  return id.replace(/[^a-z0-9_]+/gi, '__');
}

function cmdLint(args) {
  if (!args.spec) {
    console.error('usage: artgen lint --spec <jobs-spec.json>');
    return 2;
  }
  const spec = readJson(path.resolve(args.spec));
  const jobs = spec.jobs || [];
  const results = [];
  let ok = true;
  for (const job of jobs) {
    const issues = lintJob(job);
    if (issues.some((i) => i.level === 'error')) ok = false;
    results.push({ id: job.id || null, ok: !issues.some((i) => i.level === 'error'), issues, estimated_cost_usd: estimateCostUsd(job) });
  }
  console.log(JSON.stringify({ ok, jobs: results }, null, 2));
  return ok ? 0 : 1;
}

function cmdRun(args) {
  if (!args.spec || !args.out) {
    console.error('usage: artgen run --spec <jobs-spec.json> --out <dir> [--force]');
    return 2;
  }
  const specPath = path.resolve(args.spec);
  const outDir = path.resolve(args.out);
  const spec = readJson(specPath);
  const jobs = spec.jobs || [];
  const force = !!args.force;
  const t0 = performance.now();
  const entries = [];
  const summary = [];
  let failed = false;
  ensureDir(path.join(outDir, 'raw'));
  for (const job of jobs) {
    const issues = lintJob(job);
    const errs = issues.filter((i) => i.level === 'error');
    const spec_hash = specHashOf(job);
    if (errs.length) {
      failed = true;
      const rej = { job_id: job.id || null, spec_hash, issues, reason: 'lint_or_budget_gate' };
      writeJson(path.join(outDir, 'rejected', `${safeName(job.id || 'job')}.json`), rej);
      summary.push({ id: job.id, ok: false, rejected: true, issues: errs });
      continue;
    }
    // raw/ is append-only: a different spec_hash writes to a new take dir
    const baseName = safeName(job.id);
    let takeName = baseName;
    const existingLockPath = path.join(outDir, 'raw', baseName, 'job.lock.json');
    if (fs.existsSync(existingLockPath)) {
      const existing = readJson(existingLockPath);
      if (existing.spec_hash !== spec_hash) takeName = `${baseName}__${spec_hash.slice(7, 15)}`;
    }
    const jobDir = path.join(outDir, 'raw', takeName);
    const lockPath = path.join(jobDir, 'job.lock.json');
    const manifestPath = path.join(jobDir, 'manifest.json');
    let reused = false;
    let manifest = null;
    if (!force && fs.existsSync(lockPath) && fs.existsSync(manifestPath)) {
      const lock = readJson(lockPath);
      if (lock.spec_hash === spec_hash && lock.files) {
        const intact = Object.entries(lock.files).every(([file, hash]) => {
          const p = path.join(jobDir, file);
          return fs.existsSync(p) && sha256Hex(fs.readFileSync(p)) === hash;
        });
        if (intact) {
          reused = true;
          manifest = readJson(manifestPath);
        }
      }
    }
    const jt0 = performance.now();
    if (!reused) {
      const gen = generateJob(job);
      manifest = gen.manifest;
      rmrf(jobDir);
      ensureDir(jobDir);
      const files = {};
      for (const f of gen.frames) {
        const png = encodePng(f.meta.width, f.meta.height, f.data);
        const file = f.meta.file;
        writeFileEnsured(path.join(jobDir, file), png);
        files[file] = sha256Hex(png);
      }
      writeJson(manifestPath, manifest);
      writeJson(lockPath, {
        job_id: job.id,
        spec_hash,
        content_hash: manifest.content_hash,
        frame_count: manifest.frame_count,
        size: manifest.size,
        seed: job.seed,
        algo: manifest.algo,
        model: job.model,
        estimated_cost_usd: estimateCostUsd(job),
        files,
      });
    }
    const jms = +(performance.now() - jt0).toFixed(2);
    const dirRel = `raw/${takeName}`;
    entries.push({
      id: job.id,
      kind: job.kind,
      tier: job.tier || 'T1',
      dir: dirRel,
      manifest: `${dirRel}/manifest.json`,
      spec_hash,
      content_hash: manifest.content_hash,
      frame_count: manifest.frame_count,
      expected_frame_count: job.count,
      size: manifest.size,
      seed: job.seed,
    });
    summary.push({ id: job.id, ok: true, reused, frames: manifest.frame_count, dir: dirRel, spec_hash, content_hash: manifest.content_hash, ms: jms });
  }
  if (entries.length) {
    writeJson(path.join(outDir, 'jobs.json'), { version: 1, seed: spec.seed ?? 135, jobs: entries });
  }
  const out = { ok: !failed, out: outDir, elapsed_ms: +(performance.now() - t0).toFixed(2), jobs: summary };
  console.log(JSON.stringify(out, null, 2));
  return failed ? 1 : 0;
}

const args = parseArgs(process.argv.slice(2));
const cmd = args._[0];
try {
  if (cmd === 'lint') process.exitCode = cmdLint(args);
  else if (cmd === 'run') process.exitCode = cmdRun(args);
  else {
    console.error('usage: artgen <run|lint> --spec <jobs-spec.json> [--out <dir>] [--force]');
    process.exitCode = 2;
  }
} catch (e) {
  console.error(`artgen: ${e.message}`);
  process.exitCode = 2;
}
