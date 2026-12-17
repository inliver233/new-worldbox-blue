# 16-veloren 深度调研报告：Veloren

> 证据基准：本地仓库 `repos/16-veloren`，commit `d193e7ddfbada636fdba36e3c854a58d77318f66`（2026-12-16，`Merge branch 'weblate-translation' into 'master'`）。全文路径均相对 `repos/16-veloren/`；行号以该 commit 为准。凡属推断/归纳均显式标注。

## 0. 元信息与仓库速览

- 项目 / 仓库 URL / 本地路径：Veloren；https://gitlab.com/veloren/veloren ；`E:\新worldbox项目调查\参考项目\repos\16-veloren`
- commit：`d193e7ddfbada636fdba36e3c854a58d77318f66`，提交时间 2026-12-16T20:13:05Z，分支为 `master` 上活跃合并（`git log -1`）。
- 许可证：`Cargo.toml:37` 为 `GPL-3.0-or-later`；`Cargo.toml:36` 版本 `0.18.0`，edition 2024。
- 规模：非 `.git` 文件共 11,850 个；`.rs` 文件 1,026 个、共 410,074 行；其余主要为 `.vox` 4,753、`.ron` 2,859、`.ftl` 1,342、`.png` 898、`.ogg` 645、`.sql` 71、`.glsl` 67。Rust workspace 成员 25 个（`Cargo.toml:3-29`）。
- 各 crate 代码量（`.rs` 文件数/行数）：`common` 277/86,217；`rtsim` 33/11,533；`world` 118/74,843；`server` 95/52,151；`server-cli` 10/1,592；`client` 15/5,946；`network` 33/11,285；`voxygen` 443/166,312。
- 维护状态：活跃（最近提交 2026-12-16，CI/WeBlate 持续合并）；但 `rtsim`、经济、插件、持久化地形等仍大量标注 TODO/FIXME，处于"可玩但持续重构"阶段。
- 一句话定位：受 Cube World / Dwarf Fortress / BotW / Minecraft 启发的体素开放世界多人 RPG 动作冒险游戏，带一个离屏全图实时模拟层 `rtsim`。

## 1. 项目定位与架构总览

### 1.1 解决的问题与设计目标

Veloren 的服务器把世界拆成两个时间尺度完全不同的层：

1. **静态世界底盘（`world` crate）**：一次性（或由缓存文件加载）生成整张 1024×1024 chunk（每 chunk 32×32 水平方块）的地形、气候、河流、生物群系、文明、站点（site）、道路（track）、飞艇航线与站点经济。生成后它在运行期基本只读，`world/src/lib.rs:169-171` 的 `World::tick` 目前是空实现，注释直接写 `// TODO`。
2. **动态离屏层（`rtsim` crate）**：对全图数万高等级 NPC（"tens of thousands of NPCs"，`rtsim/src/lib.rs:31-32`）做低分辨率、全图同时运行的实时模拟，负责 NPC 行为、迁徙、死亡与补员、资源消耗与恢复、流言/情绪、任务与对话等。

`rtsim/src/lib.rs:1-25` 的模块文档把边界讲得很清楚：rtsim 管高层描述与协调（NPC AI、阵营冲突、站点/人口/迁徙、经济/工业/贸易/运输、野生动植物/灾害/气候、任务与涌现叙事），**故意不碰**道具、战斗、精细移动、物理、小尺度生成与生成细节。它必须在 "性能、可持久化易迁移、容忍不可预测性、规则组合趋向稳定平衡" 四个目标之间折中（`rtsim/src/lib.rs:29-37`）。

### 1.2 顶层模块图与目录职责

```
                 ┌───────────── server-cli ─────────────┐  30 TPS 主循环
                 │                    │                  │
              voxygen(客户端渲染)    server(权威状态机)    network / network/protocol
                                      │  ├─ common/state (specs ECS + dispatcher)
                                      │  ├─ common/systems (物理/控制/战斗)
                                      │  ├─ server/sys (terrain/entity_sync/agent/...)
                                      │  ├─ server/rtsim (RtSim 宿主 + tick 系统 + 钩子)
                                      │  └─ server/persistence (SQLite 角色) + terrain_persistence(实验)
                                      │
           ┌──────────────────────────┴──────────────────────────┐
           │                            │                        │
        world(静态世界)             rtsim(离屏模拟)          common(共享类型/组件/资产)
     sim/erosion/civ/site/economy   data/rule/ai/generate     ecs/state/net/systems/terrain/trade...
```

顶层目录职责（均在 `Cargo.toml:3-29` 列为 workspace 成员）：

| crate/目录 | 职责 | 关键入口 |
|---|---|---|
| `common` | 共享组件、资源、事件、地形体素、交易/物品定义、A* 与寻路 | `common/src/lib.rs:1-78` |
| `common/ecs` | 对 `specs` 的 `System` 包装、`Phase`/`Origin`、系统接线 `dispatch` | `common/ecs/src/system.rs:239-254` |
| `common/state` | `State`（specs World + Rayon 调度器）、tick、地形变更落盘、插件内存管理 | `common/state/src/state.rs:135-140,847-925` |
| `common/systems` | 实体物理、控制、角色行为、buff、投射物、光环等"微观"本地系统 | `common/systems/src/lib.rs:24-46` |
| `common/net`、`network`、`network/protocol` | QUIC/TCP 传输、消息、组件同步包、插值 | `common/net/src/sync/*.rs` |
| `world` | 世界生成（高程/侵蚀/河流/气候/群系/悬崖）、文明与站点、经济模拟、区块装饰 `generate_chunk`、LOD zone | `world/src/lib.rs:102-171,339-614` |
| `rtsim` | 离屏模拟：`RtState`、事件、规则、NPC 组合子 AI、数据表、生成器 | `rtsim/src/lib.rs:162-337` |
| `server` | 权威服务器：主 tick、实体同步、区块生成/卸载、rtsim 宿主、持久化、命令与事件 | `server/src/lib.rs:792-1042` |
| `server-cli` | 服务器可执行入口、30 TPS 时钟、TUI/Web 管理 | `server-cli/src/main.rs:49,287-441` |
| `voxygen` | 客户端渲染与前端 | `voxygen/` |
| `plugin` | WebAssembly 插件示例与 WIT 接口 | `plugin/README.md:1-28`，`plugin/wit/veloren.wit` |

### 1.3 模块依赖方向与分层边界

- 依赖严格单向：`rtsim → world → common`，`server → {rtsim, world, common, network}`，`client/voxygen → common, network`。`rtsim` 刻意不依赖 `server`，只依赖 `world` 的只读索引 `IndexRef` 与 `World`（`rtsim/src/lib.rs:160` 的 `use world::{IndexRef, World};`），因此可直接复用 world 的站点、路网、飞艇航线。
- `rtsim` 刻意**不使用 ECS**：`rtsim/src/lib.rs:56-65` 说明其数据访问是离散、不规则的，优化"按 ID 查找"而非"批量迭代"，"更像一个简单的关系数据库加上大量业务逻辑"。这一点与 `common/state` 里 `specs` ECS 的微观模拟形成清晰的双层边界。
- 两边通过窄接口通信：服务端把 ECS 实体映射到 `rtsim::ActorId`（`common/src/comp/agent.rs:632-655` 的 `Agent.rtsim_controller` 与 `rtsim_outbox`；`rtsim/src/ai/mod.rs:119-129` 的 `ActorSystemData` 持有 ECS 的 `ReadStorage<comp::Pos>`、`IdMaps` 等）。

### 1.4 一次典型运行的数据流/控制流

1. `server-cli` 以 30 TPS 固定目标步长驱动 `Clock`（`server-cli/src/main.rs:49,299,324,437`），每 tick 调 `Server::tick(Input::default(), clock.game_dt())`。
2. `Server::tick` 按文件内注释的 9 步顺序推进（`server/src/lib.rs:825-844`）：收输入→处理事件→收客户端网络消息→`state.tick`（跑所有 ECS 系统）→应用地形队列→`run_sync_systems` 同步客户端→持久化更新→指标→返回前端事件。
3. `State::tick` 先推进 `TimeOfDay`/`Time`/`ProgramTime`，并以 `MAX_DELTA_TIME=1.0` 截断 `DeltaTime`（`common/state/src/state.rs:57,866-877`），随后一次性 `dispatcher.dispatch(&self.ecs)` 并行执行所有已接线系统（`common/state/src/state.rs:881`；依赖关系由 `dispatch::<T>(builder, &[deps])` 声明，`common/ecs/src/system.rs:249-254`、`common/systems/src/lib.rs:24-46`），最后 `maintain_ecs()` 与 `apply_terrain_changes`。
4. 服务器系统接线在 `server/src/lib.rs:350-366`：先 `add_local_systems`，再 `sys::msg`、`sys::*`、`rtsim::add_server_systems`、`weather::add_server_systems`。`rtsim::add_server_systems` 注册 `rtsim::tick::Sys`，并声明它依赖 `common_systems::phys::Sys`（`server/src/rtsim/mod.rs:381-383`、`server/src/rtsim/tick.rs:474-476`：`Phase::Create`、`Origin::Server`）。
5. `Server::tick` 在 `state.tick` 之后调用 `self.world.tick(dt)`（空操作，`server/src/lib.rs:916`、`world/src/lib.rs:169-171`），再根据 `TerrainChanges::removed_chunks` 通知 rtsim 区块卸载（`server/src/lib.rs:928-936`），并按"所在区块已卸载且无 Presence"删除 ECS 实体、回写 `hook_rtsim_entity_unload`（`server/src/lib.rs:979-1042`）。
6. 存档：角色/物品走 SQLite（`server/src/persistence/mod.rs:166-181`）；rtsim 整块 `Data` 每 60 秒被克隆后送进专用保存线程写 MessagePack 文件 `data.dat`（`server/src/rtsim/tick.rs:540-547`、`server/src/rtsim/mod.rs:310-372`）。

### 1.5 全模块覆盖表（顶层目录与主要 crate，结合 `Cargo.toml:3-29`）

下表按顶层目录/workspace 成员逐行列出职责、关键文件、本次精读程度与可借鉴点；"精读"指用 Read 通读全文或核心部分，详见 `READING_LOG.md`。

| 顶层路径 / crate | 职责 | 关键文件 | 本次阅读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|
| `world`（`veloren-world`） | 静态世界底盘：地形生成、侵蚀水文、气候群系、文明站点、经济历史模拟、区块装饰、LOD zone | `world/src/lib.rs`、`world/src/sim/mod.rs`、`world/src/sim/erosion.rs`、`world/src/site/economy/*`、`world/src/civ/mod.rs`、`world/src/column.rs`、`world/src/block.rs`、`world/src/layer/*` | 精读（`lib.rs`/`sim2.rs` 全文；大文件分段通读） | 噪声高程→SPL+泥石流侵蚀→填洼汇流→河网→温湿→群系→site/civ/track/airship→2000 步经济历史→按需 `generate_chunk` 分层装饰；`World::tick` 为空（`:169-171`） | 生成与运行彻底解耦；只存高度/基岩的版本化地图缓存；资源用 chunk 丰度因子而非逐块状态 |
| `rtsim`（`veloren-rtsim`） | 离屏全图实时模拟：NPC 行为、流言/情绪、死亡补员、资源恢复、任务对话、飞艇 AI | `rtsim/src/lib.rs`、`rule/npc_ai/mod.rs`、`rule/npc_ai/movement.rs`、`rule/simulate_npcs.rs`、`rule/architect.rs`、`rule/migrate.rs`、`data/actor.rs`、`ai/mod.rs` | 精读（核心 20+ 文件全文） | `RtState` 事件+规则；`DenseSlotMap` 表；`NpcAi` 10 tick 错峰 + `par_iter_mut`；`SimulateNpcs` 粗粒度移动；`Architect` 配额补员；`Data` MessagePack + 版本号 | 表驱动+事件规则替代 ECS 做宏观层；Loaded/Simulated 双态；`Action` 组合子 AI；信息/情绪带容量与衰减 |
| `server`（`veloren-server`） | 权威服务器：主 tick、实体同步、区块装卸、rtsim 宿主、持久化、命令与事件 | `server/src/lib.rs`、`sys/terrain.rs`、`sys/entity_sync.rs`、`sys/subscription.rs`、`rtsim/mod.rs`、`rtsim/tick.rs`、`persistence/mod.rs`、`terrain_persistence.rs`、`cmd.rs`、`events/*` | 精读（`rtsim/*`、`persistence/mod.rs` 全文；`lib.rs`/`terrain.rs`/`entity_sync.rs` 核心段落） | `Server::tick` 9 步顺序；`ChunkGenerator`+慢作业池；RegionMap 订阅 + 距离分频同步；SQLite+refinery 迁移；rtsim `hook_*` 事件入口 | 区块/实体/存档三套生命周期在 tick 中显式排序；rtsim 以窄钩子接入服务器 |
| `server/agent`（`veloren-server-agent`） | 在场 NPC 的底层行为节点、攻击与动作实现 | `server/agent/src/action_nodes.rs`、`attack.rs`、`util.rs` | 分段 | `idle` 节点读取 `rtsim_controller.activity` 并由 `path_toward_target` 转为控制输入；`attack.rs` 处理近战决策 | 宏观"意图"与微观"执行"分离；状态机节点按优先级短路 |
| `server-cli`（`veloren-server-cli`） | 服务器可执行入口：30 TPS 时钟、TUI/Web 管理、退出协调 | `server-cli/src/main.rs`、`tui_runner.rs`、`shutdown_coordinator.rs` | 核心段落 | `const TPS=30`（`:49`）、`Clock` 目标步长（`:299`）、`server.tick`（`:324`）、`clock.tick`（`:437`） | 固定目标帧长 + 时钟微调（`MAX_GAME_DT`/`NUDGE_RATE`） |
| `common`（`veloren-common`） | 共享组件/资源/事件/地形/物品/交易/寻路/网络同步类型与 rtsim 桥接 | `common/src/event.rs`、`rtsim.rs`、`path.rs`、`astar.rs`、`region.rs`、`clock.rs`、`slowjob.rs`、`lod.rs`、`trade.rs`、`terrain/mod.rs`、`comp/agent.rs` | 精读（`astar.rs`、`event.rs` 头部、`region.rs`、`clock.rs`、`lod.rs`、`rtsim.rs` 全文） | `EventBus(Mutex<VecDeque>)`；`Astar::poll` 分帧；体素 A* 预算表；RegionMap bitset；慢作业池；双模桥接类型 | `Astar` 可中断/可分帧是低成本大地图寻路基座；`RtsimController`/`NpcInput` 双向窄接口 |
| `common/ecs` | `specs::System` 包装 `Job<T>`、`Phase`/`Origin`、`dispatch` 依赖接线、CPU 时间线指标 | `common/ecs/src/system.rs` | 全文 | `Job<T>::run` 计时并对 >500ms 系统告警；`dispatch::<T>(builder,&[deps])`；`gen_stats` 估算线程占用 | 统一的系统遥测包装与并行度可视化 |
| `common/state` | 双端共享 `State`：specs World、Rayon 调度器、`State::tick`、地形变更应用、插件内存访问 | `common/state/src/state.rs`、`plugin/*` | 全文（`state.rs` 976 行） | 一次 `dispatch` 并行跑所有系统；`apply_terrain_changes_internal` 处理方块更新/邻接精灵失效；`MAX_DELTA_TIME=1.0` | "一次并行 dispatch + tick 后维护/事件"的简洁主循环；地形改动以 `BlockDiff` 统一回传 |
| `common/systems` | 本地模拟系统：插值、tether、mount、controller、character_behavior、buff、stats、phys（碰撞/天气）、projectile、melee、shockwave、arcing、beam、pool、aura | `common/systems/src/lib.rs`、`phys/mod.rs`、`phys/collision.rs`、`projectile.rs`、`buff.rs` 等 | 接线全文；其余检索/头部 | 系统间以 `dispatch` 依赖数组组网（phys 依赖 interpolation/controller/mount/stats） | 物理/控制/战斗分层清晰，依赖显式声明 |
| `common/net` + `network` + `network/protocol` | 网络消息、组件同步包、增量追踪、客户端插值；QUIC/TCP 传输与握手 | `common/net/src/sync/*`、`common/net/src/msg/*`、`network/src/*`、`network/protocol/src/quic.rs` | 检索/头部（同步、区域已分段读） | `UpdateTracker<C>` 基于 `Tracked` 存储；`EntitySyncPackage`/`CompSyncPackage`；`InterpBuffer`；QUIC 协议 | 同步包只发变更；插值缓冲在客户端平滑 |
| `common/assets`、`common/base`、`common/dynlib`、`common/frontend`、`common/i18n`、`common/query_server` | 资产加载（RON/bin/vox/ogg）、最小基础依赖、热重载动态库、前后端共用设施、本地化 `Content`、查询服务 | 各自 `Cargo.toml`/`src/lib.rs` | 检索 | `FileAsset`/`AssetExt`/`load_ron`；`Content::localized`；`veloren-world` 可经 `use-dyn-lib` 动态加载 | 资产与文本全数据驱动；热重载只重载 world 库并 `reload_chunks_inner`（`server/src/lib.rs:807-823`） |
| `client`（`veloren-client`） | 客户端连接与本地 `State` 推进：收发消息、输入 `Controller`、`Client::tick`、地形请求/卸载、单机/机器人二进制 | `client/src/lib.rs`、`init.rs`、`bin/swarm.rs`、`bin/bot/*` | 分段（`tick` 2251-2415、`tick_terrain` 2427+、头部） | `Client::tick` 7 步（输入→消息→本地更新→`state.tick`→地形→物理上报→返回）；60Hz 测试时钟（`SPT=1/60`，`:3499`）；客户端也跑 `add_local_systems`（`:616`） | 客户端/服务器共享同一 `State` 与系统集合，仅按 `GameMode` 与注册表裁剪 |
| `voxygen` 及子 crate（`anim`/`credentialstore`/`egui`/`i18n-helpers`） | 客户端前端：winit 事件循环、wgpu 渲染管线、greedy meshing、专用 mesh worker 线程、LOD terrain/object 管线、UI/HUD/音频/单人模式 | `voxygen/src/run.rs`、`render/renderer/*`、`render/pipelines/lod_terrain.rs`、`mesh/greedy.rs`、`scene/terrain/mod.rs`、`scene/lod.rs` | 检索/头部 | `winit` 事件循环 + 手写状态机；`mesh_worker`（`voxygen/src/scene/terrain/mod.rs:239-289`）在独立线程生成不透明/流体网格；`lod_terrain`/`lod_object` 渲染服务器下发的 LOD zone | 渲染与模拟彻底解耦；体素用 greedy meshing + 远景实例化 LOD |
| `plugin` | WASM component 插件示例（hello/anim）、WIT 接口 `veloren.wit`、打包脚本 | `plugin/README.md`、`plugin/wit/veloren.wit`、`plugin/examples/*` | 全文（README/WIT 头部） | `wasmtime` component model + WASI 0.2；tar 打包；sha256 缓存；`EcsWorld` 借用守卫 | 用 WIT 契约把 Mod 能力限制在显式接口内（仍处 WIP） |
| `assets` | RON 数据表、FTL 翻译、VOX 模型、OGG 音频、PNG 纹理、世界地图资产 | `assets/`（`.ron` 2,859、`.vox` 4,753、`.ftl` 1,342、`.ogg` 645） | 统计与抽样引用 | `common.entity.*`、`common.professions`、`common.abilities.*`、`world.map.veloren_0_18_0_0` 等按 specifier 加载 | 模板/实例化资产的命名约定清晰 |
| `nix`、`.gitlab`、`.github`、`flake.nix` | 构建、CI 与开发环境 | `flake.nix`、`.gitlab-ci.yml`、`rust-toolchain` | 仅侦察 | Nix flake + rust-toolchain；`Cargo.toml` 的 `no_overflow` 等 profile 专为 worldgen/基准调优（`Cargo.toml:91-110`） | 为慢生成阶段单独提供编译 profile |

## 2. 核心模拟循环与时间调度

### 2.1 主循环位置与结构

- 服务端主循环：`server-cli/src/main.rs:287-442` `server_loop`。`const TPS: u64 = 30;`（`server-cli/src/main.rs:49`），`Clock::new(Duration::from_secs_f64(1.0 / TPS as f64))`（`server-cli/src/main.rs:299`），每轮 `server.tick(Input::default(), clock.game_dt())`（`:324`），末尾 `clock.tick()` 休眠对齐（`:437`）。`Clock` 用 `MAX_GAME_DT = 1.0/5.0` 限制单步游戏时间，并以 `NUDGE_RATE=0.05` 微调真实/游戏时间对齐（`common/src/clock.rs:48-53`）。
- 状态 tick：`common/state/src/state.rs:847-925` `State::tick`。没有固定物理子步；所有系统共享同一个 `dt`，`DeltaTime = (dt * time_scale).min(MAX_DELTA_TIME)`（`:876-877`），超过 1 秒就开始"追不上时间"而不是跳步，代码注释明确说这是为了避免跳过碰撞等重要物理事件（`:52-57, 873-875`）。
- `TimeScale` 资源（初始 1.0，`common/state/src/state.rs:390`）统一缩放 `TimeOfDay`、`Time` 与 `DeltaTime`；因此暂停/加速只需改 `TimeScale`，系统侧无感。[归纳：这是最简单的倍速实现，但 `Tick` 计数和 `tick % N` 分频不受 `TimeScale` 影响，见 `server/src/lib.rs:171-174` 的注释]

### 2.2 分频更新（每 N tick 的系统）

Veloren 大量使用 `tick % N` 或 `(seed + tick) % N` 的错峰分频，避免所有对象在同 tick 集中计算：

| 机制 | 周期 | 锚点 |
|---|---|---|
| `rtsim` 离屏 NPC AI（`SimulationMode::Simulated`） | 每 10 tick 跑一次，按 `(actor.seed + tick) % 10` 错峰；已加载 NPC 每 tick 跑 | `rtsim/src/rule/npc_ai/mod.rs:93-97,129,176-181` |
| `Architect` 补员（死亡→重生） | 每 32 tick | `rtsim/src/rule/architect.rs:24-27,55-58` |
| 情绪衰减 / NPC 清理 / 阵营清理 / 站点清理 | 30 / 100 / 30 / 30 tick，按 `seed + tick` 错峰 | `rtsim/src/rule/cleanup.rs:5-9,26-72` |
| 区块资源自然恢复 | 每 tick 取 8192 个 chunk 轮转（覆盖全图约 128 个 tick 一轮） | `rtsim/src/rule/replenish_resources.rs:9-15,25-40` |
| 区块卸载扫描 | 每 16 tick 扫描一次，按 `k.x % 4 + (k.y % 4) * 4 == tick` 分 16 组 | `server/src/sys/terrain.rs:329-352` |
| 实体物理同步给客户端 | 按距离 1/2/3/6/8/16/32 tick 分频 + `tick + entity.id()` 错峰 | `server/src/sys/entity_sync.rs:276-296` |
| 角色数据持久化调度 | `PersistenceScheduler::every(Duration::from_secs(10))` | `server/src/lib.rs:459-462` |
| rtsim 整块存档 | 每 60 秒 | `server/src/rtsim/tick.rs:540-547` |
| 区域订阅与同步系统 | 每 tick（受客户端 view_distance 限制） | `server/src/sys/subscription.rs:29-79` |

### 2.3 rtsim 的调度与"可变步长"设计

`RtState::tick`（`rtsim/src/lib.rs:314-336`）只做三件事：`data.tick += 1`、写 `data.time_of_day`、构造 `OnTick { time_of_day, tick, time, dt }` 并立刻 `emit` 给所有注册的 `OnTick` 处理器（`rtsim/src/lib.rs:298-312`；TODO 注释坦承"未来应排队到固定 rtsim tick 再执行，而不是立即执行回调"，`:305-306`）。`RtState` 本体是 `resources/rules/event_handlers` 三个 `SendSyncAnyMap`（`rtsim/src/lib.rs:162-166`），规则在启动时 `start_rule::<R>()` 并 `bind::<R,E>(f)` 把闭包按事件类型 E 存进 `Vec`（`:199-209, 211-254`）。

`NpcAi::start`（`rtsim/src/rule/npc_ai/mod.rs:107-212`）是体现其性能哲学的核心：

1. 维护一个长度 `SIMULATED_TICK_SKIP = 10` 的 `last_ticks: VecDeque<f32>` 保存最近 10 个服务器 tick 的 dt，并求和得到 `simulated_dt`（`:109-118,147-149`）。这样离屏 NPC 虽然每 10 帧才思考一次，但拿到的是 10 帧累计的真实时间，代码要求"AI 代码应对 dt 无关"（`:93-96`）。
2. 过滤：仅存活、非载具，且满足 `Loaded` 或 `(actor.seed as u64 + ctx.event.tick).is_multiple_of(10)`（`:126-129`）。错峰保证每 tick 只有约 1/10 的离屏 NPC 被计算。
3. 为了绕过借用检查，把每个 NPC 的 `controller/inbox/sentiments/known_reports/brain` 从 `data` 中 `std::mem::take` 出来（`:122-145`），装在 Vec 里用 `par_iter_mut()` 在 Rayon 上**并行**运行各自的行为树（`:152-191`），再写回（`:193-208`）。`Brain` 是 `Option<Box<dyn Action<(), !>>>`（`rtsim/src/data/actor.rs:273-275`），默认是 `think().repeat().with_state(DefaultState{...})`（`rtsim/src/rule/npc_ai/mod.rs:136-141`）。
4. 每次思考前 `controller.reset(npc)`（`rtsim/src/rule/npc_ai/mod.rs:161`；`rtsim/src/data/actor.rs:85-92`）把 `activity/look_dir` 清成中性、`job` 从持久化的 `npc.job` 恢复——"意图"是每轮重算的，只有 `npc` 的持久字段被保留。

### 2.4 事件队列、延迟任务与后台作业

- ECS 内部事件：`EventBus<E>` 是 `Mutex<EventBusInner<E>>`，内部 `VecDeque<E>`（`common/src/event.rs:581-600`）；`emitter()` 收集后 `emit`，`recv_all()` 在 tick 后处理（`common/src/event.rs:607-640`），`State::tick` 末尾专门处理 `LocalEvent`（Jump/ApplyImpulse/Boost/CreateOutcome，`common/state/src/state.rs:893-923`）。
- 延迟方块变更：`ScheduledBlockChange` 用两个 `TimerQueue<HashMap<Vec3<i32>, Block>>`（`common/state/src/state.rs:85-107`），在 `apply_terrain_changes` 中按当前 `Time` 轮询到期项（`:685-705`）。
- 慢作业池 `SlowJobPool`（`common/src/slowjob.rs:10-71`）：用**独立**的 Rayon 线程池（`SlowJobPool::new(global_limit, …)`，注释说共用池会让 ECS 任务偷到慢作业导致卡顿，`common/src/slowjob.rs:129-137`），按名字配置每类作业的并发上限（`server/src/lib.rs:422-429`：`CHUNK_GENERATOR` 为 `n/2 + n/4`、`CHUNK_DROP` 为 1、`CHUNK_SERIALIZER` 为 `n/2`、`RTSIM_SAVE` 为 1、`WEATHER` 为 1），初始全局上限 `num_cpu/2 + num_cpu/4`（`common/state/src/state.rs:409-412`）。
- rtsim 存档线程：`RtSim::save` 懒创建一条 `std::thread`，通过 `unbounded` crossbeam channel 接收整份 `Data` 克隆，用 `atomicwrites::AtomicFile` 原子覆写（`server/src/rtsim/mod.rs:310-372`）；注释解释不用慢作业池的理由：主要是 IO 阻塞而非计算，且需要保证保存顺序单调（`:313-317`）。

## 3. 世界生成与环境模拟

### 3.1 生成管线总览

`World::generate`（`world/src/lib.rs:133-163`）在传入的 Rayon 线程池内按顺序跑四段，并通过 `report_stage` 回调上报进度：

1. `WorldSim::generate`：地形高程、侵蚀、湖泊、河流、气候、群系、悬崖、地标种子（`world/src/sim/mod.rs:759-1717`）。
2. `Civs::generate`：文明、命名（山峰/群系）、站点选址与绘图、站点间路网 `Track`、飞艇航线、把最近 chunk 的自然环境喂给站点经济（`world/src/civ/mod.rs:230-711`）。
3. `sim2::simulate → economy::simulate_economy`：站点经济离线历史模拟（`world/src/sim2.rs:4-7`）。
4. `Spot::generate`：地标/兴趣点与 waypoint（`world/src/lib.rs:158-159`）。

### 3.2 高程、侵蚀与水文的具体参数

- 地图规模：`DEFAULT_WORLD_CHUNKS_LG` 为 `Vec2{x:10,y:10}`（`world/src/sim/mod.rs:83-93`），即 1024×1024 chunk；`GenOpts` 默认 `scale=2.0, erosion_quality=1.0, map_kind=Square`（`world/src/sim/mod.rs:147-165`）。
- 噪声源（`GenCtx`，`world/src/sim/mod.rs:114-143,787-841`）：`alt_nz` 为 8 倍频 HybridMulti；`chaos_nz` 为 7 倍频 RidgedMulti；`temp_nz` 6 倍频 Fbm；`humid_nz` 9 倍频 Billow；`hill_nz` SuperSimplex；`rock_strength_nz` 10 倍频 Fbm；`uplift_nz` 为 Worley；`uplift_scale=128.0`（`:781`）。
- 初始高程：`alt_base` 来自 `alt_nz`（Square 图约 [-0.3675,0.3325]），主山体 `alt_main = |alt_nz|^1.35` 叠加小噪声与正弦项，再乘 `chaos^1.2` 和地图边缘衰减因子，最后映射到 `CONFIG.sea_level=140.0`、`CONFIG.mountain_scale=2048.0`（`world/src/sim/mod.rs:1018-1089`；常量见 `world/src/config.rs:60-62`）。
- 侵蚀模型：`do_erosion`（`world/src/sim/erosion.rs:2522-2547`）执行 `n_steps = (100.0 * erosion_quality) as usize` 步（`world/src/sim/mod.rs:891`），`max_erosion_per_delta_t = 64.0 * delta_t_scale(1.0)`（`:890`）。其耦合了**河流下切（stream power law）+ 坡面扩散 + 泥石流沉积 + 土壤/基岩双层**：`erode` 中 `q=0.2`、`q_=1.5`、`k_da = 2.5 * k_da_scale(q)`（`world/src/sim/erosion.rs:744-750`），`dt = max_uplift / 1e-3`（`:735`），基岩产量遵循 `ε₀·e^(-αH)`（注释 `:756-766`）；`theta_func` 固定 0.4，`kf` 陆地为 `1e-6`、海洋 `1e-4`，`kd` 为 `1e-2/4`，`ε₀` 陆地按岩石强度在 `5.3e-5..2.078e-3` 间 logistic 插值再除 4，`α` 在 `1.6e-2..4.2e-2` 间插值，抬升速率 `uplift` 与 `(alt-0.5)^2` 近似成正比（`world/src/sim/mod.rs:1146-1330`）。第一步侵蚀后还有一次"小尺度"侵蚀降低极端坡度（`world/src/sim/mod.rs:1398-1421`）。
- 湖泊与河流：先 `get_oceans`、`downhill`，再用多接收者方案 `get_multi_rec`/`get_multi_drainage` 求汇流面积（`world/src/sim/mod.rs:1474-1500`；`world/src/sim/erosion.rs:62-90,2332`），`get_lakes`/`fill_sinks` 填洼得到水面 `water_alt`（`world/src/sim/mod.rs:1477-1478,1550`）。`get_rivers` 按高程降序扫描：体积流量 `= drainage * chunk_area * mins_per_sec * CONFIG.rainfall_chunk_rate`（`world/src/sim/erosion.rs:262-269`），其中 `mins_per_sec = 1/(continent_scale_hack^2)`（默认 scale=2 时为 1/4），河流被当作矩形截面，输出 `RiverData { velocity, spline_derivative, river_kind, neighbor_rivers }`（`world/src/sim/erosion.rs:152-187`）。`CONFIG.rainfall_chunk_rate = 1/(512*32*32)`（`world/src/config.rs:73`）。
- 气候：温度用三段加权 Irwin-Hall 分布合成（权重 `[1.0, 2.0, 1.0]`，含 `temp_uniform`、`1-alt_uniform`、Rock 噪声），再映射到 [-1,1]；湿度由 `[humid_uniform, flux_uniform, 1.0]`（权重 `[1.0,1.0,0.75]`）合成，并按温度做蒸发惩罚（`world/src/sim/mod.rs:2577-2602`）。
- 群系判定：按 `get_biome` 的阈值链——Ocean/Lake→Snowland(`temp < -0.8`)→Mountain(`alt>500 && chaos>0.3 && tree_density<0.6`)→Desert(`temp>0.8 && humidity<0.15`)→Jungle→Savannah→Taiga→Forest(`tree_density>0.4`)→Grassland（`world/src/sim/mod.rs:2793-2824`；阈值见 `world/src/config.rs:63-71`）。
- 微地形：非水体 chunk 叠加沙丘与"树根/土壤起伏"（`DUNE_SCALE=24.0, DUNE_LEN=96.0, SOIL_SCALE=16.0`）并防止水平面以下被抬高（`world/src/sim/mod.rs:2697-2736`）。`SimChunk` 最终持有 `chaos/alt/basement/water_alt/downhill/flux/temp/humidity/rockiness/tree_density/forest_kind/spawn_rate/river/surface_veg/sites/place/poi/path/cliff_height/spot/contains_waypoint` 等约 21 个字段（`world/src/sim/mod.rs:2503-2528`）。

### 3.3 运行期区块生成与分层装饰

`World::generate_chunk`（`world/src/lib.rs:339-614`）是服务器按需生成 32×32 水平 chunk 的主入口：

1. 用 `ChunkGenerator` 在慢作业线程调用它，并传入 `rtsim_resources` 与取消回调 `should_continue`（`server/src/chunk_generator.rs:40-84`）。
2. `generate_chunk` 先对带 4 格边框的 40×40 列网格采样 `ZCache`（`grid_border = 4`，`world/src/lib.rs:354-358`），由 `ColumnGen`（`world/src/column.rs:23-66`）插值 `WorldSim` 的群系/温度/湿度/树密度/河高等并算出该列 `ColumnSample`；再由 `BlockGen`（`world/src/block.rs:28-48`）按 `surface_color`、`alt`、`basement` 等决定每个 z 的方块。
3. 生成 `TerrainChunk::new(base_z, stone, air, meta)` 并逐列填充 `base_z..min_z` 的石头与 `min_z..max_z` 的方块（`world/src/lib.rs:419-449`）。
4. 依次应用装饰层（顺序见 `world/src/lib.rs:478-506`，模块见 `world/src/layer/mod.rs:1-22`）：`train_tracks → caverns → caves → rocks → shrubs → trees → scatter → paths → spots`，再让 `SimChunk.sites` 里的每个站点 `render`（`:509-512`）。
5. 生成 `ChunkSupplement`：实体刷怪点、`rtsim_max_resources`、waypoint（`:515-569`）；`wildlife::apply_wildlife_supplement` 处理野生动物补充（`:555-564`）；最后 `chunk.defragment()` 压缩稀疏体素（`:572`）。
6. 若调用方传入 rtsim 资源初见比例（0..1），对每个候选资源方块掷骰 `dynamic_rng.random_bool(rtsim_resources[res].clamp(0.0,1.0))` 决定是否保留，同时累加 `supplement.rtsim_max_resources[res]` 作为该 chunk 资源上限（`:578-611`）。

### 3.4 底层规则的范围说明

Veloren 的体素世界没有类似 Minecraft 的流体/热/气压元胞自动机；"环境物理"集中在三处：①生成期离线侵蚀-水文模拟；②运行期天气网格 `WeatherGrid` 与 `common/systems/src/phys/weather.rs`；③方块级碰撞/重力/浮力在 `common/systems/src/phys/`。因此"世界持续演化"不依赖网格自动机，而靠第 5 章的离屏规则与经济模拟。

## 4. 实体、AI 与任务系统

### 4.1 实体表示：ECS（在场）+ 表驱动（离屏）

- 在场实体：`specs` ECS。`State::setup_ecs_world`（`common/state/src/state.rs:277-442`）注册了 60 余个组件，按同步方向分组注释：服务器→全客户端（Body/Stats/Inventory/Health/Agent? 等）、客户端→服务器（`comp::Controller`）、双向（`Pos/Vel/Ori/Inventory`）、服务器本地（`comp::Agent`、`Waypoint`、`Faction`、`ActorId` 等）以及客户端本地插值缓存 `InterpBuffer<Pos/Vel/Ori>`（`:287-383`）。`Agent` 含 `rtsim_controller: RtSimController`、`target`、`chaser`、`behavior`、`psyche`、`inbox: VecDeque<AgentEvent>`、`awareness`、`timer`、`multi_pid_controllers`、`rtsim_outbox: Option<VecDeque<NpcInput>>`（`common/src/comp/agent.rs:632-655`）。
- 离屏实体：`rtsim::data::Actors { actors: DenseSlotMap<ActorId, Actor>, mounts: ActorLinks, actor_grid: Grid<GridCell> }`（`rtsim/src/data/actor.rs:775-783`）。`ActorId` 是 slotmap key（`common/src/rtsim.rs:31-32`）。
- 桥接：`common/src/rtsim.rs` 定义 `RtSimController`（由 rtsim 写、agent 读）、`NpcActivity`（`Goto/GotoFlying/Gather/HuntAnimals/Dance/Cheer/Sit/Talk`，`:235-248`）、`NpcAction`（`Say/Attack/Dialogue/Msg`，`:253-266`）与反向的 `NpcInput`（`Report/Interaction/Dialogue/Msg`，`:341-348`）。`NpcBuilder.with_rtsim(actor)` 把 `ActorId` 组件挂到 ECS 实体（`common/src/event.rs:131-134`）。

### 4.2 rtsim NPC 的组合子 AI（"介于协程与决策树之间"）

`rtsim/src/ai/mod.rs` 定义了一套可克隆、`Send + Sync` 的 `Action<S=(), R=()>` trait（`:150-424`）：核心方法 `tick(&mut self, ctx, state) -> ControlFlow<R>`、`reset`、`on_cancel`、`backtrace`；组合子包括 `then / and_then / repeat / stop_if / when_cancelled / interrupt_with / map / boxed / with_state / map_state / debug / with_priority`，以及 `just / finish / now / until / seq / choose`。核心思想是"每 tick 推进一小步、完成时返回 `Break`"，状态机被折叠进动作对象与 `state` 参数里。

- `Tree<S,F,R>`（`choose` 返回）实现**带优先级的可抢占决策**：每 tick 调决策闭包填充 `Consider`，只有优先级不低于当前动作（`max(base_priority, override_priority)`）的新动作才能替换它，被替换的动作调用 `on_cancel`（`rtsim/src/ai/mod.rs:661-739, 764-772`）。优先级常量 `PRIORITY_URGENT=100`、`PRIORITY_IMPORTANT=50`、`PRIORITY_CASUAL=0`（`:656-658`）。`with_priority` 可在动作内部提高自身优先级，从而在父 `Tree` 逐层上报 override（`:724-736, 780-791`）。
- `NpcCtx` 提供 `data/world/index/time_of_day/time/actor/npc/controller/inbox/sentiments/known_reports/rng/dt/system_data/current_action_priority`（`rtsim/src/ai/mod.rs:61-87`）。随机事件用 `chance(per_second)` 做与 dt 无关的离散化：`dt<=1` 时线性 clamp，否则 `1-(1-p)^dt`（`discrete_chance`，`:89-96`，自带单测证明 10 秒 0.2/s ≈ 89%）。
- 顶层行为 `think()` 按体型/角色分派（`rtsim/src/rule/npc_ai/mod.rs:1766-1781`）：人形→`humanoid()`；大型鸟→`bird_large()`；其余按 `Role` 走 `socialize()/monster()/idle()`。
- `humanoid()`（`:1500-1569`）优先序：骑乘且掌舵→按载具类型 `pilot()/pilot_airship()/captain()`（important）；普通乘客→`socialize()`；有工作 `Job::Hired` → `hired()` 跟随雇主；`Job::Quest` → 护送任务；否则按职业：`Adventurer|Merchant` → `adventure()`（随机挑一个有工坊的近处站点，说一句"moving on"，`travel_to_site` 后在该地 `villager()` 停留 15 分钟/商人、3 分钟/冒险者，`:584-610`）；`Pirate` → `pirate()`；其余有家者 → `villager(home)`，无家者 `idle()`。整个 `choose` 用 `interrupt_with(react_to_events)` 包裹，事件可抢占（`:1568`）。`think().repeat()` 默认每 15–30 秒社交一次、每 400–2000 秒以 50% 概率回一次家（`:136-141`）。
- `check_inbox`（`:1247` 起）消费 `NpcInput::Report`：根据死者/杀手/角色/职业关系改变对凶手的 `Sentiments`，并能触发追击/对话；对话通过 `DialogueSession` + `dialogue_start/question/statement/response` 生成 `NpcAction::Dialogue`，响应带 tag 与白名单校验以防伪造（`rtsim/src/rule/npc_ai/util.rs:25-110`；`rtsim/src/data/actor.rs:164-263`）。对话有 10 分钟兜底超时（`rtsim/src/rule/npc_ai/util.rs:49`）。
- 任务：`rtsim/src/data/quest.rs` 与 `rule/npc_ai/quest.rs` 实现快递/护送等 `QuestKind`，任务要求 NPC 库存里有押金/物品，可用 `create_deposit` 检查并扣减 ECS 库存（`rtsim/src/rule/npc_ai/quest.rs:12-70`）。[归纳：这是 rtsim 少数直接读改 ECS 库存的路径，经 `ActorSystemData.inventories: Mutex<WriteStorage<Inventory>>`，`rtsim/src/ai/mod.rs:119-129`]
- 飞艇：`airship_ai.rs` 以 `AirshipRouteContext` 维护航线腿、进近/停靠阶段、公告队列，`AIRSHIP_PROGRESS_UPDATE_INTERVAL = 5.0` 秒（`rtsim/src/rule/npc_ai/airship_ai.rs:40`）；路线数据来自 `world::civ::airship_travel` 的 Delaunay 三角剖分（`world/src/civ/airship_travel.rs` 头部 `use delaunator::{Point, Triangulation, triangulate}`，`:12`）。`AirshipSim` 本身不持久化（`rtsim/src/data/airship.rs:14-24`），每次启动在 `Migrate` 规则里重新绑定（`rtsim/src/rule/migrate.rs:146-187`）。

### 4.3 离屏移动、寻路与导航

- 离屏移动不看体素：`SimulateNpcs::on_tick`（`rtsim/src/rule/simulate_npcs.rs:87-360`）对每个存活 NPC：维护坐骑/乘客链接（骑手位置=坐骑位置，`:90-118`）；清理 Loaded 才需要的动作队列（`:132-135`）；若 `Simulated` 且活动为 `Goto(target, speed)`，就朝目标按 `body.max_speed_approx() * speed_factor * dt` 做直线步进，船/鱼只在 `world.sim()` 判定为河流的 chunk 内移动（`:147-183`）；`GotoFlying` 水平移动后**直接**把 `z` 设为地形高程+高度（`get_surface_alt_approx`），理由注释解释得很细：防止飞艇在 chunk 刚加载时卡地下（`:185-289`）；最后把 xy clamp 到地图范围并把 z 贴到地表/飞行高度（`:304-325`）。
- 站内寻路：`path_in_site`（`rtsim/src/rule/npc_ai/movement.rs:3-73`）在站点 tile 网格上跑 `Astar`，`ASTAR_ITERS = 1000`，代价 `distance * terrain + building`：`Plaza/Road/Path/Bridge` 为 1.0，`Field` 8.0，`Hazard` 50.0，`Empty` 3.0，建筑 5.0，非门禁的建筑穿越 10000.0（软禁行）。
- 站间寻路：`path_between_sites`（`rtsim/src/rule/npc_ai/movement.rs:75-130`）在文明图层面的站点图上跑 A*，`Astar::new(250, …)`，边代价为 `Track.cost`，邻居来自 `world.civs().neighbors(site)`；路径展开为每段道路的路径节点，`traverse_points` 在站内先走出站点出口再做站间行走，无路时退化为直线 `travel_to_point`（`rtsim/src/rule/npc_ai/movement.rs:334-480`）。
- 在场实体寻路：`common/src/path.rs:825-1072` 的 `find_path` 在 3D 体素上以 `Node{pos,last_dir,last_dir_count}` 为状态跑 `Astar`，转向与跳跃加罚（`+ last_dir_count*0.01`、`+ jump*2.0`，`:875-883`）；按 `PathLength::{Small,Medium,Long,Longest}` 设预算 `max_iters = 500/5000/25000/75000`、每帧 poll `250/400/500/750` 次（`:1035-1069`）；目标未加载时允许"假定可走"的局部路径（`:785-790, 857-860`），`server/agent/src/action_nodes.rs:140-163` 把 `is_target_loaded` 传给 `TraversalConfig`。`Astar` 用 `BinaryHeap` + `HashMap`，`PathResult::{None,Exhausted,Path,Pending}` 支持增量式分帧搜索（`common/src/astar.rs:43-62,101-111`）。
- 空间索引：ECS 侧 `RegionMap` 把世界按 512×512 方块（16×16 chunk，`REGION_LOG2=9`）分region，实体跨区有 16 方块滞回 `TETHER_LENGTH`（`common/src/region.rs:51,62-64,74-115`）；agent 侧有 `CachedSpatialGrid` 用于分离力（`server/agent/src/action_nodes.rs:110-134`）；rtsim 侧 `actor_grid: Grid<GridCell>` 以 chunk 为单元存 `Vec<ActorId>`，`nearby()` 查 3×3 chunk，半径>32 不保证正确且理论 O(n²)（`rtsim/src/data/actor.rs:577-580,808-834`）。

### 4.4 在场 NPC 的微观 AI 与 rtsim 的耦合

- 服务器 `sys::agent::Sys`（`server/src/sys/agent/mod.rs`）用 `par_join` 并行遍历带 `Agent` 的实体跑行为树；`BehaviorTree::root()`（`server/src/sys/agent/behavior_tree/mod.rs:66-84`）固定顺序：滑翔维持→危险坠落→着火→被攻击→处理受伤/声音→交互→目标树/空闲树。
- `handle_rtsim_actions`（`server/src/sys/agent/behavior_tree/mod.rs:598-660`）把 `agent.rtsim_controller.actions` 逐条弹出转成 ECS 控制动作：`Say`→设为目标并交互/ `push_utterance` + `chat_npc`；`Attack`→设敌对目标；`Dialogue`→`ControlEvent::Dialogue`。
- `server/agent/src/action_nodes.rs:273-640` 的 idle 节点读取 `agent.rtsim_controller.activity`：`Goto` 用 `path_toward_target` 走向目标并按 PID 控制高度（`:275-388`）；`Gather/Dance/Cheer/Sit/HuntAnimals/Talk` 分别转成采集、跳舞、坐下等本地动作。也就是说：**离屏 AI 决定"去哪、干什么"，在场 AI 用体素碰撞/物理替代粗粒度位置推进**。
- 反向信息流：`server/src/rtsim/tick.rs:673-724` 把 ECS 的 `Pos/Body` 写回 `Actor.wpos/body`，对玩家 `Character` 记录 `last_present_at` 并发 `Presence`；Loaded NPC 的 `rtsim_controller` 被 `npc.controller` 覆盖，`agent.rtsim_outbox` 追加进 `npc.inbox`（`:699-714`）；若某实体的 actor 变回 `Simulated` 且不是玩家，就发 `DeleteEvent` 删掉 ECS 实体（`:716-721`）。

## 5. 宏观系统（以及"玩家不在场时世界如何持续演化"）

这是本项目的核心问题。结论先行：**Veloren 把"不在场时的世界演化"做成了一条独立于 ECS 和区块的常驻规则层 `rtsim`；它每 tick 都跑，但通过错峰/分频/并行把全图 NPC 的成本摊薄；当 NPC 所在区块被加载时，rtsim 按 `SimulationMode` 把该 NPC"提升"为 ECS 实体交给微观系统，卸载时再"溶解"回数据表。**

### 5.1 离屏持续演化的完整机制

1. **常驻数据模型**：`rtsim::Data`（见 6.1 字段表）随服务器启动加载或由 `world` 生成（`rtsim/src/generate/mod.rs:85-164`：生成 16 个阵营、为每个 world site 建一个 rtsim `Site`、在每个飞艇停靠点生成"飞艇+船长"、按站点 plots 计算 `wanted_population`）。`Data::generate` 的 NPC 初始配额完全由世界结构决定：城镇按 plot 数派生守卫 `town_pop/4`、冒险者 `town_pop/5`、商人 `town_pop/6+1`，海盗按藏身处 `10×`，飞龙等按 `world_area.div_ceil(2^16)/8`（`rtsim/src/generate/mod.rs:26-82`）。28000 余 chunk 的默认世界约 16 只各级 Wyvern、5–1000 只其他怪物（`:60-79`）。
2. **规则化更新**：默认规则在 `RtState::new → start_default_rules` 注册：`Migrate`(仅 OnSetup)、`Architect`、`ReplenishResources`、`ReportEvents`、`SyncNpcs`、`SimulateNpcs`、`NpcAi`、`CleanUp`（`rtsim/src/lib.rs:199-209`）；服务器再追加 `DepleteResources`（`server/src/rtsim/rule/mod.rs:6-9`）。
3. **Loaded / Simulated 双态**：`SimulationMode` 只有两个值（`rtsim/src/data/actor.rs:42-49`）。`ChunkStates(Grid<Option<LoadedChunkState>>)` 在 `hook_load_chunk` 时置 `Some(LoadedChunkState{max_res})`，`hook_unload_chunk` 置 `None`，并在站点上维护 `count_loaded_chunks`（`server/src/rtsim/mod.rs:190-237,374-379`）。
   - 提升：`server/src/rtsim/tick.rs:653-670` 遍历所有 actor，若 `mode==Simulated` 且其 chunk 在 `ChunkStates` 中为 `Some` 且不是乘客，则改 `mode=Loaded`，对非玩家发出 `CreateNpcEvent`（或对 `Body::Ship` 发出 `CreateShipEvent`，`:552-592`）。坐骑单独处理：先提升坐骑，再把掌舵者作为 rider 生成（`:594-651`）。
   - 降级：服务器 tick 中把"所在 chunk 已卸载且无 Anchor 挂靠"的 ECS 实体收集为 `to_delete`（`server/src/lib.rs:979-1024`），删除前对带 `ActorId` 的调 `hook_rtsim_entity_unload`，该函数把 `actor.mode` 设回 `Simulated`（`server/src/rtsim/mod.rs:246-255`）；下一轮 rtsim tick 会因 `Simulated` 且 `character().is_none()` 发 `DeleteEvent` 做兜底清理（`server/src/rtsim/tick.rs:716-721`）。玩家永不溶解（`actor.character().is_none()` 判断，`:718`）。
4. **离线期间的"活着"感**：
   - 位置：`Simulated` NPC 由 `SimulateNpcs` 按 `NpcActivity::Goto/GotoFlying` 直线推进并贴地（`rtsim/src/rule/simulate_npcs.rs:147-325`），每 10 tick 一次、dt 累计 10 tick，速度与在场同公式。
   - 行为：`NpcAi` 用组合子行为树跑 `adventure/villager/hired/pirate/airship` 等，中途可发 `Say` 气泡（对玩家）或对其它 NPC 的 `NpcAction`；对话/任务/雇佣由 `Dialogue`/`Quest` 状态在数据表中推进。
   - 死亡与补员：NPC 死亡在在场时由服务器 ECS 触发 `hook_rtsim_actor_death` → `OnDeath`（`server/src/events/entity_manipulation.rs:1369`；`server/src/rtsim/mod.rs:279-297`），`Architect` 记录 `Death{time, body, role, faction}` 到 `deaths: VecDeque`（`rtsim/src/data/architect.rs:13-19,148-157`）；每 32 tick，`architect_tick` 先按 `current < wanted` 生成"假死亡"补足配额，再按 `MIN_SPAWN_DELAY = 86400 秒（游戏时间 1 天）`延迟从队头取出尝试在合适站点重生，每次最多尝试 `count_to_spawn` 个（`rtsim/src/rule/architect.rs:27-32,55-252`）。
   - 信息传播：死亡/偷窃产生 `Report`，推给半径 32/24 内 NPC 的 `inbox`（`rtsim/src/rule/report.rs:19-74`）；`Report` 有记忆期（谋杀 15 天、普通死亡 5 天、偷窃 1.5 天，`rtsim/src/data/report.rs:31-47`）；NPC 回到家乡会把 `known_reports` 并入站点公告板，再从站点接收自己不知道的报告（`rtsim/src/rule/sync_npcs.rs:108-124`），实现"消息沿商旅/回家路线扩散"。
   - 情绪：`Sentiment` 用 i8 存储、-1..1 语义，`change_by` 带饱和与上限，按 `DECAY_TIME_FACTOR=2500` 的特殊概率衰减（`rtsim/src/data/sentiment.rs:12-14,109-187`）；NPC 上限 128 条、阵营 1024 条，超限按绝对值保留重要项（`:9-10,77-96`）。
   - 资源：每 chunk 有一份 0..1 的"自然丰度因子" `Nature.chunks[key].res: EnumMap<TerrainResource, f32>`（`rtsim/src/data/nature.rs:14-16,42-66`），初始全 1.0；`ReplenishResources` 每 tick 均匀补 8192 个 chunk，目标 1 小时游戏时间回满（`rtsim/src/rule/replenish_resources.rs:9-40`）；玩家挖矿/拾取触发 `OnBlockChange` → `DepleteResources` 用 `max_res` 把因子按被破坏方块的 damage 比例扣减或加回（`server/src/rtsim/rule/deplete_resources.rs:7-53`，`server/src/lib.rs:858-870`）。
   - 日常作息（`villager`，`rtsim/src/rule/npc_ai/mod.rs:746-1077`）：离屏 NPC 同样过"按游戏内时钟的生活"——用 `ctx.actor.get_day_period(ctx.time_of_day)`（带 ±1 小时个体偏移，`rtsim/src/data/actor.rs:541-544`）、`is_weekend = time_of_day.day() % 6 == 0`、`is_evening` 计算 `is_free_time`，读 `weather_grid.is_raining`（`:788-794`）；天黑（且非守卫）就找一间房屋走进去社交到天亮（`:796-835`）；下雨就进屋躲雨到放晴（`:837-875`）；傍晚/周末/5% 随机概率去竞技场看台欢呼、坐下或去酒馆（`:877-935`）；各职业按 0.8 概率执行本职——草药师/农夫/猎人/守卫/商人/厨师分别去森林采集、去农田、去打猎、去广场巡逻、在附近叫卖、去酒馆吧台（`:937-1054`）；无事则去广场社交 30–90 秒（`:1056-1074`）。`pirate` 规则还能在人口>3 时由船长发出 `NpcMsg::RequestHire` 招募同阵营海盗，凑够人手后 `travel_to_site` 去 10 km 内的更大小站点"劫掠"（当前以 `villager` 停留 60–120 秒占位，注释 `TODO: Replace this with raiding stuff`，`:380-516`）。这些行为全部只读写 rtsim 数据表和 `world.sim()` 的只读群系/天气信息，不需要任何已加载区块。
   - 犯罪/目击与情绪变化（`check_inbox`，`rtsim/src/rule/npc_ai/mod.rs:1247-1477`）：NPC 收到 `NpcInput::Report` 时按死者/杀手关系与阵营判断是否憎恨凶手，谋杀普通市民对目击者产生 `-0.75`（上限 `VILLAIN`），杀死敌人则 `+0.25`（`:1346-1361`）；偷窃发生在自己家乡则对窃贼 `-0.2`（上限 `ENEMY`，`:1397-1410`）；5 分钟内会追着喊出对应台词（`:1387-1394`）。附近 24 格内存在 `Sentiment::ENEMY` 的 actor 就生成 `NpcAction::Attack`（`:1479-1491`，注释自承"每 tick 扫附近 actor，更好的做法是让 actor_grid 生成 per-tick diff"）。
   - 事件驱动而非轮询：外部事件（死亡、治疗、偷窃、上载具、方块变更、挂载）以 `RtSim::hook_*` 进入 `state.emit(...)`（`server/src/rtsim/mod.rs:151-308`）；调度上只有 `OnTick` 是周期性的，其余都是服务器事件即时触发，保证"玩家互动的后果立刻进入离线世界的记忆"。

### 5.2 站点经济（worldgen 期离线模拟）

经济系统位于 `world/src/site/economy/`，它在**世界生成期**被 `sim2::simulate` 调用一次，而不是在 rtsim 的每 tick 规则中运行（`world/src/sim2.rs:4-7`；`world/src/lib.rs:155-156`）。因此 [归纳] 在服务器运行期间，站点经济的"价格/库存/人口"基本是静态快照，只有自然丰度因子、NPC 与玩家交易会局部改变它；站点经济更像"给世界配上合理初始状态的历史模拟器"。

- 时间尺度：`TICK_PERIOD = 3.0 * DAYS_PER_MONTH`（3 个月），`HISTORY_DAYS = 500.0 * DAYS_PER_YEAR`（500 年），`DAYS_PER_MONTH=30, DAYS_PER_YEAR=360`，循环 `HISTORY_DAYS / TICK_PERIOD = 2000` 步（`world/src/site/economy/context.rs:37-38,155-165`）。每步：先把上一轮 `index.trade.deliveries` 派发给收件站点→`index.sites.par_iter_mut()` 对所有 `do_economic_simulation()` 的站点并行 `economy.tick`（`world/src/site/economy/context.rs:197-215`）→ 把各站点的 `orders` 汇总到 `index.trade.orders`→ 逐站点用 `trade_at_site` 撮合并生成 `TradeDelivery`（`:216-232`）。
- 模型自述：`Economy::tick` 的文档注释（`world/src/site/economy/mod.rs:767-792`）说明它近似 Lange-Lerner 社会主义计算争论模型：先给商品任意价值，再依据每轮结束时的稀缺度逐步修正价值，劳动按价值重新配置，带阻尼避免价格振荡；每个行业即使不活跃也保留少量工人，使经济能对"新出现的商品"快速转型。
- 核心公式与参数（`world/src/site/economy/mod.rs:793-1169`）：
  - 供给 `supply[g] = stocks[g] + Σ_labor yields[l]*labors[l]*pop`；需求 `demand[g] = Σ_labor orders[l][g]*labors[l]*pop + 全员消耗*pop`。
  - 剩余 `surplus = supply + stocks - demand`。
  - 价值更新：`val = 2^(1 - old_surplus/demand)`，再以 `smooth=0.8` 做 EMA：`values = Some(0.8*old + 0.2*val)`，超出 (0.001, 1000) 置 None（`:899-909`）。
  - 劳动力再配置：按各行业产出商品的价值 × productivity 计算 `labor_ratios`，同样以 `smooth=0.8` 更新 `labors`，并给每行业下限 `labor_ratio_sum/1000`（`:922-954`）。
  - 生产受最小投入满足率限制：`labor_productivity = min_g(stocks_before[g]/demand[g])`（`:980-999`），产出 `yields[labor] = labor_productivity * rate`，`stocks[stock] += labor_productivity*rate*workers`（`:1071-1078`）。
  - 商品按 `decay_rate` 指数衰减（`:1115-1119`）；`replenish` 用 `max(stock, average_yield_per_chunk * chunks)` 保底（`:272-278`）。
  - 人口：`NATURAL_BIRTH_RATE=0.05`、`DEATH_RATE=0.005`（每年），仅当食物有剩余时按 `pop += dt/DAYS_PER_YEAR * pop * (birth-death)` 增长（`:1125-1141`）。
- 贸易：`plan_trade_for_site`（`:352-575`）从 `surplus<0` 的缺货与 `surplus>0` 的余货出发，比较 `neighbors` 的 `last_values/last_supplies`，基于运输能力 `stocks[Transportation]` 生成 `TradeOrder{ customer, amount: GoodMap<f32> }`（正=买入、负=卖出）。`trade_at_site`（`:576-720`）为每个客户按本地价格先卖低价值、再买高价值商品，以物易物并用 `Coin` 结算，产出 `TradeDelivery{ supplier, amount, prices, supply }`；下一 tick 的 `collect_deliveries` 更新邻居的 `last_values/last_supplies` 并入账（`:723-765`）。
- 商品与职业数据驱动：`GoodIndex::VALUES` 固定 24 种"Good"（`Territory/Flour/Meat/Terrain/Transportation/Food/Wood/Stone/Tools/Armor/Ingredients/Potions/Coin/RoadSecurity/Recipe` 等，`world/src/site/economy/map_types.rs:25-56`）；职业 `Labor` 从 `common.professions` RON 表加载 `orders/products`（`:285-316`）。`GoodMap<V>` 是定长数组 `[V; 24]`，无哈希开销（`:69-120`）。
- 站点连接与资源：生成时 `track_map` 决定经济邻居（`world/src/civ/mod.rs:654-679`）；每个 chunk 归到最近的可模拟站点并按 `distance_squared` 分箱累计资源（`Economy::add_chunk`，`world/src/site/economy/mod.rs:280-312`；调用 `world/src/civ/mod.rs:685-710`），最后 `cache_economy` 汇总 `chunks_per_resource` 与 `average_yield_per_chunk`（`:213-232`）。
- 与玩家的耦合：在场商人的初始货物由 `server/src/rtsim/tick.rs:40-141` 的 `trader_loadout` 从站点 `SiteInformation.unconsumed_stock` 抽样生成（`Actor.home → sites.world_site → index.sites[site].trade_information`，`server/src/rtsim/tick.rs:370-392` 与 `world/src/site/mod.rs:235-242`）；站点真实商品价格 `get_site_prices` 把 `values` 与 `labor_values` 各归一化后取平均并设最低价 0.1（`world/src/site/economy/mod.rs:161-163,323-346`），交易 UI 通过 `notify_agent_prices` 读取（`server/src/events/trade.rs:35-51`）。代码里也有明显的临时补丁，例如强制商人至少带上 10,000 食物/配方、把 `Ingredients/Wood` 下限放大 100000 倍（`server/src/rtsim/tick.rs:57-96`）。

### 5.3 文明、国家与政治

- 生成期：`initial_civ_count = (3 << (x+y)) >> 16`（默认 10+10 得 48 个文明，`world/src/civ/mod.rs:34-42`）；每个文明有一个 `Place` 作为 homeland，站点按 `SiteKind`（GiantTree、Gnarling、ChapelSite、AdventurerGuild、Savannah、DesertCity、CliffTown、DwarvenMine、PirateHideout、Myrmidon 等 20 余种，`world/src/site/mod.rs:107-200`）用 `ProximityRequirements` 选位置并生成 plot/tile。
- rtsim 侧：16 个初始 `Faction`（`rtsim/src/generate/mod.rs:108-120`；`Faction { seed, leader: Option<ActorId>, good_or_evil: bool（注明 TODO 很蠢）, sentiments }`，`rtsim/src/data/faction.rs:10-17`），站点可挂阵营（`rtsim/src/data/site.rs:18`），NPC 有 `faction: Option<FactionId>`（`rtsim/src/data/actor.rs:327`）。[归纳] 当前阵营/政治行为主要是"通过 `Role` 与职业（Pirate/Cultist）区分的固有敌我关系，以及 `Sentiments` 累积"，尚无成体系的宣战、结盟、领土变更规则；`rtsim` 文档提到这类目标（`rtsim/src/lib.rs:15-16`），代码里 `good_or_evil` 等仍是占位。
- 道路/航线本身是文明数据：`Track { cost, path }`（`world/src/civ/mod.rs:1736-1745`）存于 `Civs.tracks` 与 `track_map`；`Civs::track_between/neighbors` 供 rtsim 站间寻路（`:736-760`）。

## 6. 关键数据模型与数据结构

### 6.1 rtsim 持久根 `Data`

`rtsim/src/data/mod.rs:39-70`（`CURRENT_VERSION=11`，`:37`）：

| 字段 | 类型 | 语义 / 持久化 | 容器与选型 |
|---|---|---|---|
| `version` | `u32` | 格式版本，缺省 0；不匹配触发版本检查 | serde default |
| `nature` | `Nature` | 每 chunk 的自然资源丰度修正因子 | `Grid<Chunk>`，按 `(x,y)` 索引的稠密二维网格 |
| `actors` | `Actors` | 全部 NPC 与玩家角色 | `DenseSlotMap<ActorId, Actor>` + `ActorLinks` + 跳过序列化的 `actor_grid` |
| `sites` | `Sites` | rtsim 站点（1:1 对应 world site） | `DenseSlotMap<SiteId, Site>` + 跳过序列化的 `world_site_map` |
| `factions` | `Factions` | 阵营 | `DenseSlotMap<FactionId, Faction>` |
| `reports` | `Reports` | 可传播的死亡/偷窃事件 | `DenseSlotMap<ReportId, Report>` |
| `architect` | `Architect` | 死亡队列；人口/目标人口启动时重算（`#[serde(skip)]`） | `VecDeque<Death>` |
| `quests` | `Quests` | 进行中的护送/快递任务 | slotmap |
| `tick` | `u64` | rtsim tick 计数 | 标量 |
| `time_of_day` | `TimeOfDay` | 游戏内时刻 | 标量 |
| `should_purge` | `bool` | 为 true 时加载后被忽略并下次覆盖 | 标量 |
| `airship_sim` | `AirshipSim` | 航线分配/飞行员，不持久化，启动重建 | `DHashMap` |

序列化：`from_reader/write_to` 使用 `rmp_serde`（MessagePack），`write_named` 保留字段名（`rtsim/src/data/mod.rs:99-113`）；文件路径 `data_dir/rtsim/data.dat` 或环境变量 `VELOREN_RTSIM`（`server/src/rtsim/mod.rs:140-149`）。版本不匹配且未设 `RTSIM_IGNORE_VERSION` 时打印警告并丢弃旧数据重新生成（`server/src/rtsim/mod.rs:56-75`）；解析失败则把旧文件重命名为 `*.ron_backup` 后重新生成（`:76-104`）。`rugged_ser_enum_map` 把等于默认值的 EnumMap 项省掉以缩小存档（`rtsim/src/data/mod.rs:122-166`）。

### 6.2 `Actor`、`Npc` 与 `Controller`

`rtsim/src/data/actor.rs:277-342,65-83`：

| 结构 | 字段 | 类型 | 说明 |
|---|---|---|---|
| `Actor` | `kind` | `ActorKind::{Npc(Npc), Character(Character)}` | player 与 NPC 共用表；`Character{id, last_present_at}` |
| | `seed` | `u32` | 确定性种子：名字、外观、tick 错峰、情绪清理错峰都用它 |
| | `wpos` | `Vec3<f32>` | 世界坐标（rtsim 的"权威位置"，离屏时由模拟推进） |
| | `dir` | `Vec2<f32>` | 朝向 |
| | `body` | `comp::Body` | 体型/种属（决定速度、飞行高度、能否过河） |
| | `role` | `Role` | `Civilised(Option<Profession>)/Monster/Wild/Vehicle` |
| | `home` | `Option<SiteId>` | 所属站点，站点 `population: HashSet<ActorId>` 同步维护 |
| | `faction` | `Option<FactionId>` | 阵营 |
| | `presence` | `Option<Presence{health_fraction}>` | 存在/存活状态；`None` 表示不存在于世界（玩家离线或已死） |
| | `chunk_pos`/`current_site`/`mode` | `#[serde(skip)]` | 运行期缓存；`mode: SimulationMode` |
| `Npc` | `known_reports` | `HashSet<ReportId>` | 已知流言 |
| | `personality` | `Personality` | 性格特质（如 Introverted） |
| | `sentiments` | `Sentiments` | 对 Actor/Faction 的 i8 情绪映射 |
| | `job` | `Option<Job>` | 长期可中断职业：`Hired(ActorId, Time)` / `Quest(QuestId)` |
| | `controller`/`inbox`/`brain` | `#[serde(skip)]` | 每 tick 由 AI 填充的意图、输入消息、行为树对象；不持久 |
| `Controller` | `actions` | `Vec<NpcAction>` | 给 ECS 的一次性动作（Say/Attack/Dialogue/Msg） |
| | `activity` | `Option<NpcActivity>` | 当前持续活动（Goto/Gather/Sit…） |
| | `new_home`/`look_dir`/`job`/`quests_to_create` | 若干 | 意图修改，`simulate_npcs`/`sync` 消费 |
| | `current_airship_pilot_leg` | `Option<(usize, AirshipFlightPhase)>` | 注释声明为临时字段，待重构进 Job |

设计要点：`Npc.brain` 被 `#[serde(skip)]` 且 `Actor::clone` 故意把 `controller/inbox/brain` 置空（`:362-394`），所以保存/克隆时不会深拷贝动态行为树；`Actors::nearby` 依赖 `actor_grid`，该网格在 `SyncNpcs::on_setup` 用 `Grid::new(world.sim().get_size(), …)` 创建（`rtsim/src/rule/sync_npcs.rs:20-31`），并在每 tick 移动 actor 的 chunk 时增量更新（`:126-146`）。

### 6.3 ECS 侧 `State` 与 `Agent`

`common/state/src/state.rs:135-140`：

| 字段 | 类型 | 说明 |
|---|---|---|
| `ecs` | `specs::World` | 所有组件/资源的容器 |
| `thread_pool` | `Arc<rayon::ThreadPool>` | 调度器并行池；线程名 `rayon-{s\|c}-{i}`，主任务线程提高优先级到 50（`common/state/src/state.rs:145-201`） |
| `dispatcher` | `SendDispatcher<'static>` | `specs::Dispatcher`，要求全部系统 `Send`（`try_into_sendable`，`:254-257`） |

`Agent`（`common/src/comp/agent.rs:632-655`）关键字段：`rtsim_controller: RtSimController`、`target: Option<Target>`、`chaser: Chaser`、`behavior: Behavior`、`psyche: Psyche`、`inbox: VecDeque<AgentEvent>`、`timer`、`mode`/`behavior_state`、`multi_pid_controllers`、`mark`、`awareness: Awareness(0..1)`、`stay_pos`、`rtsim_outbox: Option<VecDeque<NpcInput>>`。其中 `RtSimController` 在 `common/src/rtsim.rs` 定义（含 `activity/look_dir/personality/actions` 等，由 `server/src/rtsim/tick.rs:704-713` 刷新）。

### 6.4 世界底盘 `SimChunk` 与站点 `Site`

- `SimChunk`（`world/src/sim/mod.rs:2503-2528`）是每 chunk 一份的 AoS 结构（约 21 字段，含 `RiverData`≈64 字节），由 `(0..chunks_len).into_par_iter().map(SimChunk::generate)` 并行生成（`:1694-1697`）；`WorldSim.chunks: Vec<SimChunk>` 按统一索引线性存放（`:679-694`）。`get_size()` 返回 chunk 维度，`get_interpolated` 在 chunk 间插值（`world/src/column.rs:90-95` 附近调用）。
- `Site`（world 版，`world/src/site/mod.rs:203-214`）：`origin: Vec2<i32>`、`name`、`tiles: TileGrid`、`plots: Store<Plot>`、`plazas/roads: Vec<Id<Plot>>`、`economy: Option<Box<Economy>>`、`kind: Option<SiteKind>`。`Index` 持有 `sites: Store<Site>` 与 `seed` 等，通过 `IndexOwned/IndexRef` 传给 world 外（`world/src/index.rs:18-60`）。
- `RegionMap`（`common/src/region.rs:74-115`）：`regions: IndexMap<Vec2<i32>, Region, DefaultHashBuilder>` + `tracked_entities: BitSet` + `entity_to_region: Vec<Vec2<i32>>`；每个 `Region` 用 `specs::BitSet` 存实体并记录 `RegionEvent::{Entered,Left}`（`:19-48`）。选型注释在 `:69-73` 讨论了 yer tree / sorted vec / morton code 等替代方案，最终用哈希索引 + bitset。

## 7. 架构范式与解耦机制

### 7.1 混合范式及占比

- **ECS（specs）**：仅用于"在场游戏实体"（`common/state`、`common/systems`、`server/sys`、`client`）。特征是组件 `Component` + 系统 `impl System` + `Dispatcher` 依赖声明（`common/ecs/src/system.rs:239-254`），并行由 Rayon `par_join`/`par_iter` 驱动。
- **关系表 + 规则 + 事件（rtsim）**：`rtsim` 明确拒绝 ECS（`rtsim/src/lib.rs:56-65`），以 `DenseSlotMap` 表 + `Rule` trait（`fn start(rtstate)`，`rtsim/src/rule/mod.rs:28-30`）+ 事件绑定（`RtState::bind`，`rtsim/src/lib.rs:236-254`）组织。规则可被第三方 crate 扩展（"Consumers of the rtsim crate can also define their own rules and events"，`rtsim/src/lib.rs:122-126`；服务器自己就加了 `DepleteResources`）。
- **组合子 AI**：`rtsim` NPC 的 `Action` trait 近似协程/决策树混合（`rtsim/src/ai/mod.rs:1-8` 文档），`server/agent` 的在场 AI 则是函数指针数组构成的行为树（`BehaviorTree{ tree: Vec<BehaviorFn> }`，`server/src/sys/agent/behavior_tree/mod.rs:47-55,66-84`）。
- **数据驱动**：资产以 `.ron` 为主（物品、职业 `common.professions`、实体配置 `common.entity.*`、世界配色 `Colors`、特性开关 `Features`，`world/src/config.rs:82-102`），生物/装备/能力表由 `common/assets` 的 `AssetExt`/`Ron` 加载；`default_professions()` 运行时从 `common.professions` 读职业配方（`world/src/site/economy/map_types.rs:285-316`）。
- **事件总线**：ECS 内 `EventBus<E>`（`Mutex<VecDeque>`）；rtsim 内 `event_handlers: SendSyncAnyMap` 按事件类型存闭包（`rtsim/src/lib.rs:165,169-176`）。

### 7.2 如何避免"系统爆炸"与边界耦合

1. 系统既有"分阶段依赖图"（`dispatch` 的 `dep` 数组，`common/systems/src/lib.rs:29-45`），也有 `Phase::{Create, Review, Apply}` 与 `Origin` 标记用于日志/调度（`common/ecs/src/system.rs:17-31`；注释说明 Phase 尚未真正用于高级调度）。
2. 服务器把"同步给客户端"的系统单独收拢到 `sys::run_sync_systems`（`server/src/lib.rs:911`），与本地模拟系统分开调用；`server/src/sys/mod.rs` 负责组装。
3. 双层模拟以"窄消息"解耦：rtsim→ECS 只有 `NpcActivity/NpcAction`，ECS→rtsim 只有 `NpcInput/Report/OnHealthChange/OnDeath/OnBlockChange` 等（`common/src/rtsim.rs:235-348`，`rtsim/src/event.rs:24-88`）。`ActorSystemData` 只给 rtsim 最小 ECS 读权限：`Pos`、`IdMaps`、`ServerConstants`、`WeatherGrid`、`RtsimGizmos`、`AbilityMap`、`MaterialStatManifest`、`Inventory`（写锁包在 `Mutex` 里），`rtsim/src/ai/mod.rs:119-129`。
4. `world` 与 `rtsim` 之间通过 `IndexRef`/`World` 只读访问，不反向依赖；经济/分阵营/站点等"底盘事实"来自 world，rtsim 只保存"变化量"（`Nature` 注释明确说"Where possible, this data does not define the state of natural aspects of the world, but instead defines 'modifications'"，`rtsim/src/data/nature.rs:7-12`）。
5. 调试钩子：rtsim 可将可视化 gizmo 推入 `RtsimGizmos`（`rtsim/src/ai/mod.rs:76,112-116`），调试命令可输出 NPC 的动作回溯 `backtrace`（`rtsim/src/rule/npc_ai/mod.rs:1-8` 与 `rtsim/src/ai/mod.rs:153`、`debug` 组合子）。

## 8. 性能优化、并发与 GPU

### 8.1 并发与任务并行

- Rayon 主池：`State::pools` 线程数 `num_cpus::get().max(MIN_RECOMMENDED_RAYON_THREADS)`（`common/state/src/state.rs:179-201`），`rules` 的 `System::run` 里显式 `job.cpu_stats.measure(ParMode::Rayon)` 后使用 `par_join/par_iter`（例如 `server/src/sys/agent/mod.rs` 的 `par_join`、`rtsim/src/rule/npc_ai/mod.rs:155-157` 的 `par_iter_mut`）。
- 慢作业池：独立 Rayon 池并降优先级（slowjob 线程优先级 15，`common/src/slowjob.rs:144-152`），防止与 ECS 主 tick 争抢；分类限流（`server/src/lib.rs:422-429`）。
- 区块生成：`ChunkGenerator` 把 `world.generate_chunk` 丢进 `slowjob_pool.spawn("CHUNK_GENERATOR", …)`，用 `AtomicBool` 取消正在生成且不再需要的区块（`server/src/chunk_generator.rs:58-82`），生成结果走 crossbeam 无界 channel 回主线程（`:26-31,84-90`）。
- 区块卸载与发送：`chunks_to_remove` 收集后交给 `slow_jobs.spawn("CHUNK_DROP", move || drop(...))` 在后台释放（`server/src/sys/terrain.rs:404-409`）；新 chunk 发送给玩家用 `par_iter().for_each_init(...)` 并行并先按 X 分区用 `partition_point` 缩小扫描（`:286-327`）。
- 实体同步：先按 region 并行（`regions_and_deleted_entities.into_par_iter().for_each_init`，`server/src/sys/entity_sync.rs:136-143`），每个 region 内用延迟初始化的 `Either` 避免无客户端时构造同步包（`:224-244`）。

### 8.2 算法级优化

- 覆盖式扫描 vs 全量扫描：区块卸载每 16 tick 只检查 1/16 的 chunk；实体同步对远处实体 1/32 频率（见 2.2 表）。
- 经济模拟：`site.tick` 按站点 `par_iter_mut` 并行（`world/src/site/economy/context.rs:209-215`），但每个站点内部是标量循环；`GoodMap` 固定数组、`lazy_static` 缓存职业订单/产出表（`world/src/site/economy/mod.rs:234-270`）。
- 窗口化缓存：`TerrainPersistence` 用 `schnellru::LruMap` 按"方块数"限容 `MAX_BLOCK_CACHE = 64_000_000`（`server/src/terrain_persistence.rs:20-31`）。
- 世界生成：`uniform_noise` + `threadpool.join` 并行；`do_erosion` 的数组初始化均为 `into_par_iter()`（`world/src/sim/erosion.rs:2549-2590`）。`world/src/lib.rs:572` 生成后立即 `chunk.defragment()` 压缩稀疏体素。
- 分区与索引：`RegionMap`、`CachedSpatialGrid`、`actor_grid` 三个不同粒度的空间索引分别服务同步、agent 分离力、rtsim 感知。

### 8.3 LOD / 聚合抽象

- 区块级 LOD：`world::get_lod_zone`（`world/src/lib.rs:617-794`）把世界按 `ZONE_SIZE = 32` chunk（1024 方块）切成 zone（`common/src/lod.rs:7,61-65`），只从 `WorldSim`、站点 plots 与树列表中导出轻量 `Object { kind: ObjectKind, pos: Vec3<i16>, flags, color }`（`common/src/lod.rs:50-60`），树高/颜色/雪盖用 `ObjectKind` 与 `InstFlags` 编码；服务器启动时 `Lod::from_world` 用 Rayon 并行生成全部 zone（`server/src/lod.rs:24-38`），供客户端远景渲染。这与 chunk 级 `TerrainChunk` 体素互为 LOD。
- 模拟级 LOD：`SimulationMode` 本身就是"在场高保真/离屏低保真"的切换；`ChunkStates.count_loaded_chunks` 让站点可感知自身是否被加载（`rtsim/src/data/site.rs:24-26,69`）。

### 8.4 GPU

[voxygen 未精读，仅基于目录与 shader/网格文件的静态观察，标 [推断]] GPU 计算主要用于客户端渲染（`.glsl` 67 个、`.vox` 模型 4753 个），服务器不依赖 GPU。`common/src/lod.rs:67-69` 的 `to_wpos/from_wpos` 暗示客户端按 zone 拉取 LOD 实例。项目没有基于 GPU 的世界模拟。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 存档分层

| 数据 | 位置/格式 | 时机 | 版本/迁移 |
|---|---|---|---|
| 角色持久数据（Body/Hardcore/Stats/SkillSet/Inventory/Waypoint/Pets/ActiveAbilities/MapMarker） | SQLite `saves/db.sqlite`，表结构由 `migrations/V1..V71__*.sql` 演进 | 登录加载、约每 10 秒批量更新、退出时 | `refinery::embed_migrations!` 编译期嵌入（`server/src/persistence/mod.rs:46-52,166-181`），从 Diesel 一次性迁移（`:169-170`）；WAL + busy_timeout 250ms + prepared cache 100（`:238-252`） |
| rtsim 世界状态 | MessagePack（`rmp_serde`），`rtsim/data.dat` | 每 60 秒整份克隆写给专用线程；退出可等待 | `CURRENT_VERSION=11` **强制版本校验**：不匹配即回退到重新生成（`rtsim/src/data/mod.rs:37,99-109`；`server/src/rtsim/mod.rs:56-104`）；局部字段增删依赖 `#[serde(default)]` |
| 世界地图（高度/基岩） | bincode 的版本化枚举 `WorldFile::Veloren0_5_0/0_7_0`（`.map.veloren_*` 资产） | 生成后保存，之后只读加载 | `WorldFile::into_modern` 链式升级；默认地图 `world.map.veloren_0_18_0_0`（`world/src/sim/mod.rs:545-586`） |
| 区块方块改动（玩家建造/破坏） | bincode 每 chunk 文件 + LRU 缓存，`terrain` 目录 | 区块卸载、定时 flush | **实验性**，`persistent_world` feature；启动时 warn "may break…without migration"（`server/src/lib.rs:403-420`；`server/src/terrain_persistence.rs:20-89`） |
| 玩家数据/设置 | `.ron`/toml 配置与资产 | 启动 | — |

### 9.2 序列化与确定性

- 方向性状态：`Actor::mode`、`controller`、`brain`、`inbox` 不持久化（`#[serde(skip)]`，`rtsim/src/data/actor.rs:290-296,331-341`）；读档后由 `Migrate` 在 `OnSetup` 时与最新 `world` 重新对账：删除已不存在的站点、为新增 world site 建 rtsim site、为无家 NPC 重选最近且同阵营有房屋的站点、按当前航线停靠点重配飞艇（`rtsim/src/rule/migrate.rs:21-205`）。这与 `rtsim/src/lib.rs:33-34` 的"容忍不完美数据迁移"哲学一致。
- 随机性：NPC 外观/名字/错峰用 `Actor.seed` + `RandomPerm`/`RandomField`（`rtsim/src/data/actor.rs:527-544`），保证同一种子世界生成一致；`Data::generate` 用世界种子派生 `SmallRng`（`rtsim/src/generate/mod.rs:86-90`）。但 rtsim 每 tick 的 `ChaChaRng::from_seed(rand::rng().random())` 是非确定性的（`rtsim/src/rule/npc_ai/mod.rs:182`），[推断] 因此 rtsim 不是确定锁步模拟，而是服务器权威 + 客户端状态同步。

### 9.3 Mod / 插件

- 插件是 tar 包，内含 `plugin.toml` 与 Rust 编译到 `wasm32-wasip2` 的 WASM component，通过 `wasmtime` 加载，接口由 `plugin/wit/veloren.wit` 定义（`plugin/README.md:1-28`；`common/state/src/plugin/module.rs:31-66` 的 `wasmtime::component::bindgen!`）。`Plugin` 结构保存 `data/modules/hash/path/data_buf`（`common/state/src/plugin/mod.rs:56-62`），用 sha256 做缓存名（`:29-37,57-60`）；`EcsWorld` 通过 `AtomicRefCell<Option<NonNull<EcsWorld<'static,'static>>>>` 把 ECS 的少量组件（Health/Uid/Player/IdMaps）安全地借给插件（`common/state/src/plugin/memory_manager.rs:13-20,54-56`）。README 明示依赖排序、RON 资产扩展、登录事件等仍是 WIP。
- 数据驱动内容（非 WASM）：实体/物品/配方/能力全部是 `assets/` 下 RON + `.ftl` 本地化；rtsim 对话与台词用 `Content::localized("npc-speech-…")` 引用（如 `rtsim/src/rule/simulate_npcs.rs:44-47`）。

## 10. 表现层与交互/网络

### 10.1 渲染与模拟解耦

- 客户端 `voxygen` 独立进程结构，通过 `network` 与服务器通信；服务器侧 `sys::run_sync_systems` 把状态变化打包发送（`server/src/lib.rs:910-911`）。
- 客户端本地有 `InterpBuffer<Pos/Vel/Ori>` 组件（`common/state/src/state.rs:357-359`；`common/net/src/sync/interpolation.rs:11-71`）对同步状态做时间插值，`interpolation::Sys` 负责推进（`common/systems/src/lib.rs:26`）。
- 远景 LOD 由 `Lod` zone 供给（`server/src/lod.rs:24-47`），与体素 chunk 渲染分离。

### 10.2 多人同步模型（服务器权威）

- 传输：`network` crate 基于 QUIC（`network/protocol/src/quic.rs`）并兼容 TCP，消息类型在 `common/net/src/msg/`；`EventBus<ChunkSendEntry>` + 序列化 channel（容量 10_000）把生成的 chunk 发给客户端（`server/src/lib.rs:433-438`；`server/src/sys/chunk_send.rs`、`chunk_serialize.rs`）。
- 订阅：客户端按 `Presence.terrain_view_distance` 订阅读取范围内的 region；`subscription::Sys` 在客户端 chunk 变化或 view distance 变化时增删 `RegionSubscription.regions`，并通知客户端删除不相关实体（`server/src/sys/subscription.rs:29-79`）。
- 增量同步：`WorldSyncExt` 用 `UpdateTracker<C>` 基于 specs 的 `Tracked` 存储记录组件变更（`common/net/src/sync/sync_ext.rs:12-70`；`common/net/src/sync/track.rs:10`）；`EntitySyncPackage` 携带新建/删除实体，`CompSyncPackage` 携带组件增删改（`common/net/src/sync/packet.rs:104-135`）。`entity_sync::Sys` 对每个 client 的订阅 region 逐实体计算 `send_now`（距离分频见 2.2），对 voxel collider（飞艇等）始终发送以保持物理稳定（`server/src/sys/entity_sync.rs:270-297`）。
- 客户端预测/回滚：未见通用预测回滚实现；[推断] 玩家自身移动由客户端 `Controller` 输入上传、服务器 `phys` 权威计算后回传，客户端仅做插值与 `PlayerPhysicsSettings` 微调（`server/src/sys/entity_sync.rs:261-269` 的 `should_sync_client_physics`）。
- 交互一致性：交易 UI 走 `ProcessTradeActionEvent` 与 `Trades` 资源，`notify_agent_prices` 从 world 的站点价格读取价格（`server/src/events/trade.rs:35-66`），对话响应通过 `Dialogue<true>` 校验标签（`rtsim/src/rule/npc_ai/util.rs:58-110`）。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

### Must

1. **双时间尺度"静态底盘 + 离屏规则层"** — 为什么：WorldBox 类需要全图持续演化，但又不能把体素/实体代理都常驻。落地要点：底盘只存生成参数与结果（高程、气候、河流、站点、路网）；离屏层独立持久化，只存"变化量"（如 `Nature::res` 0..1 因子）与关键实体表；启动时与底盘做一次 `Migrate` 对账（参考 `rtsim/src/rule/migrate.rs:21-205`、`rtsim/src/data/nature.rs:7-12`）。来源锚点：`rtsim/src/lib.rs:1-137`、`server/src/rtsim/mod.rs:41-138`。适配代价：中，需要为项目自定义"底盘事实 vs 变化量"边界。
2. **Loaded/Simulated 双模 + 区块加载钩子** — 为什么：这是"玩家不在场也演化"的关键：离屏用数据表推进，进入视野时无损切换为实体，离开时溶解。落地要点：`ChunkStates: Grid<Option<LoadedChunkState>>`；`SimulationMode` 两态；进块生成实体事件、出块回写并删除实体；保证玩家/持久对象永不溶解。来源锚点：`rtsim/src/data/actor.rs:42-49`、`server/src/rtsim/tick.rs:653-724`、`server/src/lib.rs:928-1042`、`server/src/rtsim/mod.rs:190-255`。适配代价：中，需处理"实体↔数据表"字段映射。
3. **错峰分频 + dt 独立化** — 为什么：全图数万 NPC 每帧算不起；同时代码必须对"每 N 帧一次"正确。落地要点：用 `(seed + tick) % N == 0` 做对象级错峰（避免同帧尖峰）；给每次调用传累计 dt（`last_ticks` 环形缓冲求和）；概率类逻辑按 `1-(1-p)^dt` 离散化。来源锚点：`rtsim/src/rule/npc_ai/mod.rs:93-181`、`rtsim/src/ai/mod.rs:89-96`、`server/src/sys/terrain.rs:329-352`。适配代价：低。
4. **事件驱动的规则注册（而非巨型 update）** — 为什么：便于按玩法增删规则、避免单 tick 膨胀、方便玩家行为直接注入世界记忆。落地要点：`Rule::start` 里 `bind::<Self, Event>(handler)`；规则按事件类型集中存放；先实现 `OnTick/OnDeath/OnTheft/OnBlockChange/OnSetup` 这几类最小事件集。来源锚点：`rtsim/src/lib.rs:199-254,298-336`、`rtsim/src/event.rs:24-88`。适配代价：低-中。
5. **信息/情绪/记忆的轻量传播层** — 为什么：让"远方的死亡"能被世界记住并影响后续行为，且低成本。落地要点：`Report { kind, at_tod, remember_for }` 推送给半径内 NPC 与站点；`Sentiment` 用 i8、带衰减与容量上限；按站点合并 gossip。来源锚点：`rtsim/src/data/report.rs:32-80`、`rtsim/src/data/sentiment.rs:9-96,173-187`、`rtsim/src/rule/sync_npcs.rs:108-124`、`rtsim/src/rule/report.rs:19-74`。适配代价：低。
6. **持久化分三份且各自独立** — 角色/微观实体用数据库；离屏世界用"整块快照 + 版本号 + 可回退重生成"；玩家改动过的地形单独增量存（可先不启用）。落地要点：`CURRENT_VERSION` 不匹配就明确告警并重建而不是做复杂迁移；归档采用原子写（AtomicFile）与后台线程。来源锚点：`rtsim/src/data/mod.rs:32-113`、`server/src/persistence/mod.rs:166-181`、`server/src/rtsim/mod.rs:310-372`。适配代价：低。

### Should

7. **站点经济的离线历史模拟（Lange-Lerner 风格）** — 为什么：不需要复杂市场微观模型，就能给出"合理"的站点价格/库存/人口初值，并可解释为何某些城富/穷。落地要点：固定 24 类商品定长数组；每 3 个月 tick 一次、先跑 500 年历史；`value = 2^(1 - surplus/demand)` 用 EMA 阻尼；工人比例按商品价值再分配并设下限防死锁；跨站点贸易用计划订单+运输能力（`stocks[Transportation]`）撮合，货物延迟一 tick 到账。来源锚点：`world/src/site/economy/mod.rs:767-1169`、`world/src/site/economy/context.rs:37-38,151-236`、`world/src/site/economy/map_types.rs:25-56`。适配代价：中；注意它只适合做"世界初始化"，运行期要改成轻量 update 或事件触发。
8. **资源消耗用"每 chunk 丰度因子"而非逐个方块记账** — 为什么：rtsim 不需要知道每个矿方块，只需要一个 0..1 的再生系数；生成区块时按系数掷骰决定资源是否出现。落地要点：`Nature.chunks[key].res`；挖矿事件按 `max_res` 与 damage 比例修正；定时回补（如 1 游戏小时回满）；区块生成时按 `random_bool(res)` 保留资源方块并记 `rtsim_max_resources`。来源锚点：`rtsim/src/data/nature.rs:42-66`、`server/src/rtsim/rule/deplete_resources.rs:7-53`、`world/src/lib.rs:578-611`、`rtsim/src/rule/replenish_resources.rs:9-40`。适配代价：低。
9. **基于图的站间路网 + 站内网格 A*** — 为什么：让离屏 NPC 有"走大路"的可解释移动，同时避免全图 A*。落地要点：文明生成时站点间建 `Track` 图；站间寻路在站点图（节点少，250 次迭代）上跑 A*，边代价用 `Track.cost`；站内路径在 tile 网格（1000 次迭代）上跑，道路/广场 1.0、田地 8、危险 50、建筑 10000（软禁行）；实在无路时直线兜底。来源锚点：`world/src/civ/mod.rs:736-760,1736-1745`、`rtsim/src/rule/npc_ai/movement.rs:3-130,334-480`。适配代价：中。
10. **决策树 + 可抢占优先级** — 为什么：NPC 的"日常（工作/闲逛）"会被"被攻击/被雇佣/对话"打断，`choose` 的优先级抢占比完整行为树更省代码。落地要点：`Consider::{urgent, important, casual}` 三级 + 动作内 `with_priority` 提升 override；被替换动作调 `on_cancel` 清理状态；配合 `interrupt_with` 处理外部事件。来源锚点：`rtsim/src/ai/mod.rs:656-791`。适配代价：低。
11. **Agent 记忆与忠诚/雇佣/护送任务作为"数据态"而非硬编码** — 为什么：玩家与 NPC 的关系跨区块/跨会话持续。落地要点：`Job::Hired(ActorId, Time)`、`Job::Quest(QuestId)` 持久在 `Npc` 中，AI 每轮根据 Job 切换行为；玩家存在性用 `Character.last_present_at` + `Presence` 维护。来源锚点：`rtsim/src/data/actor.rs:299-305,344-354`、`rtsim/src/rule/sync_npcs.rs:148-157`。适配代价：低-中。

### Nice

12. **区域化实体同步与按距离降频** — 为什么：多人/大规模观察者下节省带宽。落地要点：512×512 方块 Region + bitset + 订阅；距离 24/64/120/200/300/500 分 1/2/3/6/8/16/32 帧；`(tick + entity.id())` 错峰；对物理敏感载具始终同步。来源锚点：`common/src/region.rs:50-115`、`server/src/sys/entity_sync.rs:276-296`。适配代价：中。
13. **用慢作业池做 CPU 重活（区块生成/卸载/序列化）** — 为什么：主 tick 稳定比吞吐更重要。落地要点：独立 Rayon 池、降优先级、按名字限并发、生成任务带 `AtomicBool` 取消。来源锚点：`common/src/slowjob.rs:10-159`、`server/src/chunk_generator.rs:40-84`。适配代价：低。
14. **世界地图高度/基岩缓存与版本化格式** — 为什么：避免每次启动都重跑数分钟侵蚀。落地要点：只缓存 `alt/basement` 等昂贵中间结果（bincode 版本化枚举），群系/气候每次重算；`LoadOrGenerate` 模式。来源锚点：`world/src/sim/mod.rs:521-668,1367-1434`。适配代价：低。
15. **WASM 插件边界用 WIT 契约 + 只暴露最少 ECS 视图** — 为什么：比动态库/脚本更安全，配合 `AtomicRefCell<NonNull<…>>` 控制借用。但当前能力很窄，建议后置。来源锚点：`plugin/wit/veloren.wit`、`common/state/src/plugin/module.rs:31-66`、`common/state/src/plugin/memory_manager.rs:13-56`。适配代价：高。

## 12. 避坑、失败教训与未竟之处

以下均为仓库中真实存在的 TODO/FIXME/注释/告警，附触发条件：

1. **经济在运行期不演化**：`World::tick` 为空（`world/src/lib.rs:169-171` `// TODO`），经济只在 worldgen 的 `sim2` 跑一次（`world/src/sim2.rs:4-7`）。触发条件：以为"世界生成后市场会自己变"——实际上站点 `stocks/values/pop` 在服务器运行期不再 tick；玩家看到的价格长期不变。想迁移必须自己补运行期经济 tick 或事件驱动的最小更新。
2. **站点价格全图同价**：`world/src/site/economy/mod.rs:147-160` 的长 FIXME 明确写着"（价格计算）几乎对每个 Good 都命中，意味着所有城市的所有商品价格相同……更糟的是旅行商人随机产地，不按本地价格"。触发条件：依赖站点价差做套利玩法。
3. **商人货物依赖"临时补丁"而非经济模型**：`server/src/rtsim/tick.rs:67-96` 注释直言 `economy isn't economying sometimes`、`econsim doesn't produce recipes at all`、`currently econsim spends all its food on population`、`Reduce amount of potions…`——于是硬编码 `Food/Recipe/Ingredients/Wood` 最低量、对 `Potions` 开四次方。触发条件：把这些数字当"平衡后的经济参数"迁移；它们只是防止商人空手的补丁。
4. **离屏 NPC 的 `inbox` 每轮清空**：`rtsim/src/rule/npc_ai/mod.rs:188-189` 注释"brain 没处理掉的输入就没用了，直接 clear"。触发条件：想给 NPC 发需要跨多轮思考的持久消息（例如需要等待的异步请求）——必须自己加持久态而不是塞 inbox。`rtsim/src/data/actor.rs:292` 也把 inbox 标 `#[serde(skip)]`，读档即丢。
5. **rtsim 事件立即执行、没有队列**：`rtsim/src/lib.rs:305-306` TODO 说应排队到常规 tick；当前 `emit` 同步调用所有 handler。触发条件：在 OnTick 中 emit 另一个会改同表的事件导致重入/借用问题，或在热点路径反复 emit。
6. **玩家离线判定的粗糙**：`rtsim/src/rule/sync_npcs.rs:148-157` 用"最近一 tick 未在场上看到就把 `Presence` 置 None（疑似下线）"并留有 "TODO: 长期未见后清理角色"。触发条件：玩家移动/加载延迟或服务器卡顿可能把在场玩家误判离线，使其 NPC 状态被当作不存在；且玩家角色永远不清理会无限增长。
7. **`nearby()` 半径与复杂度陷阱**：`rtsim/src/data/actor.rs:811-813` 明示"不保证 radius>32 正确"，理论 O(n²)。触发条件：想用大半径做全局广播（如全阵营通知），结果漏人或卡。
8. **飞艇航线数据不持久**：`rtsim/src/data/airship.rs:14-24` 注释 `NOT persisted`，每次启动靠 `Migrate` 重建分配（`rtsim/src/rule/migrate.rs:146-187`）。触发条件：更新 worldgen 的航线算法后，旧存档里的船长/飞艇数量与新停靠点不一致时：`Migrate` 会删多余船长或补新飞艇，玩家可能发现"飞艇换了"。
9. **区块生成取消只通知首个客户端**：`server/src/chunk_generator.rs:66-74` FIXME 说多个客户端同时请求同一 chunk 时只有第一个被取消，其他客户端要等最多 3 秒，在玩家密度高时会更明显。
10. **实验性地形持久化随时会变**：`server/src/lib.rs:406-411` 启动警告"without migration or warning"; `Cargo.toml`/features 决定是否编入 `persistent_world`。触发条件：在正式存档上启用 `experimental_terrain_persistence`。
11. **rtsim 数据版本一不匹配就"硬清空"**：`rtsim/src/data/mod.rs:32-37` 注释"version 只在一处大改、想强制清空数据时才自增"; `server/src/rtsim/mod.rs:56-75` 不匹配就重建。触发条件：频繁改存档结构会让玩家世界 NPC/站点被重置；要迁移只能靠新增字段用 `#[serde(default)]`，不能改既有字段语义。
12. **`sites`/`world site` 双重定义与链接易错**：`rtsim/src/data/site.rs:28-42` 注释说明 rtsim site 目前仍与 worldgen 的 site 1:1 挂接、链接会失败、只能尽量删除孤儿并（TODO）为新 world site 建 rtsim site；`world/src/site/mod.rs:207-208` 也标 "Do we want these to be public?"。触发条件：修改 worldgen 站点逻辑后必须同时改 `rtsim/src/rule/migrate.rs`。
13. **世界寻路在 world crate 未实现**：`world/src/pathfinding.rs:12-34` 的 `Searcher::search` 直接 `None` 且是 `#[expect(dead_code)]`；rtsim 实际用自己的站点 tile/track A*。触发条件：想复用 `world` 的路径 API 会发现是空的。
14. **经济模块里存在运行时断言与浮点误差日志**：`world/src/site/economy/mod.rs:674-685` 当 `stocks[g]-paid_amount<0` 时打 `info!("BUG …")` 并强制截断；`:985-986` 对 stocks/demand≥0 直接 `assert!`。触发条件：修改商品/职业配置导致负库存，会在运行期触发大量 BUG 日志甚至断言失败。
15. **`OutputFormula` 的未实现分支**：`server/src/wiring.rs:68-79` 的 `SineWave`/`OnInteract` 只 `warn!("Not implemented …")` 返回 0。触发条件：在布线/电路玩法里使用这些公式——静默失效。
16. **插件是半成品**：`plugin/README.md:17-28` 称依赖排序/资产 RON 扩展/登录事件均 WIP；`common/state/src/plugin/mod.rs` 与 `module.rs` 的 API 仍在变。触发条件：把核心玩法压在插件 API 上。
17. **物理时间截断**：`common/state/src/state.rs:52-57,873-877` 的 `MAX_DELTA_TIME=1.0` 会在服务器卡顿超过 1 秒时让物理"慢放"而非追帧。触发条件：高负载下实体的移动/战斗节奏会变慢；对需要实时性的战斗是不小的隐患。
18. **"不要照抄"清单**：a) 不要照搬"worldgen 一次性经济"以为它是实时经济（见 1）；b) 不要把 `rtsim` 的 `NpcInput` inbox 当持久消息队列（见 4）；c) 不要依赖 `Actor::clone` 保留 controller/brain（`rtsim/src/data/actor.rs:362-394` 故意清空）；d) 不要用 `world` crate 的只读 `World::tick`（空）；e) 不要抄 `SendSyncAnyMap` 资源访问的"缺了就 panic"风格（`rtsim/src/lib.rs:262-296` 直接 `panic!`）到需要热插拔的模块。

### 12.1 反模式速查（由上述证据归纳）

| # | 反模式（不要这样做） | 为什么 | 证据锚点 |
|---:|---|---|---|
| 1 | 把未加载 NPC 常驻为休眠 ECS 实体 | 全图 NPC 常驻 `specs::World` 的内存与每 tick 过滤成本不可控，组件也缺统一序列化 | `rtsim/src/data/actor.rs:43`、`server/src/rtsim/mod.rs:374-379` |
| 2 | 把 `NpcInput` 的 `inbox` 当持久消息队列 | 每轮思考后未处理的输入被直接 clear，且字段 `#[serde(skip)]` | `rtsim/src/rule/npc_ai/mod.rs:188-189`、`rtsim/src/data/actor.rs:292` |
| 3 | 以为站点经济在服务器运行期会自己 tick | `World::tick` 为空，`sim2::simulate` 只在世界生成时调用 | `world/src/lib.rs:169-171`、`world/src/sim2.rs:4` |
| 4 | 频繁改动 rtsim 持久字段语义并指望旧档平滑迁移 | `version` 只在强制清空时自增，不匹配即重建 | `rtsim/src/data/mod.rs:32-37`、`server/src/rtsim/mod.rs:56-75` |
| 5 | 复用 `world` crate 的寻路 API | `Searcher::search` 是 `#[expect(dead_code)]` 的 `None` 桩 | `world/src/pathfinding.rs:12-34` |
| 6 | 依赖 `Actor::clone` 保留 controller/brain | 克隆实现故意清空运行期字段，避免把本轮意图带进副本 | `rtsim/src/data/actor.rs:362-394` |
| 7 | 用 `nearby()` 做大半径全局广播 | 注释明确不保证 radius>32 正确，最坏 O(n²) | `rtsim/src/data/actor.rs:811-813` |
| 8 | 在 `OnTick` handler 里同步 `emit` 会修改同一张表的事件 | 当前 `emit` 立即调用所有 handler、没有排队 | `rtsim/src/lib.rs:305-306` |
| 9 | 以为飞艇航线分配跨重启保留 | `AirshipSim` 标 `NOT persisted`，启动靠 `Migrate` 重建 | `rtsim/src/data/airship.rs:14-24`、`rtsim/src/rule/migrate.rs:146-187` |
| 10 | 把玩家 `Presence` 当精确在线状态 | 用"上一 tick 未见到即视为下线"的粗糙启发式，且有长期清理 TODO | `rtsim/src/rule/sync_npcs.rs:148-157` |
| 11 | 在主线程做整对象快照写盘 | 60 秒一次同步 `save`，代码自留 `TODO: Use slow jobs` | `server/src/rtsim/tick.rs:540-547` |
| 12 | 把插件 API 当稳定契约 | 插件 README 自述依赖排序/资产扩展/登录事件均 WIP | `plugin/README.md:17-28` |

## 13. 关键源码导读路径

1. `rtsim/src/lib.rs:1-137` — `rtsim` 的设计哲学与边界（性能、数据模型、防御式编程、组合复杂度），是理解整个"离屏世界"的入口；`:162-336` 是 `RtState` 的事件/规则机制与 `tick`。
2. `rtsim/src/rule/npc_ai/mod.rs:93-212` — `NpcAi::start`：10 tick 错峰 + `last_ticks` 累计 dt + 拆借 `brain` 做 `par_iter_mut`；`:1500-1781` 是 `humanoid()`/`think()` 的职业与角色分派。
3. `rtsim/src/rule/simulate_npcs.rs:87-360` — 离屏移动、坐骑同步、贴地 clamp 以及为什么飞艇的 z 直接设定。
4. `rtsim/src/rule/architect.rs:24-252` — 死亡→配额→延迟 1 天重生 的补员机制。
5. `rtsim/src/rule/migrate.rs:21-205` — 启动对账：站点、无家 NPC、飞艇航线；读档后如何把旧状态挂回新世界。
6. `rtsim/src/data/mod.rs:37-119` 与 `rtsim/src/data/actor.rs:277-342,776-834` — 持久根与 Actor/Npc/Actors 表、`nearby` 网格。
7. `rtsim/src/ai/mod.rs:150-424,656-791` — `Action` 组合子与 `choose` 优先级抢占。
8. `rtsim/src/rule/npc_ai/movement.rs:3-130,334-480` — 站内 A*（1000 迭代、tile 代价表）与站间 track 图 A*（250 迭代）。
9. `server/src/rtsim/tick.rs:445-725` — `rtsim::tick::Sys`：喂 `ActorSystemData`、每 60 秒存盘、提升离屏 NPC 为 ECS 实体、同步双向状态。
10. `server/src/rtsim/mod.rs:41-372` — `RtSim` 宿主：加载/版本回退/备份、区块加载钩子、`hook_*` 事件入口、后台保存线程。
11. `server/src/lib.rs:792-1042` — 一整个服务器 tick 的 9 步顺序、`hook_unload_chunk`、`to_delete` 与 `hook_rtsim_entity_unload`。
12. `server/src/sys/terrain.rs:97-410,661-682` — 区块生成请求/插入/发送/卸载清扫；`convert_to_loaded_vd` 的 MIN_VD/UNLOAD_THRESHOLD/MAX_VD。
13. `world/src/lib.rs:133-171,339-614` — `World::generate` 四阶段与 `generate_chunk` 的分层装饰、rtsim 资源掷骰、`defragment`。
14. `world/src/sim/mod.rs:759-1717,2503-2824` — 高程/侵蚀/湖河/气候/群系/`SimChunk` 的全过程与参数。
15. `world/src/site/economy/mod.rs:69-112,767-1169` — `Economy` 字段、Lange-Lerner 价值/劳动/生产/人口模型；`world/src/site/economy/context.rs:37-236` 是历史 tick 循环与跨站订单/交割。
16. `common/state/src/state.rs:135-140,277-442,847-925` — ECS 世界搭建、组件同步分组、`State::tick` 与时间推进。
17. `server/src/sys/entity_sync.rs:246-319` — 按距离 7 档降频的组件同步；`common/src/region.rs:50-115` 是 RegionMap。
18. `common/src/path.rs:825-1072` — 在场实体体素 A* 的分帧预算与 `TraversalConfig.is_target_loaded`。
19. `server/agent/src/action_nodes.rs:94-170,273-388` 与 `server/src/sys/agent/behavior_tree/mod.rs:598-660` — 在场 agent 如何执行 rtsim 的 `NpcActivity/NpcAction`。
20. `server/src/persistence/mod.rs:30-52,166-181` 与 `server/src/terrain_persistence.rs:20-89` — SQLite 迁移体系与实验性区块持久化。

## 14. 局限与未验证项

- 未精读部分：`voxygen`（166k 行渲染/动画/UI）、`network` 与 `network/protocol`（QUIC 实现细节，仅看目录与头部）、`common/systems/phys`（1486 行体素物理，只从接口与注释了解）、`common/comp/*` 的物品/战斗细节、`world/src/site/plot/*` 的 40 余种建筑生成器、`server/src/cmd.rs`（6650 行管理命令）、`server/src/events/*` 的其余事件处理。上述相关结论凡未给出锚点者均为 [推断]/[归纳]。
- 关于"玩家不在场时世界持续演化"的结论完全来自 `rtsim`/`server` 代码路径；没有实际运行服务器验证（纪律禁止运行仓库脚本）。`Data::generate` 的 `wanted_population` 数量级（"tens of thousands of NPCs"）来自 `rtsim/src/lib.rs:31-32` 的自述与代码推算（`world_area` 相关公式在 `rtsim/src/generate/mod.rs:60-79`），未实测实际生成数量与每 tick CPU 占用。
- 经济章节的"运行期冻结"是源码归纳：`World::tick` 为空、`sim2::simulate` 只在 `World::generate` 中调用、`rtsim` 规则列表无经济 tick；不排除 `server` 其它路径（未逐行读 `cmd.rs`）会对站点经济做修改。
- 文中标注的行号基于当前 commit；`rtsim/src/rule/npc_ai/mod.rs` 等文件行数随重构变化快，符号名（如 `SIMULATED_TICK_SKIP`、`humanoid`、`Economy::tick`）比行号更稳定。
- 没有核实 `common/src/path.rs` 中 `rrt_pathfinding` feature 是否默认启用（代码有 `#[cfg(feature = "rrt_pathfinding")]`，默认路径是体素 A*）；渲染/GPU 部分仅据文件类型统计推断，不代表 voxygen 的具体渲染管线架构。

### 14.1 针对未验证项的核验建议（给后续接手者）

若要把本报告用于立项或移植评审，建议按以下顺序补齐运行期证据：其一，在单机服务器跑 30 TPS 并打开日志，实测 `rtsim::tick::Sys` 每 tick 耗时与 `wanted_population` 的真实 NPC 数，验证错峰调度（`rtsim/src/rule/npc_ai/mod.rs:97,111-149`）的收益；其二，用 `/npc_info` 一类命令与 `RTSIM_NOLOAD`、`RTSIM_IGNORE_VERSION` 环境变量（`server/src/rtsim/mod.rs:51,56`）观察读档失败后的重建路径；其三，修改一个区块资源方块并等待约 1 小时，观察 `Nature.chunks[key].res` 的消耗与 `ReplenishResources` 的恢复（`rtsim/src/rule/replenish_resources.rs:9-15`）；其四，查阅 `server/src/cmd.rs` 与管理命令，确认经济是否会被手动触发；其五，在 `voxygen` 中记录区块生成与网格构建耗时，验证 `SlowJobPool` 限流（`server/src/lib.rs:422-429`）与 16 分频卸载扫描（`server/src/sys/terrain.rs:329`）是否足以覆盖高视距玩家。此外，建议把 `READING_LOG.md` 中标记为分段阅读的文件补成全文精读，尤其是 `world/src/sim/erosion.rs` 的 `erode` 主体与 `server/src/cmd.rs`，这样侵蚀公式与经济在线路径的结论才能从推断升级为实证。以上任一项若与报告推断不符，应以实测为准，并同步更新 `ESSENCE.md` 与 `notes/` 中的对应结论。

## 15. 架构自测：十个必须能回答的问题

> 以下十题按"如果明天要在这个仓库里动手，我是否知道该去哪、按什么顺序改"来设计；每答给出可直接点击的源码锚点，结论均来自本次实际阅读。

### 15.1 入口到第一帧模拟的完整调用链？

- 入口：`server-cli/src/main.rs:287` `server_loop`。之前先构造 `Server`（`server/src/lib.rs:258` `Server::new`），它会：初始化 worldgen（生成或加载 `World` 与 `IndexOwned`）、创建 `State::server`（`server/src/lib.rs:350-366`，把 `add_local_systems`、`sys::msg::add_server_systems`、`sys::add_server_systems`、`rtsim::add_server_systems`、`weather::add_server_systems` 依次接线）、注册服务器独有组件（`:467-477`）、插入 `PersistenceScheduler::every(10s)`（`:462`）与 `RegionMap`（`:465`）、最后构造 `RtSim`（`server/src/rtsim/mod.rs:41-138`：读档或 `Data::generate` → `RtState::new` → `register_rules` → `emit(OnSetup)`）。
- 主循环：`Clock::new(Duration::from_secs_f64(1.0 / TPS as f64))`（`server-cli/src/main.rs:49,299`）→ `server.tick(Input::default(), clock.game_dt())`（`:324`）→ `clock.tick()` 补足休眠（`:437`；`common/src/clock.rs:97-179` 计算 busy/average_dt 并用 `spin_sleep::sleep` 睡到目标步长，同时把 game dt 向 real time 以 `NUDGE_RATE=0.05` 缓慢拉齐，且 `last_game_dt` 限制在 `MAX_GAME_DT=1/5` 秒）。
- `Server::tick`（`server/src/lib.rs:792-1042`）：`Tick += 1`（`:793`）→ 更新 `Calendar`（`:799-805`）→ `handle_new_connections`（`:854`）→ `state.tick`（`:877-883`，内部 `dispatcher.dispatch` 首次驱动所有 ECS 系统，含 `rtsim::tick::Sys`）→ `handle_events`（`:895`）→ `apply_terrain_changes`（`:906`）→ `sys::run_sync_systems`（`:911`）→ `world.tick(dt)`（`:916`，空实现）→ 区块卸载钩子（`:928-936`）→ 删除视野外 NPC 并回写 rtsim（`:979-1042`）→ 持久化消息处理（`:1055` 起）。
- 第一帧里"离屏世界"真正被推进发生在 `rtsim::tick::Sys::run`（`server/src/rtsim/tick.rs:478-725`）：写 `data.time_of_day`（`:514-518`）→ `rtsim.state.tick(&mut ActorSystemData{...}, &world, index, time_of_day, time, dt)`（`:521-537`）→ `RtState::tick` 发 `OnTick`（`rtsim/src/lib.rs:314-336`）→ `NpcAi`/`SimulateNpcs`/`SyncNpcs`/`CleanUp`/`ReplenishResources`/`Architect` 的 `OnTick` 回调依次执行（`rtsim/src/lib.rs:199-209`）。

### 15.2 一次 tick/step 的状态变化顺序与系统依赖？

- 时间层：`State::tick` 先推进 `TimeOfDay`（乘以 `server_constants.day_cycle_coefficient * TimeScale`）、`Time`（乘 `TimeScale`）、`ProgramTime`（不缩放），再把 `DeltaTime` 设为 `(dt * time_scale).min(MAX_DELTA_TIME)`（`common/state/src/state.rs:57,866-877`）。
- 系统层：`self.dispatcher.dispatch(&self.ecs)`（`:881`）一次调用并发执行所有系统；顺序不是手写列表，而是由每个系统注册时声明的依赖决定：`dispatch::<T>(builder, &[deps])`（`common/ecs/src/system.rs:249-254`），例如 `controller::Sys` 依赖 `mount::Sys`，`character_behavior::Sys` 依赖 `controller::Sys`，`phys::Sys` 依赖 `interpolation/controller/mount/stats`，`projectile/shockwave/arcing/beam/pool` 都依赖 `phys::Sys`（`common/systems/src/lib.rs:24-46`）；服务器的 `rtsim::tick::Sys` 明确依赖 `common_systems::phys::Sys`（`server/src/rtsim/mod.rs:381-383`），保证 rtsim 读到的 `Pos` 是本 tick 物理更新后的结果。`Phase::{Create, Review, Apply}` 与 `Origin` 已定义但注释明说尚未真正参与高级调度（`common/ecs/src/system.rs:16-31`）。
- tick 尾部：`maintain_ecs()`（`common/state/src/state.rs:884,927-930`）；若是客户端或显式要求则 `apply_terrain_changes_internal(true, …)`（`:886-888`）；随后消费 `LocalEvent`（Jump/ApplyImpulse/Boost/CreateOutcome，`:891-924`）并把 `CreateOutcome` 转给 `Outcome` 事件总线。
- 服务器 tick 在 `state.tick` 之后继续：`maintain_links()` 处理骑乘关系（`server/src/lib.rs:892`）、`handle_events` 处理定时与外部事件（`:895`）、`update_region_map` 与 `apply_terrain_changes`（`:903,906`）、`run_sync_systems` 打包发送给客户端（`:911`）、`chunk_requests` 在本 tick 的 `sys::terrain` 中提交、上一 tick 的生成结果在同一系统里回收（`server/src/sys/terrain.rs:115-175`）。
- 需要注意的耦合点：`rtsim::tick::Sys` 在一个系统里既推进 rtsim 又直接写 `agents/inventories` 并 emit `CreateNpcEvent/CreateShipEvent/DeleteEvent`（`server/src/rtsim/tick.rs:506-724`），这些事件在下一次事件处理/后续系统才被消费；`rtsim.state.emit` 对非 `OnTick` 事件是同步调用 handler 的（`rtsim/src/lib.rs:298-312`）。

### 15.3 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？

- **新增实体/物种**：① 在 `assets/` 增加 `common.entity.*` RON 配置（用 `EntityConfig::from_asset_expect_owned(config_asset)` 加载，见 `server/src/rtsim/tick.rs:361-443`）；② 若是可被 rtsim 生成的体型，需在 `common/src/comp/` 的 `Body` 枚举及对应物种枚举加分支；③ 在 `common/src/rtsim.rs:444-484` 的 `Role`/`Profession` 决定它归哪类；④ 在 `rtsim/src/generate/mod.rs:26-82` 的 `wanted_population` 给配额，在 `rtsim/src/data/architect.rs:22-47` 的 `TrackedPopulation` 加追踪项，在 `rtsim/src/rule/architect.rs:75-206` 的 `architect_tick` 映射 body/role，在 `rtsim/src/rule/architect.rs:421-615` 的 `spawn_npc` 指定重生地（站点 plot 或 chunk 过滤器）；⑤ `server/src/rtsim/tick.rs:173-203` 的 `humanoid_config` 把职业/等级映射到实体配置。
- **新增物品**：数据侧在 `assets/` 的 item RON 定义 `ItemDef`，通过 `AssetExt` 加载；若需参与站点经济，在 `common/src/trade.rs:328-345` 的 `Good` 与 `world/src/site/economy/map_types.rs:25-56` 的 `GoodIndex::VALUES` 中加槽位，并在 `common.professions` RON（经 `default_professions()` 加载，`world/src/site/economy/map_types.rs:285-316`）里写职业的 orders/products；商人初始货物由 `TradePricing::random_items` 按 `SiteInformation.unconsumed_stock` 抽样（`server/src/rtsim/tick.rs:40-141`）。
- **新增建筑/Plot**：在 `world/src/site/plot/` 新增生成器并在 `world/src/site/plot/mod.rs:147` 的 `PlotKind` 加枚举；在 `Site::generate`（`world/src/site/mod.rs:3173` 附近的 `render` 负责方块绘制）与 `Site::spawn_rules/apply_supplement`（`world/src/site/mod.rs:268,3328`）中接入；若需要远景 LOD，在 `world/src/lib.rs:689-772` 的 `PlotKind → lod::ObjectKind` 映射里加分支（`common/src/lod.rs:22-48` 的枚举）。
- **新增事件**：ECS/服务器事件在 `common/src/event.rs` 定义并加入 `server/src/events/event_types.rs` 的 `server_events!` 列表（`server/src/events/event_types.rs:44-112`），再用 `EventBus<T>` 注册与 `EventHandler<T>` 分发（`server/src/events/mod.rs:55-80`）；rtsim 事件在 `rtsim/src/event.rs` 加结构并实现 `Event for X { type SystemData = …; }`（`rtsim/src/event.rs:11-13`），然后在某条规则的 `Rule::start` 里 `rtstate.bind::<Self, X>(handler)`（`rtsim/src/lib.rs:236-254`）；外部触发走 `RtSim` 上新增 `hook_*` 方法并调用 `state.emit`（`server/src/rtsim/mod.rs:151-308`）。
- **新增 rtsim 规则**：实现 `Rule` 的 `fn start(rtstate: &mut RtState)`（`rtsim/src/rule/mod.rs:28-30`），在 `start_default_rules` 注册（`rtsim/src/lib.rs:199-209`），或服务端在 `server/src/rtsim/rule/mod.rs:6-9` 的 `start_rules` 注册（现成范例 `DepleteResources`，`server/src/rtsim/rule/deplete_resources.rs:7-53`）。

### 15.4 典型智能体从感知到行动/完成任务的完整决策链？

以**离屏冒险者接受玩家的雇佣并跟随**为例（跨 rtsim 与 ECS 两条链）：

1. 玩家在 ECS 里与 NPC 对话，客户端 UI 选择"hire"→服务器产生 `DialogueEvent`/交互事件→写入该 NPC 的 `Agent.rtsim_outbox: VecDeque<NpcInput>`（`common/src/comp/agent.rs:654`）；rtsim tick 把 outbox 追加到 `npc.inbox`（`server/src/rtsim/tick.rs:699-714`）。
2. 该 NPC 下一次 `NpcAi` 思考（离屏每 10 tick，`rtsim/src/rule/npc_ai/mod.rs:129`）：`brain.action.tick` → `humanoid()` 的 `choose` 包裹 `interrupt_with(react_to_events)`（`:1568`）→ `check_inbox`（`:1247`）读到 `NpcInput::Dialogue` 保留给对话动作；`dialogue::general` 提供 `hire` 选项（`rtsim/src/rule/npc_ai/dialogue.rs:10-40`）→ 响应经 `Dialogue<true>` 回来后被校验（`rtsim/src/rule/npc_ai/util.rs:58-110`）→ `ctx.controller.set_newly_hired(player_actor, expires)` 写入 `Controller.job = Some(Job::Hired(...))`（`rtsim/src/data/actor.rs:144-146`），`SimulateNpcs` 把 `npc.job = controller.job.clone()` 持久化（`rtsim/src/rule/simulate_npcs.rs:349-350`）。
3. 之后每次 `humanoid()` 先看 `ctx.npc.job`：`Job::Hired(tgt, _)` 且目标存在就 `consider.important(hired(*tgt))`（`rtsim/src/rule/npc_ai/mod.rs:1527-1536`）；`hired` 动作每轮 `follow_actor(tgt, 5.0)` → `ctx.controller.do_goto(target, speed_factor)`（`rtsim/src/rule/npc_ai/movement.rs:208-234`）。离屏时 `SimulateNpcs::on_tick` 按 `NpcActivity::Goto` 推进 `actor.wpos`（`rtsim/src/rule/simulate_npcs.rs:147-183`）。
4. 一旦玩家所在区块把该 NPC 加载：`server/src/rtsim/tick.rs:653-670` 把它切成 `SimulationMode::Loaded` 并 emit `CreateNpcEvent`；同一系统把 `npc.controller` 的 `activity/actions` 复制到 `agent.rtsim_controller`（`:699-714`）。在场 `sys::agent` 的 `idle` 节点读取 `NpcActivity::Goto` → `path_toward_target`（`server/agent/src/action_nodes.rs:273-388`，内部 `agent.chaser.chase` + `common/src/path.rs:825-1072` 的体素 A*，带 `is_target_loaded` 标志）→ 写 `controller.inputs.move_dir/move_z` → `phys::Sys` 计算真实碰撞与位置 → 下个 rtsim tick 把 ECS `Pos` 回写 `actor.wpos`（`server/src/rtsim/tick.rs:673-694`）。
5. 终止条件：雇佣到期（`ctx.time > expires`）或 `Sentiment::RIVAL`（`rtsim/src/rule/npc_ai/mod.rs:617-640`）触发 `end_hiring` 并走回对话；若目标消失则 `end_hiring()`（`:1531-1535`）。

另一条**短链（感知→情绪→攻击）**：`OnHealthChange{change<0}` → `SimulateNpcs::on_health_changed` 对 cause 产生 `-0.1` 情绪（`rtsim/src/rule/simulate_npcs.rs:51-68`）→ 若情绪达到 `ENEMY`，下轮 `react_to_events → check_for_enemies` 在 24 格内找到该 actor → `NpcAction::Attack(target)`（`rtsim/src/rule/npc_ai/mod.rs:1479-1491`）→ 在场时由 `handle_rtsim_actions` 转为 `agent.target = Some(Target::new(target, true, …))`（`server/src/sys/agent/behavior_tree/mod.rs:634-645`），离屏时该 `Attack` 仅留在 controller 动作队列（`SimulateNpcs` 注释 `TODO: simulate important NPC actions (like attacking)`，`rtsim/src/rule/simulate_npcs.rs:132-135` 会丢弃非 Loaded 的 actions）。

### 15.5 实体如何存储、索引、查找、销毁？

- **在场（ECS）**：`specs::World` 里的实体由 `Entity` 句柄标识，另外挂 `Uid`（网络同步/world 唯一 ID，`WorldSyncExt::create_entity_synced`，`common/net/src/sync/sync_ext.rs:55-66`）、`IdMaps` 维护 `ActorId ↔ Entity ↔ CharacterId` 映射（`common/src/uid.rs`；`rsim` 侧通过 `id_maps.rtsim_entity(actor_id)` 取 ECS 实体，`rtsim/src/rule/npc_ai/quest.rs:20-24`）。`State::setup_ecs_world` 按同步方向注册 60 余组件（`common/state/src/state.rs:287-383`）。
- **索引**：① `RegionMap`（512×512 方块 region，`REGION_LOG2=9`，实体用 `BitSet`，`entity_to_region: Vec<Vec2<i32>>`）供同步与订阅（`common/src/region.rs:62-115`）；② `CachedSpatialGrid` 供 agent 分离力/邻近查询（`server/agent/src/action_nodes.rs:110-134`）；③ rtsim `actor_grid: Grid<GridCell>`（按 chunk 存 `Vec<ActorId>`）供 `Actors::nearby` 查 3×3 chunk（`rtsim/src/data/actor.rs:577-580,808-834`）；④ `TerrainGrid`（chunk key → `Arc<TerrainChunk>`）供体素与区块查询（`common/state/src/state.rs:566,620-657`）。
- **销毁**：在场实体通过 `delete_entity_recorded` 删除；服务器每 tick 收集"所在 chunk 已卸载且不满足 Anchor 规则"的实体为 `to_delete`，删除前对带 `ActorId` 组件者调用 `hook_rtsim_entity_unload` 把对应 `Actor.mode` 改回 `Simulated`（`server/src/lib.rs:979-1042`）。离屏 NPC 的"销毁"是 `CleanUp` 规则把 `is_present_and_dead()` 且非玩家的 actor 从 `DenseSlotMap` 移除并清理站点人口（`rtsim/src/rule/cleanup.rs:33-45`），同时 `Architect` 已经把它记入死亡队列以补员。`rtsim::data::Data` 的 `Actors` 用 slotmap 代际 key，旧 `ActorId` 在删除后失效——文档提醒"不要假设一个 ID 下一 tick 还存在"（`rtsim/src/lib.rs:79-93`）。

### 15.6 寻路/空间查询怎么做、复杂度与缓存？

- **rtsim 站内寻路**：`path_in_site` 在站点的 `TileGrid` 上以 4 邻接跑 `Astar`，`ASTAR_ITERS=1000`，边代价 `distance * terrain + building`（`rtsim/src/rule/npc_ai/movement.rs:3-73`）；节点状态是 `Vec2<i32>` tile 坐标，启发式是到目标的欧氏距离（可采纳）。
- **rtsim 站间寻路**：`path_between_sites` 在 `Civs` 站点图上 A*，`Astar::new(250, …)`、每段边权重取 `Track.cost`（`rtsim/src/rule/npc_ai/movement.rs:75-130`）；结果存进 `PathData<(Id<Track>, bool), SiteId>{ end, path: VecDeque, repoll }`（`rtsim/src/data/actor.rs:51-62`），`repoll` 表示上次只是 `Exhausted` 未完成，可重算（`rtsim/src/rule/npc_ai/movement.rs:157-176`）。`traverse_points` 混合两级：进入站点时用 tile A* 找出口，站间沿 `Track` 节点走，每段再 `get_nearest_path` 微调世界坐标（`rtsim/src/rule/npc_ai/movement.rs:334-410`）；无路则 `travel_to_point` 直线（`:413-423`）。
- **在场体素寻路**：`common/src/path.rs:825-1072` 的 `find_path` 状态为 `Node{pos, last_dir, last_dir_count}`，邻居 9 方向（前、前上跳、左右等），代价含方向惩罚 `last_dir_count*0.01` 与跳跃惩罚 `2.0*(dz+1).max(0)`（`:875-883`）；预算按 `PathLength` 分档：`max_iters = 500 / 5,000 / 25,000 / 75,000`，每次 `Astar::poll` 只展开 `250 / 400 / 500 / 750` 个节点（`:1035-1069`），用 `PathResult::{Path, Exhausted, Pending, None}` 在帧间续跑。`Astar` 本身用 `BinaryHeap<PathEntry>` + `HashMap<S, NodeEntry>`（`common/src/astar.rs:101-111`），`poll` 在 `iters`/`max_iters`/`max_cost` 约束下可返回 `Pending` 或 `Exhausted`（`:158-264`），`closest_node` 保证即便失败也返回"最接近目标"的路径。
- **缓存**：`agent.chaser` 缓存最近搜索与最多 `MAX_CACHED_STATES=10` 个状态（`common/src/path.rs:513, 606-760`）；`Astar` 在起点变化超过 2 格时重置（`:1029-1034`）；`rtsim` 的 `PathingMemory{ intrasite_path, intersite_path }` 挂在 `Npc` 上（`rtsim/src/data/actor.rs:58-62`）。复杂度上，rtsim 站内 1000×4 邻接为常数上界；站间受站点数上限约束（初始 48 文明 × 若干站点）；体素 A* 为有界 if 图搜索，最坏 O(max_iters · 9)；`nearby()` 仅在 chunk 局部 O(k)（但代码注释承认理论上 O(n²)，半径>32 不保证正确）。

### 15.7 世界如何生成、随机性/种子如何管理？

- 种子入口：`World::generate(seed: u32, opts: WorldOpts, threadpool, report_stage)`（`world/src/lib.rs:133-163`）；`Index::new(seed)`（`world/src/index.rs:67`）持有 `seed/time/Noise/sites/trade/wildlife_spawns/colors/features`（`:18-28`）。`WorldSim::generate` 用 `ChaChaRng::from_seed(seed_expan::rng_state(seed))`（`world/src/sim/mod.rs:775`），然后按**固定顺序**逐噪声 `rng.random()` 播种（`:786` 的注释"Changing order will significantly change WorldGen"）。`DEFAULT_WORLD_MAP="world.map.veloren_0_18_0_0"`、`DEFAULT_WORLD_SEED=130626853`（`:580-586`）用于默认地图。
- 生成内部随机：多数地貌来自确定性噪声；chunk 级装饰里"影响箱子、实体等动态元素"的随机用 `ChaCha8Rng::from_seed(rand::rng().random())`（`world/src/lib.rs:458-459`），也就是说**地形方块确定、动态刷怪每次加载可不一致**；洞穴/岩石/树/散布等层也拿 `&mut dynamic_rng`（`:482-505`）。`SimChunk` 生成是纯函数 `SimChunk::generate(map_size_lg, posi, gen_ctx, gen_cdf)`（`:1694-1697,2548`）。
- rtsim 随机：`Data::generate` 用世界种子派生 `SmallRng`（`rtsim/src/generate/mod.rs:86-90`）生成 16 个阵营、初始 NPC 与飞艇；每个 actor 有 `seed: u32`，名字/外观/作息偏移/错峰由 `RandomPerm::new(seed.wrapping_add(perm))` 派生（`rtsim/src/data/actor.rs:527-544`）；运行期 `NpcAi` 每轮用 `ChaChaRng::from_seed(rand::rng().random())`（`rtsim/src/rule/npc_ai/mod.rs:182`），这是**非确定性**的，因此 rtsim 不能用于客户端预测。
- 客户端/服务器的地形生成：服务器生成 chunk 时用 world 的 `generate_chunk(index, key, rtsim_resources, should_continue, time)`（`world/src/lib.rs:339-347`），客户端只接收服务器 `TerrainChunkUpdate` 并插入本地 `TerrainGrid`（`server/src/sys/terrain.rs:142-145`、`client/src/lib.rs:2427+` 请求缺失区块）。

### 15.8 存档/读档/版本迁移覆盖哪些状态、如何一致？

- **角色微观状态（SQLite）**：`PersistedComponents { body, hardcore, stats, skill_set, inventory, waypoint, pets, active_abilities, map_marker }`（`server/src/persistence/mod.rs:32-42`）；迁移脚本 `server/src/migrations/V1..V71__*.sql` 通过 `refinery::embed_migrations!("./src/migrations")` 在编译期嵌入并在启动时运行（`:46-52,166-181`）；`CharacterUpdater` 在后台按 10 秒调度批处理（`server/src/lib.rs:440-462`），`CharacterLoader` 负责登录加载；播放器数据以 UUID 关联（`V56__character_player_uuid_index.sql`）。
- **rtsim 世界状态（MessagePack）**：`Data` 字段见 §6.1，`CURRENT_VERSION=11`（`rtsim/src/data/mod.rs:37`）；`from_reader` 用 `rmp_serde::decode::from_read` 并校验版本，不等则返回 `ReadError::VersionMismatch(Box<Data>)`；`server/src/rtsim/mod.rs:50-121` 在版本不匹配（且未设 `RTSIM_IGNORE_VERSION`）时告警并重新 `Data::generate`，解析失败则把旧文件重命名为 `*.ron_backup[_N]` 后重建。可迁移性靠"新增字段 `#[serde(default)]`、不改字段语义、不持久化动态字段（`#[serde(skip)]`）"。
- **读档后一致性（`Migrate`，仅在 `OnSetup` 执行）**：按 `world_site.origin == site.wpos` 重新绑定 rtsim site 与 world site，删除孤儿 site，为新增 world site 现场生成 rtsim site（`rtsim/src/rule/migrate.rs:28-71`）；为失去 home 的 NPC 选最近且同阵营、有门房屋的站点作为新家（`:77-119`）；收集所有船长，剔除无法挂靠或超出停靠点的飞艇，并为剩余停靠点补生成（`:146-170`）；注册/分组航线（`:175-187`）；重算 `architect.wanted_population`、`population` 并回放 `deaths`（`:189-201`）。`SyncNpcs::on_setup` 负责建 `actor_grid`、填站点 population、计算 `nearby_sites_by_size`（`rtsim/src/rule/sync_npcs.rs:20-67`）。
- **不需要持久的状态**：`controller/inbox/brain`（每轮重建）、`airship_sim`（依赖 world 的航线）、`actor_grid`、站点 `population`/`world_site`、`Data.tick` 之外的 `TimeOfDay` 会在 tick 中由服务器覆盖（`server/src/rtsim/tick.rs:514-518`）。玩家存在性用 `Character.last_present_at` 与 `Presence` 在 `SyncNpcs::on_tick` 中维护（`rtsim/src/rule/sync_npcs.rs:148-157`）。
- **地形改动（实验性）**：每个被修改的 chunk 存 `Chunk { modified, blocks }`（只存与基线不同的方块），`TerrainPersistence` 用 `HashMap` 管理已加载 chunk、用 `LruMap` 缓存最近卸载 chunk，按 `MAX_BLOCK_CACHE = 64_000_000` 方块限容（`server/src/terrain_persistence.rs:20-31,62-89`）；仅在 `persistent_world` feature 下启用，且启动告警随时可能变更/无迁移（`server/src/lib.rs:403-420`）。
- **世界地图**：`WorldFile::Veloren0_5_0 / Veloren0_7_0` 经 `into_modern()` 链式升级为 `ModernMap`（`world/src/sim/mod.rs:476-668`），生成后若 `fresh` 则写回（`:1425-1434`）。

### 15.9 最大性能瓶颈在哪、作者用什么手段解决（证据）？

- **世界生成（一次性重计算）**：默认 1024×1024 chunk 上的 100 步侵蚀 + 汇流/填洼/成河是最大单点开销（`world/src/sim/mod.rs:890-893,1370-1564`）。手段：`threadpool` + `uniform_noise`/`into_par_iter` 并行（`world/src/sim/erosion.rs:2549-2590`）；只缓存昂贵的 `alt/basement` 供后续启动加载（`world/src/sim/mod.rs:1367-1434`）；为 `veloren-world` 单独设 `profile.no_overflow` 的 `opt-level=3` 并关闭溢出检查（`Cargo.toml:91-110`）；生成阶段通过 `report_stage(WorldSimStage::Erosion{progress, estimate})` 汇报进度与 ETA（`world/src/sim/mod.rs:1344-1365`）。
- **全图 NPC 的 rtsim tick**：默认世界理论上有数万 NPC（`rtsim/src/lib.rs:31-32`）。手段：`SIMULATED_TICK_SKIP=10` + `(seed + tick) % 10` 错峰（`rtsim/src/rule/npc_ai/mod.rs:97,129`）；`par_iter_mut` 并行思考（`:155-187`）；`Architect` 32 tick 一次（`rtsim/src/rule/architect.rs:27,55-58`）；清理/情绪按 30/100 tick 错峰（`rtsim/src/rule/cleanup.rs:5-9`）；资源恢复每 tick 只碰 8192 个 chunk（`rtsim/src/rule/replenish_resources.rs:9-40`）；`SimulateNpcs` 不做碰撞/物理（`rtsim/src/rule/simulate_npcs.rs:147-325`）；`Actors::nearby` 只查 3×3 chunk 网格并在代码中注明"理论 O(n²)"（`rtsim/src/data/actor.rs:811-813`）。代价：`OnTick` 的 handler 全部同步执行（`rtsim/src/lib.rs:305-306`），`check_for_enemies` 每轮扫 24 格内 actor（`rtsim/src/rule/npc_ai/mod.rs:1479-1485` TODO 已自承瓶颈）。
- **区块生成/卸载**：`ChunkGenerator` 将生成放慢作业池并带 `AtomicBool` 取消（`server/src/chunk_generator.rs:40-84`）；慢作业池独立 Rayon 线程、降优先级、按名称限流（`common/src/slowjob.rs:129-159`；`server/src/lib.rs:422-429`）；卸载扫描每 16 tick 只扫 1/16 chunk，并按 X 排序 + `partition_point` 缩小玩家匹配范围（`server/src/sys/terrain.rs:329-381,732-811`）；释放 chunk 交后台 `CHUNK_DROP` 线程（`server/src/sys/terrain.rs:404-409`）。
- **实体同步带宽**：只在有订阅者的 region 内、按距离 24/64/120/200/300/500 分 1/2/3/6/8/16/32 tick 频率发送（`server/src/sys/entity_sync.rs:276-297`）；无客户端时用 `Either` 惰性跳过同步包构造（`:224-244`）；区块远程客户端只发视距内（`server/src/sys/terrain.rs:286-327`）。
- **主 tick 过载策略**：`DeltaTime` 上限 1.0 秒，超出时让游戏时间"滞后"而非跳过物理事件（`common/state/src/state.rs:52-57,873-877`）；客户端 `Clock` 把 `last_game_dt` 限制在 0.2 秒并缓动对齐（`common/src/clock.rs:48-53,165-176`）；`Job<T>::run` 对任何 >500ms 的系统打 warn 并记录到 `SysMetrics`（`common/ecs/src/system.rs:279-293`）；`State::pools` 为主任务线程设置更高线程优先级（`common/state/src/state.rs:145-201`）。
- **经济模拟**：站点并行 `par_iter_mut`（`world/src/site/economy/context.rs:209-215`），`GoodMap` 定长数组 + `lazy_static` 缓存职业表（`world/src/site/economy/mod.rs:234-270`），2000 步 × 全站点只发生在世界生成阶段（`world/src/site/economy/context.rs:37-38,151-171`），不会计入在线 tick。

### 15.10 若要在该项目加"上帝权力/新玩法"，最小侵入扩展点在哪？

1. **管理命令/上帝工具**：`server/src/cmd.rs:134` 的 `do_command` 分发所有聊天命令，已有 `/goto`、`/site`、`/time`、`/spawn`、`/make_block`、`/give_item`、`/kill` 等大量 handler（如 `handle_make_npc` `:916`、`handle_make_block` `:816`、`handle_time` `:1512`）——加新命令只需在此加分支并操作 `Server`/ECS/`RtSim`；也可用 `server/src/events/*` 的 `ServerEvent` 体系走正规事件路径（`server/src/events/mod.rs:55-80`）。
2. **改世界宏观状态**：`RtSim` 暴露 `state()`/`set_should_purge()`（`server/src/rtsim/mod.rs:352-356`），但更干净的做法是写一个新 `Rule` 并 `bind` 到 `OnTick` 或自定义事件（例如 `DepleteResources` 只用了 53 行，`server/src/rtsim/rule/deplete_resources.rs:7-53`），通过 `ctx.state.data_mut()` 改 `actors/sites/nature/factions/reports`。若需要从玩家命令触发，在 `RtSim` 上新增 `hook_*` 或在 `rtsim/src/event.rs` 加事件（参考 `OnTheft/OnDeath`）。
3. **改地形**：`State::set_block(pos, block)` 把改动放进 `BlockChange`（`common/state/src/state.rs:580-582`），随后 `apply_terrain_changes` 统一落盘/触发 `BlockDiff` 回调与 rtsim `OnBlockChange`（`:660-844`；`server/src/lib.rs:858-870`）；批量地形改动可 `state.insert_chunk/remove_chunk`（`:620-657`）或发 `ChunkRequest`（`server/src/sys/terrain.rs:115-130`）。
4. **加实体/物品/建筑**：按 15.3 走数据驱动的 RON/枚举/生成器；生成实体用 `EventBus<CreateNpcEvent>`/`CreateSpecialEntityEvent`（`NpcBuilder`，`common/src/event.rs:55-134`）。
5. **Mod/插件**：`plugin/wit/veloren.wit` + `wasmtime`（`common/state/src/plugin/module.rs:31-66`）；服务器会把插件发给客户端（`plugin/README.md:21-23`），当前只暴露 `load/events/information/actions/animation` 等少量接口，适合做轻量扩展但不适合承载核心玩法。
6. **最小侵入原则**：rtsim 文档要求"规则应可被单独禁用而不使系统崩溃、应带阻尼防止失控"（`rtsim/src/lib.rs:105-118`），新增上帝权力应只通过 `RtSim::hook_*`/新 Rule/`Data` 公开字段切入，而不是修改 `world` 生成结果或绕过 `State::apply_terrain_changes` 直接改 `TerrainGrid`——后者会跳过邻接精灵更新与 rtsim 同步钩子。
