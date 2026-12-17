// relations.mjs — 生物关系推导、N×N 稀疏矩阵、统计、孤立点、推导↔显式冲突
// 语义依据：20 章 §4.1「交互类语义、载体与存储键」/ §4.2「推导 vs 显式」/ §4.3 对称性校验。
//
// 关系类型（有序对 a→b，a 为主体）：
//   predator  H : a 捕食 b —— diet 含 Prey(b) 或 diet 标签化 PreyTag 命中 b.tags，或显式 b.prey_of 含 a（冲突另行标记）
//   prey      P : a 是 b 的猎物（H 的逆）
//   competitor C : 共享至少 1 个食物资源 且 共享至少 1 个生境，且二者非直接捕食关系（20 章：同资源/同域候选）
//   symbiont  S : 共生（双向）；按规则 r52（cleaner_fish→predator）、r57（bird→large_prey）推导
//   parasite  K : a 是 b 的寄生者（a 带 parasite，b 带 host；r53/r54）
//   host      O : a 是 b 的宿主（a 带 host，b 带 parasite；K 的逆）
//   fear      F : a 惧怕 b —— r02/r17/r18/r22/r75/r15 的 tag 条件（prey→predator、herd/large_prey→predator、herbivore→mythic、giant→swarm+venomous）
//   territorial T : 双方均 territorial 且共享生境（r29 领地冲突）
//   domesticate D : a 可驯化 b（a 带 sapient，b 有 tame 字段；20 章 Domesticate 单向且 B 有 tame）
//   neutral   . : 以上皆无
//
// 说明：当前 content/batch1 的 CreatureDef schema 没有显式 `relations` 字段（D-04 删 art/recolor，未含 relations）；
// 本模块对显式 relations 预留解析/对比；显式 `prey_of` 与 diet 的互推是当前唯一的“显式 vs 推导”通道。

export const REL_CODE = {
  predator: 'H',
  prey: 'P',
  competitor: 'C',
  symbiont: 'S',
  parasite: 'K',
  host: 'O',
  fear: 'F',
  territorial: 'T',
  domesticate: 'D',
};
export const CODE_ORDER = ['H', 'P', 'C', 'S', 'K', 'O', 'F', 'T', 'D'];

function resourcesOf(c) {
  const s = new Set();
  for (const f of c.dietForage) s.add(`Plant:${f}`);
  for (const u of c.dietUnits) s.add(`unit:${u}`);
  for (const p of c.dietPrey) s.add(`Prey:${p}`);
  for (const p of c.dietPreyTags) s.add(`PreyTag:${p}`);
  return s;
}

function eats(a, b) {
  if (a.dietPrey.includes(b.id)) return { eats: true, via: 'diet' };
  if (a.dietPreyTags.some((t) => b.tagSet.has(t))) return { eats: true, via: 'diet_tag' };
  if (b.prey_of.includes(a.id)) return { eats: true, via: 'prey_of' };
  return { eats: false, via: null };
}

function cleaner(a, b) {
  // r52: Tag("cleaner_fish") & TagOf(Other,"predator")；r57: Tag("bird") & TagOf(Other,"large_prey")
  if (a.tagSet.has('cleaner_fish') && b.tagSet.has('predator')) return 'r52_cleaner_fish';
  if (a.tagSet.has('bird') && b.tagSet.has('large_prey')) return 'r57_cleaner_bird';
  return null;
}

function fears(a, b) {
  // 规则静态 tag 条件（r02/r17/r18/r22/r90 等）：
  if (a.tagSet.has('prey') && b.tagSet.has('predator')) return 'r02_prey_predator';
  if ((a.tagSet.has('herd') || a.tagSet.has('large_prey')) && b.tagSet.has('predator')) return 'r17_r18_r22_herd_predator';
  if (a.tagSet.has('herbivore') && b.tagSet.has('mythic')) return 'r75_mythic_lowfly';
  if (a.tagSet.has('giant') && b.tagSet.has('swarm') && b.tagSet.has('venomous')) return 'r15_giant_fears_swarm';
  return null;
}

/**
 * Directed relation from a to b.
 * @param {any} a creature
 * @param {any} b creature
 * @param {{aRes?:Set, bRes?:Set}} [cache]
 */
export function deriveRelation(a, b, cache) {
  const resA = cache?.aRes ?? resourcesOf(a);
  const resB = cache?.bRes ?? resourcesOf(b);
  const eAB = eats(a, b);
  const eBA = eats(b, a);
  const habA = new Set(a.habitat);
  const sharedHabitats = b.habitat.filter((h) => habA.has(h));
  const sharedResources = [];
  for (const r of resA) if (resB.has(r)) sharedResources.push(r);
  const comp = sharedResources.length >= 1 && sharedHabitats.length >= 1 && !eAB.eats && !eBA.eats;

  const cleanAB = cleaner(a, b);
  const cleanBA = cleaner(b, a);
  const symbiosis = !!(cleanAB || cleanBA);
  const parasite = a.tagSet.has('parasite') && b.tagSet.has('host');
  const host = a.tagSet.has('host') && b.tagSet.has('parasite');
  const fear = fears(a, b);
  const territorial =
    a.tagSet.has('territorial') && b.tagSet.has('territorial') && a.id !== b.id && sharedHabitats.length >= 1;
  const domesticate = a.tagSet.has('sapient') && !!b.tame && b.tagSet.has('domesticable');

  const kinds = [];
  if (eAB.eats) kinds.push('predator');
  if (eBA.eats) kinds.push('prey');
  if (comp) kinds.push('competitor');
  if (symbiosis) kinds.push('symbiont');
  if (parasite) kinds.push('parasite');
  if (host) kinds.push('host');
  if (fear) kinds.push('fear');
  if (territorial) kinds.push('territorial');
  if (domesticate) kinds.push('domesticate');

  return {
    a: a.id,
    b: b.id,
    kinds,
    neutral: kinds.length === 0,
    detail: {
      eats: eAB.eats,
      eatsVia: eAB.via,
      eatenBy: eBA.eats,
      eatenByVia: eBA.via,
      competition: comp
        ? { sharedResources, sharedHabitats, resourceJaccard: sharedResources.length / (resA.size + resB.size - sharedResources.length) }
        : null,
      symbiosis: symbiosis ? { cleanerAtoB: cleanAB, cleanerBtoA: cleanBA } : null,
      parasite,
      host,
      fearVia: fear,
      territorial,
      domesticate,
    },
  };
}

function emptyPerSpecies(id) {
  return {
    id,
    eats: 0, // out-degree predation (prey species count)
    eatenBy: 0, // in-degree predation (predator species count)
    competitors: 0,
    symbionts: 0,
    parasites: 0,
    hosts: 0,
    fears: 0,
    fearedBy: 0,
    territorialWith: 0,
    domesticates: 0,
    domesticatedBy: 0,
    nonNeutralPartners: 0,
  };
}

/**
 * Build full relation analysis for a pack.
 * @param {{creatures:any[], creaturesById:Map<string,any>}} data
 */
export function buildRelations(data) {
  const creatures = data.creatures;
  const n = creatures.length;
  const resCache = new Map(creatures.map((c) => [c.id, resourcesOf(c)]));
  const cells = new Map(); // "a\tb" → {codes, kinds, detail}
  const perSpecies = new Map(creatures.map((c) => [c.id, emptyPerSpecies(c.id)]));
  const pairKinds = {
    predation: 0,
    competition: 0,
    symbiosis: 0,
    parasitism: 0,
    fear: 0,
    territorial: 0,
    domesticate: 0,
  };
  let orderedPairs = 0;
  let orderedNonNeutral = 0;
  let unorderedPairs = 0;
  let unorderedNonNeutral = 0;
  let multiKindPairs = 0;
  const kindPairCounts = {};

  for (let i = 0; i < n; i++) {
    for (let j = i + 1; j < n; j++) {
      const a = creatures[i];
      const b = creatures[j];
      unorderedPairs++;
      const ab = deriveRelation(a, b, { aRes: resCache.get(a.id), bRes: resCache.get(b.id) });
      const ba = deriveRelation(b, a, { aRes: resCache.get(b.id), bRes: resCache.get(a.id) });
      const codesAB = CODE_ORDER.filter((code) => ab.kinds.some((k) => REL_CODE[k] === code)).join('');
      const codesBA = CODE_ORDER.filter((code) => ba.kinds.some((k) => REL_CODE[k] === code)).join('');
      orderedPairs += 2;
      if (codesAB) {
        cells.set(`${a.id}\t${b.id}`, { codes: codesAB, kinds: ab.kinds, detail: ab.detail });
        orderedNonNeutral++;
      } else orderedPairs += 0;
      if (codesBA) {
        cells.set(`${b.id}\t${a.id}`, { codes: codesBA, kinds: ba.kinds, detail: ba.detail });
        orderedNonNeutral++;
      }

      // unordered pair-level classification
      const pairKindsSet = new Set();
      if (ab.detail.eats || ab.detail.eatenBy) pairKindsSet.add('predation');
      if (ab.kinds.includes('competitor')) pairKindsSet.add('competition');
      if (ab.kinds.includes('symbiont')) pairKindsSet.add('symbiosis');
      if (ab.kinds.includes('parasite') || ab.kinds.includes('host')) pairKindsSet.add('parasitism');
      if (ab.kinds.includes('fear') || ba.kinds.includes('fear')) pairKindsSet.add('fear');
      if (ab.kinds.includes('territorial')) pairKindsSet.add('territorial');
      if (ab.kinds.includes('domesticate') || ba.kinds.includes('domesticate')) pairKindsSet.add('domesticate');
      if (pairKindsSet.size > 0) {
        unorderedNonNeutral++;
        for (const k of pairKindsSet) pairKinds[k]++;
        if (pairKindsSet.size > 1) multiKindPairs++;
        const key = [...pairKindsSet].sort().join('+');
        kindPairCounts[key] = (kindPairCounts[key] ?? 0) + 1;
      }

      // per-species (unordered contributions)
      const pa = perSpecies.get(a.id);
      const pb = perSpecies.get(b.id);
      if (ab.detail.eats) {
        pa.eats++;
        pb.eatenBy++;
      }
      if (ab.detail.eatenBy) {
        pa.eatenBy++;
        pb.eats++;
      }
      if (ab.kinds.includes('competitor')) {
        pa.competitors++;
        pb.competitors++;
      }
      if (ab.kinds.includes('symbiont')) {
        pa.symbionts++;
        pb.symbionts++;
      }
      if (ab.kinds.includes('parasite')) {
        pa.parasites++;
        pb.hosts++;
      }
      if (ab.kinds.includes('host')) {
        pa.hosts++;
        pb.parasites++;
      }
      if (ab.kinds.includes('fear')) pa.fears++;
      if (ba.kinds.includes('fear')) pa.fearedBy++;
      if (ab.kinds.includes('fear')) pb.fearedBy++;
      if (ba.kinds.includes('fear')) pb.fears++;
      if (ab.kinds.includes('territorial')) {
        pa.territorialWith++;
        pb.territorialWith++;
      }
      if (ab.kinds.includes('domesticate')) {
        pa.domesticates++;
        pb.domesticatedBy++;
      }
      if (ba.kinds.includes('domesticate')) {
        pb.domesticates++;
        pa.domesticatedBy++;
      }
      if (pairKindsSet.size > 0) {
        pa.nonNeutralPartners++;
        pb.nonNeutralPartners++;
      }
    }
  }

  // ── isolated / anomaly species ──
  const isolated = {
    noPredator: [],
    noPrey: [],
    noHostile: [],
    completelyIsolated: [],
    noAnimalPrey: [],
    emptyDiet: [],
  };
  for (const c of creatures) {
    const p = perSpecies.get(c.id);
    if (p.eatenBy === 0) isolated.noPredator.push(c.id);
    if (p.eats === 0) isolated.noPrey.push(c.id);
    const hostile = p.eats + p.eatenBy + p.competitors + p.fears + p.fearedBy + p.territorialWith;
    if (hostile === 0) isolated.noHostile.push(c.id);
    if (p.nonNeutralPartners === 0) isolated.completelyIsolated.push(c.id);
    if (c.dietPrey.length + c.dietPreyTags.length === 0) isolated.noAnimalPrey.push(c.id);
    if (c.diet.length === 0) isolated.emptyDiet.push(c.id);
  }

  // ── conflicts: diet ↔ prey_of, explicit relations, rule-derived vs data ──
  const conflicts = [];
  const ids = new Set(creatures.map((c) => c.id));
  const push = (type, subject, detail) => conflicts.push({ type, subject, detail });

  // 1) diet ↔ prey_of 互推
  for (const c of creatures) {
    for (const prey of c.dietPrey) {
      if (prey === c.id) {
        push('self_predation', c.id, `${c.id}.diet 含 Prey(${c.id})`);
        continue;
      }
      const target = data.creaturesById.get(prey);
      if (!target) {
        push('diet_prey_unknown', c.id, `Prey("${prey}") 不是已定义物种`);
        continue;
      }
      if (!target.prey_of.includes(c.id)) {
        push('diet_without_prey_of', c.id, `${c.id} 吃 ${prey}，但 ${prey}.prey_of 不含 ${c.id}`);
      }
    }
    for (const tag of c.dietPreyTags) {
      if (!creatures.some((o) => o.tagSet.has(tag))) {
        push('diet_prey_tag_unknown', c.id, `Prey("${tag}") 作为标签简写无任何物种带 tag "${tag}"`);
      }
    }
    for (const p of c.prey_of) {
      if (p === c.id) {
        push('self_prey_of', c.id, `${c.id}.prey_of 含自身`);
        continue;
      }
      const pred = data.creaturesById.get(p);
      if (!pred) {
        push('prey_of_unknown', c.id, `prey_of 引用未定义物种 ${p}`);
        continue;
      }
      const predEats = pred.dietPrey.includes(c.id) || pred.dietPreyTags.some((t) => c.tagSet.has(t));
      if (!predEats) {
        push('prey_of_without_diet', c.id, `${c.id}.prey_of 含 ${p}，但 ${p}.diet 无 Prey(${c.id})`);
      }
    }
  }

  // 2) tag ↔ 数据 冲突（规则静态条件依赖的 tag）
  const eatenIds = new Set();
  for (const c of creatures) for (const p of c.dietPrey) eatenIds.add(p);
  const preyOfIds = new Set();
  for (const c of creatures) for (const p of c.prey_of) preyOfIds.add(p);
  for (const c of creatures) {
    const isPreyTagged = c.tagSet.has('prey');
    const hasPredator = eatenIds.has(c.id) || preyOfIds.has(c.id);
    if (isPreyTagged && !hasPredator) {
      push('prey_tag_no_predator', c.id, `带 tag "prey" 但无任何物种以 Prey(${c.id}) 捕食它`);
    }
    if ((c.tagSet.has('predator') || c.tagSet.has('carnivore')) && c.dietPrey.length + c.dietPreyTags.length === 0) {
      push('predator_no_prey', c.id, `带 predator/carnivore 但 diet 无任何 Prey`);
    }
    if (c.tagSet.has('large_prey') && !hasPredator) {
      push('large_prey_unused', c.id, `带 tag "large_prey"（r03/r17/r90 目标）但无物种捕食它`);
    }
    if (c.social.leader === true && !c.tagSet.has('leader')) {
      push('leader_field_vs_tag', c.id, `social.leader=true 但 tags 无 "leader"（r21/r27/r34 用 Tag("leader")）`);
    }
    if (c.tagSet.has('prey') && c.tagSet.has('predator')) {
      push('prey_and_predator_tag', c.id, `同时带 prey 与 predator（狼/熊等：r02 会令其见捕食者即逃）`);
    }
  }

  // 3) 显式 relations 字段（schema 当前无；若有则对比）
  const speciesWithRelations = creatures.filter((c) => Array.isArray(c.relations) && c.relations.length > 0);
  const explicit = {
    present: speciesWithRelations.length > 0,
    speciesWithRelations: speciesWithRelations.map((c) => c.id),
    entries: speciesWithRelations.reduce((s, c) => s + c.relations.length, 0),
    conflicts: [],
    gaps: [],
    note:
      speciesWithRelations.length === 0
        ? '当前内容包 CreatureDef 无显式 relations 字段（0 条显式行）；关系全部由 diet/prey_of/tags/规则条件推导。20 章 §4.2「relations 只写例外与加强、显式优先、推导与显式不一致 → error」暂无可校验对象。'
        : '存在显式 relations；与推导逐条对比见 conflicts/gaps。',
  };
  const KIND_ALIASES = {
    Hunt: 'predator',
    Predation: 'predator',
    predator: 'predator',
    Prey: 'prey',
    Fear: 'fear',
    Symbiosis: 'symbiont',
    Parasite: 'parasite',
    Host: 'host',
    Territory: 'territorial',
    Domesticate: 'domesticate',
  };
  for (const c of speciesWithRelations) {
    for (const rel of c.relations) {
      const kind = KIND_ALIASES[rel.kind] ?? rel.kind;
      const target = data.creaturesById.get(rel.target);
      if (!target) {
        explicit.conflicts.push({ species: c.id, kind: rel.kind, target: rel.target, issue: 'target_unknown' });
        continue;
      }
      const d = deriveRelation(c, target, { aRes: resCache.get(c.id), bRes: resCache.get(target.id) });
      if (kind && !d.kinds.includes(kind)) {
        explicit.conflicts.push({ species: c.id, kind: rel.kind, target: rel.target, issue: `explicit_${kind}_not_derived` });
      }
    }
    for (const k of Object.keys(KIND_ALIASES)) {
      // gap 仅在显式表非空时统计：推导有、显式未写（由调用方按需展示，避免噪声）
    }
  }

  // ── summary stats ──
  const stats = {
    n,
    orderedPairs,
    orderedNonNeutral,
    orderedNeutral: orderedPairs - orderedNonNeutral,
    orderedNonNeutralRatio: orderedPairs ? orderedNonNeutral / orderedPairs : 0,
    sparseEntries: cells.size,
    unorderedPairs,
    unorderedNonNeutral,
    unorderedNeutral: unorderedPairs - unorderedNonNeutral,
    unorderedNonNeutralRatio: unorderedPairs ? unorderedNonNeutral / unorderedPairs : 0,
    multiKindPairs,
    pairKinds,
    kindPairCounts: Object.fromEntries(Object.entries(kindPairCounts).sort((a, b) => b[1] - a[1])),
    isolatedCounts: Object.fromEntries(Object.entries(isolated).map(([k, v]) => [k, v.length])),
  };

  return {
    n,
    cells,
    perSpecies,
    stats,
    isolated,
    conflicts,
    conflictCounts: (() => {
      const m = {};
      for (const c of conflicts) m[c.type] = (m[c.type] ?? 0) + 1;
      return m;
    })(),
    explicit,
    deriveRelation: (a, b) => deriveRelation(a, b, { aRes: resCache.get(a.id), bRes: resCache.get(b.id) }),
  };
}

/** Encode relation cell codes for a→b from a relation result. */
export function cellCodes(rel, aId, bId) {
  return rel.cells.get(`${aId}\t${bId}`)?.codes ?? '.';
}

/** Render N×N sparse matrix as TSV (long header comment + matrix). */
export function renderMatrixTsv(creatures, rel) {
  const ids = creatures.map((c) => c.id);
  const lines = [];
  lines.push('# creature-interaction-lab relation_matrix.tsv');
  lines.push(`# n=${ids.length} unordered_pairs=${rel.stats.unorderedPairs} non_neutral_unordered=${rel.stats.unorderedNonNeutral} ordered_non_neutral=${rel.stats.orderedNonNeutral}`);
  lines.push('# codes: H=a eats b | P=a is prey of b | C=competitor | S=symbiosis | K=a parasite of b | O=a host of b | F=a fears b | T=territorial | D=a domesticates b | .=neutral');
  lines.push('# rows = subject a, columns = target b; multiple codes concatenated in order H P C S K O F T D');
  lines.push(['species', ...ids].join('\t'));
  for (const a of ids) {
    const row = [a];
    for (const b of ids) {
      row.push(a === b ? '-' : cellCodes(rel, a, b));
    }
    lines.push(row.join('\t'));
  }
  return lines.join('\n') + '\n';
}
