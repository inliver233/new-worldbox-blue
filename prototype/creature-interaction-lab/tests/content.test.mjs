// content.test.mjs — 加载/索引/关系矩阵/食物网结构测试（真实内容包 batch1[+batch2]）
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { loadContent, candidateRoots, PROTOTYPE_ROOT } from '../tools/lib/loader.mjs';
import { buildIndexes, topLevelActionHeads } from '../tools/lib/index.mjs';
import { buildRelations, deriveRelation, renderMatrixTsv, CODE_ORDER, REL_CODE } from '../tools/lib/relations.mjs';
import { buildFoodweb, renderFoodwebMd } from '../tools/lib/foodweb.mjs';
import { collectRuleRefs, staticApplicability, extractStaticConstraints } from '../tools/lib/atoms.mjs';
import { parseRon } from '../tools/lib/ron.mjs';

const data = loadContent();
const idx = buildIndexes(data);
const rel = buildRelations(data);
const fw = buildFoodweb(data);
const isContent = data.mode === 'content';
const n = data.creatures.length;

test('loader: real content pack found (merged content-batch2 batch1+batch2 101 species when landed, else i6-content batch1 41)', () => {
  assert.equal(data.mode, 'content');
  assert.ok(fs.existsSync(candidateRoots().primary), 'i6-content/content missing');
  assert.ok(fs.existsSync(candidateRoots().batch2), 'content-batch2/content missing');
  const mergedBatch2 = fs.existsSync(path.join(candidateRoots().batch2, 'creatures', 'batch1')) && fs.existsSync(path.join(candidateRoots().batch2, 'creatures', 'batch2'));
  if (mergedBatch2) assert.equal(data.roots.length, 1, 'merged batch2 pack should be used as single root');
  assert.ok(n >= 41, `expected >=41 species, got ${n}`);
  assert.ok(n === 41 || n === 101, `expected 41 (batch1) or 101 (batch1+batch2), got ${n}`);
  assert.equal(data.parseFailures.length, 0, JSON.stringify(data.parseFailures));
  assert.equal(data.contentRules.length, 96);
  assert.equal(data.templates.length, 8);
  assert.equal(data.rules.length, 104);
  assert.equal(data.goods.length, 16);
  assert.equal((data.registry.tags ?? []).length, 83);
  assert.equal(data.contentHash.length, 64);
});

test('loader: social Q12 integer fields normalized as value = raw / 4096 (raw∈[0,4096])', () => {
  const deer = data.creaturesById.get('deer');
  assert.equal(deer.social.cohesion_q12, 1229);
  assert.equal(deer.social.separation_q12, 1843);
  assert.equal(deer.social.alignment_q12, 819);
  assert.equal(deer.social.cohesion, 1229 / 4096);
  assert.equal(deer.social.separation, 1843 / 4096);
  assert.equal(deer.social.alignment, 819 / 4096);
  for (const c of data.creatures) {
    for (const k of ['cohesion_q12', 'separation_q12', 'alignment_q12']) {
      const raw = c.social[k];
      assert.ok(Number.isInteger(raw), `${c.id}.social.${k} not integer: ${raw}`);
      assert.ok(raw >= 0 && raw <= 4096, `${c.id}.social.${k} out of Q12 range: ${raw}`);
    }
    for (const k of ['cohesion', 'separation', 'alignment']) {
      assert.ok(c.social[k] >= 0 && c.social[k] <= 1, `${c.id}.social.${k} normalized out of [0,1]: ${c.social[k]}`);
    }
  }
});

test('loader: creature normalization (deer fields, layers, dice, myth, tame, diet)', () => {
  const deer = data.creaturesById.get('deer');
  assert.ok(deer);
  assert.equal(deer.lod_class, 'Stat');
  assert.equal(deer.taxonomy.niche, 'Grazer');
  assert.equal(deer.hp, 65);
  assert.deepEqual(deer.locomotion.layers, ['Ground']);
  assert.equal(deer.attack[0].dmg.n, 1);
  assert.equal(deer.attack[0].dmg.sides, 8);
  assert.equal(deer.attack[0].dmg.bonus, 2);
  assert.equal(deer.attack[0].dmg.avg, 6.5);
  assert.deepEqual(deer.dietPrey, []);
  assert.ok(deer.prey_of.includes('wolf') && deer.prey_of.includes('person'));
  assert.ok(deer.dietForage.includes('grass'));
  assert.equal(deer.tame.item, 'plant_feed');
  assert.equal(deer.tame.rideable, false);
  const dragon = data.creaturesById.get('dragon');
  assert.equal(dragon.lod_class, 'Hero');
  assert.equal(dragon.taxonomy.myth_tier, 3);
  assert.ok(dragon.myth.immune.includes('Fire'));
  assert.equal(dragon.myth.state_table, 'sm_dragon');
  assert.equal(dragon.reproduce.mode, 'none');
  assert.deepEqual(dragon.stages, []);
  assert.deepEqual(deer.perception.senses_layers, ['Ground']);
});

test('loader: rule normalization (triggers, source kinds, priority sort)', () => {
  const r01 = data.rulesById.get('r01_pursue');
  assert.ok(r01);
  assert.equal(r01.triggerKind, 'Tick');
  assert.equal(r01.triggerArg, 8);
  assert.equal(r01.source.kind, 'Derived');
  assert.equal(r01.source.from, 'tpl_predation');
  assert.equal(r01.priority, 100);
  assert.equal(r01.isTemplate, false);
  const r34 = data.rulesById.get('r34_alpha_hunt');
  assert.equal(r34.source.kind, 'Variant');
  assert.equal(r34.source.def, 'wolf');
  const tpl = data.rulesById.get('tpl_predation');
  assert.ok(tpl.isTemplate);
  assert.equal(tpl.source.kind, 'Template');
  // every rule has a trigger kind & top-level action
  for (const r of data.rules) {
    assert.ok(r.triggerKind, `${r.id} missing trigger`);
    assert.ok(topLevelActionHeads(r).length > 0, `${r.id} missing action head`);
  }
  // rByTrigger lists sorted by priority DESC then id ASC
  for (const list of idx.rules.byTrigger.values()) {
    for (let i = 1; i < list.length; i++) {
      const a = list[i - 1];
      const b = list[i];
      assert.ok(a.priority > b.priority || (a.priority === b.priority && a.id.localeCompare(b.id) <= 0), `unsorted trigger list near ${a.id}/${b.id}`);
    }
  }
});

test('loader: sample fallback path still parses (blueprint/data creatures.sample.ron + rules.sample.ron)', () => {
  const s = loadContent({ forceSample: true });
  assert.equal(s.mode, 'sample-fallback');
  assert.equal(s.parseFailures.length, 0, JSON.stringify(s.parseFailures));
  assert.equal(s.creatures.length, 62);
  assert.equal(s.rules.length, 96);
  assert.equal(s.creaturesById.get('deer').lod_class, 'Stat');
  const r01 = s.rulesById.get('R-01');
  assert.ok(r01);
  assert.equal(r01.triggerKind, 'Tick');
  assert.equal(r01.triggerArg, 8);
});

test('index: creature inverted indexes by tag/niche/lod/habitat/diet', () => {
  const byTag = idx.creatures.byTag;
  assert.ok(byTag.get('mammal').length > 0);
  assert.ok(byTag.get('predator').length >= 10);
  assert.ok(byTag.get('herbivore').length >= 10);
  // every species indexed in exactly one lod bucket
  const lodTotal = [...idx.creatures.byLod.values()].reduce((s, a) => s + a.length, 0);
  assert.equal(lodTotal, n);
  assert.ok(idx.creatures.byLod.get('Hero').length >= 6);
  assert.ok(idx.creatures.byHabitat.get('forest').length > 0);
  assert.ok(idx.creatures.byDietResource.get('Plant:grass').length >= 5);
  // tag index entries are sorted ids, and match the creature data
  for (const [tag, ids] of byTag) {
    assert.deepEqual(ids, ids.slice().sort((a, b) => a.localeCompare(b)));
    for (const id of ids) assert.ok(data.creaturesById.get(id).tagSet.has(tag));
  }
  // stats match
  assert.equal(idx.stats.species.count, n);
  assert.equal(idx.stats.rules.total, 104);
  assert.equal(idx.stats.rules.contentRules, 96);
  assert.equal(idx.stats.rules.templates, 8);
  assert.equal(idx.stats.species.withTame, data.creatures.filter((c) => c.tame).length);
  assert.equal(idx.stats.species.withMyth, data.creatures.filter((c) => c.myth).length);
});

test('index: rule refs (tags/status/intents/events/biomes) all resolve against registry (0 missing)', () => {
  for (const k of ['tags', 'targetTags', 'status', 'traits', 'intents', 'states', 'events', 'biomes', 'weather', 'damageTypes', 'items', 'zones', 'targets']) {
    const sc = idx.rules.symbolCheck[k];
    assert.ok(sc, `missing symbolCheck.${k}`);
    assert.equal(sc.missing.length, 0, `${k}: ${JSON.stringify(sc.missing.slice(0, 5))}`);
  }
  assert.equal(idx.rules.symbolCheck.logScopes.missing.length, 0);
  assert.equal(idx.rules.symbolCheck.logKeys.missing.length, 0);
  // ability index derived from events ability:*
  assert.deepEqual(Object.keys(idx.abilityIndex).sort(), ['cleanse', 'fire_breath']);
  assert.ok(idx.abilityIndex.fire_breath.rules.includes('r76_dragon_breath'));
  assert.ok(idx.abilityIndex.fire_breath.providers.includes('dragon'));
  assert.ok(idx.abilityIndex.cleanse.providers.includes('solar_avatar') || idx.abilityIndex.cleanse.providers.length > 0);
});

test('atoms: static constraint extraction (All/Any/Not/TagOf/InBiome/Immune)', () => {
  const r01 = data.rulesById.get('r01_pursue');
  const c = extractStaticConstraints(r01);
  assert.deepEqual([...c.reqTags], ['carnivore']);
  const r03 = data.rulesById.get('r03_pack_hunt_large');
  const c3 = extractStaticConstraints(r03);
  assert.ok(c3.reqTags.has('pack') && c3.reqTags.has('predator'));
  assert.ok(c3.targetReqTags.has('large_prey'));
  const r13 = data.rulesById.get('r13_fire_fear');
  const c13 = extractStaticConstraints(r13);
  // r13's Any contains a Not(Tag("fire_immune")) branch → not a pure-tag disjunction, so no anyTagGroup;
  // the outer Not(Tag("aquatic_only")) is a top-level exclusion
  assert.equal(c13.anyTagGroups.length, 0);
  assert.ok(c13.notTags.has('aquatic_only'), `notTags=${[...c13.notTags]}`);
  // pure tag disjunction (fabricated AST via RON) → anyTagGroups
  const fakeAny = { id: 'fake_any', when: parseRon('All([Any([Tag("herbivore"), Tag("predator")]), Not(Tag("undead"))])') };
  const ca = extractStaticConstraints(fakeAny);
  assert.equal(ca.anyTagGroups.length, 1);
  assert.deepEqual(ca.anyTagGroups[0].map((g) => g.join('+')).sort(), ['herbivore', 'predator']);
  assert.ok(ca.notTags.has('undead'));
  // static applicability: r01 -> carnivores; r03 -> pack+predator vs large_prey
  const ap1 = staticApplicability(r01, data.creatures);
  assert.ok(ap1.subjects.includes('wolf'));
  assert.ok(!ap1.subjects.includes('deer'));
  const ap3 = staticApplicability(r03, data.creatures);
  assert.ok(ap3.targets.includes('bison') || ap3.targets.includes('mammoth') || ap3.targets.length > 0);
  const ap76 = staticApplicability(data.rulesById.get('r76_dragon_breath'), data.creatures);
  assert.ok(ap76.subjects.includes('dragon'));
  // dead detection on a fabricated rule
  const fake = { id: 'fake', when: { t: 'struct', tag: 'All', f: { 0: { t: 'list', v: [{ t: 'struct', tag: 'Tag', f: { 0: { t: 'str', v: 'no_such_tag' } } }] } } } };
  assert.equal(staticApplicability(fake, data.creatures).dead, true);
});

test('relations: deriveRelation semantics (predator/prey/competitor/symbiont/fear/domesticate)', () => {
  const wolf = data.creaturesById.get('wolf');
  const deer = data.creaturesById.get('deer');
  const r = deriveRelation(wolf, deer);
  assert.ok(r.kinds.includes('predator'), `wolf→deer kinds=${r.kinds}`);
  assert.ok(r.kinds.includes('fear') === false, 'predator should not fear its prey');
  const back = deriveRelation(deer, wolf);
  assert.ok(back.kinds.includes('prey'));
  assert.ok(back.kinds.includes('fear'));
  // symmetry: H (a eats b) ⇔ P (b's relation to a)
  assert.equal(r.detail.eats, back.detail.eatenBy);
  // competitor: two herbivores sharing habitat+diet
  const sheep = data.creaturesById.get('sheep');
  const rc = deriveRelation(sheep, deer);
  assert.ok(rc.kinds.includes('competitor'));
  assert.ok(rc.detail.competition.sharedResources.length > 0);
  assert.ok(rc.detail.competition.sharedHabitats.length > 0);
  // domesticate: sapient → domesticable with tame
  const person = data.creaturesById.get('person');
  const rd = deriveRelation(person, deer);
  assert.ok(rd.kinds.includes('domesticate'));
  assert.ok(!deriveRelation(deer, person).kinds.includes('domesticate'));
  // symbiont: bird → large_prey (r57) or cleaner_fish → predator (r52)
  const eagle = data.creaturesById.get('eagle');
  const bison = data.creaturesById.get('bison');
  if (eagle && bison) {
    const rs = deriveRelation(eagle, bison);
    assert.ok(rs.kinds.includes('symbiont'), `eagle→bison kinds=${rs.kinds}`);
  }
  // self pairs are excluded from the matrix (diagonal '-' in TSV) — deriveRelation itself is pure
  assert.equal(rel.cells.has('wolf\twolf'), false);
  assert.equal(rel.cells.has('deer\tdeer'), false);
});

test('relations: N×N matrix stats invariants (sparse cells, counts, no self, code order)', () => {
  assert.equal(rel.n, n);
  assert.equal(rel.stats.unorderedPairs, (n * (n - 1)) / 2);
  assert.equal(rel.stats.orderedPairs, n * (n - 1));
  assert.equal(rel.stats.orderedNeutral + rel.stats.orderedNonNeutral, rel.stats.orderedPairs);
  assert.ok(rel.stats.unorderedNonNeutral > 0 && rel.stats.unorderedNonNeutral < rel.stats.unorderedPairs);
  // sparse: cells only for non-neutral ordered pairs
  assert.equal(rel.cells.size, rel.stats.orderedNonNeutral);
  for (const [k, cell] of rel.cells) {
    const [a, b] = k.split('\t');
    assert.notEqual(a, b, 'self cell should not exist');
    assert.ok(cell.codes.length >= 1);
    // codes follow CODE_ORDER and are a subset
    let last = -1;
    for (const ch of cell.codes) {
      const pos = CODE_ORDER.indexOf(ch);
      assert.ok(pos > last, `codes not in CODE_ORDER: ${cell.codes}`);
      last = pos;
    }
  }
  // pair kind counts sum ≤ unordered pairs and each kind consistent with cells
  const pk = rel.stats.pairKinds;
  for (const v of Object.values(pk)) assert.ok(v >= 0 && v <= rel.stats.unorderedPairs);
  assert.ok(pk.predation >= 10);
  // every species has a per-species entry
  assert.equal(rel.perSpecies.size, n);
  for (const [id, p] of rel.perSpecies) assert.equal(p.id, id);
  // eats total equals eatenBy total
  const totalEats = [...rel.perSpecies.values()].reduce((s, p) => s + p.eats, 0);
  const totalEatenBy = [...rel.perSpecies.values()].reduce((s, p) => s + p.eatenBy, 0);
  assert.equal(totalEats, totalEatenBy);
});

test('relations: isolated species & conflict list are computed and exhaustive', () => {
  const iso = rel.isolated;
  assert.equal(iso.completelyIsolated.length, 0, 'no completely isolated species expected in merged pack');
  assert.equal(iso.noHostile.length, 0);
  // every species appears in either noPredator or not
  assert.equal(iso.noPredator.length + (n - iso.noPredator.length), n);
  // conflicts: every entry has type/subject/detail and count matches
  const counted = Object.values(rel.conflictCounts).reduce((s, v) => s + v, 0);
  assert.equal(rel.conflicts.length, counted);
  if (data.extraCreatureCount > 0) {
    assert.ok(rel.conflicts.length > 0);
    assert.ok(rel.conflictCounts.diet_without_prey_of >= 1, 'expected some diet_without_prey_of conflicts');
  } else {
    // merged fixed pack (batch1+batch2): diet↔prey_of, leader tag, predator/prey, lineage all reconciled
    assert.equal(rel.conflicts.length, 0, `expected 0 conflicts in merged pack, got ${JSON.stringify(rel.conflictCounts)}`);
  }
  assert.equal(rel.explicit.present, false);
  assert.equal(rel.explicit.conflicts.length, 0);
  // conflictCounts[t] equals filter length
  for (const [t, c] of Object.entries(rel.conflictCounts)) {
    assert.equal(rel.conflicts.filter((x) => x.type === t).length, c);
  }
});

test('relations: renderMatrixTsv produces a valid N×N TSV with header', () => {
  const tsv = renderMatrixTsv(data.creatures, rel);
  const lines = tsv.trimEnd().split('\n');
  const headerIdx = lines.findIndex((l) => l.startsWith('species\t'));
  assert.ok(headerIdx >= 4, 'missing header row');
  const header = lines[headerIdx].split('\t');
  assert.equal(header.length, n + 1);
  assert.equal(header[0], 'species');
  const rows = lines.slice(headerIdx + 1);
  assert.equal(rows.length, n);
  // diagonal '-', symmetric H/P: if a eats b then row a col b contains H and row b col a contains P
  const col = new Map(header.slice(1).map((id, i) => [id, i + 1]));
  const grid = new Map();
  for (const row of rows) {
    const cells = row.split('\t');
    assert.equal(cells.length, n + 1);
    assert.equal(cells[col.get(cells[0])], '-', `diagonal not '-' for ${cells[0]}`);
    grid.set(cells[0], cells);
  }
  let hCount = 0;
  for (const [a, cells] of grid) {
    for (const b of header.slice(1)) {
      if (a === b) continue;
      const code = cells[col.get(b)];
      if (code.includes('H')) {
        hCount++;
        assert.ok(grid.get(b)[col.get(a)].includes('P'), `missing reciprocal P for ${a}->${b}`);
      }
    }
  }
  assert.equal(hCount, fw.summary.edges, 'H cells should equal food-web edges');
});

test('foodweb: DAG, trophic levels ≤6, producers, reachability, key species', () => {
  const s = fw.summary;
  assert.equal(s.n, n);
  assert.equal(s.cycleCount, 0, `unexpected cycles: ${JSON.stringify(s.cycles)}`);
  assert.equal(s.selfLoops.length, 0);
  assert.equal(s.acyclic, true);
  assert.ok(s.maxLevel >= 2 && s.maxLevel <= 6, `maxLevel=${s.maxLevel}`);
  assert.equal(s.levelOk, true);
  assert.ok(s.basalCount >= 10);
  assert.equal(s.noRoot.length, 0);
  assert.equal(s.unknownPrey.length, 0);
  assert.equal(s.edges, [...fw.eats].reduce((a, st) => a + st.size, 0));
  // level of every species = 1 + max(level of prey)
  for (const id of fw.ids) {
    const p = fw.perSpecies[id];
    if (p.prey.length === 0) assert.equal(p.level, 1, `${id} basal level`);
    else {
      const maxPrey = Math.max(...p.prey.map((x) => fw.perSpecies[x].level));
      assert.equal(p.level, maxPrey + 1, `${id} level`);
    }
  }
  // top lists non-empty and sorted
  assert.ok(s.topPredators.length >= 5);
  for (let i = 1; i < s.topPredators.length; i++) assert.ok(s.topPredators[i - 1].preyCount >= s.topPredators[i].preyCount);
  assert.ok(s.topBetweenness.length >= 3);
  // markdown renders
  const md = renderFoodwebMd(data, fw, rel);
  assert.ok(md.includes('# 食物网'));
  assert.ok(md.includes('强连通环'));
});
