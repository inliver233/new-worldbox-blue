// index.mjs — 内存倒排索引 + 统计（按 tag/category/lod/diet/ability/规则 trigger→action）
import { collectRuleRefs, staticApplicability, SYMBOL_KINDS } from './atoms.mjs';
import { list, head, args, str } from './ron.mjs';

export const ABILITY_PROVIDER_HINTS = {
  fire_breath: { tag: 'dragon', note: 'r76 要求 Tag("dragon") 且 Biome(pine/grove) 或 TagOf(Other,"flammable")' },
  cleanse: { tag: 'holy', note: 'r51 由 Event("ability:cleanse") 触发；无显式 tag 约束，按语义假设 holy 物种提供' },
};

const REGISTRY_KEY = {
  tags: 'tags',
  targetTags: 'tags',
  status: 'status_effects',
  traits: 'traits',
  intents: 'intents',
  states: 'states',
  events: 'events',
  biomes: 'biomes',
  weather: 'weather',
  damageTypes: 'damage_types',
  items: 'items',
  zones: 'zones',
  targets: 'targets',
};

function pushMap(map, key, val) {
  if (!map.has(key)) map.set(key, []);
  map.get(key).push(val);
}

function sortIds(ids) {
  return ids.slice().sort((a, b) => a.localeCompare(b));
}

function mapOfSorted(map) {
  const out = {};
  for (const k of [...map.keys()].sort()) out[k] = sortIds(map.get(k));
  return out;
}

/** Top-level action heads of rule.then (for trigger→action distribution). */
export function topLevelActionHeads(rule) {
  const t = rule.then;
  if (!t) return [];
  if (t.t === 'list') return t.v.map((x) => head(x)).filter(Boolean);
  const h = head(t);
  return h ? [h] : [];
}

/** Creature-side symbol references (for existence checks). */
export function collectCreatureRefs(c) {
  const refs = {
    tags: c.tags,
    habitat: c.habitat,
    dietForage: c.dietForage,
    dietUnits: c.dietUnits,
    dietPrey: c.dietPrey,
    dietPreyTags: c.dietPreyTags,
    dropsRare: c.drops.rare.map((r) => r.item).filter(Boolean),
    dropsMeatHide: [],
    tameItem: c.tame?.item ? [c.tame.item] : [],
    becomesTag: c.tame?.becomes_tag ? [c.tame.becomes_tag] : [],
    attackEffects: [],
    mythImmune: c.myth?.immune ?? [],
    stateTable: c.myth?.state_table ? [c.myth.state_table] : [],
    aura: c.myth?.aura ? [c.myth.aura] : [],
    migrateBiome: c.migration?.target_biome ? [c.migration.target_biome] : [],
    baseState: c.brain.base_state ? [c.brain.base_state] : [],
  };
  if (!Number.isNaN(c.drops.meat)) refs.dropsMeatHide.push('meat');
  if (!Number.isNaN(c.drops.hide)) refs.dropsMeatHide.push('hide');
  for (const a of c.attack) {
    for (const eff of a.effects) {
      if (eff && (eff.t === 'tuple' || eff.t === 'struct')) {
        const h = head(eff);
        if (h === 'ApplyEffect' || h === 'ApplyEffectTo' || h === 'RemoveEffect' || h === 'RemoveEffectFrom') {
          const a0 = args(eff);
          const nm = a0[0] && a0[0].t === 'str' ? a0[0].v : h === 'ApplyEffectTo' && a0[1] && a0[1].t === 'str' ? a0[1].v : null;
          if (nm) refs.attackEffects.push(nm);
        }
      }
    }
  }
  return refs;
}

export function buildIndexes(data) {
  const { creatures, rules, registry, goods } = data;

  // ── creature indexes ──
  const cByTag = new Map();
  const cByNiche = new Map();
  const cByLod = new Map();
  const cByGroup = new Map();
  const cByFaction = new Map();
  const cBySapience = new Map();
  const cByBodyClass = new Map();
  const cByMythTier = new Map();
  const cByHabitat = new Map();
  const cByDietResource = new Map();
  const cByAbility = new Map();
  const cByTame = new Map();

  for (const c of creatures) {
    for (const t of c.tags) pushMap(cByTag, t, c.id);
    if (c.taxonomy.niche) pushMap(cByNiche, c.taxonomy.niche, c.id);
    if (c.lod_class) pushMap(cByLod, c.lod_class, c.id);
    if (c.social.group) pushMap(cByGroup, c.social.group, c.id);
    if (c.faction) pushMap(cByFaction, c.faction, c.id);
    if (c.taxonomy.sapience) pushMap(cBySapience, c.taxonomy.sapience, c.id);
    if (c.taxonomy.body_class) pushMap(cByBodyClass, c.taxonomy.body_class, c.id);
    pushMap(cByMythTier, String(c.taxonomy.myth_tier), c.id);
    for (const h of c.habitat) pushMap(cByHabitat, h, c.id);
    for (const f of c.dietForage) pushMap(cByDietResource, `Plant:${f}`, c.id);
    for (const u of c.dietUnits) pushMap(cByDietResource, `unit:${u}`, c.id);
    for (const p of c.dietPrey) pushMap(cByDietResource, `Prey:${p}`, c.id);
    for (const p of c.dietPreyTags) pushMap(cByDietResource, `PreyTag:${p}`, c.id);
    if (c.tame) pushMap(cByTame, c.tame.becomes_tag ?? 'tamed', c.id);
  }
  // stable deterministic ordering independent of load order
  for (const m of [cByTag, cByNiche, cByLod, cByGroup, cByFaction, cBySapience, cByBodyClass, cByMythTier, cByHabitat, cByDietResource, cByTame]) {
    for (const k of m.keys()) m.set(k, sortIds(m.get(k)));
  }

  // ── rule indexes ──
  const rByTrigger = new Map(); // "Event:sense" → rule ids sorted (priority DESC, id ASC)
  const rByTriggerKind = new Map();
  const rByAction = new Map();
  const rByTag = new Map();
  const rByTargetTag = new Map();
  const refsByRule = new Map();
  const symbolRefs = {};
  for (const k of SYMBOL_KINDS) symbolRefs[k] = [];
  symbolRefs.scopes = [];
  symbolRefs.logKeys = [];

  for (const r of rules) {
    const trigKey = `${r.triggerKind}${r.triggerArg !== null && r.triggerArg !== undefined ? ':' + r.triggerArg : ''}`;
    pushMap(rByTrigger, trigKey, r);
    pushMap(rByTriggerKind, r.triggerKind ?? 'unknown', r);
    for (const h of topLevelActionHeads(r)) pushMap(rByAction, h, r);
    const refs = collectRuleRefs(r);
    refsByRule.set(r.id, refs);
    for (const t of refs.tags) pushMap(rByTag, t.key, r);
    for (const t of refs.targetTags) pushMap(rByTargetTag, t.key, r);
    for (const k of SYMBOL_KINDS) for (const x of refs[k]) symbolRefs[k].push(x);
    for (const x of refs.scopes) symbolRefs.scopes.push(x);
    for (const x of refs.logKeys) symbolRefs.logKeys.push(x);
  }
  const ruleSort = (a, b) => b.priority - a.priority || a.id.localeCompare(b.id);
  for (const m of [rByTrigger, rByTriggerKind, rByAction, rByTag, rByTargetTag]) {
    for (const k of m.keys()) m.set(k, m.get(k).slice().sort(ruleSort));
  }

  // ── ability index ──
  const abilityNames = new Set();
  for (const e of symbolRefs.events) {
    if (typeof e.key === 'string' && e.key.startsWith('ability:')) abilityNames.add(e.key.slice('ability:'.length));
  }
  const abilityIndex = {};
  for (const name of [...abilityNames].sort()) {
    const hint = ABILITY_PROVIDER_HINTS[name] ?? null;
    const ruleIds = [...new Set(symbolRefs.events.filter((e) => e.key === `ability:${name}`).map((e) => e.ruleId))];
    const providers = hint ? creatures.filter((c) => c.tagSet.has(hint.tag)).map((c) => c.id) : [];
    abilityIndex[name] = {
      rules: ruleIds,
      providerTag: hint?.tag ?? null,
      providers,
      note: hint?.note ?? null,
      registeredEvent: registry.events?.includes(`ability:${name}`) ?? false,
    };
  }

  // ── symbol existence checks ──
  const symbolCheck = {};
  for (const k of Object.keys(REGISTRY_KEY)) {
    const regKey = REGISTRY_KEY[k];
    const allowed = new Set(registry[regKey] ?? []);
    const refs = symbolRefs[k] ?? [];
    const byKey = new Map();
    for (const r of refs) {
      if (!byKey.has(r.key)) byKey.set(r.key, new Set());
      byKey.get(r.key).add(r.ruleId);
    }
    const missing = [];
    for (const [key, ruleIds] of [...byKey.entries()].sort()) {
      if (!allowed.has(key)) missing.push({ key, rules: [...ruleIds].sort() });
    }
    symbolCheck[k] = { registryKey: regKey, referenced: byKey.size, missing };
  }
  const logScopeAllowed = new Set(['rule', 'myth', 'event', 'disease']);
  const badScopes = [...new Set(symbolRefs.scopes.filter((s) => !logScopeAllowed.has(s.scope)).map((s) => s.scope))];
  const badLogKeys = [...new Set(symbolRefs.logKeys.filter((s) => !s.key || !s.key.includes('.')).map((s) => s.key))];
  symbolCheck.logScopes = { referenced: new Set(symbolRefs.scopes.map((s) => s.scope)).size, missing: badScopes };
  symbolCheck.logKeys = { referenced: symbolRefs.logKeys.length, missing: badLogKeys };

  // ── static applicability ──
  const applicability = {};
  for (const r of rules) applicability[r.id] = staticApplicability(r, creatures);

  // ── stats ──
  const countBy = (arr, fn) => {
    const m = {};
    for (const x of arr) {
      const k = fn(x);
      m[k] = (m[k] ?? 0) + 1;
    }
    return Object.fromEntries(Object.entries(m).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])));
  };
  const creaturesWithTag = (t) => cByTag.get(t)?.length ?? 0;

  const speciesStats = {
    count: creatures.length,
    byNiche: countBy(creatures, (c) => c.taxonomy.niche ?? 'null'),
    byLod: countBy(creatures, (c) => c.lod_class ?? 'null'),
    lodIndex: countBy(creatures, (c) => String(c.lod)),
    byGroup: countBy(creatures, (c) => c.social.group ?? 'null'),
    byFaction: countBy(creatures, (c) => c.faction ?? 'null'),
    byFactionKind: countBy(creatures, (c) => c.taxonomy.faction_kind ?? 'null'),
    bySapience: countBy(creatures, (c) => c.taxonomy.sapience ?? 'null'),
    byBodyClass: countBy(creatures, (c) => c.taxonomy.body_class ?? 'null'),
    byMythTier: countBy(creatures, (c) => String(c.taxonomy.myth_tier)),
    tagFrequency: Object.fromEntries(
      [...cByTag.entries()].sort((a, b) => b[1].length - a[1].length || a[0].localeCompare(b[0])).map(([k, v]) => [k, v.length]),
    ),
    habitatFrequency: Object.fromEntries(
      [...cByHabitat.entries()].sort((a, b) => b[1].length - a[1].length || a[0].localeCompare(b[0])).map(([k, v]) => [k, v.length]),
    ),
    dietResourceFrequency: Object.fromEntries(
      [...cByDietResource.entries()].sort((a, b) => b[1].length - a[1].length || a[0].localeCompare(b[0])).map(([k, v]) => [k, v.length]),
    ),
    dietKindCounts: countBy(creatures.flatMap((c) => c.diet), (d) => (d.kind === 'unit' ? `unit:${d.value}` : d.kind)),
    predatorsWithPrey: creatures.filter((c) => (c.tagSet.has('predator') || c.tagSet.has('carnivore')) && c.dietPrey.length + c.dietPreyTags.length > 0).length,
    predatorsTotal: creatures.filter((c) => c.tagSet.has('predator') || c.tagSet.has('carnivore')).length,
    withTame: creatures.filter((c) => c.tame).length,
    withMyth: creatures.filter((c) => c.myth).length,
    withMigration: creatures.filter((c) => c.migration).length,
    withAttack: creatures.filter((c) => c.attack.length > 0).length,
    withVariants: creatures.filter((c) => c.variants.length > 0).length,
    withStages: creatures.filter((c) => c.stages.length > 0).length,
    socialLeaderTrue: creatures.filter((c) => c.social.leader === true).length,
    tagLeader: creaturesWithTag('leader'),
    artFieldPresent: creatures.filter((c) => c.art).length,
  };

  const triggerKindCounts = {};
  for (const [k, v] of rByTriggerKind) triggerKindCounts[k] = v.length;
  const actionCounts = {};
  for (const [k, v] of rByAction) actionCounts[k] = v.length;
  const rulesStats = {
    total: rules.length,
    contentRules: data.contentRules.length,
    templates: data.templates.length,
    byTriggerKind: Object.fromEntries(Object.entries(triggerKindCounts).sort((a, b) => b[1] - a[1])),
    byTriggerKey: Object.fromEntries([...rByTrigger.entries()].map(([k, v]) => [k, v.length]).sort((a, b) => b[1] - a[1])),
    byAction: Object.fromEntries(Object.entries(actionCounts).sort((a, b) => b[1] - a[1])),
    bySource: countBy(rules, (r) => r.source.kind ?? 'null'),
    byRuleTag: countBy(rules.flatMap((r) => r.tags), (t) => t),
    priority: { min: Math.min(...rules.map((r) => r.priority)), max: Math.max(...rules.map((r) => r.priority)) },
    weight: { min: Math.min(...rules.map((r) => r.weight)), max: Math.max(...rules.map((r) => r.weight)) },
    cooldown: { min: Math.min(...rules.map((r) => r.cooldown)), max: Math.max(...rules.map((r) => r.cooldown)) },
    deadInCurrentPack: rules.filter((r) => !r.isTemplate && applicability[r.id]?.dead).map((r) => r.id),
    templateDead: rules.filter((r) => r.isTemplate && applicability[r.id]?.dead).map((r) => r.id),
  };

  const symbolStats = {
    registryCounts: Object.fromEntries(Object.entries(registry).map(([k, v]) => [k, v.length])),
    goodsCount: goods.length,
    missingByKind: Object.fromEntries(Object.entries(symbolCheck).map(([k, v]) => [k, v.missing.length])),
  };

  return {
    creatures: {
      byTag: cByTag,
      byNiche: cByNiche,
      byLod: cByLod,
      byGroup: cByGroup,
      byFaction: cByFaction,
      bySapience: cBySapience,
      byBodyClass: cByBodyClass,
      byMythTier: cByMythTier,
      byHabitat: cByHabitat,
      byDietResource: cByDietResource,
      byTame: cByTame,
    },
    rules: {
      byTrigger: rByTrigger,
      byTriggerKind: rByTriggerKind,
      byAction: rByAction,
      byTag: rByTag,
      byTargetTag: rByTargetTag,
      refsByRule,
      symbolRefs,
      symbolCheck,
      applicability,
    },
    abilityIndex,
    stats: { species: speciesStats, rules: rulesStats, symbols: symbolStats },
    // serializable snapshot helpers
    serializable: {
      tags: mapOfSorted(cByTag),
      habitat: mapOfSorted(cByHabitat),
      niche: mapOfSorted(cByNiche),
      lod: mapOfSorted(cByLod),
      dietResource: mapOfSorted(cByDietResource),
      ruleTrigger: Object.fromEntries([...rByTrigger.entries()].map(([k, v]) => [k, v.map((r) => r.id)])),
      ruleAction: Object.fromEntries([...rByAction.entries()].map(([k, v]) => [k, v.map((r) => r.id)])),
    },
  };
}
