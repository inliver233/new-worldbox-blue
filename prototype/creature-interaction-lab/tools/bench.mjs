#!/usr/bin/env node
// bench.mjs — 性能基准（单进程；每次运行独立进程 = 冷文件 IO）
// 用法：node tools/bench.mjs --label run1 [--json results/run1.json] [--queries 1000] [--target-n 100]
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { measureBench } from './lib/bench.mjs';
import { PROTOTYPE_ROOT } from './lib/loader.mjs';

function parseArgs(argv) {
  const o = { label: 'run', json: null, queries: 1000, targetN: 100 };
  for (let i = 2; i < argv.length; i++) {
    if (argv[i] === '--label') o.label = argv[++i];
    else if (argv[i] === '--json') o.json = argv[++i];
    else if (argv[i] === '--queries') o.queries = Number(argv[++i]);
    else if (argv[i] === '--target-n') o.targetN = Number(argv[++i]);
  }
  return o;
}

const opts = parseArgs(process.argv);
const t0 = Date.now();
const { out } = measureBench({ queries: opts.queries, targetN: opts.targetN });
const wallMs = Date.now() - t0;
out.label = opts.label;
out.wall_ms = wallMs;
out.host = {
  platform: process.platform,
  release: os.release(),
  arch: process.arch,
  cpus: os.cpus().length,
  cpu: os.cpus()[0]?.model ?? 'unknown',
  totalMemGiB: Math.round((os.totalmem() / 1024 ** 3) * 10) / 10,
  node: process.version,
};

if (opts.json) {
  const p = path.isAbsolute(opts.json) ? opts.json : path.join(PROTOTYPE_ROOT, opts.json);
  fs.mkdirSync(path.dirname(p), { recursive: true });
  fs.writeFileSync(p, JSON.stringify(out, null, 1) + '\n', 'utf8');
}

const r = (x, d = 3) => (typeof x === 'number' ? Number(x.toFixed(d)) : x);
const lines = [];
lines.push(`[creature-interaction-lab] bench label=${out.label} node=${out.host.node} cpu=${out.host.cpu} cores=${out.host.cpus} os=${out.host.platform} ${out.host.release}`);
lines.push(`content: mode=${out.mode} species=${out.species} rules_content=${out.rules_content} templates=${out.rules_templates} files=${out.files} bytes=${out.bytes} parse_failures=${out.parse_failures} hash=${out.content_hash.slice(0, 16)}`);
lines.push(`load.parse_ms (median of ${out.load_parse_runs.length} runs): ${r(out.load_parse_ms)}  [runs: ${out.load_parse_runs.join(', ')}]`);
lines.push(`load.index_build_ms: ${r(out.index_build_ms)}`);
lines.push(`relations_real (N=${out.species}): ${r(out.relations_real_ms)} ms; ordered_pairs=${out.relations_real_ordered_pairs} unordered=${out.relations_real_unordered_pairs} non_neutral_unordered=${out.relations_real_non_neutral_unordered}`);
lines.push(`synth (synthetic=${out.synth_synthetic}): N=${out.synth_n} index_build_ms=${r(out.synth_index_build_ms)} relations_ms(median of 5)=${r(out.relations_synth_ms)} [${out.relations_synth_runs.join(', ')}] ordered_pairs=${out.relations_synth_ordered_pairs} unordered=${out.relations_synth_unordered_pairs} non_neutral_unordered=${out.relations_synth_non_neutral_unordered}`);
lines.push(`relations_synth: ${r(out.relations_synth_us_per_unordered_pair, 4)} us per unordered pair; single deriveRelation(a,b): ${r(out.derive_single_pair_us, 4)} us (20000 iters)`);
lines.push(`rules_real (N=${out.species}): ${out.rules_real_queries} queries -> ${r(out.rules_real_us_per_query, 4)} us/query; candidates/query=${r(out.rules_real_candidates_avg, 2)} matched/query=${r(out.rules_real_matched_avg, 2)} distinct_matched=${out.rules_real_distinct_matched}`);
lines.push(`rules_synth (N=${out.rules_synth_n}): ${out.rules_synth_queries} queries -> ${r(out.rules_synth_us_per_query, 4)} us/query; candidates/query=${r(out.rules_synth_candidates_avg, 2)} after_subject/query=${r(out.rules_synth_after_subject_avg, 2)} matched/query=${r(out.rules_synth_matched_avg, 2)} distinct_matched=${out.rules_synth_distinct_matched}`);
lines.push(`rules_synth: 500 events/tick projection = ${r(out.rules_synth_500events_ms_per_tick, 4)} ms/tick (vs 20章 [设计估算] 0.35-0.7 ms/tick; content-schema 20k rules random query 44.6 us median)`);
lines.push(`checks: total=${out.checks_total} pass=${out.checks_pass} fail=${out.checks_fail} (error=${out.checks_error_fail} warn=${out.checks_warn_fail}) hash=${out.checks_hash} ms=${r(out.checks_ms)}`);
lines.push(`foodweb: edges=${out.foodweb_edges} cycles=${out.foodweb_cycles} max_level=${out.foodweb_max_level} ms=${r(out.foodweb_ms)}`);
lines.push(`memory: heap_used=${out.heap_used_mb} MiB rss=${out.rss_mb} MiB; wall=${wallMs} ms`);
console.log(lines.join('\n'));
