#!/usr/bin/env node
// run.mjs — 加载真实内容包 → 索引 → 关系矩阵 → 断言测试 → 食物网 → 写出 out/ 产物
// 用法：node tools/run.mjs [--root <content_dir> ...] [--out <dir>]
import fs from 'node:fs';
import path from 'node:path';
import { loadContent, OUT_DIR } from './lib/loader.mjs';
import { buildIndexes } from './lib/index.mjs';
import { buildRelations, renderMatrixTsv } from './lib/relations.mjs';
import { runChecks } from './lib/checks.mjs';
import { renderFoodwebMd } from './lib/foodweb.mjs';

function parseArgs(argv) {
  const opts = { roots: [], out: OUT_DIR };
  for (let i = 2; i < argv.length; i++) {
    if (argv[i] === '--root' && argv[i + 1]) opts.roots.push(argv[++i]);
    else if (argv[i] === '--out' && argv[i + 1]) opts.out = path.resolve(argv[++i]);
  }
  return opts;
}

const opts = parseArgs(process.argv);
fs.mkdirSync(opts.out, { recursive: true });

const data = loadContent({ roots: opts.roots });
const idx = buildIndexes(data);
const rel = buildRelations(data);
const chk = runChecks(data, idx, rel);
const fw = chk.foodweb;

// ── outputs ──
fs.writeFileSync(path.join(opts.out, 'relation_matrix.tsv'), renderMatrixTsv(data.creatures, rel), 'utf8');
fs.writeFileSync(path.join(opts.out, 'foodweb.md'), renderFoodwebMd(data, fw, rel), 'utf8');

const checksOut = {
  generated_by: 'prototype/creature-interaction-lab/tools/run.mjs',
  content: {
    mode: data.mode,
    roots: data.roots,
    content_hash: data.contentHash,
    species: data.creatures.length,
    rules_content: data.contentRules.length,
    rules_templates: data.templates.length,
    lineage: data.lineage.length,
    goods: data.goods.length,
    parse_failures: data.parseFailures,
  },
  summary: chk.summary,
  results: chk.results,
};
fs.writeFileSync(path.join(opts.out, 'creature_checks.json'), JSON.stringify(checksOut, null, 1) + '\n', 'utf8');

fs.writeFileSync(
  path.join(opts.out, 'relations.json'),
  JSON.stringify(
    {
      stats: rel.stats,
      isolated: rel.isolated,
      conflictCounts: rel.conflictCounts,
      conflicts: rel.conflicts,
      explicit: rel.explicit,
      perSpecies: Object.fromEntries(rel.perSpecies),
    },
    null,
    1,
  ) + '\n',
  'utf8',
);

fs.writeFileSync(
  path.join(opts.out, 'index_stats.json'),
  JSON.stringify(
    {
      content: { mode: data.mode, roots: data.roots, content_hash: data.contentHash },
      stats: idx.stats,
      abilityIndex: idx.abilityIndex,
      symbolCheck: idx.rules.symbolCheck,
      applicability: Object.fromEntries(
        Object.entries(idx.rules.applicability).map(([id, a]) => [
          id,
          { subjects: a.subjects.length, targets: a.targets.length, hasTargetConstraint: a.hasTargetConstraint, dead: a.dead, deadReason: a.deadReason },
        ]),
      ),
      indexes: {
        tags: Object.fromEntries([...idx.creatures.byTag.entries()].map(([k, v]) => [k, v.length])),
        habitat: Object.fromEntries([...idx.creatures.byHabitat.entries()].map(([k, v]) => [k, v.length])),
        niche: Object.fromEntries([...idx.creatures.byNiche.entries()].map(([k, v]) => [k, v.length])),
        lod: Object.fromEntries([...idx.creatures.byLod.entries()].map(([k, v]) => [k, v.length])),
        dietResource: Object.fromEntries([...idx.creatures.byDietResource.entries()].map(([k, v]) => [k, v.length])),
        ruleTrigger: Object.fromEntries([...idx.rules.byTrigger.entries()].map(([k, v]) => [k, v.map((r) => r.id)])),
        ruleAction: Object.fromEntries([...idx.rules.byAction.entries()].map(([k, v]) => [k, v.map((r) => r.id)])),
      },
    },
    null,
    1,
  ) + '\n',
  'utf8',
);

const summary = {
  content: {
    mode: data.mode,
    roots: data.roots,
    content_hash: data.contentHash,
    species: data.creatures.length,
    rules_content: data.contentRules.length,
    rules_templates: data.templates.length,
    lineage: data.lineage.length,
    goods: data.goods.length,
    files: data.files.length,
    parse_failures: data.parseFailures.length,
  },
  checks: chk.summary,
  relations: rel.stats,
  isolated: rel.isolated,
  conflictCounts: rel.conflictCounts,
  explicit: { present: rel.explicit.present, entries: rel.explicit.entries, note: rel.explicit.note },
  foodweb: fw.summary,
  index: { species: idx.stats.species, rules: { ...idx.stats.rules, applicability: undefined }, symbols: idx.stats.symbols, abilityIndex: idx.abilityIndex },
};
fs.writeFileSync(path.join(opts.out, 'summary.json'), JSON.stringify(summary, null, 1) + '\n', 'utf8');

// ── stdout ──
const s = chk.summary;
console.log('=== creature-interaction-lab run ===');
console.log(`content: mode=${data.mode} roots=${data.roots.join(' | ')}`);
console.log(`files=${data.files.length} bytes=${data.bytesRead} parse_failures=${data.parseFailures.length} content_hash=${data.contentHash.slice(0, 16)}…`);
console.log(`species=${data.creatures.length} rules_content=${data.contentRules.length} templates=${data.templates.length} lineage=${data.lineage.length} goods=${data.goods.length}`);
console.log(`checks: total=${s.total} pass=${s.pass} fail=${s.fail} (error=${s.errorFail} warn=${s.warnFail}) byScope=${JSON.stringify(s.byScope)}`);
console.log(`relations: n=${rel.stats.n} unordered=${rel.stats.unorderedPairs} non_neutral=${rel.stats.unorderedNonNeutral} (${(rel.stats.unorderedNonNeutralRatio * 100).toFixed(1)}%) ordered_non_neutral=${rel.stats.orderedNonNeutral}`);
console.log(`pairKinds: ${JSON.stringify(rel.stats.pairKinds)}`);
console.log(`isolated: ${JSON.stringify(rel.stats.isolatedCounts)}`);
console.log(`conflicts: ${JSON.stringify(rel.conflictCounts)}`);
console.log(`foodweb: edges=${fw.summary.edges} cycles=${fw.summary.cycleCount} maxLevel=${fw.summary.maxLevel} basal=${fw.summary.basalCount} noRoot=${fw.summary.noRoot.length} isolated=${fw.summary.isolatedInWeb.length}`);
console.log(`dead rules (static): ${idx.stats.rules.deadInCurrentPack.length ? idx.stats.rules.deadInCurrentPack.join(', ') : 'none'}`);
console.log(`out: ${opts.out}`);
