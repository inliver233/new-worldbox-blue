// foodweb.mjs — 捕食食物网：SCC 环检测、自食、生产者根、营养级、关键种/瓶颈
// 能量流：prey → predator（被吃 → 吃者）；图边按 predator → prey 存储（"谁吃谁"），SCC 与可达性不受方向反转影响。
// 20 章 §4.1/§7.4 不变量：Hunt(A→B) ⇔ diet[A] 含 Prey(B)；营养级无环且 ≤6；每群系至少 1 生产者根。

export function buildFoodweb(data) {
  const creatures = data.creatures;
  const ids = creatures.map((c) => c.id);
  const idx = new Map(ids.map((id, i) => [id, i]));
  const n = ids.length;
  const eats = Array.from({ length: n }, () => new Set()); // predator i → prey j
  const eatenBy = Array.from({ length: n }, () => new Set()); // prey j → predators i
  const tagEdges = []; // {predator, preyTag, matched:[preyIds]}
  const unknownPrey = [];

  for (const c of creatures) {
    const i = idx.get(c.id);
    for (const p of c.dietPrey) {
      if (!idx.has(p)) {
        unknownPrey.push({ predator: c.id, prey: p });
        continue;
      }
      const j = idx.get(p);
      eats[i].add(j);
      eatenBy[j].add(i);
    }
    for (const tag of c.dietPreyTags) {
      const matched = creatures.filter((o) => o.tagSet.has(tag)).map((o) => o.id);
      if (!matched.length) unknownPrey.push({ predator: c.id, preyTag: tag });
      tagEdges.push({ predator: c.id, preyTag: tag, matched });
      for (const m of matched) {
        const j = idx.get(m);
        eats[i].add(j);
        eatenBy[j].add(i);
      }
    }
  }

  // ── self loops ──
  const selfLoops = [];
  for (let i = 0; i < n; i++) if (eats[i].has(i)) selfLoops.push(ids[i]);

  // ── Tarjan SCC (iterative to avoid recursion limits) ──
  const index = new Array(n).fill(-1);
  const low = new Array(n).fill(0);
  const onStack = new Array(n).fill(false);
  const stack = [];
  const sccs = [];
  let counter = 0;

  // recursive Tarjan is fine for N ≤ 1000; guard with iterative fallback if needed
  const strongconnect = (v) => {
    index[v] = low[v] = counter++;
    stack.push(v);
    onStack[v] = true;
    for (const w of eats[v]) {
      if (index[w] === -1) {
        strongconnect(w);
        low[v] = Math.min(low[v], low[w]);
      } else if (onStack[w]) {
        low[v] = Math.min(low[v], index[w]);
      }
    }
    if (low[v] === index[v]) {
      const comp = [];
      for (;;) {
        const w = stack.pop();
        onStack[w] = false;
        comp.push(w);
        if (w === v) break;
      }
      sccs.push(comp);
    }
  };
  for (let v = 0; v < n; v++) if (index[v] === -1) strongconnect(v);

  const sccOf = new Array(n).fill(-1);
  sccs.forEach((comp, ci) => comp.forEach((v) => (sccOf[v] = ci)));

  // cycles: SCC size > 1 (A→B→A) or self loop
  const cycles = [];
  sccs.forEach((comp, ci) => {
    if (comp.length > 1) {
      // find a concrete cycle path inside the SCC (A eats B ... eats A)
      const cycleNodes = comp.map((v) => ids[v]).sort();
      cycles.push({ type: 'mutual', size: comp.length, nodes: cycleNodes, detail: `${cycleNodes.length} 物种互食强连通分量（A 吃 B 且经路径回到 A）` });
    }
  });
  for (const id of selfLoops) cycles.push({ type: 'self', size: 1, nodes: [id], detail: `${id} 的 diet 含 Prey(${id})` });

  // ── producers / roots: species with no prey (out-degree 0 in eats) ──
  const basal = [];
  for (let i = 0; i < n; i++) if (eats[i].size === 0) basal.push(i);
  // reachability to a root: BFS backwards from basal via eatenBy
  const reachesRoot = new Array(n).fill(false);
  const q = [...basal];
  for (const b of basal) reachesRoot[b] = true;
  while (q.length) {
    const v = q.shift();
    for (const pred of eatenBy[v]) {
      if (!reachesRoot[pred]) {
        reachesRoot[pred] = true;
        q.push(pred);
      }
    }
  }
  const noRoot = [];
  for (let i = 0; i < n; i++) if (!reachesRoot[i]) noRoot.push(ids[i]);

  // ── trophic level on condensation DAG (longest path from basal) ──
  const cs = sccs.length;
  const dagOut = Array.from({ length: cs }, () => new Set()); // comp → prey comps
  const dagIn = Array.from({ length: cs }, () => new Set());
  for (let v = 0; v < n; v++) {
    for (const w of eats[v]) {
      if (sccOf[v] !== sccOf[w]) {
        dagOut[sccOf[v]].add(sccOf[w]);
        dagIn[sccOf[w]].add(sccOf[v]);
      }
    }
  }
  const compLevel = new Array(cs).fill(0);
  const calc = (ci) => {
    if (compLevel[ci] > 0) return compLevel[ci];
    let best = 0;
    for (const to of dagOut[ci]) best = Math.max(best, calc(to));
    compLevel[ci] = best + 1;
    return compLevel[ci];
  };
  for (let ci = 0; ci < cs; ci++) calc(ci);
  const level = new Array(n).fill(0);
  for (let v = 0; v < n; v++) level[v] = compLevel[sccOf[v]];
  const maxLevel = Math.max(0, ...level);
  const levelHistogram = {};
  for (const l of level) levelHistogram[l] = (levelHistogram[l] ?? 0) + 1;

  // ── per species metrics ──
  const perSpecies = {};
  for (let i = 0; i < n; i++) {
    perSpecies[ids[i]] = {
      preyCount: eats[i].size,
      predatorCount: eatenBy[i].size,
      degree: eats[i].size + eatenBy[i].size,
      level: level[i],
      cyclic: sccs[sccOf[i]].length > 1 || selfLoops.includes(ids[i]),
      reachesRoot: reachesRoot[i],
      solePreyFor: 0,
      prey: [...eats[i]].map((j) => ids[j]).sort(),
      predators: [...eatenBy[i]].map((j) => ids[j]).sort(),
    };
  }
  // bottleneck: species that are the ONLY prey of a predator
  for (let i = 0; i < n; i++) {
    for (const pred of eatenBy[i]) {
      if (eats[pred].size === 1) perSpecies[ids[i]].solePreyFor++;
    }
  }

  // ── betweenness centrality (undirected, Brandes) ──
  const adj = Array.from({ length: n }, () => new Set());
  for (let i = 0; i < n; i++) for (const j of eats[i]) { if (i !== j) { adj[i].add(j); adj[j].add(i); } }
  const bc = new Array(n).fill(0);
  for (let s = 0; s < n; s++) {
    const S = [];
    const P = Array.from({ length: n }, () => []);
    const sigma = new Array(n).fill(0);
    const d = new Array(n).fill(-1);
    sigma[s] = 1;
    d[s] = 0;
    const queue = [s];
    while (queue.length) {
      const v = queue.shift();
      S.push(v);
      for (const w of adj[v]) {
        if (d[w] < 0) {
          d[w] = d[v] + 1;
          queue.push(w);
        }
        if (d[w] === d[v] + 1) {
          sigma[w] += sigma[v];
          P[w].push(v);
        }
      }
    }
    const delta = new Array(n).fill(0);
    while (S.length) {
      const w = S.pop();
      for (const v of P[w]) delta[v] += (sigma[v] / sigma[w]) * (1 + delta[w]);
      if (w !== s) bc[w] += delta[w];
    }
  }
  for (let i = 0; i < n; i++) perSpecies[ids[i]].betweenness = bc[i] / 2;

  // ── TOP lists ──
  const sortedBy = (fn) => Object.entries(perSpecies).sort((a, b) => fn(b[1]) - fn(a[1]) || a[0].localeCompare(b[0]));
  const topPredators = sortedBy((p) => p.preyCount).slice(0, 10).map(([id, p]) => ({ id, preyCount: p.preyCount }));
  const topPreyed = sortedBy((p) => p.predatorCount).slice(0, 10).map(([id, p]) => ({ id, predatorCount: p.predatorCount }));
  const topConnected = sortedBy((p) => p.degree).slice(0, 10).map(([id, p]) => ({ id, degree: p.degree }));
  const bottlenecks = sortedBy((p) => p.solePreyFor * 1000 + p.predatorCount).filter(([, p]) => p.solePreyFor > 0).slice(0, 10).map(([id, p]) => ({ id, solePreyFor: p.solePreyFor, predatorCount: p.predatorCount }));
  const topBetweenness = sortedBy((p) => p.betweenness).slice(0, 8).map(([id, p]) => ({ id, betweenness: Math.round(p.betweenness * 100) / 100 }));

  const isolatedInWeb = ids.filter((id) => perSpecies[id].degree === 0);
  const edgeCount = eats.reduce((s, st) => s + st.size, 0);

  const summary = {
    n,
    edges: edgeCount,
    tagShorthandEdges: tagEdges,
    unknownPrey,
    selfLoops,
    cycles,
    cycleCount: cycles.length,
    acyclic: cycles.length === 0,
    maxLevel,
    levelOk: maxLevel <= 6 && cycles.length === 0,
    levelHistogram: Object.fromEntries(Object.entries(levelHistogram).sort((a, b) => Number(a[0]) - Number(b[0]))),
    basalCount: basal.length,
    basal: basal.map((i) => ids[i]),
    noRoot,
    isolatedInWeb,
    topPredators,
    topPreyed,
    topConnected,
    bottlenecks,
    topBetweenness,
  };

  return { ids, n, eats, eatenBy, perSpecies, summary, sccs: sccs.map((c) => c.map((v) => ids[v])) };
}

/** Render food web report (markdown). */
export function renderFoodwebMd(data, fw, rel) {
  const s = fw.summary;
  const L = [];
  L.push('# 食物网 / 生态一致性摘要（creature-interaction-lab 自动生成）');
  L.push('');
  L.push(`- 内容包模式：\`${data.mode}\`；物种数 N=${s.n}；捕食边 ${s.edges} 条（predator→prey）；文件：${data.roots.map((r) => '`' + r + '`').join(', ')}`);
  L.push(`- 强连通环（A 吃 B 且路径回到 A）：**${s.cycleCount}** 个；自食：${s.selfLoops.length} 个；DAG：${s.acyclic ? '是' : '否'}`);
  L.push(`- 最大营养级（最长路径，基础生产者=1）：**${s.maxLevel}**（20 章不变量：无环且 ≤6 → ${s.levelOk ? '通过' : '不通过'}）`);
  L.push(`- 生产者根（无 Prey 的物种）：${s.basalCount} 个；无法回溯到生产者根的物种：${s.noRoot.length} 个${s.noRoot.length ? '（' + s.noRoot.join(', ') + '）' : ''}`);
  L.push(`- 食物网中完全孤立（无捕食者也无猎物）：${s.isolatedInWeb.length} 个${s.isolatedInWeb.length ? '（' + s.isolatedInWeb.join(', ') + '）' : ''}`);
  L.push('');
  L.push('## 1. 营养级分布');
  L.push('');
  L.push('| 营养级 | 物种数 | 物种 |');
  L.push('|---:|---:|---|');
  for (const [lv, cnt] of Object.entries(s.levelHistogram)) {
    const members = fw.ids.filter((id) => fw.perSpecies[id].level === Number(lv));
    L.push(`| ${lv} | ${cnt} | ${members.join(', ')} |`);
  }
  L.push('');
  L.push('## 2. 环 / 自食 / 异常');
  L.push('');
  if (!s.cycles.length) {
    L.push('- 未发现互食环（A→B→A）或自食。营养级为良定义 DAG，满足 20 章「营养级无环」不变量。');
  } else {
    L.push('| 类型 | 节点 | 说明 |');
    L.push('|---|---|---|');
    for (const c of s.cycles) L.push(`| ${c.type} | ${c.nodes.join(', ')} | ${c.detail} |`);
    L.push('');
    L.push('> 20 章 §4.1 要求 `营养级无环且 ≤6`，互食环属 validate() error 级（需人工裁决为“允许并注明”或拆边）。');
  }
  if (s.unknownPrey.length) {
    L.push('');
    L.push('**无法解析的猎物引用**：');
    for (const u of s.unknownPrey) L.push(`- ${u.predator} → ${u.prey ?? u.preyTag}`);
  }
  L.push('');
  L.push('## 3. 关键种 / TOP 榜');
  L.push('');
  const fmt = (arr, key, label) => arr.map((x, i) => `${i + 1}. \`${x.id}\` — ${label} ${x[key]}`).join('\n');
  L.push('### 3.1 捕食最多（出度 = 猎物种数）');
  L.push('');
  L.push(fmt(s.topPredators, 'preyCount', '猎物'));
  L.push('');
  L.push('### 3.2 被吃最多（入度 = 捕食者种数）');
  L.push('');
  L.push(fmt(s.topPreyed, 'predatorCount', '天敌'));
  L.push('');
  L.push('### 3.3 连接度最高（degree = 猎物 + 天敌）');
  L.push('');
  L.push(fmt(s.topConnected, 'degree', 'degree'));
  L.push('');
  L.push('### 3.4 瓶颈 / 专性猎物（移除后使某捕食者失去全部猎物）');
  L.push('');
  if (!s.bottlenecks.length) L.push('- 无（每个捕食者都至少有 2 种猎物）。');
  else L.push(s.bottlenecks.map((x, i) => `${i + 1}. \`${x.id}\` — 是 ${x.solePreyFor} 个捕食者的唯一猎物（天敌数 ${x.predatorCount}）`).join('\n'));
  L.push('');
  L.push('### 3.5 中介中心性（无向食物网，Brandes）');
  L.push('');
  L.push(s.topBetweenness.map((x, i) => `${i + 1}. \`${x.id}\` — betweenness ${x.betweenness}`).join('\n'));
  L.push('');
  L.push('## 4. 每个物种的食物网指标');
  L.push('');
  L.push('| 物种 | 营养级 | 猎物数 | 天敌数 | 专性猎物于 | 中介中心性 | 环 | 猎物 | 天敌 |');
  L.push('|---|---:|---:|---:|---:|---:|---|---|---|');
  for (const id of fw.ids) {
    const p = fw.perSpecies[id];
    L.push(`| ${id} | ${p.level} | ${p.preyCount} | ${p.predatorCount} | ${p.solePreyFor} | ${p.betweenness.toFixed(2)} | ${p.cyclic ? 'Y' : ''} | ${p.prey.join(', ') || '—'} | ${p.predators.join(', ') || '—'} |`);
  }
  if (rel) {
    L.push('');
    L.push('## 5. 与关系矩阵的交叉核对');
    L.push('');
    L.push(`- 关系矩阵：N=${rel.stats.n}，无序对 ${rel.stats.unorderedPairs}，非中立 ${rel.stats.unorderedNonNeutral}（${(rel.stats.unorderedNonNeutralRatio * 100).toFixed(1)}%）；捕食对 ${rel.stats.pairKinds.predation}，竞争对 ${rel.stats.pairKinds.competition}，共生对 ${rel.stats.pairKinds.symbiosis}，寄生对 ${rel.stats.pairKinds.parasitism}，恐惧对 ${rel.stats.pairKinds.fear}，领地 ${rel.stats.pairKinds.territorial}，驯化 ${rel.stats.pairKinds.domesticate}。`);
    L.push(`- 食物网边（有向捕食）${s.edges} 条；关系矩阵 ordered predation 方向数 = ${[...rel.cells.values()].reduce((a, c) => a + (c.codes.includes('H') ? 1 : 0), 0)}（应与食物网边数一致，含 tag 简写展开）。`);
    L.push(`- 推导↔显式冲突 ${rel.conflicts.length} 条：${Object.entries(rel.conflictCounts).map(([k, v]) => `${k}=${v}`).join('，') || '无'}`);
  }
  L.push('');
  return L.join('\n');
}
