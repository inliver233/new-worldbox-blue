// loader.mjs — 内容包定位 / 解析 / 规范化 / 内存索引
// 输入优先顺序（任务书）：
//   1) E:/新worldbox项目调查/game-worktrees/i6-content/content（若存在：creatures/rules/biomes/lore/manifest）；
//      若 content-batch2 已落盘（game-worktrees/content-batch2/content/creatures/batch2）则一并合并；
//   2) 否则回退 synthesis/blueprint/data/{creatures.sample.ron,rules.sample.ron}（样例精简语义，mode='sample-fallback'）。
// 零 npm 依赖。所有路径基于 PROTOTYPE_ROOT 推导，不写 C 盘。

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import {
  parseRon,
  fields,
  str,
  num,
  bool,
  enumName,
  list,
  strList,
  numList,
  tupleNums,
  unwrapOption,
  isStruct,
  isTuple,
  isEnum,
  head,
} from './ron.mjs';

export const PROTOTYPE_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
export const PROJECT_ROOT = path.resolve(PROTOTYPE_ROOT, '..', '..');
export const OUT_DIR = path.join(PROTOTYPE_ROOT, 'out');
export const RESULTS_DIR = path.join(PROTOTYPE_ROOT, 'results');

const LOD_MAP = { Stat: 0, Herd: 1, Individual: 2, Hero: 3 };

/** Candidate content roots, in merge order. Existence is checked by caller. */
export function candidateRoots() {
  const parent = path.resolve(PROJECT_ROOT, '..');
  return {
    primary: path.join(parent, 'game-worktrees', 'i6-content', 'content'),
    batch2: path.join(parent, 'game-worktrees', 'content-batch2', 'content'),
    game: path.join(parent, 'game', 'content'),
    sampleDir: path.join(PROJECT_ROOT, 'synthesis', 'blueprint', 'data'),
  };
}

function walkRon(dir) {
  const out = [];
  if (!fs.existsSync(dir)) return out;
  const stack = [dir];
  while (stack.length) {
    const cur = stack.pop();
    let entries;
    try {
      entries = fs.readdirSync(cur, { withFileTypes: true });
    } catch {
      continue;
    }
    entries.sort((a, b) => a.name.localeCompare(b.name));
    for (const e of entries) {
      const p = path.join(cur, e.name);
      if (e.isDirectory()) stack.push(p);
      else if (e.isFile() && e.name.endsWith('.ron')) out.push(p);
    }
  }
  // stable order by path segments
  out.sort((a, b) => a.split(path.sep).join('/').localeCompare(b.split(path.sep).join('/')));
  return out;
}

function readText(file) {
  return fs.readFileSync(file, 'utf8');
}

// ───────────────────────── 规范化：CreatureDef ─────────────────────────
function normAttack(n) {
  return list(n).map((a) => {
    const f = fields(a);
    const dmgNode = unwrapOption(f.dmg);
    let dmg = null;
    if (isTuple(dmgNode, 'Dice')) {
      const [n1, sides, bonus] = tupleNums(dmgNode);
      dmg = { n: n1, sides, bonus, avg: n1 * (sides + 1) / 2 + bonus };
    }
    return {
      id: str(f.id, ''),
      dmg,
      reach: num(f.reach, NaN),
      cooldown: num(f.cooldown, NaN),
      accuracy: num(f.accuracy, NaN),
      effects: list(f.effects),
    };
  });
}

function normArmor(n) {
  const f = fields(n);
  const out = {};
  for (const k of Object.keys(f)) out[k] = num(f[k], NaN);
  return out;
}

function normThermo(n) {
  const f = fields(n);
  return {
    min_c: num(f.min_c, NaN),
    max_c: num(f.max_c, NaN),
    comfort: tupleNums(f.comfort),
    endotherm: bool(f.endotherm, undefined),
  };
}

function normReproduce(n) {
  const f = fields(n);
  return {
    gestation: num(f.gestation, NaN),
    litter: tupleNums(f.litter),
    season: enumName(f.season, null),
    density_cap: num(f.density_cap, NaN),
    herd_min: num(f.herd_min, NaN),
    mode: enumName(f.mode, null),
  };
}

function normDrops(n) {
  const f = fields(n);
  const rare = list(f.rare).map((r) => {
    if (isTuple(r) && r.v.length >= 2) {
      return { item: str(r.v[0], ''), chance: num(r.v[1], NaN) };
    }
    return { item: null, chance: NaN, raw: head(r) };
  });
  return {
    meat: num(f.meat, NaN),
    hide: num(f.hide, NaN),
    bones: num(f.bones, NaN),
    rare,
  };
}

function normTame(n) {
  const u = unwrapOption(n);
  if (!u) return null;
  const f = fields(u);
  if (!Object.keys(f).length) return null;
  return {
    item: str(f.item, null),
    chance: num(f.chance, NaN),
    min_age: num(f.min_age, NaN),
    becomes_tag: str(f.becomes_tag, null),
    rideable: bool(f.rideable, false),
  };
}

function normStages(n) {
  return list(n).map((s) => {
    const f = fields(s);
    return {
      id: str(f.id, ''),
      age: tupleNums(f.age),
      scale: num(f.scale, NaN),
      patch: list(f.patch),
    };
  });
}

function normVariants(n) {
  return list(n).map((v) => {
    const f = fields(v);
    return {
      name: str(f.name, ''),
      weight: num(f.weight, NaN),
      tags: strList(f.tags),
      patch: list(f.patch),
    };
  });
}

function normMyth(n) {
  const u = unwrapOption(n);
  if (!u) return null;
  const f = fields(u);
  if (!Object.keys(f).length) return null;
  const st = unwrapOption(f.state_table);
  const aura = unwrapOption(f.aura);
  return {
    altitude: tupleNums(f.altitude),
    immune: strList(f.immune),
    phases: num(f.phases, NaN),
    state_table: st && st.t === 'str' ? st.v : null,
    aura: aura && aura.t === 'str' ? aura.v : null,
    wound_rest: num(f.wound_rest, NaN),
    wound_death: num(f.wound_death, NaN),
  };
}

function normMigration(n) {
  const u = unwrapOption(n);
  if (!u) return null;
  const f = fields(u);
  if (!Object.keys(f).length) return null;
  return {
    season: enumName(f.season, null),
    target_biome: str(f.target_biome, null),
    radius: num(f.radius, NaN),
    group_min: num(f.group_min, NaN),
  };
}

function normRelations(n) {
  // 显式 relations 字段（20 章 §4.2：只写例外与加强；当前 batch1 schema 无此字段，预留兼容）
  const u = unwrapOption(n);
  if (!u) return null;
  const items = list(u);
  if (!items.length) return [];
  const out = [];
  for (const it of items) {
    if (isStruct(it) || it.t === 'map') {
      const f = fields(it);
      out.push({
        kind: enumName(f.kind, str(f.kind, null)) || head(f.kind) || str(f.type, null),
        target: str(f.target, str(f.other, null)),
        raw: it,
      });
    } else if (isTuple(it) && it.v.length >= 2) {
      out.push({ kind: enumName(it.v[0], str(it.v[0], null)), target: str(it.v[1], null), raw: it });
    } else if (isStruct(it)) {
      out.push({ kind: head(it), target: null, raw: it });
    }
  }
  return out;
}

function normalizeCreature(node, file, parseWarnings) {
  const f = fields(node);
  const tax = fields(f.taxonomy);
  const dietRaw = list(f.diet);
  const diet = [];
  for (const d of dietRaw) {
    const h = head(d);
    if (d.t === 'tuple' && d.tag) {
      const v0 = d.v[0];
      diet.push({ kind: d.tag, value: v0 && v0.t === 'str' ? v0.v : head(v0) ?? null });
    } else if (d.t === 'enum') {
      diet.push({ kind: 'unit', value: d.name });
    } else if (d.t === 'struct' && d.tag) {
      diet.push({ kind: d.tag, value: str(d.f.id, str(d.f.tag, null)) });
    } else {
      diet.push({ kind: 'unknown', value: h });
    }
  }
  const per = fields(f.perception);
  let senses = per.senses_layers;
  let sensesLayers = [];
  if (senses && senses.t === 'enum') sensesLayers = [senses.name];
  else if (senses && senses.t === 'tuple' && senses.v.length === 1) sensesLayers = strList(senses);
  else sensesLayers = strList(senses);

  const arm = normArmor(f.armor);
  const lodClass = enumName(f.lod_class, null);
  const c = {
    id: str(f.id, ''),
    file,
    raw: node,
    extends: strList(f.extends),
    tags: strList(f.tags),
    tagSet: new Set(strList(f.tags)),
    lod_class: lodClass,
    lod: LOD_MAP[lodClass] ?? null,
    loc: str(f.loc, null),
    sprite: str(f.sprite, null),
    palette: str(f.palette, null),
    taxonomy: {
      niche: enumName(tax.niche, null),
      body_class: enumName(tax.body_class, null),
      sapience: enumName(tax.sapience, null),
      faction_kind: enumName(tax.faction_kind, null),
      myth_tier: num(tax.myth_tier, NaN),
    },
    hp: num(f.hp, NaN),
    armor: arm,
    attack: normAttack(f.attack),
    xp: num(f.xp, NaN),
    hunger_rate: num(f.hunger_rate, NaN),
    thirst_rate: num(f.thirst_rate, NaN),
    energy_rate: num(f.energy_rate, NaN),
    hunger_start: num(f.hunger_start, NaN),
    lifespan_days: tupleNums(f.lifespan_days),
    mature_days: num(f.mature_days, NaN),
    thermo: normThermo(f.thermo),
    reproduce: normReproduce(f.reproduce),
    diet,
    dietPrey: [],
    dietPreyTags: [],
    dietForage: [],
    dietUnits: [],
    unknownPrey: [],
    habitat: strList(f.habitat),
    capacity: { per_cell: num(fields(f.capacity).per_cell, NaN), global_cap: num(fields(f.capacity).global_cap, NaN) },
    prey_of: strList(f.prey_of),
    brain: {
      model: enumName(fields(f.brain).model, null),
      think_period: num(fields(f.brain).think_period, NaN),
      base_state: str(fields(f.brain).base_state, null),
    },
    needs: list(f.needs).map((n) => {
      const nf = fields(n);
      return {
        kind: enumName(nf.kind, null),
        rate: num(nf.rate, NaN),
        enter: num(nf.enter, NaN),
        exit: num(nf.exit, NaN),
        weight: num(nf.weight, NaN),
      };
    }),
    locomotion: {
      layers: (() => {
        const l = fields(f.locomotion).layers;
        if (l && l.t === 'enum') return [l.name];
        return strList(l);
      })(),
      walk: num(fields(f.locomotion).walk, NaN),
      run: num(fields(f.locomotion).run, NaN),
      swim: num(fields(f.locomotion).swim, NaN),
      fly: num(fields(f.locomotion).fly, NaN),
      climb: num(fields(f.locomotion).climb, NaN),
      max_turn_deg: num(fields(f.locomotion).max_turn_deg, NaN),
      stride_m: num(fields(f.locomotion).stride_m, NaN),
      altitude_max: num(fields(f.locomotion).altitude_max, NaN),
    },
    social: {
      group: enumName(fields(f.social).group, null),
      group_size: tupleNums(fields(f.social).group_size),
      cohesion: num(fields(f.social).cohesion, NaN),
      separation: num(fields(f.social).separation, NaN),
      alignment: num(fields(f.social).alignment, NaN),
      territorial: bool(fields(f.social).territorial, undefined),
      fear_range: num(fields(f.social).fear_range, NaN),
      leader: bool(fields(f.social).leader, undefined),
    },
    perception: {
      sight_cells: num(per.sight_cells, NaN),
      hearing_cells: num(per.hearing_cells, NaN),
      night_sight: num(per.night_sight, NaN),
      smell: num(per.smell, NaN),
      stealth: num(per.stealth, NaN),
      eye_height: num(per.eye_height, NaN),
      senses_layers: sensesLayers,
    },
    faction: str(f.faction, null),
    temperament: {
      aggression: num(fields(f.temperament).aggression, NaN),
      morale: num(fields(f.temperament).morale, NaN),
      courage: num(fields(f.temperament).courage, NaN),
    },
    drops: normDrops(f.drops),
    tame: normTame(f.tame),
    variants: normVariants(f.variants),
    stages: normStages(f.stages),
    myth: normMyth(f.myth),
    migration: normMigration(f.migration),
    relations: normRelations(f.relations),
    art: f.art ? fields(f.art) : null,
    source: str(f.source, null),
  };
  // diet 分类（Prey 目标是否为物种在 resolveCreatures 阶段完成）
  for (const d of diet) {
    if (d.kind === 'Plant') c.dietForage.push(d.value);
    else if (d.kind === 'Prey') c.dietPrey.push(d.value);
    else if (d.kind === 'unit') c.dietUnits.push(d.value);
  }
  return c;
}

function resolveCreatures(creatures) {
  const ids = new Set(creatures.map((c) => c.id));
  for (const c of creatures) {
    const prey = [];
    const preyTags = [];
    for (const p of c.dietPrey) {
      if (ids.has(p)) prey.push(p);
      else if (typeof p === 'string' && p.startsWith('tag:')) preyTags.push(p.slice(4));
      else if (p === c.id) prey.push(p); // 自食：保留，由 foodweb/check 捕获
      else preyTags.push(p); // sample 的标签化简写 Prey("prey_tag")
    }
    c.dietPrey = prey;
    c.dietPreyTags = preyTags;
    c.unknownPrey = [];
    // 解析后校验：标签化简写是否至少匹配到物种（否则记录 unknownPrey）
    for (const t of preyTags) {
      if (!creatures.some((o) => o.tagSet.has(t))) c.unknownPrey.push(t);
    }
    // 规范化后的 prey_of 去掉 None
    c.prey_of = c.prey_of.filter((x) => typeof x === 'string' && x.length > 0);
  }
  return creatures;
}

// ───────────────────────── 规范化：RuleDef ─────────────────────────
const TRIGGER_KINDS = new Set(['Tick', 'Event', 'Enter', 'Leave', 'Contact', 'Death', 'Timer', 'Zone', 'StateEnter']);

function normTrigger(n) {
  const h = head(n);
  if (n && n.t === 'enum') return { kind: n.name, arg: null, raw: n };
  if (n && n.t === 'struct') {
    const f = n.f;
    return {
      kind: h,
      arg: f.every !== undefined ? num(f.every, null) : str(f.name, str(f.state, str(f.zone, null))),
      raw: n,
    };
  }
  if (n && n.t === 'tuple') {
    const a0 = n.v[0];
    return { kind: h, arg: a0 && a0.t === 'str' ? a0.v : a0 && a0.t === 'num' ? a0.v : null, raw: n };
  }
  return { kind: h, arg: null, raw: n };
}

function normSource(n) {
  if (!n) return { kind: null };
  if (n.t === 'enum') return { kind: n.name };
  const f = fields(n);
  return {
    kind: head(n),
    from: str(f.from, null),
    def: str(f.def, null),
  };
}

function normalizeRule(node, file) {
  const f = fields(node);
  const src = normSource(f.source);
  const on = normTrigger(f.on);
  const tags = strList(f.tags);
  return {
    id: str(f.id, ''),
    file,
    raw: node,
    on,
    triggerKind: on.kind,
    triggerArg: on.arg,
    when: f.when ?? null,
    then: f.then ?? null,
    priority: num(f.priority, NaN),
    weight: num(f.weight, NaN),
    cooldown: num(f.cooldown, NaN),
    tags,
    source: src,
    isTemplate: src.kind === 'Template' || tags.includes('template'),
  };
}

// ───────────────────────── 解析入口 ─────────────────────────
function parseFileCatching(file, parseFailures, preprocess) {
  let text;
  try {
    text = readText(file);
  } catch (e) {
    parseFailures.push({ file, error: `read: ${e.message}` });
    return null;
  }
  if (preprocess) text = preprocess(text);
  try {
    return { ast: parseRon(text, file), text };
  } catch (e) {
    parseFailures.push({ file, error: e.message });
    return null;
  }
}

function samplePreprocessRules(text) {
  // 样例规则使用 `Hunger(> 0.30)` 比较简写与 `Derived("tpl_x")`：容忍转换
  return text
    .replace(/\(\s*>=\s*([0-9.]+)\s*\)/g, '(Ge($1))')
    .replace(/\(\s*<=\s*([0-9.]+)\s*\)/g, '(Le($1))')
    .replace(/\(\s*>\s*([0-9.]+)\s*\)/g, '(Gt($1))')
    .replace(/\(\s*<\s*([0-9.]+)\s*\)/g, '(Lt($1))')
    .replace(/Derived\(\s*"([^"]+)"\s*\)/g, 'Derived(from: "$1")');
}

function wrapFlatList(text) {
  // sample 顶层是逗号分隔的多个定义（CreatureDef(...), CreatureDef(...)）→ 包成列表
  const stripped = text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/\/\/[^\n]*/g, '').trim();
  if (stripped.startsWith('[') || stripped.startsWith('CreatureFile') || stripped.startsWith('RuleFile')) return text;
  return `[\n${text}\n]`;
}

/**
 * Load content pack(s).
 * @param {{roots?: string[], forceSample?: boolean}} [opts]
 */
export function loadContent(opts = {}) {
  const cand = candidateRoots();
  const roots = [];
  if (opts.roots && opts.roots.length) {
    for (const r of opts.roots) roots.push(path.resolve(r));
  } else if (opts.forceSample) {
    roots.push(cand.sampleDir);
  } else {
    for (const r of [cand.primary, cand.batch2, cand.game]) {
      if (fs.existsSync(r)) roots.push(r);
    }
    if (!roots.length) roots.push(cand.sampleDir);
  }

  const parseFailures = [];
  const files = [];
  const creatureNodes = [];
  const ruleNodes = [];
  let registryNode = null;
  let goodsNode = null;
  let lineageNode = null;
  let manifestNode = null;
  let schemaNode = null;
  let mode = 'content';
  let bytesRead = 0;
  const fileHashes = [];

  const hasContentLayout = roots.some(
    (r) => fs.existsSync(path.join(r, 'creatures')) || fs.existsSync(path.join(r, 'rules')),
  );

  if (hasContentLayout) {
    for (const root of roots) {
      const rel = (p) => path.relative(root, p).split(path.sep).join('/');
      // top-level pack files from first root that has them
      const topFiles = ['schema.ron', 'registry.ron', 'goods.ron', 'manifest.ron'];
      for (const name of topFiles) {
        const p = path.join(root, name);
        if (!fs.existsSync(p)) continue;
        if (name === 'schema.ron' && schemaNode) continue;
        if (name === 'registry.ron' && registryNode) continue;
        if (name === 'goods.ron' && goodsNode) continue;
        if (name === 'manifest.ron' && manifestNode) continue;
        const res = parseFileCatching(p, parseFailures);
        if (!res) continue;
        bytesRead += res.text.length;
        fileHashes.push(`${rel(p)}:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root, path: rel(p), kind: name.replace('.ron', ''), bytes: res.text.length });
        if (name === 'schema.ron') schemaNode = res.ast;
        else if (name === 'registry.ron') registryNode = res.ast;
        else if (name === 'goods.ron') goodsNode = res.ast;
        else if (name === 'manifest.ron') manifestNode = res.ast;
      }
      const lineageFiles = ['species/_lineage.ron'];
      for (const lf of lineageFiles) {
        const p = path.join(root, lf);
        if (!fs.existsSync(p) || lineageNode) continue;
        const res = parseFileCatching(p, parseFailures);
        if (!res) continue;
        bytesRead += res.text.length;
        fileHashes.push(`${rel(p)}:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root, path: rel(p), kind: 'lineage', bytes: res.text.length });
        lineageNode = res.ast;
      }
      // creatures/**/*.ron
      for (const p of walkRon(path.join(root, 'creatures'))) {
        const res = parseFileCatching(p, parseFailures);
        if (!res) continue;
        bytesRead += res.text.length;
        fileHashes.push(`${rel(p)}:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root, path: rel(p), kind: 'creature', bytes: res.text.length });
        if (isStruct(res.ast, 'CreatureDef')) creatureNodes.push({ node: res.ast, file: `${path.basename(root)}/${rel(p)}` });
        else if (isStruct(res.ast, 'CreatureFile')) {
          for (const c of list(res.ast.f.creatures)) creatureNodes.push({ node: c, file: `${path.basename(root)}/${rel(p)}` });
        } else if (res.ast && res.ast.t === 'list') {
          for (const c of res.ast.v) if (isStruct(c, 'CreatureDef')) creatureNodes.push({ node: c, file: `${path.basename(root)}/${rel(p)}` });
        } else {
          parseFailures.push({ file: p, error: `unexpected top-level ${res.ast && res.ast.t}:${head(res.ast)}` });
        }
      }
      // rules/**/*.ron
      for (const p of walkRon(path.join(root, 'rules'))) {
        const res = parseFileCatching(p, parseFailures);
        if (!res) continue;
        bytesRead += res.text.length;
        fileHashes.push(`${rel(p)}:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root, path: rel(p), kind: 'rule', bytes: res.text.length });
        if (isStruct(res.ast, 'RuleFile')) {
          for (const r of list(res.ast.f.rules)) ruleNodes.push({ node: r, file: `${path.basename(root)}/${rel(p)}` });
        } else if (isStruct(res.ast, 'RuleDef')) {
          ruleNodes.push({ node: res.ast, file: `${path.basename(root)}/${rel(p)}` });
        } else {
          parseFailures.push({ file: p, error: `unexpected top-level ${res.ast && res.ast.t}:${head(res.ast)}` });
        }
      }
    }
  } else {
    // ── 样例回退：creatures.sample.ron + rules.sample.ron ──
    mode = 'sample-fallback';
    const cfile = path.join(roots[0], 'creatures.sample.ron');
    const rfile = path.join(roots[0], 'rules.sample.ron');
    if (fs.existsSync(cfile)) {
      const res = parseFileCatching(cfile, parseFailures, wrapFlatList);
      if (res) {
        bytesRead += res.text.length;
        fileHashes.push(`creatures.sample.ron:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root: roots[0], path: 'creatures.sample.ron', kind: 'creature', bytes: res.text.length });
        const items = res.ast && res.ast.t === 'list' ? res.ast.v : [];
        for (const c of items) if (isStruct(c, 'CreatureDef')) creatureNodes.push({ node: c, file: 'creatures.sample.ron' });
      }
    }
    if (fs.existsSync(rfile)) {
      const res = parseFileCatching(rfile, parseFailures, (t) => wrapFlatList(samplePreprocessRules(t)));
      if (res) {
        bytesRead += res.text.length;
        fileHashes.push(`rules.sample.ron:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root: roots[0], path: 'rules.sample.ron', kind: 'rule', bytes: res.text.length });
        const items = res.ast && res.ast.t === 'list' ? res.ast.v : [];
        for (const r of items) if (isStruct(r, 'RuleDef')) ruleNodes.push({ node: r, file: 'rules.sample.ron' });
      }
    }
    // sample 没有 registry/goods/lineage：从 creatures.sample.ron 同目录尽力加载 registry.ron
    const regFallback = path.join(roots[0], 'registry.ron');
    if (fs.existsSync(regFallback)) {
      const res = parseFileCatching(regFallback, parseFailures);
      if (res) registryNode = res.ast;
    }
  }

  // ── 规范化 ──
  const creatures = creatureNodes.map(({ node, file }) => normalizeCreature(node, file, parseFailures));
  resolveCreatures(creatures);
  const rules = ruleNodes.map(({ node, file }) => normalizeRule(node, file));

  // ── registry ──
  const regF = fields(registryNode);
  const registry = {};
  for (const k of Object.keys(regF)) {
    registry[k] = strList(regF[k]);
  }
  // ── goods ──
  const goodsList = list(fields(goodsNode).goods).map((g) => {
    const f = fields(g);
    return {
      id: str(f.id, ''),
      tier: num(f.tier, NaN),
      category: enumName(f.category, null),
      base_value: num(f.base_value, NaN),
      stack_max: num(f.stack_max, NaN),
      tags: strList(f.tags),
    };
  });
  // ── lineage ──
  const lineageEntries = list(fields(lineageNode).entries).map((e) => {
    const f = fields(e);
    const ef = unwrapOption(f.evolve_from);
    return {
      id: str(f.id, ''),
      evolve_from: ef && ef.t === 'str' ? ef.v : null,
      branch: str(f.branch, null),
      note: str(f.note, null),
    };
  });
  // ── manifest ──
  const mf = fields(manifestNode);
  const countsF = fields(mf.counts);
  const manifest = {
    present: !!manifestNode,
    status: str(mf.status, null),
    content_version: str(mf.content_version, null),
    counts: {},
  };
  for (const k of Object.keys(countsF)) manifest.counts[k] = num(countsF[k], NaN);
  manifest.fileCount = list(mf.files).length;

  const data = {
    mode,
    roots,
    files,
    bytesRead,
    parseFailures,
    contentHash: crypto.createHash('sha256').update(fileHashes.sort().join('\n')).digest('hex'),
    creatures,
    rules,
    registry,
    goods: goodsList,
    lineage: lineageEntries,
    manifest,
    schema: schemaNode ? { schema_version: num(fields(schemaNode).schema_version, NaN), pack_id: str(fields(schemaNode).pack_id, null) } : null,
  };
  data.creaturesById = new Map(creatures.map((c) => [c.id, c]));
  data.rulesById = new Map(rules.map((r) => [r.id, r]));
  data.templates = rules.filter((r) => r.isTemplate);
  data.contentRules = rules.filter((r) => !r.isTemplate);
  data.goodsById = new Map(goodsList.map((g) => [g.id, g]));
  return data;
}
