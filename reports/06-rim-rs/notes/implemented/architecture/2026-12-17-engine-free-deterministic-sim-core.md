# Agent Note: 项目最值得抄的架构决策：把模拟核心做成无引擎依赖的确定性 crate，并用命令入口隔离前端

Status: implemented

## Problem

殖民地/世界模拟的核心规则（主循环、AI 调度、寻路、温度、健康、战斗、存档）如果直接写进游戏引擎的 ECS 或对象系统，会同时产生三个问题：第一，模拟只能在带窗口与渲染循环时运行，难以做无头单测与批量差分回放；第二，系统执行顺序受引擎调度器、查询迭代顺序与帧率影响，无法逐 tick 复现参考实现的行为；第三，前端/输入/UI 与模拟状态互相渗透，改界面就可能改变模拟结果。本项目以“读取用户安装的 RimWorld XML Defs、复刻其规则与时序”为目标，必须让模拟可独立运行、可按固定 tick 复现，并且只有一层很薄的前端。

## Decision

项目把工作区拆成 4 个 crate，依赖方向固定为 `rimworld_app → rimworld_sim → rimworld_defs`（另有 `rimworld_app → rimworld_assets`）：`crates/rimworld_sim/Cargo.toml:9-14` 只列 `rimworld_defs, thiserror, serde, serde_json`，`crates/rimworld_defs/Cargo.toml:9-13` 只列 `roxmltree, thiserror, serde`，只有 `crates/rimworld_app/Cargo.toml:9-14` 依赖 `bevy.workspace = true`。`Cargo.toml:28-32` 禁用 `unsafe_code`。

模拟状态集中在 `Sim`（`crates/rimworld_sim/src/sim.rs:138-249`），持有 `Arc<GameDefs>`、`Map`、`Vec<Pawn>`、随机数 `Rand`、预留表、房间温度、电网等；对外暴露的入口只有少量显式方法：`Sim::apply(Command)`（`sim.rs:654`，目前只有 `Command::MoveTo`，`sim.rs:115-118`）、`Sim::tick()`/`advance()`（`sim.rs:729`、`3725`）、`Sim::save()`/`Sim::load()`（`crates/rimworld_sim/src/sim/save.rs:154`、`199`）以及 `plan_path`/`designate_*`/`zone_add` 等语义方法。前端永远不直接写 `Pawn`/`Map` 状态，而是调用这些方法（如 `crates/rimworld_app/src/ui/float_menu.rs:171-185` 的 `sim.apply(Command::MoveTo)`、`crates/rimworld_app/src/ui/designator.rs:666-712` 的设计器调用）。

时间由前端以固定步长驱动：`Time::<Fixed>::from_hz(60)`（`crates/rimworld_app/src/main.rs:116`），`FixedUpdate` 运行 `tick_sim`（`main.rs:152`、`235-241`），按 `SimSpeed.ticks_per_step ∈ {1,3,6,15}` 在一个固定步内循环调用 `Sim::tick()`（`main.rs:155-189`）。渲染只读模拟：`sync_pawns` 每帧按 `Pawn::visual_position()`（`crates/rimworld_sim/src/pawn.rs:171-184`）把格坐标插值为连续位置（`crates/rimworld_app/src/view.rs:141-152`），图像资源变化由 `Map` 的 revision 号驱动（`map.rs:358-400`、`crates/rimworld_app/src/graphics.rs:499-515`）；相机只通过 `set_update_rate` 把 LOD 分频写回模拟（`view.rs:154-182`）。

确定性不只靠“单线程”：周期任务用实体 `id_number` 的哈希偏移错开（`crates/rimworld_sim/src/hash.rs:8-39`、`sim.rs:1356-1460`）；随机使用计数器式 `Rand` 并显式规定抽签次数语义（`rand.rs:11-186`）；平局顺序用保序容器（`Vec`/`BTreeMap`）与复刻的 .NET 排序（`netsort.rs:14-27`）固定；周期性缓存只在 revision 或状态键变化时失效（`sim/lighting.rs:88-115`、`health.rs:924-952`）。

## Alternatives considered

- **直接把模拟写成 Bevy ECS 系统（组件 + Schedule + SystemSet）** — 最强论据：Bevy 已经在前端使用，ECS 天然支持并行调度、组件插入式扩展、用查询按需筛选实体，省掉“大 Sim 结构 + 手写遍历”的样板代码。否掉的原因：本项目第一目标是“与原游戏逐 tick 行为一致”，而 ECS 的系统执行顺序、查询迭代顺序、并行调度都需要额外约束才能固定；模拟还会被迫依赖 Bevy，使 `--check` 式无头验证、差分回放与测试都要启动引擎运行时；现行 `Sim` + `Vec<Pawn>` 顺序遍历 + 显式 `tick()` 顺序能直接对照原游戏的 `Pawn.Tick`/`MapUpdate` 顺序（`sim.rs:725-730`、`860-881`）。
- **在现有游戏进程/程序集外做绑定或直接移植其 C# 逻辑** — 最强论据：规则、常量与时序可以直接从参考实现得到，不必靠观察与数据推敲。否掉的原因：许可与 provenance 政策禁止分发/复制游戏代码或数据（`docs/provenance.md:13-31`），且 README 明确“not a decompiled copy / not an automated C#→Rust conversion”（`README.md:12-20`）；因此项目选择“XML 数据做规格、行为独立重写”的路线。
- **把模拟作为仅运行时内存对象的库函数（无状态容器），由调用方持有 World 并每帧调用零散函数** — 最强论据：状态所有权更清晰、无巨型结构体。否掉的原因：大量跨系统共享状态（预留表、区域、房间温度、电网、随机流）需要统一生命周期与存档快照；集中到 `Sim` 使 `save/load`、重建派生（`sim/save.rs:199-253`）与测试构造更直接。

## Consequences

- **收益**：模拟可以在无窗口、无 Bevy 的情况下构造与 `tick`（`crates/rimworld_sim/src/lib.rs:1-4`、`tests/` 中大量合成 Defs 测试）；前端可替换（桌面 Bevy、脚本回放、未来移动端）；固定步长与 `ticks_per_step` 让暂停/1x/3x/6x/15x 共享同一套逻辑；渲染与模拟解耦后，前端可以只读插值而不影响确定性。
- **代价与已知上限**：`Sim` 有 60+ 字段、`sim.rs` 约 4,258 行，系统之间通过 `impl Sim` 方法直接耦合，新增状态要同步构造器、`save.rs` 的 `SaveGame` 与 `serde(default)`；单线程实现没有并行利用多核。重访信号：当单 tick 时间超过 16ms 且 profiler 指向模拟逻辑（而非渲染/前端）时，需要把不共享可变状态的批处理（光照、温度、独立区域）拆成确定性并行，并保持固定归并顺序与分片随机流；若需要热插拔玩法系统，再考虑把 `impl Sim` 拆成显式 feature/trait 注册表。

## Verification

依赖边界可通过 `cargo tree -p rimworld_sim` 查看不包含 `bevy`（本环境未运行构建，仅静态核对 `crates/rimworld_sim/Cargo.toml:9-14`）；`sim.rs` 与 `think.rs`、`health.rs`、`ranged.rs`、`mood.rs`、`rand.rs` 内均有不依赖安装的单元测试（如 `rand.rs:233-262`、`ranged.rs:742-880`），前端路径由 `crates/rimworld_app/src/script.rs` 的 `--play` 与 `autotest.rs` 覆盖。
