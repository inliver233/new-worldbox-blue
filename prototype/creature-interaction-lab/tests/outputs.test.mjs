// outputs.test.mjs — CLI 端到端：run.mjs 写出 out/*；bench.mjs/median.mjs；产物内容与确定性契约
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { runNode, tmpDir, readOutJson, sha256, OUT, TEST_ROOT } from './helpers.mjs';

test('CLI: tools/run.mjs writes relation_matrix.tsv / creature_checks.json / foodweb.md / relations.json / index_stats.json / summary.json', () => {
  const dir = tmpDir('run');
  const res = runNode('tools/run.mjs', ['--out', dir]);
  assert.equal(res.status, 0, res.stderr);
  assert.match(res.stdout, /species=\d+/);
  assert.match(res.stdout, /checks: total=\d+ pass=\d+ fail=\d+/);
  for (const f of ['relation_matrix.tsv', 'creature_checks.json', 'foodweb.md', 'relations.json', 'index_stats.json', 'summary.json']) {
    assert.ok(fs.existsSync(path.join(dir, f)), `missing ${f}`);
  }
  const sum = JSON.parse(fs.readFileSync(path.join(dir, 'summary.json'), 'utf8'));
  assert.ok(sum.checks.total >= 300);
  assert.equal(sum.checks.pass + sum.checks.fail, sum.checks.total);
  assert.equal(sum.content.parse_failures, 0);
  assert.equal(sum.relations.n, sum.content.species);
  const checks = JSON.parse(fs.readFileSync(path.join(dir, 'creature_checks.json'), 'utf8'));
  assert.equal(checks.results.length, checks.summary.total);
  const rel = JSON.parse(fs.readFileSync(path.join(dir, 'relations.json'), 'utf8'));
  assert.equal(rel.stats.unorderedPairs, (sum.content.species * (sum.content.species - 1)) / 2);
  const tsv = fs.readFileSync(path.join(dir, 'relation_matrix.tsv'), 'utf8');
  assert.ok(tsv.includes('species\tdeer\t'));
  const md = fs.readFileSync(path.join(dir, 'foodweb.md'), 'utf8');
  assert.ok(md.includes('食物网'));
  assert.ok(md.includes('营养级分布'));
  // cleanup
  fs.rmSync(dir, { recursive: true, force: true });
});

test('CLI: run.mjs deterministic — two runs produce byte-identical json/tsv/md (modulo nothing time-based)', () => {
  const d1 = tmpDir('det1');
  const d2 = tmpDir('det2');
  assert.equal(runNode('tools/run.mjs', ['--out', d1]).status, 0);
  assert.equal(runNode('tools/run.mjs', ['--out', d2]).status, 0);
  for (const f of ['relation_matrix.tsv', 'creature_checks.json', 'foodweb.md', 'summary.json']) {
    const a = fs.readFileSync(path.join(d1, f), 'utf8');
    const b = fs.readFileSync(path.join(d2, f), 'utf8');
    assert.equal(a, b, `${f} differs between runs`);
    assert.ok(a.length > 0);
  }
  fs.rmSync(d1, { recursive: true, force: true });
  fs.rmSync(d2, { recursive: true, force: true });
});

test('CLI: run.mjs --root <sample dir> falls back to blueprint sample RON (62 creatures, 96 rules)', () => {
  const dir = tmpDir('sample');
  const sampleDir = path.resolve(TEST_ROOT, '..', '..', 'synthesis', 'blueprint', 'data');
  const res = runNode('tools/run.mjs', ['--root', sampleDir, '--out', dir]);
  assert.equal(res.status, 0, res.stderr);
  assert.match(res.stdout, /mode=sample-fallback/);
  assert.match(res.stdout, /species=62 rules_content=96/);
  const sum = JSON.parse(fs.readFileSync(path.join(dir, 'summary.json'), 'utf8'));
  assert.equal(sum.content.parse_failures, 0);
  assert.equal(sum.relations.unorderedPairs, (62 * 61) / 2);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('CLI: committed out/ artifacts are in sync with a fresh run (content hash + checks hash)', () => {
  const sum = readOutJson('summary.json');
  const checks = readOutJson('creature_checks.json');
  assert.equal(sum.content.content_hash, checks.content.content_hash);
  assert.ok(sum.checks.total >= 300);
  assert.equal(sum.content.parse_failures, 0);
  // out/ is present on disk
  for (const f of ['relation_matrix.tsv', 'creature_checks.json', 'foodweb.md']) {
    assert.ok(fs.existsSync(path.join(OUT, f)), `out/${f} missing — run node tools/run.mjs`);
  }
  // tsv row count == N
  const tsv = fs.readFileSync(path.join(OUT, 'relation_matrix.tsv'), 'utf8').trimEnd().split('\n');
  const hi = tsv.findIndex((l) => l.startsWith('species\t'));
  assert.equal(tsv.length - hi - 1, sum.content.species);
  // out/foodweb.md mentions the same N
  const md = fs.readFileSync(path.join(OUT, 'foodweb.md'), 'utf8');
  assert.ok(md.includes(`物种数 N=${sum.content.species}`));
});

test('CLI: bench.mjs --json writes a complete benchmark record; self-consistent numbers', () => {
  const dir = tmpDir('bench');
  const jf = path.join(dir, 'b.json');
  const res = runNode('tools/bench.mjs', ['--label', 'test', '--json', jf, '--queries', '200']);
  assert.equal(res.status, 0, res.stderr);
  const b = JSON.parse(fs.readFileSync(jf, 'utf8'));
  for (const k of ['load_parse_ms', 'index_build_ms', 'relations_real_ms', 'relations_synth_ms', 'derive_single_pair_us', 'rules_real_us_per_query', 'rules_synth_us_per_query', 'rules_synth_500events_ms_per_tick', 'checks_ms', 'foodweb_ms', 'heap_used_mb', 'rss_mb', 'wall_ms', 'content_hash', 'host']) {
    assert.ok(k in b, `missing bench key ${k}`);
  }
  assert.equal(b.rules_real_queries, 200);
  assert.ok(b.load_parse_ms > 0 && b.relations_synth_ms > 0 && b.rules_synth_us_per_query > 0);
  assert.ok(b.relations_synth_ms < 30000, 'N^2 relations should be well under 30s');
  assert.ok(b.synth_n >= 100, `synth_n=${b.synth_n}`);
  assert.equal(b.relations_synth_ordered_pairs, b.synth_n * (b.synth_n - 1));
  assert.equal(b.relations_synth_unordered_pairs, (b.synth_n * (b.synth_n - 1)) / 2);
  assert.ok(Math.abs(b.rules_synth_500events_ms_per_tick - (b.rules_synth_us_per_query * 500) / 1000) < 1e-6);
  assert.ok(b.checks_hash.length === 8);
  fs.rmSync(dir, { recursive: true, force: true });
});

test('CLI: median.mjs reads results/run1..3.json and writes results/median.txt with median summary', () => {
  const res = runNode('tools/median.mjs');
  assert.equal(res.status, 0, res.stderr);
  assert.match(res.stdout, /3-run median/);
  const medPath = path.join(TEST_ROOT, 'results', 'median.txt');
  const medJson = path.join(TEST_ROOT, 'results', 'median.json');
  assert.ok(fs.existsSync(medPath) && fs.existsSync(medJson));
  const mj = JSON.parse(fs.readFileSync(medJson, 'utf8'));
  assert.deepEqual(mj.runs, ['run1.json', 'run2.json', 'run3.json']);
  assert.equal(mj.invariants.content_hash_same, true);
  assert.equal(mj.invariants.checks_hash_same, true);
  assert.ok(mj.median.load_parse_ms > 0 && mj.median.rules_synth_us_per_query > 0);
  // median lies within [min, max] of per-run values
  for (const [k, vals] of Object.entries(mj.per_run)) {
    const m = mj.median[k];
    assert.ok(m >= Math.min(...vals) - 1e-9 && m <= Math.max(...vals) + 1e-9, `median out of range for ${k}`);
  }
});

test('results: run1..3.txt logs exist and carry host/content/bench lines', () => {
  for (const n of [1, 2, 3]) {
    const p = path.join(TEST_ROOT, 'results', `run${n}.txt`);
    assert.ok(fs.existsSync(p), `results/run${n}.txt missing`);
    const t = fs.readFileSync(p, 'utf8');
    assert.match(t, /\[creature-interaction-lab\] bench label=run/);
    assert.match(t, /rules_synth \(N=(100|101)\): 1000 queries/);
    assert.match(t, /content: mode=content species=(41|101) /);
  }
});
