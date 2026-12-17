import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { tmpDir, cleanup, runCli, loadSpec } from './helpers.mjs';

test('CI demo: artgen -> artqa (clean exit 0) -> pack_atlas (exit 0) end to end', () => {
  const out = tmpDir('ci-clean');
  try {
    const g = runCli('tools/artgen/cli.mjs', ['run', '--spec', 'jobs/sample-jobs.json', '--out', out]);
    assert.equal(g.status, 0, g.stderr);
    const q = runCli('tools/artqa/cli.mjs', ['check', '--jobs', path.join(out, 'jobs.json'), '--report', path.join(out, 'report.json')]);
    assert.equal(q.status, 0, q.stdout + q.stderr);
    const p = runCli('tools/pack_atlas/cli.mjs', ['pack', '--jobs', path.join(out, 'jobs.json'), '--out', path.join(out, 'atlas'), '--page', '2048']);
    assert.equal(p.status, 0, p.stdout + p.stderr);
    const report = JSON.parse(fs.readFileSync(path.join(out, 'report.json'), 'utf8'));
    assert.equal(report.ok, true);
    assert.equal(report.summary.frames, 232);
    assert.equal(report.summary.errors, 0);
    const atlas = JSON.parse(fs.readFileSync(path.join(out, 'atlas', 'atlas.json'), 'utf8'));
    assert.equal(atlas.frames.length, 232);
    assert.ok(fs.existsSync(path.join(out, 'atlas', 'atlas.png')));
    assert.ok(fs.statSync(path.join(out, 'atlas', 'atlas.png')).size < 4 * 1024 * 1024, 'single page PNG <= 4 MB');
  } finally {
    cleanup(out);
  }
});

test('gate demo: bad frame fails the CI (artqa exit 1) and the report names the rule', () => {
  const out = tmpDir('ci-bad');
  try {
    const r = runCli('tools/make_bad_fixtures.mjs', ['--out', out]);
    assert.equal(r.status, 0, r.stderr);
    const q = runCli('tools/artqa/cli.mjs', ['check', '--jobs', path.join(out, 'jobs.json'), '--report', path.join(out, 'report.json')]);
    assert.equal(q.status, 1);
    const rep = JSON.parse(fs.readFileSync(path.join(out, 'report.json'), 'utf8'));
    assert.equal(rep.ok, false);
    const rules = new Set(rep.errors.map((e) => e.rule));
    for (const rule of ['Q1-size', 'Q2-colors', 'Q2-palette', 'Q3-alpha', 'Q3-rgb', 'Q3-edge', 'Q4-coverage', 'Q7-seam', 'Q11-drift', 'Q12-footline', 'Q14-duplicate', 'Q15-dir', 'Q15-event', 'Q16-anchor', 'Q17-missing', 'Q17-extra', 'Q17-count']) {
      assert.ok(rules.has(rule), `expected hard rule ${rule} in bad report`);
    }
    assert.ok(rep.warnings.some((w) => w.rule === 'Q5-outline'));
    assert.ok(rep.warnings.some((w) => w.rule === 'Q13-loop'));
  } finally {
    cleanup(out);
  }
});

test('gate demo: missing frame file ("漏图") fails artqa with exit 1', () => {
  const out = tmpDir('ci-missing');
  try {
    const r = runCli('tools/make_bad_fixtures.mjs', ['--out', out]);
    assert.equal(r.status, 0, r.stderr);
    const q = runCli('tools/artqa/cli.mjs', ['check', '--jobs', path.join(out, 'missing_frame', 'jobs.json'), '--report', path.join(out, 'missing-report.json')]);
    assert.equal(q.status, 1);
    const rep = JSON.parse(fs.readFileSync(path.join(out, 'missing-report.json'), 'utf8'));
    const miss = rep.errors.find((e) => e.rule === 'Q17-missing');
    assert.ok(miss);
    assert.match(miss.text, /^ARTQA Q17 wolf_idle_e_02\.png/);
  } finally {
    cleanup(out);
  }
});

test('artgen gates: forbidden prompt / over-budget job is rejected (exit 1) and nothing enters raw/', () => {
  const out = tmpDir('ci-lint');
  try {
    const spec = loadSpec();
    spec.jobs = [spec.jobs[2]];
    spec.jobs[0].prompt = 'pixel art icon, transparent background, 32x32';
    spec.jobs[0].budget_usd = 0.01;
    const specPath = path.join(out, 'bad-spec.json');
    fs.writeFileSync(specPath, JSON.stringify(spec));
    const r = runCli('tools/artgen/cli.mjs', ['run', '--spec', specPath, '--out', out]);
    assert.equal(r.status, 1);
    const outJson = JSON.parse(r.stdout);
    assert.equal(outJson.ok, false);
    assert.equal(outJson.jobs[0].rejected, true);
    assert.ok(outJson.jobs[0].issues.length >= 3);
    assert.ok(fs.existsSync(path.join(out, 'rejected', 'icons__basic.json')));
    assert.ok(!fs.existsSync(path.join(out, 'raw', 'icons', 'basic')));
  } finally {
    cleanup(out);
  }
});
