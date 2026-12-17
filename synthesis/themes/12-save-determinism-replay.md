# 专题 12：存档、序列化、确定性与回放

> 专题定位：把“确定性—存档—回放—失步诊断—联机恢复”收成《新世界盒》可机器验证的一条实现主线：定确定性等级与随机/排序/浮点/并行规则，定存档分层、版本迁移与测试，定回放/失步取证格式，并逐条校核《草案 12-确定性存档与重放》与 43 份项目材料的证据。

核心相关项目：13-widelands、17-project-alice、20-powder-toy、12-mindustry、18-cataclysm-dda、06-rim-rs、01-ashfolk、07-keeperrl、08-dwarfcorp、16-veloren、14-space-station-14、33-zhulu-rebuild、34-worldbox-multiplayer、19-citybound、02-gaia-maker、03-worlds、23-thrive、24-alien、25-fantasy-map-generator、26-worldengine、27-neighborly、30-worldbox-llm、09-goblin-camp、10-project-porcupine、11-porcupine-fork、04-songs-of-foss、21-sandspiel、35-dfhack、36-df-structures、32-worldbox-mcp、15-ss14-docs、05-stella-dei、22-sands-of-rust、w04-widelands-site | 置信度：高（通读 43 份 `SUMMARY.md`，回查 30+ 份 `REPORT.md` 的存档/确定性/网络章节、5 份 `DEEP_DIVE_*.md` 与 12 篇相关 Agent Note；直接回读 `repos/` 核验 60 余条源码锚点；未运行任何被调研项目）

## 一句话结论

首版锁定 **“同构建、同平台、同种子、同命令序列 → 逐字节相同”**：10 tick/s 固定步长 + 无状态 SplitMix64 随机流 + 唯一裁决键 + 单写者串行提交；存档用 **版本头 + 段目录 + 分段 blake3 + zstd 的自有容器**（权威分区全量、派生物重建、原子写 + 3 代备份），迁移走纯函数链 + 旧档金样；回放用 **初始快照 + 带 tick/seq 的命令日志 + 周期 StateHash**；跨平台/锁步联机留作 L2 增量，不作为首版前置。

## 执行摘要（≤600 字）

43 份材料在确定性上高度一致：可回放/可联机的模拟无一例外满足 **固定步长 + 显式随机源 + 显式全序裁决 + 确定性时间轴**（Widelands、Project Alice、Powder Toy、Worlds、Rim-rs）；反例（Mindustry、Veloren rtsim、Thrive Auto-Evo、DwarfCorp、SotE、Sandspiel）全部倒在“变步长 + 全局随机不入档 + 容器顺序”。存档上共识是 **版本号 + 显式迁移 + 内容/生成指纹 + 原子写 + 多代备份 + 读档重建派生**；最大工程亮点是 Mindustry 的构建期 revision 自动迁移、Alice 的双实例逐 tick 校验和矩阵、Zhulu 的快照即权威与严格存档、Ashfolk 的生成指纹诚实告知。

最大分歧有三：**存档形态**（种子+差分 vs 全量快照，G12）、**多人/回放路线**（锁步 vs 服务端权威/权威主机镜像，G03）、**确定性边界**（同构建同平台 L1 vs 全定点跨平台 L2）。裁决：地形基础层用全量压缩 RLE（种子+差分仅作带指纹守卫的可选压缩）；玩法/实体/历史层一律全量权威分区并带迁移链；首版确定性取 L1，整数裁决、浮点只做表现，L2 通过查表/自研数学逐步逼近；联机首版用“单权威主机 + 事件镜像 + 按需快照交接”（34 模式），锁步 P2 再议。

对《新世界盒》首要行动：落 `wb_core::rng` 无状态流与固定步时钟；给 `wb_save` 增加段目录、分段哈希、内容指纹字段与迁移夹具；补 `--replay --verify` 格式与失步 dump；补“镜头/活跃块切换不改变哈希”的 D9 不变量；把 `serde(default)` 与 `HashMap` 迭代列入禁令。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 13-widelands | 确定性锁步、SyncEntry 同步流、`.wry` 回放、包级版本、Lua 持久化 | 强 | `13-widelands:src/logic/game.cc:1027-1032`；`13-widelands:src/logic/replay.cc:53-56,201-268` | `logic_rand()` 写同步流并进 MD5；回放=内嵌存档+命令+RNG 状态+200ms MD5；各包自带版本、无统一迁移器 |
| 17-project-alice | DataContainer 标签、三套校验和、双实例确定性矩阵、无状态随机、OOS | 强 | `17-project-alice:src/gamestate/system_state.cpp:5592-5627`；`17-project-alice:tests/determinism_tests.cpp:95-119` | 字段 tag 决定存/校验；每 tick 双实例 checksum、失配写 OOS；1826 天存读等价；自研 sin/cos 等数学函数 |
| 20-powder-toy | 快照+差分、快照哈希、OPS1 容器、RNG 入档 | 强 | `20-powder-toy:src/simulation/Snapshot.cpp:3-45`；`20-powder-toy:src/client/GameSave.cpp:466-606` | Snapshot 含 `RngState/FrameCount` 并做 FNV-1a 哈希；OPS1 头 12B+bzip2 BSON；元素 ID 靠 `paletteLookup` 重映射 |
| 12-mindustry | 7 区段存档、revision JSON 自动迁移、内容名重映射、放弃锁步 | 强 | `12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88,604-676`；`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123` | 构建期生成字段级 revision 表；按名重映射内容；源码自认同步种子不能保证一致；无回放 |
| 18-cataclysm-dda | `savegame_version=40`+读分支、ID 迁移表、严格字段审计、无回放 | 强 | `18-cataclysm-dda:src/savegame.cpp:84-160`；`18-cataclysm-dda:src/savegame_json.cpp:721-721,2180-2218` | 三条迁移路径（版本分支/`MIGRATION`/遗留桩）有效但长期不删；RNG 状态与输入回放未发现 `[推断]` |
| 06-rim-rs | 权威状态存档、`defs_fingerprint`、`forget_unsaved_state`、差分 trace | 强 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:40-124,133-152`；`06-rim-rs:crates/rimworld_sim/src/rand.rs:64-83` | 只存权威状态、读档重建派生；`serde(default)` 非迁移；`DefId` 存下标、指纹只含名字是反例 |
| 01-ashfolk | 种子+稀疏差分+生成指纹、名称表、保存状态机 | 强 | `01-ashfolk:src/simulation/saved-world.ts:204-224,335-344`；`01-ashfolk:src/generation/generation-fingerprint.ts:45-111` | 指纹不符弹 `LandChangedDialog`；0.6.4 河流改动曾让旧档错位；确定性仅同 V8 |
| 07-keeperrl | gzip+cereal、主版本窗口、`serialize()` 内分支、构建期 `check_serial` | 强 | `07-keeperrl:main_loop.cpp:96-98`；`07-keeperrl:game.cpp:52-68` | 同百位版本兼容；读档后重建扇区/FOV/TaskMap；全局 `Random` 按时间播种且不入档 |
| 08-dwarfcorp | 目录化存档、`ChunkFile` 名称重映射、`TypeNameHandling.Auto` | 强 | `08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`；`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71` | 名称重映射正例；`$type` 绑定 Mod 程序集；`WorldTime` 用 `.Milliseconds`、全局随机→不可确定性 |
| 16-veloren | 分层存档（SQLite 71 迁移/MessagePack/版本化 bincode）、`CURRENT_VERSION` 硬清、Migrate 对账 | 强 | `16-veloren:rtsim/src/data/mod.rs:37`；`16-veloren:rtsim/src/rule/migrate.rs:21-205` | 玩家数据用迁移、离屏 rtsim 版本不符直接清空；读档后按新世界对账；rtsim 随机非确定 |
| 14-space-station-14 | 原型差异存档、`migration.yml`、回放=网络消息、预测/回滚、PVS 预算 | 强 | `14-space-station-14:RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:38-43,102`；`14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704` | `MapFormatVersion=7`；`PrototypeCache` 只写与原型差异；回放录制消息流而非确定性重算 |
| 33-zhulu-rebuild | 快照 v5 权威、分区注册表、严格存档、原子写/3 代备份、`world_id`、确定性骰 | 强 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158,164-242`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56` | 快照是权威、`custom_data` 只存 `zlr_world_id`；任一分区失败即阻断宿主存档；LLM 评语入快照不重算 |
| 34-worldbox-multiplayer | 权威主机镜像、三层同步、快照切换四件套、Epoch 门控 | 强 | `34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-279`；`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2657-2801` | `SnapshotMark`+缓冲+加载后重放+Epoch；明确不做周期全量快照；不是确定性帧同步 |
| 19-citybound | mmap 持久化 ActorSystem、内容哈希 ID、`KnownState`、随机隐患 | 中 | `19-citybound:cb_server/main.rs:51-107`；`19-citybound:cb_planning/src/lib.rs:632-643` | 内容寻址原型 ID 可作存档 diff/回放底座；`thread_rng` 破坏跨会话内容 ID |
| 02-gaia-maker | `Planet` 即存档、`Sim` 派生重建、rmp+zstd、无迁移/RNG 不入档 | 中 | `02-gaia-maker:src/saveload.rs:57-189`；`02-gaia-maker:src/planet/sim.rs:97` | 权威/派生分离正例；`FixedUpdate` 用 `Time<Real>` 自门控、`Sim.rng` 不存档 |
| 03-worlds | 局部确定性 RNG、`Synchronize/FinalizeLoad`、地形稀疏差分、`SaveLoadTest` | 强 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`；`03-worlds:Assets/Scripts/WorldEngine/World.cs:618-723` | `hash(seed,格,日期,offset)` 与遍历顺序无关；存档无显式版本字段；有无头存读回归 |
| 23-thrive | `.tar.gz` 存档、`IArchivable` 逐类版本、实体引用重映射、`SaveUpgrader` | 中 | `23-thrive:src/saving/serializers/EntityWorldSerializers.cs:27-120`；`23-thrive:doc/saving_system.md:16-160` | ECS 存档按 `(Id,WorldId,Version)` 映射新旧实体；Auto-Evo 明确不确定 |
| 24-alien | Desc/TO 分层、`.sim` zstd+cereal、主版本闸门、稳定 u64 ID | 中 | `24-alien:source/Persister/Interface/SerializerService.cpp:1928-1970`；`24-alien:source/Base/VersionParserService.cpp:67-81` | 主版本 <5 直接拒绝；字段号序列化+默认值省略；随机来自主机 `rand()` 不可复现 |
| 25-fantasy-map-generator | 行式 `.map` 格式、`auto-update` 版本分诊、options 三分域 | 中 | `25-fantasy-map-generator:src/services/io/save.ts:72-221`；`25-fantasy-map-generator:src/services/io/auto-update.ts:131-176` | 迁移只在旧版加载时执行一次；全局 `Math.random = Alea(seed)` 使新增随机调用即改变全图 |
| 26-worldengine | protobuf+tag/version、`GenerationData` 不全、冻结子种子表 | 中 | `26-worldengine:worldengine/generation.py:218-233`；`26-worldengine:worldengine/world.py:220` | 100 个子种子冻结；版本只写不读；气候参数未持久化；RNG 序列锁定测试 |
| 04-songs-of-foss | bitser 二进制对象图、协程分帧、无版本/RNG、`align_rng` | 中 | `04-songs-of-foss:sote/engine/bitser.lua:396-440` | 整世界对象图存档但缺版本与 RNG 状态；`align_rng` 独立子流对齐参考实现可借鉴 |
| 21-sandspiel | 4B Cell/PNG 存档、md5 内容寻址、Fork、不存 rng/风 | 中 | `21-sandspiel:crate/src/lib.rs:28-36`；`21-sandspiel:functions/src/index.ts:138-139` | 内容寻址分享/Fork 标杆；存档缺种子/风/写戳回绕是反例 |
| 09-goblin-camp | Boost 二进制+魔数+逐类版本、读档重连裸指针 | 中 | `09-goblin-camp:Source/Config/Serialization.cpp:45-97` | 头部骨架可抄；对象图指针与时间播种随机不可抄 |
| 10-project-porcupine / 11-porcupine-fork | JSON `.sav`、`Parameter.ToJson` 首键缺陷、未存 `JobManager`、随机源混用 | 中 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`；`11-porcupine-fork:Assets/Scripts/Models/Area/World.cs:350-371` | 缺存档往返测试的实锤；进行中任务丢失；`UnityEngine.Random.state` 与 `System.Random` 混用 |
| 27-neighborly | 只导出不读档、全局 `random.seed(seed)`、dict 序依赖 | 中 | `27-neighborly:src/neighborly/simulation.py:516-546` | 导出 ≠ 存档；无读档/迁移/不变量巡检是反例 |
| 30-worldbox-llm | 无持久化、无 `schemaVersion`、刷新归零 | 弱 | `30-worldbox-llm:SUMMARY.md:1-45` | 反面教材：无版本、无事件日志、无 tick 编号 |
| 05-stella-dei | `saves/abc` 6 组 f32、无读档、无版本、并行写读竞争 | 弱 | `05-stella-dei:src/states/play.zig:1073-1137` | 存档必须测往返与并发；`.Milliseconds` 式时间切片的同类风险 |
| 35-dfhack / 36-df-structures | 旁路 JSON 无版本；`loadversion`+`save_version`、CI 尺寸 diff | 中 | `35-dfhack:library/modules/Persistence.cpp:202`；`36-df-structures:df.world.xml:686` | 旁路数据也必须有 schema 版本；结构布局变更必须版本迁移 |
| 32-worldbox-mcp | 存档文件安全接口（路径包含、大小上限、撕裂读） | 中 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104` | 读外部/上传存档要防路径穿越、超大文件与撕裂读 |
| 15-ss14-docs | 时间戳循环+暂停偏移、预测随机 `NetEntity+tick`、可种子随机选择器 | 中 | `15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-507` | `NextUpdate += Interval` 保精度；预测随机不得用于重大随机 |
| 22-sands-of-rust | GPU 纹理状态、无回读/存档 | 弱 | `22-sands-of-rust:shaders/compute.frag:46-122` | GPU 层不是耐久权威状态；CPU 权威层必须另有存档 |
| w04-widelands-site | 确定性三要素、禁用指针序、syncstream 校验 | 中 | `w04-widelands-site:page-61.txt:24-54` | 官方设计文档把“种子 RNG + 初始条件 + 命令队列 + 禁用地址序容器”写成红线 |
| 《草案 12》 | 随机流、裁决键、存档 19 段、迁移 `Assumption`、`world_hash`、重放命令 | 参考 | `草案:12-确定性存档与重放.md:61-118,256-309,355-382,420-446` | 骨架成熟；本专题补齐段目录/分段哈希、回放文件格式、内容指纹、迁移夹具与镜头不变性 |

## 共识与最佳实践

> 每条格式：**结论** — 机制/做法 — 代表项目与锚点 — 为什么 — 代价 — 适用条件。术语按 `TERMINOLOGY_GLOSSARY.md`（统一词首次括注原名）。

### C12-01 确定性是约束集，不是开关

- **结论**：可回放/可验证的模拟必须同时满足“固定步长逻辑刻 + 显式随机源 + 显式全序裁决 + 稳定 ID + 单写者提交 + 禁墙钟/禁容器哈希序”；缺一项就会出现“看起来能用、偶尔分叉”。
- **机制**：Widelands 官网把确定性写成三要素——种子 RNG、初始条件、进入 `Cmd_Queue` 的命令序列，并额外禁用 `std::set<Foo*>` 等地址序容器（`w04-widelands-site:page-61.txt:24-54`）；源码里 `Game::logic_rand()` 每次写同步流 `kRandom`（`13-widelands:src/logic/game.cc:1027-1032`），命令类型表顶部写“DO NOT CHANGE THE ORDER”（`13-widelands:src/commands/queue_cmd_ids.h:39-124`）。Project Alice 把“单线程固定阶段表 + 无状态 PRNG 键 + 字段 tag 校验和”做成测试矩阵（`17-project-alice:src/gamestate/system_state.cpp:4937-5570`、`tests/determinism_tests.cpp:95-119`）。Rim-rs 从源码反推的约束包括“单一逻辑线程、顺序敏感容器全用 `BTreeMap`、随机源唯一、平局顺序复刻、`f64` 宽算再收窄”（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:40-124` 上下文与 §7.2）。
- **为什么**：确定性问题的根源不是“随机数不够随机”，而是**结果依赖了隐式顺序**——容器遍历、并行归约、调度时刻、随机消耗次数。项目群所有反例（DwarfCorp 的 Dictionary 同分裁决、05-stella-dei 并行写竞争、21-sandspiel 用 `Math.random()`）都是这一类。
- **代价**：约束容器与并行写法（不能随手 `par_iter().map().sum()`、不能随手 `HashMap` 迭代）；迭代期较长；需要 lint 与测试守住。
- **适用条件**：所有需要回放、存档后继续一致、联机验证、无头回归的模块；纯表现层（插值、粒子视觉）可不适用。

### C12-02 随机数首选“按用途/位置派生的无状态流”，有状态流必须完整入档

- **结论**：优先 `hash(seed, system, entity, tick, salt)` 的无状态派生（与遍历顺序解耦）；确有“连续抽取”语义的地方用显式有状态 PRNG，并把 `(seed, counter, stack)` 全部写入存档。
- **机制**：Project Alice 用 `game_seed` + 无状态 `rng::get_random(state, key)`，并在 `determinism_tests.cpp:12-28` 锁定同键同值（`17-project-alice:src/gamestate/system_state.hpp:890`）；`03-worlds` 用 `hash(Seed, 格坐标, 日期, RngOffsets)`，使结果与迭代顺序无关（`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`）；`33-zhulu-rebuild` 的 `DeterministicRandom.Roll01` 用 FNV-1a+年份+盐+24 位定点数，专门防“SL 重掷”（`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`）。有状态一侧：`20-powder-toy` 的 `Snapshot`/`GameSave` 保存 `RngState` 与 `frameCount`（`20-powder-toy:src/client/GameSave.cpp:2689-2695`、`src/simulation/Snapshot.cpp:3-45`）；`06-rim-rs` 的 `Rand::push_state_seeded(hash(...))` 为独立子流保存栈并在用后 `pop_state`（`06-rim-rs:crates/rimworld_sim/src/rand.rs:64-83`）；`01-ashfolk` 把 xoroshiro 状态数组 `random` 放进快照。
- **为什么**：无状态键天然抗“遍历顺序改变 → 随机消耗次数改变”这一经典分叉（Widelands 与 Rim-rs 都为此踩过坑）；有状态 PRNG 只适合“抽牌堆/连续随机序列”这种本来就依赖顺序的语义。
- **代价**：每个调用点都要选稳定键与盐，键设计错会降低随机性（如实体 ID 复用时）；盐计数器要入档（草案 12 段 17）；每调用哈希比状态 PRNG 慢约一个数量级（可接受：10 tick/s、2000 个体）。
- **适用条件**：默认全部玩法随机；仅在“逐位复刻某参考实现（如 Rim-rs 复刻 RimWorld 的 RNG 抽签次数）”时退回全局流 + 精确消耗顺序。

### C12-03 排序/遍历必须显式全序，tie-break 用稳定 ID

- **结论**：凡是影响世界状态的选择（同优先级任务、同分胜负、同刻事件、经济配对），必须有唯一比较键；禁止依赖 `HashMap` 迭代序、指针地址、不稳定排序在等值上的实现细节。
- **机制**：Widelands 的经济配对在优先队列外再加单调 `pairid`，源码注释直言“没有 tie-break 时不同平台 `priority_queue` 对等值元素顺序可能不同而 desync”（`13-widelands:src/economy/economy.cc:856-878`）；`08-dwarfcorp` 的 `TaskManager.GetBestTask` 受 `Dictionary/HashSet` 遍历序影响同分结果（报告 §9.1）；`06-rim-rs` 用 `BTreeMap` 承载全部顺序敏感表、并把 4 叉堆 A* 的 sift 与 `.NET` 内省排序逐条复刻；`03-worlds` 的 `NeighborGroups` 按 `Direction.North→Northwest` 固定顺序枚举（报告 §9.2）。
- **为什么**：同一逻辑在不同机器/不同插入顺序/不同 hash seed 下会选到不同实体，分叉从一次平局开始指数放大。
- **代价**：每个排序元素多一个 `u64` 或复合键；`BTreeMap` 查找比 `HashMap` 稍慢；需要 lint 禁用 `HashMap::iter` 进入模拟。
- **适用条件**：所有模拟内选择；仅用于“按 key 查表”的 `HashMap` 可以保留（Rim-rs 即如此）。

### C12-04 存档只存权威状态；派生数据读档重建，且重建幂等

- **结论**：寻路场、空间索引、区域/房间、任务候选、渲染缓存、统计缓存一律不进档；读档按固定顺序重建，并且“重建前后状态哈希不变”要成为测试。
- **机制**：Rim-rs 的 `SaveGame` 只列权威字段，加载后重建 `path_grid/regions/job_defs/update_resource_counts`（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:199-253`），并用 `forget_unsaved_state` 在保存前清掉临时缓存，使“运行中继续 == 读档继续”（`save.rs:133-152`）；`02-gaia-maker` 只存 `Planet`，`Sim` 读档时由 `Tile.temp/vapor` 回填（`02-gaia-maker:src/saveload.rs:57-189`）；KeeperRL 在读档后强制 `getSectors(WALK)`、重建 `FieldOfView` 与 `TaskMap` 索引（`07-keeperrl:game.cpp:52-68` 上下文 §9.2）；Project Alice 有专门的 `fill_unsaved_data` 幂等测试，每 tick 断言重建前后 `get_save_checksum()` 不变（`17-project-alice:tests/determinism_tests.cpp:240-276`）；SS14 用 `[UnsavedComponent]`/`BeforeSerializationEvent` 显式声明不存。
- **为什么**：派生数据体积大、易过期、可由权威状态重算；把派生写进档会让“同一世界两种写法”产生两份真相，读档后漂移；但重建顺序若与运行时不一致，同样会丢状态。
- **代价**：重建顺序成为必须维护的清单（新系统忘了加就静默丢派生）；冷启动变慢；`fill_unsaved` 需幂等。
- **适用条件**：所有含索引/缓存的模拟；唯一例外是“重建代价极高且可由权威数据校验和覆盖”的冷数据（如地形基座可存压缩副本，见 C12-05）。

### C12-05 存档必须带版本号、显式迁移链、内容/生成指纹、原子写与多代备份

- **结论**：`版本头 + 读旧写新 + 拒绝更高版本 + 迁移链 + 内容/生成指纹 + 原子写 + 备份 + 坏档隔离` 是发布后最低配置；`serde(default)`、缺字段静默取默认不是迁移。
- **机制**：Mindustry 把字段迁移做成**构建期自动产物**：`revisions/<Entity>/<n>.json` 保存历史字段表，注解处理器发现字段集合变了就写新的 `n.json`，读档按 `short REV` 分派、未知 revision 抛错（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123`）；CDDA 用 `savegame_version=40` + `savegame_loading_version` 分支 + 物品 `MIGRATION` 表 + `oter_omt_obsolete` 兜底（`18-cataclysm-dda:src/savegame.cpp:84-160`、`src/item_factory.cpp:4694`）；Zhulu 的快照 v5 用注册表 25 个分区、`StrictSave` 失败阻断宿主存档、`.tmp → File.Replace`、`.bak.1/.bak.2`、gzip 魔数识别、读档回退链（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158,164-242,326-351`）；Ashfolk 在生成器改动导致旧档错位后补上 32 位 `generationFingerprint` 与玩家知情弹窗（`01-ashfolk:src/simulation/saved-world.ts:335-344`、`src/generation/generation-fingerprint.ts:45-111`）。反例：Rim-rs `SAVE_VERSION=1` 直接拒绝且指纹只含 `defName`（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:28,92-124`）；Veloren `CURRENT_VERSION=11` 不符即清空 rtsim（`16-veloren:rtsim/src/data/mod.rs:37`）。
- **为什么**：存档是玩家投入的契约；生成器/内容/代码都在变，没有版本与指纹就无法区分“可迁移”“需重建”“已损坏”。
- **代价**：旧版本分支与金样夹具长期保留；每加一个字段都要想“旧档怎么读”；构建期自动迁移要求代码生成基础设施。
- **适用条件**：任何已发布的存档；原型期可先只做“版本头 + 拒绝未知更高版本 + 拒绝损坏”，但要在第一次对外发布前把迁移链与夹具建好。

### C12-06 内容引用用稳定名称/命名空间 ID，读档按名重映射，不用数组下标

- **结论**：实体/物品/方块/物种/事件/规则引用一律写 `namespace:name`（或写名字表），不写运行时下标；读档构建 `旧 ID → 新对象` 映射，缺失内容进入哨兵并告警。
- **机制**：Mindustry 的 content 区段写“每种内容类型按 ID 顺序的一串名字”，读档按名在当前内容里查并构造 `temporaryMapper`，方块的缺失回退 `fallback`、其它类型回退第 0 个默认内容（`12-mindustry:core/src/mindustry/io/SaveVersion.java:627-676`）；`ContentType` 注释“Do not rearrange, ever!”；DwarfCorp 的 `ChunkFile` 同时存 5 个字节数组与 3 张 `int → string` 映射表，读档 `Remap`（`08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`）；Ashfolk 用 `PLANT_SPECIES_NAMES` 名称表并在加载时把缺失物种移除/替换；CDDA 用 `item_factory` 的 `MIGRATION` 表与 `migrate_oter_ids`。
- **为什么**：内容增删、Mod 挂载、版本更新都会让下标漂移；名字是跨版本唯一稳定的东西。
- **代价**：名字表与查找开销；重名/命名空间/大小写规则要机器校验；名字改名需要迁移表。
- **适用条件**：所有可扩展、可 Mod、跨版本的内容引用；纯内部临时 ID（实体/事件的单调 `u64`）不在此列。

### C12-07 快照、增量、回放各司其职

- **结论**：**快照**=某 tick 末的完整权威副本（首帧、读档、换世界、校验点）；**增量/差量**=按稳定 ID 的有序变更日志（不得合并同 ID 的短动作）；**回放**=初始状态 + 命令日志 + 周期 StateHash。三者共用同一套状态定义与哈希。
- **机制**：Widelands 的 `.wry` 回放 = 内嵌 `.wgf` 初始存档 + `RNG::write_state` + 玩家命令包 + 200ms 一次 MD5 包；初始化时**先存再重载**刚保存的初始档，消除启动差异（`13-widelands:src/logic/replay.cc:53-56,201-268`；`src/commands/cmd_replay_sync_write.h:26`）。Project Alice 的联机/回放共用 DataContainer 与 `get_mp_state_checksum`（`17-project-alice:src/gamestate/commands.cpp:6120-6165`）。Powder Toy 用 `Snapshot` + `SnapshotDelta`（连续差异段 + 粒子 14×u32 前缀 diff）做双向撤销（`20-powder-toy:src/simulation/SnapshotDelta.cpp:5-75`）；SS14 的回放是“网络消息流 + 初始状态”录制而非重算（`14-space-station-14:RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29`）；Mindustry 因非确定性而无回放，作者笔记明确需“录输入流重放或录快照”。草案 12 的 `Delta` 被定义为有序日志、同 ID 可多次 `Upsert`，并配 `short_action_survives` 测试（`草案:12-确定性存档与重放.md:204-211`）。
- **为什么**：三种产物解决不同问题——重连/读档要完整副本，界面增量要保序日志，验证/复盘要最小输入记录；混用会出现“短动作被吞”“回放与实机不等价”。
- **代价**：差量日志在极端情况下比末状态大（需要压缩/关键帧）；回放依赖“确定性规则”这一前提；快照与差量需同源以避免两套序列化漂移。
- **适用条件**：所有要撤销/回放/联机的模拟；纯单机且不回放的早期原型可只做快照。

### C12-08 确定性并行 = 只读并行 → 私有缓冲 → 按固定键串行/有序合并

- **结论**：并行阶段只能读共享世界、写各自私有缓冲；结果按固定分区顺序收集，再以唯一 `OrderKey` 全排序后由单写者提交；禁止并行浮点归约、禁止共享可变写、禁止“并行线程各自抽全局随机”。
- **机制**：草案 12 把 8 阶段中 3/4（感知/规划）定为并行段，输出 `Vec<Vec<Intent>>`，合并先按分区索引再按唯一键排序（`草案:12-确定性存档与重放.md:29-47,119-155`）。Project Alice 的月更/人口先串行固定顺序，再在“只读→并行块→串行提交”两阶段里并行（`17-project-alice:src/gamestate/system_state.cpp:4937-5570`）；Gaia Maker 用读旧写新 + `swap` 双缓冲供 rayon 并行（`02-gaia-maker:src/planet/sim.rs`）；Veloren 的错峰并行 `par_iter_mut` 只在其自身语义内成立，且 rtsim 已被证明整体非确定（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:182`）；反例是 05-stella-dei 对 `newTemp[邻居]` 读改写无同步、SS14 的 `LINDA` 用“先归档旧值再扩散”换取顺序无关（`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40`）。
- **为什么**：并行的加速来自“无共享写”，确定性来自“合并顺序与线程调度无关”；两者可同时成立，但必须显式设计。
- **代价**：需要额外缓冲与排序（约 5–15% 开销 `[推断]`）；并行粒度受分区数限制；共享写型算法需改为归档/双缓冲。
- **适用条件**：需要确定性的阶段（感知/规划/场扩散）；纯视觉/表现可自由并行。

### C12-09 时间语义：逻辑 tick 是唯一世界时间轴；自动存档/周期结算挂 tick，不挂帧

- **结论**：倍速=每帧多跑整数个逻辑刻（dt 恒定）；暂停=0 刻；一切冷却、定时事件、自动存档、存档时间戳、哈希采样都以 tick/世界钟计，不以帧数、墙钟、真实毫秒计。
- **机制**：SS14 文档要求定时循环 `NextUpdate += Interval` 与 `CurTime` 比较，配合 `[AutoPausedField]` 与 `TimeOffsetSerializer` 防暂停/读档漂移（`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-507`）；Alice 把日期、月更（按 `(day+offset)%days_in_month` 错峰）、自动存档全放进 `single_game_tick()` 的固定阶段（`17-project-alice:src/gamestate/system_state.cpp:4937-5570`）；Widelands 的自动保存 TODO 直言触发时机受 fps/机器速度影响（报告 §12 引 `src/logic/game.cc:878-881`）；DwarfCorp 用 `ElapsedGameTime.Milliseconds`（只取毫秒余数）驱动 `WorldTime`（`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`）；Mindustry 用变步长 `Time.delta` 导致无法锁步（`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`）。
- **为什么**：帧率、卡顿、倍速、暂停都是墙钟层变量；一旦进入规则，同一 tick 序列会因机器而不同；自动保存若挂帧，Widelands 的回归测试就不得不轮询 `last_save_gametime`。
- **代价**：需要独立的“世界钟（tick）+ 墙钟”双时钟与命令时间戳；UI 动画/插值另用可变 dt；保存时刻的可预期性需由调度器保证。
- **适用条件**：所有逻辑系统；表现层插值、音效、UI 动效不适用（可用墙钟）。

### C12-10 失败要可观测：StateHash 失配必须落到“首分歧 tick + 阶段 + 实体 + 双份状态/最近同步流”

- **结论**：周期哈希不是装饰，而是定位工具；失配时**立即保存**证据（最近 N 条同步事件、双方存档、首分歧 tick/阶段），并与玩家/开发者可见的提示解耦。
- **机制**：Widelands 的同步流边写边更新 MD5，同时在 32 段环形缓冲里保存最近同步事件，`report_desync` 把 `.wss` 改为 `.wse` 写入 build id、玩家号与缓冲，主机周期 `NETCMD_SYNCREQUEST/SYNCREPORT`（`13-widelands:src/logic/game.cc:147-182,976-1015`；`src/network/gamehost.cc:2105-2180`）；Project Alice 双实例校验和失配自动调 `network::generate_full_oos_report` 写 `OOS_TEST.log` 并各落一份状态 bin（`17-project-alice:tests/determinism_tests.cpp:95-119`、`src/network/network.cpp:1583`）；草案 12 的 `replay` 失败输出 `diverge tick=… phase=… entity=…`（`草案:12-确定性存档与重放.md:420-446`）。
- **为什么**：没有取证链的分叉只能靠复现碰运气；而有取证链的分叉可以定位到第一个字段。
- **代价**：同步流/环形缓冲的写入成本与内存（Widelands 32 段约“最近 32 秒”）；状态 bin 可能数 MB；应在诊断开关或仅失配时启用完整 dump。
- **适用条件**：只要存在多实例/联机/回放验证；单机可只保留“哈希 + 首分歧”日志。

### C12-11 可复现测试要分层：从 PRNG 向量到十年历史夹具

- **结论**：确定性测试分四层：单元原语（PRNG/浮点/数学）、短程双实例逐 tick、存读等价（中途存档续跑）、长程历史夹具（跨版本迁移金样）；CI 拆“快集（每次提交）”与“慢集（夜间）”。
- **机制**：Project Alice 的 `tests/determinism_tests.cpp`（592 行）覆盖 PRNG 同键同值、浮点乘加、自研 `sqrt/acos/sin/cos` 与 libm 误差界、双实例逐 tick、`fill_unsaved` 幂等、1826 天存读、1846–1926 每十年存档回放（`17-project-alice:tests/determinism_tests.cpp:12-119,240-405`）；Widelands 的 `regression_test.py` 以随机隔离目录无头跑场景、支持 `stable_save` 存档-重启-读档循环；Worlds 的 `SaveLoadTest` 用阶段枚举与 `WorldEventSnapshot` 对比存/读/续跑前后事件列表（`03-worlds:Assets/Scripts/Tests/SaveLoadTest.cs:15-80`）；WorldEngine 同时锁 RNG 序列与逐像素黄金图；草案 14 把 `threads 1/8、batch 1/2/5、stepwise、save-every` 列为提交级门禁（`草案:14-测试与验证策略.md:23,181-193`）。
- **为什么**：确定性问题常跨子系统且随“运行时长”渐显；单元测试看不到隐式顺序，手动联机等不到复现；分层可在成本与覆盖间折中。
- **代价**：长程回放小时级、需要固定历史夹具与更大 CI 机器；双实例测试会放大内存。
- **适用条件**：草案 14 的 L4 基线必须从 P0 起进 CI；历史夹具可在 M3 后建立。

### C12-12 回放/联机先“单权威 + 事件镜像/快照”，锁步是确定性达标后的升级

- **结论**：确定性核心（C12-01）是回放的地基，但不是多人的唯一路线；首版多人用“单权威模拟端 + 事件/差分镜像 + 按需增量快照 + Epoch 门控”，锁步留作 P2。
- **机制**：WorldBox 联机 Mod 明确“King 跑唯一真实模拟、Follower 只镜像、服务器只路由”，用三层同步与 `SnapshotMark` 四件套，不做周期全量快照（`34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-279`、`src/Client/Mirror/MirrorManager.cs:2657-2801`）；Mindustry 同样因确定性难保证而选服务端权威快照+插值；SS14 用共享逻辑+预测/回滚（`14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`）；Widelands/Alice 证明锁步可行但需要整套确定性与校验（`13-widelands:src/logic/game.cc:1027-1032`、`17-project-alice:src/gamestate/commands.cpp:6120-6165`）。
- **为什么**：锁步能省带宽、天然回放，但把“全部模拟在所有机器上一致”变成产品硬约束；上帝模拟节奏慢、操作容忍几十毫秒，权威主机/状态同步代价更低。
- **代价**：权威主机需要主机迁移、id 分配器接管、脏引用清理（WBMP 的 `RaiseIdCounters`）；状态同步要大量事件钩子与对账逻辑；回放需另录。
- **适用条件**：首版单机+回放用锁步式确定性即可（同构）；正式联机按 34 模式起步；只有确认 L2 跨平台一致且内容全部可锁定时再上锁步。

<!-- CONTINUE -->

