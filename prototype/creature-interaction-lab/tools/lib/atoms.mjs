// atoms.mjs — 规则 DSL 符号提取（when / then / on 的 AST 走查）
// 目的：静态校验规则引用的全部符号（tag/status/trait/intent/state/event/biome/weather/
// damage_type/item/zone/target/forage）是否在 registry.ron 登记；并给规则索引/静态适用性分析提供数据。
// 提取按 wb_data::dsl::atoms 闭合原子语义 + content/README §3.2 约定。

import { isStruct, isTuple, isEnum, str, num, fields, list, head } from './ron.mjs';

const SYMBOL_KINDS = [
  'tags',
  'targetTags',
  'status',
  'traits',
  'intents',
  'states',
  'events',
  'biomes',
  'weather',
  'damageTypes',
  'items',
  'zones',
  'targets',
];

export function emptyRefs() {
  const r = {};
  for (const k of SYMBOL_KINDS) r[k] = [];
  r.scopes = [];
  r.logKeys = [];
  r.actionHeads = [];
  r.condHeads = [];
  r.triggerHeads = [];
  return r;
}

function add(map, key, ref) {
  if (typeof key !== 'string' || key.length === 0) return;
  map.push({ key, ...ref });
}

/** positional arg helper: tuple → v[i]; struct named → field name or i-th value */
function arg(node, i, name) {
  if (!node) return undefined;
  if (node.t === 'tuple') return node.v[i];
  if (node.t === 'struct') {
    if (name && name in node.f) return node.f[name];
    return Object.values(node.f)[i];
  }
  return undefined;
}

function strArg(node, i, name) {
  const a = arg(node, i, name);
  return a && a.t === 'str' ? a.v : null;
}

const ROLE_NAMES = new Set(['Self', 'Other', 'Target', 'Parent', 'Child', 'Killer', 'None']);

/**
 * Walk an AST node and collect symbol references.
 * @param {any} node
 * @param {ReturnType<typeof emptyRefs>} refs
 * @param {{ruleId:string, field:string, phase:string}} ctx
 */
export function collectRefs(node, refs, ctx) {
  if (!node) return;
  if (node.t === 'list') {
    for (const x of node.v) collectRefs(x, refs, ctx);
    return;
  }
  if (node.t === 'str' || node.t === 'num') return;
  if (node.t === 'enum') return;
  if (node.t === 'map') {
    for (const v of Object.values(node.f)) collectRefs(v, refs, ctx);
    return;
  }
  const h = head(node);
  const ref = { ruleId: ctx.ruleId, field: ctx.field, phase: ctx.phase };
  if (ctx.phase === 'on' && h) refs.triggerHeads.push({ head: h, ...ref });
  if (ctx.phase === 'when' && h) refs.condHeads.push({ head: h, ...ref });
  if (ctx.phase === 'then' && h) refs.actionHeads.push({ head: h, ...ref });

  switch (h) {
    // ── tags ──
    case 'Tag':
      add(refs.tags, strArg(node, 0), ref);
      break;
    case 'TagOf':
      add(refs.targetTags, strArg(node, 1, 'tag'), ref);
      break;
    case 'Nearest':
      // Nearest(tag, radius) 或 Nearest(Tag("prey"), 9)（sample 简写）
      if (arg(node, 0) && arg(node, 0).t === 'str') add(refs.tags, strArg(node, 0), ref);
      break;
    // ── status effects ──
    case 'HasEffect':
    case 'ApplyEffect':
    case 'RemoveEffect':
      add(refs.status, strArg(node, 0, 'effect'), ref);
      break;
    case 'ApplyEffectTo':
    case 'RemoveEffectFrom':
    case 'HasEffectOf':
      add(refs.status, strArg(node, 1, 'effect'), ref);
      break;
    // ── traits ──
    case 'Trait':
    case 'AddTrait':
    case 'RemoveTrait':
      add(refs.traits, strArg(node, 0, 'trait'), ref);
      break;
    // ── intents ──
    case 'PushIntent':
    case 'SetIntent':
      add(refs.intents, strArg(node, 0, 'intent'), ref);
      break;
    // ── states / zones / events ──
    case 'SetState':
    case 'StateEnter':
      add(refs.states, strArg(node, 0, 'state'), ref);
      break;
    case 'Enter':
      add(refs.zones, strArg(node, 0, 'zone'), ref);
      break;
    case 'Event':
      add(refs.events, strArg(node, 0, 'event'), ref);
      break;
    case 'Emit':
      add(refs.events, strArg(node, 0, 'event'), ref);
      break;
    // ── biomes / weather / damage ──
    case 'InBiome':
    case 'Biome':
      add(refs.biomes, strArg(node, 0, 'biome'), ref);
      break;
    case 'SetGoal':
      add(refs.intents, strArg(node, 0, 'intent'), ref);
      add(refs.biomes, strArg(node, 1, 'biome'), ref);
      break;
    case 'Weather':
      add(refs.weather, strArg(node, 0, 'weather'), ref);
      break;
    case 'DamageType':
    case 'Immune':
    case 'Damage':
      add(refs.damageTypes, strArg(node, 0, 'damage'), ref);
      break;
    case 'ResistOf':
      add(refs.damageTypes, strArg(node, 1, 'damage'), ref);
      break;
    // ── items ──
    case 'Produce':
    case 'Consume':
      add(refs.items, strArg(node, 0, 'item'), ref);
      break;
    // ── zones / targets ──
    case 'Zone':
    case 'CanSenseZone':
      add(refs.zones, strArg(node, 0, 'zone'), ref);
      break;
    case 'CanSenseTarget':
      add(refs.targets, strArg(node, 0, 'target'), ref);
      break;
    case 'Log': {
      const scope = strArg(node, 0);
      const key = strArg(node, 1);
      refs.scopes.push({ scope, ...ref });
      refs.logKeys.push({ key, ...ref });
      break;
    }
    default:
      break;
  }

  // recurse into children (skip already-typed scalar args harmlessly)
  if (node.t === 'tuple') {
    for (const c of node.v) collectRefs(c, refs, ctx);
  } else if (node.t === 'struct') {
    for (const c of Object.values(node.f)) collectRefs(c, refs, ctx);
  }
}

/** Extract all symbol refs for a rule (on/when/then). */
export function collectRuleRefs(rule) {
  const refs = emptyRefs();
  if (rule.on && rule.on.raw) collectRefs(rule.on.raw, refs, { ruleId: rule.id, field: 'on', phase: 'on' });
  collectRefs(rule.when, refs, { ruleId: rule.id, field: 'when', phase: 'when' });
  collectRefs(rule.then, refs, { ruleId: rule.id, field: 'then', phase: 'then' });
  return refs;
}

// ───────────────────────── 静态约束提取（用于适用性/死规则分析） ─────────────────────────
// 只提取“物种数据层可判定”的约束：Tag / TagOf / InBiome / IsMythic / Immune；
// 运行时状态（HasEffect/Trait/Night/Weather/...）不参与静态筛选。
// 返回 { reqTags:Set, notTags:Set, anyTagGroups:[[...]], biomes:Set, mythic:boolean|null, immune:[],
//        targetReqTags:Set, targetAnyGroups:[[...]], sameSpecies:boolean }

export function extractStaticConstraints(rule) {
  const out = {
    reqTags: new Set(),
    notTags: new Set(),
    anyTagGroups: [],
    biomes: new Set(),
    mythic: null,
    immune: [],
    targetReqTags: new Set(),
    targetAnyGroups: [],
    sameSpecies: false,
  };
  const mergeInto = (dst, src, negated = false) => {
    for (const t of src.reqTags) (negated ? dst.notTags : dst.reqTags).add(t);
    for (const t of src.notTags) (negated ? dst.reqTags : dst.notTags).add(t);
    for (const g of src.anyTagGroups) dst.anyTagGroups.push(g);
    for (const b of src.biomes) dst.biomes.add(b);
    if (src.mythic === true) dst.mythic = true;
    for (const im of src.immune) dst.immune.push(im);
    for (const t of src.targetReqTags) dst.targetReqTags.add(t);
    for (const g of src.targetAnyGroups) dst.targetAnyGroups.push(g);
    if (src.sameSpecies) dst.sameSpecies = true;
  };
  const empty = () => ({
    reqTags: new Set(),
    notTags: new Set(),
    anyTagGroups: [],
    biomes: new Set(),
    mythic: null,
    immune: [],
    targetReqTags: new Set(),
    targetAnyGroups: [],
    sameSpecies: false,
  });

  function visit(node, negated) {
    if (!node) return empty();
    if (node.t === 'list') {
      const acc = empty();
      for (const x of node.v) mergeInto(acc, visit(x, negated));
      return acc;
    }
    if (node.t !== 'struct' && node.t !== 'tuple' && node.t !== 'enum') return empty();
    const h = head(node);
    const r = empty();
    switch (h) {
      case 'All': {
        const acc = empty();
        for (const c of arg(node, 0)?.v ?? []) mergeInto(acc, visit(c, negated));
        return acc;
      }
      case 'Any': {
        const branches = arg(node, 0)?.v ?? [];
        const tagSets = [];
        const acc = empty();
        let allPure = branches.length > 0;
        for (const c of branches) {
          const sub = visit(c, negated);
          // 分支必须是“纯正向 Tag 析取”才形成 anyTagGroup（不能含 Not/InBiome/其他约束）
          if (isPurePositiveTagNode(c)) {
            tagSets.push([...sub.reqTags]);
          } else {
            allPure = false;
            // 其余约束保守合并（不强制）
            if (sub.biomes.size) for (const b of sub.biomes) acc.biomes.add(b);
            if (sub.mythic === true) acc.mythic = true;
          }
        }
        if (allPure && tagSets.length) {
          // 每个分支的 tag 集合构成一个析取组：任一分支的全部 tag 被满足即可
          if (tagSets.length === 1) for (const t of tagSets[0]) acc.reqTags.add(t);
          else acc.anyTagGroups.push(tagSets);
        }
        return acc;
      }
      case 'Not': {
        // 正向求值内层，再翻转 tag 正/负约束（双重否定回到正向）；其余约束丢弃
        const sub = visit(arg(node, 0), false);
        const res = empty();
        for (const t of sub.reqTags) res.notTags.add(t);
        for (const t of sub.notTags) res.reqTags.add(t);
        return res;
      }
      case 'Tag': {
        const t = strArg(node, 0);
        if (t) {
          if (negated) r.notTags.add(t);
          else r.reqTags.add(t);
        }
        return r;
      }
      case 'TagOf': {
        const t = strArg(node, 1, 'tag');
        if (t && !negated) r.targetReqTags.add(t);
        return r;
      }
      case 'InBiome': {
        const b = strArg(node, 0, 'biome');
        if (b && !negated) r.biomes.add(b);
        return r;
      }
      case 'IsMythic':
        if (!negated) r.mythic = true;
        return r;
      case 'Immune': {
        const d = strArg(node, 0, 'damage');
        if (d && !negated) r.immune.push(d);
        return r;
      }
      case 'SameSpecies':
        r.sameSpecies = true;
        return r;
      default:
        return r;
    }
  }
  function isPurePositiveTagNode(node) {
    // 纯正向 Tag 析取：Any([Tag(...), Tag(...), ...]) 或 单个 Tag(...)
    if (!node || node.t === 'enum') return false;
    const h = head(node);
    if (h === 'Tag') return true;
    if (h === 'Any' || h === 'All') {
      const items = arg(node, 0)?.v ?? [];
      return items.length > 0 && items.every(isPurePositiveTagNode);
    }
    return false;
  }

  const merged = visit(rule.when, false);
  out.reqTags = merged.reqTags;
  out.notTags = merged.notTags;
  out.anyTagGroups = merged.anyTagGroups;
  out.biomes = merged.biomes;
  out.mythic = merged.mythic;
  out.immune = merged.immune;
  out.targetReqTags = merged.targetReqTags;
  out.targetAnyGroups = merged.targetAnyGroups;
  out.sameSpecies = merged.sameSpecies;
  return out;
}

/**
 * Static applicability: which species can possibly satisfy the subject/target data-level constraints.
 * @returns {{subjects: string[], targets: string[], dead: boolean, deadReason: string|null}}
 */
export function staticApplicability(rule, creatures) {
  const c = extractStaticConstraints(rule);
  const matches = (sp, reqTags, notTags, anyGroups, biomes, mythic, immune, isTarget) => {
    for (const t of reqTags) if (!sp.tagSet.has(t)) return false;
    for (const t of notTags) if (sp.tagSet.has(t)) return false;
    for (const group of anyGroups) {
      // 组内为析取：任一 tag-set 全部命中即可
      const ok = Array.isArray(group[0]) ? group.some((set) => set.every((tg) => sp.tagSet.has(tg))) : group.some((tg) => sp.tagSet.has(tg));
      if (!ok) return false;
    }
    for (const b of biomes) if (!sp.habitat.includes(b)) return false;
    if (mythic === true && !(sp.taxonomy.myth_tier >= 3)) return false;
    for (const d of immune) {
      const key = d.toLowerCase();
      if (!((sp.armor[key] ?? -Infinity) >= 100)) return false;
    }
    return true;
  };
  const subjects = [];
  for (const sp of creatures) {
    if (matches(sp, c.reqTags, c.notTags, c.anyTagGroups, c.biomes, c.mythic, c.immune, false)) subjects.push(sp.id);
  }
  const targets = [];
  const hasTargetConstraint = c.targetReqTags.size > 0 || c.targetAnyGroups.length > 0;
  if (hasTargetConstraint) {
    for (const sp of creatures) {
      if (matches(sp, c.targetReqTags, new Set(), c.targetAnyGroups, new Set(), null, [], true)) targets.push(sp.id);
    }
  } else {
    for (const sp of creatures) targets.push(sp.id);
  }
  let dead = false;
  let deadReason = null;
  if (subjects.length === 0) {
    dead = true;
    deadReason = `subject constraints unsatisfiable in current pack: tags=[${[...c.reqTags].join(',')}] notTags=[${[...c.notTags].join(',')}] biomes=[${[...c.biomes].join(',')}] mythic=${c.mythic} immune=[${c.immune.join(',')}]`;
  } else if (hasTargetConstraint && targets.length === 0) {
    dead = true;
    deadReason = `target constraints unsatisfiable: tags=[${[...c.targetReqTags].join(',')}] anyGroups=[${c.targetAnyGroups.map((g) => g.join('|')).join(';')}]`;
  }
  return { subjects, targets, dead, deadReason, constraints: c, hasTargetConstraint };
}

export { SYMBOL_KINDS, ROLE_NAMES };
