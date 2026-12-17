#!/usr/bin/env node
// median.mjs — 汇总 results/run1..3.json → results/median.txt / median.json
import fs from 'node:fs';
import path from 'node:path';
import { RESULTS_DIR } from './lib/loader.mjs';

const runs = [];
for (const name of ['run1.json', 'run2.json', 'run3.json']) {
  const p = path.join(RESULTS_DIR, name);
  if (fs.existsSync(p)) runs.push({ name, data: JSON.parse(fs.readFileSync(p, 'utf8')) });
}
if (!runs.length) {
  console.error('no results/run*.json found; run tools/bench.mjs first');
  process.exit(2);
}

const median = (arr) => {
  const a = arr.filter((x) => typeof x === 'number' && Number.isFinite(x)).slice().sort((x, y) => x - y);
  if (!a.length) return NaN;
  const m = Math.floor(a.length / 2);
  return a.length % 2 ? a[m] : (a[m - 1] + a[m]) / 2;
};
const keys = [
  'load_parse_ms',
  'index_build_ms',
  'relations_real_ms',
  'synth_index_build_ms',
  'relations_synth_ms',
  'relations_synth_us_per_unordered_pair',
  'derive_single_pair_us',
  'rules_real_us_per_query',
  'rules_synth_us_per_query',
  'rules_synth_500events_ms_per_tick',
  'checks_ms',
  'foodweb_ms',
  'heap_used_mb',
  'rss_mb',
  'wall_ms',
];
const med = {};
for (const k of keys) med[k] = median(runs.map((r) => r.data[k]));
const first = runs[0].data;
const out = {
  runs: runs.map((r) => r.name),
  host: first.host,
  content: {
    mode: first.mode,
    species: first.species,
    rules_content: first.rules_content,
    rules_templates: first.rules_templates,
    files: first.files,
    bytes: first.bytes,
    content_hash: first.content_hash,
    synth_n: first.synth_n,
    synth_synthetic: first.synth_synthetic,
  },
  median: med,
  per_run: Object.fromEntries(keys.map((k) => [k, runs.map((r) => r.data[k])])),
  invariants: {
    checks_total: first.checks_total,
    checks_pass: first.checks_pass,
    checks_fail: first.checks_fail,
    checks_hash_same: new Set(runs.map((r) => r.data.checks_hash)).size === 1,
    content_hash_same: new Set(runs.map((r) => r.data.content_hash)).size === 1,
    relations_synth_ordered_pairs: first.relations_synth_ordered_pairs,
    relations_synth_unordered_pairs: first.relations_synth_unordered_pairs,
    relations_synth_non_neutral_unordered: first.relations_synth_non_neutral_unordered,
  },
};
fs.writeFileSync(path.join(RESULTS_DIR, 'median.json'), JSON.stringify(out, null, 1) + '\n', 'utf8');

const r = (x, d = 3) => (typeof x === 'number' ? Number(x.toFixed(d)) : x);
const lines = [];
lines.push(`[creature-interaction-lab] 3-run median (results/run1..3.json)`);
lines.push(`host: ${first.host.cpu} | cores=${first.host.cpus} | mem=${first.host.totalMemGiB} GiB | ${first.host.platform} ${first.host.release} (${first.host.arch}) | node=${first.host.node}`);
lines.push(`content: mode=${first.mode} species=${first.species} rules_content=${first.rules_content} templates=${first.rules_templates} files=${first.files} bytes=${first.bytes} hash=${first.content_hash.slice(0, 16)}`);
lines.push(`note: 单进程 Node/V8；每次 run 独立进程（冷文件 IO）；load.parse_ms 为 5 次解析中位；机器有并发背景负载（见 per-run 波动）`);
const units = {
  load_parse_ms: 'ms',
  index_build_ms: 'ms',
  relations_real_ms: 'ms',
  synth_index_build_ms: 'ms',
  relations_synth_ms: 'ms',
  relations_synth_us_per_unordered_pair: 'us/pair',
  derive_single_pair_us: 'us/pair',
  rules_real_us_per_query: 'us/query',
  rules_synth_us_per_query: 'us/query',
  rules_synth_500events_ms_per_tick: 'ms/tick',
  checks_ms: 'ms',
  foodweb_ms: 'ms',
  heap_used_mb: 'MiB',
  rss_mb: 'MiB',
  wall_ms: 'ms',
};
for (const k of keys) {
  const vals = out.per_run[k];
  lines.push(`${k.padEnd(40)} ${String(r(med[k], 4)).padStart(12)} ${units[k].padEnd(8)} [${vals.map((v) => r(v, 3)).join(' / ')}]`);
}
lines.push('');
lines.push(`invariants: content_hash_same=${out.invariants.content_hash_same} checks_hash_same=${out.invariants.checks_hash_same} checks=${out.invariants.checks_pass}/${out.invariants.checks_total} pass (fail=${out.invariants.checks_fail})`);
lines.push(`relations_synth: N=${first.synth_n} synthetic=${first.synth_synthetic} unordered=${out.invariants.relations_synth_unordered_pairs} non_neutral=${out.invariants.relations_synth_non_neutral_unordered} ordered=${out.invariants.relations_synth_ordered_pairs}`);
console.log(lines.join('\n'));
