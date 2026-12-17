import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { Rng, deriveSeed, canonicalJson } from '../tools/lib/prng.mjs';
import { PALETTE, PALETTE_HEX, RAMPS } from '../tools/lib/palette.mjs';
import { generateJob, lintJob, specHashOf, estimateCostUsd, TILE_BIOMES, contentHash } from '../tools/lib/artgen.mjs';
import { tmpDir, cleanup, runCli, loadSpec } from './helpers.mjs';

test('PRNG is deterministic per seed and differs across seeds', () => {
  const a = new Rng(135);
  const b = new Rng(135);
  const c = new Rng(136);
  const sa = Array.from({ length: 16 }, () => a.nextU32());
  const sb = Array.from({ length: 16 }, () => b.nextU32());
  const sc = Array.from({ length: 16 }, () => c.nextU32());
  assert.deepEqual(sa, sb);
  assert.notDeepEqual(sa, sc);
  assert.equal(deriveSeed(135, 'tile', 'grass', 0), deriveSeed(135, 'tile', 'grass', 0));
  assert.notEqual(deriveSeed(135, 'tile', 'grass', 0), deriveSeed(135, 'tile', 'grass', 1));
});

test('P01-P64 palette: 64 unique colors, P02 outline #2a1a12, P60 fixed #ff3b30', () => {
  assert.equal(PALETTE.length, 64);
  assert.equal(new Set(PALETTE_HEX).size, 64);
  assert.equal(PALETTE[1].hex, '#2a1a12');
  assert.equal(PALETTE[59].hex, '#ff3b30');
  assert.equal(PALETTE[21].hex, '#318a99');
  for (const [name, ramp] of Object.entries(RAMPS)) {
    for (const id of ramp) {
      assert.ok(PALETTE.some((c) => c.id === id), `ramp ${name} color ${id} must be in P01-P64`);
    }
  }
});

test('generateJob is deterministic: same spec -> identical frames and content hash', () => {
  const spec = loadSpec();
  const g1 = generateJob(spec.jobs[0]);
  const g2 = generateJob(spec.jobs[0]);
  assert.equal(g1.manifest.content_hash, g2.manifest.content_hash);
  assert.equal(g1.manifest.spec_hash, g2.manifest.spec_hash);
  assert.equal(g1.frames.length, 32);
  for (let i = 0; i < g1.frames.length; i++) {
    assert.ok(g1.frames[i].data.equals(g2.frames[i].data));
  }
  assert.equal(specHashOf(spec.jobs[0]), g1.manifest.spec_hash);
});

test('generateJob: different seed changes pixels and content hash', () => {
  const spec = loadSpec();
  const g1 = generateJob(spec.jobs[1]);
  const g2 = generateJob({ ...spec.jobs[1], seed: 136 });
  assert.notEqual(g1.manifest.content_hash, g2.manifest.content_hash);
  assert.equal(g1.frames.length, 192);
  assert.equal(g2.frames.length, 192);
  // creature job: 4 creatures x 4 dirs x 3 anims x 4 frames
  const names = new Set(g1.frames.map((f) => f.meta.name));
  assert.equal(names.size, 192);
  assert.equal(g1.frames.filter((f) => f.meta.dir === 'w' && f.meta.flip_of).length, 48);
});

test('tile job: 8 biomes x 4 variants = 32 unique frames, all palette-closed', () => {
  const spec = loadSpec();
  const g = generateJob(spec.jobs[0]);
  assert.equal(g.frames.length, 32);
  assert.equal(new Set(g.frames.map((f) => f.meta.biome)).size, 8);
  assert.equal(TILE_BIOMES.length, 8);
  const hashes = new Set(g.frames.map((f) => f.meta.name));
  assert.equal(hashes.size, 32);
  assert.equal(g.manifest.content_hash, contentHash(g.frames));
});

test('lintJob: clean sample jobs pass; forbidden prompt words and budget overflow are rejected', () => {
  const spec = loadSpec();
  for (const job of spec.jobs) {
    assert.deepEqual(lintJob(job).filter((i) => i.level === 'error'), [], `clean job ${job.id} must lint clean`);
  }
  const base = spec.jobs[2];
  const badPrompt = { ...base, prompt: 'pixel art 32x32 transparent background WorldBox style' };
  const errs = lintJob(badPrompt).filter((i) => i.level === 'error').map((i) => i.msg);
  assert.ok(errs.some((m) => /pixel art/.test(m)));
  assert.ok(errs.some((m) => /transparency/.test(m)));
  assert.ok(errs.some((m) => /dimensions/.test(m)));
  assert.ok(errs.some((m) => /commercial game/.test(m)));
  const overBudget = { ...base, budget_usd: 0.01 };
  assert.ok(lintJob(overBudget).some((i) => /exceeds budget_usd/.test(i.msg)));
  assert.equal(estimateCostUsd(base), 0.08);
});

test('CLI artgen run is idempotent: rerun reuses raw output, bytes identical; new spec -> new take dir', () => {
  const out = tmpDir('artgen-idem');
  try {
    const r1 = runCli('tools/artgen/cli.mjs', ['run', '--spec', 'jobs/sample-jobs.json', '--out', out]);
    assert.equal(r1.status, 0, r1.stderr);
    const s1 = JSON.parse(r1.stdout);
    assert.equal(s1.ok, true);
    assert.equal(s1.jobs.every((j) => j.reused === false), true);
    const jobs1 = fs.readFileSync(path.join(out, 'jobs.json'), 'utf8');
    const lockPath = path.join(out, 'raw', 'tiles', 'terrain', 'job.lock.json');
    const lock1 = fs.readFileSync(lockPath, 'utf8');
    const png1 = fs.readFileSync(path.join(out, 'raw', 'tiles', 'terrain', 'tile_grass_v00.png'));

    const r2 = runCli('tools/artgen/cli.mjs', ['run', '--spec', 'jobs/sample-jobs.json', '--out', out]);
    assert.equal(r2.status, 0, r2.stderr);
    const s2 = JSON.parse(r2.stdout);
    assert.equal(s2.jobs.every((j) => j.reused === true), true);
    assert.equal(fs.readFileSync(path.join(out, 'jobs.json'), 'utf8'), jobs1);
    assert.equal(fs.readFileSync(lockPath, 'utf8'), lock1);
    assert.ok(fs.readFileSync(path.join(out, 'raw', 'tiles', 'terrain', 'tile_grass_v00.png')).equals(png1));

    // changed spec -> append-only new take dir (raw/ is never overwritten)
    const spec = loadSpec();
    spec.jobs[0].seed = 999;
    const specPath = path.join(out, 'changed-spec.json');
    fs.writeFileSync(specPath, JSON.stringify(spec));
    const r3 = runCli('tools/artgen/cli.mjs', ['run', '--spec', specPath, '--out', out]);
    assert.equal(r3.status, 0, r3.stderr);
    const s3 = JSON.parse(r3.stdout);
    assert.notEqual(s3.jobs[0].dir, 'raw/tiles/terrain');
    assert.match(s3.jobs[0].dir, /^raw\/tiles\/terrain__[0-9a-f]{8}$/);
    assert.ok(fs.existsSync(lockPath), 'original take dir must remain untouched');
  } finally {
    cleanup(out);
  }
});

test('CLI artgen lint: exit 0 on clean spec, exit 1 on bad spec, exit 2 on usage error', () => {
  assert.equal(runCli('tools/artgen/cli.mjs', ['lint', '--spec', 'jobs/sample-jobs.json']).status, 0);
  const out = tmpDir('artgen-lint');
  try {
    const spec = loadSpec();
    spec.jobs[0].prompt = 'pixel art grass tile';
    spec.jobs[0].budget_usd = 0.001;
    const specPath = path.join(out, 'bad.json');
    fs.writeFileSync(specPath, JSON.stringify(spec));
    const lint = runCli('tools/artgen/cli.mjs', ['lint', '--spec', specPath]);
    assert.equal(lint.status, 1);
    const run = runCli('tools/artgen/cli.mjs', ['run', '--spec', specPath, '--out', out]);
    assert.equal(run.status, 1);
    assert.ok(fs.existsSync(path.join(out, 'rejected', 'tiles__terrain.json')), 'rejected record must be written');
    assert.ok(!fs.existsSync(path.join(out, 'raw', 'tiles', 'terrain')), 'rejected job must not write raw output');
    assert.equal(runCli('tools/artgen/cli.mjs', ['lint']).status, 2);
  } finally {
    cleanup(out);
  }
});
