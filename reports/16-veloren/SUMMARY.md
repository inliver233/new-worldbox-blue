# 16-veloren 精炼摘要

- 项目：Veloren（开源体素开放世界 RPG，灵感来自 Dwarf Fortress / Cube World） | 来源：https://gitlab.com/veloren/veloren | commit：`d193e7ddfbada636fdba36e3c854a58d77318f66`（2026-12-16） | 许可证：GPL-3.0-or-later
- 技术栈：Rust workspace（edition 2024，25 个 crate）；specs ECS + 自研调度/事件；wgpu + winit 渲染；rayon、slotmap、serde/MessagePack、rusqlite + refinery、quinn(QUIC)、wasmtime(WIT 组件) | 规模：11,850 文件，1,026 个 `.rs`，410,074 行 Rust，核心 crate `voxygen`/`common`/`server`/`world`/`rtsim`/`client`
- 架构范式：静态世界生成（`world` crate）+ 独立于区块加载的离屏世界模拟表（`rtsim`）+ 在场 ECS 实体（specs）三层混合
- 一句话定位：玩家离开区块后，世界仍按事件与规则在 rtsim 表里继续演化（人口、资源、流言、补员），区块加载时再把 NPC 提升为 ECS 实体做精确模拟。
- 成熟度：活跃（commit 日期 2026-12-16；工作区版本 0.18.0；rtsim 存档版本已迭代到 11，SQLite 迁移 71 个）

## 五大精华

1. **rtsim 离屏世界模拟层**：全图 NPC/站点/资源/流言/情绪存在一张可持久化的 `Data` 表里（`rtsim/src/data/mod.rs:40-70`），服务器每 tick 由 `rtsim::tick::Sys` 调 `RtState::tick` 发 `OnTick`（`server/src/rtsim/tick.rs:521-537`、`rtsim/src/lib.rs:314-336`），与区块是否加载无关；`world` crate 的 `World::tick` 是空 TODO（`world/src/lib.rs:169-171`）。
2. **Loaded/Simulated 双模式**：`Actor.mode` 只有两态（`rtsim/src/data/actor.rs:43`）；区块加载时把表内 NPC 提升为 ECS 实体并生成 `CreateNpcEvent`（`server/src/rtsim/tick.rs:653-670`），卸载时回表并删除实体（`server/src/lib.rs:979-1042`），`ActorId` 跨模式保持身份。
3. **错峰跳帧 + 累计 dt + 并行**：离屏 NPC 按 `(seed+tick)%10` 分十批思考、累计 10 tick 的 dt、`par_iter_mut` 并行（`rtsim/src/rule/npc_ai/mod.rs:97,111-190`）；补员每 32 tick、清理每 30/100 tick、区块卸载扫描 16 分频（`rtsim/src/rule/architect.rs:27`、`rtsim/src/rule/cleanup.rs:6-9`、`server/src/sys/terrain.rs:329`）。
4. **Action 组合子 AI**：NPC 行为用 `then/choose/repeat/stop_if/interrupt_with/seq/until` 等组合子拼装（`rtsim/src/ai/mod.rs:150,177-408,764`），`humanoid()`/`villager()` 复用片段（`rtsim/src/rule/npc_ai/mod.rs:746,1500`），对话带 600/60/30 秒超时兜底（`rtsim/src/rule/npc_ai/util.rs:49,121,177`）。
5. **一次生成、在线冻结的 Lange-Lerner 站点经济**：世界生成期用 2000 步（每步 3 个月，共 500 年）算价格/劳动力/人口/站间贸易（`world/src/sim2.rs:4`、`world/src/site/economy/context.rs:37-38`），价值 `2^(1-surplus/demand)` 做 0.8 EMA（`world/src/site/economy/mod.rs:899-900`），在线路径不 tick。

## 可复用设计 Top 5（Must/Should）

- [Must] **rtsim 表 + 事件规则**：用 `bind::<Rule, Event>` 把新玩法挂到 `OnTick/OnDeath/OnTheft/OnBlockChange`，主循环零改动（`rtsim/src/lib.rs:162,199-209,298-312`）。
- [Must] **Loaded/Simulated 双模式与 `ChunkStates`**：区块存在性是权威信号，加载/卸载只做提升/降级（`server/src/rtsim/mod.rs:374-379`、`server/src/rtsim/tick.rs:653-724`）。
- [Must] **错峰跳帧 + 累计 dt + `discrete_chance`**：把全图模拟成本摊平且不改变行为速率（`rtsim/src/rule/npc_ai/mod.rs:97,111-149`、`rtsim/src/ai/mod.rs:89-96`）。
- [Should] **区块资源丰度因子 `Nature.chunks[key].res`**：玩家挖走资源方块时按 `max_res` 折算成 0..1 因子，下次生成区块按概率决定资源是否出现，`ReplenishResources` 约 1 小时回满（`server/src/rtsim/rule/deplete_resources.rs:9`、`rtsim/src/data/nature.rs:42`、`rtsim/src/rule/replenish_resources.rs:9-15`）。
- [Should] **分帧可中断 A***：`Astar::poll` 每帧有迭代预算、返回 `Pending/Path/Exhausted`，体素层四档预算（`common/src/astar.rs:101,158`、`common/src/path.rs:1035`），另有站点内/站间两级寻路（`rtsim/src/rule/npc_ai/movement.rs:3,75`）。

## 避坑与不要照抄 Top 3

- **不要把未加载 NPC 常驻为休眠 ECS 实体**：全图 1024×1024 chunk 的 NPC 常驻 specs World 的内存/过滤成本不可控，ECS 组件也没有统一序列化路径；Veloren 用独立表 + 提升/降级解决（被否方案见 `reports/16-veloren/notes/rejected/architecture/2026-12-17-keep-unloaded-in-ecs.md`）。
- **rtsim 存档版本不符直接清空**：`CURRENT_VERSION=11`（`rtsim/src/data/mod.rs:37`），升级即重置全部 NPC/关系/资源丰度；保存仍是主线程整对象克隆，60 秒一次并留有 `TODO: Use slow jobs`（`server/src/rtsim/tick.rs:540-547`）。自研若要保留玩家可见历史，需另行迁移策略。
- **经济/世界演化不能只靠世界生成期一次算完**：当前在线价格与人口不随玩家交易变化（`world/src/lib.rs:169-171` 空 tick、`world/src/site/economy/mod.rs:793` 只在生成期调用）；若自研需要"玩家行为影响市场"，必须把经济 tick 接到事件/规则上并重新做成本预算。

## 独特亮点（其他项目没有的）

- 世界生成包含 100 步水蚀（SPL 下切 + 泥石流沉积 + 土壤/基岩双层，参数见 `world/src/sim/mod.rs:891,1146-1330`、`world/src/sim/erosion.rs:699-750`）与按体积流量生成的河流（`world/src/sim/erosion.rs:219,243`）。
- `RegionMap` 以 512×512 方块为区域做实体订阅与 7 档距离同步降频（`common/src/region.rs:51,74`、`server/src/sys/entity_sync.rs:276-297`）。
- 基于 WASM 组件（WASI 0.2 + `wasmtime::component::bindgen!`）的插件系统与 WIT 接口（`common/state/src/plugin/module.rs:33-66`、`plugin/wit/veloren.wit`）；`SlowJobPool` 按作业类型限流的后台线程池（`common/src/slowjob.rs:48`、`server/src/lib.rs:422-429`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 把"玩家不在场时的世界演化"做成独立于地图区块与 ECS 实体的模拟层：一张持久化表 + 事件总线 + 规则注册，按 tick 驱动。
- 快慢变量分时间尺度：世界生成一次（地形/气候/文明/经济历史）；离屏模拟每 tick 错峰；在场实体 ECS 精确模拟；三者用稳定的实体 ID 连接。
- 身份跨模式保持，加载时创建、卸载时回表；"区块是否加载"用一份权威表（`ChunkStates`）表达，避免多系统各自判断。
- 所有跳帧模拟都要配累计 dt 或与 dt 无关的离散概率，否则帧率/卡顿会改变世界速率。
- 把玩家行为写成事件回写世界记忆：资源方块 → 丰度因子；击杀/偷窃 → 带过期时间的 `Report` 与 `Sentiment`；死亡 → `Architect` 队列补员。

## 局限与未验证项

- 未构建/运行仓库，性能数字来自错峰/预算/并行结构而非实测；离线 NPC 总量与 `wanted_population` 的实际值未运行验证。
- 未逐行读完 `server/src/cmd.rs`、全部 `server/src/events/*` 与 `erode()` 主体；侵蚀伪代码为结构化转写。
- `voxygen` 渲染细节、QUIC 协议与飞艇 AI 只读了关键片段；经济在线是否被管理命令触发未完全排除。
- 所有锚点基于 commit `d193e7d`，行号可能随版本漂移，建议以"符号名 + 路径"检索。

## 关键源码路径

- `rtsim/src/lib.rs:162,314` — `RtState`、事件驱动 tick
- `rtsim/src/rule/npc_ai/mod.rs:97,1500` — 错峰跳帧、`humanoid`
- `server/src/rtsim/tick.rs:521,653` — 在线 tick 与 NPC 提升
- `server/src/rtsim/mod.rs:374` — `ChunkStates`/`LoadedChunkState`
- `rtsim/src/data/mod.rs:37,40` — 版本与 `Data`
- `world/src/lib.rs:133,339` — `World::generate` 与 `generate_chunk`
- `world/src/site/economy/mod.rs:793,899` — 经济 tick 与价值公式
- `common/src/astar.rs:101,158` — 分帧 A*
- `common/src/region.rs:51,74` — `RegionMap`
- `server/src/sys/terrain.rs:329,661` — 卸载 16 分频与视距转换

## 置信度与推荐精读指数

- 置信度：高（42 个核心文件全文精读、89 行阅读台账、锚点脚本校验通过） | 精读指数：★★★★☆ | 原文报告：`reports/16-veloren/REPORT.md`（约 1.50 万中文字）；配套 `ESSENCE.md`（20 条精华）、`APPENDIX.md`（A–H 附录，约 4,400 中文字）、`READING_LOG.md`、`notes/`（7 篇 Agent Note，其中 1 篇 rejected）、`EXTRA_INDEX.md`
