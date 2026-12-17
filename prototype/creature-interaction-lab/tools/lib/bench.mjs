// bench.mjs — 性能测量：加载解析 / 关系推导 N² / 规则匹配 1k 查询
// N=100 场景：若真实内容包 N>=100（batch2 落盘）则直接用真实数据；否则由现有物种做确定性克隆扩展
// （id 加 __s<layer> 后缀，diet/prey_of 同层重映射），并在报告中标注 synthetic=true。

import { performance } from 'node:perf_hooks';
import { buildIndexes } from './index.mjs';
import { buildRelations } from './relations.mjs';
import { runChecks } from './checks.mjs';
import { buildFoodweb } from './foodweb.mjs';
import { loadContent } from './loader.mjs';
import { staticApplicability } from './atoms.mjs';

export function mulberry32(seed) {
  let a = seed >>> 0;
  return function next() {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Clone creatures deterministically to reach N (layer-suffixed ids, same-layer prey remap). */
export function makeSyntheticN(creatures, targetN) {
  const base = creatures;
  const n = base.length;
  const layers = Math.ceil(targetN / n);
  const idOf = (layer, baseIdx) => (layer === 0 ? base[baseIdx].id : `${base[baseIdx].id}__s${layer}`);
  const total = Math.min(targetN, n * layers);
  const baseIndex = new Map(base.map((c, i) => [c.id, i]));
  const out = [];
  for (let k = 0; k < layers; k++) {
    for (let i = 0; i < n; i++) {
      const idx = k * n + i;
      if (idx >= total) break;
      const src = base[i];
      const clone = { ...src, id: idOf(k, i), raw: src.raw, tagSet: src.tagSet };
      const remap = (pid) => {
        const bi = baseIndex.get(pid);
        if (bi === undefined) return pid;
        const cand = k * n + bi;
        return cand < total ? idOf(k, bi) : pid;
      };
      clone.dietPrey = src.dietPrey.map(remap);
      clone.prey_of = src.prey_of.map(remap);
      clone.diet = src.diet.map((d) => ({ ...d, value: d.kind === 'Prey' ? remap(d.value) : d.value }));
      out.push(clone);
    }
  }
  return out;
}

/** Build a synthetic data pack of N creatures reusing rules/registry/goods from the real pack. */
export function buildSyntheticData(data, targetN) {
  const creatures = makeSyntheticN(data.creatures, targetN);
  const creaturesById = new Map(creatures.map((c) => [c.id, c]));
  return {
    ...data,
    synthetic: true,
    creatures,
    creaturesById,
    contentRules: data.contentRules,
    templates: data.templates,
  };
}

/** Precompute static-constraint id sets for fast rule matching. */
export function buildMatchIndex(data, idx) {
  const byTrigger = new Map();
  for (const [k, rules] of idx.rules.byTrigger.entries()) {
    const items = rules.map((r) => {
      const ap = idx.rules.applicability[r.id] ?? staticApplicability(r, data.creatures);
      return {
        id: r.id,
        priority: r.priority,
        subj: new Set(ap.subjects),
        tgt: ap.hasTargetConstraint ? new Set(ap.targets) : null,
      };
    });
    byTrigger.set(k, items);
  }
  return { byTrigger };
}

/**
 * Run `queries` deterministic rule-matching queries (static tag/biome/mythic/immune filter).
 * @returns {{queries:number, matched:number, candidates:number, afterSubject:number, afterTarget:number, matchedIds:string[]}}
 */
export function runRuleQueries(data, matchIdx, creatures, triggerKeys, queries, seed = 0x5eed) {
  const rng = mulberry32(seed);
  const n = creatures.length;
  const ids = creatures.map((c) => c.id);
  const keys = triggerKeys;
  // weight trigger keys by rule count for realistic event mix
  const weights = keys.map((k) => matchIdx.byTrigger.get(k)?.length ?? 1);
  const wsum = weights.reduce((a, b) => a + b, 0);
  let totalMatched = 0;
  let totalCand = 0;
  let totalSubj = 0;
  let totalTgt = 0;
  const matchedIds = new Set();
  for (let q = 0; q < queries; q++) {
    let r = rng() * wsum;
    let ki = 0;
    for (; ki < keys.length - 1; ki++) {
      r -= weights[ki];
      if (r <= 0) break;
    }
    const key = keys[ki];
    const sid = ids[Math.floor(rng() * n)];
    const tid = ids[Math.floor(rng() * n)];
    const cands = matchIdx.byTrigger.get(key) ?? [];
    totalCand += cands.length;
    for (const c of cands) {
      if (!c.subj.has(sid)) continue;
      totalSubj++;
      if (c.tgt && !c.tgt.has(tid)) continue;
      totalTgt++;
      totalMatched++;
      matchedIds.add(c.id);
    }
  }
  return {
    queries,
    candidates: totalCand,
    afterSubject: totalSubj,
    afterTarget: totalTgt,
    matched: totalMatched,
    distinctMatched: matchedIds.size,
  };
}

function median(arr) {
  const a = arr.slice().sort((x, y) => x - y);
  const m = Math.floor(a.length / 2);
  return a.length % 2 ? a[m] : (a[m - 1] + a[m]) / 2;
}

/**
 * Full benchmark in one process.
 * @param {{queries?:number, targetN?:number, loadRuns?:number}} [opts]
 */
export function measureBench(opts = {}) {
  const queries = opts.queries ?? 1000;
  const targetN = opts.targetN ?? 100;
  const loadRuns = opts.loadRuns ?? 5;
  const out = {};

  // 1) load + parse (cold file reads; repeat to get stable median)
  const loadTimes = [];
  let data = null;
  let idx = null;
  for (let k = 0; k < loadRuns; k++) {
    const t0 = performance.now();
    data = loadContent();
    const t1 = performance.now();
    idx = buildIndexes(data);
    const t2 = performance.now();
    if (k === 0) out._firstIndexMs = t2 - t1;
    loadTimes.push(t1 - t0);
  }
  out.load_parse_ms = median(loadTimes);
  out.load_parse_runs = loadTimes.map((x) => Math.round(x * 100) / 100);
  out.index_build_ms = out._firstIndexMs;
  delete out._firstIndexMs;
  out.mode = data.mode;
  out.species = data.creatures.length;
  out.rules_total = data.rules.length;
  out.rules_content = data.contentRules.length;
  out.rules_templates = data.templates.length;
  out.files = data.files.length;
  out.bytes = data.bytesRead;
  out.parse_failures = data.parseFailures.length;
  out.content_hash = data.contentHash;
  out.roots = data.roots;

  // 2) relations on real N
  let t0 = performance.now();
  const relReal = buildRelations(data);
  out.relations_real_ms = performance.now() - t0;
  out.relations_real_ordered_pairs = relReal.stats.orderedPairs;
  out.relations_real_unordered_pairs = relReal.stats.unorderedPairs;
  out.relations_real_non_neutral_unordered = relReal.stats.unorderedNonNeutral;

  // 3) synthetic N=100 (or real if N>=targetN)
  let synData;
  let synSynthetic;
  if (data.creatures.length >= targetN) {
    synData = data;
    synSynthetic = false;
  } else {
    synData = buildSyntheticData(data, targetN);
    synSynthetic = true;
  }
  const t1 = performance.now();
  const synIdx = synData === data ? idx : buildIndexes(synData);
  out.synth_index_build_ms = performance.now() - t1;
  out.synth_synthetic = synSynthetic;
  out.synth_n = synData.creatures.length;

  // single-pair derive microbench
  const cs = synData.creatures;
  const rng = mulberry32(12345);
  let sink = 0;
  const pairIters = 20000;
  const tPair0 = performance.now();
  for (let k = 0; k < pairIters; k++) {
    const a = cs[Math.floor(rng() * cs.length)];
    const b = cs[Math.floor(rng() * cs.length)];
    if (a === b) continue;
    const r = relReal.deriveRelation(a, b);
    sink += r.kinds.length;
  }
  const pairUs = ((performance.now() - tPair0) * 1000) / pairIters;
  out.derive_single_pair_us = pairUs;
  out.derive_single_pair_sink = sink;

  // full N² relations (synthetic)
  const relTimes = [];
  let relSyn = null;
  for (let k = 0; k < 5; k++) {
    const s = performance.now();
    relSyn = buildRelations(synData);
    relTimes.push(performance.now() - s);
  }
  out.relations_synth_ms = median(relTimes);
  out.relations_synth_runs = relTimes.map((x) => Math.round(x * 1000) / 1000);
  out.relations_synth_ordered_pairs = relSyn.stats.orderedPairs;
  out.relations_synth_unordered_pairs = relSyn.stats.unorderedPairs;
  out.relations_synth_non_neutral_unordered = relSyn.stats.unorderedNonNeutral;
  out.relations_synth_us_per_unordered_pair = (out.relations_synth_ms * 1000) / relSyn.stats.unorderedPairs;

  // 4) rule matching: 1k queries (real pack, then synthetic N=100 index)
  const realKeys = [...idx.rules.byTrigger.keys()].sort();
  const realMatchIdx = buildMatchIndex(data, idx);
  // warmup
  runRuleQueries(data, realMatchIdx, data.creatures, realKeys, 200, 0x1);
  const qRealRuns = [];
  let qRealLast = null;
  for (let k = 0; k < 7; k++) {
    const s = performance.now();
    qRealLast = runRuleQueries(data, realMatchIdx, data.creatures, realKeys, queries, 0x5eed + k);
    qRealRuns.push(((performance.now() - s) * 1000) / queries);
  }
  out.rules_real_queries = queries;
  out.rules_real_us_per_query = median(qRealRuns);
  out.rules_real_candidates_avg = qRealLast.candidates / queries;
  out.rules_real_matched_avg = qRealLast.matched / queries;
  out.rules_real_distinct_matched = qRealLast.distinctMatched;

  const synKeys = [...synIdx.rules.byTrigger.keys()].sort();
  const synMatchIdx = buildMatchIndex(synData, synIdx);
  runRuleQueries(synData, synMatchIdx, synData.creatures, synKeys, 200, 0x2);
  const qSynRuns = [];
  let qSynLast = null;
  for (let k = 0; k < 7; k++) {
    const s = performance.now();
    qSynLast = runRuleQueries(synData, synMatchIdx, synData.creatures, synKeys, queries, 0xbeef + k);
    qSynRuns.push(((performance.now() - s) * 1000) / queries);
  }
  out.rules_synth_n = synData.creatures.length;
  out.rules_synth_queries = queries;
  out.rules_synth_us_per_query = median(qSynRuns);
  out.rules_synth_candidates_avg = qSynLast.candidates / queries;
  out.rules_synth_after_subject_avg = qSynLast.afterSubject / queries;
  out.rules_synth_matched_avg = qSynLast.matched / queries;
  out.rules_synth_distinct_matched = qSynLast.distinctMatched;
  out.rules_synth_500events_ms_per_tick = (out.rules_synth_us_per_query * 500) / 1000;

  // 5) checks + foodweb timing
  const s2 = performance.now();
  const chk = runChecks(data, idx, relReal);
  out.checks_ms = performance.now() - s2;
  out.checks_total = chk.summary.total;
  out.checks_pass = chk.summary.pass;
  out.checks_fail = chk.summary.fail;
  out.checks_error_fail = chk.summary.errorFail;
  out.checks_warn_fail = chk.summary.warnFail;
  out.checks_hash = (() => {
    let h = 2166136261 >>> 0;
    const str = JSON.stringify(chk.results.map((r) => [r.id, r.subject, r.kind, r.pass]));
    for (let i = 0; i < str.length; i++) {
      h ^= str.charCodeAt(i);
      h = Math.imul(h, 16777619) >>> 0;
    }
    return h.toString(16).padStart(8, '0');
  })();

  const s3 = performance.now();
  const fw = buildFoodweb(data);
  out.foodweb_ms = performance.now() - s3;
  out.foodweb_edges = fw.summary.edges;
  out.foodweb_cycles = fw.summary.cycleCount;
  out.foodweb_max_level = fw.summary.maxLevel;

  out.heap_used_mb = Math.round((process.memoryUsage().heapUsed / (1024 * 1024)) * 10) / 10;
  out.rss_mb = Math.round((process.memoryUsage().rss / (1024 * 1024)) * 10) / 10;
  return { out, data, idx, relReal, chk, fw };
}
