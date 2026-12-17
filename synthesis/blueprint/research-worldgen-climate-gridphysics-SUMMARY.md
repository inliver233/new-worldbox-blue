# 世界生成/气候生态/网格物理融合研究 · 摘要

> 配套正文：`research-worldgen-climate-gridphysics.md`（约 1.54 万中文字）。供 03/04 章 R1 融合与新增 19 章起草使用。

## 一句话

以"唯一字段注册表 + 单一水文/雨影实现 + 整数裁决白名单 + tile/元素双层权威"收口 CONFLICT-01/02/03 及 8 条衍生冲突，给出 17 步生成管线、粗格气候 LOD、26 条生境规则、24 元素网格物理与 54 条 WG 修改建议。

## 关键裁决

- **C-01 每格预算**：热层固定 16 B（`biome/elev/water/moist/temp/veg/tree/owner/flags/flow_dir/resource/state`），`state` 替换 `rsv`（火 2b + 冰 2b + 演替阶段 4b）；`grazed/recover` 入暖层稀疏数组，`shadow` 入派生缓存，`settlement_owner/dist` 入领土稀疏层，删 `river_flow`。扩展按"删派生 → 暖层 → 拆冷热 → 才扩到 20 B"。
- **C-02 确定性**：基线案 A——"同构建同平台同线程数逐字节一致；跨平台逻辑一致"；裁决只许整数/定点/查表，`f32` 不进裁决与 `world_hash`；生成期只许 `+ − × ÷ floor round sqrt`。替换 04 `powf(1.5)`→`SPREAD_LUT`、05 `cos/sin`→`DIR8` 表、06 `f32` 需求→`u16`。
- **C-03 水文/风场**：统一 03 的 `flow_dir`（3b 方向 + 5b `ilog2(flux)`）+ 派生 `RiverClass`（None/Creek/Trunk/Great/Mega = `T/3T/9T/27T`）；删 04"400 tick 水位 −1"与 `flow 0–4`；09 的 `>=12` 改 `RiverClass`。风场由 `climate.ron` 的 `wind.dir`（默认西风）驱动，生成期与编辑期共用唯一 `sweep_line`。
- **衍生冲突**：`lapse_c_per_m` 统一 0.35（删 04 的 6.5 °C/100 m）；`recover` 最大 20 季度移入暖层 `u8`；湿度统一 `moist_base + bonuses − shadow`（删 `biome.base_moist`）；生境 26 条 = 16 陆地 + 10 水体/冰；`flags.ICE/FIRE` 删除、`state` 单源。

## 管线与气候生态

- **17 步生成管线**：冻结 32 槽 `StageSeeds` + `gen_version` + 参数入档；1024² 串行 ≤300 ms / 8 线程 ≤100 ms；1024² 每步初始预算合计约 160 ms。
- **算法选型**：低分 fBm + 域扭曲 + 造山带（不做完整板块构造，可选 Voronoi 地壳省）；热侵蚀 + 可选液滴/stream-power；Priority-Flood + 逆拓扑汇流；湖泊连通块；统一 sweep 雨影；有序规则表生境；道路交 08/09。
- **`rehydro`**：自适应半径 24→48→96→128→全图，溢出检测 + 分帧 `HydroJob`，小编辑 ≤2 ms、大编辑 ≤3 tick 可见。
- **粗格气候**：`ClimateGrid` 128²/256²（海温/降水/湿度/风/季节振幅/NPP）+ 双线性 + 海拔递减；每季重算 NPP。
- **生态**：PFT 由 `biome+veg+tree` 派生不占字节；演替用 `state.stage` + 暖层 `recover`；承载力 Q10 整数 + `range_fit` 查表；生态事件（干旱/野火/爆发/迁徙/灭绝）数据驱动。

## 网格物理（新增 19 章）

- **双层权威**：tile 层管地形尺度水/冰/火/植被/流；元素层（稀疏 `ElemChunk` 4.125 B/格）管烟/蒸汽/熔岩/酸/落沙/灰/火花/法力；单向桥接，改 tile 必须走 `WorldMap::edit`。
- **元素表**：v1 24 个（目标 64，u8 上限 255），属性表 + 4 阈值相变 + `Reaction` 表（禁止跨元素硬编码）。
- **更新顺序**：活跃块空气/热场（`CELL=4` 粗格、双缓冲、3×3 核/散度/梯度/平流/涡量）→ 相变/反应 → 元素 update → 移动（奇偶扫描 + `moved` 位图）→ 桥接；随机用 `hash(seed, Elem, cell, tick, salt)`。
- **CPU vs GPU**：CPU CA 为权威；GPU 仅可选视觉层（20 确定性/快照、21 `Math.random` 破确定性、22 WebGL1 ~255 规则与漂移、24 非可复现 RNG）。
- **预算**：1024² 网格物理 0.5–0.6 ms（活跃元素 ≤64k、粗格 ≤16k/tick），超限按块轮转并记 `elem_backlog`。

## 交付物

- 正文含：参数表（`worldgen/climate/biomes/gridphysics.ron`）、Rust 结构体/枚举草案、7 段伪代码/公式、26 条测试用例、9 项基准、7 个回归种子、CI 门禁。
- 修改建议 54 条：03 章 `WG-01…WG-16`（16 条）、04 章 `WG-17…WG-34`（18 条）、19 章 `WG-35a…WG-35j`（10 条）、跨章 `WG-36…WG-45`（10 条）；开放问题 14 条（Q-WG-1…14）建议写入 INBOX。
