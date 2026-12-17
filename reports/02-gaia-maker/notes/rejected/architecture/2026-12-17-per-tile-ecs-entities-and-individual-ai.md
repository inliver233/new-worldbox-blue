# Agent Note: 被否路线：逐格 ECS 实体与个体智能体（ECS entities per tile + individual agents）

Status: rejected — 与 8,192 格同构网格、单体全量存档和 O(N) 宏观模型不匹配，会把状态、调度与存档复杂度放大数倍。

## Problem

在 Bevy 项目中，“每个地形格是一个 Entity、每个动物/村民/建筑是带组件的 Entity、AI 用行为树或 GOAP 驱动”是直觉且符合框架惯用法的路线。它确实能带来细粒度的查询、可视调试与“个体行为”的表现力。问题在于：Gaia Maker 的核心玩法是行星尺度的物理场与文明统计，而不是逐个体模拟；若按这条路线重写，需要证明它能承载每周期全图迭代、全量存档、并行扩散与 wasm 单线程目标（`src/platform/wasm.rs:160`）。这篇笔记记录该路线被否定的原因，以及什么情况下应重新评估。

## Proposal

（冻结的被否提案，保留当时设想）

将 `Tile` 拆成 ECS Entity，每个格子挂 `BiomeC`, `TemperatureC`, `HydrologyC`, `FertilityC`, `BiomassC` 等组件；动物个体、定居点、建筑、载具、部队各为 Entity；AI 用行为树/效用系统驱动个体“感知—选目标—移动—行动”；系统按组件查询并用 Bevy 自动并行；存档遍历所有 Entity 序列化并重建。

## Alternatives considered

- **现行方案：单一 `Planet` Resource + 格子槽位（`Tile.structure`、`Tile.animal[3]`、`Tile.tile_events: SmallVec<[TileEvent; 4]>`）+ `Sim` SoA 双缓冲工作区** — 最强理由：同构网格用紧凑 AoS `Array2d<Tile>` 即可一次取全字段（`src/planet/mod.rs:54-74`）；`Sim` 的独立标量场支持无锁并行（`src/planet/heat_transfer.rs:54-102`）；整世界 `rmp_serde::to_vec(planet)` 一次存档（`src/saveload.rs:58`）；动物用 `n∈[0,1]` 存量与 5×5 拥挤核表达种群而不需要个体（`src/planet/animal.rs:44-187`、`src/planet/misc.rs:81-103`）。它牺牲个体表现力，换来实现量级与确定性上的简单。
- **混合方案：保留 `Planet` 物理场，仅为“可见个体/军队/商队”增加独立代理池（代理持有格子引用与状态机，格子系统做权威结算）** — 最强理由：未来若要做 WorldBox 式“看得见的小人/军队编队/贸易路线”，个体层才有意义，同时不需要把温度、气体等标量场 ECS 化。该方案未被本仓库采用，但被认定为后续扩展的优先方向（与“被否”相比，它避免把场和个体混在同一层）。
- **每类场各建一个 Bevy Resource** — 最强理由：Bevy 调度器可按 Resource 读写冲突自动并行。被否原因：阶段顺序与跨场事务（如 `atmo.remove_carbon` 与 `Tile.biomass` 必须同时成功，`src/planet/biome.rs:172-175`）无法自然表达，且会拆散 `Sim` 的双缓冲 `swap` 语义。

## Consequences

- 被否结果的直接证据：项目选择的是“每个周期 O(N) 全图扫描 + 固定流水线”的实现——`Planet::advance` 的阶段顺序（`src/planet/mod.rs:135-151`）、`src/planet/animal.rs:24-41` 串行扫描全图、`src/planet/tile_event.rs:46-179` 逐格 `TileEvents` 推进、`src/planet/civ.rs:18-112` 逐格扫描定居点；这些代码在 N=8,192 时成本可控，但若 N×10 或每格出现多个独立个体，串行扫描会成为上限。
- 提案若落地的主要风险：① 序列化/反序列化 Entity→格子的映射与版本迁移成本；② 每个周期全图查询 `Query<&mut TemperatureC>` 与邻居访问需要大量借用协调；③ “动物存量 n∈[0,1]”与“个体数”之间的换算会造成状态双写（`Animal.n` 与个体列表同步问题）；④ 行为树/寻路在 8,192 格上若逐个体运行，难以在 wasm 单线程下维持帧率；⑤ 与现有“存档只存 `Planet`、`Sim` 重建”（`src/saveload.rs:87-99`、`src/manage_planet.rs:388`）不兼容，需要新的存档格式。
- 何时重访：当产品需求明确要求“每个单位可选中、可下达移动/攻击指令、可被逐一击杀”且单位数量 ≤ 数百时，采用“混合方案”即可；物理场与宏观文明仍保持 `Planet` Resource，不把本提案整体复活。
