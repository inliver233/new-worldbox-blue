# 06-rim-rs 精炼摘要

- 项目：rim-rs | 来源：https://github.com/BulletTrain222/rim-rs | commit：`b61b88f353b386bc8b4e58e0ab08f15f106a6273`（2026-10-08，唯一提交） | 许可证：MIT OR Apache-2.0
- 技术栈：Rust edition 2024 + Bevy 0.19（仅前端）；`roxmltree`、`serde/serde_json`、`thiserror`、`toml`；工作区 4 crate | 规模：173 个 `.rs`、约 77,281 行（`rimworld_sim` 55,980 行、`rimworld_app` 12,995 行、`rimworld_defs` 6,232 行、`rimworld_assets` 2,074 行）；`#[test]` 414 个、`COMPATIBILITY TODO` 308 处、`DIFFERENTIAL VERIFIED` 6 处
- 架构范式：混合——无引擎依赖的“大 `Sim` 状态机 + 每 job 阶段枚举 driver + 数据驱动 XML Def/ThinkTree/WorkGiver”模拟核心（单线程确定性）；Bevy ECS 只用于前端渲染/输入/自绘 UI
- 一句话定位：运行时读取用户自己安装的 RimWorld 1.6.4871 基础游戏 Defs 与纹理，用 Rust 从零独立复刻其殖民地模拟规则与时序，目标行为兼容但明确“experimental and incomplete”
- 成熟度：实验型高完成度原型（依据：`README.md:27-55`、`docs/status.md:60-73`；无 storyteller/袭击/世界地图/派系/贸易/DLC/Mod；无实际基准数据）

## 五大精华

1. **引擎无关的确定性模拟核心 + 命令入口**：`rimworld_sim` 不依赖 Bevy（`crates/rimworld_sim/Cargo.toml:9-14`），`Sim` 持全部状态（`sim.rs:138-249`），前端只经 `Sim::apply(Command)`/`tick()`/`save()`/`load()` 交互（`sim.rs:654`、`729`、`sim/save.rs:154`、`199`）；Bevy 以 `Time::<Fixed>::from_hz(60)` 在 `FixedUpdate` 按 `SimSpeed` 循环 tick（`app/main.rs:116`、`235-241`），渲染只读 `visual_position()`（`pawn.rs:171-184`）。
2. **哈希错峰 + 相机分频 LOD + 固定系统顺序**：每实体 `id_number` 经 `hash_offset` 决定 60/150/200/250/600 tick 周期任务落在哪个 tick（`hash.rs:8-39`、`sim.rs:1356-1460`）；视野内 1–5 tick、视野外 15 tick 的逻辑更新率（`rimworld_sim/src/camera.rs:30-42`、`72-89`）；`tick()` 的 pawn→地图系统顺序写死（`sim.rs:729-882`）。
3. **XML Def 继承 + 类型化视图 + `DefId<T>` 句柄**：`loader→xml(MayRequire)→inherit→DefDatabase→GameDefs`（`defs/loader.rs:45-80`、`xml.rs:100-171`、`inherit.rs:39-131`、`typed.rs:3362-3396`）；模拟用紧凑索引引用 Def，继承语义只在 XML 层实现一处。
4. **ThinkTree 解释器 + `WorkGiver` 契约 + 声明式预留**：按 `class` 字符串求值 Priority/Tagger/Subtree/SubtreesByTag/PrioritySorter/Conditional/ChancePerHour/JobGiver，未知节点安全降级（`think.rs:222-575`）；工作优先级公式 `naturalPriority+(4-priority)×100000` 与 emergency 分流（`work.rs:129-173`）；`try_issue_job` + region BFS 30 区域回退（`work.rs:486-656`）；`ReservationManager`/`DestinationManager` 无中央队列互斥（`reservation.rs:84-320`）。
5. **确定性 A* 与“房间级”环境系统**：自写 4 叉堆、固定邻居序、octile 启发式与重开余量复刻原游戏寻路（`path.rs:218-266`、`332-420`）；12×12 `Regions` + Portal 门 + 两种 `flood` 推导房间/连通分量（`region.rs:152-224`）；房间温度每 120 tick 均衡、灯光 Dijkstra 泛洪按 `structure_revision` 缓存、电网每 tick 网络级能量结算（`sim/temperature.rs:294-350`、`light.rs:52-137`、`sim/lighting.rs:88-115`、`sim/power.rs:577-734`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **模拟无引擎依赖 + 固定步长 + 命令/只读边界**：`Sim` + `apply/tick/save/load` + 前端只读插值（`sim.rs:654`、`729`；`app/view.rs:141-152`）。
- [Must] **哈希错峰与关注度 LOD**：稳定 `id_number` + hash interval + 相机/视野 `update_rate`（`hash.rs:8-39`、`sim.rs:1356-1467`、`rimworld_sim/src/camera.rs:84-89`）。
- [Must] **数据驱动内容层（继承→类型化→句柄）**：通用树先合并继承，类型化视图按需读字段，句柄类型化（`defs/inherit.rs:39-131`、`typed.rs:18-60`、`3362-3396`）。
- [Must] **ThinkTree/WorkGiver 调度 + 预留/目标互斥**：优先级排序的行为树、giver 列表公式、`ReservationManager`/`DestinationManager`（`think.rs:222-575`、`work.rs:129-173`、`reservation.rs:84-320`）。
- [Should] **最小确定性存档：权威状态 + 重建派生 + 内容指纹 + 清易失缓存**：`SaveGame`/`SAVE_VERSION`/`defs_fingerprint`/`forget_unsaved_state`（`sim/save.rs:40-124`、`133-253`）。

## 避坑与不要照抄 Top 3

1. **不要照抄集中式巨 `Sim`/线性表/每次思考重建上下文**：`Sim` 60+ 字段、`sim.rs` 4,258 行；`pawn(id)`/`pawn_at`/预留表线性扫描（`sim.rs:469-485`、`reservation.rs:84-124`）；`try_issue_job` 每次全量过滤物品且 `can_reach` 对每候选 A*（`work.rs:211-233`、`562-569`）；`think_for` 每次重建多组候选 Vec（`sim.rs:3484-3686`）。规模上千必须加索引/缓存。
2. **不要把 Def 表下标当真值 ID、不要把 `serde(default)` 当迁移**：`DefId` 序列化为表下标，存档不能跨 Def 数据（`sim/save.rs:8-10`）；`SAVE_VERSION=1` 无迁移代码，指纹只含 defName 不含字段值（`save.rs:92-124`）。出现 Mod/热更/跨版本即失效。
3. **不要照抄原游戏魔数、无副作用抽签与“同步即时重寻路”**：如 `IMPASSABLE=10000`、octile 系数 `0.58579004`、`sim/combat.rs:177-180` 无直接作用的 `rng.chance(0.04)`；路径被阻断立即重寻路而非异步（`sim.rs:4205-4208`）；大量规则仍是 `COMPATIBILITY TODO` 近似（308 处），且 `docs/research.md` 未发布、差分录制件不在仓库（`README.md:269-270`、`crates/rimworld_sim/tests/differential.rs:1-11`）。

## 独特亮点（其他项目没有的）

- 以“原游戏 XML + 本地录制 trace 逐 tick 对拍”为规格，并把 RNG 抽签次数、.NET 内省排序、4 叉堆 sift 规则都复刻到代码里（`rand.rs:11-186`、`netsort.rs:1-27`、`path.rs:218-266`）。
- 不复制任何游戏资产：白名单 `.gitignore` + Git hooks/`guard.sh` 字节级审计 + provenance 清单，运行时内存解码用户安装纹理（`docs/provenance.md:13-53`、`.gitignore:1-30`）。
- 以 `ThinkNode_SubtreesByTag`（`insertTag/insertPriority`）和 `giver_class` 字符串分发实现“数据级 Mod 挂点”（`think.rs:327-340`、`832-1014`）。
- 完整实现的多部件健康/能力/护甲/过杀保护与房间温度模型（`health.rs:492-646`、`773-922`、`1161-1180`；`sim/temperature.rs:48-56`、`294-350`）。
- 脚本化 UI 回放（`--play`）与合成点击/截图，可无人值守驱动整条“输入→UI→设计器→命令→模拟→渲染”链（`app/script.rs:1-60`、`autotest.rs:38-110`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）

1. 把世界模拟做成引擎无关的确定性核心，所有玩家/神谕操作走 `Command`；倍速只在固定步内多跑 tick，不改 dt。
2. 实体规模大时用“稳定哈希相位 + 关注度 LOD”摊平周期逻辑；把地图按 chunk 分区维护派生缓存（温度/光照/寻路/区域），变更时只重建脏块。
3. 行为/事件用数据化树 + 权重 + 预留下发，避免中央调度器带来的时序不确定；但要用索引/分桶替换本项目的线性预留与逐候选 A*。
4. 内容层采用“继承合并 → 类型化视图 → 稳定内容 ID”三层；存档保存内容哈希 + 版本迁移 + 读档重建派生，ID 不绑表下标，才能支持 Mod。
5. 从第一天建立固定种子 + 命令日志 + 周期哈希的黄金回放测试；不要复制“无玩法意义的抽签”，除非目标是逐位复刻某个参考实现。

## 局限与未验证项

- 无 RimWorld 安装、无法运行 `cargo test`/差分回放；“行为兼容”结论来自源码注释与静态核对。未逐行精读 `rimworld_assets/src/unity/*`、`typed.rs` 大部分 Def 视图、约 25 个 `sim/*.rs` driver 与 24 个测试文件（见 `READING_LOG.md`）。
- 已知缺口：无 storyteller/袭击/世界地图/派系/贸易/DLC/Mod；心情/精神崩溃、护甲、工作 giver 优先级、派系敌对等多处近似；无性能基准；`docs/research.md` 不在仓库。
- 更强证据见 `REPORT.md`（21,599 中文字，10 章+架构自测十问）、`APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`、`PART_subsystems_driver_notes.md` 与 `notes/`（6 篇 Agent Note，verify=ok）。

## 关键源码路径

- `crates/rimworld_sim/src/sim.rs:729-882` — `Sim::tick` 全顺序
- `crates/rimworld_sim/src/think.rs:222-575` — ThinkTree 解释器
- `crates/rimworld_sim/src/work.rs:129-173`、`534-656` — giver 列表与工作选择
- `crates/rimworld_sim/src/reservation.rs:84-320` — 预留与目标
- `crates/rimworld_sim/src/path.rs:332-420` — A* 搜索
- `crates/rimworld_sim/src/region.rs:152-224`、`442-475` — 区域/房间与 BFS
- `crates/rimworld_sim/src/native_mapgen.rs:344-441` — 地图生成
- `crates/rimworld_sim/src/health.rs:492-646`、`773-922` — 健康与伤害
- `crates/rimworld_sim/src/sim/save.rs:40-124`、`133-253` — 存档
- `crates/rimworld_defs/src/inherit.rs:39-131` — Def 继承
- `crates/rimworld_app/src/main.rs:106-153`、`235-241` — Bevy 装配与固定步
- `crates/rimworld_app/src/ui/mod.rs:633-711` — UI SystemSet

## 置信度与推荐精读指数

- 置信度：高（核心 40+ 文件全文/主体精读、900+ 锚点脚本校验通过；但未运行代码、差分结论未独立复现） | 精读指数：★★★★☆（4/5，强烈推荐读 `sim.rs`、`think.rs`、`work.rs`、`reservation.rs`、`path.rs`、`region.rs`、`health.rs`、`sim/save.rs` 及 `defs/inherit.rs`） | 原文报告：`reports/06-rim-rs/REPORT.md`（约 21,600 中文字；配套 `APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`、`PART_subsystems_driver_notes.md`、`notes/`、`EXTRA_INDEX.md`）
