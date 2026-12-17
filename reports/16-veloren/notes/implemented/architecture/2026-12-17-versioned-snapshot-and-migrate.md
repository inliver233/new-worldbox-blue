# Agent Note: rtsim 存档：版本化快照 + 不匹配硬清空 + OnSetup 对账

Status: implemented

## Problem

rtsim 的 `Data` 是包含 `Actor`、`Site`、`Nature`、`Sentiment`、`Report` 等大量内部结构的大对象，字段会随开发频繁变化；同时它又必须跨重启保留"玩家不在场时世界发生了什么"。如果为每个版本手写迁移，维护成本会随字段变动线性增长；如果不存版本直接按 serde 默认值兼容，旧数据会在字段语义变化时静默错位。另一个问题是世界站点 ID（`world` crate 的 `Id<Site>`）与 rtsim 的 `SiteId` 不是同一套 key，读档后需要重新对齐。

## Decision

rtsim 采用"版本化整体快照 + 版本不符就丢弃重生成 + 启动时一次性对账"的策略。

- **版本与格式**：`Data` 首字段是 `version: u32`（`#[serde(default)]`），常量 `CURRENT_VERSION = 11`（`rtsim/src/data/mod.rs:37-40`）。序列化用 `rmp_serde` 的 `from_reader`/`write_named` 写 `data.dat`（`rtsim/src/data/mod.rs:99-113`），`Data::prepare()` 在读后修正非持久缓存（`rtsim/src/data/mod.rs:119`）。
- **不匹配处理**：`RtSim::new` 读档时比较版本，失败或版本不符就走 `should_purge` 或直接丢弃并 `Data::generate` 重新生成（`server/src/rtsim/mod.rs:41-138`，`should_purge` 在 `server/src/rtsim/mod.rs:67-74`）；运维可用 `RTSIM_NOLOAD=1` 跳过读档（`server/src/rtsim/mod.rs:51`），用 `RTSIM_IGNORE_VERSION` 强制尝试读入（`server/src/rtsim/mod.rs:56`）。
- **启动对账**：`Migrate` 规则订阅 `OnSetup`（`rtsim/src/rule/migrate.rs:21-205`），在每次世界加载后核对 rtsim 站点与 `world` 站点、清理失效引用并补建缺失站点。
- **保存路径**：`RtSim::save` 把 `Data` 克隆后交给后台 `save_thread` 写盘（`server/src/rtsim/mod.rs:310-372`）；`rtsim::tick::Sys` 每 60 秒触发一次保存（`server/src/rtsim/tick.rs:540-547`）。
- **同源的其它持久层**：世界地图用带版本枚举的 bincode `WorldFile`（`world/src/sim/mod.rs:548-586`）；角色数据用 SQLite + refinery 迁移（`server/src/persistence/mod.rs:166-181`）；地形持久化是实验特性（`server/src/lib.rs:403-420`）。三者都各自带版本/迁移，不与 rtsim 快照混用。

## Alternatives considered

- **逐版本写迁移函数，保留旧 rtsim 数据** — 最强的理由是升级不丢历史：NPC 关系、资源枯竭、流言都还在。被否的原因是 rtsim 数据是"世界状态缓存"而不是玩家进度，丢弃后可由 `Data::generate` + `Migrate` 重建；维护 N 个迁移分支的成本高于收益。
- **不写版本号，靠 serde 默认值/`#[serde(default)]` 兼容旧数据** — 最强的理由是省去版本管理。被否的原因是字段增删之外还有语义变化（枚举增项、坐标系调整），静默读入会把错误状态带进新版本；硬清空至少保证确定性与可复现。
- **完全不持久化 rtsim，每次启动重新生成** — 最强的理由是没有格式与迁移问题。被否的原因是玩家造成的资源枯竭、NPC 死亡、关系与情绪、流言会全部丢失，"世界演化"在重启后归零。

## Consequences

- **收益**：格式演进成本低，只需 bump `CURRENT_VERSION` 并接受旧状态重置；读档失败有确定回退路径；`Migrate` 把"rtsim 与 world 的 ID 对齐"集中在一处；`RTSIM_NOLOAD`/`RTSIM_IGNORE_VERSION` 提供排障开关。
- **代价与已知上限**：版本升级会重置全部 rtsim 状态（NPC、关系、资源丰度、站点经济缓存）；`RTSIM_IGNORE_VERSION` 可能读入不兼容数据；保存是整对象克隆，且 60 秒一次（`server/src/rtsim/tick.rs:540-547` 留有 `TODO: Use slow jobs`），大世界下写盘成本需要关注；`prepare()` 目前只处理 `quests`（`rtsim/src/data/mod.rs:119`）。当"升级必须保留玩家可见历史"成为需求时需重访。

## Verification

- 版本与序列化：`rtsim/src/data/mod.rs:37-40,99-113,119`。
- 读档与回退：`server/src/rtsim/mod.rs:41-138`（含 `server/src/rtsim/mod.rs:51,56,67-74`）。
- 对账与保存：`rtsim/src/rule/migrate.rs:21-205`；`server/src/rtsim/mod.rs:310-372`；`server/src/rtsim/tick.rs:540-547`。
- 其它持久层：`world/src/sim/mod.rs:548-586`；`server/src/persistence/mod.rs:166-181`；`server/src/lib.rs:403-420`。
