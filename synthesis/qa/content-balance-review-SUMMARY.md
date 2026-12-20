# content-balance-review — 摘要

**任务**：`content-balance-review`（内容平衡 / 数据 QA；只读；U40 游戏性要好）。详版 `synthesis/qa/content-balance-review.md`（~5.7 万字符 / 8,598 汉字）。

**快照**：`game` main `f67303a`（读时由 `ed70654` 前进一拍；`content/` 未变）；content 141 文件 / 831,990 B（101 物种 / 96+8 规则 / 26 群系 / 52 神力 / 16 商品 / 12 配方 / 13 天气 / 14 灾害 / 12 建筑·科技·职业 / 101 谱系）。门禁复跑：`check_content` 0 error / 45 warn（8 模板常量 + 27 无主语 tag + 10 信仰圣地缺建筑）；`check_ron_balance` OK；`creature-interaction-lab` 6867 断言 6864 过 / 0 error / 3 warn。

**结论：平衡成熟度 6.0 / 10**（物种 6.5 · 神力 4.0 · 群系天气灾害 6.0 · 经济物品 4.5 · 生态规则 7.5 · 一致性 7.0）。**P0 × 2 / P1 × 19 / P2 × 12**。

- **P0**：① 8 个 V0 神力在实跑链路**全部空转**——`SimSession::apply_world_command` 对任意 PowerId 只做 `SetMoist(+strength/100)`、`RealDriver` 用 FNV 造 PowerId、`wb_app` 面板 PENDING 且 `V0_POWERS` 旧 id（`lightning/earthquake`）+6 占位（已有 `verify-v0-live-run`/A-P1-2 佐证）；② `fire`/`meteor` 无熄灭、无燃料、无燃烧时长，`fire` 无 cd、默认 r10≈190 格（r38≈2700 格）、`meteor` r35≈2300 格点燃，`spread_fire` 每 8 tick 全图扫描 —— 接线即失控。
- **Top 3 失衡**：① 神力 V0 空转 + 设计态 fire/meteor/rain 过强、fire 不灭；② 普通层 6 个 1100–2600 HP 巨型种（whale/megalodon/giant_ape/mammoth/cave_worm/sandworm）无天敌/近无天敌 + tiger 普通层 DPS 最高（2.31）+ 9 个爆炸繁殖种（locust 倍增 6 tick、bee 9、anchovy 9、shrimp 10）；③ 配方价值倒挂（forge_iron_tool 0.47×、mint_coin 0.80×）+ 7/12 配方引用无定价物品 + 物品词表双轨（buildings/tech/jobs 28 个 id 不在 registry.items；goods 与 econ 价格 12/16 不一致）。
- **8 神力强度一句话**：实跑全无效（只加湿）；设计态 `fire/meteor` 过强且不灭、`rain` 过强（r45=6362 格 +12 湿、cd8）、`lightning_storm` 偏弱（5 道瞬时雷、0 伤）、`quake` 偏弱（r100 仅 0.3–0.8 m 下沉，且半径参数 100>max_radius 64）、`heal` 仅回血解咒、`bless/curse` 无玩法效果、`spawn_person` 无 cd 无上限。
- **8 内置 fauna ↔ content**：`from_content_species` 只覆 hp 且无调用；速度单位差 2.4–7.7×、猎物缺 4/3 个、bootstrap 仍 `rabbit/bird` 超集栖息、dragon 内置 4000 寿命 vs content 不朽。
- **生态**：142 捕食边 0 环 最大营养级 4；孤立 18；39 非神话无天敌；27 条规则无主语 tag；21 条极窄规则；7 个有 `tame` 物种缺 `domesticable` tag；`wraith` 物理全免、`mountain_spirit` 免 bash/poison/ice。
- **群系/天气**：26 群系是阈值覆盖制**无权重**（不存在 1000‰ 和）；`biomes.ron elevation_m`（米）与 worldgen dm 差 10×（山/雪峰/深海不可达）；`fire_mult_permille` 与自然雷击未接线；自然灾害 30 min 期望 <0.3 次。
- **性能/确定性**：lab 基准 4.83 µs/无序对、规则 0.5 µs/query、500 事件/tick 0.252 ms；96 规则按周期桶 3.83 次/tick/生物（1000 生物 3,826 次/tick），必须复用位集索引；`spread_fire` 全图扫描为 O(W·H)/8tick 隐患。
- **Top 10 建议表**见详版 §9（可直接派 `content-balance-fix`；纯数据可先落 #5 #6 #7 #9 与 powers.ron 的 cd/faith/半径参数）。
- **局限**：未运行 cargo / wb_app / wb_headless；神力强度为源码公式静态估算。
