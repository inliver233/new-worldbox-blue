// loader.mjs — 内容包定位 / 解析 / 规范化 / 内存索引
// 输入优先顺序：
//   1) E:/新worldbox项目调查/game-worktrees/content-batch2/content —— 若已并入 batch1+batch2
//      （creatures/batch1 与 creatures/batch2 同时存在：合并态完整包 101 物种、Q12 整数 social），
//      作为唯一 root 使用（避免与旧 i6-content batch1 重复/混用旧小数 social）；
//   2) 否则 E:/新worldbox项目调查/game-worktrees/i6-content/content（若存在）为主根，
//      content-batch2 仅当 creatures/batch2 已落盘时并入；
//   3) E:/新worldbox项目调查/game/content（若含 creatures/）；
//   4) 否则回退 synthesis/blueprint/data/{creatures.sample.ron,rules.sample.ron}（样例精简语义，mode='sample-fallback'）。
// 字段单位：social.{cohesion,separation,alignment} 在内容 RON 中为 Q12 原始整数（0..=4096，schema i32），
//   规范化为 value = raw / 4096（∈[0,1]）；原始值保留在 *_q12 字段供断言校验。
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
  enumList,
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
/** Q12 fixed-point scale: content stores raw i32; value = raw / Q12_SCALE (∈[0,1] ⇔ raw∈[0,4096]). */
export const Q12_SCALE = 4096;
export const q12ToUnit = (raw) => raw / Q12_SCALE;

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
    immune: enumList(f.immune),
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
  const sensesLayers = enumList(per.senses_layers);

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
      layers: enumList(fields(f.locomotion).layers),
      walk: num(fields(f.locomotion).walk, NaN),
      run: num(fields(f.locomotion).run, NaN),
      swim: num(fields(f.locomotion).swim, NaN),
      fly: num(fields(f.locomotion).fly, NaN),
      climb: num(fields(f.locomotion).climb, NaN),
      max_turn_deg: num(fields(f.locomotion).max_turn_deg, NaN),
      stride_m: num(fields(f.locomotion).stride_m, NaN),
      altitude_max: num(fields(f.locomotion).altitude_max, NaN),
    },
    social: (() => {
      const soc = fields(f.social);
      const cohesionQ12 = num(soc.cohesion, NaN);
      const separationQ12 = num(soc.separation, NaN);
      const alignmentQ12 = num(soc.alignment, NaN);
      return {
        group: enumName(soc.group, null),
        group_size: tupleNums(soc.group_size),
        // Q12 原始整数（内容/ schema i32；0..=4096）+ 归一化视图 value = raw / 4096
        cohesion_q12: cohesionQ12,
        separation_q12: separationQ12,
        alignment_q12: alignmentQ12,
        cohesion: q12ToUnit(cohesionQ12),
        separation: q12ToUnit(separationQ12),
        alignment: q12ToUnit(alignmentQ12),
        territorial: bool(soc.territorial, undefined),
        fear_range: num(soc.fear_range, NaN),
        leader: bool(soc.leader, undefined),
      };
    })(),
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

function rewriteCountCompare(text) {
  // `Count(AllIn(8, Tag("undead")), True) < 8` → `Count(AllIn(...), True, Lt(8))`
  const cmp = { '>=': 'Ge', '<=': 'Le', '>': 'Gt', '<': 'Lt' };
  let out = '';
  let i = 0;
  while (i < text.length) {
    const at = text.indexOf('Count(', i);
    if (at < 0) {
      out += text.slice(i);
      break;
    }
    out += text.slice(i, at);
    let j = at + 'Count('.length;
    let depth = 1;
    let inStr = false;
    while (j < text.length && depth > 0) {
      const c = text[j];
      if (c === '"' && text[j - 1] !== '\\') inStr = !inStr;
      if (!inStr) {
        if (c === '(') depth++;
        else if (c === ')') depth--;
      }
      j++;
    }
    const inner = text.slice(at + 'Count('.length, j - 1);
    const rest = text.slice(j);
    const m = /^\s*(>=|<=|>|<)\s*([0-9.]+)/.exec(rest);
    if (m) {
      out += `Count(${inner}, ${cmp[m[1]]}(${m[2]}))`;
      i = j + m[0].length;
    } else {
      out += `Count(${inner})`;
      i = j;
    }
  }
  return out;
}

function samplePreprocessRules(text) {
  // 样例规则使用 `Hunger(> 0.30)` / `Dist(Other, <= 9)` 比较简写与 `Derived("tpl_x")`：容忍转换
  const cmp = { '>=': 'Ge', '<=': 'Le', '>': 'Gt', '<': 'Lt' };
  return rewriteCountCompare(text)
    .replace(/EventArg\("([^"]+)"\)\s*==\s*"([^"]+)"/g, 'EventArgEq("$1", "$2")')
    .replace(/(HasEffect|Trait|HasFlag)\("([^"]+)"\)\s*==\s*false/g, 'Not($1("$2"))')
    .replace(/(HasEffect|Trait|HasFlag)\("([^"]+)"\)\s*==\s*true/g, '$1("$2")')
    .replace(/,\s*(>=|<=|>|<)\s*([0-9.]+)\s*\)/g, (_, op, n) => `, ${cmp[op]}(${n}))`)
    .replace(/\(\s*(>=|<=|>|<)\s*([0-9.]+)\s*\)/g, (_, op, n) => `(${cmp[op]}(${n}))`)
    .replace(/Derived\(\s*"([^"]+)"\s*\)/g, 'Derived(from: "$1")');
}

function samplePreprocessCreatures(text) {
  // 样例 `senses_layers: Ground | Water`（位或简写）→ `[Ground, Water]`
  return text.replace(/senses_layers:\s*([A-Za-z]+(?:\s*\|\s*[A-Za-z]+)+)/g, (_, flags) => {
    const items = flags.split('|').map((s) => s.trim()).filter(Boolean);
    return `senses_layers: [${items.join(', ')}]`;
  });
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
    // 根优先级：合并态 content-batch2（batch1+batch2 同时存在）单根使用；否则 i6-content 主根 + batch2 并入
    const mergedBatch2 =
      fs.existsSync(path.join(cand.batch2, 'creatures', 'batch1')) &&
      fs.existsSync(path.join(cand.batch2, 'creatures', 'batch2'));
    if (mergedBatch2) {
      roots.push(cand.batch2);
    } else {
      if (fs.existsSync(cand.primary)) roots.push(cand.primary);
      if (fs.existsSync(path.join(cand.batch2, 'creatures', 'batch2'))) roots.push(cand.batch2);
      if (fs.existsSync(path.join(cand.game, 'creatures'))) roots.push(cand.game);
    }
    if (!roots.length) roots.push(cand.sampleDir);
  }

  const parseFailures = [];
  const files = [];
  const creatureNodes = [];
  const ruleNodes = [];
  const topNodes = { schema: [], registry: [], goods: [], manifest: [], lineage: [] };
  let mode = 'content';
  let bytesRead = 0;
  const fileHashes = [];

  const hasContentLayout = roots.some(
    (r) => fs.existsSync(path.join(r, 'creatures')) || fs.existsSync(path.join(r, 'rules')),
  );

  if (hasContentLayout) {
    for (let rootIdx = 0; rootIdx < roots.length; rootIdx++) {
      const root = roots[rootIdx];
      const rel = (p) => path.relative(root, p).split(path.sep).join('/');
      const rootTag = path.basename(root);
      // top-level pack files (每 root 都解析，随后合并)
      const topFiles = [
        ['schema.ron', 'schema'],
        ['registry.ron', 'registry'],
        ['goods.ron', 'goods'],
        ['manifest.ron', 'manifest'],
        ['species/_lineage.ron', 'lineage'],
      ];
      for (const [name, kind] of topFiles) {
        const p = path.join(root, name);
        if (!fs.existsSync(p)) continue;
        const res = parseFileCatching(p, parseFailures);
        if (!res) continue;
        bytesRead += res.text.length;
        fileHashes.push(`${rel(p)}:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root, path: rel(p), kind, bytes: res.text.length });
        topNodes[kind].push({ ast: res.ast, root, rootIdx });
      }
      // creatures/**/*.ron
      for (const p of walkRon(path.join(root, 'creatures'))) {
        const res = parseFileCatching(p, parseFailures);
        if (!res) continue;
        bytesRead += res.text.length;
        fileHashes.push(`${rel(p)}:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root, path: rel(p), kind: 'creature', bytes: res.text.length });
        const file = `${rootTag}/${rel(p)}`;
        if (isStruct(res.ast, 'CreatureDef')) creatureNodes.push({ node: res.ast, file, rootIdx });
        else if (isStruct(res.ast, 'CreatureFile')) {
          for (const c of list(res.ast.f.creatures)) creatureNodes.push({ node: c, file, rootIdx });
        } else if (res.ast && res.ast.t === 'list') {
          for (const c of res.ast.v) if (isStruct(c, 'CreatureDef')) creatureNodes.push({ node: c, file, rootIdx });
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
        const file = `${rootTag}/${rel(p)}`;
        if (isStruct(res.ast, 'RuleFile')) {
          for (const r of list(res.ast.f.rules)) ruleNodes.push({ node: r, file, rootIdx });
        } else if (isStruct(res.ast, 'RuleDef')) {
          ruleNodes.push({ node: res.ast, file, rootIdx });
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
      const res = parseFileCatching(cfile, parseFailures, (t) => wrapFlatList(samplePreprocessCreatures(t)));
      if (res) {
        bytesRead += res.text.length;
        fileHashes.push(`creatures.sample.ron:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root: roots[0], path: 'creatures.sample.ron', kind: 'creature', bytes: res.text.length });
        const items = res.ast && res.ast.t === 'list' ? res.ast.v : [];
        for (const c of items) if (isStruct(c, 'CreatureDef')) creatureNodes.push({ node: c, file: 'creatures.sample.ron', rootIdx: 0 });
      }
    }
    if (fs.existsSync(rfile)) {
      const res = parseFileCatching(rfile, parseFailures, (t) => wrapFlatList(samplePreprocessRules(t)));
      if (res) {
        bytesRead += res.text.length;
        fileHashes.push(`rules.sample.ron:${crypto.createHash('sha256').update(res.text).digest('hex')}`);
        files.push({ root: roots[0], path: 'rules.sample.ron', kind: 'rule', bytes: res.text.length });
        const items = res.ast && res.ast.t === 'list' ? res.ast.v : [];
        for (const r of items) if (isStruct(r, 'RuleDef')) ruleNodes.push({ node: r, file: 'rules.sample.ron', rootIdx: 0 });
      }
    }
    // sample 没有 registry/goods/lineage：从 creatures.sample.ron 同目录尽力加载 registry.ron
    const regFallback = path.join(roots[0], 'registry.ron');
    if (fs.existsSync(regFallback)) {
      const res = parseFileCatching(regFallback, parseFailures);
      if (res) topNodes.registry.push({ ast: res.ast, root: roots[0], rootIdx: 0 });
    }
  }

  // ── 规范化（按 id 去重：多 root 合并时 batch2 root 可能带 batch1 副本）──
  const seenCreature = new Set();
  const creatureList = [];
  let duplicateCreatures = 0;
  let extraCreatureCount = 0;
  for (const { node, file, rootIdx } of creatureNodes) {
    const c = normalizeCreature(node, file, parseFailures);
    if (seenCreature.has(c.id)) {
      duplicateCreatures++;
      continue;
    }
    seenCreature.add(c.id);
    if (rootIdx > 0) extraCreatureCount++;
    creatureList.push(c);
  }
  const creatures = creatureList;
  resolveCreatures(creatures);
  const seenRule = new Set();
  const rules = [];
  let duplicateRules = 0;
  let extraRuleCount = 0;
  for (const { node, file, rootIdx } of ruleNodes) {
    const r = normalizeRule(node, file);
    if (seenRule.has(r.id)) {
      duplicateRules++;
      continue;
    }
    seenRule.add(r.id);
    if (rootIdx > 0) extraRuleCount++;
    rules.push(r);
  }

  // ── registry：多 root 取并集（保留首次出现顺序）──
  const registry = {};
  for (const { ast } of topNodes.registry) {
    const regF = fields(ast);
    for (const k of Object.keys(regF)) {
      if (!registry[k]) registry[k] = [];
      const cur = new Set(registry[k]);
      for (const v of strList(regF[k])) if (!cur.has(v)) { cur.add(v); registry[k].push(v); }
    }
  }
  // ── goods：按 id 去重合并 ──
  const goodsById = new Map();
  for (const { ast } of topNodes.goods) {
    for (const g of list(fields(ast).goods)) {
      const f = fields(g);
      const id = str(f.id, '');
      if (!goodsById.has(id)) {
        goodsById.set(id, {
          id,
          tier: num(f.tier, NaN),
          category: enumName(f.category, null),
          base_value: num(f.base_value, NaN),
          stack_max: num(f.stack_max, NaN),
          tags: strList(f.tags),
        });
      }
    }
  }
  const goodsList = [...goodsById.values()];
  // ── lineage：按 id 去重合并（batch2 谱系落盘后自动并入）──
  const lineageById = new Map();
  for (const { ast } of topNodes.lineage) {
    for (const e of list(fields(ast).entries)) {
      const f = fields(e);
      const ef = unwrapOption(f.evolve_from);
      const id = str(f.id, '');
      if (!lineageById.has(id)) {
        lineageById.set(id, {
          id,
          evolve_from: ef && ef.t === 'str' ? ef.v : null,
          branch: str(f.branch, null),
          note: str(f.note, null),
        });
      }
    }
  }
  const lineageEntries = [...lineageById.values()];
  // ── manifest：选 counts.creatures 最大者（batch2 更新后自动采用新 manifest）──
  let manifestNode = null;
  let manifestBest = -1;
  for (const { ast } of topNodes.manifest) {
    const cc = num(fields(fields(ast).counts).creatures, 0);
    if (cc > manifestBest) {
      manifestBest = cc;
      manifestNode = ast;
    }
  }
  const schemaNode = topNodes.schema[0]?.ast ?? null;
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
    duplicateCreatures,
    duplicateRules,
    extraCreatureCount,
    extraRuleCount,
    schema: schemaNode ? { schema_version: num(fields(schemaNode).schema_version, NaN), pack_id: str(fields(schemaNode).pack_id, null) } : null,
  };
  data.creaturesById = new Map(creatures.map((c) => [c.id, c]));
  data.rulesById = new Map(rules.map((r) => [r.id, r]));
  data.templates = rules.filter((r) => r.isTemplate);
  data.contentRules = rules.filter((r) => !r.isTemplate);
  data.goodsById = new Map(goodsList.map((g) => [g.id, g]));
  return data;
}
