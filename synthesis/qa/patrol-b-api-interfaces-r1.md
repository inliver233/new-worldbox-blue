# 架构/健康度巡检 B 线（第一轮）：模块边界与接口可替换性 / 可维护性

> 任务：`patrol-b-api-interfaces-r1`（对应 U38 / U39 / U40：模块设计合理、分层清晰、UI 模块/接口可维护、方便替换更新、便于后期大量更新修改）
> 巡检对象：`E:/新worldbox项目调查/game`（**只读**；未改代码、未建 worktree、未 commit）
> 快照：`main @ d422a0c`（2026-12-17）。**注意：巡检期间主进程在持续合并分支**，`main` 从 `5e37b6e` → `7ccccd7`（wb_core blake3）→ `4122a55`（wb_render I5 + wb_app）→ `ec15ce0`（wb_narrative）→ `5bc164b`（wb_render::audio）→ `a74f142`（wb_sim::ai）→ `4d45329`（wb_sim::story）→ `d422a0c`（wb_world::edit）一路前进；下文行号/计数以 `d422a0c` 为准，对未合并分支用 `git show <branch>:<path>` 只读查看。下一轮必须重新核对数字。
> 方法：只读 `Cargo.toml` / `lib.rs` / 关键模块源码、`cargo tree --locked --offline`、`git show` / `git merge-tree`、grep 统计；未运行编译/测试（避免写 target 与并发冲突）。
> 证据口径：`文件:行`、签名、计数；"pub 项"为 `^\s*pub (fn|struct|enum|trait|type|const|static|mod|use)` 的 grep 计数（排除 `tests` 目录与 `tests.rs`），仅用于相对比较。

---

## 0. 一句话结论

**分层方向基本正确（无 crate 循环、Bevy 严格隔离在 `wb_app` 可选 feature、`wb_render` 只依赖 `wb_api`/`wb_core`），但"接口可替换性"目前主要停留在 `wb_api` 的 trait 声明层：7 个核心端口 trait 在 main 上零生产实现（只有测试替身 / DemoWorld），`wb_sim` 没有聚合根 `Simulation`，`wb_headless` 只有 `ToyDriver`，`wb_app` 仍是 DemoWorld + 249 行 Bevy 骨架；UI 模块化（AppShell / Screen 栈 / Panel 注册表 / Theme / i18n / InputMap / ViewModel→Intent）完全缺失；同时存在 hash / StateHash / 时间常量 / Cell / Layer 等多套口径与多个并行分支的类型/模块冲突（i5-atlas、wb_sim::ai 规则 DSL、wb_mod PatchOp、wb_world::hash）。** 当前最大的结构风险不是"分错层"，而是"契约层已画好、实现层尚未接线 + 类型真源多处重复 + UI 层没有骨架"。

---

## 1. 模块边界测绘

### 1.1 13 个 crate 总表（main @ d422a0c）

| crate | 职责（一句话） | src 行数 | pub 项 | `pub mod`（lib.rs） | 直接依赖（Cargo.toml） | 边界判定 |
|---|---|---:|---:|---|---|---|
| `wb_core` | 基础类型：ID / 槽位 / RNG / Q12 / 定点数学 / 哈希 / SystemId / 时间 / 错误 | 7,688 | 245 | `blake3 error fixed hash ids math rng slotmap sys time` | 无（std-only） | ✅ 清晰；但已包含 1,365 行自研 BLAKE3（密码学实现进入基础层，尚可接受，需唯一化） |
| `wb_api` | 跨 crate 纯类型 + 端口 trait 契约（零实现、零第三方） | 2,106 | 115 | `command content ids power ui view`（+6 行 `pub use *`） | `wb_core` | ⚠️ 不是杂物间，但"过薄且大量未消费"：704/766 行 lib.rs 是测试；`CommandKind` 仅 1 变体；多处零字段占位（见 2.2 / P1-5） |
| `wb_world` | 世界层：16 B 热层 `TerrainBase`/Chunk/`WorldMap`、Eco 暖层、Elem 覆盖层、`gen` 生成管线、`edit` 编辑 | 26,961 | 882 | `chunk eco elem error r#gen grid terrain`（+ `edit` 随 wbedit 合并进入） | `wb_core` | ⚠️ 无 IO、无存档逻辑（干净）；但已成为 god crate：26.9k 行 / 882 pub 项，`r#gen` 里还有草案 hash `Hasher256` |
| `wb_data` | 内容定义 Schema/DSL/加载/校验/索引/content_hash（RON） | 12,192 | 396 | `api dsl generator hash index load patch q12 schema validate` | `wb_core`、`wb_api`、`serde =1.0.230`、`ron =0.12.3`、`blake3 =1.8.9` | ⚠️ 边界基本清晰，但 `load.rs` 直接 `std::fs`（7 处）且依赖外部 `blake3` crate（wb_core 已有纯 Rust 版）；`validate.rs` 4,056 行 god file |
| `wb_sim` | 模拟内核：8 阶段调度、分频、命令队列、时间轮、预算、life / econ / ai / story | 38,463 | 1,404 | `ai budget command econ freq life phase schedule story timewheel` | `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data` | ⚠️ 不依赖 `wb_save`（正确）；但 `wb_world/wb_path/wb_data` 三条边在 main 上是 `use ... as _;`（零真实调用）；无聚合根；各子系统各自 `state_hash()->u64`；规则 DSL 在 `ai/rules.rs` 另起一套 |
| `wb_save` | 持久化：WBSV 容器/段 0–22、world_hash、NWRP 回放、迁移 | 8,945 | 355 | `blake3 codec container entities error fixture migrate replay sections terrain world_hash` | `wb_core`、`wb_api`、`wb_data`、`wb_world` | ⚠️ 不依赖 `wb_sim`（正确），但直接吃 `wb_world` 布局（16 字节平面、`ChunkHot`、`WorldMap`），`SaveBuilder`/`Snapshot` 硬绑 `WorldMap` + 占位 `TestEntity`/`EventRecord`；`wb_api::SaveSectionProvider` 未被使用；自带 469 行 BLAKE3 副本 |
| `wb_path` | 寻路：PassGrid 契约、空间桶、分区连通、A*、流场、PathQueue | 7,014 | 288 | `astar flow grid queue region spatial types` | `wb_core` | ⚠️ 自持 `Cell`/`Layer`（6 层）占位，与 `wb_api::Cell`/`Layer` 同名异义且 `Ord` 次序相反（1.4）；`PassGrid` 仅 `TestGrid` 实现 |
| `wb_headless` | 无头 CLI：scenario / bench / version / list | 7,693 | 137 | `bench cli driver json report runner scenario_file toy` | `wb_core`、`wb_api`、`wb_world`、`wb_sim`、`wb_path`、`wb_data`、`wb_save` | ⚠️ 声明 7 条依赖，真实只用到 `wb_core`（其余 `use ... as _;`）；`SimDriver` 仅 `ToyDriver`；`scenario_file::Command` 字符串化，未接 `wb_api::Command` |
| `wb_mod` | Mod 加载与内容 overlay（占位） | 19 | 0 | — | `wb_core`、`wb_api`、`wb_data` | 占位；分支 `feat/i2-wbmod` 有 ~10k 行实现（未合并） |
| `wb_narrative` | LLM 叙述层：提案/裁决/模板/录制回放/网关 | 5,774 | 327 | `adjudicator context gateway hash provider recording schema types value` | `wb_core`、`wb_api`、`wb_save` | ⚠️ 为 `blake3` 依赖 `wb_save`（`wb_save::blake3::hash`），方向可接受但应改 `wb_core::blake3`；自带 `Value`/`parse_json`（第三份 JSON 解析器） |
| `wb_net` | 联机锁步（占位） | 17 | 0 | — | `wb_core`、`wb_api`、`wb_save` | 占位；分支 `feat/i3-wbnet` 有 ~10k 行实现（未合并） |
| `wb_render` | 表现层 CPU 数据：相机/瓦片/48 B 实例/光照/动画/UI 布局 + 音频导演数据层 | 18,277（其中 `audio` 11,148） | 924 | `audio anim atlas camera instance layer lighting palette quality shaders tiles ui vec` | `wb_core`、`wb_api`（零第三方、无 Bevy/wgpu） | ⚠️ 边界干净（`tiles.rs` 只经 `&dyn wb_api::WorldView` 读地形），但职责膨胀：渲染 + 音频 + 图集元数据 + UI 布局全在 `wb_render`；`wb_core` 仅 `use as _` |
| `wb_app` | Bevy 应用装配（当前：DemoWorld + 程序化图集 + 场景构建 + 截图） | 1,113（lib 864 + main 249） | 27 | 无子模块（`lib.rs` + `main.rs`） | `wb_core`、`wb_api`、`wb_render`；可选 `bevy =0.20.1`（feature `bevy_view`，默认关） | ⚠️ Bevy 仅在 `main.rs` 的 `#[cfg(feature="bevy_view")] mod bevy_main` 中（隔离良好）；但无 AppShell/Screen/Panel/输入/UI/真实模拟接线；`wb_core` 声明未用 |

总计（src）：约 13.6 万行，pub 项约 5,100（grep 口径）。`wb_core` / `wb_api` / `wb_world` / `wb_data` / `wb_sim` / `wb_save` / `wb_path` / `wb_headless` 均无 `std::fs`（仅 `wb_data::load` 例外）与 `unsafe`（全 crate `#![forbid(unsafe_code)]`）。

### 1.2 依赖方向与"声明边 vs 真实边"

`cargo tree --workspace --locked --offline -e normal --depth 1` 实测与 `Cargo.toml` 一致，**无循环**：
- `wb_core`（无依赖）
- `wb_api → wb_core`
- `wb_data → wb_core, wb_api`（+ serde/ron/blake3）
- `wb_path → wb_core`
- `wb_world → wb_core`
- `wb_mod → wb_core, wb_api, wb_data`
- `wb_render → wb_core, wb_api`
- `wb_sim → wb_core, wb_api, wb_world, wb_path, wb_data`
- `wb_save → wb_core, wb_api, wb_data, wb_world`
- `wb_net → wb_core, wb_api, wb_save`
- `wb_narrative → wb_core, wb_api, wb_save`
- `wb_app → wb_core, wb_api, wb_render`（可选 bevy）
- `wb_headless → wb_core, wb_api, wb_world, wb_sim, wb_path, wb_data, wb_save`

**关键发现：大量依赖边是"占位声明"，不是真实使用**（全仓 `use wb_x as _;` 清单）：
- `crates/wb_sim/src/lib.rs:80-83`：`wb_core as _`（实际大量使用）、`wb_data as _`、`wb_path as _`、`wb_world as _` —— `wb_sim` 对 `wb_world/wb_path/wb_data` **零真实调用**（`grep -rnE "wb_world::|wb_path::|wb_data::" crates/wb_sim/src` 除注释外 0 命中）。
- `crates/wb_headless/src/lib.rs:84-89`：`wb_api/wb_data/wb_path/wb_save/wb_sim/wb_world as _` —— `wb_headless` 真实只用到 `wb_core`（`report.rs:6 fnv1a_128`、`toy.rs:8-9 StateHasher/SplitMix64`）。
- `crates/wb_save/src/lib.rs:70`：`use wb_data as _;`（`wb_save` 真实未消费 `wb_data`）。
- `crates/wb_render/src/lib.rs:108-109`：`use wb_api as _; use wb_core as _;`（`wb_api` 实际用于 `tiles.rs:18`、`instance.rs:35`；`wb_core` 零使用）。
- `crates/wb_world/src/lib.rs:114`：`use wb_core as _;`（实际在 `elem/step.rs:21`、`gen/rng.rs:21-25` 使用）。

结论：CI 的 `deps` job 校验的是"允许边"，当前全部合规；但**声明图高估了真实耦合**——`wb_sim` 还没接世界/寻路/数据，`wb_headless` 还没接真实内核，`wb_save` 还没接数据层。建议巡检脚本同时统计"真实使用边"（排除 `as _`），否则会误判集成进度。

### 1.3 逐项边界判定

1. **`wb_world` 是否混入 IO/存档逻辑**：否。`std::fs` 仅出现在注释（`lib.rs:47`）；`gen/bench.rs` 是 `[[bin]] wb_world_gen_bench` 目标（`Cargo.toml` 的 `[[bin]]`，库路径无墙钟）；无存档编码。但 `wb_world::gen::hash`（`gen/hash.rs:21 Hasher256`）是"生成期草案 hash"，与 `wb_save::world_hash` 是两套口径（见 1.4）。
2. **`wb_sim` 是否直接依赖 `wb_save` 内部**：否（Cargo.toml 无 `wb_save`；`lib.rs:22` 明文禁止）。方向正确。
3. **`wb_save` 是否泄漏序列化细节到世界类型**：方向相反——是 `wb_save` 深度依赖 `wb_world` 布局：`terrain.rs:35` `use wb_world::{CHUNK, CHUNK_CELLS, ChunkHot, EcoLayer, TerrainBase, WorldMap}`；`terrain.rs:44-79` 写死 16 个字节平面 `PLANE_BIOME..PLANE_OWNER3`；`terrain.rs:177-211` `extract_chunk_planes`/`cell_from_planes` 直接拆 `ChunkHot` 列；`world_hash.rs:48` `use wb_world::{CHUNK_CELLS, TerrainBase, WorldMap}`；`container.rs:145` `SaveBuilder::new(world: &WorldMeta, grid: &WorldMap)`；`container.rs:506-527` `Snapshot { world, grid: WorldMap, entities: Vec<TestEntity>, events: Vec<EventRecord>, ... }`。R0 允许 `wb_save → wb_world`，但**没有 `WorldSnapshot`/`SaveCodec` trait 边界**，`TerrainBase` 布局改动会同时牵动存档格式与 hash（`world_hash.rs:532 update_cell` 逐字段读 `TerrainBase`）。另：`wb_save::entities::TestEntity`（`entities.rs:26`）与 `EventRecord`（`entities.rs:115`）是测试占位类型，却出现在生产 `Snapshot` 公共字段里。
4. **`wb_api` 是否杂物间或过薄**：不是杂物间（纯契约、零依赖、模块划分清楚）；**偏薄且大量未消费**：`CommandKind` 仅 `Power(PowerOp)`（`command.rs:43-46`）；`PowerEffects`/`Resolution`/`PreviewState` 为零字段占位（`power.rs:134`、`ui.rs:158`）；`OverlayData` 仅 `Empty`（`ui.rs:117-121`）；`SettlementSummary { id }`（`view.rs:193`）、`EventRef { id }`（`view.rs:202`）只有 ID；`Tool`/`Pickable`/`DebugPanel`/`OverlayLayer`/`Intent`/`Observation`/`HookHost` 在 main 上除 `wb_api` 自身测试外零消费者（grep 确认）。
5. **`wb_path` 与 `wb_api` 的 Cell/Layer**：`wb_path::types::Cell`（`types.rs:44`，字段 `x,y,layer`，`#[derive(Ord)]` → **列主序 `(x,y,layer)`**）与 `wb_api::ids::Cell`（`ids.rs:122`，手写 `Ord` → **行主序 `(y,x,layer)`**，`ids.rs:160-165`）同名、同字段、**排序语义相反**。`wb_path::astar.rs:87-89` 用 `self.cell.cmp(&o.cell)` 做平局裁决，一旦切到 `wb_api::Cell`，A* 平局顺序会改变 → L1 金值/确定性风险（`wb_path` 注释自认"待 wb_api 修正后切换"）。`Layer` 有三套：`wb_api::ids::Layer`（3 变体 Ground=0/Sky=1/Cave=2，`ids.rs:83-90`）、`wb_path::types::Layer`（6 变体 Ground/Water/Bed/Air/Cave/Sky，`types.rs:92-110`）、`wb_world::terrain::Layer`（Hot/Warm/Cold/Derived，`terrain.rs:512-521`，语义不同仅重名），另有 `wb_data::schema::creature::TraversalLayer`（6 变体，`wb_data/api.rs` 提供 `to_api_layer`/`from_api_layer`，Water/Bed/Air 映射为 `None`——有损）。
6. **`wb_data` 的 IO**：`load.rs:36 use std::fs;`，`read_dir`（400）、`load_dir`（1461）直接读盘（374/393/402/406/428/443 共 7 处）。`load_sources(&SourceSet)`（1453）是纯内存入口（`SourceSet` 定义在 `load.rs:292`），所以可替换性尚可，但无 `ContentSource` trait；`wb_mod` 分支同样直接 `std::fs`（`feat/i2-wbmod:overlay.rs:99 from_dir`、`manifest.rs:543 read_to_string`）。
7. **`wb_render` 与 `wb_app` 的分离**：`wb_render` 零第三方、零 Bevy/wgpu（`Cargo.toml` 仅 `wb_core`/`wb_api`；`lib.rs:31` 声明），`wb_app` 的 Bevy 只在 `main.rs:46` `#[cfg(feature="bevy_view")] mod bevy_main`，`lib.rs` 无 Bevy 引用（grep 确认）；`wb_app/Cargo.toml:41 bevy_view = ["dep:bevy"]`，`default = []`。**分离合理**，但 `wb_app/src/lib.rs:454 SceneFrame` 是事实上的"渲染帧数据契约"却定义在 app 层（`wb_render` 只出 `WbInstance`/`BatchPlan`/`ChunkMeshData`/`LightingUniforms`），应把帧包类型下沉 `wb_render`。
8. **循环引用**：crate 级无环；类型级无 `wb_sim ↔ wb_save`；`wb_narrative → wb_save` 仅为哈希（应改 `wb_core::blake3`）。模块内没有相互 `use` 的硬循环证据。

### 1.4 重复类型 / 常量 / 实现清单（按影响排序）

| 概念 | 定义处（main） | 问题 | 影响 |
|---|---|---|---|
| BLAKE3 / 32 B 哈希 | ① `wb_core/src/blake3.rs`（1,365 行，官方向量，`hash::Blake3Hasher`/`hash_bytes`，`hash.rs:126 Digest32`）② `wb_save/src/blake3.rs`（469 行，独立副本；头注仍写"待 wb_core blake3 合并后切换"）③ `wb_data/Cargo.toml:22` 外部 `blake3 =1.8.9`（`hash.rs:45-46` `*blake3::hash(data).as_bytes()`）④ `wb_world/src/gen/hash.rs:21 Hasher256`（非密码学草案）⑤ `wb_narrative/src/hash.rs:27` 委托 `wb_save::blake3::hash` ⑥ 分支 `feat/i3-wbnet:hash.rs:44 PlaceholderDigest32` ⑦ 分支 `feat/i1-wbhash:wb_world/src/hash/blake3.rs` | main 上 3 份 BLAKE3（wb_core / wb_save / 外部 crate）+ 1 份草案 + 1 份占位；`wb_data` 仍拖第三方依赖 | P0-3 |
| `StateHash` | `wb_api::command::StateHash`（296 B：`tick+world_hash+parts`，`command.rs:341`；`wb_save/world_hash.rs:45` 重导出）；`wb_sim::life::LifeState::state_hash()->u64`（`life/mod.rs:1175`）；`wb_sim::econ::EconState::state_hash()->u64`（`econ/state.rs:377`，FNV-1a）；`wb_headless::driver::SimDriver::state_hash()->u64`（`driver.rs:192`）；分支 `feat/i1-wbhash` 的 `wb_world::hash::StateHash`（另一类型） | "state_hash" 一词五种口径；核心契约类型无生产生产者 | P0-3 / P1-4 |
| `HashCadence` | `wb_save/src/world_hash.rs:133`；分支 `feat/i3-wbnet:hash.rs`；分支 `feat/i1-wbhash:hash/cadence.rs` | 三处独立枚举，默认 50/400 一致但类型不共享 | P0-3 |
| 时间常量 | `wb_core::time::TimeConsts`（`time.rs:117-133`：TICKS_PER_SECOND=10、YEAR_TICKS=400、MONTH_TICKS=40、DAY_TICKS=240、SEASON_TICKS=100）；`wb_sim::phase`（`phase.rs:14-35` 重新定义 TICKS_PER_SECOND/DT_MS/DAY_TICKS/TICKS_PER_YEAR/MONTH_TICKS/TICKS_PER_SEASON）；`wb_save::replay`（`replay.rs:51-55 TICK_HZ=10/DT_MS=100/TICKS_PER_YEAR=400`）；`wb_sim::life::roster`（`roster.rs:30-34 YEAR_TICKS/SEASON_TICKS/MONTH_TICKS`）；`wb_render::lighting`（`lighting.rs:20 DAY_TICKS=240`）；`wb_render::anim`（`anim.rs:19 CELL_M=4.0`） | 仅 `wb_sim::econ::settlement.rs:26` 写成 `TimeConsts::YEAR_TICKS` 别名；其余为硬编码副本 | P0-3 |
| `Cell` | `wb_api::ids::Cell`（`ids.rs:122`，`Ord` 行主序）；`wb_path::types::Cell`（`types.rs:44`，derive `Ord` 列主序）；`wb_world::elem::bridge::CellCoord`（`bridge.rs:25`，u32 x/y） | 同名异序/异宽；跨层转换靠手写 | P0-3 / P1-10 |
| `Layer` | `wb_api::ids::Layer`（3）；`wb_path::types::Layer`（6）；`wb_world::terrain::Layer`（Hot/Warm/Cold/Derived）；`wb_data::schema::creature::TraversalLayer`（6） | 3 vs 6 层冲突 + 重名异义 | P0-3 |
| `Phase` | `wb_core::sys::Phase`（`sys.rs:38`）与 `wb_sim::phase::Phase`（`phase.rs:49`，带 `to_core`/`from_core`，`phase.rs:143/158`） | 双枚举靠转换维持 | P2 |
| `Command` | `wb_api::command::Command`（`command.rs:52`）；`wb_headless::scenario_file::Command`（`scenario_file.rs:99`，`{tick, issuer: String, kind: String, params}`）；`wb_sim::command` 为 `pub use wb_api::{...Command...}`（`command.rs:36`）；`wb_net` 分支亦 `pub use wb_api::...` | headless 场景命令未桥接到强类型 Command；`SimDriver::step(&[scenario_file::Command])` | P1-4 |
| `Q12` | `wb_core::fixed::Q12`；`wb_data::q12::Q12`（`q12.rs`，因 serde 孤儿规则重复，带 `to_core/from_core`） | 有转换但双类型 | P2 |
| `PatchOp` | `wb_data::schema::creature::PatchOp`（`creature.rs:726`）；分支 `feat/i2-wbmod:patch.rs:235 PatchOp`（`PatchOpKind` 176） | 同名不同语义，wb_mod 文档自认待改 `DefPatchOp` | P2 |
| `Writer`/`Reader` | `wb_save::codec`（`codec.rs:14/120`）；分支 `feat/i3-wbnet:codec.rs:10/119` | 二进制读写原语重复 | P2 |
| JSON 解析 | `wb_headless::json::JsonValue`（`json.rs:10`，582 行）；`wb_narrative::value::Value`（`value.rs:18`，`parse_json` 276）；分支 `feat/i5-atlas:atlas/json.rs:15 JsonValue`（553 行） | 三份独立解析器 | P1-11 |
| 调色板 | `wb_render::palette`（`PALETTE: [[u8;3];64]`，`palette.rs:19`，`P60_INDEX=59`/`P60_RGB`/`OUTLINE_RGB`）；分支 `feat/i5-atlas:atlas/palette.rs`（`PALETTE_LEN=64`、`P60: PaletteId`、`P60_RGBA`、`OUTLINE_RGBA`、`WORLD_PALETTE: [Rgba8;64]`） | 同一 64 色两套常量/类型 | P0-4 |
| 动画状态机 | `wb_render::anim`（`anim.rs:37 AnimState`、`116 AnimEventKind`、`158 AnimEvent`、`167 AnimClip`、`465 AnimPlayer`）；分支 `feat/i5-atlas:atlas/anim.rs`（`42 AnimState`、`158 AnimEventKind`、`243 AnimEvent`、`358 AnimDef`、`742 AnimPlayer`） | 同名类型两套实现（3,600 行级重复） | P0-4 |
| 规则 DSL | `wb_data::dsl::atoms`（`atoms.rs:176 Condition`、`434 Effect`；lib.rs 文档称 47+40/50+41 原子）；`wb_sim::ai::rules`（已合并：`rules.rs:267 CondAtom`、`904 Effect`、`932 RuleDef`、`1018 RULES: &[RuleDef]` 44 条常量规则） | `wb_sim::ai` 自建 16 原子 DSL + 常量规则表，未消费 `wb_data::Index`（grep `wb_data::` in `wb_sim/src/ai` = 0） | P1-7 |
| 编年史/事件模型 | `wb_api::EventRef{id}`（`view.rs:202`）；`wb_sim::story::HistoryEvent`/`ChronicleEntry`（`story/chronicle.rs`）；`wb_save::entities::EventRecord`（`entities.rs:115`）；分支 `feat/i6-poli:ChronicleEntry`；分支 `feat/i6-timeline:wb_save::timeline` | 多套并行事件/编年史模型，无共享 `ChronicleView`/`EventStream` trait | P1-11 |
| 硬编码数据表 | `wb_world::gen::biomes::BIOME_RULES: [BiomeRule;26]`（`biomes.rs:340`）、`BIOME_COUNT=26`（`terrain.rs:29`）；`wb_world::elem::table::ELEM_PROPS: [ElemProps;24]`（`table.rs:227`）；`wb_sim::econ::goods::GOOD_COUNT=16`（`goods.rs:19`）、`recipe.rs:38 RECIPE_COUNT=14`、`44 static RECIPES`；`wb_render::audio::table::CUE_TABLE` 270 条（`table.rs` 4,116 行） | 与 `wb_data::{BiomeDef,GoodDef,RecipeDef}`（`schema/content.rs:160/338/421`）和内容包（26 群系 / 16 商品 / 12 配方）双真源 | P1-8 |
| 错误/诊断类型 | 17+：`CoreError`（`wb_core/error.rs:14`）、`WorldError`、`GenError`、`ContentDiagnostic`、`LoadError`/`BuildError`/`ReplayError`（`wb_save/error.rs:71/269`；`replay.rs:736`）、`WheelError`、`FreqTableError`/`FreqIssue`、`LifeAuditError`、`BatchReject`、`SaveError(&'static str)`（`wb_api/command.rs:356`）、`NetError`（分支）、`Diag`（分支）、`AtlasIssue`/`ArtIssue`/`AnimIssue`/`AtlasParseError`/`PaletteError`/`IconIdError`/`JsonError`、`StoryError`、`NarrativeError` 等 | 仅 8 个 impl `std::error::Error`（CoreError/LoadError/BuildError/ReplayError/FreqTableError/WheelError/WorldError/GenError）；`wb_headless`/`wb_app` 用 `String`；`SaveError` 仅 `&'static str` | P1-6 |

### 1.5 超大文件 / god module（src 非测试 >800 行；`cfg(test)` 起始行为内联测试占比）

`find crates -path "*/src/*" -name "*.rs" -not -name "tests.rs" | xargs wc -l` 共 **47 个文件 >800 行**（其中 33 个 >1,000 行、12 个 >1,500 行）。Top（格式：总行 / 内联测试起点 / 非测试约）：

| 文件 | 总行 | 内联测试起点 | 非测试约 | 判定 |
|---|---:|---:|---:|---|
| `wb_render/src/audio/table.rs` | 4,116 | 无 | 4,116 | const 数据表（270 cue）；可接受但应数据化/生成化 |
| `wb_data/src/validate.rs` | 4,056 | 3,979 | **3,978** | **god module**：L1/L2/规则健康/数值 lint 全在一文件 |
| `wb_headless/src/scenario_file.rs` | 1,926 | 1,625 | **1,625** | god module：解析器 + Command/Assertion/EventPattern + ShotSpec |
| `wb_sim/src/freq.rs` | 1,724 | 1,132 | **1,132** | 分频表 + RON 解析 + 校验混在一起 |
| `wb_headless/src/report.rs` | 1,649 | 1,526 | 1,526 | 报告结构 + JSON 序列化 |
| `wb_save/src/container.rs` | 1,611 | 1,068 | 1,068 | 容器头/TOC/SaveBuilder/SaveReader/load 全在一文件 |
| `wb_data/src/index.rs` | 1,580 | 1,530 | 1,530 | 索引 + `eval_cc`/`eval_cond`/`match_event`（规则求值半截在索引文件） |
| `wb_sim/src/life/events.rs` | 1,569 | 无（测试在 tests.rs） | **1,569** | LifeState 的事件方法大杂烩 |
| `wb_sim/src/life/mod.rs` | 1,562 | 54（`mod tests;` 声明） | **~1,508** | LifeState 聚合 + step_* 全在一文件 |
| `wb_data/src/load.rs` | 1,559 | 无 | **1,559** | 读盘 + 解析 + 继承/补丁/变体 + 6 阶段管线 |
| `wb_world/src/elem/table.rs` | 1,544 | 无 | 1,544 | 24 元素属性表（数据表，可接受） |
| `wb_save/src/replay.rs` | 1,536 | 1,094 | 1,094 | NWRP 记录/编解码/ReplaySim/verify 全在一文件 |
| `wb_render/src/audio/director.rs` | 1,493 | 无 | 1,493 | AudioDirector 状态机 |
| `wb_path/src/queue.rs` | 1,483 | 827 | 827 | PathQueue |
| `wb_path/src/astar.rs` | 1,458 | 937 | 937 | A*/SparseJob |
| `wb_core/src/blake3.rs` | 1,365 | 565 | 565 | 自研 BLAKE3（可拆 `blake3/` 子模块） |
| `wb_path/src/spatial.rs` | 1,335 | 747 | 747 | 空间桶/占用 |
| `wb_headless/src/cli.rs` | 1,333 | 948 | 948 | CLI 解析 + 全部子命令执行 |
| `wb_core/src/slotmap.rs` | 1,324 | 654 | 654 | SlotMap |
| `wb_render/src/tiles.rs` | 1,231 | — | ~1,100 | 可见性 + 网格 + blob + LOD + 聚合 + 缩略图 |
| `wb_render/src/anim.rs` | 1,203 | — | ~1,050 | 动画状态机 + 帧表 |
| `wb_world/src/grid.rs` | 1,194 | 699 | 699 | WorldMap |
| `wb_core/src/sys.rs` | 1,185 | 709 | 709 | SystemId 73 + FreqSpec 69 表 |
| `wb_narrative/src/gateway.rs` | 1,152 | — | — | 网关状态机 |
| `wb_data/src/generator.rs` | 1,145 | 无 | 1,145 | 压力数据生成器（基准/测试用却在 lib 中） |
| `wb_world/src/chunk.rs` | 1,127 | 737 | 737 | Chunk/ChunkHot/ChunkMeta |
| `wb_path/src/flow.rs` | 1,106 | 712 | 712 | FlowField |
| `wb_render/src/audio/events_gen.rs` | 1,096 | — | — | 生成的事件子枚举（代码生成物） |
| `wb_world/src/gen/mod.rs` | 1,078 | 78（`mod tests;`） | ~1,000 | 生成管线 17 步编排 |
| `wb_save/src/terrain.rs` | 1,073 | 760 | 760 | 18A/18B/18D 编解码 |
| `wb_save/src/world_hash.rs` | 1,070 | 789 | 789 | world_hash + 轻量 StateHash + PartsHash |
| `wb_world/src/gen/steps_final.rs` | 1,054 | 无 | 1,054 | 终局步骤 + content_hash |
| `wb_render/src/instance.rs` | 1,021 | — | — | 48 B 实例 + 排序 + 合批 |
| `wb_headless/src/runner.rs` | 993 | 828 | 828 | 场景执行 + 断言 |
| `wb_data/src/schema/creature.rs` | 967 | 无 | 967 | CreatureDef 40 字段 + 校验 |
| `wb_world/src/terrain.rs` | 936 | 668 | 668 | TerrainBase + 注册表 |
| `wb_render/src/camera.rs` | 930 | — | — | PixelCamera |
| `wb_sim/src/econ/settlement.rs` | 921 | 646 | 646 | 聚落 |
| `wb_narrative/src/types.rs` | 910 | — | — | 叙述类型 |
| `wb_render/src/lighting.rs` | 905 | — | — | 光照参数 |
| `wb_sim/src/budget.rs` | 895 | 491 | 491 | 预算状态机 |
| `wb_app/src/lib.rs` | 864 | 618 | 618 | AppConfig + DemoWorld + 图集 + SceneFrame + build_scene + run_smoke |
| `wb_world/src/gen/steps_terrain.rs` | 863 | 无 | 863 | 地形生成步骤 |
| `wb_world/src/elem/step.rs` | 855 | 无 | 855 | 元素步进 |
| `wb_sim/src/econ/state.rs` | 853 | 无 | 853 | EconState |
| `wb_core/src/fixed.rs` | 832 | 424 | 424 | Q12 |
| `wb_core/src/rng.rs` | 823 | 376 | 376 | RNG |

新增合并（d422a0c 之后）：`wb_sim/src/ai/rules.rs` 3,303 行、`wb_sim/src/story/event.rs` 2,244 行、`wb_sim/src/story/sift.rs` 1,771 行、`wb_sim/src/ai/claim.rs` 1,553 行，均无内联测试（测试在同目录 tests 或另文件）——`wb_sim` 总行数已从 17.3k 涨到 **38.5k**（+121%），pub 项 1,404，是当前最需要关注"god crate 化"的 crate。`wb_world` 合并 `edit` 后从 19.3k → **27.0k** 行 / 882 pub 项。

### 1.6 循环引用与封装

- crate 级无环（`cargo tree` 实测）。模块级无硬 `use` 环证据。
- 封装问题：`wb_world` 把 `TerrainBase` 字段、`ChunkHot` 列访问器、`WorldMap::write_cell` 暴露给 `wb_save`；`wb_save::Snapshot` 字段全部 `pub`；`wb_world::elem::bridge::TileRead`/`BridgeSink` 只有 `NullBridgeSink` 一个实现，`TileRead` **零实现**（`grep "impl TileRead for"` 无）；`wb_world::gen::validate::HotSource` 只被 `HotColumns`/`MapSource`（生成期内部）实现；`wb_path::PassGrid` 只被 `TestGrid` 实现——真实世界适配器（`WorldMap → PassGrid`）在 main 上不存在（`wb_sim` 未接 `wb_path`）。

---

## 2. 接口可替换性评估（核心）

### 2.1 全仓 `pub trait` 清单（main @ d422a0c，20 个）

| trait | 定义位置 | 生产者 / 实现 | 消费者 | 生产实现？ |
|---|---|---|---|---|
| `WorldView: Send + Sync` | `wb_api/src/view.rs:215` | `wb_app::DemoWorld`（`wb_app/lib.rs:235`）、`wb_render::tiles::TestWorld`（测试，`tiles.rs:793`）、`wb_render/examples/bench_render.rs:42` | `wb_render::tiles::build_chunk_mesh(&dyn WorldView)`（`tiles.rs:462`）、`wb_app::build_scene`（间接经 `DemoWorld` 具体类型） | ❌ 无真实实现（仅 Demo/测试） |
| `ViewSource` | `wb_api/src/view.rs:80` | 仅 `wb_api` 测试 `DummySource`（`wb_api/lib.rs:118`） | 无（grep 除 `wb_api` 外 0 命中） | ❌ 零实现 |
| `PowerHandler` | `wb_api/src/power.rs:140` | 仅 `DummyPower`（`wb_api/lib.rs:160`） | 无 | ❌ 零实现 |
| `HookHost` | `wb_api/src/command.rs:265` | 仅 `DummyHook`（`wb_api/lib.rs:198`） | 无 | ❌ 零实现（为 deferred `wb_script` 预留） |
| `SnapshotSource` | `wb_api/src/command.rs:368` | `wb_save::fixture::TestSim`（`fixture.rs:458`，测试夹具） | 无 | ❌ 零生产实现 |
| `SaveSectionProvider` | `wb_api/src/command.rs:381` | 仅 `DummySections`（`wb_api/lib.rs:251`） | 无（`wb_save::SaveBuilder` 不消费它） | ❌ 零实现 |
| `SectionWriter` | `wb_api/src/command.rs:362` | 仅 `DummyWriter`（`wb_api/lib.rs:239`） | 无 | ❌ 零实现 |
| `Digest32` | `wb_core/src/hash.rs:126` | `wb_core::blake3::Hasher`、`wb_save::blake3::Hasher`（`blake3.rs:360`）、`wb_net` 分支 `PlaceholderDigest32` | `wb_core::hash`、`wb_save` | ✅ 有 |
| `SimDriver: Sized` | `wb_headless/src/driver.rs:192` | `wb_headless::toy::ToyDriver`（`toy.rs:126`） | `execute_scenario<D: SimDriver>`（`runner.rs:350`）、`run_bench_one<D>`/`run_bench<D>`（`bench.rs:229/336`） | ❌ 仅 Toy（无真实内核适配器；全分支搜索无 `impl SimDriver` 于 `wb_sim`） |
| `PassGrid` | `wb_path/src/grid.rs:127` | `TestGrid`（`grid.rs:242`） | `wb_path::astar/flow/queue` | ❌ 无 `WorldMap` 适配器 |
| `ReplaySim: Sized` | `wb_save/src/replay.rs:662` | `wb_save::fixture::TestSim`（`fixture.rs:472`）、分支 `feat/i6-pipeline-roundtrip:tests/full_stack.rs` 的 `PipelineSim`（仅测试） | `ReplayFile::verify`（`replay.rs:815`）、`record_replay`（`replay.rs:1037`） | ❌ 仅测试夹具 |
| `FreqSpecExt` | `wb_sim/src/freq.rs:273` | `wb_core::sys::FreqSpec` | `wb_sim::freq` | ✅ 内部 |
| `SystemExecutor` | `wb_sim/src/schedule.rs:20` | 闭包 blanket impl（`schedule.rs:28`） | `Scheduler::run_tick` | ✅ 通用 |
| `PhaseObserver` | `wb_sim/src/schedule.rs:35` | `NoopObserver`（`schedule.rs:53`）、测试 `Recorder`（467） | `Scheduler` | ✅ 通用 |
| `BridgeSink` | `wb_world/src/elem/bridge.rs:354` | `NullBridgeSink`（`bridge.rs:380`） | `wb_world::elem::step` | ⚠️ 仅空实现 |
| `TileRead` | `wb_world/src/elem/bridge.rs:468` | **无任何实现** | `elem` 桥接占位 | ❌ 零实现 |
| `HotSource` | `wb_world/src/gen/validate.rs:77` | `HotColumns`/`MapSource`（`validate.rs:114/164`） | 生成校验器 | ✅ 内部 |
| `NarratorProvider` | `wb_narrative/src/provider.rs:136` | `TemplateNarrator`/`StubNarrator`（`wb_narrative`） | `NarrativeGateway` | ✅ 内部 |
| `AudioBackend` | `wb_render/src/audio/backend.rs:19` | `NullBackend`（`backend.rs:155`） | `AudioDirector::flush(&mut impl AudioBackend)`（`director.rs:1396`） | ⚠️ 仅记录型空后端（KiraBackend 待 wb_app） |
| `EditObserver` | `wb_world/src/edit/op.rs:1059` | （wb_world::edit 合并引入） | `wb_world::edit` | 内部 |
| 分支未合并 | `NetPeer`（`feat/i3-wbnet:peer.rs:230`）、`BranchDelta`（`feat/i6-timeline:branch.rs:258`） | — | — | — |

### 2.2 任务点名接口逐项判定

| 接口 | 状态 | 证据 | 结论/最小改法 |
|---|---|---|---|
| `SimDriver` | **半成品（错位）** | 定义在 `wb_headless/src/driver.rs:192`；签名 `init(seed, &SimParams)->Self`、`step(&mut self, tick: u64, cmds: &[scenario_file::Command])->StepReport`、`state_hash()->u64`、`metrics()->Vec<(String,i64)>`；CLI 硬编码 `execute_scenario::<ToyDriver>`（`cli.rs:829`）、`run_bench::<ToyDriver>`（`cli.rs:881`）；`driver.rs:5` 与 `lib.rs:34` 自认"真实 `wb_sim::Simulation` 适配器未落地"；全分支无 `impl SimDriver for <wb_sim 类型>` | ① 移到 `wb_api`（或新建 `wb_api::driver`），否则 `wb_app` 不能用（`wb_app` 禁止依赖 `wb_headless`）；② `step` 改吃 `&[wb_api::Command]` 并回传 `Receipt`/`StateHash`；③ `state_hash()->u64` 与 `wb_api::StateHash`（296 B）冲突，应返回 `StateHash` 或分 `light_hash`/`full_hash` 两方法；④ 由 `wb_sim::Simulation` 实现，`wb_headless` 加 `--driver real` |
| `ContentSource` | **缺失**（有事实载体） | `wb_data::load::SourceSet`（`load.rs:292`，纯内存 `(path, text)` 列表）+ `load_sources(&SourceSet)`（1453）+ `load_dir(Path)`（1461，直接 `std::fs`）；`read_dir`（400）7 处 fs；无 trait；`wb_mod` 分支 `ModSource::from_dir`（`overlay.rs:99`）也直接 fs | 定义 `trait ContentSource { fn read(&self) -> io::Result<SourceSet> }`（`wb_data` 内），实现 `DirSource` / `MemSource` / `ZipSource` / `EmbeddedSource`；`wb_mod` 以 `SourceSet` 叠加 overlay；把 `load_dir`/`read_dir` 标注为 host 适配器 |
| `SaveCodec` / `ReplayStore` | **缺失**（有半边界） | `wb_save` 全是具体类型：`SaveBuilder`（`container.rs:128`）、`SaveReader`（555）、`load(bytes,&LoadOptions)`（998）、`verify_bytes`（945）；`ReplayFile::encode/decode/verify`（`replay.rs:389/443/815`）、`ReplayRecorder`（256）；**唯一 trait 是 `ReplaySim`**（662，模拟侧）；`wb_api::{SaveSectionProvider, SectionWriter, SnapshotSource}` 已声明但 `SaveBuilder` 不消费（直接 `&WorldMap`/`&[TestEntity]`/`&[EventRecord]`，`container.rs:145/163/169`） | ① `SaveSectionProvider`/`SectionWriter` 接入 `SaveBuilder`/`SaveReader`（模拟段经 trait 注入），`Snapshot` 不再硬绑 `WorldMap`/`TestEntity`；② 若需换格式/流式/网络快照，加 `trait SaveCodec { fn encode(&self, &dyn SnapshotSource)->Result<Vec<u8>>; fn decode(&self, &[u8])->... }`（可放 `wb_save` 或 `wb_api`）；③ `ReplayStore`（落盘/读取/列举 keyframe）在 `wb_save` 加 trait + `FsStore`/`MemStore` |
| `Renderer` / 帧数据输出 | **半成品（数据契约在，trait 缺失）** | `wb_render` 输出 CPU 数据：`WbInstance` 48 B（`instance.rs:66`）、`BatchPlan`（340）、`InstanceBuilder`（447）、`ChunkMeshData`（`tiles.rs:428`）、`LightingUniforms`（`lighting.rs:487`）、`UiInstance` 40 B（`ui.rs:387`）、WGSL 文本常量（`shaders.rs:11-20`）；`wb_app/lib.rs:454 SceneFrame { camera, visible_chunks, instances, plan, tile_mesh_vertices, lighting }` 在 app 层；`wb_app/main.rs:150-185` 逐实例 spawn Bevy `Sprite`；无 `Renderer` trait | ① 把 `SceneFrame`/`RenderFrame` 下沉到 `wb_render`（纯数据，无 Bevy）；② 定义 `trait RenderBackend { fn submit(&mut self, frame: &RenderFrame, atlas: &AtlasData); fn resize(...); }`，`wb_app` 的 `bevy_main` 作为 `BevyBackend` 实现；③ 光照/自定义 pipeline（`Open-3`）接入后同一 trait |
| `UiBackend` / UI screen 注册表 | **缺失** | `wb_render/src/ui.rs`（561 行）只有布局几何/常量：`UiRect:45`、`Anchor:110`、`SafeArea:170`、`UiScale:209`、`UiLayout:238`（仅 `desktop(1440×900)`）、`PixelFontMetrics:311`、`measure_text:333`（8×8/16×16 占位）、`UiInstance:387`；无 widget/screen/panel/theme/i18n/input；`wb_app` 零 UI 代码（grep `theme|i18n|locale|screen|panel` 仅命中 CLI `--screenshot`）；`wb_api::ui` 类型零生产消费者 | 见 §3 推荐模块树与接口草案（AppShell/ScreenStack/PanelRegistry/UiBackend/UiNode/UiIntent/Theme/LocaleTable/InputMap/ViewModel） |
| `AudioBackend` | **已有 trait + 空后端；未接线** | `wb_render/src/audio/backend.rs:19`：`start(voice, asset_key: &str)` / `stop(voice)` / `set_volume(bus, q12)` / `fade(voice, target_q12, ticks)`；`NullBackend:95` 记录调用；`AudioDirector::flush(&mut impl AudioBackend, tick)`（`director.rs:1396`）；`AudioDirector` 有 `play_cue:546`/`on_event:1033`/`update_music:1064`/`set_paused:1280`/`reset_for_load:1311`；`wb_app` 无 audio 引用（grep 0）；`audio/` 目录零 `wb_api`/`wb_core` 引用 | ① `wb_app` 实现 `KiraBackend`（或 `cpal`）并接线；② trait 返回 `Result<(), AudioError>` 或至少注释失败语义；③ 资产键 `&str`→`AssetId`（经 `AssetSource` 解析 `sound_defs.ron`）；④ 加 `AudioEventSource` 适配器（`FxEvent`/`EventRef`/Chronicle → `AudioEvent`） |
| `InputBackend` | **缺失** | `wb_app/main.rs` 无任何 `ButtonInput`/`KeyCode`/`MouseWheel`/`CursorMoved`（grep 0）；`wb_api::ui::{Tool,ToolKind,Pickable,PickTarget}` 仅类型 | `trait InputBackend { fn poll(&mut self) -> Vec<InputEvent>; }` + `InputMap`（action↔键位）+ `InputEvent → UiIntent/工具状态`；Bevy 实现读取 `ButtonInput`/`MouseWheel`/`CursorMoved` |
| `AssetSource` | **缺失** | `wb_app/lib.rs:359 generate_atlas()` 程序化生成 512² RGBA8、`default_atlas()` `OnceLock`（470）；`wb_render::atlas` main 仅 216 行 UV/预算（`atlas.rs:17/55/96/110/119`）；无 PNG 解码/字体/音频文件加载；分支 `feat/i5-atlas` 有元数据/注册表层但无 trait 且与 main 冲突 | `trait AssetSource { fn read(&self, path: &str) -> Option<Vec<u8>>; fn list(&self, prefix: &str) -> Vec<String>; }`；`DirAssetSource`/`EmbeddedAssetSource`/`ZipAssetSource`；PNG/字体/OGG 解码在 `wb_app` 适配层；atlas 元数据（`AtlasMeta`/`SpriteRegistry`）归 `wb_render::atlas` |
| `EventStream` / `Chronicle view` | **缺失且多模型并行** | `wb_api::view::EventRef{id}`（`view.rs:202`）占位；`FrameDelta.fx: Vec<FxEvent>`（`view.rs:58-76`）无生产者；`wb_sim::story` 已合并（`story/chronicle.rs`、`story/event.rs` `HistoryEvent` 2,244 行、`story/observer.rs`）；`wb_sim::poli` 分支 `ChronicleEntry`（`poli/mod.rs:774`）；`wb_save::entities::EventRecord`（`entities.rs:115`）；`feat/i6-timeline` 分支 `wb_save::timeline`（KeyframeIndex/TimelineScrubber/`BranchDelta`） | 在 `wb_api` 定义 `trait ChronicleView { fn recent(&self, n: u32) -> Vec<ChronicleItem>; fn by_tick(&self, from: Tick, to: Tick) -> Vec<ChronicleItem>; fn by_entity(&self, id: PermId) -> Vec<ChronicleItem>; }` + 单一 `ChronicleItem` 类型（id/tick/kind/importance/subject/actors/cell/text_key），供 UI-SCR-09/17、narrative、timeline 共用；`wb_sim::story` 与 `wb_save::timeline` 只读该视图 |
| `WorldView` / `Snapshot`（渲染只读） | **已有且被正确使用，但字段太窄** | `wb_api::view::WorldView`（`view.rs:215`）6 方法：`tile(Cell)->TerrainView`、`entity(PermId, EntityKind)->Option<EntityView>`、`in_rect`、`in_radius`、`settlement_summary`、`visible_chunks`；`TerrainView`（`view.rs:112`）与 16 B 热层一一对应；`EntityView`（`view.rs:149`）仅 `{id, kind, pos, hp_q, flags}`；`wb_render/tiles.rs:18` 只 import `wb_api` 类型、`build_chunk_mesh(view: &dyn WorldView)`（462）——**方向正确**；`wb_app::build_scene(camera, world: &DemoWorld)`（`lib.rs:476/481`）却是具体类型而非 `&dyn WorldView` | ① `EntityView` 加性扩展：`species`/`sprite_id`（或 art key）、`facing`、`anim_state`/`anim_tick`、`hp_q` 已有、`owner`、`status_bits`、`scale`；② 加 `fn chunk_tiles(&self, coord: ChunkCoord) -> ChunkTileBuf`（或 `tile_row`）避免逐格 `dyn` 调用（当前 `build_chunk_mesh` 每块 33×33 次 `view.tile()`，`tiles.rs:451/732`）；③ 加 `fn revision(&self) -> u64` 供脏块/缓存失效；④ `wb_app::build_scene*` 泛化为 `world: &dyn WorldView`；⑤ `ViewSource` 由 `Simulation` 实现（`snapshot`/`frame_delta`/`epoch`），`FrameDelta` 加 `terrain_revision`/`entity_revision` 或按块版本 |

### 2.3 依赖方向与 Bevy 泄漏检查

- **方向正确**：`wb_render → wb_api → wb_core`；`wb_render` 不依赖 `wb_sim`/`wb_world`/`wb_save`/`wb_path`（Cargo.toml 与 `lib.rs:31-33` 声明一致；`cargo tree` 实测）；`wb_sim` 不依赖 `wb_save`/`wb_net`/`wb_mod`/`wb_narrative`/`wb_render`；`wb_save` 不依赖 `wb_sim`/`wb_render`；`wb_headless` 不依赖 bevy/`wb_render`/`wb_app`；`wb_world`/`wb_path`/`wb_data`/`wb_core`/`wb_api` 零引擎依赖。
- **Bevy 泄漏**：无。`grep -rn bevy crates --include=*.rs` 仅命中 `wb_app/src/main.rs`（`#[cfg(feature="bevy_view")] mod bevy_main`，第 46-249 行）与 `wb_app/src/lib.rs` 文档注释、`wb_render/src/lib.rs` 文档注释；`wb_render` 无 `bevy`/`wgpu`/`winit`/`kira` 依赖。`wb_app/Cargo.toml` 的 bevy features 列表为 `bevy_asset/bevy_winit/bevy_window/bevy_camera/bevy_render/bevy_core_pipeline/bevy_sprite/bevy_sprite_render/bevy_image/bevy_color/bevy_log/bevy_state/png/multi_threaded/std`——**尚无 `bevy_ui`/`bevy_text`/`bevy_input`/`bevy_egui`**，做 UI 需按需追加并更新 CI `deps` 白名单（当前 `deps` job 的 `normal_third_party` 白名单不含 bevy，可选 job 待补）。
- **轻微反向/绕路**：`wb_narrative → wb_save`（`hash.rs:27` `wb_save::blake3::hash`）只为哈希——`wb_core::blake3` 已合并到 main，应切换并删除对 `wb_save::blake3` 的依赖；`wb_data → blake3` 外部 crate 同理可切 `wb_core::blake3`（可去掉第三方依赖与 CI 白名单条目）。
- **`wb_render`/`wb_app` 当前分离（分支已合并入 main）是否合理**：**合理**。`wb_render` 保持纯 CPU 数据 + WGSL 文本，可无头测试（94+ 测试）、可被未来 wgpu/其他引擎复用；`wb_app` 承担 Bevy 资源/窗口/截图。代价：`wb_render` 现为 18,277 行（`audio` 占 11,148 行，61%），职责从"渲染契约"扩成"渲染 + 音频导演 + 图集元数据 + UI 布局"；建议把音频子模块视为"表现层数据"独立目录（短期）或未来按 R0 评审拆 `wb_audio`/feature（长期，非本轮必须）。

### 2.4 未来替换成本估算（基于当前代码形态）

| 替换目标 | 当前改动面 | 成本 | 说明 |
|---|---|---|---|
| 替换 Bevy → wgpu/其它渲染后端 | 重写 `wb_app/src/main.rs`（249 行，其中 Bevy 约 150 行）+ 新增 `RenderBackend` 实现；`wb_render` 零改动 | **低–中** | 因 `wb_render` 零引擎依赖；缺 `RenderBackend` trait 与 `SceneFrame` 下沉，需先补契约 |
| 替换 egui / 换 UI 工具库 | 当前无任何 UI 代码 → 成本取决于先建什么；若按 §3 的 `UiBackend` 抽象建，换后端只换 `UiBackend` 实现 | **低（若现在建抽象）/ 高（若直接写死在 main.rs）** | 现在正是建 `UiBackend`/`UiNode` 抽象的最低成本窗口 |
| 替换音频后端（Kira → cpal/其它） | 实现 `AudioBackend` 4 个方法（`backend.rs:19`）+ `wb_app` 接线；`AudioDirector` 零改动 | **低** | 唯一缺口：无错误返回、资产键为 `&str`、无 `AudioEventSource` 映射 |
| 替换输入后端 | 无抽象 → 需先建 `InputBackend`/`InputMap` | **中** | 目前零输入处理 |
| 替换存档格式/加编解码器 | `wb_save` 1,611 行 `container.rs` + 1,073 行 `terrain.rs` + `world_hash.rs` 直接绑 `WorldMap`/`TerrainBase`；无 `SaveCodec`/`WorldSnapshot` trait | **高** | 需先抽 `SaveSectionProvider`/`SnapshotSource`/`WorldSnapshot`，否则换格式要动 `wb_world` 布局与 hash |
| 替换渲染数据源（DemoWorld → 真实 `Simulation`） | `wb_app::build_scene` 参数是 `&DemoWorld`（`lib.rs:476/481`）；`WorldView` 已够 tile 渲染但 `EntityView` 太窄；无 `Simulation`/`ViewSource` | **高（当前）/ 中（补 Simulation + ViewSource 后）** | 关键路径 P0-1 |
| 替换模拟内核（换 AI/规则/寻路实现） | `wb_sim` 各子系统独立、无统一 trait 门面；`SimDriver`/`ViewSource`/`PowerHandler`/`SaveSectionProvider` 均未接线；规则引擎有两套 DSL | **高** | 先做 `Simulation` 聚合 + 端口接线，再谈替换 |

---

## 3. UI 模块化（结合 U38/U40 高画面要求与可替换性）

### 3.1 现状盘点（main 与各分支）

| 维度 | 现状 | 证据 |
|---|---|---|
| AppShell / 应用状态机 | **无**。`wb_app` 只有 `AppConfig`（`lib.rs:66`）、`parse_args`（108）、`run_smoke`（592）与 Bevy `Startup setup` + `Update drive`（`main.rs:98-99`）；`drive` 只做帧计数与截图（`main.rs:197-249`） | `wb_app/src/lib.rs`、`main.rs` |
| Screen 栈 / 页面切换 | **无**。无 `Screen`/`ScreenId`/栈/转场；`GAME_DEV_REQUIREMENTS` 列 UI-SCR-01…31（P0：01/02/03/04/05/06/08/12/15/17；P1：07/09/10/11/14/18/21/22/26/27/28/29；P2：13/16/19/20/23/24/25/30/31）全部未实现 | `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md:30-382`；`grep Screen` 于 `wb_app`/`wb_render/src/ui.rs` 无命中 |
| Panel / 面板注册表 | **无**。`wb_render::ui::UiLayout`（`ui.rs:238`）只有 6 个固定区域矩形（顶栏 40 / 左 160 / 右 360 / 底 56 / 小地图 200 / 提示条 28 / 视口），无面板抽象/插槽/可见性/优先级 | `wb_render/src/ui.rs:238-310` |
| 主题（Theme） | **无**。仅有 `wb_render::palette::UI_TOKENS: [[u8;3];9]`（`palette.rs:96`）与 `PALETTE` 64 色；无语义 token（背景/边框/文本/强调/禁用/悬停）与主题切换 | `palette.rs`、`ui.rs` |
| i18n | **无**。`wb_api::content::LocaleKey`（`content.rs`）只是 `String` newtype；`wb_data` 无 locales 加载；`wb_narrative` 与 `wb_headless` 无本地化表；内容分支有 `locales/*.ron`（`feat/content-batch2` 示例）但无加载器 | `grep -rn "i18n\|Locale" crates` 仅类型名 |
| 输入映射（InputMap） | **无**。`wb_app/main.rs` 无输入系统；`wb_api::ui::{Tool, ToolKind, Pickable, PickTarget}` 仅数据契约 | `main.rs` 全文 grep 0 命中 |
| ViewModel → View 单向流 | **无**。`wb_app::build_scene_with_atlas` 直接把 `DemoWorld` + `PixelCamera` 变成 `WbInstance`；无视图模型层、无节流刷新（`ui.rs:19 HUD_REFRESH_MS=125` 只是常量） | `wb_app/lib.rs:481-590` |
| 命令/Intent 回流 | **无 UI 侧**。`wb_api::CommandKind` 仅 `Power(PowerOp)`（`command.rs:43-46`）；`Intent`/`IntentKind`（`command.rs:101/147`）为 AI/脚本白名单意图，无 UI 生产者；`wb_headless::scenario_file::Command` 是字符串命令 | `command.rs` |
| 调试/开发者面板 | **无**。`wb_api::ui::{DebugPanel, DebugPanelId, DebugRow}`（`ui.rs:204-231`）零消费者 | grep 确认 |
| 覆盖层 / 小地图 | **无**。`wb_api::ui::{OverlayId, OverlayLayer, OverlayData}`（`ui.rs:43/117/125`）仅占位；`wb_render::tiles::bake_thumbnail` 存在（`tiles.rs`）但未被 UI 使用 | — |
| Bevy 依赖 | `wb_app` 的 `bevy_view` feature 默认关闭；features 无 `bevy_ui`/`bevy_text`/`bevy_input`/`bevy_egui` | `wb_app/Cargo.toml:20-41` |

**结论**：UI 侧目前是"零骨架 + 两个底层契约文件（`wb_render::ui` 布局几何、`wb_api::ui` 数据占位）"。U38/U40 的"高画面要求 + 可替换"在 UI 上尚未起步；此时**先立 trait/模块边界、再填 31 个页面**的边际成本最低。

### 3.2 推荐 `wb_app` 模块树（仅设计，不写代码）

```text
crates/wb_app/src/
  main.rs                 # 入口：CLI/feature gate；构建 BackendBundle + AppShell::run
  lib.rs                  # 仅重导出公共装配 API（pub use app::*; pub use sim_bridge::*; ...）
  app/
    mod.rs                # AppShell：生命周期、主循环、时间累加、错误边界
    state.rs              # AppState { Boot, MainMenu, Loading, InGame, Paused, Replay, ... }
    screen_stack.rs       # ScreenStack：push/pop/replace + 转场；ScreenId 注册
    screen.rs             # trait Screen（见 3.3）
  screen/
    mod.rs                # ScreenRegistry：ScreenId → Box<dyn Screen> 工厂/实例
    boot.rs               # UI-SCR-01 启动/加载
    main_menu.rs          # UI-SCR-02
    new_world.rs          # UI-SCR-03
    in_game.rs            # UI-SCR-04 HUD 宿主（组合各 Panel）
    powers.rs             # UI-SCR-05 神力面板
    inspector.rs          # UI-SCR-06 检查器
    minimap.rs            # UI-SCR-07
    timeline.rs           # UI-SCR-08 / 19
    chronicle.rs          # UI-SCR-09 / 17
    ecology.rs            # UI-SCR-10
    settings.rs           # UI-SCR-11 / 26 / 27
    saves.rs              # UI-SCR-12
    mod_manager.rs        # UI-SCR-13
    tutorial.rs           # UI-SCR-14 / 15
    debug.rs              # UI-SCR-16
    pause.rs              # UI-SCR-18
    multiplayer.rs        # UI-SCR-20
    gallery.rs            # UI-SCR-21 / 22
    ...（其余 P2 页面按需）
  panel/
    mod.rs                # PanelRegistry + PanelSlot + PanelId
    panel.rs              # trait Panel（见 3.3）
    power_palette.rs      # 神力/笔刷选择
    layer_switcher.rs     # 覆盖层切换（OverlayId）
    time_controls.rs      # 暂停/倍速/日期
    inspector_panel.rs
    minimap_panel.rs
    notification_panel.rs # 事件/toast
    chronicle_panel.rs
    debug_panel.rs        # 调试/性能面板
  ui/
    mod.rs                # UiBackend trait + UiNode/UiFrame/UiOutput（见 3.3）
    bevy_ui_backend.rs    # 默认实现：UiNode → bevy_ui/bevy_text（feature bevy_view）
    egui_backend.rs       # 可选调试/替代实现（feature egui）
    widget.rs             # Button/Label/List/Slider/Toggle/Tooltip/Icon/Progress 的纯数据节点
    layout.rs             # 复用 wb_render::ui::{UiLayout, UiRect, Anchor, SafeArea, UiScale, measure_text}
  view_model/
    mod.rs                # ViewModelBuilder：WorldView + FrameDelta + ChronicleView → 各 VM（无 Bevy 类型，可无头测试）
    hud.rs / inspector.rs / powers.rs / minimap.rs / chronicle.rs / settings.rs ...
  intent/
    mod.rs                # UiIntent 枚举 + IntentRouter + CommandBuilder
    router.rs             # UiIntent → wb_api::Command/PowerOp/AppAction；唯一创建 Command 的地方
  input/
    mod.rs                # InputBackend trait + InputMap + InputEvent/InputAction
    bindings.rs           # 默认键位（Enter/N/O/Esc/Space/滚轮/拖拽）
    bevy_input.rs         # Bevy 实现（ButtonInput/MouseWheel/CursorMoved）
  theme/
    mod.rs                # Theme（语义 token）+ ThemeId + 内置主题；从 wb_render::palette 派生
  i18n/
    mod.rs                # LocaleId、LocaleTable（LocaleKey→String）、tr(key, args)、fallback 链
  sim_bridge/
    mod.rs                # SimHost trait（见 3.3）+ LocalSimHost（feature 接 wb_sim）+ ReplaySimHost
    driver.rs             # SimDriver 适配（若 SimDriver 上移 wb_api）
  audio/
    mod.rs                # AudioHost：AudioDirector + AudioBackend 实现（KiraBackend）+ AudioEventSource 适配
  assets/
    mod.rs                # AssetSource trait + DirAssetSource / EmbeddedAssetSource / ZipAssetSource
    atlas_loader.rs       # AtlasMeta/AtlasData/PNG 解码（边界层）
    font_loader.rs / sound_loader.rs
  dev/
    mod.rs                # DemoWorld、dev 面板、screenshot/smoke 工具（从 lib.rs 根迁出）
```

原则：**`lib.rs` 只做重导出；`dev/` 放演示与夹具；`view_model/`、`screen/`、`panel/` 不 import `bevy::*`；`intent/` 是唯一产生 `wb_api::Command` 的地方；`sim_bridge/` 是唯一接触 `wb_sim` 的地方（且只经 `wb_api` trait/门面）；`ui/` 是唯一接触具体 UI 后端（bevy_ui/egui）的地方。**

### 3.3 接口草案（设计；均为新增契约，不写实现）

```rust
// ---- 单向数据流：Sim → ViewModel → Screen/Panel → UiNode → UiBackend ----
// ---- 回流：InputBackend → InputMap → UiIntent → IntentRouter → Command → SimHost ----

pub trait SimHost {                          // 放在 wb_api（或 wb_app::sim_bridge 并 re-export）
    fn snapshot(&self) -> Arc<dyn wb_api::WorldView>;
    fn frame_delta(&self, since_seq: u64) -> Option<wb_api::FrameDelta>;
    fn epoch(&self) -> u64;
    fn tick(&self) -> wb_core::Tick;
    fn submit(&mut self, cmd: wb_api::Command) -> wb_api::Receipt; // 或进 CommandOutbox
    fn advance(&mut self, ticks: u32);
    fn state_hash(&self) -> wb_api::StateHash;
    fn save(&mut self, opts: &SaveOptions) -> Result<SaveMeta, AppError>;
    fn load(&mut self, bytes: &[u8]) -> Result<(), AppError>;
}

pub trait Screen: Send {
    fn id(&self) -> ScreenId;
    fn on_enter(&mut self, ctx: &mut ScreenCtx);   // 订阅/初始化 ViewModel
    fn on_exit(&mut self, ctx: &mut ScreenCtx);
    fn update(&mut self, vm: &ViewModelSet, tick: wb_core::Tick); // 纯状态更新（节流 125ms）
    fn view(&self, vm: &ViewModelSet, theme: &Theme, tr: &LocaleTable) -> Vec<UiNode>;
    fn on_intent(&mut self, intent: UiIntent) -> ScreenAction; // None/Handled/Push/Pop/Replace
}

pub trait Panel: Send {
    fn id(&self) -> PanelId;
    fn slot(&self) -> PanelSlot;                    // TopBar/LeftDock/RightDock/BottomBar/Overlay
    fn visible(&self, vm: &ViewModelSet) -> bool;
    fn view(&self, vm: &ViewModelSet, theme: &Theme, tr: &LocaleTable) -> Vec<UiNode>;
    fn on_intent(&mut self, intent: UiIntent) -> bool; // 是否消费
}

pub trait UiBackend {
    fn begin_frame(&mut self, layout: &wb_render::ui::UiLayout, theme: &Theme);
    fn draw(&mut self, nodes: &[UiNode], tr: &LocaleTable);
    fn end_frame(&mut self) -> UiOutput; // { intents: Vec<UiIntent>, hovered: Option<WidgetId>, consumed: bool }
}

pub enum UiNode {
    Window { id: WidgetId, rect: UiRect, title: LocKey, children: Vec<UiNode> },
    Button { id: WidgetId, label: LocKey, icon: Option<IconId>, enabled: bool, hint: Option<LocKey>, action: UiIntent },
    Label { text: TextSource, style: TextStyle },          // TextSource: LocKey | Literal(String) | Number(i64)
    List { id: WidgetId, items: Vec<ListItem>, selected: Option<usize> },
    Slider { id: WidgetId, value_q12: i32, min: i32, max: i32, action: UiIntent },
    Toggle { id: WidgetId, on: bool, action: UiIntent },
    Icon { icon: IconId, rect: UiRect, tint: ThemeColor },
    Progress { value_q12: i32, color: ThemeColor },
    Tooltip { text: LocKey },
}

pub enum UiIntent {
    CastPower { power: wb_api::PowerId, center: wb_api::Cell, radius: u16, strength: u16, aim: wb_api::Aim, params: [i32; 4] },
    SetTool(wb_api::ui::ToolKind),
    SelectEntity(wb_api::PermId),
    SelectCell(wb_api::Cell),
    SetOverlay(Option<wb_api::ui::OverlayId>),
    OpenScreen(ScreenId), CloseScreen, Back,
    Pause, SetSpeed(u8), StepOnce,
    Save, SaveAs(String), Load(String), NewWorld(NewWorldParams),
    SetLocale(LocaleId), SetTheme(ThemeId), SetQuality(QualityTier),
    Custom { id: u16, args: [i32; 4] },   // 数据驱动扩展（面板/Mod 页）
}

// 注：IntentRouter 将 UiIntent::CastPower 等映射为 wb_api::Command { seq, commit_tick, issuer: Issuer::Local, kind: CommandKind::Power(PowerOp{..}) }
// 需要 CommandKind 扩展：TimeControl/SetSpeed/Pause/Save/Order/Spawn/Edit/SetTool...（只增不改）

pub trait InputBackend { fn poll(&mut self) -> Vec<InputEvent>; }
pub enum InputEvent { Key { code: KeyCode, pressed: bool, mods: Mods }, Wheel { dy: i32, cursor: (f32, f32) }, Pointer { pos: (f32, f32), button: u8, pressed: bool }, CursorMoved { pos: (f32, f32) } }
pub struct InputMap { /* action → Vec<KeyChord>；可存 RON，支持重绑定 */ }

pub trait AssetSource {
    fn read(&self, logical_path: &str) -> Option<Vec<u8>>;
    fn list(&self, prefix: &str) -> Vec<String>;
}

pub trait RenderBackend {
    fn prepare_atlas(&mut self, atlas: &AtlasData);
    fn submit(&mut self, frame: &RenderFrame, ui: &[wb_render::ui::UiInstance]);
    fn present(&mut self);
    fn resize(&mut self, size: (u32, u32));
}

pub trait ChronicleView {                    // 放 wb_api；wb_sim::story 实现，wb_save::timeline 只读
    fn recent(&self, n: u32) -> Vec<ChronicleItem>;
    fn range(&self, from: wb_core::Tick, to: wb_core::Tick, filter: &ChronicleFilter) -> Vec<ChronicleItem>;
    fn by_subject(&self, subject: wb_api::TargetRef) -> Vec<ChronicleItem>;
}

pub struct ViewModelSet { hud: HudVm, inspector: Option<InspectorVm>, powers: PowerPaletteVm,
                          minimap: MinimapVm, chronicle: ChronicleVm, overlays: OverlayState,
                          time: TimeVm, toast: Vec<ToastVm> }
// ViewModelBuilder::build(view: &dyn WorldView, delta: Option<&FrameDelta>, chronicle: &dyn ChronicleView, ui_state: &UiState) -> ViewModelSet
// 节流：HUD 125ms、小地图地形 1s/覆盖层 100ms、覆盖层烘焙 5s（常量已在 wb_render::ui:19-25）
```

**HUD 与 Sim 解耦要点**：
1. Screen/Panel 只读 `ViewModelSet`（纯整数/Q12/字符串键），不持 `&World`、不调用 `wb_sim`；`ViewModelBuilder` 是唯一读 `WorldView`/`FrameDelta`/`ChronicleView` 的地方（可无头测试，输入假 `WorldView`）。
2. 所有写操作经 `UiIntent` → `IntentRouter` → `wb_api::Command` → `SimHost::submit`；UI 永不直接改世界。
3. 每个 Screen/Panel 独立文件 + 在 `ScreenRegistry`/`PanelRegistry` 注册一行；替换/新增页面不改其它模块（满足 U38/U40"方便替换更新"）。
4. `UiBackend` 隔离 bevy_ui/egui；`Theme`/`LocaleTable` 为纯数据可热加载；`UiNode` 用 `LocKey` 而非硬编码文案，支持 zh-CN/en 切换（UI-SCR-26）。
5. 输入：`InputBackend → InputEvent → InputMap(InputAction) → 当前 Screen/Panel 的 on_intent(UiIntent)`；相机平移/缩放由 `AppShell` 处理（滚轮/拖拽/捏合），经 `PixelCamera`（`wb_render::camera`）而非 UI。

---

## 4. 扩展点与演进代价

### 4.1 新增内容/功能需要改几个文件

| 扩展 | 当前（main）需要改 | 数据驱动比例 | 目标（整改后） |
|---|---|---|---|
| 新增物种 | 内容 RON（`content/creatures/*.ron`，`feat/i6-content` 有 41 个物种，**未合并 main**）+ `registry.ron` tags；`wb_data::CreatureDef` schema 已支持 40 字段 + `extends`/`variants`/`patch`；但 `wb_sim`/`wb_world` 尚未消费 `wb_data`（`wb_sim` 对 `wb_data` 零调用），所以"新增物种并让它出现在模拟里"仍需改 `wb_sim` 代码 | 低（仅数据层） | 合并 content + `wb_data` → `Simulation` 持有 `Loaded`/`DataPack`，物种纯 RON 零改代码 |
| 新增规则 | `wb_data` 有 50 Condition / 41 Effect 原子（`atoms.rs:176/434`）与 `Index::match_event`（`index.rs:1222`）、`eval_cond`（1186），但**无 Effect 执行器**；`wb_sim::ai::rules` 自建 16 原子 `CondAtom` + 44 条常量 `RULES`（`rules.rs:267/932/1018`），不消费 `wb_data`。新规则用已有原子 = 纯 RON；新原子 = 改 `atoms.rs` + `validate.rs` + `index.rs` + 执行器（4–6 文件） | 低（执行侧） | 统一 `wb_data::dsl` 为唯一 DSL；`wb_sim` 规则执行器消费 `wb_data::Index`；`ai::rules::RULES` 删除/迁移 |
| 新增神力 | `wb_data::PowerDef`（`schema/content.rs:225`，52 条在内容分支）+ `wb_api::{PowerOp, PowerHandler, Receipt, RefuseReason}`；但 `PowerHandler` 零实现、`CommandKind` 仅 `Power`，无神力执行器（`wb_sim` 中 `power_command` 只是构造命令，`command.rs:141`） | 中（schema 有，行为无） | `PowerHandler` 由 `wb_sim::Simulation` 实现，按 `PowerDef.kind`（5 类，`PowerKind` 195）分发到通用效果表；新神力 = RON + 可选脚本化参数 |
| 新增事件 | `wb_sim::life::LifeEventKind`（12 P0 + 4 辅助，枚举）；`wb_sim::story::HistoryEvent`（`story/event.rs`，2,244 行）；`wb_api::EventRef` 仅 id；无通用 `EventDef` | 低 | 事件定义表数据化（`wb_data` `events.ron` 已在 `registry.ron` 有 43 事件名）；枚举只保留内核语义类，展示/音效/重要性走数据 |
| 新增 UI 页面 | 当前无注册表：会改 `wb_app/src/lib.rs`（864 行）+ `main.rs`（249 行）或新写 if/else；**成本高** | 0 | `Screen` trait + `ScreenRegistry`：新增 1 文件 + 注册 1 行 + `LocKey`/图标/布局数据；`UiNode` 数据驱动 |
| 新增渲染 pass | `wb_render/src/shaders.rs:11-20`（4 个 WGSL 常量）+ `wb_render/src/shaders/*.wgsl`；`wb_app/main.rs` 目前只用 Bevy 内置 `Sprite`，自定义 pipeline/光照 pass 需改 `wb_app/main.rs` | 低（shader 是 include_str! 常量） | `RenderBackend` + pass 描述表；新增 pass = 1 WGSL + 1 注册项 + `RenderBackend` 通用管线 |
| 新增音频 cue | `wb_render/src/audio/table.rs` 4,116 行 const 表（270 条：16 曲 + 10 stinger + 6 分层 + 238 SFX）+ `events_gen.rs` 1,096 行；`sfx_map.ron`/`sound_defs.ron` 解析未做 | 低（代码常量） | cue 表改 RON（`sound_defs.ron`/`sfx_map.ron`）经 `AssetSource` 加载；新增 cue = 数据 + 资产文件 |

### 4.2 版本 / 兼容策略

| 层 | 机制 | 评价 |
|---|---|---|
| API | `WB_API_VERSION: u32 = 1`（`wb_api/lib.rs:60`），文档约定"公共字段只增不改，删除/改义升 major 并登记 23 章 Mod 兼容表" | 方向对；但无自动检查（无 schema diff/兼容测试），`pub use *` 使新增类型自动暴露 |
| 内容 | `wb_data` `schema_version`/`min_reader`（`ContentSchema`）、`source_hash`/`data_hash`/`rule_hash`（`hash.rs`）、`SIM_VERSION=1` 与 `compute_core_constants_hash` 硬编码 `[10,400,4,40,4096,12]`（`hash.rs:30-41`） | 分层合理；核心常量哈希应取自 `wb_core::TimeConsts` 等而非字面量 |
| 存档 | `FORMAT_MAJOR=1/MINOR=0`（`container.rs:59-61`）、`migrate(0→1)`（`migrate.rs`）、未知段保留、`LoadOptions{expected_world_id, expect_rule_hash, expect_content_hash, allow_mismatch}`（`container.rs:533`） | 已有前向/迁移/指纹门禁；缺 `SaveCodec` trait 与"段 schema 版本表"集中清单 |
| 回放 | `NWRP_VERSION=1`（`replay.rs:49`）、`ReplayFile::verify` | 可 |
| 联机 | 分支 `feat/i3-wbnet`：`WBN1` 帧 + 版本号 | 未合并；合并后需统一 `HashCadence`/`StateHash` |
| Mod | 分支 `feat/i2-wbmod`：`SemVer`/`RangeExpr`/`HostVersions` | 未合并 |

### 4.3 `pub` 面收窄建议

- 计数（main @ d422a0c，grep 口径）：`wb_sim` 1,404、`wb_render` 924、`wb_world` 882、`wb_data` 396、`wb_save` 355、`wb_narrative` 327、`wb_path` 288、`wb_core` 245、`wb_headless` 137、`wb_api` 115、`wb_app` 27；合计约 5,100。`wb_sim` 合并 ai/story 后 pub 项翻倍。
- `wb_api/src/lib.rs:49-54` 用 6 条 `pub use <module>::*;` 做扁平重导出：新增任何 `pub` 类型自动进入根 API，收窄困难、命名冲突风险高（`Command`/`Intent`/`Tool` 等泛名）。建议改为显式 `pub use` 清单（可保留 `pub mod` 供路径引用）。
- 测试夹具 `pub`：`wb_save/src/lib.rs:80 pub mod fixture;` + `pub use fixture::TestSim`（`lib.rs:98`）；`wb_save::entities::{TestEntity, EventRecord}` 以 `Test` 命名却进 `Snapshot`；`wb_headless` 暴露 `json/scenario_file/report/bench` 全部 `pub mod`。建议 `#[cfg(any(test, feature = "test-fixtures"))]` 或 `pub(crate)` + 显式 `#[doc(hidden)]`。
- `missing_docs`：workspace lints 已设 `missing_docs = "warn"`（根 `Cargo.toml` `[workspace.lints.rust]`），13 crate 全部 `[lints] workspace = true`；仅 `wb_save`/`wb_render`/`wb_app` 另加 `#![warn(missing_docs)]`（`wb_save/lib.rs:67`、`wb_render/lib.rs:50`、`wb_app/lib.rs:29`）——其他 crate 实际也受 workspace lint 覆盖，但建议显式统一，避免未来有人改 lint 继承时静默丢失。
- 内部模块可标 `#[doc(hidden)]` 或改 `pub(crate)`：`wb_world::elem::table`、`wb_sim::life::*` 内部子模块、`wb_save::{codec, fixture, migrate}`、`wb_headless::{json, scenario_file}`、`wb_render::audio::*` 的生成表。

### 4.4 错误类型统一性

- 现状：17+ 个错误/诊断类型（见 1.4 表），只有 8 个 impl `std::error::Error`；`wb_headless`（`runner`/`cli`/`bench` 返回 `Result<_, String>`）、`wb_app::parse_args`（`Result<AppConfig, String>`，`lib.rs:108`）、`wb_mod::Diag`（分支）、`wb_data::ContentDiagnostic`（结构化诊断，非 `Error`）、`wb_render::atlas::{AtlasIssue, ArtIssue, AnimIssue}`（诊断而非 `Error`）——**"错误"与"诊断"混用但语义可接受**；`wb_api::SaveError(pub &'static str)`（`command.rs:356`）是占位，`wb_save` 仅 `impl From<BuildError> for wb_api::SaveError`（`wb_save/error.rs:324`），`LoadError`/`ReplayError` 未映射。
- 建议：① 每个 crate 保留自有 `XxxError`，统一实现 `Display + std::error::Error + fn code(&self) -> &'static str`（`wb_save` 已有 `E-SAVE-*` 码，`wb_save/error.rs:113-119/280-281`）；② `wb_api::SaveError` 升级为 `{ code: &'static str, detail: Option<&'static str> }` 或直接定义 `trait SaveErrorView { fn code(&self) -> &'static str; }`；③ 应用层定义 `AppError`（`wb_app`）聚合 `Save/Load/Sim/Asset/Audio`，UI 只展示 `tr(code)` 文案；④ 诊断类（`ContentDiagnostic`/`Diag`/`AtlasIssue`）保留结构，不强制 `Error`，但统一 `severity + code + subject + message + file:line` 字段。

### 4.5 命名一致性

| 不一致点 | 证据 | 建议 |
|---|---|---|
| `wb_world::r#gen` 与 `worldgen` 双路径 | `wb_world/src/lib.rs:76/101` | 保留 `worldgen` 为主，`r#gen` 标 `#[doc(hidden)]` |
| `GenParams`（wb_world）vs `SimParams`（wb_headless） | `gen/mod.rs:207`、`driver.rs:12` | 保留；`SimParams` 上移 `wb_api` 时改名 `DriverParams` 或 `SessionParams` |
| `PatchOp` 两义 | `wb_data/schema/creature.rs:726` vs `feat/i2-wbmod:patch.rs:235` | 合并前把 `wb_data` 的改名 `DefPatchOp`（wb_mod 报告已注记） |
| `CommandEnvelope` 兼容别名 | `wb_sim/command.rs:34`、`feat/i3-wbnet:command.rs:35` | 删除或 `#[deprecated]` |
| `P60_INDEX`/`P60_RGB` vs `P60`/`P60_RGBA`/`PaletteId` | `wb_render/palette.rs:87-93` vs `feat/i5-atlas:atlas/palette.rs:21-26` | 合并 i5-atlas 时统一为 `PaletteId` + `Rgba8`（`wb_render::palette` 唯一真源） |
| `SimDriver::state_hash()->u64` vs `StateHash` | `driver.rs:192` vs `command.rs:341` | 统一 `StateHash`（见 P0-3/P1-4） |
| `step_economy`（fn）vs `tick_life`/`tick_story`（fn） | `wb_sim/lib.rs:47-58` | 统一动词：`step_*` 或 `tick_*`（建议 `step_*`） |
| `wb_render::audio`（音频在 render crate） | `wb_render/src/lib.rs:61` | 短期保留（R0 无 `wb_audio` crate），在 crate 文档标注"表现层数据"；长期评估 feature/拆分 |
| `wb_render` crate 描述未含 audio | `wb_render/Cargo.toml:3` | 更新 description 与模块表（文档卫生） |

---

## 5. 问题清单

> 计数：**P0 = 4，P1 = 11，P2 = 12**。每条给出证据 / 影响 / 最小改法 / 建议子任务切分（≤1 编码子任务粒度）。

### P0（阻塞整体可玩 / 替换修改成本高的结构问题）

#### P0-1 生产模拟聚合根与端口实现缺失：`wb_api` 契约零生产实现，`wb_sim` 无 `Simulation`，`wb_headless` 只有 `ToyDriver`，`wb_app` 用 `DemoWorld`
- **证据**：全仓 `impl ... for` 搜索结果：`ViewSource`/`PowerHandler`/`HookHost`/`SnapshotSource`/`SaveSectionProvider`/`SectionWriter` 仅 `wb_api/src/lib.rs:77-251` 的 `Dummy*` 测试替身；`WorldView` 仅 `wb_app::DemoWorld`（`lib.rs:235`）与测试 `TestWorld`（`wb_render/src/tiles.rs:793`）；`SimDriver` 仅 `ToyDriver`（`wb_headless/src/toy.rs:126`），CLI 硬编码 `execute_scenario::<ToyDriver>`（`cli.rs:829`）/`run_bench::<ToyDriver>`（`cli.rs:881`）；`ReplaySim` 仅 `wb_save::fixture::TestSim`（`fixture.rs:472`）；全分支搜索无 `pub struct Simulation`/`SimWorld`/`WorldState`；`wb_headless/src/driver.rs:5`、`lib.rs:34` 自认"真实 `wb_sim::Simulation` 适配器未落地"；`feat/i6-pipeline-roundtrip:tests/full_stack.rs` 用测试内 `PipelineSim` 手工拼装才跑通 `gen→world→sim→save/replay`。
- **影响**：游戏无法"真实内核 → 视图/存档/回放/联机"闭环；任何后续实现（UI、渲染、存档、联机）都要各自拼装内核，替换/修改成本成倍放大；`wb_api` 契约无法被验证。
- **最小改法**：新增 `wb_sim::Simulation`（持有 `WorldMap` + `Scheduler` + `CommandQueue` + `TimingWheel` + `BudgetGuard` + `LifeState` + `EconState` + `AiState` + `StoryState`），实现 `wb_api::{ViewSource, WorldView, PowerHandler, SaveSectionProvider, SnapshotSource}` 与 `SimDriver`（`SimDriver` 上移到 `wb_api`）；`wb_headless` 增加 `RealDriver` 与 `--driver real`；`wb_app` 增加 `SimHost` 适配。
- **子任务切分**：
  1. `[接口]` `wb_api`：上移/定义 `SimDriver` + `DriverParams`/`StepReport`（改吃 `&[Command]`，返回 `Receipt`/`StateHash`）；补 `WorldSnapshot`/`SaveCodec` 最小 trait（或延后到 P1-2，但先定签名）。
  2. `[编码]` `wb_sim::Simulation` 聚合根 + `ViewSource`/`WorldView` 实现（含 `DemoWorld`→真实 `WorldMap` 的 `TerrainView` 映射、`EntityView` 从 `LifeState::Roster` 投影）。
  3. `[编码]` `wb_sim::Simulation` 实现 `PowerHandler`（`PowerOp` → `CommandKind::Power` → 执行/回执）+ `SaveSectionProvider`/`SnapshotSource`。
  4. `[编码]` `wb_headless::RealDriver`（`Simulation` 适配 `SimDriver`）+ CLI `--driver real` + 场景 `Command` → `wb_api::Command` 转换。
  5. `[编码]` `wb_app::sim_bridge::LocalSimHost`（`SimHost` trait 实现，feature 门控接 `wb_sim`），`build_scene` 改吃 `&dyn WorldView`。

#### P0-2 UI 模块化骨架完全缺失（AppShell / Screen 栈 / Panel 注册表 / Theme / i18n / InputMap / ViewModel / Intent / UiBackend）
- **证据**：`wb_app/src` 仅 `lib.rs`（864 行：CLI、`DemoWorld`、程序化图集、`SceneFrame`、`build_scene`、`run_smoke`）与 `main.rs`（249 行：`bevy_main` 的 `setup`/`drive`，只做帧计数与截图，`main.rs:98-99/197-249`）；`grep -rniE "theme|i18n|locale|screen|panel" wb_app/src` 仅命中 `--screenshot`；`main.rs` 无任何 `ButtonInput/KeyCode/MouseWheel/CursorMoved`；`wb_render/src/ui.rs`（561 行）只有 `UiLayout`（仅 `desktop(1440×900)`，`ui.rs:238`）/`UiRect`/`Anchor`/`SafeArea`/`UiScale`/`PixelFontMetrics`/`measure_text`（8×8/16×16 占位）/`UiInstance`（387）；`wb_api::ui` 的 `Tool/Pickable/DebugPanel/OverlayLayer/FxEvent` 零消费者；`GAME_DEV_REQUIREMENTS` UI-SCR-01…31 全部未实现。
- **影响**：U38/U40"高画面 + UI 可维护/可替换"无载体；31 个页面若直接堆进 `wb_app/main.rs` 会形成不可维护的 Bevy 巨石；未来换 egui/UI 库成本最高。
- **最小改法**：按 §3.2 建 `wb_app` 模块树骨架（`app/ screen/ panel/ ui/ view_model/ intent/ input/ theme/ i18n/ sim_bridge/ audio/ assets/ dev/`），先落 trait 与注册表（`Screen`、`Panel`、`UiBackend`、`UiNode`、`UiIntent`、`InputBackend`、`AssetSource`、`RenderBackend`、`Theme`、`LocaleTable`、`ViewModelSet`），再按 P0 页面（01/02/03/04/05/06/08/12/15/17）填充。
- **子任务切分**：
  1. `[编码]` `wb_app` 目录重构 + trait/注册表/空实现 + `dev/` 迁出 `DemoWorld`/`generate_atlas`/`SceneFrame`（行为保持：截图回归仍过）。
  2. `[编码]` `view_model` + `intent`（`UiIntent`/`IntentRouter`/`CommandBuilder`）+ 无头单测（假 `WorldView` 驱动）。
  3. `[编码]` `ui/bevy_ui_backend`（`UiNode → bevy_ui/bevy_text`，Cargo 加 `bevy_ui`/`bevy_text`/`bevy_input` features 并更新 CI 白名单）+ `theme`（从 `wb_render::palette::UI_TOKENS` 派生语义 token）+ `i18n`（`LocaleTable` 从 `wb_data` locales 加载，先 zh-CN）。
  4. `[编码]` `input`（`InputBackend`/`InputMap`，Bevy 实现）+ 相机平移/缩放 + 工具选择。
  5. `[编码]` P0 页面第一批：`MainMenu`（UI-SCR-02）、`NewWorld`（03）、`InGame HUD`（04 宿主 + `time_controls`/`minimap_panel`/`notification_panel`）。
  6. `[编码]` P0 页面第二批：`powers`（05）、`inspector`（06）、`timeline`（08）、`saves`（12）、`tutorial/toast`（15）、`chronicle/notifications`（17）。

#### P0-3 类型/哈希/常量多套口径：BLAKE3 3 份 + 草案/占位、`StateHash` 5 口径、时间常量 6 处、`Cell`/`Layer` 同名异序/异义、`Phase`/`Command`/`Q12` 重复
- **证据**：
  - BLAKE3：`wb_core/src/blake3.rs`（1,365 行，main 已合并 `7ccccd7`）、`wb_save/src/blake3.rs`（469 行独立副本，头注"待 wb_core blake3 合并后切换"）、`wb_data/Cargo.toml:22 blake3 = "=1.8.9"`（`wb_data/src/hash.rs:45-46` 直接调用）、`wb_world/src/gen/hash.rs:21 Hasher256`（草案）、`wb_narrative/src/hash.rs:27 wb_save::blake3::hash`、分支 `feat/i3-wbnet:hash.rs:44 PlaceholderDigest32`、分支 `feat/i1-wbhash:wb_world/src/hash/blake3.rs`。
  - `StateHash`：`wb_api/src/command.rs:341`（296 B）vs `wb_sim/src/life/mod.rs:1175`（`-> u64`）vs `wb_sim/src/econ/state.rs:377`（`fnv1a_64 -> u64`）vs `wb_headless/src/driver.rs:192`（`-> u64`）vs 分支 `wb_world::hash::StateHash`。
  - 时间常量：`wb_core/src/time.rs:117-133`（TimeConsts）vs `wb_sim/src/phase.rs:14-35` vs `wb_save/src/replay.rs:51-55` vs `wb_sim/src/life/roster.rs:30-34` vs `wb_render/src/lighting.rs:20` vs `wb_render/src/anim.rs:19`。
  - `Cell`：`wb_api/src/ids.rs:122`（手写 `Ord` `(y,x,layer)`，`ids.rs:160-165`）vs `wb_path/src/types.rs:44`（derive `Ord` `(x,y,layer)`）vs `wb_world/src/elem/bridge.rs:25 CellCoord(u32)`；`wb_path/src/astar.rs:87-89` 用 `cell.cmp` 平局 → 切 `wb_api::Cell` 会改确定性顺序。
  - `Layer`：`wb_api/src/ids.rs:83`（3 变体）vs `wb_path/src/types.rs:92`（6 变体）vs `wb_world/src/terrain.rs:512`（Hot/Warm/Cold/Derived，重名异义）vs `wb_data::schema::creature::TraversalLayer`（6 变体，`wb_data/api.rs` 有损转换）。
  - `Phase`：`wb_core/src/sys.rs:38` vs `wb_sim/src/phase.rs:49`（`to_core`/`from_core`）；`Command`：`wb_api/src/command.rs:52` vs `wb_headless/src/scenario_file.rs:99`；`Q12`：`wb_core/src/fixed.rs` vs `wb_data/src/q12.rs`。
- **影响**：确定性/存档/回放/联机哈希口径漂移；golden 值随"切类型"静默变化；新人/子进程要记多套真源；合并分支时冲突集中爆发。
- **最小改法**：① 唯一 BLAKE3 = `wb_core::blake3`：`wb_save::blake3` 改薄重导出、`wb_data` 切 `wb_core::blake3` 并删外部 `blake3` 依赖、`wb_narrative` 切 `wb_core::blake3`、`wb_world::gen::hash` 标草案并在 P1-1 替换、`wb_net` 合并时切 `Blake3Hasher`；② `StateHash` 唯一类型 = `wb_api::StateHash`，各模块的 `state_hash()->u64` 改名 `light_hash()`/`debug_fingerprint()` 或返回 `StateHash`（`StateHasher` 保留为内部累加器）；`HashCadence` 上移 `wb_api`（或 `wb_core`）单一类型；③ 时间常量全部别名到 `wb_core::TimeConsts`（`pub const TICKS_PER_YEAR: u64 = TimeConsts::YEAR_TICKS;`）；④ `wb_path` 改 re-export `wb_api::Cell` 并修正 `Ord`（注意：改 `Ord` 会改 A* 平局顺序，需同步重录 golden）；`Layer` 六层扩展 `wb_api::Layer`（只增）或保留 `TraversalLayer` 但去掉 `wb_path::Layer`；⑤ `wb_sim::phase` 改 `pub use wb_core::sys::Phase`（或保留别名）；`wb_headless::scenario_file::Command` 改名 `ScenarioCmd` 并映射到 `wb_api::Command`。
- **子任务切分**：
  1. `[编码]` 哈希唯一化：`wb_save`/`wb_data`/`wb_narrative`/`wb_world::gen` 切 `wb_core::blake3`；删 `wb_save/src/blake3.rs` 与 `wb_data` 的 `blake3` 依赖；更新 `Cargo.lock` 与 CI `deps` 白名单；跑全部 golden/向量测试。
  2. `[编码]` `StateHash`/`HashCadence` 统一（`wb_api` 单一定义；`wb_sim` 各 `state_hash` 改名/改签名；`wb_headless::SimDriver` 跟随）。
  3. `[编码]` 时间常量别名化（`wb_sim::phase`/`life::roster`/`wb_save::replay`/`wb_render::lighting`/`anim` 改为引用 `wb_core::TimeConsts`）。
  4. `[编码]` `wb_path` 切 `wb_api::Cell`/`Layer`（修 `Ord` 列/行主序差异 + 重录受影响 golden + 删本地占位）；`wb_api::Layer` 加性扩到 6 层或提供转换。
  5. `[编码]` `Phase`/`Command` 别名与重命名（低风险，可并入上述任一 PR）。

#### P0-4 并行分支结构冲突：`feat/i5-atlas` 与 main 的 `wb_render::atlas` 模块路径/类型冲突；`wb_sim::ai` 规则 DSL 与 `wb_data` 重复；`wb_mod::PatchOp` 重名
- **证据**：
  - `feat/i5-atlas`：`crates/wb_render/src/atlas/` 目录（`mod.rs`、`anim.rs`、`artdef.rs`、`atlas_meta.rs`、`json.rs`、`palette.rs`、`registry.rs`，~8.2k 行）；main 已有 `crates/wb_render/src/atlas.rs`（216 行）——Rust 同时存在 `atlas.rs` 与 `atlas/mod.rs` 会报 E0761"file for module found at both"；`git merge-tree --write-tree main feat/i5-atlas` 报 `CONFLICT (content): crates/wb_render/src/lib.rs`（且分支 `lib.rs` 仍是 I0 占位，只有 `pub mod atlas;`，合并会丢掉 main 的 12 个模块导出）；类型重复：`AnimState`/`AnimEventKind`/`AnimEvent`/`AnimPlayer`（main `anim.rs:37/116/158/465` vs 分支 `atlas/anim.rs:42/158/243/742`）、`PALETTE_LEN`/`P60`/`OUTLINE`/`P60_RGBA`（main `palette.rs:14/87-93` vs 分支 `atlas/palette.rs:14/21-26/356-385`）。
  - `wb_sim::ai`（已合并 `a74f142`）：`crates/wb_sim/src/ai/rules.rs:267 CondAtom`/`904 Effect`/`932 RuleDef`/`1018 RULES`（44 条常量规则）；`wb_data/src/dsl/atoms.rs:176 Condition`/`434 Effect`（50/41 原子）；`wb_sim/src/ai` 中 `wb_data::` 零调用（仅注释 TODO(merge)）。
  - `wb_mod`（分支）：`patch.rs:235 PatchOp` 与 `wb_data::schema::creature::PatchOp`（`creature.rs:726`）同名；`wb_mod` 文档自认待改 `DefPatchOp`；`ModSysId` 占位 vs `wb_core::SystemId`。
  - `feat/i1-wbhash`（未合并，+6 commits）：新增 `wb_world::hash`（含 `wb_world::hash::blake3`、`StateHash`、`HashCadence`、`world_layer_hash`）并把 `wb_save::blake3` 改为重导出 `wb_world::hash`；但 main 已合并 `wb_core::blake3`（`7ccccd7`），该分支落点需改为重导出 `wb_core::blake3`，否则又造出第二份副本。
- **影响**：直接合并 i5-atlas 会编译失败或丢模块；anim/palette 双真源会导致渲染/图集/调色不一致；规则 DSL 双真源使"内容规则"和"AI 规则"无法互通；i1-wbhash 与 wb_core blake3 的合并顺序未定，可能产生又一轮 hash 重复。
- **最小改法**：① i5-atlas 先 rebase 到 main：把 main `atlas.rs` 内容移入 `atlas/pages.rs`（`atlas/mod.rs` 统一 re-export `AtlasPageSpec/AtlasFrame/frame_uv/anchor_offset/AtlasBudget` + 分支新类型），删除重复 `AnimState/AnimEventKind/AnimEvent/AnimPlayer`（统一用 main `wb_render::anim`，`atlas/anim.rs` 只保留 `AnimDef`/`DirMask`/帧表元数据），调色板统一到 `wb_render::palette`（`PaletteId`+`Rgba8` 一个真源），`lib.rs` 手工合并保留 12 模块 + `atlas`；② `wb_sim::ai::rules` 的 `CondAtom/Effect/RuleDef/RULES` 改为编译到 `wb_data::dsl`（或标记 `#[deprecated]` 并迁移到 `wb_data` 规则集），删除重复 DSL；③ `wb_mod` 合并前把 `wb_data` 的 `PatchOp` 改名 `DefPatchOp`（`wb_data` 内部 + 测试 + 文档）；④ `feat/i1-wbhash` rebase 后把 `wb_world::hash::blake3` 改为 `pub use wb_core::blake3::{...}`，保留 `world_layer_hash`/`StateHashCache` 并入 main（作为 P0-3 的 world_hash 统一方案）。
- **子任务切分**：
  1. `[编码]` i5-atlas 合并整合任务（rebase + 模块/类型去重 + `lib.rs` 合并 + 测试）。
  2. `[编码]` `wb_sim::ai` 规则 DSL 去重（迁移 `RULES` 到 `wb_data` 规则集/执行器接口；可与 P1-1/P1-7 合并为一个任务）。
  3. `[编码]` `wb_mod` 合并前 `DefPatchOp` 改名（可在 wb_mod 分支上完成）。
  4. `[编码]` `feat/i1-wbhash` rebase 到 `wb_core::blake3` 并合并（world_hash/StateHashCache 单一化）。

### P1（重要但不阻塞单点可玩；不处理会持续放大成本）

#### P1-1 数据驱动未闭环：`wb_sim`/`wb_world` 零消费 `wb_data`，内核硬编码表与 `wb_data` schema/内容包双真源
- **证据**：`wb_sim/src/lib.rs:81 use wb_data as _;`（`wb_sim/src` 对 `wb_data::` 零调用）；`wb_world/Cargo.toml` 未声明 `wb_data`（R0 允许 `wb_world → wb_data`）；`wb_world/src/gen/biomes.rs:340 BIOME_RULES: [BiomeRule;26]` 与 `terrain.rs:29 BIOME_COUNT=26` vs `wb_data/src/schema/content.rs:160 BiomeDef`；`wb_world/src/elem/table.rs:227 ELEM_PROPS: [ElemProps;24]`；`wb_sim/src/econ/goods.rs:19 GOOD_COUNT=16`、`recipe.rs:38 RECIPE_COUNT=14`、`44 static RECIPES` vs `wb_data` `GoodDef`(338)/`RecipeDef`(421) 与内容包 16 商品/12 配方；`wb_render/src/audio/table.rs` 270 条 const cue；`feat/i6-content` 内容包（78 个 `.ron`，41 物种/96+8 规则/26 群系/16 商品/12 配方/52 神力）未合并 main；`wb_data::load::Loaded` 与 `wb_mod::DataPack`（分支）未接入 `wb_sim`/`wb_world`。
- **影响**：U38/D10"零改代码新增物种/规则"在运行期不成立；数据与代码双维护；内容包与内核常量漂移（如配方 14 vs 12）。
- **最小改法**：`wb_world` 声明 `wb_data` 依赖并把 `BIOME_RULES`/`ELEM_PROPS` 改为 `wb_data` 表驱动的适配器（保留内置表作 fallback）；`wb_sim::econ` 从 `Loaded` 的 `GoodDef`/`RecipeDef` 建表；`wb_sim::Simulation` 持有 `Loaded`/`DataPack` 句柄；合并 `feat/i6-content` 到 `content/` 并让 `wb_data::load_dir("content")` 跑通。
- **子任务切分**：① `[编码]` 合并 content 包 + `wb_data` 加载 `content/` 并通过校验；② `[编码]` `wb_world::gen::biomes` 改由 `BiomeDef` 驱动（含 fallback + 金值回归）；③ `[编码]` `wb_sim::econ` goods/recipes 改由 `Loaded` 驱动；④ `[编码]` `wb_world::elem` 元素表改由 `wb_data` 驱动（可延后）。

#### P1-2 `wb_save` 与 `wb_world` 布局强耦合、缺 `SaveCodec`/`WorldSnapshot` trait、`SaveSectionProvider` 未接入
- **证据**：见 1.3 第 3 条（`terrain.rs:35/44-79/177-211`、`world_hash.rs:48/532`、`container.rs:145/506-527`）；`SaveBuilder::entities(&[TestEntity])`/`events(&[EventRecord])`（`container.rs:163/169`）；`wb_save/src/lib.rs:80 pub mod fixture`；`wb_api::SaveSectionProvider` 仅 `DummySections` 实现；`wb_save` 无 `SaveCodec`/`WorldSnapshot`/`ReplayStore` trait。
- **影响**：`TerrainBase` 字段/布局变更、实体表从 `TestEntity` 迁到真实 Roster、换容器格式都会牵动 `wb_save` 多处；存档段无法由 `wb_sim` 通过 trait 注入。
- **最小改法**：① 在 `wb_api`（或 `wb_save`）加 `trait WorldSnapshot`（`tiles`/`warm`/`gen_params`/`revision` 访问器）与 `SaveSectionProvider` 对接 `SaveBuilder`/`SaveReader`；② `Snapshot` 中 `TestEntity`/`EventRecord` 迁到 `wb_sim` 真实类型或经 `SaveSectionProvider` 注入；③ `ReplayStore` trait（`save_keyframe/load_nearest/list`）+ `FsStore`/`MemStore`；④ 对 `TerrainBase` 16 字节布局加契约测试/常量校验。
- **子任务切分**：① `[编码]` `SaveSectionProvider`/`SectionWriter` 接入 `wb_save`（模拟段经 trait，不直接 `&WorldMap`/`TestEntity`）；② `[编码]` `SaveCodec`/`WorldSnapshot` trait + `TerrainCodec` 适配；③ `[编码]` `ReplayStore` trait + 文件/内存实现。

#### P1-3 `wb_sim` 子系统孤岛：life / econ / ai / story 各自 `state_hash`/`tick_*`，未接入 `Scheduler`/`CommandQueue`/`BudgetGuard`
- **证据**：`wb_sim/src/lib.rs` 导出 `step_economy`（`econ/state.rs:389`）、`tick_life`（`life/mod.rs`）、`tick_story`（`story/mod.rs:443`）、`ai::step::planning_phase_step`；`econ/state.rs:377 state_hash()->u64`、`life/mod.rs:1175 state_hash()->u64`；无统一 `Simulation`；`wb_sim` 38,463 行 / 1,404 pub 项；`ai` 模块不消费 `wb_data`；`story` 只用 `wb_api::Cell`（`story/mod.rs:39` 等），有自己的 `HistoryEvent`/`ChronicleEntry`。
- **影响**：各子系统无法共享 `CommandQueue`/时间轮/预算；不同模块对同一 tick 的推进顺序由调用方手工拼；新系统接入需要改测试式拼装。
- **最小改法**：由 `wb_sim::Simulation` 统一持有各子系统状态，按 8 阶段 `Scheduler` 调度；各子系统 `state_hash` 收敛到 `StateHash` 的 `PartsHash` 分部件（`wb_api::PartsHash` 已有 8 部件字段，`command.rs:282`）；`step_*`/`tick_*` 命名统一。
- **子任务切分**：① `[编码]` `Simulation` 聚合 + 阶段编排（与 P0-1 子任务 2 合并）；② `[编码]` 各子系统接入 `Scheduler::run_tick`（`SystemExecutor`/`PhaseObserver`）；③ `[编码]` `PartsHash` 分部件装配（terrain/roster/items/jobs/realms/weather/elements/events）。

#### P1-4 `wb_headless::SimDriver` 是占位契约：`state_hash()->u64`、`scenario_file::Command` 字符串化、CLI 硬编码 `ToyDriver`、6 条空挂依赖
- **证据**：`driver.rs:192-210`（`init/step/state_hash/metrics/driver_name`）；`step(&mut self, tick: u64, cmds: &[crate::scenario_file::Command])`；`scenario_file.rs:99` 为 `{tick, issuer: String, kind: String, params}`；`toy.rs:52` 用字符串 `"Power"|"Boost"|...` 分发；`cli.rs:829/881` 硬编码 `ToyDriver`；`lib.rs:84-89` 6 条 `use as _`；`report.rs:543` 注释"hash is the ToyDriver state chain, not the production StateHash"；`runner.rs:350`/`bench.rs:229` 泛型已留好但无真实实现。
- **影响**：真实内核接入需改 `SimDriver` 签名与场景命令模型；无头回归（2000 tick 哈希一致、bench 指标）目前测的是玩具驱动，不具内核证据力。
- **最小改法**：`SimDriver` 上移 `wb_api`；`step` 吃 `&[wb_api::Command]`（场景层负责把 `ScenarioCmd` 转 `PowerOp`→`Command`）；`state_hash` 返回 `wb_api::StateHash`（或新增 `full_state_hash`）；CLI 增加 `--driver toy|real`；把 `wb_headless` 空挂依赖真正用起来或删除声明。
- **子任务切分**：① `[编码]` `SimDriver` 上移 + 签名改造（与 P0-1 子任务 1 同一任务）；② `[编码]` `ScenarioCmd → wb_api::Command` 转换器 + 断言/事件模式对齐；③ `[编码]` CLI `--driver real` + 报告字段（`driver`、`state_hash` 口径）更新。

#### P1-5 `wb_api` 契约偏薄/未消费：`CommandKind` 仅 `Power`、`EntityView`/`SettlementSummary`/`EventRef` 字段不足、多个零字段占位
- **证据**：`command.rs:43-46 CommandKind { Power(PowerOp) }`（`#[non_exhaustive]` 已备）；`power.rs:134 Resolution`（unit）、`ui.rs:158 PreviewState`（unit）、`power.rs:104 PowerEffects`（空 struct）、`ui.rs:117-121 OverlayData::Empty`；`view.rs:149-161 EntityView { id, kind, pos, hp_q, flags }`；`view.rs:193 SettlementSummary { id }`；`view.rs:202 EventRef { id }`；`Intent`/`Observation`/`Tool`/`Pickable`/`DebugPanel`/`OverlayLayer`/`FxEvent`/`FrameDelta`/`ViewSource` 无生产消费者（grep 仅 `wb_api` 测试与 `size_report.rs`）；`wb_api/src/lib.rs:63-766` 704 行测试内联。
- **影响**：UI/渲染/联机需要的字段（速度/暂停/存读档命令、实体外观/朝向/动画、聚落名/人口/归属、事件标题/类别）在契约中不存在，各层会各自造类型（已出现：`wb_headless::scenario_file::Command`、`wb_render::audio::AudioEvent`、`wb_sim::story::HistoryEvent`）。
- **最小改法**：按 R0"公共字段只增不改"补全：`CommandKind` 加 `TimeControl`/`SetSpeed`/`Save`/`Load`/`Spawn`/`Edit`/`Order` 等（以实际 UI/无头需要为准）；`EntityView` 加 `species`/`sprite_key`/`facing`/`anim`/`owner`/`status`；`SettlementSummary` 加 `name_key`/`population`/`realm`/`center`；`EventRef` 或新 `ChronicleItem` 带 `tick`/`kind`/`importance`/`subject`/`text_key`；`OverlayData` 加 `RgbaGrid`/`Lut` 等；`FrameDelta` 加 `terrain_revision`/`entity_revision`。
- **子任务切分**：① `[编码]` `wb_api` 契约增补（命令类 + 视图类，配套 `size_report.rs` 更新）；② `[编码]` `wb_api` 内联测试迁到 `tests/`（704 行移出 lib.rs）。

#### P1-6 错误类型碎片化、`std::error::Error` 覆盖不全、`SaveError` 占位
- **证据**：见 1.4 末行与 4.4；`wb_api::SaveError(pub &'static str)`（`command.rs:356`）；仅 `BuildError → SaveError` 映射（`wb_save/error.rs:324`）；`wb_headless`/`wb_app` 用 `String` 错误；`wb_data::ContentDiagnostic` 无 `Error`；`wb_render::audio` 无错误类型（`AudioBackend` 方法无返回）。
- **影响**：UI 无法按错误码本地化/恢复；跨层错误传播丢上下文；替换组件时错误契约不一致。
- **最小改法**：统一 `code()` + `Display + Error`；`SaveError` 扩为带 code/detail；`wb_app::AppError` 聚合；`AudioBackend` 方法返回 `Result<(), AudioError>`；`wb_headless` CLI 顶层用 `Box<dyn Error>` 或自有 `CliError`。
- **子任务切分**：① `[编码]` 错误规范 + `SaveError` 升级 + 映射补全；② `[编码]` `wb_app::AppError`/`wb_headless::CliError` 替换 `String` 错误。

#### P1-7 `wb_render` 职责膨胀（audio 11,148 行 / 61%）且缺 `RenderBackend`/`RenderFrame` 契约；`SceneFrame` 在 `wb_app`
- **证据**：`wb_render/src/audio/*` 共 11,148 行（`table.rs` 4,116、`director.rs` 1,493、`events_gen.rs` 1,096、`music.rs` 726 等），`audio/` 零 `wb_api`/`wb_core` 引用；`wb_render/src/lib.rs:61-73` 13 个 `pub mod`；`wb_app/src/lib.rs:454 SceneFrame`；`wb_app/main.rs:150-185` 直接映射 `WbInstance → bevy::Sprite`；无 `RenderBackend` trait；`audio/event.rs` 的 `AudioEvent` 8 子枚举（`UiEvent/PowerEvent/CreatureEvent/...`）与 `wb_api`/`wb_sim` 事件类型脱节。
- **影响**：渲染/音频/UI/图集元数据混在一个 crate，后续拆分/替换成本上升；`wb_app` 与 Bevy 具体 API 绑定，换后端要重写映射。
- **最小改法**：把 `RenderFrame`/`SceneFrame` 下沉 `wb_render`；定义 `RenderBackend` trait 与 `AudioEventSource` 适配（`FxEvent`/`EventRef`/`ChronicleItem` → `AudioEvent`）；短期在 `wb_render` 文档/模块表明确"表现层数据（渲染+音频+UI 布局）"，长期按 R0 评审是否拆 `wb_audio`/feature。
- **子任务切分**：① `[编码]` `RenderFrame` 下沉 + `RenderBackend` trait + `wb_app` Bevy 实现；② `[编码]` `AudioEventSource` 适配 + cue 表 RON 化（`sound_defs.ron`/`sfx_map.ron`）+ `AssetSource` 接线；③ `[编码]` `wb_app/audio` 接 `AudioDirector` + Kira/Null 后端切换。

#### P1-8 `wb_app` 无真实模拟/输入/UI/音频/资产接线；`build_scene` 绑 `DemoWorld`；`wb_core` 空依赖；Bevy features 缺 UI 所需
- **证据**：`wb_app/Cargo.toml` 仅 `wb_core`/`wb_api`/`wb_render` + optional bevy；`lib.rs:476/481 build_scene(camera, world: &DemoWorld, ...)`；`main.rs:46-249` 仅 `setup`/`drive`；`grep audio` in `wb_app/src` = 0；`wb_app` 中 `wb_core` 仅文档提及（`lib.rs:7`）；bevy features（`Cargo.toml:21-34`）无 `bevy_ui`/`bevy_text`/`bevy_input`/`bevy_egui`。
- **影响**：应用层无法验证真实世界/真实存档/真实音频；DemoWorld 渗入函数签名阻碍替换。
- **最小改法**：`build_scene*` 改 `world: &dyn WorldView`；`wb_app` 接 `SimHost`（P0-1）、`AssetSource`、`AudioHost`；按需启用 Bevy UI/输入 features 并更新 CI `deps` 白名单；移除未用 `wb_core` 依赖或实际使用。
- **子任务切分**：① `[编码]` `build_scene*` 泛化 + `DemoWorld` 迁 `dev/`；② `[编码]` `assets` + `audio` 接线；③ `[编码]` Bevy features/CI 白名单 + `wb_core` 清理。

#### P1-9 上帝模块/超大文件与 god crate 化（`wb_sim` 38.5k / 1,404 pub、`wb_world` 27.0k / 882 pub、`wb_render` 18.3k / 924 pub）
- **证据**：见 1.5（47 个 >800 行文件，12 个 >1,500 行）；`wb_data/src/validate.rs` 3,978 行非测试代码；`wb_headless/src/scenario_file.rs` 1,625；`wb_sim/src/freq.rs` 1,132；`wb_save/src/container.rs` 1,068；`wb_sim/src/ai/rules.rs` 3,303；`wb_sim/src/story/event.rs` 2,244；`wb_sim/src/story/sift.rs` 1,771。
- **影响**：单文件审校/合并冲突/新人定位成本高；`pub` 面失控（约 5,100 项）导致依赖耦合扩大。
- **最小改法**：按职责拆：`wb_data::validate` → `validate/{schema,refs,rules,lint}.rs`；`wb_sim::freq` → `freq/{table,parse,validate}.rs`；`wb_headless::scenario_file` → `scenario/{parse,schema,eval}.rs`；`wb_save::container` → `container/{header,toc,builder,reader}.rs`；`wb_sim::life` → `life/{state,step_needs,step_mood,...}.rs`；`wb_app/lib.rs` 按 §3.2 拆。拆文件不改行为、先做 2–3 个最痛的。
- **子任务切分**：① `[编码]` `wb_data::validate` 拆分（纯移动 + `pub use` 保持路径）；② `[编码]` `wb_sim::freq` + `wb_headless::scenario_file` 拆分；③ `[编码]` `wb_save::container` + `wb_sim::life/mod` 拆分；④ `[编码]` `wb_app` 模块树（与 P0-2 子任务 1 同一任务）。

#### P1-10 未合并分支的接口债：`wb_mod`/`wb_net` 仍占位；`wb_net` 自带 codec/占位 hash/`HashCadence`；`wb_narrative` 依赖 `wb_save::blake3`；`wb_mod` 直接 fs
- **证据**：main 上 `wb_mod` 19 行、`wb_net` 17 行；`feat/i2-wbmod`（+3 commits，~10k 行：`overlay.rs:99 from_dir` 直接 fs、`manifest.rs:543 std::fs::read_to_string`、`patch.rs:235 PatchOp`、`sysid.rs ModSysId` 占位）；`feat/i3-wbnet`（+2，~10k 行：`codec.rs:10/119 Writer/Reader` 与 `wb_save::codec` 重复、`hash.rs:44 PlaceholderDigest32`、`hash.rs` 自有 `HashCadence`/`PartsHasher`（`PartsHash` 已复用 `wb_api`，`hash.rs:22`）、`peer.rs:230 NetPeer`）；`wb_narrative/src/hash.rs:27 wb_save::blake3::hash`；另有未合并 `feat/i6-wx`(+1)、`feat/i6-eco`(+2)、`feat/i6-poli`(+6)、`feat/i6-timeline`(+1)、`feat/i6-content`(+1)、`feat/i6-pipeline-roundtrip`(+1)、`feat/content-batch2`(+3)、`feat/i6-baseline`(+1)。
- **影响**：合并时会产生新的重复类型/依赖边；`wb_narrative → wb_save` 为哈希绕路；`wb_mod` fs 绕过 `ContentSource`；`wb_net` 占位 hash 若先合并会污染 `Digest32` 生态。
- **最小改法**：`wb_net` 合并前切 `wb_core::blake3` + 删 `PlaceholderDigest32` + 复用 `wb_save::codec` 或上移 `wb_core::codec` + `HashCadence` 用统一类型；`wb_mod` 合并前 `DefPatchOp` 改名 + fs 改走 `ContentSource`；`wb_narrative` 切 `wb_core::blake3`；`feat/i6-poli` 的 `ChronicleEntry` 与 `wb_sim::story` 的编年史统一（P1-11）。
- **子任务切分**：① `[编码]` `wb_narrative` 哈希切换（1 行级改动 + 测试）；② `[编码]` `wb_net` rebase 去重（hash/codec/HashCadence）；③ `[编码]` `wb_mod` rebase 去重（DefPatchOp/ContentSource/SystemId）。

#### P1-11 事件/编年史多模型并行且无共享只读视图；JSON 解析器三份
- **证据**：`wb_api::EventRef{id}`（`view.rs:202`）占位；`wb_sim::story`（已合并：`story/chronicle.rs`、`story/event.rs` `HistoryEvent`、`story/observer.rs`）；`wb_save::entities::EventRecord`（`entities.rs:115`）；分支 `feat/i6-poli` `ChronicleEntry`（`poli/mod.rs:774`）、`ChronicleKind`（721）；分支 `feat/i6-timeline` `wb_save::timeline`；`wb_headless::json::JsonValue`（`json.rs:10`）vs `wb_narrative::value::Value`（`value.rs:18`）vs `feat/i5-atlas:atlas/json.rs:15`。
- **影响**：UI-SCR-09/17、narrative、timeline、回放、音频各自读不同事件模型，字段不一致；三份 JSON 解析器在嵌套/错误/数字精度上行为可能不同。
- **最小改法**：`wb_api` 定义 `ChronicleView` + 单一 `ChronicleItem`（见 §2.2）；`wb_sim::story` 实现它，`wb_save::timeline`/`wb_narrative`/`wb_app` 只读；JSON 统一：`wb_headless::json` 与 `wb_narrative::value` 至少共享一份（如放 `wb_core::json` 或 `wb_api` 旁路工具），`wb_render::atlas::json` 在合并时复用同一份。
- **子任务切分**：① `[编码]` `wb_api::ChronicleView`/`ChronicleItem` + `wb_sim::story` 适配；② `[编码]` JSON 解析器统一（先合并 headless/narrative 两份；i5-atlas 合并时跟随）。

### P2（改进项，可随相关任务顺带）

- **P2-1** `wb_world` 未声明 R0 允许的 `wb_api`/`wb_data` 边；`CellCoord(u32)`（`elem/bridge.rs:25`）与 `wb_api::Cell(u16)` 不一致。建议：声明边（按需）；`CellCoord` 改 `Cell` 或明确 u32 为粗格坐标并在文档注明。
- **P2-2** `wb_world::terrain::Layer`（`terrain.rs:512`）与 `wb_api::ids::Layer` 同名异义。建议改名 `FieldLayer`（仅 `wb_world` 内，低风险）。
- **P2-3** `wb_world::gen::hash::Hasher256`（`gen/hash.rs:21`）为草案非 BLAKE3；`r#gen` 与 `worldgen` 双路径（`lib.rs:76/101`）。建议：随 P0-3/P1-1 换 BLAKE3 并 bump `GEN_VERSION` 重录金值；`r#gen` 标 `#[doc(hidden)]`。
- **P2-4** `wb_sim::freq::splitmix64`/`sys` 别名（`freq.rs:39` 等）与 `wb_sim::phase` 常量重复；`wb_sim::econ/state.rs` 的 `fnv1a_64` 指纹。随 P0-3 清理。
- **P2-5** `wb_headless` 6 条空挂依赖；`report.rs` 中 `phase_ms_p95`/`chronicle_entries_appended` 等占位指标（`report.rs:1014-1016`）在 `ToyDriver` 下恒 0/占位。接真实驱动时一并填/删。
- **P2-6** `wb_render::audio/table.rs` 4,116 行 + `events_gen.rs` 1,096 行为代码常量表；`AudioEvent` 与 `wb_api` 事件类型脱节。随 P1-7 数据化。
- **P2-7** `wb_render::ui` 仅布局几何 + 占位字体（8×8/16×16，`ui.rs:37-39`）；`UiInstance`（387）未被 `wb_app` 消费；`UiLayout` 仅 desktop。随 P0-2 补齐真实字体与响应式。
- **P2-8** `wb_app/src/lib.rs` 864 行混合 CLI/Demo/图集/SceneFrame；`parse_args` 返回 `Result<_, String>`（`lib.rs:108`）。随 P0-2 拆分 + P1-6 改错误类型。
- **P2-9** `wb_save::entities::{TestEntity, EventRecord}` 命名（`entities.rs:26/115`）进入生产 `Snapshot`；`pub mod fixture`/`TestSim`（`lib.rs:80/98`）。建议改名/迁 `wb_sim` 类型或标 `test-fixtures` feature。
- **P2-10** `pub` 面约 5,100 项；`wb_api/lib.rs:49-54` 6 条 `pub use *`；`wb_headless` 全 `pub mod`；`wb_render::audio::*` 生成表公开。见 4.3 收窄建议。
- **P2-11** 几何类型未统一：`wb_path::types::Rect`（`types.rs:147`）、`wb_api::ids::Aabb`（`ids.rs`）、`wb_render::vec::Vec2`、分支 `atlas::Rect/Point/Size`；`wb_core::CoreError` 在 `wb_core` 外近乎未用；`wb_data::q12::Q12` 与 `wb_core::Q12` 重复。建议：几何类型按层归属并在文档标注（sim 用 `Aabb`/`Cell`，render 用 `Vec2`/f32）；`CoreError` 仅 `wb_core` 内部使用即可但需在文档说明；`Q12` 待 `wb_core::Q12` 提供 serde feature（或 `wb_data` 保留转换层并删除重复逻辑）。
- **P2-12** `wb_api/src/lib.rs` 704 行内联测试（63-766）；`missing_docs` 显式属性仅 3 crate；`wb_render/Cargo.toml:3` description 未含 audio/UI。建议测试迁 `tests/`、统一 `#![warn(missing_docs)]`、更新 description。

### Top 3–5 最值得马上做的结构整改

1. **P0-1 生产模拟聚合根与端口接线（`Simulation` + `SimDriver` 上移 + `ViewSource`/`PowerHandler`/`SaveSectionProvider`）**——一处解锁 UI、渲染、存档、回放、联机全部下游；不做则所有层继续各自拼装 Demo。
2. **P0-2 `wb_app` 模块化骨架（AppShell/Screen/Panel/UiBackend/ViewModel/Intent/InputMap/Theme/i18n/AssetSource/RenderBackend）**——在写第一个正式页面前立边界，否则 31 个页面必然堆进 `main.rs`；也是 U38/U40 的"可替换"前提。
3. **P0-3 类型/哈希/时间常量单一真源**——先做 BLAKE3 唯一化（`wb_core::blake3`）+ `StateHash`/`HashCadence` 统一 + `wb_path::Cell` 切 `wb_api::Cell`（注意重录 A* golden），成本低、收益覆盖全仓确定性。
4. **P0-4 分支合并前结构对齐（i5-atlas rebase 去重、wb_sim::ai DSL 去重、wb_mod DefPatchOp、i1-wbhash 落点改 wb_core::blake3）**——避免合并即冲突/再制造重复。
5. **P1-1 数据驱动闭环（合并 content + `wb_data` 接入 `Simulation` + 硬编码表改数据表）**——让"新增物种/规则/神力零改代码"从口号变成可验证路径。

---

## 6. 巡检复检清单

### 6.1 可自动检查项（建议写成 `workspace/scripts/patrol_b_checks.sh` 或 node 脚本，输出 JSON 供趋势对比）

1. **依赖方向门禁（复用 CI `deps` job）+ 真实使用边**：
   - `cargo tree --workspace --locked --offline -e normal --depth 1` 对照 R0 允许表；
   - 真实边：`grep -rnE "(^|[^a-z_])wb_(core|api|world|data|sim|save|path|headless|mod|narrative|net|render|app)::|use wb_" crates/<c>/src` 排除 `as _` 与注释行；输出"声明但未使用边"清单（当前：wb_sim→world/path/data、wb_headless→6、wb_save→data、wb_render→core、wb_app→core）。
2. **`pub` 面统计**：每 crate `^\s*pub (fn|struct|enum|trait|type|const|static|mod|use)` 计数（排除 tests）；`pub use .*\*` 检测（当前 `wb_api/src/lib.rs:49-54` 6 条）；`#![warn(missing_docs)]` 属性存在性；单 PR 新增 pub 项清单。
3. **超大文件门禁**：`find crates -path "*/src/*" -name "*.rs" -not -name "tests.rs" | xargs wc -l`，阈值 >800 提示、>1500 失败/告警；同时输出内联 `#[cfg(test)]` 起始行以区分"代码 god file"与"测试膨胀"；按 crate 输出总行与 pub 数（当前：wb_sim 38,463/1,404、wb_world 26,961/882、wb_render 18,277/924）。
4. **trait 清单核对**：`grep -rnE "^\s*pub trait " crates --include=*.rs` 全量列出；对每个 trait 统计 `impl ... for` 命中（排除 `wb_api/src/lib.rs` Dummy、`fixtures`、`tests`、`examples`），标"零生产实现"（当前：ViewSource/PowerHandler/HookHost/SnapshotSource/SaveSectionProvider/SectionWriter/TileRead/SimDriver/ReplaySim/PassGrid/EditObserver）。
5. **Bevy/引擎泄漏 grep**：`grep -rn "bevy" crates --include=*.rs --include=*.toml`，白名单仅 `wb_app/src/main.rs`（`#[cfg(feature="bevy_view")]` 内）与 `wb_app/Cargo.toml`、文档注释；禁止 `wgpu`/`winit`/`kira` 出现在非 `wb_app` crate。
6. **重复类型/实现检测**：
   - `grep -rnE "pub (struct|enum|type) (Cell|Layer|Phase|Command|Q12|StateHash|PartsHash|HashCadence|JsonValue|Value|Writer|Reader|PatchOp|AnimState|AnimEventKind|AnimEvent|AnimPlayer|Palette|PaletteId)\b" crates` 按名分组，>1 处即告警；
   - `grep -rnE "blake3::|struct Hasher|Hasher256|PlaceholderDigest32|fnv1a_64" crates/*/src` 统计 hash 实现数（目标=1 处 `wb_core::blake3`）；
   - 时间常量：`grep -rnE "pub const (TICKS_PER_YEAR|YEAR_TICKS|DAY_TICKS|MONTH_TICKS|TICKS_PER_SEASON|SEASON_TICKS|DT_MS|TICK_HZ)\b" crates` 期望除 `wb_core::time` 外均为 `= TimeConsts::...` 别名。
7. **内核 I/O 与墙钟 grep**：`std::fs` 允许仅 `wb_data`（或 `ContentSource` 适配器）、`wb_save`、`wb_headless`、`wb_app`、`wb_mod`；`Instant::now` 允许 `examples/`/`benches/`/`[[bin]]`/`#[cfg(test)]`（当前 `wb_path/src/queue.rs:682` 在库路径 `tick()` 中每 tick 调 `Instant::now()`，仅遥测/可选 wall guard，建议在默认固定工作量模式跳过或标注）。
8. **分支合并健康**：对每个未合并分支 `git merge-tree --write-tree --name-only main <branch>` 输出冲突文件；检查模块路径冲突（`src/foo.rs` 与 `src/foo/mod.rs` 同时存在）；统计分支落后 main 的 commit 数与 diff 行数。
9. **错误/版本常量核对**：`grep -rnE "pub enum [A-Za-z]+Error|impl .*Error for"` 覆盖率；`WB_API_VERSION`、`FORMAT_MAJOR/MINOR`、`NWRP_VERSION`、`CONTENT_SCHEMA_VERSION`、`FREQ_TABLE_VERSION`、`GEN_VERSION` 唯一性。
10. **UI 骨架存在性**：`wb_app/src` 下是否存在 `app/ screen/ panel/ ui/ view_model/ intent/ input/ theme/ i18n/ assets/`；`grep -c "pub trait (Screen|Panel|UiBackend|InputBackend|AssetSource|RenderBackend)"`；`grep -rnE "ButtonInput|MouseWheel|KeyCode" wb_app/src` 非零。

### 6.2 下一轮（r2）应复查项

- [ ] P0-1：`wb_sim::Simulation` 是否存在并实现 `ViewSource`/`WorldView`/`PowerHandler`/`SaveSectionProvider`/`SimDriver`；`wb_headless --driver real` 与 `wb_app::SimHost` 是否可用；`SimDriver` 是否在 `wb_api`。
- [ ] P0-2：`wb_app` 模块树与 trait 是否落地；`ScreenRegistry`/`PanelRegistry`/`UiBackend`/`ViewModelSet`/`UiIntent`/`InputMap`/`Theme`/`LocaleTable`/`AssetSource`/`RenderBackend` 是否存在；P0 页面（UI-SCR-01/02/03/04/05/06/08/12/15/17）进度。
- [ ] P0-3：BLAKE3 是否唯一（`wb_save/src/blake3.rs` 是否已删/重导出；`wb_data/Cargo.toml` 是否已去 `blake3`；`wb_narrative` 是否改 `wb_core`）；`StateHash` 是否唯一；时间常量是否全部别名；`wb_path::Cell/Layer` 是否切 `wb_api`（A* golden 是否重录）。
- [ ] P0-4：`feat/i5-atlas` 是否已 rebase 合并且无 `atlas.rs`/`atlas/` 双路径与 Anim/Palette 重复；`wb_sim::ai::rules` 是否消费 `wb_data::dsl`；`wb_mod::PatchOp` 是否改名；`feat/i1-wbhash` 是否落到 `wb_core::blake3`。
- [ ] P1-1：`content/` 是否合并 main；`wb_data::load_dir("content")` 是否通过；`wb_world::gen::biomes`/`wb_sim::econ` 是否改由 `wb_data` 驱动；`wb_sim`/`wb_world` 对 `wb_data` 真实调用数。
- [ ] P1-2：`SaveSectionProvider` 是否接入 `SaveBuilder`/`SaveReader`；`SaveCodec`/`WorldSnapshot`/`ReplayStore` trait 是否存在；`Snapshot` 是否仍含 `TestEntity`/`EventRecord`。
- [ ] P1-5：`CommandKind` 变体数；`EntityView`/`SettlementSummary`/`EventRef` 字段；`wb_api` 内联测试是否迁出；`wb_api` 未消费类型数是否下降。
- [ ] P1-6：错误 `Error` 覆盖率；`SaveError` 是否升级；`wb_app`/`wb_headless` 是否仍有 `String` 错误。
- [ ] P1-7/P1-8：`RenderBackend`/`RenderFrame`/`AudioEventSource`/`AssetSource` 是否存在；`wb_app` 是否接 `AudioDirector` 与 `AssetSource`；`build_scene` 是否吃 `&dyn WorldView`；bevy features/CI 白名单是否更新。
- [ ] P1-9：>800/>1500 文件数；`wb_sim`/`wb_world`/`wb_render` 行数与 pub 数；`validate.rs`/`scenario_file.rs`/`freq.rs`/`container.rs` 是否拆分。
- [ ] P1-10/P1-11：`wb_mod`/`wb_net` 是否合并且去重（codec/PlaceholderDigest32/HashCadence/DefPatchOp）；`ChronicleView` 是否统一 story/poli/timeline；JSON 解析器数量是否降为 1–2。
- [ ] 趋势指标：pub 项总数、>800 行文件数、零生产实现 trait 数、重复类型命中数、hash 实现数、`use as _` 空挂边数、未合并分支数。

---

## 附录：关键命令（复现口径）

```bash
cd "E:/新worldbox项目调查/game"
git log --oneline -12; git branch -a
cargo tree --workspace --locked --offline -e normal --depth 1
grep -rnE "^\s*pub trait " crates --include="*.rs"
grep -rnE "impl( <[^>]*>)? [A-Za-z0-9_]+ for " crates --include="*.rs" | grep -vE "tests/|tests\.rs"
grep -rnE "^\s*pub (fn|struct|enum|trait|type|const|static|mod|use)" crates/<c>/src --include="*.rs" | grep -v tests | wc -l
find crates -path "*/src/*" -name "*.rs" -not -name "tests.rs" | xargs wc -l | sort -rn
grep -rnE "^use wb_[a-z]+ as _;" crates --include="*.rs"
grep -rnE "std::fs|fs::read" crates/<c>/src --include="*.rs"
grep -rn "bevy" crates --include="*.rs" --include="*.toml"
git show <branch>:<path>; git merge-tree --write-tree --name-only main <branch>
```

> 备注：本报告为**只读巡检**；未改动 `game` 仓库任何文件；未运行 `cargo build/test`。`main` 在本轮巡检期间被主进程连续合并推进（见头部快照），r2 需以当时 HEAD 重新采集。
