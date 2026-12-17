// checks.mjs — 数据层逻辑断言测试（自动用例；确定性）
// 输出每条：{ id, scope, subject, kind, assertion, pass, reason, severity }
//   scope: creature | rule | global
//   subject: 物种 id / 规则 id / "global"
//   severity: error（硬约束，失败=数据缺陷）| warn（一致性 lint，失败=待裁决/覆盖缺口）
// 用例族：
//   creature: schema/枚举/区间/引用/命名/食性语义/神话不变量/变体/成长阶段/驯化/掉落/迁移
//   rule:     id/区间/触发/来源/常量条件/空组合/If 参数/Log/符号登记/静态适用性（死规则检测）
//   global:   计数/registry/谱系 DAG/规则全集/模板引用/ability/drops bones/关系一致性/食物网/预算

import {
  list,
  head,
  args,
  str,
  isStruct,
  isTuple,
  isEnum,
  fields,
  enumName,
} from './ron.mjs';
import { collectRuleRefs, SYMBOL_KINDS } from './atoms.mjs';
import { buildFoodweb } from './foodweb.mjs';
import { REL_CODE } from './relations.mjs';
import { Q12_SCALE } from './loader.mjs';

const NICHES = new Set(['Grazer', 'Browser', 'Predator', 'Apex', 'Scavenger', 'Parasite', 'Symbiont', 'Omnivore', 'FilterFeeder', 'Sapient']);
const BODY = new Set(['Tiny', 'Small', 'Medium', 'Large', 'Huge', 'Colossal']);
const SAPIENCE = new Set(['Instinct', 'Smart', 'Sapient', 'Divine']);
const FACTION_KIND = new Set(['Wild', 'Neutral', 'Hostile', 'Player', 'Undead', 'Demon', 'Divine', 'Tribe']);
const LOD = new Set(['Stat', 'Herd', 'Individual', 'Hero']);
const SEASON = new Set(['Spring', 'Summer', 'Autumn', 'Winter']);
const REPRO = new Set(['none', 'Sexual', 'Asexual', 'Spores']);
const BRAIN = new Set(['Utility', 'Fsm', 'StateTable']);
const GROUP = new Set(['Solitary', 'Pair', 'Pack', 'Herd', 'Flock', 'Swarm', 'Tribe']);
const NEED = new Set(['Hunger', 'Energy', 'Safety', 'Social', 'Sleep', 'Reproduction']);
const LAYER = new Set(['Ground', 'Sky', 'Cave', 'Water', 'Bed', 'Air']);
const DIET_UNITS = new Set(['Seeds', 'Fruit', 'Fish', 'Carrion', 'Detritus', 'Plankton', 'Blood', 'Mana']);
const ARMOR_CHANNELS = ['bash', 'pierce', 'cut', 'fire', 'ice', 'poison', 'magic', 'holy'];
const TRIGGER_KINDS = new Set(['Tick', 'Event', 'Enter', 'Leave', 'Contact', 'Death', 'Timer', 'Zone', 'StateEnter']);
const SOURCE_KINDS = new Set(['Handwritten', 'Template', 'Derived', 'Variant']);
const LOG_SCOPES = new Set(['rule', 'myth', 'event', 'disease']);
const CORE_FIELDS = [
  'id', 'tags', 'lod_class', 'loc', 'sprite', 'palette', 'taxonomy', 'hp', 'armor', 'xp',
  'hunger_rate', 'thirst_rate', 'energy_rate', 'hunger_start', 'lifespan_days', 'mature_days',
  'thermo', 'reproduce', 'diet', 'habitat', 'capacity', 'prey_of', 'brain', 'needs', 'locomotion',
  'social', 'perception', 'faction', 'temperament', 'drops', 'source',
];

const inRange = (v, lo, hi) => typeof v === 'number' && Number.isFinite(v) && v >= lo && v <= hi;
const isInt = (v) => typeof v === 'number' && Number.isInteger(v);
const snake = (s) => typeof s === 'string' && /^[a-z][a-z0-9_]*$/.test(s);
const nonEmptyStr = (s) => typeof s === 'string' && s.length > 0;

/**
 * Social Q12 validation: cohesion/separation/alignment are raw Q12 integers (schema i32),
 * value = raw / 4096.0 must land in [0,1] ⇔ raw ∈ [0,4096]; negative/overflow/non-integer → invalid.
 * Exported for unit tests (boundary cases without loading a full pack).
 */
export function evalSocial(so) {
  const raw = [so.cohesion_q12, so.separation_q12, so.alignment_q12];
  const rawOk = raw.every((v) => isInt(v) && v >= 0 && v <= Q12_SCALE);
  const val = raw.map((v) => v / Q12_SCALE);
  const groupOk = GROUP.has(so.group) && Array.isArray(so.group_size) && so.group_size.length === 2 && so.group_size[0] <= so.group_size[1];
  const ok = groupOk && rawOk && val.every((v) => inRange(v, 0, 1)) && so.fear_range >= 0;
  return { ok, raw, val };
}

// ───────────────────────── AST lint 辅助 ─────────────────────────
function findNotNot(node) {
  if (!node) return false;
  if (node.t === 'list') return node.v.some(findNotNot);
  if (node.t === 'struct' || node.t === 'tuple') {
    if (head(node) === 'Not') {
      const a0 = args(node)[0];
      if (a0 && (a0.t === 'struct' || a0.t === 'tuple') && head(a0) === 'Not') return true;
    }
    const children = node.t === 'tuple' ? node.v : Object.values(node.f);
    return children.some(findNotNot);
  }
  return false;
}

function findEmptyCombinators(node) {
  const bad = [];
  if (!node) return bad;
  if (node.t === 'list') {
    for (const x of node.v) bad.push(...findEmptyCombinators(x));
    return bad;
  }
  if (node.t === 'struct' || node.t === 'tuple') {
    const h = head(node);
    if (h === 'All' || h === 'Any' || h === 'Chain') {
      const a0 = args(node)[0];
      const items = a0 && a0.t === 'list' ? a0.v : null;
      if (!items || items.length === 0) bad.push(h);
    }
    const children = node.t === 'tuple' ? node.v : Object.values(node.f);
    for (const c of children) bad.push(...findEmptyCombinators(c));
  }
  return bad;
}

function findIfArity(node) {
  const bad = [];
  if (!node) return bad;
  if (node.t === 'list') {
    for (const x of node.v) bad.push(...findIfArity(x));
    return bad;
  }
  if (node.t === 'struct' || node.t === 'tuple') {
    const h = head(node);
    if (h === 'If' && args(node).length !== 3) bad.push(`If/${args(node).length}`);
    if (h === 'PickNeighbor') {
      const f = node.t === 'struct' ? node.f : {};
      for (const k of ['radius', 'candidates', 'require', 'effect']) if (!(k in f)) bad.push(`PickNeighbor:${k}`);
    }
    const children = node.t === 'tuple' ? node.v : Object.values(node.f);
    for (const c of children) bad.push(...findIfArity(c));
  }
  return bad;
}

function isConstant(node) {
  if (!node) return false;
  if (node.t === 'enum') return node.name === 'True' || node.name === 'False';
  return false;
}

function hasThenNoOpOnly(rule) {
  const t = rule.then;
  if (!t) return false;
  const items = t.t === 'list' ? t.v : [t];
  return items.length > 0 && items.every((x) => head(x) === 'NoOp');
}

function countThenItems(rule) {
  const t = rule.then;
  if (!t) return 0;
  return t.t === 'list' ? t.v.length : 1;
}

// ───────────────────────── main ─────────────────────────
/**
 * @param {any} data loader output
 * @param {any} idx index output
 * @param {any} rel relations output
 */
export function runChecks(data, idx, rel) {
  const results = [];
  const add = (scope, subject, kind, assertion, pass, reason = '', severity = 'error') => {
    const id = `C-${String(results.length + 1).padStart(4, '0')}`;
    results.push({ id, scope, subject, kind, assertion, pass: !!pass, reason: pass ? '' : String(reason), severity });
  };
  const creatures = data.creatures;
  const rules = data.rules;
  const registry = data.registry;
  const regTags = new Set(registry.tags ?? []);
  const regBiomes = new Set(registry.biomes ?? []);
  const regForage = new Set(registry.forage ?? []);
  const regStatus = new Set(registry.status_effects ?? []);
  const regTraits = new Set(registry.traits ?? []);
  const regIntents = new Set(registry.intents ?? []);
  const regStates = new Set(registry.states ?? []);
  const regEvents = new Set(registry.events ?? []);
  const regDamage = new Set(registry.damage_types ?? []);
  const regItems = new Set(registry.items ?? []);
  const regWeather = new Set(registry.weather ?? []);
  const regZones = new Set(registry.zones ?? []);
  const regTargets = new Set(registry.targets ?? []);
  const regStateTables = new Set(registry.state_tables ?? []);
  const goodsIds = new Set(data.goods.map((g) => g.id));
  const itemLike = (x) => regItems.has(x) || goodsIds.has(x);
  const creatureIds = new Set(creatures.map((c) => c.id));
  const isContent = data.mode !== 'sample-fallback';

  // ══════════════════════ 1. 物种断言 ══════════════════════
  for (const c of creatures) {
    const S = (kind, assertion, pass, reason, severity) => add('creature', c.id, kind, assertion, pass, reason, severity);

    // 命名 / 文件
    S('id.snake_case', 'id 为 2–48 位小写 snake_case', snake(c.id) && c.id.length >= 2 && c.id.length <= 48, `id="${c.id}"`);
    if (isContent) {
      const base = c.file.split('/').pop();
      S('file.name_matches_id', '文件名以 _<id>.ron 结尾（1 文件 1 定义）', base === `${c.id}.ron` || base.endsWith(`_${c.id}.ron`), `file=${c.file}`);
    }
    S('fields.core_present', '核心字段齐全（12 组：身份/属性/生理/生态/行为/运动/社会/感知/阵营/掉落/变体/来源）', CORE_FIELDS.every((k) => k in fields(c.raw)), `缺: ${CORE_FIELDS.filter((k) => !(k in fields(c.raw))).join(',')}`);

    // tags
    S('tags.non_empty', 'tags 非空', c.tags.length > 0, 'tags=[]');
    const badTags = c.tags.filter((t) => !regTags.has(t));
    S('tags.registered', '全部 tags ⊆ registry.tags', badTags.length === 0, `未登记: ${badTags.join(',')}`);
    S('tags.unique', 'tags 无重复', new Set(c.tags).size === c.tags.length, '存在重复 tag');

    // 分类学 / LOD / 美术数据层
    S('lod.valid', 'lod_class ∈ {Stat,Herd,Individual,Hero}', LOD.has(c.lod_class), `lod_class=${c.lod_class}`);
    S('taxonomy.enums', 'taxonomy 五轴枚举合法且 myth_tier ∈ 0..4', NICHES.has(c.taxonomy.niche) && BODY.has(c.taxonomy.body_class) && SAPIENCE.has(c.taxonomy.sapience) && FACTION_KIND.has(c.taxonomy.faction_kind) && isInt(c.taxonomy.myth_tier) && inRange(c.taxonomy.myth_tier, 0, 4), JSON.stringify(c.taxonomy));
    S('art.data_layer', '美术数据层字段存在：sprite/palette/loc 非空（schema 无 art 字段，D-04）', nonEmptyStr(c.sprite) && nonEmptyStr(c.palette) && nonEmptyStr(c.loc), `sprite=${c.sprite} palette=${c.palette} loc=${c.loc}`);
    S('naming.loc', 'loc 为 creature.<id>', c.loc === `creature.${c.id}`, `loc=${c.loc}`);
    S('naming.sprite', 'sprite 为 snake_case 标识', snake(c.sprite), `sprite=${c.sprite}`);

    // 属性 / 护甲 / 攻击
    S('hp.range', 'hp ∈ 1..=20000', isInt(c.hp) && inRange(c.hp, 1, 20000), `hp=${c.hp}`);
    const armKeys = Object.keys(c.armor);
    const armOk = ARMOR_CHANNELS.every((k) => typeof c.armor[k] === 'number' && inRange(c.armor[k], -100, 100)) && armKeys.every((k) => regDamage.has(k) || ARMOR_CHANNELS.includes(k));
    S('armor.channels', 'armor 8 通道齐全且 ∈ -100..=100', armOk, `armor=${JSON.stringify(c.armor)}`);
    const atkBad = [];
    for (const a of c.attack) {
      if (!nonEmptyStr(a.id)) atkBad.push('id');
      if (!a.dmg || !isInt(a.dmg.n) || !inRange(a.dmg.n, 1, 20) || !isInt(a.dmg.sides) || !inRange(a.dmg.sides, 1, 100) || !inRange(a.dmg.bonus, -50, 200)) atkBad.push('dmg');
      if (!inRange(a.reach, 1, 10)) atkBad.push('reach');
      if (!isInt(a.cooldown) || a.cooldown < 1) atkBad.push('cooldown');
      if (!inRange(a.accuracy, 0, 1)) atkBad.push('accuracy');
    }
    S('attack.valid', 'attack 每条合法（Dice n1..20/sides1..100/bonus-50..200、reach1..10、cooldown≥1、accuracy∈[0,1]）', atkBad.length === 0, `问题字段: ${atkBad.join(',')}`);
    const atkEff = [];
    for (const a of c.attack) for (const e of a.effects) {
      const h = head(e);
      if (h === 'ApplyEffect' || h === 'RemoveEffect') {
        const nm = str(args(e)[0], null);
        if (nm && !regStatus.has(nm)) atkEff.push(nm);
      } else if (h === 'ApplyEffectTo' || h === 'RemoveEffectFrom') {
        const nm = str(args(e)[1], null);
        if (nm && !regStatus.has(nm)) atkEff.push(nm);
      }
    }
    S('attack.effects_registered', 'attack.effects 的 status 已登记于 registry.status_effects', atkEff.length === 0, `未登记: ${atkEff.join(',')}`);

    // 生理
    S('rates.range', 'hunger/thirst/energy_rate 与 hunger_start ∈ [0,1]', [c.hunger_rate, c.thirst_rate, c.energy_rate, c.hunger_start].every((v) => inRange(v, 0, 1)), `rates=${c.hunger_rate},${c.thirst_rate},${c.energy_rate},${c.hunger_start}`);
    const noAging = c.lifespan_days.length === 2 && c.lifespan_days[0] === 0 && c.lifespan_days[1] === 0 && c.mature_days === 0;
    const lifespanOk = (c.lifespan_days.length === 2 && c.lifespan_days[0] > 0 && c.lifespan_days[0] <= c.lifespan_days[1] && c.mature_days >= 0 && c.mature_days <= c.lifespan_days[1]) || noAging;
    S('lifespan.range', 'lifespan_days 满足 0 < lo ≤ hi 且 mature_days ≤ hi（(0,0) 表示不老，schema 允许）', lifespanOk, `lifespan=${c.lifespan_days} mature=${c.mature_days}`);
    S('thermo.order', 'thermo: min ≤ comfort.0 ≤ comfort.1 ≤ max', c.thermo.comfort.length === 2 && c.thermo.min_c <= c.thermo.comfort[0] && c.thermo.comfort[0] <= c.thermo.comfort[1] && c.thermo.comfort[1] <= c.thermo.max_c, JSON.stringify(c.thermo));

    // 繁殖
    const rp = c.reproduce;
    const rpOk = REPRO.has(rp.mode) && SEASON.has(rp.season) && rp.litter.length === 2 && rp.litter[0] <= rp.litter[1] && rp.herd_min >= 0 && (rp.mode === 'none' ? rp.gestation >= 0 && rp.litter[0] >= 0 && rp.density_cap >= 0 : rp.gestation >= 1 && rp.litter[0] >= 1 && rp.litter[1] <= 20 && rp.density_cap >= 1);
    S('reproduce.valid', 'reproduce 合法（mode∈{none,Sexual,Asexual,Spores}；非 none: gestation≥1、1≤litter≤20、density_cap≥1；none 豁免）', rpOk, JSON.stringify(rp));
    S('reproduce.herd_min', 'herd_min ≤ social.group_size[1]', rp.herd_min <= (c.social.group_size[1] ?? Infinity), `herd_min=${rp.herd_min} group_size=${c.social.group_size}`);

    // 食性
    S('diet.non_empty', 'diet 非空', c.diet.length > 0, 'diet=[]');
    const badForage = c.dietForage.filter((f) => !regForage.has(f));
    S('diet.forage_registered', 'diet Plant(x) 的 x ⊆ registry.forage', badForage.length === 0, `未登记 forage: ${badForage.join(',')}`);
    const badUnits = c.dietUnits.filter((u) => !DIET_UNITS.has(u));
    S('diet.units_valid', 'diet 单元变体 ∈ Diet 枚举', badUnits.length === 0, `非法单元: ${badUnits.join(',')}`);
    const badPrey = c.dietPrey.filter((p) => !creatureIds.has(p));
    S('diet.prey_exist', 'diet Prey(x) 的 x 为已定义物种', badPrey.length === 0, `未定义: ${badPrey.join(',')}`);
    S('diet.prey_not_self', 'diet 不含自食 Prey(self)', !c.dietPrey.includes(c.id), `Prey(${c.id})`);
    const hasPlantFood = c.dietForage.length > 0 || c.dietUnits.some((u) => ['Seeds', 'Fruit', 'Plankton', 'Detritus', 'Carrion'].includes(u));
    S('diet.herbivore_has_plant', '食草者（tag herbivore）必有植物/植被食物源（Plant/Seeds/Fruit/Plankton/Detritus）', !c.tagSet.has('herbivore') || hasPlantFood, `herbivore 但 diet=${JSON.stringify(c.diet)}`);
    const hasPrey = c.dietPrey.length + c.dietPreyTags.length > 0;
    S('diet.predator_has_prey', '掠食者（tag predator/carnivore）必有猎物 Prey', !(c.tagSet.has('predator') || c.tagSet.has('carnivore')) || hasPrey, `predator/carnivore 但 diet 无 Prey: ${JSON.stringify(c.diet)}`);
    S('diet.prey_tags_resolve', '标签化简写 Prey(tag) 至少匹配 1 个物种', c.unknownPrey.length === 0, `无匹配 tag: ${c.unknownPrey.join(',')}`);

    // prey_of 一致性（本物种视角的双向）
    const preyOfBad = [];
    for (const p of c.prey_of) {
      const pred = data.creaturesById.get(p);
      if (!pred) preyOfBad.push(`${p}:unknown`);
      else if (!(pred.dietPrey.includes(c.id) || pred.dietPreyTags.some((t) => c.tagSet.has(t)))) preyOfBad.push(`${p}:no-diet`);
    }
    for (const prey of c.dietPrey) {
      const t = data.creaturesById.get(prey);
      if (t && !t.prey_of.includes(c.id)) preyOfBad.push(`missing-in-${prey}.prey_of`);
    }
    S('prey_of.consistent', 'prey_of 与 diet 互推一致（双向）', preyOfBad.length === 0, preyOfBad.join('; '));

    // 生境 / 承载量
    S('habitat.non_empty', 'habitat 非空', c.habitat.length > 0, 'habitat=[]');
    const badHab = c.habitat.filter((h) => !regBiomes.has(h));
    S('habitat.registered', 'habitat ⊆ registry.biomes（26 生境）', badHab.length === 0, `未登记生境: ${badHab.join(',')}`);
    S('capacity.range', 'capacity.per_cell ∈ [0,1] 且 global_cap ≥ 1', inRange(c.capacity.per_cell, 0, 1) && c.capacity.global_cap >= 1, JSON.stringify(c.capacity));

    // 行为
    const baseOk = nonEmptyStr(c.brain.base_state) && (regStates.has(c.brain.base_state) || regIntents.has(c.brain.base_state));
    S('brain.valid', 'brain: model ∈ BrainModel、think_period ≥1、base_state ∈ registry.states ∪ intents', BRAIN.has(c.brain.model) && isInt(c.brain.think_period) && c.brain.think_period >= 1 && baseOk, `model=${c.brain.model} think=${c.brain.think_period} base_state=${c.brain.base_state}`, 'warn');
    const needBad = [];
    if (!c.needs.length) needBad.push('empty');
    for (const n of c.needs) {
      if (!NEED.has(n.kind)) needBad.push(`${n.kind}:kind`);
      if (!inRange(n.rate, 0, 1) || !inRange(n.enter, 0, 1) || !inRange(n.exit, 0, 1) || !inRange(n.weight, 0, 1)) needBad.push(`${n.kind}:range`);
      if (n.enter === n.exit) needBad.push(`${n.kind}:no-hysteresis`);
    }
    S('needs.valid', 'needs 非空且每条 kind 合法、rate/enter/exit/weight ∈ [0,1]、enter≠exit（迟滞）', needBad.length === 0, needBad.join(','));
    const lo = c.locomotion;
    const loBad = [];
    if (!lo.layers.length || lo.layers.some((l) => !LAYER.has(l))) loBad.push(`layers=${lo.layers}`);
    if (![lo.walk, lo.run, lo.swim, lo.fly].some((v) => v > 0)) loBad.push('no-movement');
    if (!inRange(lo.max_turn_deg, 0, 360)) loBad.push('max_turn_deg');
    if (!(lo.stride_m > 0)) loBad.push('stride_m');
    if (!(lo.altitude_max >= 0)) loBad.push('altitude_max');
    if (lo.fly > 0 && !(lo.layers.includes('Air') || lo.layers.includes('Sky'))) loBad.push('fly-without-air-layer');
    S('locomotion.valid', 'locomotion: layers ⊆ TraversalLayer、至少一种移动速度>0、fly>0 ⇒ 含 Air/Sky 层', loBad.length === 0, loBad.join(';'), 'warn');

    // 社会 / 感知 / 性情 / 阵营
    const so = c.social;
    const soc = evalSocial(so);
    S('social.valid', 'social: group ∈ GroupKind、group_size lo≤hi、cohesion/separation/alignment 为 Q12 原始整数 raw∈[0,4096]（value=raw/4096 ∈[0,1]）、fear_range ≥0', soc.ok, `raw=${JSON.stringify(soc.raw)} value=${JSON.stringify(soc.val)} group=${so.group} group_size=${JSON.stringify(so.group_size)} fear_range=${so.fear_range}`);
    const pe = c.perception;
    S('perception.valid', 'perception: sight/hearing ∈ 1..64、night_sight/smell/stealth ∈[0,1]、eye_height ∈[0,4]、senses_layers 非空', inRange(pe.sight_cells, 1, 64) && inRange(pe.hearing_cells, 1, 64) && [pe.night_sight, pe.smell, pe.stealth].every((v) => inRange(v, 0, 1)) && inRange(pe.eye_height, 0,4) && pe.senses_layers.length > 0 && pe.senses_layers.every((l) => LAYER.has(l)), JSON.stringify(pe));
    const te = c.temperament;
    S('temperament.valid', 'temperament: aggression ∈ [-128,127]、morale ≥0、courage ∈[0,1]', inRange(te.aggression, -128, 127) && te.morale >= 0 && inRange(te.courage, 0, 1), JSON.stringify(te));
    S('faction.valid', 'faction 非空且 taxonomy.faction_kind 合法', nonEmptyStr(c.faction) && FACTION_KIND.has(c.taxonomy.faction_kind), `faction=${c.faction} kind=${c.taxonomy.faction_kind}`);

    // 掉落 / 驯化
    const dr = c.drops;
    const rareBad = dr.rare.filter((r) => !r.item || !itemLike(r.item) || !inRange(r.chance, 0, 1));
    S('drops.valid', 'drops: meat/hide/bones ≥0 整数；rare 物品已登记且概率 ∈[0,1]', isInt(dr.meat) && dr.meat >= 0 && isInt(dr.hide) && dr.hide >= 0 && isInt(dr.bones) && dr.bones >= 0 && rareBad.length === 0, `rareBad=${rareBad.map((r) => r.item).join(',')} meat=${dr.meat} hide=${dr.hide} bones=${dr.bones}`);
    const tm = c.tame;
    const tameOk = !tm || (itemLike(tm.item) && inRange(tm.chance, 0, 1) && regTags.has(tm.becomes_tag) && tm.min_age >= 0 && typeof tm.rideable === 'boolean');
    S('tame.valid', 'tame（若有）: item 已登记、chance ∈[0,1]、becomes_tag ∈ registry.tags', tameOk, JSON.stringify(tm));

    // 变体 / 阶段
    const vNames = c.variants.map((v) => v.name);
    const varBad = [];
    if (new Set(vNames).size !== vNames.length) varBad.push('dup-name');
    for (const v of c.variants) {
      if (!nonEmptyStr(v.name)) varBad.push('name');
      if (!(v.weight > 0 && v.weight <= 1)) varBad.push(`${v.name}:weight`);
      if (!v.patch.length) varBad.push(`${v.name}:empty-patch`);
    }
    S('variants.valid', 'variants: name 唯一非空、weight ∈ (0,1]、patch 非空', varBad.length === 0, varBad.join(','));
    const st = c.stages;
    const stageBad = [];
    if (st.length) {
      if (st[0].age[0] !== 0) stageBad.push('first-age-start');
      if (st[st.length - 1].age[1] !== 1) stageBad.push('last-age-end');
      for (let k = 0; k < st.length; k++) {
        if (!(st[k].age[0] < st[k].age[1])) stageBad.push(`${st[k].id}:age-order`);
        if (!(st[k].scale > 0)) stageBad.push(`${st[k].id}:scale`);
        if (k > 0 && st[k].age[0] !== st[k - 1].age[1]) stageBad.push(`${st[k].id}:gap`);
      }
    }
    S('stages.valid', 'stages（若有）: age 连续覆盖 [0,1]、scale>0、id 非空', stageBad.length === 0, stageBad.join(','));

    // 神话 / 不变量
    const mythTier = c.taxonomy.myth_tier;
    const mythOk = !c.myth || (c.myth.immune.length >= 2 && c.myth.immune.every((d) => regDamage.has(d.toLowerCase())) && c.myth.phases >= 1 && (!c.myth.state_table || regStateTables.has(c.myth.state_table)) && c.myth.wound_rest >= 0 && c.myth.wound_death >= c.myth.wound_rest);
    S('myth.valid', 'myth（若有）: immune ≥2 且 ∈ registry.damage_types、phases ≥1、state_table（若有）∈ registry.state_tables', mythOk, JSON.stringify(c.myth));
    S('myth.lod3_state_table', 'LOD3 神话（myth_tier≥3）带 state_table（20 章 LOD3 状态机 sm_*）与 aura', mythTier < 3 || (nonEmptyStr(c.myth?.state_table) && nonEmptyStr(c.myth?.aura)), `state_table=${c.myth?.state_table} aura=${c.myth?.aura}`, 'warn');
    const invC04 = mythTier < 3 || (c.lod_class === 'Hero' && c.reproduce.mode === 'none' && st.length === 0 && !!c.myth);
    S('myth.tier_consistency', 'INV-C04: myth_tier≥3 ⇒ lod_class Hero、reproduce.mode none、stages=[] 且 myth 段存在', invC04, `myth_tier=${mythTier} lod=${c.lod_class} mode=${c.reproduce.mode} stages=${st.length} myth=${!!c.myth}`);
    const mig = c.migration;
    S('migration.valid', 'migration（若有）: season 合法、target_biome ∈ registry.biomes、radius>0、group_min≥1', !mig || (SEASON.has(mig.season) && regBiomes.has(mig.target_biome) && mig.radius > 0 && mig.group_min >= 1), JSON.stringify(mig));
    S('inv.fire_immune_armor', 'INV-C05: tag fire_immune ⇒ armor.fire == 100', !c.tagSet.has('fire_immune') || c.armor.fire === 100, `armor.fire=${c.armor.fire}`);
    S('relations.explicit_targets', 'relations（若有）引用目标物种存在', !Array.isArray(c.relations) || c.relations.every((r) => !r.target || creatureIds.has(r.target)), JSON.stringify(c.relations));
    S('source.non_empty', 'source 非空', nonEmptyStr(c.source), 'source 为空');
  }

  // ══════════════════════ 2. 规则断言 ══════════════════════
  const ruleIdCounts = new Map();
  for (const r of rules) ruleIdCounts.set(r.id, (ruleIdCounts.get(r.id) ?? 0) + 1);
  const templateIds = new Set(data.templates.map((t) => t.id));
  for (const r of rules) {
    const S = (kind, assertion, pass, reason, severity) => add('rule', r.id, kind, assertion, pass, reason, severity);
    const isTpl = r.isTemplate;

    S('id.format', isTpl ? '模板 id 为 tpl_<snake>' : '内容规则 id 为 rNN_<snake>（小写 snake）', isTpl ? /^tpl_[a-z0-9_]+$/.test(r.id) : /^r\d{2}_[a-z0-9_]+$/.test(r.id), `id=${r.id}`);
    S('id.unique', '规则 id 全局唯一', ruleIdCounts.get(r.id) === 1, `重复 ${ruleIdCounts.get(r.id)} 次`);
    S('fields.required', '必需字段齐全：on/when/then/priority/weight/cooldown/source', !!r.on && !!r.when && !!r.then && Number.isFinite(r.priority) && Number.isFinite(r.weight) && Number.isFinite(r.cooldown) && !!r.source.kind, `on=${!!r.on} when=${!!r.when} then=${!!r.then} src=${r.source.kind}`);
    S('priority.range', 'priority 为整数且 ∈ [-1000,1000]', isInt(r.priority) && inRange(r.priority, -1000, 1000), `priority=${r.priority}`);
    S('weight.range', 'weight ∈ [0,1]', inRange(r.weight, 0, 1), `weight=${r.weight}`);
    S('cooldown.range', 'cooldown 为整数且 ∈ [0,60000]', isInt(r.cooldown) && inRange(r.cooldown, 0, 60000), `cooldown=${r.cooldown}`);
    const trigOk = TRIGGER_KINDS.has(r.triggerKind) && (r.triggerKind === 'Tick' ? isInt(r.triggerArg) && r.triggerArg >= 1 && r.triggerArg <= 10000 : r.triggerKind === 'Contact' || r.triggerKind === 'Death' ? true : r.triggerArg !== null && r.triggerArg !== undefined && r.triggerArg !== '');
    S('trigger.valid', 'on 触发器合法（9 变体；Tick(every) ∈ 1..10000；Event/Enter/StateEnter/Zone 参数非空）', trigOk, `on=${r.triggerKind}:${r.triggerArg}`);
    let srcOk = SOURCE_KINDS.has(r.source.kind);
    let srcReason = '';
    if (r.source.kind === 'Derived') {
      srcOk = srcOk && typeof r.source.from === 'string' && templateIds.has(r.source.from) && data.rulesById.get(r.source.from)?.isTemplate === true;
      if (!srcOk) srcReason = `Derived.from="${r.source.from}" 未指向 Template`;
    } else if (r.source.kind === 'Variant') {
      srcOk = srcOk && typeof r.source.def === 'string' && creatureIds.has(r.source.def);
      if (!srcOk) srcReason = `Variant.def="${r.source.def}" 不存在`;
    }
    S('source.valid', 'source 合法：Derived.from 指向 Template 规则、Variant.def 指向已定义物种', srcOk, srcReason || `source=${JSON.stringify(r.source)}`);
    const constWhen = isConstant(r.when);
    S('when.non_constant', isTpl ? 'Template 规则 when 为 True（允许）' : '非 Template 规则 when 不得为常量 True/False（E-RULE-CONST）', isTpl ? isEnum(r.when, 'True') : !constWhen, `when=${head(r.when)}`);
    const thenItems = countThenItems(r);
    S('then.non_empty', 'then 非空（E-RULE-EMPTY）；非 Template 不得只有 NoOp', thenItems > 0 && (isTpl || !hasThenNoOpOnly(r)), `then items=${thenItems}`);
    S('when.no_double_not', 'when 不含 Not(Not(...))', !findNotNot(r.when), '发现 Not(Not)');
    const empties = findEmptyCombinators(r.when).concat(findEmptyCombinators(r.then));
    S('when.no_empty_combinator', 'All/Any/Chain 不得为空', empties.length === 0, `空组合子: ${empties.join(',')}`);
    const arityBad = findIfArity(r.when).concat(findIfArity(r.then));
    S('ast.if_and_pickneighbor', 'If 必须 3 参；PickNeighbor 命名参数齐全（radius/candidates/require/effect）', arityBad.length === 0, arityBad.join(','));
    const refs = idx.rules.refsByRule.get(r.id);
    const badScope = refs.scopes.filter((s) => !LOG_SCOPES.has(s.scope)).map((s) => s.scope);
    const badKey = refs.logKeys.filter((s) => !s.key || !s.key.includes('.')).map((s) => s.key);
    S('log.valid', 'Log(scope,key): scope ∈ {rule,myth,event,disease} 且 key 含 "."', badScope.length === 0 && badKey.length === 0, `scope=${badScope.join(',')} key=${badKey.join(',')}`);
    // symbols registered
    const miss = [];
    for (const k of SYMBOL_KINDS) {
      const allowedKey = { tags: 'tags', targetTags: 'tags', status: 'status_effects', traits: 'traits', intents: 'intents', states: 'states', events: 'events', biomes: 'biomes', weather: 'weather', damageTypes: 'damage_types', items: 'items', zones: 'zones', targets: 'targets' }[k];
      const allowed = new Set(registry[allowedKey] ?? []);
      for (const x of refs[k]) if (!allowed.has(x.key)) miss.push(`${k}:${x.key}`);
    }
    S('symbols.registered', '规则引用的全部符号（tag/status/trait/intent/state/event/biome/weather/damage/item/zone/target）在 registry 登记', miss.length === 0, [...new Set(miss)].join(','));
    S('tags.non_empty', '规则 tags 非空', r.tags.length > 0, 'tags=[]');
    if (!isTpl) {
      const ap = idx.rules.applicability[r.id];
      S('applicability.static', '静态适用性：当前内容包中至少 1 个物种可满足 subject/target 的 tag/生境/神话/免疫约束（非死规则）', ap && !ap.dead, ap?.deadReason ?? 'no applicability data', 'warn');
    }
  }

  // ══════════════════════ 3. 全局断言 ══════════════════════
  const G = (kind, assertion, pass, reason, severity) => add('global', 'global', kind, assertion, pass, reason, severity);

  // 计数
  if (data.manifest.present) {
    const extraC = data.extraCreatureCount ?? 0;
    const extraR = data.extraRuleCount ?? 0;
    const expCreatures = creatures.length === data.manifest.counts.creatures ? data.manifest.counts.creatures : data.manifest.counts.creatures + extraC;
    G('count.creatures', `物种数 == manifest.counts.creatures${expCreatures !== data.manifest.counts.creatures ? ' + 并入批次数' : ''} (${expCreatures})`, creatures.length === expCreatures, `actual=${creatures.length}`);
    G('count.rules_content', `内容规则数 == manifest.counts.rules_content + 并入规则数 (${data.manifest.counts.rules_content}+${extraR})`, data.contentRules.length === data.manifest.counts.rules_content + extraR, `actual=${data.contentRules.length}`);
    G('count.templates', `模板规则数 == manifest.counts.rules_templates (${data.manifest.counts.rules_templates})`, data.templates.length === data.manifest.counts.rules_templates, `actual=${data.templates.length}`);
    if (extraC > 0) {
      G('count.lineage', `谱系条目 == manifest.counts.lineage (${data.manifest.counts.lineage})；并入批次 ${extraC} 物种的谱系尚未落盘`, data.lineage.length === data.manifest.counts.lineage, `actual=${data.lineage.length}`, 'warn');
    } else {
      G('count.lineage', `谱系条目 == manifest.counts.lineage (${data.manifest.counts.lineage})`, data.lineage.length === data.manifest.counts.lineage, `actual=${data.lineage.length}`);
    }
    G('count.goods', `商品数 == manifest.counts.goods (${data.manifest.counts.goods})`, data.goods.length === data.manifest.counts.goods, `actual=${data.goods.length}`);
  } else {
    G('count.creatures', `物种数 == ${isContent ? 41 : 62}`, creatures.length === (isContent ? 41 : 62), `actual=${creatures.length}`);
    G('count.rules_content', `内容规则数 == ${isContent ? 96 : 96}`, data.contentRules.length === 96, `actual=${data.contentRules.length}`);
    G('count.templates', '模板规则数 == 8', data.templates.length === 8, `actual=${data.templates.length}`, 'warn');
  }
  G('merge.unique_ids', '合并后物种 id 与规则 id 全局唯一（跨 root 重复定义已去重跳过）', creatureIds.size === creatures.length && new Set(rules.map((r) => r.id)).size === rules.length, `creatures=${creatures.length} unique=${creatureIds.size}; rules=${rules.length} unique=${new Set(rules.map((r) => r.id)).size}`);
  G('count.rules_96_present', '96 条内容规则 r01..r96 连续齐全', (() => {
    const nums = new Set();
    for (const r of data.contentRules) {
      const m = /^r(\d{2})_/.exec(r.id);
      if (m) nums.add(Number(m[1]));
    }
    return nums.size === 96 && [...Array(96)].every((_, i) => nums.has(i + 1));
  })(), `distinct rNN=${new Set(data.contentRules.map((r) => /^r(\d{2})_/.exec(r.id)?.[1]).filter(Boolean)).size}`);

  // registry
  const tags = registry.tags ?? [];
  G('registry.tags_unique', 'registry.tags 无重复且 ≤128（u128 位集）', new Set(tags).size === tags.length && tags.length <= 128, `count=${tags.length} unique=${new Set(tags).size}`);
  G('registry.biomes_26', 'registry.biomes == 26 生境', (registry.biomes ?? []).length === 26, `count=${(registry.biomes ?? []).length}`);
  G('registry.goods_unique', 'goods id 唯一', goodsIds.size === data.goods.length, `goods=${data.goods.length} unique=${goodsIds.size}`);
  const usedTags = new Set();
  for (const c of creatures) for (const t of c.tags) usedTags.add(t);
  for (const refs of idx.rules.refsByRule.values()) {
    for (const t of refs.tags) usedTags.add(t.key);
    for (const t of refs.targetTags) usedTags.add(t.key);
  }
  for (const g of data.goods) for (const t of g.tags) usedTags.add(t);
  for (const c of creatures) if (c.tame?.becomes_tag) usedTags.add(c.tame.becomes_tag);
  for (const refs of idx.rules.refsByRule.values()) {
    for (const a of refs.actionHeads) {
      if (a.head === 'SpawnCorpseVariant') usedTags.add('zombie_of');
    }
  }
  const unusedTags = tags.filter((t) => !usedTags.has(t));
  G('registry.tags_used', 'registry.tags 中每个 tag 至少被 1 个物种或规则使用（无孤儿 tag）', unusedTags.length === 0, `孤儿 tag: ${unusedTags.join(',')}`, 'warn');

  // 谱系 DAG
  const lineageById = new Map(data.lineage.map((e) => [e.id, e]));
  const linBadParent = data.lineage.filter((e) => e.evolve_from !== null && !lineageById.has(e.evolve_from)).map((e) => `${e.id}->${e.evolve_from}`);
  G('lineage.parent_exists', '谱系 evolve_from 父节点存在', linBadParent.length === 0, linBadParent.join(','));
  let linCycle = null;
  const state = new Map();
  const dfs = (id) => {
    if (state.get(id) === 1) { linCycle = id; return true; }
    if (state.get(id) === 2) return false;
    state.set(id, 1);
    const p = lineageById.get(id)?.evolve_from;
    if (p && lineageById.has(p) && dfs(p)) return true;
    state.set(id, 2);
    return false;
  };
  for (const e of data.lineage) if (dfs(e.id)) break;
  G('lineage.acyclic', '谱系 evolve_from 无环（DAG）', linCycle === null, `环经 ${linCycle}`);
  const linIds = new Set(data.lineage.map((e) => e.id));
  const linMissing = creatures.filter((c) => !linIds.has(c.id)).map((c) => c.id);
  const linExtra = data.lineage.filter((e) => !creatureIds.has(e.id)).map((e) => e.id);
  G('lineage.covers_creatures', '谱系覆盖全部物种且无多余条目', linMissing.length === 0 && linExtra.length === 0, `missing=${linMissing.length}${linMissing.length ? '（' + linMissing.slice(0, 12).join(',') + (linMissing.length > 12 ? '…' : '') + '）' : ''} extra=${linExtra.join(',')}`, 'warn');
  G('lineage.branch_non_empty', '每条谱系 branch 非空', data.lineage.every((e) => nonEmptyStr(e.branch)), 'branch 为空');
  G('lineage.evolve_from_count', '谱系 evolve_from 边数 > 0（演化支系存在）', data.lineage.filter((e) => e.evolve_from).length > 0, '无 evolve_from 边', 'warn');

  // 规则模板引用
  const tplReferenced = new Set(data.rules.filter((r) => r.source.kind === 'Derived').map((r) => r.source.from));
  const tplUnref = data.templates.filter((t) => !tplReferenced.has(t.id)).map((t) => t.id);
  G('rules.templates_referenced', '8 条模板规则均被至少 1 条 Derived 规则引用（无未用模板）', tplUnref.length === 0, `未被引用: ${tplUnref.join(',')}（README 注明保留给 batch2 派生）`, 'warn');
  G('rules.derived_resolved', '所有 Derived.from 指向存在的 Template 规则', data.rules.filter((r) => r.source.kind === 'Derived').every((r) => templateIds.has(r.source.from) && data.rulesById.get(r.source.from)?.isTemplate === true), '存在悬空 Derived.from');
  G('rules.variant_resolved', '所有 Variant.def 指向已定义物种', data.rules.filter((r) => r.source.kind === 'Variant').every((r) => creatureIds.has(r.source.def)), '存在悬空 Variant.def');

  // 规则符号登记（聚合）
  const missByKind = {};
  for (const [k, v] of Object.entries(idx.rules.symbolCheck)) {
    if (v.missing && v.missing.length) missByKind[k] = v.missing.map((m) => m.key);
  }
  G('rules.symbols_registered', '规则引用的全部符号在 registry 登记（聚合）', Object.keys(missByKind).length === 0, JSON.stringify(missByKind));
  G('rules.dead_none', '无静态死规则（subject/target 约束在当前内容包可满足）', idx.stats.rules.deadInCurrentPack.length === 0, `dead: ${idx.stats.rules.deadInCurrentPack.join(',')}`, 'warn');
  G('rules.tick_every_range', '全部 Tick(every) ∈ 1..10000', rules.filter((r) => r.triggerKind === 'Tick').every((r) => isInt(r.triggerArg) && r.triggerArg >= 1 && r.triggerArg <= 10000), '存在越界 Tick(every)');

  // ability
  for (const [name, ab] of Object.entries(idx.abilityIndex)) {
    G('ability.registered', `ability:${name} 在 registry.events 登记且被规则引用`, ab.registeredEvent && ab.rules.length > 0, `registered=${ab.registeredEvent} rules=${ab.rules.join(',')}`);
    G('ability.provider', `ability:${name} 有提供者物种（按 ${ab.providerTag ? 'tag ' + ab.providerTag : '未声明启发式'}）`, ab.providers.length > 0, `providers=0；${ab.note ?? ''}`, 'warn');
  }

  // 物种侧引用聚合
  const aggBad = (arr) => [...new Set(arr)].join(',');
  G('creature.tags_registered', '全部物种 tags ⊆ registry.tags（聚合）', creatures.every((c) => c.tags.every((t) => regTags.has(t))), aggBad(creatures.flatMap((c) => c.tags.filter((t) => !regTags.has(t)))));
  G('creature.habitat_registered', '全部 habitat ⊆ registry.biomes（聚合）', creatures.every((c) => c.habitat.every((h) => regBiomes.has(h))), aggBad(creatures.flatMap((c) => c.habitat.filter((h) => !regBiomes.has(h)))));
  G('creature.diet_forage_registered', '全部 Plant(x) ⊆ registry.forage（聚合）', creatures.every((c) => c.dietForage.every((f) => regForage.has(f))), aggBad(creatures.flatMap((c) => c.dietForage.filter((f) => !regForage.has(f)))));
  G('creature.drops_rare_registered', '全部 drops.rare 物品 ∈ registry.items ∪ goods（聚合）', creatures.every((c) => c.drops.rare.every((r) => itemLike(r.item))), aggBad(creatures.flatMap((c) => c.drops.rare.map((r) => r.item).filter((i) => !itemLike(i)))));
  G('creature.drops_bones_registered', 'drops.bones 作为可掉落资源在 registry.items/goods 中有登记项', regItems.has('bones') || goodsIds.has('bones'), `registry.items 无 "bones"（goods=${[...goodsIds].join(',')}）；drops.bones 为标量计数（${creatures.filter((c) => c.drops.bones > 0).length} 个物种 >0）`, 'warn');
  G('creature.tame_items_registered', '全部 tame.item ∈ registry.items ∪ goods', creatures.filter((c) => c.tame).every((c) => itemLike(c.tame.item)), aggBad(creatures.filter((c) => c.tame && !itemLike(c.tame.item)).map((c) => c.tame.item)));
  G('creature.attack_effects_registered', '全部 attack.effects status ∈ registry.status_effects', creatures.every((c) => c.attack.every((a) => a.effects.every((e) => {
    const h = head(e);
    const nm = h === 'ApplyEffectTo' || h === 'RemoveEffectFrom' ? str(args(e)[1], null) : str(args(e)[0], null);
    return !nm || regStatus.has(nm);
  }))), '存在未登记 status');
  G('creature.myth_state_tables_registered', '全部 myth.state_table ∈ registry.state_tables', creatures.filter((c) => c.myth?.state_table).every((c) => regStateTables.has(c.myth.state_table)), aggBad(creatures.filter((c) => c.myth?.state_table && !regStateTables.has(c.myth.state_table)).map((c) => c.myth.state_table)));
  G('creature.myth_aura_registered', 'myth.aura 在 registry 有登记（registry 无 auras 表 → 缺口）', creatures.filter((c) => c.myth?.aura).every((c) => (registry.auras ?? []).includes(c.myth.aura)), `aura 值: ${creatures.filter((c) => c.myth?.aura).map((c) => c.myth.aura).join(',')}；registry keys=${Object.keys(registry).join(',')}`, 'warn');
  G('creature.myth_immune_registered', '全部 myth.immune ⊆ registry.damage_types（大小写不敏感）', creatures.filter((c) => c.myth).every((c) => c.myth.immune.every((d) => regDamage.has(d.toLowerCase()))), '存在未登记免疫类型');
  G('creature.migration_biome_registered', '全部 migration.target_biome ∈ registry.biomes', creatures.filter((c) => c.migration).every((c) => regBiomes.has(c.migration.target_biome)), '存在未登记迁徙目标生境');
  const badBase = creatures.filter((c) => c.brain.base_state && !(regStates.has(c.brain.base_state) || regIntents.has(c.brain.base_state)));
  G('creature.base_state_registered', 'brain.base_state ∈ registry.states ∪ registry.intents', badBase.length === 0, badBase.map((c) => `${c.id}:${c.brain.base_state}`).join(','), 'warn');

  // 关系 / 冲突
  const badRelTypes = ['diet_without_prey_of', 'prey_of_without_diet', 'prey_of_unknown', 'diet_prey_unknown', 'self_predation', 'self_prey_of', 'diet_prey_tag_unknown'];
  const badRel = rel.conflicts.filter((c) => badRelTypes.includes(c.type));
  G('relations.diet_prey_of_consistent', 'diet ⇔ prey_of 互推一致（无冲突）', badRel.length === 0, badRel.map((c) => `${c.type}:${c.subject}:${c.detail}`).join(' | '));
  G('relations.explicit_channel', '显式 relations 字段存在（20 章 §4.2：显式优先，推导与显式不一致 → error）', rel.explicit.present, rel.explicit.note, 'warn');
  G('relations.explicit_conflicts', '显式 relations 与推导无冲突', rel.explicit.conflicts.length === 0, JSON.stringify(rel.explicit.conflicts), rel.explicit.present ? 'error' : 'warn');
  const tagConflicts = rel.conflicts.filter((c) => ['prey_tag_no_predator', 'predator_no_prey', 'large_prey_unused', 'leader_field_vs_tag', 'prey_and_predator_tag'].includes(c.type));
  G('relations.tag_semantics', '规则依赖的 tag 语义与数据一致（prey 必有天敌、predator 必有猎物、large_prey 被吃、leader 字段↔tag）', tagConflicts.length === 0, `${tagConflicts.length} 条：${Object.entries(rel.conflictCounts).filter(([k]) => ['prey_tag_no_predator', 'predator_no_prey', 'large_prey_unused', 'leader_field_vs_tag', 'prey_and_predator_tag'].includes(k)).map(([k, v]) => `${k}=${v}`).join(',')}`, 'warn');
  G('relations.isolated_none', '无完全孤立物种（与任何物种均无关系）', rel.isolated.completelyIsolated.length === 0, `isolated: ${rel.isolated.completelyIsolated.join(',')}`, 'warn');
  G('relations.no_empty_diet', '无空食性物种', rel.isolated.emptyDiet.length === 0, rel.isolated.emptyDiet.join(','));

  // 食物网
  const fw = buildFoodweb(data);
  G('foodweb.acyclic', '捕食图无环（无 A 吃 B 吃 A、无自食）', fw.summary.acyclic, `cycles=${fw.summary.cycleCount} selfLoops=${fw.summary.selfLoops.join(',')}`);
  G('foodweb.max_level_le_6', '营养级（最长路径）≤ 6', fw.summary.maxLevel <= 6, `maxLevel=${fw.summary.maxLevel}`);
  G('foodweb.reaches_root', '每个物种沿捕食链可回溯到生产者根（无猎物物种）', fw.summary.noRoot.length === 0, `noRoot: ${fw.summary.noRoot.join(',')}`);
  G('foodweb.basal_non_empty', '存在至少 1 个生产者根（basal species）', fw.summary.basalCount > 0, 'basal=0');
  G('foodweb.isolated_none', '食物网中无孤立物种（既无猎物也无天敌）', fw.summary.isolatedInWeb.length === 0, `isolatedInWeb: ${fw.summary.isolatedInWeb.join(',')}`, 'warn');

  // 预算 / 覆盖
  const lod0 = creatures.filter((c) => c.lod === 0).length;
  G('budget.lod0_le_15', `LOD0（Stat）物种数 ${lod0} ≤ 15 预算`, lod0 <= 15, `lod0=${lod0}`);
  G('budget.lod_distribution', 'LOD 分布覆盖全部四档（Stat/Herd/Individual/Hero 均 >0）', ['Stat', 'Herd', 'Individual', 'Hero'].every((k) => (idx.creatures.byLod.get(k)?.length ?? 0) > 0), JSON.stringify(idx.stats.species.byLod));
  G('budget.art_data_layer_all', '全部物种有 sprite/palette/loc（数据层美术字段；schema 无 art 字段）', creatures.every((c) => nonEmptyStr(c.sprite) && nonEmptyStr(c.palette) && nonEmptyStr(c.loc)), '存在缺失');
  G('coverage.every_creature_has_checks', '每个物种至少 3 条自动断言（任务书）', (() => {
    const m = new Map();
    for (const r of results) if (r.scope === 'creature') m.set(r.subject, (m.get(r.subject) ?? 0) + 1);
    return creatures.every((c) => (m.get(c.id) ?? 0) >= 3);
  })(), '存在断言数 <3 的物种');
  G('coverage.rules_by_trigger_has_event', '规则触发覆盖事件/周期/接触/进入等多类（trigger kind 数 ≥ 5）', Object.keys(idx.stats.rules.byTriggerKind).length >= 5, Object.keys(idx.stats.rules.byTriggerKind).join(','));
  G('coverage.species_roles', '物种生态位覆盖 ≥5 类（Grazer/Predator/Apex/Omnivore/Scavenger/FilterFeeder/Sapient…）', Object.keys(idx.stats.species.byNiche).length >= 5, JSON.stringify(idx.stats.species.byNiche));
  G('parse.no_failures', '全部 .ron 文件解析成功（0 解析失败项）', data.parseFailures.length === 0, data.parseFailures.map((p) => `${p.file}: ${p.error}`).join(' | '));
  G('mode.content_pack', '使用真实内容包（非 sample 回退）', isContent, `mode=${data.mode}`, 'warn');

  // ── summary ──
  const summary = {
    total: results.length,
    pass: results.filter((r) => r.pass).length,
    fail: results.filter((r) => !r.pass).length,
    errorFail: results.filter((r) => !r.pass && r.severity === 'error').length,
    warnFail: results.filter((r) => !r.pass && r.severity === 'warn').length,
    byScope: {
      creature: results.filter((r) => r.scope === 'creature').length,
      rule: results.filter((r) => r.scope === 'rule').length,
      global: results.filter((r) => r.scope === 'global').length,
    },
    failByKind: (() => {
      const m = {};
      for (const r of results) if (!r.pass) m[`${r.scope}:${r.kind}`] = (m[`${r.scope}:${r.kind}`] ?? 0) + 1;
      return Object.fromEntries(Object.entries(m).sort((a, b) => b[1] - a[1]));
    })(),
    fails: results.filter((r) => !r.pass).map((r) => ({ id: r.id, scope: r.scope, subject: r.subject, kind: r.kind, severity: r.severity, reason: r.reason })),
  };
  return { results, summary, foodweb: fw };
}
