# Agent Note: 专题 12 推荐技术路线：同构建同平台逐字节确定 + 分层快照存档 + 命令回放

Status: implemented

## Problem

《新世界盒》锁定 Rust 引擎无关内核、10 tick/s、1024² 瓦片、400 tick/年、单线程模拟内核与内容数据驱动（`草案 00/02/12/13/14`）。在这套约束下必须回答四个彼此耦合的问题：① 确定性到什么等级、靠哪些规则守住（固定步长、随机流、排序、浮点、并行、活跃块/积分、暂停与倍速）？② 存档存什么、怎么分层（地形基座、权威状态、派生物、进行中状态、LLM 文本、Mod 数据），用什么编码、版本与迁移策略、如何原子写与防坏档？③ 回放与失步诊断用什么格式，怎样与存档/联机/CI 共用同一套状态定义？④ 多人/重连是走锁步还是权威主机镜像？

43 份项目材料给出的反面教训高度集中：全局/未入档随机（KeeperRL、Goblin Camp、DwarfCorp、Gaia Maker、SotE、Sandspiel、ALIEN、Veloren rtsim、Thrive Auto-Evo）、`serde(default)` 与数组下标冒充迁移（Rim-rs）、整对象图 `TypeNameHandling`/裸指针（DwarfCorp、Goblin Camp）、手写序列化写漏（Porcupine `Parameter.ToJson` 只写首键、`JobManager` 不入档）、种子+差分无指纹（Ashfolk 0.6.4 河流事故）、版本不符清空玩家历史（Veloren rtsim）、周期全量快照重载（WBMP）、宿主 `custom_data` 当权威（Zhulu 串档事故）。草案 12 已给出成熟骨架（SplitMix64 无状态流、裁决四元组、三缓冲发布、差量按 ID、命令 epoch、WBSV 19 段、`Assumption` 迁移、`world_hash`、重放命令），但缺段目录/分段哈希、回放文件格式、内容/生成指纹覆盖、迁移夹具与“镜头/活跃块不变性”测试。

## Decision

**首选路线：L1 确定性（同构建、同平台、同种子、同命令序列 → 逐字节相同）+ 自有分层快照存档 + 命令回放；L2 跨平台逐步逼近但不作首版前置；联机 P1 先“单权威主机 + 事件镜像 + 按需快照交接”，锁步留 P2。**

### 1. 确定性规则（硬门禁）

- 逻辑只读 `sim.tick`（10 tick/s、`DT=100ms`）；倍速 = 每帧多跑整数个逻辑刻、每 tick dt 恒定；自动存档/周期/冷却/定时事件全部挂 tick；暂停冻结 tick；`Speed` 命令只改墙钟节奏，不进 `world_hash`（回应 C-02 的三条补丁）。
- 随机统一 `wb_core::rng`：默认无状态 `splitmix64` 派生 `stream(seed, sys, entity, tick, salt)`（与遍历顺序解耦，5 参数、`salt: u64`）；少量连续抽签用有状态 `Rng{s}` 且入档（段 5 根/实体状态）；**`salt` 是固定 `SaltTag` 不是计数器**（无 salt 计数器入档；〔R0:C-02/HASH-01〕）；禁 `thread_rng`/`Math.random`/`SystemTime`/`Instant`、禁 `f32` 随机进裁决、禁模拟内不经查表/自研的 `sin/cos/exp/pow`。
- 排序/遍历显式全序：`OrderKey=(tick, phase, priority, stable_id[, salt])`；顺序敏感集合用 `BTreeMap`/排序 `Vec`；`HashMap::iter` 禁入模拟（lint + `deny`）。
- 并行阶段只读世界、写私有缓冲、按固定分区收集后按唯一键全排序、单写者串行提交；禁共享可变写与并行浮点归约；跨块写用 owner-computes 或双缓冲/归档。
- 活跃块/积分必须满足“镜头无关”：确定性分级 `DetL1/DetL2/DetL3`（旧称 `L1/L2/L3`）；模拟档位 `Loaded/Settled/Periphery/Background`＝`LOD0–LOD3` 由持久模拟状态决定，不得由渲染相机决定；积分/补结是 `(权威状态, last_tick, now_tick, 参数)` 的纯函数且与逐步精算**严格等价**（DA-11：同 tick `world_hash` 相等；误差界只作观测）；**`INTEGRATE` 默认关**（`enabled=false`，〔R0:C-02/SYS-0018〕；§F-14/T-01），未通过 fallback=`DeferredSettlement`；存档持久化每块 `SimMode/last_tick`（段 10 `chunks_state`）；新增测试 D9（全图常热 vs 默认热块+相机移动，同 tick 哈希相同）与 D10（1×/10×/暂停恢复，同 tick 哈希相同）。
- 失败可观测：**`StateHash`（每 50 tick 轻量增量，〔R0:C-03/TYPE-17〕、〔R0:C-02/SYS-0086〕）≠ `world_hash`（全图事实哈希，仅低频点计算；默认每 400 tick 或命令驱动 `HashCadence`；M-08-2；1024² 23.2 ms / 2048² 93.7 ms，save-bench【原型实测·开发机】[原型未迁移]；禁止每 50 tick 全图哈希）**；`world_hash` 覆盖改变世界事实的 `Fact`（排除叙事/派生/诊断类 Fact），懒层按 `C-01/INV-09` 规范化；失配落 `desync` 包（首分歧 tick/phase/part/entity + 双方状态 + 最近 32/64 条同步事件）。

**锚点**：`blueprint:12-确定性存档与重放.md:6-27,61-118,119-155,420-446`；`17-project-alice:src/gamestate/system_state.hpp:890`、`tests/determinism_tests.cpp:12-119`；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`；`06-rim-rs:crates/rimworld_sim/src/rand.rs:64-83`、`src/sim/save.rs:133-152`；`20-powder-toy:src/simulation/Snapshot.cpp:3-45`、`src/client/GameSave.cpp:2689-2695`；`13-widelands:src/logic/game.cc:1027-1032`；`w04-widelands-site:page-61.txt:24-54`。

### 2. 存档分层与格式（`wb_save`）

- **WBSV 容器**：头（magic、`format_major/minor`、flags、`world_id: u128`、`rule_hash`、`content_hash`、`generator_fp`、tick/epoch/seq、`section_count`）+ **段目录 TOC**（`id/version/flags/offset/comp_len/raw_len/section_hash`）+ 各段（zstd 可选）+ 尾 `file_hash`。`meta` 段用 UTF-8 JSON（供菜单/迁移说明/内容缺失清单）。
- **段划分（以 R0 v0.3 C-03/SAVE-00..22、SAVE-FOOTER 为唯一权威，段 0–22）**：0 magic；1 header_toc（含 meta JSON/TOC）；2 world_id；3 rule_hash；4 data_hash；5 clock_rng_root（原段 17 随机根并入、无 salt 计数器）；6 id_highwater；7 roster；8 kin_edges；9 custody_reservations；10 chunks_state；11 jobs_ops（含 `ops` 窗口 W=4096/硬顶 65536）；12 beliefs；13 outbox；14 facts；15 transport；16 world_state（16A 政权/16B 聚落与经济/16C 天气灾害+ScheduledOp/16D 信仰神话/16E 可选规则）；17 mods；18 terrain（18A 热层/18B 暖层/18C 元素层/18D gen_version·gen_t·edit_log·warm_alloc）；19 patches；20 mod_data；21 narrative_log；22 external_inputs；尾 file_hash。`Ledger`/`corpses`/`meals`/`detritus_pool` 按 M-09 **T-03** 入 16B/18B 子区（`Burns` 按 `C-01/W-04` 稀疏入档）；18D 增 `resources`（OreVein）/`gen_meta`（WorldHeader）按 T-12；`BlockPresence` 768 B/chunk（T-02）。只存权威状态，派生（寻路场/空间桶/区域/任务候选/渲染缓存）读档按固定顺序重建且幂等（`fill_unsaved` 测试）；保存前 `forget_unsaved_state`/`flush_pending`，进行中的命令/工单/定时器/outbox/LLM 评语必须入档、读档不重算。
- **编码**：热段紧凑二进制（定长字段序 + 稳定 ID）；`meta`/调试用 JSON；不采用整对象图 `TypeNameHandling` 或裸指针；引用写稳定 `namespace:id` 名称表，读档按名重映射，缺失进哨兵并告警；`content_hash` 覆盖影响模拟的字段值（不只名字）；`generator_fp` 单列。
- **版本与迁移**：`format_major` 变走纯函数链 `migrate_v(n)→v(n+1)`，记录 `Assumption`（缺字段/推定），每个历史 `major` 留金样夹具与迁移后哈希；内容 ID 改名走独立数据迁移表（RON）；更高版本存档**拒绝并保留原档**；结构/哈希校验严格，反序列化层禁 `serde(default)` 兜底。
- **原子写**：`save.tmp → fsync → rename`、`.bak.1/.bak.2` 三代轮转、剩余磁盘检查、失败/损坏复制到 `quarantine/`，当前世界与原档不被覆盖；外部存档读取做路径包含判定、stat-before-open、大小上限、撕裂读检测。
- **P0 全量、P2 增量**：`DirtySet`（地形块位图 + 实体稳定 ID 集 + 事件游标）与 `Manifest` 链只在全量保存超预算时启用；基准校验（`world_id/seq/tick/rules/content/generator`）全等才走增量，每 N 次自动保存强制全量。

**锚点**：`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158,164-242,326-351`、`ZhuluSaveSchema.cs:25-132`；`12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88,604-676`、`annotations/.../EntityIO.java:47-123`；`08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`；`01-ashfolk:src/simulation/saved-world.ts:204-224,335-344`、`src/generation/generation-fingerprint.ts:45-111`；`18-cataclysm-dda:src/savegame.cpp:84-160`、`src/savegame_json.cpp:721,2180-2218`；`14-space-station-14:RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:43,102`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104`；反例：`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:28-124`、`16-veloren:rtsim/src/data/mod.rs:37`、`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`。

### 3. 回放与联机

- **NWRP v1**：头（build/content/rule/gen 哈希 + 10 tick/s + 初始快照）+ 记录（`tick/seq/kind`：Cmd / StateHash / Speed / Pause / End）+ 可选关键帧；回放=从同一初始快照重放命令，每 50 tick 校验轻量 `StateHash`、在检查点比对全图 `world_hash`（默认 400 tick 或命令驱动 `HashCadence`，M-08-2）；`--replay --verify --diff` 失败输出首分歧 tick/phase/part/entity 并落 desync 包。回放记录所有外部输入（神力/笔刷/建造/倍速/暂停/读档）；AI/天气由种子派生；LLM 输出录裁决后命令与 `ExternalInput`（段 22），`Narrative` 文本进段 21 但不入 `world_hash`（D-12-06）。
- **联机分阶段**：P0 单机确定性核心 + 回放；P1 若多人进主线，采用“单权威主机跑唯一模拟 + 事件镜像 + 分档差分/轮转 + 30 秒对账 + 按需快照交接四件套（SnapshotMark/缓冲/重放/Epoch）+ Follower 全写入口拦截 + 主机迁移协议”，不做周期全量快照；P2 仅在 `DetL2` 跨平台哈希通过且内容可锁定时才评估锁步，且须全过〔R0:C-03/NET-01〕门控（同 `build_hash`+同平台/架构或 `DetL2`、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`Authority` 可切换、`D` 1–4 默认 2、按档快照 2/8/32/64 MiB 与超时 30/30/90/180 s）。

**锚点**：`13-widelands:src/logic/replay.cc:53-56,201-268`、`src/logic/game.cc:147-182,976-1015`；`17-project-alice:src/gamestate/commands.cpp:6120-6165`、`src/network/network.cpp:1583`；`34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-279`、`src/Client/Mirror/MirrorManager.cs:159,1871-1893,2657-2801`、`GameHooks.cs:680-702`；`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`；`14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`、`RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29`。

### 4. 测试门禁（提交级与夜间）

提交级：RNG 测试向量（SplitMix64 seed=0 前 6 输出）；threads 1/8、batch 1/2/5、stepwise、意图逆序、槽位交换、存读续跑、篡改/截断/高版本注入、短动作保留（D1–D8）+ D9/D10；`roundtrip_current`、`save_from_mid_action`、`migrate_fixtures_vN`（先建 v1 夹具与框架）、`replay_verify`。夜间：十年历史夹具、100× 长跑、跨平台哈希对比（L2 预研）。所有测试走 `wb_headless`，与 `cargo fmt/clippy/test` 同流水线（`草案 14`）。

**适用边界**：本决策适用于《新世界盒》512²–2048²、单机为主、要求存档/回放/可调试/可挂 Mod 的世界模拟；不承诺跨平台逐字节（L2 另立项目）；不适用于“百万级 GPU 粒子/纯视觉流体”（GPU 只做视觉层，不是权威状态）；多人若确定不做，P1 联机部分只保留接口与回放复用。

## Alternatives considered

**备选 1：全量文本 JSON 存档（Rim-rs / CDDA 风，`serde_json`/`serde(default)` + 缺字段默认）。**
最强论据：实现最快、可读可 diff、调试与 Mod 生态成本最低；Rim-rs 的 `serde_json` + `forget_unsaved_state` 已证明“权威状态 + 重建派生 + 指纹”的最小组合能跑起来（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:40-152,199-253`）；CDDA 的 JSON + 版本分支 + `report_unvisited` 支撑了十年以上的社区数据演进。否定理由：① 1024² + 2000 具名 + 20k 抽象 + 全量事件的 JSON 体积/解析时间与 8 MiB 预算冲突 `[推断]`，且哈希/规范化序列化更易受浮点文本表示与字段顺序影响；② 文本层极易滑向 `serde(default)` 冒充迁移（Rim-rs 已是反例，且 `DefId` 存下标、指纹只含名字）；③ 本作要求 10 tick/s 下低延迟自动存档与分段校验；④ 保留方案是“`meta`/调试导出用 JSON，热段用二进制”。

**备选 2：种子 + 稀疏差分存档（Ashfolk 风：只存种子/参数与相对生成结果的差量）。**
最强论据：存档体积最小、自动保存快、天然鼓励“世界可复现”；Ashfolk 用 32 位 `generationFingerprint` + `LandChangedDialog` 把风险变为可见产品提示（`01-ashfolk:src/generation/generation-fingerprint.ts:45-111`、`src/simulation/saved-world.ts:335-344`）；`02-gaia-maker` 的“只存 `Planet`、`Sim` 重建”在 128×64 网格上工作良好。否定理由：① 世界生成器必然持续迭代，0.6.4 河流改动已让 Ashfolk 旧档编辑贴到新河道（`docs/plan.md:80-101`），作者在计划里承认“压缩存基础层”才是长期解（`plan.md:100-101`）；② 本作地形要承载文明/所有权/历史，旧档错位的代价远高于小岛沙盒；③ 本作已定 1024² 全量地形可用分块 RLE 压入预算；故裁决为“全量压缩基础层为主，差分仅作 P2 超大图选项且必须带指纹与基座回退”。

**备选 3：放弃确定性，全面服务端权威/状态同步（Mindustry / Veloren / WBMP 风）。**
最强论据：不必背“所有整数化、禁 HashMap、并行归约”的约束，实现自由度大；Mindustry 源码直接承认同步种子无法保证一致并改用 66ms 上报 + 服务端校验 + ≤800B 快照 + 字段插值（`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`）；Veloren 的 rtsim 每 tick 用 `rand::rng()`，仍是服务器权威 + 状态同步；WBMP 证明闭源游戏也能用“King 权威 + 事件镜像 + 按需快照交接”实现多人（`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2657-2801`）。否定理由：① 本作的核心卖点是“可追溯、可回放、可调试、可验证的模拟”，没有确定性就无法做同构回放、双实例回归、CI 哈希门禁与“查一生”的可靠复盘；② 状态同步会迫使每个系统都写事件钩子/差分/对账（WBMP 2847 行 MirrorManager + 978 行 GameHooks 的复杂度）；③ 首版单机为主，确定性核心本身收益最大；故只把“权威主机镜像”作为 P1 联机路线，且回放格式仍保留。

**备选 4：全定点/自研数学的跨平台 L2 作为首版目标（Project Alice 风）。**
最强论据：一次做到跨平台逐字节一致，联机可上锁步、回放可跨平台分享；Alice 自研 `sqrt/acos/sin/cos` 并用误差界测试（`17-project-alice:tests/determinism_tests.cpp:77-91`），Ashfolk 也把自写数学列为联机前置。否定理由：① 成本高（所有超越函数、除法、浮点求和都要替换或查表，且会拖慢核心开发）；② 单机存档/回放/调试/同平台云回放只需 L1，跨平台共享可先告警；③ Alice 同时用固定阶段、无状态随机、日/月/年调度，L2 是它的“多人产品需求”而非通用前提；故采纳“L1 硬门禁 + L2 方向性设计（裁决整数化、超越函数查表/钉版、build_hash 告警）”，把 L2 设为 Should 项。

**备选 5：固定段序 19 段的原草案容器（无 TOC、无分段哈希、全文 blake3）。**
最强论据：实现最简单、布局确定、与草案 12 现有表格一一对应，读取只需顺序解析；Widelands 的 packet 顺序与 CDDA 的固定头部也证明其可行性。否定理由：① 加段/改段只能靠版本分支（Widelands 各 packet 版本各自为政、Mindustry 的 legacy if 链）；② 无法懒读冷段、无法并行校验、单字节篡改需全读；③ 不支持 Mod 命名空间子段与 `assumption`/迁移状态的自然扩展；故改为“TOC + 每段 version/hash + 兼容旧固定序的段 ID 排序”。

## Consequences

- **收益**：① 单机存档、读档继续、回放、调试与 CI 共用同一套状态定义与哈希，出现分叉可定位到 tick/phase/实体；② 存档对生成器/内容迭代有版本与指纹保护，不会静默坏档；③ 回放日志小（命令级）且可验证；④ 联机 P1 有清晰低成本路线不必先背锁步；⑤ 迁移/测试夹具让旧档寿命可控。
- **代价与已知上限**：① 约束容器/并行/随机写法，早期团队需要适应 lint 与“无状态随机键”；② 每段哈希/TOC 比草案原布局多几十字节×段与一次全文哈希；③ 全图 `world_hash` 实测 23.2 ms@1024²/93.7 ms@2048²（save-bench，[原型未迁移]），只能低频（默认 400 tick/命令/存档/检查点）；每 50 tick 的轻量 `StateHash` 须留在 `STG-8` 0.15 ms 内否则降频/分块；④ 长程/双实例测试耗时（小时级夜间）；⑤ `DetL1` 不保证跨平台逐字节，跨平台回放/锁步需 `DetL2` 另付成本；⑥ 活跃块/积分的严格等价（DA-11）未验证前 `INTEGRATE` 默认关、fallback=`DeferredSettlement`（T-01）；⑦ 增量存档/关键帧/联机镜像均为后续 Should，P0 未覆盖。
- **重访信号**：① 若 `wb_save` 全量存档实测超过 8 MiB 或保存 >150 ms，启动 S1/S2（增量+滚动全量）；② 若跨平台联机/跨平台回放成为产品需求，启动 S6（L2 整数化/查表/定点）并复评锁步；③ 若活跃块积分与逐步精算 D9 测试不等价，改为“按预算分帧、每 tick 同函数”的延迟结算；④ 若决定不做多人，P1 联机项冻结但保留 NWRP 回放；⑤ 若内容 schema 定型后 `content_hash` 误报/漏报，先修规范序列化再谈迁移；⑥ 若引入 LLM 影响规则状态，必须把其输出作为带 `narrative_hash` 的命令记录进回放，否则回放--verify 将分叉。
