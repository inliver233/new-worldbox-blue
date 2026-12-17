# Agent Note: 最值得抄的架构决策：单一 Planet Resource + Sim 双缓冲工作区

Status: implemented

## Problem

Gaia Maker 要在默认 128×64（8,192 格，`assets/planet.params.ron:399`）的球面网格上，每周期连续推进气体成分、辐射平衡、水汽扩散、土壤肥力、碳循环、动物存量、文明人口与能源、以及十余种格上/全球事件。它同时需要三件互相拉扯的事：世界必须能整体写入存档并能读档继续（`src/planet/mod.rs:118-132`、`src/saveload.rs:57-99`）；每周期场计算要能吃到多核并行（`src/planet/heat_transfer.rs:54-102`）；又必须挂在 Bevy 0.15 的调度器上，由 egui 面板与 2D 精灵层实时读取（`src/main.rs:79-113`）。若按 Bevy 惯用法把每个格子注册成 Entity，把每种生物/建筑拆成 Component，会同时放大序列化、查询与调度成本，而格子本身是同构的。

## Decision

项目把全部可序列化世界状态收进**一个 Resource**：`Planet { cycles, basics, state, res, map: Array2d<Tile>, atmo, water, space_buildings, events, civs, stat, reports }`（`src/planet/mod.rs:118-132`）；并在 `src/manage_planet.rs:58-61` 直接 `impl Resource for SaveState/Planet/Params/Sim`，使 `src/planet/` 下的模拟模块不依赖 Bevy 类型。每个格子是一个 AoS 的 `Tile`（`src/planet/mod.rs:54-74`），包含群系、建筑/定居点槽、三个动物槽、7 个标量场与 `TileEvents(SmallVec<[TileEvent; 4]>)`。

每周期只由一个显式流水线函数 `Planet::advance(&mut self, sim: &mut Sim, params: &Params)` 驱动（`src/planet/mod.rs:135-151`），固定顺序：`self.update` → `cycles += 1` → `res.apply_diff` → `sim_atmosphere` → `update_civ_energy` → `tile_event::advance` → `buildings::advance` → `heat_transfer::advance` → `sim_water` → `sim_biome` → `sim_animal` → `sim_civs` → `event::advance` → `record_stats`。玩家操作走另一个不推进周期的入口 `Planet::update`（`:154-167`），只重算资源、文明域、建筑计数与太阳倍率，保证暂停时操作立即可见。

所有逐格临时量放在不存档、可重建的 `Sim`（`src/planet/sim.rs:11-76`）：`insolation`、`atemp/atemp_new`、`atmo_heat_cap`、`stemp`、`sea_heat_cap`、`albedo`、`vapor/vapor_new`、`humidity`、`fertility_value_and_effect`、`diff_biomass`、`domain`、`settlement_cr`、`energy_eff`、`biomass_consumption` 等。凡可局部并行的场采用“读旧缓冲、写新缓冲、`std::mem::swap`”的双缓冲模式（`src/planet/heat_transfer.rs:53-102`、`src/planet/water.rs:74-112`），并按 `par_iter_mut().enumerate()` + `Coords::from_index_size(i, size)` 映射回格坐标（`src/planet/heat_transfer.rs:19-25`）。凡涉及全局守恒账本或跨格搬移的（大气质量、碳交换、海气交换、动物、文明、事件、载具/部队）保持串行，写在 `Planet` 上。`Sim` 不进入存档；读档或切换星球时由 `Sim::new(&planet, &params)` 重建，`atemp/vapor` 从 `Tile.temp/vapor` 回填（`src/planet/sim.rs:79-94`、`src/manage_planet.rs:388`）。

Bevy ECS 在本项目只承担应用壳：插件与生命周期（`GameState`）、事件（`CursorAction`、`ManagePlanet`、`Centering`、`UpdateDraw`）、系统集排序（`GameSystemSet::{Draw, StartSim, UpdateHoverTile}`，`src/main.rs:133-138`）与渲染组件（`Sprite`、`Mesh2d`、`AnimatedTexture`、`HoverTile`）。UI 通过 `Res<Planet>` 只读展示，写操作集中在 `src/action.rs`、`src/ui/control.rs`、`src/ui/space_buildings.rs` 等少数入口并调用 `Planet` 方法。

## Alternatives considered

- **逐格 ECS Entity + Component（Bevy 惯用法）** — 最强理由：查询可按组件过滤、系统由调度器自动并行、编辑器/工具生态友好。被否原因：本游戏 8192 格同构且每周期全图扫描，组件 archetype 与查询迭代成本高于紧凑 `Array2d<Tile>`；全量存档需要把每个 Entity 映射回格坐标并重建，`Planet` 的单一资源序列化（`rmp_serde::to_vec(planet)`，`src/saveload.rs:58`）无法直接成立；模拟模块也会被迫依赖 Bevy。该路线被单独记录为被否提案：[per-tile-ecs-entities](../../rejected/architecture/2026-12-17-per-tile-ecs-entities-and-individual-ai.md)。
- **按标量场拆成多个 Bevy Resource（温度场、湿度场、肥力场各自一个 Resource）** — 最强理由：不同系统可以按需只读/只写自己的 Resource，Bevy 调度器能自动并行。被否原因：阶段间的因果顺序需要靠大量 `.before/.after` 维护，跨场一致性（如碳交换要同时改大气与格子）没有事务边界；玩家操作与加载时需要同步重建多个资源；`Sim` 的双缓冲 `swap` 在 Resource 所有权模型下反而更繁琐。
- **GPU 计算着色器做整张气候场** — 在本仓库中并未形成可验证的实现或依赖（`Cargo.toml` 未启 `bevy_compute`/着色器资产），因此不作为实际权衡过的选项；本项目选择 CPU + rayon 以换取同一套逻辑可直接跑在 wasm 单线程（`src/platform/wasm.rs:160`）。

## Consequences

- **收益**：`Planet` 一个结构即完整存档单位，存档代码只有 `rmp_serde::to_vec(planet)` / `from_slice::<Planet>`（`src/saveload.rs:58,97`）；模拟层对 Bevy 零依赖，规则可在无窗口环境下复用；双缓冲 SoA 场让 `heat_transfer`/`water`/`biome`/`settlement_cr` 直接使用 rayon 且无锁、无 `unsafe`；`Planet::advance` 是唯一审计入口，阶段顺序一目了然。
- **代价与已知上限**：`ResMut<Planet>` 是独占访问，Bevy 调度器实际会把所有读写 `Planet` 的系统串行化；新增阶段必须手工维护顺序与 `Sim` 缓存生命周期（`fix` 一处阶段顺序可能悄悄改变下游 `biomass_consumption`/`diff_biomass` 的语义）；没有组件过滤能力，加入大量异构个体（英雄、商队、独立物品）时槽位模型会吃紧。**重访信号**：当独立可移动实体数量级超过格子数、或需要按组件体检/查询/并行的玩法成为主线时，应保留 `Planet` 物理场，同时为“可见个体”引入独立代理池或有限 ECS 层，而不是拆掉现有模型。
- **确定性边界**：`Sim.rng` 不存档且由 `thread_rng` 派生（`src/planet/sim.rs:97`、`src/planet/misc.rs:155-158`），并行群系转移每格重建 RNG（`src/planet/biome.rs:196`）；若未来要做回放/联机，需把随机源改为按 `(coords, cycle, stream)` 派生的可序列化 RNG，并把 `Time<Real>` 门控（`src/manage_planet.rs:187-217`）改为固定步长累加。

## Verification

- `rg -n "impl Resource for" src/manage_planet.rs` 命中 4 行（`:58-61`）。
- `src/planet/mod.rs:135-151` 的 `Planet::advance` 与 `src/planet/sim.rs:11-76` 的 `Sim` 字段一一对应；`src/manage_planet.rs:388` 在每次加载后重建 `Sim`。
- `src/planet/water.rs:74-112` 与 `src/planet/heat_transfer.rs:53-102` 中均能看到 `par_iter_mut` + `std::mem::swap` 的双缓冲模式。
