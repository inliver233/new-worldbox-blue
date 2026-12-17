import { test, before, after } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { generateJob, contentHash } from '../tools/lib/artgen.mjs';
import { checkFrames } from '../tools/lib/artqa.mjs';
import { loadJobsFromIndex } from '../tools/lib/loader.mjs';
import { writeBadFixtures } from '../tools/make_bad_fixtures.mjs';
import { tmpDir, cleanup, runCli, loadSpec } from './helpers.mjs';

let cleanReport;
let badDir;
let badReport;
let badExpected;

function cleanJobInputs() {
  const spec = loadSpec();
  return spec.jobs.map((j) => {
    const g = generateJob(j);
    return { id: j.id, kind: j.kind, manifest: g.manifest, frames: g.frames, missing: [], extra: [], expected_frame_count: j.count };
  });
}

before(() => {
  cleanReport = checkFrames(cleanJobInputs());
  badDir = tmpDir('bad-fixtures');
  writeBadFixtures({ outDir: badDir });
  badExpected = JSON.parse(fs.readFileSync(path.join(badDir, 'expected.json'), 'utf8'));
  badReport = checkFrames(loadJobsFromIndex(path.join(badDir, 'jobs.json')));
});

after(() => {
  if (badDir) cleanup(badDir);
});

test('clean sample (232 frames) passes artqa with 0 errors and 0 warnings', () => {
  assert.equal(cleanReport.ok, true);
  assert.equal(cleanReport.summary.jobs, 3);
  assert.equal(cleanReport.summary.frames, 232);
  assert.equal(cleanReport.summary.errors, 0);
  assert.equal(cleanReport.summary.warnings, 0);
  assert.equal(cleanReport.files.length, 232);
  assert.ok(cleanReport.files.every((f) => f.ok));
});

test('clean sample metrics stay inside blueprint thresholds', () => {
  const tiles = cleanReport.files.filter((f) => f.kind === 'TileFamily');
  assert.equal(tiles.length, 32);
  for (const f of tiles) {
    assert.ok(f.metrics.seamRatio <= 1.5, `${f.name} seam ${f.metrics.seamRatio}`);
    assert.ok(f.metrics.colors <= 8, `${f.name} colors ${f.metrics.colors}`);
    assert.ok(f.metrics.isolatedRatio <= 0.05);
  }
  const creatures = cleanReport.files.filter((f) => f.kind === 'Creature');
  assert.equal(creatures.length, 192);
  for (const f of creatures) {
    assert.ok(f.metrics.colors <= 16, `${f.name} colors ${f.metrics.colors}`);
    assert.ok(f.metrics.boundaryOutlineRatio >= 0.9, `${f.name} outline ${f.metrics.boundaryOutlineRatio}`);
    assert.ok(f.metrics.paletteShared >= 0.75, `${f.name} paletteShared ${f.metrics.paletteShared}`);
    assert.ok(f.metrics.foreignPixelRatio <= 0.15);
    assert.equal(f.metrics.footDrift, 0);
    if (f.metrics.loopPop !== null) assert.ok(f.metrics.loopPop <= 1.5, `${f.name} loopPop ${f.metrics.loopPop}`);
  }
  const icons = cleanReport.files.filter((f) => f.kind === 'Icon');
  assert.equal(icons.length, 8);
  for (const f of icons) {
    assert.ok(f.metrics.opaqueRatio <= 0.92);
    assert.ok(f.metrics.colors <= 16);
  }
});

test('bad fixtures: every case is detected with its expected rule (17 cases)', () => {
  assert.equal(badReport.ok, false);
  const rules = new Set([...badReport.errors, ...badReport.warnings].map((i) => i.rule));
  for (const [name, exp] of Object.entries(badExpected)) {
    for (const rule of exp.expected) {
      assert.ok(rules.has(rule), `case ${name} must trigger ${rule}`);
    }
  }
});

// one test per bad case: expected rule present, error/warning severity as expected
for (const [name, exp] of Object.entries(badExpected)) {
  test(`bad fixture ${name}: ${exp.desc}`, () => {
    const errs = badReport.errors.filter((i) => i.job === name);
    const warns = badReport.warnings.filter((i) => i.job === name);
    const rules = new Set([...errs, ...warns].map((i) => i.rule));
    for (const rule of exp.expected) assert.ok(rules.has(rule), `expected ${rule}, got ${[...rules].join(',')}`);
    if (exp.expectOk) {
      assert.equal(errs.length, 0, `expected warning-only, got errors: ${errs.map((e) => e.rule).join(',')}`);
      assert.ok(warns.length > 0, 'expected at least one warning');
    } else {
      assert.ok(errs.length > 0, 'expected hard errors');
    }
  });
}

test('strict mode (--no-w) rejects w-direction frames even when flip_of is declared', () => {
  const inputs = cleanJobInputs();
  const strict = checkFrames(inputs, { strictNoW: true });
  assert.equal(strict.ok, false);
  const dirErrs = strict.errors.filter((e) => e.rule === 'Q15-dir');
  assert.equal(dirErrs.length, 48, '4 creatures x 3 anims x 4 w frames');
  assert.ok(dirErrs.every((e) => /w frames must not be stored/.test(e.message)));
});

test('in-memory missing/extra arrays are reported as Q17 errors', () => {
  const inputs = cleanJobInputs();
  inputs[0].missing = ['tile_grass_v00.png'];
  inputs[0].extra = ['tile_ghost_v99.png'];
  inputs[0].expected_frame_count = 999;
  const r = checkFrames(inputs);
  assert.equal(r.ok, false);
  const rules = new Set(r.errors.map((e) => e.rule));
  assert.ok(rules.has('Q17-missing'));
  assert.ok(rules.has('Q17-extra'));
  assert.ok(rules.has('Q17-count'));
});

test('artqa CLI exit codes: clean=0, bad=1, usage=2; report JSON has {errors,warnings,files}', () => {
  const out = tmpDir('artqa-cli');
  try {
    const run = runCli('tools/artgen/cli.mjs', ['run', '--spec', 'jobs/sample-jobs.json', '--out', out]);
    assert.equal(run.status, 0, run.stderr);
    const reportPath = path.join(out, 'report.json');
    const clean = runCli('tools/artqa/cli.mjs', ['check', '--jobs', path.join(out, 'jobs.json'), '--report', reportPath]);
    assert.equal(clean.status, 0, clean.stdout + clean.stderr);
    assert.match(clean.stdout, /artqa: jobs=3 frames=232 errors=0 warnings=0 ok=true/);
    const rep = JSON.parse(fs.readFileSync(reportPath, 'utf8'));
    assert.equal(rep.ok, true);
    assert.ok(Array.isArray(rep.errors) && Array.isArray(rep.warnings) && Array.isArray(rep.files));
    assert.equal(rep.files.length, 232);

    const bad = runCli('tools/artqa/cli.mjs', ['check', '--jobs', path.join(badDir, 'jobs.json'), '--report', path.join(out, 'bad-report.json')]);
    assert.equal(bad.status, 1);
    const brep = JSON.parse(fs.readFileSync(path.join(out, 'bad-report.json'), 'utf8'));
    assert.equal(brep.ok, false);
    assert.ok(brep.errors.length >= 17);

    assert.equal(runCli('tools/artqa/cli.mjs', ['check']).status, 2);
    assert.equal(runCli('tools/artqa/cli.mjs', ['check', '--jobs', path.join(out, 'nope.json')]).status, 2);
    assert.equal(runCli('tools/artqa/cli.mjs', ['bogus']).status, 2);
  } finally {
    cleanup(out);
  }
});

test('missing frame file in a single case: CLI exits 1 and reports Q17-missing', () => {
  const out = tmpDir('artqa-missing');
  try {
    const rep = path.join(out, 'report.json');
    const r = runCli('tools/artqa/cli.mjs', ['check', '--jobs', path.join(badDir, 'missing_frame', 'jobs.json'), '--report', rep]);
    assert.equal(r.status, 1);
    const j = JSON.parse(fs.readFileSync(rep, 'utf8'));
    assert.ok(j.errors.some((e) => e.rule === 'Q17-missing'));
  } finally {
    cleanup(out);
  }
});
