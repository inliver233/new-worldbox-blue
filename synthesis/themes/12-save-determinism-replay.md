# 专题 12：存档、序列化、确定性与回放

> 专题定位：把“确定性—存档—回放—失步诊断—联机恢复”收成《新世界盒》可机器验证的一条实现主线：定确定性等级与随机/排序/浮点/并行规则，定存档分层、版本迁移与测试，定回放/失步取证格式，并逐条校核《草案 12-确定性存档与重放》与 43 份项目材料的证据。

核心相关项目：13-widelands、17-project-alice、20-powder-toy、12-mindustry、18-cataclysm-dda、06-rim-rs、01-ashfolk、07-keeperrl、08-dwarfcorp、16-veloren、14-space-station-14、33-zhulu-rebuild、34-worldbox-multiplayer、19-citybound、02-gaia-maker、03-worlds、23-thrive、24-alien、25-fantasy-map-generator、26-worldengine、27-neighborly、30-worldbox-llm、09-goblin-camp、10-project-porcupine、11-porcupine-fork、04-songs-of-foss、21-sandspiel、35-dfhack、36-df-structures、32-worldbox-mcp、15-ss14-docs、05-stella-dei、22-sands-of-rust、w04-widelands-site | 置信度：高（通读 43 份 `SUMMARY.md`，回查 30+ 份 `REPORT.md` 的存档/确定性/网络章节、5 份 `DEEP_DIVE_*.md` 与 12 篇相关 Agent Note；直接回读 `repos/` 核验 60 余条源码锚点；未运行任何被调研项目）

> **R0 v0.3 / M-08 对齐修订（2026-12-18，fix-r0v03-residuals）**：① `StateHash`（每 50 tick 轻量增量哈希，〔R0:C-03/TYPE-17〕、〔R0:C-02/SYS-0086〕）≠ `world_hash`（全图事实哈希；仅存档/回放检查点/失步诊断等低频点计算，默认每 400 tick 或命令驱动 `HashCadence`；1024² 23.2 ms / 2048² 93.7 ms，save-bench【原型实测·开发机】[原型未迁移]；禁止每 50 tick 全图哈希；M-08-2）；② 确定性分级统一 `DetL1/DetL2/DetL3`（本文早期旧称 L1/L2/L3 同义；模拟档位为 `LOD0–LOD3`，测试层 `T0–T9`）；③ 积分层 `INTEGRATE` **默认关**（`enabled=false`，仅 DA-11 严格等价——同 tick `world_hash` 相等——通过后启用；fallback=`DeferredSettlement`；误差界只作观测，〔R0:C-02/SYS-0018〕、§F-14、T-01）；④ `world_hash` 懒层规范化按 `C-01/INV-09`（全零已分配≡未分配；`SPARE4/SPARE7` 恒 0）；⑤ `salt` 为固定 `SaltTag` 非计数器（无 salt 计数器入档；原段 17 并入段 5 `clock_rng_root`，〔R0:C-02/HASH-01〕、〔R0:C-03/SAVE-05〕）；⑥ 存档段 0–22 与 16A–16E/18A–18D 子区以〔R0:C-03/SAVE-00..22、SAVE-FOOTER〕为唯一权威；`Ledger`/`corpses`/`meals`/`detritus_pool` 按 M-09 **T-03** 入 16B/18B 子区（`Burns` 按 `C-01/W-04` 稀疏入档），待 12 owner 登记/主进程回写 R0 §3.4（R0-OPEN-10）；18D 增 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数）按 T-12；⑦ `BlockPresence` 为 768 B/chunk（6 层×1024 bit；1024² 768 KiB、2048² 3 MiB；CSR 6 层 `starts` 384 KiB@1024²；T-02 勘误 R0 `C-04/MEM-05` 旧 96 B 算术错）；⑧ `PathQueue` 固定工作量配额〔R0:C-04/PATH-01〕；⑨ 联机 P2 锁步门控〔R0:C-03/NET-01〕（同 `build_hash`+同平台/架构或 `DetL2`、`data_hash`/`rule_hash`、周期 `StateHash`、`.wbd` dump、Mod 回退、`Authority` 可切换；按档快照 2/8/32/64 MiB、超时 30/30/90/180 s、`D` 1–4 默认 2）。

## 一句话结论

首版锁定 **“同构建、同平台、同种子、同命令序列 → 逐字节相同”（`DetL1`）**：10 tick/s 固定步长 + 无状态 SplitMix64 随机流 + 唯一裁决键 + 单写者串行提交；存档用 **版本头 + 段目录 + 分段 blake3 + zstd 的自有容器**（权威分区全量、派生物重建、原子写 + 3 代备份），段 0–22 以〔R0:C-03/SAVE-00..22〕为唯一权威；迁移走纯函数链 + 旧档金样；回放用 **初始快照 + 带 tick/seq 的命令日志 + 周期 `StateHash`（轻量增量；全图 `world_hash` 仅低频点计算，M-08-2）**；积分层 `INTEGRATE` 默认关（严格等价通过才启用，〔R0:C-02/SYS-0018〕）；跨平台/锁步联机留作 `DetL2` 增量，不作为首版前置。

## 执行摘要（≤600 字）

43 份材料在确定性上高度一致：可回放/可联机的模拟无一例外满足 **固定步长 + 显式随机源 + 显式全序裁决 + 确定性时间轴**（Widelands、Project Alice、Powder Toy、Worlds、Rim-rs）；反例（Mindustry、Veloren rtsim、Thrive Auto-Evo、DwarfCorp、SotE、Sandspiel）全部倒在“变步长 + 全局随机不入档 + 容器顺序”。存档上共识是 **版本号 + 显式迁移 + 内容/生成指纹 + 原子写 + 多代备份 + 读档重建派生**；最大工程亮点是 Mindustry 的构建期 revision 自动迁移、Alice 的双实例逐 tick 校验和矩阵、Zhulu 的快照即权威与严格存档、Ashfolk 的生成指纹诚实告知。

最大分歧有三：**存档形态**（种子+差分 vs 全量快照，G12）、**多人/回放路线**（锁步 vs 服务端权威/权威主机镜像，G03）、**确定性边界**（同构建同平台 `DetL1` vs 全定点跨平台 `DetL2`）。裁决：地形基础层用全量压缩 RLE（种子+差分仅作带指纹守卫的可选压缩）；玩法/实体/历史层一律全量权威分区并带迁移链；首版确定性取 `DetL1`，整数裁决、浮点只做表现，`DetL2` 通过查表/自研数学逐步逼近，`DetL3` 全定点仅热点；联机首版用“单权威主机 + 事件镜像 + 按需快照交接”（34 模式），锁步 P2 须过〔R0:C-03/NET-01〕门控。

对《新世界盒》首要行动：落 `wb_core::rng` 无状态流与固定步时钟；给 `wb_save` 增加段目录、分段哈希、内容指纹字段与迁移夹具；补 `--replay --verify` 格式与失步 dump；补“镜头/活跃块切换不改变哈希”的 D9 不变量；把 `serde(default)` 与 `HashMap` 迭代列入禁令。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 13-widelands | 确定性锁步、SyncEntry 同步流、`.wry` 回放、包级版本、Lua 持久化 | 强 | `13-widelands:src/logic/game.cc:1027-1032`；`13-widelands:src/logic/replay.cc:53-56,201-268` | `logic_rand()` 写同步流并进 MD5；回放=内嵌存档+命令+RNG 状态+200ms MD5；各包自带版本、无统一迁移器 |
| 17-project-alice | DataContainer 标签、三套校验和、双实例确定性矩阵、无状态随机、OOS | 强 | `17-project-alice:src/gamestate/system_state.cpp:5592-5627`；`17-project-alice:tests/determinism_tests.cpp:95-119` | 字段 tag 决定存/校验；每 tick 双实例 checksum、失配写 OOS；1826 天存读等价；自研 sin/cos 等数学函数 |
| 20-powder-toy | 快照+差分、快照哈希、OPS1 容器、RNG 入档 | 强 | `20-powder-toy:src/simulation/Snapshot.cpp:3-45`；`20-powder-toy:src/client/GameSave.cpp:466-606` | Snapshot 含 `RngState/FrameCount` 并做 FNV-1a 哈希；OPS1 头 12B+bzip2 BSON；元素 ID 靠 `paletteLookup` 重映射 |
| 12-mindustry | 7 区段存档、revision JSON 自动迁移、内容名重映射、放弃锁步 | 强 | `12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88,604-676`；`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123` | 构建期生成字段级 revision 表；按名重映射内容；源码自认同步种子不能保证一致；无回放 |
| 18-cataclysm-dda | `savegame_version=40`+读分支、ID 迁移表、严格字段审计、无回放 | 强 | `18-cataclysm-dda:src/savegame.cpp:84-160`；`18-cataclysm-dda:src/savegame_json.cpp:721,947,2180-2218` | 三条迁移路径（版本分支/`MIGRATION`/遗留桩）有效但长期不删；RNG 状态与输入回放未发现 `[推断]` |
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
- **代价**：每个调用点都要选稳定键与盐，键设计错会降低随机性（如实体 ID 复用时）；**`salt` 是固定标签不是计数器**（每调用点一个固定 `SaltTag`；〔R0:C-02/HASH-01〕；草案 12 段 17 的「salt 计数器入档」已作废，原段 17 只余 `world_seed` 并入段 5 `clock_rng_root`）；每调用哈希比状态 PRNG 慢约一个数量级（可接受：10 tick/s、2000 个体）。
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
- **适用条件**：首版单机+回放用锁步式确定性即可（同构）；正式联机按 34 模式起步；只有确认 DetL2 跨平台一致且内容全部可锁定时再上锁步。

## 分歧、冲突与裁决建议

> 回填 `CONFLICT_PRESCAN.md` 的 G03、G12、G20、G21 与共识 C-02，并核验 Q8/Q9/Q18/Q28/Q29；另新增 D12-08（活跃块/镜头 LOD 与确定性张力）与 D12-09（文本 vs 二进制存档编码）。核验状态用“已核验/仍为推断/未验证”标注。

### D12-01 存档形态：种子+差分 vs 全量权威快照 vs 混合（回应 G12）

- **正方（种子+差分）**：`01-ashfolk` 只存种子/选项 + 相对生成基线的稀疏差分 + 32 位生成指纹，存档体积随玩家改动而非地图大小增长（`01-ashfolk:src/simulation/saved-world.ts:204-224`、`src/generation/generation-fingerprint.ts:45-111`）；`02-gaia-maker` 只存 `Planet`、`Sim` 重建；`14-space-station-14` 地图只写与原型差异的字段（`PrototypeCache`，`EntitySerialization/EntitySerializer.cs:102`）；`03-worlds` 只存被修改格的地形变更列表，读档时重算再覆盖；`05-stella-dei` 用 seed+网格参数重建几何只存动态数组。
- **反方（全量权威快照）**：`33-zhulu-rebuild` 以快照 v5 为唯一权威，25 个分区全量 JSON+gzip，读档缺段不覆盖、单分区损坏不连坐（`Scripts/Persistence/ZhuluSaveCore.cs:164-242`、`ZhuluSaveSchema.cs:25-132`）；`09-goblin-camp`、`18-cataclysm-dda`、`12-mindustry`、`16-veloren` 都是全量/分区快照 + 版本迁移；`01-ashfolk` 自己在 0.6.4 河流改造后发生旧档编辑“贴到新河道”的事故（`docs/plan.md:80-101`），且作者在计划里承认“压缩存基础层”才是长期解。
- **适用边界**：种子+差分只在“生成器对同 seed 可逐字节复现且版本锁定”时成立；生成层越大、迭代越频繁，越不可靠。全量快照体积可由 RLE/zstd 压到可接受（草案 13 给出的默认档存档预算 ≤ 8 MiB）。
- **裁决建议（对《新世界盒》）**：**分层混合**——① 地形基础层以全量压缩 RLE 存入（草案 12 段 18 已如此），不依赖“生成器永远不变”；种子/参数/生成器版本仍写入段 3/4 作校验；② 实体/聚落/政权/事件/任务/随机状态等**玩法层一律全量权威分区**（可 zstd 压缩）；③ 种子+差分若将来为超大图启用，只作为“基础层的可丢弃替代”，必须同时记录 `generator_fingerprint`，不一致时回退到内嵌基础层或弹窗让玩家选择，不允许静默贴错；④ LLM 评语、断代史、结局、声望等“已生成文本/不可重算结果”必须作为数据入档、读档不重算（`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-44`）。
- **对 Q29 的核验**：`01-ashfolk:docs/plan.md:685-694` 确为治理政策“No per-version save migrations… generation changes are refused by the fingerprint instead of patched”（已核验，原文在 `repos/01-ashfolk/docs/plan.md:689-690`）。**裁决**：这是特定于“生成器主导全图地形”的诚实失败策略，**不是通用做法**；自研默认要有迁移链，只有“改造世界生成算法的结果”这一层可以拒绝并告知。

### D12-02 迁移策略：构建期自动产物 / 读档分支 / 硬切 / 无迁移（回应 G12 延伸、Q9、Q28、Q18）

- **正方 A（构建期自动生成）**：Mindustry 的注解处理器在字段集合变化时自动写 `revisions/<Entity>/<n>.json`，读档按 `short REV` 分支、缺失字段读出即丢、未知 revision 抛错（`12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123`，已核验第 100/121 行）。这是“迁移不靠人记”的最高形态，但依赖代码生成。
- **正方 B（读档分支 + ID 迁移表 + 旧档金样）**：CDDA `savegame_version=40`、`savegame_loading_version` 的 16 处分支持点（已核验 `savegame_json.cpp:721,2180,2218,3296`）、`item_factory` 的 `MIGRATION`（已验证 `item_factory.cpp:4694` 附近）与 `oter_omt_obsolete`，加 `doc/OBSOLETION_AND_MIGRATION.md`。KeeperRL 用主版本窗口 `isCompatible = >2 && <=saveVersion && /100 相同`（`07-keeperrl:main_loop.cpp:96-98`）与 `serialize()` 内 `version==1` 分支；Azgaar 的 `auto-update.ts`（2705 行）按版本顺序执行一次性迁移块，且文档规定“只补缺失、不重跑生成器、不改用户数据”（`25-fantasy-map-generator:src/services/io/auto-update.ts:131-176`）。
- **反方（硬切/拒绝）**：Zhulu `Version < 5` 直接按新世界初始化；Veloren rtsim `CURRENT_VERSION=11` 不符即清空全部 NPC/关系/资源丰度（`16-veloren:rtsim/src/data/mod.rs:37`）；ALIEN 主版本 <5 拒绝；Rim-rs `SAVE_VERSION=1` 直接返回 `LoadError::Version`。
- **适用边界**：硬切只对“可丢弃的离线派生缓存”合理；对玩家可见历史（NPC 关系、城市、评语、已解锁内容）不可接受（Veloren rtsim 正是反例）。读档分支适合 JSON 局部结构变化；构建期自动产物适合字段级、由代码生成序列化的实体系统。
- **裁决建议**：**三件套并存、以版本链为骨架**：① 每个存档带 `major.minor` 与每个分区的 `sectionVersion`；`major` 变才需迁移，`minor` 只追加字段允许跳读；② 结构变化用纯函数 `migrate_v(n)→v(n+1)` 链（草案 12 §8），每个历史 `major` 留一份旧档金样 fixture + 迁移后哈希断言；③ 内容 ID 改名/删除走独立的数据迁移表（CDDA `MIGRATION` 思路，写成 RON 表）；④ 内容缺失或语义无法迁移时写 `Assumption` 告警而不是静默补默认；⑤ 更高版本存档一律**拒绝并保留原档**，给可读错误与隔离副本。
- **对 Q9 的核验**：Veloren `rtsim/src/data/mod.rs:37` 的 `CURRENT_VERSION=11` 与“不符回退到重新生成”已从 SUMMARY/REPORT 确认；`server/src/rtsim/mod.rs:56` 的版本开关与 `RTSIM_IGNORE_VERSION` 环境变量已回查（已核验存在），精确版本窗口未逐行读完（仍为部分未验证）。
- **对 Q28 的核验**：05-stella-dei `saveGame` 已回查 `src/simulation/play.zig`（实际路径 `repos/05-stella-dei/src/simulation/planet.zig` 不含存档；存档在 `src/states/play.zig:1073-1137`，已核验存在 `pub fn saveGame`），无读档函数、无版本字段、6 组 f32 小端、路径 `saves/abc`（已核验/报告一致）。
- **对 Q18 的核验**：06-rim-rs 的 `--play`/`differential_*.rs` 是“同构对拍原游戏”的质量方法，不是“跨存档版本迁移”；其 `forget_unsaved_state`/`defs_fingerprint` 已回查（`save.rs:92,133`），但“308 处 COMPATIBILITY TODO”未逐条数（仍为报告统计）。裁决：**不要把对拍 trace 当成版本迁移测试的替代品**。

### D12-03 确定性边界：同构建同平台 DetL1 vs 全定点跨平台 DetL2 vs 放弃确定性（回应 G03、T36）

- **正方 A（同构建同平台逐字节一致，DetL1）**：草案 12 的验收“同种子 + 同命令序列 = 逐字节相同的世界，与线程数、分批大小、帧率、槽位复用顺序无关”（`草案:12-确定性存档与重放.md:1-4`）；Powder Toy 单线程固定顺序 + RNG 入快照（`20-powder-toy:src/simulation/Snapshot.cpp:3-45`）；Rim-rs 单线程 + `BTreeMap` + 复刻浮点求值顺序（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:40-124`）；Widelands 锁步 + 同步流。其代价是平台相关数学函数（`sin/cos/acos/exp/pow`）与编译器细节未覆盖。
- **正方 B（跨平台确定性，DetL2）**：Project Alice 为跨平台联机自研 `math::sqrt/acos/sin/cos` 并与 libm 做误差界对照（`17-project-alice:tests/determinism_tests.cpp:77-91`），把 `game_seed` 注释为“永不改”（`system_state.hpp:890`）；Ashfolk 只敢声称“同一 V8 内确定”，并把自写 `sin/cos/atan2/exp/log/pow/hypot` 列为联机前置（`docs/roadmap.md`，报告 §9.3）。**全定点**在项目群里只有局部：Zhulu 的 24 位定点分数（`DeterministicRandom.cs:16-56`）、Ashfolk 的整数哈希、草案 12 的“裁决用整数/定点、浮点只做显示插值”（`草案:02-技术栈与架构.md:189-191`）。
- **反方（放弃确定性，改权威同步）**：Mindustry 源码自认种子同步无法保证一致（`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`，已核验原文）；Veloren rtsim 用 `ChaChaRng::from_seed(rand::rng().random())`（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:182`，已核验）；Thrive Auto-Evo 显式种子只定突变流、不定整体（`23-thrive:AutoEvoRun.cs:57-60`）；DwarfCorp/09-goblin/SotE/Sandspiel/Gaia/ALIEN 均无完整 RNG 入档。
- **适用边界**：DetL1 足以支撑单机读档继续、同机回放、调试、同平台云回放、CI 回归；跨平台联机/跨平台录像共享/跨架构服务器才需要 DetL2；竞争性/防作弊多人不需要确定性（应选权威服务器）。
- **裁决建议**：**首版以 DetL1 为硬门禁，同时按 DetL2 的方向设计但不承诺全平台逐字节**——① 裁决/概率/位置一律整数或定点（草案 02 §5 已要求）；② 浮点只允许“显示插值、场可视化”，禁入裁决；③ 若玩法需要三角/指数，用查表或固定版本 `libm` 并列入哈希；④ “全定点”不设为默认，只在联机锁步（P2）或跨平台哈希对比失败时对热点（概率、坐标、弹道）定点化；⑤ 在存档头记录 `build_hash`（编译器/目标三元组/特性开关）与 `content_hash`，跨构建/跨平台打开回放时明确告警或拒绝。
- **对 C-02 的澄清见 D12-04**。
- **核验状态**：Alice 双实例/自研数学已核验；Ashfolk 跨引擎未保证已核验；08-dwarfcorp/HashSet 同分裁决、05-stella-dei 竞争为源码静态证据，未运行复现（仍为推断）。

### D12-04 对共识 C-02 的补丁：“固定步长 + 倍速 = 每帧多跑 tick、不改 dt”正确但不充分

- **原共识（C-02）**：`06-rim-rs` 在 Bevy `FixedUpdate` 里按 `SimSpeed` 循环 `tick()`（`app/main.rs:116,235-241`）；`14-space-station-14` 的 `GameLoop.cs:140` 固定步；`23-thrive` 固定 1/60；草案 02 规定 1×=100ms 一 tick、10×=10ms、100× 预算内连跑并记录实际完成数（`草案:02-技术栈与架构.md:181`）。
- **为什么不够**：C-02 只保证单 tick 的 dt 恒定，**不保证“到第 N tick 时的状态与帧率/倍速/分批无关”**：若自动保存、AI 反应、输入采样、哈希采样、随机抽取挂在“帧”上，10× 与 1× 到同一 tick 的世界就不同；若倍速不是整数或有卡顿补跑，同帧跑的 tick 数变化会改变“每帧一次”的逻辑。
- **证据**：Widelands 的自动存档受 fps 影响（`src/logic/game.cc:878-881` TODO）；DwarfCorp 用 `ElapsedGameTime.Milliseconds` 驱动世界钟（`DwarfCorp/World/WorldTime.cs:71`）；Gaia Maker 在 `FixedUpdate` 里用 `Time<Real>` 自门控（`src/manage_planet.rs:79,160-245`）；Mindustry 的变步长 `Time.delta` 让锁步不可行（`NetClient.java:630-633`）；草案 12 的 `D1/D2` 明确要求“分批 1/2/5 与线程 1/8 哈希相同”（`草案:12-确定性存档与重放.md:6-27`）。
- **裁决建议（三条补丁）**：① **倍速以 tick 计**：`target_tick = floor(wall_ms * speed / 100)`，每帧最多补 `MAX_CATCHUP` 个 tick；100× 预算内跑不完时记录“实际完成 tick 数”，状态只由 `tick` 定义，与墙钟无关；② **一切定时/自动保存/哈希采样/冷却按 tick 计**：自动存档写成 `tick % (400*N) == 0` 的定时事件（可被玩家手动提前触发），不由 `frame_count` 或“每 60 秒”触发；③ **输入按 tick 归属**：主线程采集输入时带“目标 tick”入命令队列，回放记录命令的 `tick`；暂停期间不累加墙钟 tick。
- **附加边界**：倍速切换本身若会影响结果（不应），则必须作为命令记录进回放；`speed` 变化只改墙钟节奏，不改 `(tick, 命令)` 流。
- **核验状态**：C-02 原锚点均为报告/源码已核验；补丁针对的是“帧级副作用”，属 `[归纳]`，但由 Widelands TODO 与 D1/D2 直接支撑。

### D12-05 联机/回放/重连路线：锁步 vs 服务端权威/权威主机镜像 vs 预测回滚（回应 G03）

- **正方 A（锁步）**：Widelands 与 Project Alice 都证明“只交换命令、各端重算”可行，带宽最低且自带回放（`13-widelands:src/logic/replay.cc:53-56`；`17-project-alice:src/gamestate/commands.cpp:6120-6165`）；代价是确定性硬约束、失步排查、晚加入要传存档。Mindustry 曾保留“同步随机种子”的痕迹，作者否掉（`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`）。
- **正方 B（状态同步/服务端权威）**：Mindustry 改为 66ms 客户端上报 + 服务端校验移动/建造 + ≤800 字节快照 + `alpha=min(dt/spacing,2)` 插值；SS14 用共享逻辑 + 预测/回滚（`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`）；Veloren/Citybound 都是服务端权威；WorldBox 联机 Mod 用 King 权威 + 中继 + 三层同步（`34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-279`、`src/Client/Mirror/MirrorManager.cs:2657-2801`）。
- **适用边界**：锁步适合“输入少、模拟完全确定、对带宽敏感、要同构回放”；状态同步适合“模拟复杂/闭源/不想背确定性/要防作弊”；预测回滚只适合高频动作、且所有可预测组件可完整序列化。
- **裁决建议（分阶段）**：**P0 单机**=确定性核心 + 命令日志 + 回放（即使不联机，回放/调试/CI 已由它受益）；**P1 联机**若进入主线，先做“权威主机（King/Server 跑唯一模拟）+ 事件镜像 + 按需增量快照 + 重连快照交接四件套（Mark/缓冲/重放/Epoch）”（34 的验证模式），**不做周期全量快照**（34 作者把 `PeriodicSnapshotSeconds` 置 0：`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:159`）；**P2 锁步**仅在 DetL2 跨平台哈希通过、内容可锁定、已有周期 StateHash 与 `.wse` 式 dump 后再评估。**R0 v0.3 锁步准入门控（〔R0:C-03/NET-01〕，D-04r/§F-15）**：全部满足才可启用 Lockstep——① 各端同 `build_hash`+同平台/架构或 `DetL2` 已通过；② `data_hash`/`rule_hash` 一致；③ 周期 `StateHash`（每 50 tick）一致；④ 失步输出 `.wbd` 取证包；⑤ Mod 不一致/非确定性房间自动回退权威主机状态同步；`Authority` 可切换（`Lockstep ↔ AuthoritativeHost/StateSync`）；`D`（`commit_tick=host_tick+D`）可配 1–4 默认 2；按档 `max_snapshot_bytes`/重连超时＝小档 2 MiB/30 s、默认 8 MiB/30 s、大档 32 MiB/90 s、压力档 64 MiB/180 s。预测/回滚对本作慢节奏上帝模拟不划算（Mindustry 笔记同样结论：回滚要保存/恢复整套工厂快照，成本远高于收益）。
- **失步诊断**：若走锁步，必须有 Widelands/Alice 式周期校验和 + 首分歧定位 + 双方状态 dump；若走权威主机，至少要有 30 秒级对账/roster 与 `Epoch` 门控（34）。
- **对 Q23 的关联**：WBMP 房主继承后 `_epoch` 未继承 `_appliedEpoch` 属静态推断，本专题未运行验证（仍为推断）；自研若照 34 模式必须补“主机迁移协议”。

### D12-06 存档权威承载：自有快照/分区 vs 宿主 `custom_data` vs 旁路文件（回应 G20）

- **正方（自有快照）**：Zhulu 血泪教训：旧方案把竖线串塞进宿主 `Kingdom.custom_data / MapStats.custom_data`，读档时序不可靠导致“天命消失/串档”，最终改为快照 v5 为唯一权威、`custom_data` 只存 `zlr_world_id`（`Scripts/Persistence/ZhuluSaveCore.cs:55-158`，`world_id` 校验 `:200-209`）；Mindustry 的 7 区段与 `custom` 自定义块、CDDA 的 `Maps/` 子目录、Alice 的“scenario 基线 + save 差异”都是自有容器。
- **反方（宿主容器/旁路）**：NeoModLoader 用 `SerializedCustomData{ModId,DataVersion,Data}` 嵌 `BaseSystemData.custom_data_string`（只能存字符串、无事务）；DFHack 旁路写 `save/current/dfhack-*.dat` JSON 并用负数伪 ID（`35-dfhack:library/modules/Persistence.cpp:202`），无版本字段；WBMP 世界不持久化、复用游戏原生 zip JSON 存档。
- **适用边界**：能改存档格式的自研项目一律自有容器；闭源宿主外挂只能在“宿主容器/旁路”里选，且必须接受宿主读档时序不可控。
- **裁决建议**：**自有容器为权威，宿主 `custom_data` 只做指针/世界标识，旁路文件仅作兜底且必须带 `schemaVersion` + 迁移函数 + 与主档的 world_id 校验**。具体：① 每个存档有 `world_id: u128`，主档与宿主标识双写并交叉校验（Zhulu 模式）；② Mod/插件数据以命名空间分区 `[mod_id, data_version, payload]` 存在主档内（参照 NML 命名空间思想），不让插件自己写旁路；③ 任意分区收集/写入失败 → `StrictSave` 阻断宿主存档（“残缺档比存不了更糟”，`ZhuluSaveCore.cs:44-86,306-324`）；④ 不做“竖线/位置协议串”，用强类型 POCO/结构体。
- **核验状态**：Zhulu/34/10/11/35 均回查源码或报告（已核验）；NML `custom_data_string` 为 SUMMARY 证据（中）。

### D12-07 加载校验：严格拒绝 vs 宽松默认（回应 G21 的存档侧；含 Q8 部分）

- **正方（严格）**：Project Alice `scenario/save` 版本不等直接拒绝、场景校验和 `blake2b` 写头（`src/gamestate/serialization.cpp:114-125` 等）；Zhulu 读档版本不符/分区损坏/`world_id` 不符一律拒绝并重置；SS14 `Content.YAMLLinter` 起真实服务端/客户端校验全部原型（`Content.YAMLLinter/Program.cs:81`）；CDDA 启动期 `report_unvisited` 报告未读字段（`flexbuffer_json.cpp:249-285`）；Widelands 读档 `required_addons` 版本不符仅告警、缺失则 `GameDataError`。
- **反方（宽松默认）**：Rim-rs 在 `SaveGame` 与 `Pawn/Map/Item` 的多数新字段带 `#[serde(default)]`，作者自述“只是让旧 JSON 可读，不构成迁移链”（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:60-90`）；`02-gaia-maker` 的 RON 冗余项被 serde 静默忽略；`w01-gleba-itch` 的 define 文件对旧版缺失字段宽容补默认。
- **适用边界**：三件事要分开——① 存档结构与校验（必须严格）；② 旧档迁移（显式迁移链，不能靠 default）；③ 玩家 Mod 内容缺失（必须能降级但告警）。
- **裁决建议**：① 结构/版本/哈希：严格拒绝，绝不覆盖原档；② 旧档字段：只允许在 `migrate()` 内显式补默认并记 `Assumption`，禁止在反序列化层用 `serde(default)` 偷偷补；未知字段在旧档里可忽略但开发模式要报告（CDDA `report_unvisited`）；③ 内容引用：名称重映射 + 缺失哨兵 + UI/日志告警（Mindustry fallback 思路）；内容指纹至少覆盖“影响模拟的字段值”（Rim-rs 只哈希 defName 是反例）；④ 玩家上传/外部存档走安全读取（路径规范化包含判定、stat-before-open、大小上限、撕裂读检测，`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104`）。
- **对 Q8 的核验（Widelands）**：`SyncEntry` 枚举（`kDesync=0x14` 至 `kBobSetPosition=0xB8`，4 位类型+4 位长度）、`logic_rand` 写 `kRandom`、回放内嵌 `.wgf` + `RNG::write_state` + 200ms MD5、`MapObjectSaver` 以文件序号替代指针已回查（`src/logic/game.h:67-107`、`game.cc:1027-1032`、`replay.cc:53-56`、`map_object_saver.h:30-90`）——**已核验**。`SYNCREPORT_INTERVAL` 的精确数值与 `RNG` 内部算法/`write_state` 字节布局未逐行核对（**仍为推断/未验证**）；回放/同步流依赖 `logic_rand` 之外还有 11 类 `SyncEntry` 手写补丁（`kProcessRequests`、`kHandleActiveSupplies`、`kStartTransfer` 等），说明“不在命令队列又改状态的逻辑必须手写同步条目”，自研应把这类逻辑收敛进命令队列，避免这种补丁。
- **对 Q18 的补充**：Rim-rs 的 `serde(default)` 与 `DefId` 存下标是反例，不能学；其 `defs_fingerprint` 仅 defName 的做法要改为含字段值。

### D12-08 【新】活跃块/积分/镜头 LOD 与“全局确定性”的张力

- **冲突**：草案 13 为把 2048² 跑进预算，引入“热块精算 / 非活跃块 `Integrated{last_tick}` 积分 + 激活补结 + 按块错相”（`草案:13-性能工程与基准.md:143-165`）；Rim-rs 用相机 `update_rate` 决定视野内 1–5 tick、视野外 15 tick 的逻辑频率（`06-rim-rs:crates/rimworld_sim/src/camera.rs:28-42,82-90`）；Veloren 的 rtsim 用错峰跳帧 + 累计 dt；SS14 的 PVS 只发视野内；而确定性要求“与帧率、线程数、相机无关”。
- **风险**：① 镜头移动会改变哪些块“热”，若补结逻辑与步进逻辑不是同一函数，到达同一 tick 的状态不同；② 激活顺序改变会让按顺序消耗的随机数/实体 ID 分配不同（`06-rim-rs` 与 `17-alice` 都强调稳定 ID 与遍历顺序）；③ 存档若只存“最后积分 tick”或漏存块模式，会与同 tick 精算结果不同。
- **反方证据**：`01-ashfolk` 作者自述把“活跃顺序影响随机消耗”“动物按数组顺序处理导致后者读到前者新位置”列为前作核心 bug，并改用无状态随机流与稳定 ID 裁决（草案 12 §2 前作证据）；`03-worlds` 的局部 RNG 用 `(seed,格坐标,日期,offset)` 做到与遍历顺序无关，正是活跃块场景的现成解法。
- **裁决建议**：**把“镜头/活跃度无关”写进确定性不变量（新增 D9）**：① 任何积分（植被、湿度、饥饿、焦土恢复）必须是 `(authoritative_state_at_last_tick, last_tick, now_tick, chunk_params)` 的纯函数，并与逐步精算**严格等价**——补结与逐步精算同 tick `world_hash` 相等（DA-11；误差界只作观测、不得替代 D9 哈希相等，〔R0:C-02/SYS-0018〕、〔R0:C-04/GATE-04〕、§F-14）；② 激活/休眠只允许影响“何时算”，不允许影响“算什么”；③ 随机在积分点用 `hash(seed, system, chunk_id, tick, salt)` 或按 tick 聚合的稳定序抽取，禁止依赖激活顺序；④ core 测试新增：同种子分别以“全图精算（所有块常热）”与“默认热块+正常镜头移动”跑 N tick，在同一检查点 `world_hash` 必须相等；⑤ 存档必须持久化每块的 `SimMode/last_tick` → 存档段 10 `chunks_state`（〔R0:C-03/SAVE-10〕；模拟模式 `Loaded/Settled/Periphery/Background`＝`LOD0–LOD3`，由持久模拟状态决定，**不得由渲染相机决定**，〔R0:C-02/HASH-01〕⑥）；读档续跑等价；⑥ **`INTEGRATE` 默认关闭（`enabled=false`，〔R0:C-02/SYS-0018〕）**：仅当 DA-11 严格等价通过后才启用（`freq.ron` 显式 `enabled: false`）；未通过/未实测时 fallback=`DeferredSettlement`（每 tick 同函数、固定工作量分帧，只推迟完成、不改语义；T-01）；⑦ `EVO` 若开启，仅在 `Background/Periphery` **持久分区**运行（非“离屏”相机语义；〔R0:C-02/SYS-0076〕）。若做不到严格等价，就**保持 `INTEGRATE` 关闭并用 `DeferredSettlement` 延迟结算**，不得用误差界近似替代精算（SS14 3ms 预算+游标模式）。
- **核验状态**：草案 13 文本已读；`01-ashfolk` 前作 bug 由草案 12 转述（二手）；未运行验证，属 `[归纳]`；R0 v0.3 已裁 `INTEGRATE` 默认关 + `DeferredSettlement` fallback（§F-14/R0-DEC-15）。

### D12-09 【新】存档编码：可读文本（JSON/RON）vs 二进制 vs 混合

- **正方（文本）**：Rim-rs 用 `serde_json` 存权威状态，便于 diff/调试/差分 trace；CDDA 用 JSON + 可选 zzip/zstd；Zhulu 用缩进 JSON + gzip（`ZhuluSaveCore.cs:55-86`）；WBMP 复用游戏 zlib JSON；Ashfolk 用结构化 JSON；KeeperRL 的文本配置与二进制存档共用同一 `serialize()`（`07-keeperrl:pretty_archive.cpp:130-290`）。
- **反方（二进制）**：Widelands 用 zip 内多 packet `FileWrite/FileRead`（`binary/*`）；Alice 用自定义二进制 + Zstd 段（`src/gamestate/serialization.cpp:114-125`）；Powder Toy 用 OPS1 头 + bzip2 BSON；Goblin Camp 用 Boost 二进制归档；ALIEN 用 zstd+cereal；Veloren 用 MessagePack/bincode；Thrive 用二进制归档。体积/速度/反序列化更可控，但不可读、必须配套工具。
- **适用边界**：热段（实体/地形/事件）体积大、写读频繁；元数据（存档列表、版本、世界摘要、迁移说明）需可读、可降级；调试/回放需要可检查格式。
- **裁决建议**：**混合**：① 固定二进制头 + TOC（见算法 A4），每段可选“zstd 压缩 + blake3 + 段类型”；② `meta` 段用 UTF-8 JSON（版本、世界名、时间、摘要、内容/生成指纹、迁移 `Assumption`），使菜单不加载全图即可展示（Mindustry `SaveMeta`、Thrive `save_info`、Ashfolk 的 `worlds/states` 分离）；③ 热段用紧凑二进制（推荐 `bincode`/`postcard` 的定长 SoA 列 + 手工版本号；或手写字节平面/RLE），字段顺序由 schema 固定；④ 提供 `wb_save dump --json` 导出与 `verify` 子命令；⑤ 不采用“整对象图 `TypeNameHandling`/裸指针”（DwarfCorp/Goblin Camp 反例），不把 `Math.random`/宿主编辑器状态混入。
- **核验状态**：各项目格式均来自 REPORT/源码回查（已核验）；具体压缩率与体积未实测（草案 13 的 8 MiB 预算为设计目标，非实测）。

## 算法与数据结构速查

> 约定：`TICK_HZ = 10`、`DT_MS = 100`、`TICKS_PER_YEAR = 400`、`世界 1024×1024`、`POP_CAP = 2000 具名 + 20,000 抽象`（取自草案 00/13）。每段伪代码给出可直接转写的类型与参数表。

### A1. 确定性随机：无状态流 + 有状态 PRNG

```rust
// —— wb_core::rng（无外部依赖，全项目统一 SplitMix64；测试向量锁定）——
const GF: u64 = 0x9E37_79B9_7F4A_7C15;
#[inline(always)]
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
#[inline(always)] pub fn splitmix64(z: u64) -> u64 { mix(z.wrapping_add(GF)) }

/// 无状态派生：同 (seed, sys, entity, tick, salt) 必得同流；与遍历顺序无关。
pub fn stream(seed: u64, sys: u16, entity: u64, tick: u64, salt: u64) -> Rng {
    let z = seed ^ splitmix64(sys as u64 + 1);
    let z = splitmix64(z ^ entity.wrapping_mul(GF));
    let z = splitmix64(z ^ tick.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    Rng { s: splitmix64(z ^ salt.wrapping_mul(0x94D0_49BB_1331_11EB)) }
}

pub struct Rng { s: u64 }                 // 有状态流：少量"连续抽签"才用；入档为 (s)
impl Rng {
    pub fn next_u64(&mut self) -> u64 { self.s = splitmix64(self.s); self.s }
    /// Lemire 乘法降偏差：high 32 bit × n >> 32；严格无偏可加一次 rejection（概率 < 2^-32）。
    pub fn below(&mut self, n: u32) -> u32 {
        debug_assert!(n > 0);
        (((self.next_u64() >> 32) as u64 * n as u64) >> 32) as u32
    }
    pub fn chance_permille(&mut self, p: u32) -> bool { self.below(1000) < p }
    /// 24 位定点分数 → [0,1)，只用于表现；裁决用 below()。
    pub fn frac24(&mut self) -> u32 { (self.next_u64() >> 40) as u32 }
}
```

| 参数 | 建议值 | 说明 | 依据 |
|---|---|---|---|
| 算法 | SplitMix64（固定实现，禁混用 wyhash） | 64 位状态、快、易测；`mixing` 常数固定 | 草案 12 §2；`20-powder-toy:src/common/tpt-rand.cpp:12-23`（xorshift128+ 也可，但项目只能选一种） |
| 流键 | `(seed, sys, entity, tick, salt)` | `sys: u16` 来自固定常量表；`entity` 用稳定 ID；`tick` 用逻辑 tick；`salt` 是每个调用点的固定标签 `SaltTag`（**非计数器**） | 草案 12 §2；〔R0:C-02/HASH-01〕；`17-project-alice:src/gamestate/system_state.hpp:890` |
| 多次抽取 | 同 `(sys, entity, tick)` 的多个独立调用点使用**不同固定 `SaltTag`**；同一次调用内多次抽样由 `Rng` 内部状态顺序推进；**无 salt 计数器入档** | 防止“调用顺序变化 → 消耗偏移”；salt 不随世界状态增长 | 〔R0:C-02/HASH-01〕；草案 12 §2 第 3 条（计数器写法 deprecated in R0 v0.2） |
| 概率表示 | 千分比 `u16` 或分数 `num/den`（`den` 为 2 的幂优先） | 严禁 `f32` 随机进裁决；显示用 `frac24` | 草案 02 §5；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56` |
| 锚定测试 | SplitMix64 前 4 个已知输出 + `below(0..=N)` 边界 + 同键 1 万次一致 | 防止未来换算法静默漂移 | 草案 14；`17-project-alice:tests/determinism_tests.cpp:12-28` |
| 存量流 | 有状态 `Rng { s: u64 }` 只用于牌堆/队列等；存档写 `s` | 读档后续抽必须与不读档一致 | `06-rim-rs:crates/rimworld_sim/src/rand.rs:64-83`；`20-powder-toy:src/simulation/Snapshot.cpp:3-45` |

### A2. 固定步长 + 倍速（对 C-02 的实现级补丁）

```rust
// —— 墙钟只决定"何时跑"，逻辑状态只由 tick 决定 ——
const TICK_MS: u64 = 100;                       // 1× = 10 tick/s
const MAX_CATCHUP: [u32; 6] = [4, 8, 16, 32, 64, 128]; // 1×..100× 每帧最多补的 tick 数

fn pump(sim: &mut Sim, wall: &mut WallClock, speed: Speed, budget_ms: u32) {
    let target = ((wall.now_ms * speed.as_u32() as u64) / TICK_MS) as u64;
    let mut n = 0u32;
    let max = MAX_CATCHUP[speed.idx()];
    while sim.tick < target && n < max {
        if speed == Speed::X100 && n > 0 && wall.frame_elapsed_ms() >= budget_ms { break; }
        sim.step();                             // 恰好 1 tick；dt 恒为 100 ms（世界时间）
        n += 1;
    }
    // 100× 跑不完：不补债、不改 dt；记录实际完成数用于 HUD；状态只由 sim.tick 定义
    wall.record_completed(n);
}

// 自动存档：按世界 tick 触发，不按帧/墙钟
fn maybe_autosave(sim: &Sim, every_ticks: u64) {
    if sim.tick > 0 && sim.tick % every_ticks == 0 {
        sim.enqueue(Command::new(AutoloadCounter, CommandKind::AutoSave));
    }
}
```

| 速度档 | 目标 tick/s | 每 tick 墙钟 | 每帧补跑上限（60fps） | 备注 |
|---|---|---|---|---|
| 暂停 | 0 | — | 0 | 不累加 tick；插值冻结；仍响应 UI |
| 1× | 10 | 100 ms | 4（兜底卡顿） | 基准；自动存档/校验点按 tick |
| 2× / 5× / 10× | 20 / 50 / 100 | 50 / 20 / 10 ms | 8 / 16 / 32 | 只改变墙钟推进速度 |
| 25×（默认设计上限） | 250 | 4 ms | 64 | 单步 P95 ≤ 4 ms 时接近满速（草案 13） |
| 100× | 1000 | 1 ms | 128 + 预算停机 | 尽力而为，记录实际完成 tick；不得改变每 tick dt |

- **反例锚点**：`08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`（`.Milliseconds` 余数）；Widelands `src/logic/game.cc:878-881`（自动存档依赖 fps，TODO）；`02-gaia-maker:src/manage_planet.rs:79,160-245`（`FixedUpdate` + `Time<Real>` 自门控）；`13-widelands:src/ai/defaultai.cc:552` 用 `RNG::static_rand` 抖动（非逻辑必需，可接受但不应进入状态）。
- **约束**：`sim.step()` 内部不得读 `Instant::now()` / `SystemTime` / `frame_index` / `thread::current()`；所有定时用 `sim.tick`。

### A3. 状态哈希（StateHash）规范折与覆盖范围

> **口径（R0 v0.3 / M-08-2，取代本文旧称）**：本文旧称 `state_hash` 对应 R0 的 **`world_hash`**——**全图事实哈希**，覆盖改变世界事实的 `Fact`、热层 12 字段、已分配暖层/元素层持久部分、稳定 ID 与定点化字段；排除叙事/派生/诊断类 Fact、槽位/容器顺序与派生缓存；懒分配层按 `C-01/INV-09` 规范化（全零已分配≡未分配；`SPARE4/SPARE7` 恒 0）。**`StateHash`** 是〔R0:C-03/TYPE-17〕的轻量增量哈希（`{tick, world_hash, parts}`；由 `HASH` 系统〔R0:C-02/SYS-0086〕每 50 tick 计算，预算在 `STG-8` 0.15 ms 内）。**节奏**：`StateHash` 每 50 tick/批次后；全图 `world_hash` **只在低频点**计算——存档、回放检查点、失步诊断等，默认每 400 tick 或命令驱动（`HashCadence::{Every(400), OnSave, OnCommand, OnCheckpoint}`）；实测 1024²/20k 实体 23.2 ms（地形 blake3 19.0 ms + 其余 4.3 ms）、2048²/100k 93.7 ms、`PartsHash` 23.6 ms（save-bench【原型实测·开发机】[原型未迁移]；生产 SIMD blake3 约 5–7 ms@1024²【推断】）；**禁止每 50 tick 全图哈希**（帧尖峰；`GATE-09` P99 不计全图 `world_hash` tick，单列 hash 预算；2048² 降频或按块 Merkle 增量）。旧估“1–3 ms/次”作废。

```rust
/// 只吃权威状态 + 稳定 ID + 固定字段序；不吃槽位、HashMap 序、派生缓存、墙钟。
pub fn state_hash(w: &World, domain: &'static [u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(b"WBH1"); h.update(domain); h.update(&w.tick.to_le_bytes());
    h.update(&w.world_id);
    // 1) 名册：按稳定 ID 升序；每行按固定列序写 LE 整数
    for id in w.roster.alive_ids_sorted() { h.update(&id.0.to_le_bytes()); h.update(&w.roster.row_bytes(id)); }
    // 2) 聚落/政权/家庭/建筑：BTreeMap 升序，每行固定列序
    for (id, r) in w.realms.iter()   { h.update(&id.0.to_le_bytes()); h.update(&r.canonical_bytes()); }
    for (id, s) in w.settlements.iter() { h.update(&id.0.to_le_bytes()); h.update(&s.canonical_bytes()); }
    // 3) 地形：按块坐标升序，RLE 归一化字节（同语义必须同字节；全零已分配暖层/元素层块≡未分配，C-01/INV-09）
    for ch in w.terrain.chunks_sorted() { h.update(&ch.idx.to_le_bytes()); h.update(&ch.canonical_rle()); }
    // 4) 进行中的状态机/定时器/队列（所有"将来会改变世界"的东西）
    for (id, job) in w.jobs.iter() { h.update(&id.0.to_le_bytes()); h.update(&job.canonical_bytes()); }
    for ev in w.timers_sorted() { h.update(&ev.canonical_bytes()); }
    // 5) 有状态 RNG 状态（无 salt 计数器；salt 为固定 SaltTag）
    h.update(&w.rng_states_sorted());
    h.finalize().into()
}
```

| 覆盖范围 | 进 `world_hash`？ | 说明 | 先例 |
|---|---|---|---|
| tick、world_id、稳定 ID 高水位 | ✅ | 缺一项会导致读档后 ID 复用 | 草案 12 `world_hash`；`17-project-alice` `get_mp_state_checksum` |
| 名册/聚落/政权/家庭/建筑/库存/工单/事件 | ✅（仅改变世界事实的 `Fact`；诊断/叙事类 `Fact` 不进） | 按稳定 ID + 字段固定序；诊断类 `Fact` 标 `#[mp_checksum_excluded]`（M-08-2/M-08-4、D-23-15） | 草案 12 §10；`06-rim-rs` `SaveGame` 权威字段 |
| 地形（RLE 归一化；12 热层字段 + 已分配暖层/元素层持久部分） | ✅ | 先按 `C-01/INV-09` 规范化再哈希：全零已分配暖层/元素层块≡未分配、保留位/`SPARE4/SPARE7` 恒 0；语义同必须同字节 | `20-powder-toy` `Snapshot::Hash`（`src/simulation/Snapshot.cpp:3-45`）；〔R0:C-01/INV-09〕 |
| 定时器/在途命令/待送消息/生成物队列 | ✅ | “将来会改世界”的状态；`ScheduledOp` 随段 16C | `17-project-alice` `fill_unsaved_data`; 草案 12 段 13；〔R0:C-03/SAVE-16〕 |
| 有状态 RNG（无 salt 计数器） | ✅ | 读档续跑等价的前提；`salt` 为固定 `SaltTag` | `06-rim-rs` `rng: Rand`; Powder Toy `RngState`；〔R0:C-02/HASH-01〕 |
| 派生索引/寻路场/空间桶/缓存 | ❌ | 重建必须幂等 | C12-04；`17-project-alice:tests/determinism_tests.cpp:240-276` |
| 表现层/插值/相机/选中/UI | ❌ | 不进任何哈希；模拟档位 `LOD0–LOD3` 由持久模拟状态决定，渲染 LOD 不参与 | 草案 12；〔R0:C-02/HASH-01〕⑥ |
| LLM 纯叙事文本（评语/史书） | 不进 `world_hash`；进段 21 `narrative_log` 与 `file_hash`（`NarrativeLog` 哈希另计） | 读档不重算，另用内容哈希/整档校验 | `33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-44`；〔R0:C-03/SAVE-21〕 |
| 墙钟、帧号、线程数、速度档 | ❌ | 速度档只改何时 Hash，不改 Hash | 草案 12 D1/D2 |

- **哈希函数**：`blake3`（32 B）用于存档文件/段与 `world_hash`/`StateHash`；调试热路径可用 64 位 `xxh3`/FNV-1a 快速采样（参考 Powder Toy FNV-1a 32 位与 Alice 64 位 checksum），但**发布存档以 32 字节摘要为准**；禁止逐字节 FNV-1a 作存档校验（EV-P14）。
- **采样频率（M-08-2）**：轻量 `StateHash`：每 50 tick（〔R0:C-02/SYS-0086〕）或开发/回放 `--hash-every 1`；全图 `world_hash`：默认每 400 tick 或命令/存档/检查点驱动（`HashCadence`，CI 校验配置）；旧“CI 每 40 tick、正常每 400 tick/4000 tick”建议作废；P99 不计全图 `world_hash` tick。
- **失步报告格式（建议）**：`diverge tick=1234 phase=Adjudicate part=roster entity=Person(8821) a=3f2c… b=91ae…` + 最近 32/64 条同步事件 + 双份状态二进制（`PartsHash` 仅在失配/取证时计算）。

### A4. 存档容器（WBSV 扩展版：头 + 段目录 + 分段哈希 + zstd）

```text
偏移 长度  字段
0    4     magic = "WBSV"
4    2     format_major (结构大版本)
6    2     format_minor (向后兼容的小版本)
8    4     flags (bit0: zstd; bit1: footer_hash; ...)
12   4     header_len
16   16    world_id (u128)
32   32    rule_hash   = blake3(所有影响规则的常量/公式版本)
64   32    content_hash= blake3(每个原型 namespace:id + 影响模拟的字段值，按 id 排序)
96   32    generator_fp= blake3(世界种子 + 生成参数 + 生成器版本 + 选项)
128  8     tick (u64) / 136: epoch / 144: seq
152  8     saved_at_unix_ms (仅元数据，不参与哈希)
160  2     section_count
162  ...   TOC 条目 × section_count:
            { id: u16, version: u16, flags: u16, reserved: u16,
              offset: u64, comp_len: u64, raw_len: u64, section_hash: [u8;32] }
...       sections（每段可独立 zstd；解压后长度 = raw_len；哈希对未压缩字节）
尾    32   file_hash = blake3(从头到尾之前全部字节)
```

> **段号口径（R0 v0.3，替代下方旧段 id）**：上图为研究稿示意；权威段表为〔R0:C-03/SAVE-00..22、SAVE-FOOTER〕（R0 v0.3 §3.4，**段 0–22 唯一**；`world_id/rule_hash/data_hash/clock_rng_root` 分列为段 2/3/4/5，由 TOC 索引）。下表给出本专题研究稿 → R0 现行段表的对照；凡“段 N”一律以 R0 行号为准，不得沿用本专题旧段 id（1/2/12/254 等）。

| R0 段（行号） | 名称 | 内容 / owner（以 R0 为准） | 本专题对应与备注 |
|---:|---|---|---|
| 0（SAVE-00） | `magic` | `"WBSV"` 4 B | 原头部 magic |
| 1（SAVE-01） | `header_toc` | `format_major/minor/flags`、`generator_fp`、可选 meta JSON（世界名/摘要/迁移 `Assumption`/缺失内容清单，菜单只读）、TOC 每条 `{id:u8, version:u16, flags:u32, offset:u64, raw_len:u64, section_hash:[u8;32]}` | 原旧段 1 `meta` + 头/TOC |
| 2（SAVE-02） | `world_id` | `WorldId(u128)` 16 B | 原头部 `world_id` |
| 3（SAVE-03） | `rule_hash` | 规则/构建哈希 `[u8;32]` | 原头部 `rule_hash` |
| 4（SAVE-04） | `data_hash` / `content_hash` | 内容最终态哈希 `[u8;32]`（含影响模拟字段值、Mod 最终 overlay、`freq.ron`、`gen_version` 参数） | 原头部 `content_hash` |
| 5（SAVE-05） | `clock_rng_root` | `tick/epoch/seq/world_seed` 32 B；**原段 17 随机根并入；无 salt 计数器** | 原旧段 2 `clock` + 9 `rng` 的根 |
| 6（SAVE-06） | `id_highwater` | 13 域高水位 ×u64＝104 B（`person, agent, item, job, build, event, settlement, realm, motion, hazard, weather, narrative, mod_cmd_seq`） | 原旧段 3 `ids` |
| 7（SAVE-07） | `roster` | 名册热列 SoA＋冷页表；owner 05/06/20 | 原旧段 4 `roster` |
| 8（SAVE-08） | `kin_edges` | 亲属/关系边（父母、配偶、子女、关系边表）；owner 06/22 | 原旧段 5 `social` 的一部分 |
| 9（SAVE-09） | `custody_reservations` | 容器（`custody` 全量 `Item`/`Location`）＋预留额度表（原段 10 并入）；owner 07 | 原旧段 6 `world_objects` 一部分 |
| 10（SAVE-10） | `chunks_state` | 每 `Chunk` 的模拟模式（`Loaded/Settled/Periphery/Background` 或 `Active/Integrated`）、`last_tick`、`revision`、暖层分配位图、`elem_active`、`elem_backlog`、`active`；不存 `dirty` | 原旧段 11 `chunks_state` |
| 11（SAVE-11） | `jobs_ops` | 工单状态机全字段＋`ops` 窗口（在途 `op` 区间＋最近 `W=4096` 条 `Receipt`，硬顶 65536，按 `op` 升序）；owner 07 | 原旧段 6 `world_objects` 一部分 |
| 12（SAVE-12） | `beliefs` | `BeliefStore` 分页（个人所知）；owner 05/09 | 原旧段 5 `social` 的一部分 |
| 13（SAVE-13） | `outbox` | 待送消息（`deliver_at` 等）；owner 05/08 | 原旧段 8 `events` 的待送消息部分 |
| 14（SAVE-14） | `facts` | `Fact` 分页（按 `EventId` 升序）、事件账本、编年史索引（只存事实/索引；`Narrative` 文本在段 21）；owner 12/22 | 原旧段 8 `events` 的事实部分 |
| 15（SAVE-15） | `transport` | 路线、船只、在途 `Transfer`、商队；owner 08/09 | — |
| 16（SAVE-16） | `world_state` | **16A** 政权（`Realm/Treaty/Motion/Army/Battle/归档`）；**16B** 聚落与经济（`Settlement/Market/GoodMap/库存`）；**16C** 天气与灾害（`WeatherState/WeatherCell[]/Hazards/Embers/ScheduledOp/PowerState`）；**16D** 信仰与神话（`FaithState/Modifiers/Relics/Ruins/DoomRun`）；**16E** 可选世界规则；owner 08/21 | 原旧段 7 `macro` |
| 17（SAVE-17） | `mods` | 已启用 Mod pin（`ModId/version/content_hash/enabled`）、加载拓扑序、依赖图、`SystemId` 分配表（0x8000–0xFFFF）；owner 23 | 原旧段 12 `mods` |
| 18（SAVE-18） | `terrain` | **18A** 热层 `ChunkHot` 16 KiB/块（字节平面 RLE/压缩）；**18B** 暖层 `EcoDynamic`/`TerritoryChunk`（稀疏）；**18C** 元素层 `ElemChunk` 稀疏；**18D** `gen_version`/`gen_t`/`edit_log`（撤销页/编辑账本）/`warm_alloc`；owner 03/04/19 | 原旧段 10 `terrain` |
| 19（SAVE-19） | `patches` | 已应用内容 patch 的来源/顺序/操作摘要/校验（`source_mod, patch_id, target_id, op_kind, content_hash`）；owner 23 | 原旧段 13 `patches` |
| 20（SAVE-20） | `mod_data` | `BTreeMap<ModId, ModData{schema_version:u32, state: BTreeMap<String, Vec<u8>>}>`；未知命名空间原样保留；owner 23 | （原旧段 12 的 payload 部分独立成段） |
| 21（SAVE-21） | `narrative_log` | `Vec<NarrativeRecord{id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source}>`；owner 24；不入 `world_hash` 但进 `file_hash` | 24 章冻结；`briefs`/`meta` 侧车待 R2（R0 §4 Q10） |
| 22（SAVE-22） | `external_inputs` | `{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；大体积可外置，段内留 key 索引与路径校验；owner 24/14 | 24 章冻结；双落点与体积口径待 R2（R0 §4 Q10） |
| 尾（SAVE-FOOTER） | `file_hash` | `blake3` 覆盖段 0–22 全部字节 + 文件长度（原段 19 校验迁此） | 原旧段 254 `checksums` 的 `file_hash` 部分 |

- **R0-OPEN-10 / 子区归属**：R0 v0.3 §3.4 仍列 `corpses`/`meals`/`detritus_pool`/`Ledger` 为“18D 待裁子区（R2 由 04/12 裁归 18D 或 16B）”；M-09 **T-03** 已裁：`Ledger`/`corpses`/`meals`/`detritus_pool` 入 **16B/18B 子区**（`Burns` 按 `C-01/W-04` 稀疏入档），由 12 owner 登记进 R0 §3.4，主进程回写前两处并存时以 T-03 为裁决口径；**T-12**：18D 子区增 `resources`（`OreVein` 侧表，入 `world_hash`）与 `gen_meta`（`WorldHeader` 生成参数）。
- **原子写协议**（参考 Zhulu + Widelands）：
  1. 写 `save.tmp` → `flush` + `fsync(file)`；2. 轮转 `.bak.2←.bak.1←当前`（保留 3 代）；3. `rename(save.tmp → save.wbsv)`；4. `fsync(dir)`；5. 失败则回滚 `.bak.1`。读档/失败隔离：把坏档复制到 `saves/quarantine/<world_id>-<tick>-<reason>.wbsv`，原档不动。
  2. 自动保存前检查剩余磁盘（Widelands `kMinimumDiskSpace=256MB`（`13-widelands:src/logic/filesystem_constants.h:24-25`）），空间不足先告警而不是写半截。
- **为何保留段目录**：固定段序（Widelands、草案 12 原布局）在加段时只能靠版本号分支；段目录让“未知段可跳过、旧段可保留、按需懒读冷段、并行校验”成为可能（Mindustry 区段/自定义块、Thrive 冷热分离、CDDA mapbuffer 懒加载）。**兼容做法**：TOC 段按 id 升序写；旧读者遇到不认识的段按 `flags.unknown_ok` 跳过；`format_major` 变才要求迁移。
- **段哈希**：每段 `section_hash` 让读档可“先验完整性再解码”，并可懒加载未用冷段；`file_hash` 兜底整体篡改。CDDA/Alice 用整体校验和，代价是任何一字节都要全读；段哈希增加 32 B×N 的极小开销。

### A5. 版本迁移链与旧档金样

```rust
pub struct Loaded { pub world: World, pub assumed: Vec<Assumption>, pub from: (u16, u16) }

pub fn load(bytes: &[u8]) -> Result<Loaded, LoadError> {
    let h = parse_header(bytes)?;                                  // magic + 上限 + 长度
    if h.format_major > CURRENT_MAJOR { return Err(LoadError::UnsupportedNewer(h.format_major)); }
    verify_file_hash(bytes, &h)?;                                  // 不通过→隔离，不改原档
    let mut w = decode_sections(bytes, &h)?;                       // 每段 raw_len 上限检查 + section_hash
    structural_validate(&w)?;                                      // 10 项校验（草案 12 §7）
    // 迁移链：v -> v+1 纯函数；只对 major 做；产物写入“迁移后副本”，原档只读
    let from = (h.format_major, h.format_minor);
    for v in h.format_major..CURRENT_MAJOR {
        w = MIGRATIONS[(v - MIN_SUPPORTED) as usize](w, &mut assumed)?;  // 缺失写 Assumption，不静默补
    }
    validate_content_refs(&w, &h.content_hash)?;                    // 名称重映射/缺失哨兵/告警
    rebuild_derived(&mut w)?;                                       // 索引/空间桶/寻路场；幂等
    check_ledgers(&w)?;                                             // 人口/物资/物种守恒
    Ok(Loaded { world: w, assumed, from })
}

/// 每个历史 major 一个夹具；测试同时断言 phase 与哈希。
#[test] fn migrate_fixtures() {
    for (ver, file) in FIXTURES {                 // saves/fixtures/v1/*.wbsv, v2/*.wbsv ...
        let l = load(&std::fs::read(file).unwrap()).expect("fixture must load");
        assert_eq!(l.from.0, ver);
        assert_eq!(state_hash(&l.world, b"sim"), GOLDEN_HASH[file]);
    }
}
```

| 变化类型 | 版本动作 | 例子（项目证据） | 测试 |
|---|---|---|---|
| 加字段（可给默认） | `minor+1`，旧档读缺省并记 `Assumption` | Alice 手写段加字段；KeeperRL `serialize` 分支 | 旧档金样加载后哈希 |
| 字段改名/语义变 | `major+1` + `migrate_vN_to_vN+1` | CDDA `<=31/<40` 分支；KeeperRL `version==1` | 迁移前后语义断言 + 哈希 |
| 内容 ID 改名/拆分 | 数据迁移表，不升结构 major（或随 major） | CDDA `MIGRATION`/`vpart_migration`；Mindustry revision 字段表 | 旧档 ID→新 ID 映射表覆盖测试 |
| 生成器/算法改动 | `generator_fp` 变 + 选项：迁移或拒绝并提示 | Ashfolk `LandChangedDialog` | 指纹不一致弹窗/回退基座 |
| 更高版本存档 | 拒绝 + 提示升级，不尝试猜测 | Alice `try_read_save_file` 版本不等拒绝 | 伪造高版本 → `UnsupportedNewer`，原档不变 |
| 内容缺失（Mod 卸载） | 名称重映射失败 → 哨兵占位 + 告警 + 清单 | Mindustry fallback；SS14 `migration.yml` 到 `null` | 缺失原型加载不崩、清单可查 |

### A6. 回放格式（NWRP v1）与验证器

```text
ReplayHeader（不压缩，定长 + 变长尾）:
  magic[4]="NWRP" | ver:u16=1 | flags:u16 (bit0: 内嵌初始快照为 zstd)
  build_hash:[32]      // 编译器/目标/特性开关哈希；不同构建可拒绝或警告
  content_hash:[32] | rule_hash:[32] | generator_fp:[32]
  tick_hz:u16=10 | dt_ms:u16=100 | ticks_per_year:u16=400
  seed:u64 | start_tick:u64
  initial_snapshot_len:u32 | initial_snapshot[zstd WBSV]  // 可为 tick 0 或中途续录
  header_hash:[32]

Records（每条: len:u32 + payload）:
  tick: u64 | seq: u32 | kind: u8 | payload
   kind=1 Cmd      : CommandKind(bincode) + 参数; seq 去重 (<=last_seq 丢弃)
   kind=2 StateHash: [32] world_hash  // 轻量 StateHash 每 50 tick；全图 world_hash 检查点默认 400 tick 或命令驱动（HashCadence，M-08-2）
   kind=3 Speed    : u8 (仅影响墙钟节奏；不改变状态)
   kind=4 Pause/Resume : u8
   kind=5 End      : u64 end_tick + [32] final_hash
```

```rust
pub fn verify_replay(r: &ReplayFile) -> Result<(), Diverge> {
    let mut sim = load_embedded_snapshot(&r.header)?;          // 同一 wb_save 管线
    sim.assert_rules(&r.header)?;                               // 构建/内容/规则哈希不符→警告/拒绝
    for rec in &r.records {
        while sim.tick < rec.tick { sim.step(); }               // 恰好推进到命令归属 tick
        match rec.kind {
            Cmd => { sim.apply_command(rec.cmd.clone())?; }     // 经命令队列；seq 去重
            StateHash => if state_hash(&sim.world, b"sim") != rec.hash {
                let d = first_diverge(&sim, rec.tick);           // phase/entity/字段位置
                dump_desync(&sim, &r.header, d, rec.tick)?;      // 双方状态 + 最近 32 条同步事件
                return Err(d);
            },
            Speed => sim.wall_speed = rec.speed,
            End => { assert_eq!(state_hash(&sim.world, b"sim"), rec.final_hash); return Ok(()); }
        }
    }
    Err(Diverge::Truncated)
}
```

| 字段 | 为什么必须有 | 来源证据 |
|---|---|---|
| `build_hash`/平台 | 跨构建/跨平台打开回放会致命，先告警/拒绝 | Alice 自研数学；Ashfolk 仅同 V8；`17-project-alice:tests/determinism_tests.cpp:77-91` |
| `initial_snapshot` | “回放=从同一初始档重放”，消除启动差异；中途续录可只带快照 | `13-widelands:src/logic/replay.cc:201-268`（先存再重载） |
| `tick + seq + kind` | 命令按 tick 归属、seq 去重、类型可扩展 | 草案 12 §5；`17-project-alice:src/gamestate/commands.cpp:6120-6165` |
| 周期 `StateHash` / 低频 `world_hash` | `StateHash`（每 50 tick 轻量增量）用于校验与首分歧定位、联机 OOS；全图 `world_hash` 仅在回放检查点/存档/失步诊断（默认 400 tick 或命令驱动，M-08-2） | `13-widelands:src/logic/game.cc:147-182`；`17-project-alice:tests/determinism_tests.cpp:95-119`；〔R0:C-03/TYPE-17、C-02/SYS-0086〕 |
| 压缩 | 命令日志小，快照用 zstd；长录像可按 tick 分帧 | `12-mindustry` FastDeflater；`17-project-alice:src/gamestate/serialization.cpp:114-125` |
| 关键帧（Should） | 拖动/快进需要每 N tick 快照 | Powder Toy 全量 `Snapshot`；Thrive 存档缩略图分离 |
| 拒绝策略 | 版本/构建/内容不符时明确失败，不假装成功 | 草案 12 §10；Mindustry `Unknown revision` 抛错 |

- **录制范围**：所有外部输入（神力、笔刷、建筑计划、暂停/倍速、读档/换世界、脚本/LLM 已裁决结果）统一为 `Command`；AI 与天气等由种子派生，不入日志；若某外部事件（例如 LLM 返回）影响状态，录其“裁决后的命令”与 `ExternalInput`（24 章冻结，段 22 `external_inputs`〔R0:C-03/SAVE-22〕；`Narrative` 文本进段 21 `narrative_log` 且不入 `world_hash`、进 `file_hash`，12 章 D-12-06）。**禁止**把“每帧实际跑了几 tick”写入日志作为状态输入（它来自墙钟，不决定状态）。
- **失步取证包**：`diverge.json`（tick/phase/entity/字段/两侧哈希/构建/内容哈希）+ `a.state`/`b.state`（`wb_save` 格式）+ 最近 32 条同步事件（事件 ID + 载荷）——对齐 Widelands `.wse` 与 Alice OOS 报告；文件名示例 `desync-<world_id>-<tick>.zip`。

### A7. 增量/脏快照存档（P2 可选，必须带全量基线）

```rust
/// 仅在“已存在同 world_id、同 rules/content/generator 指纹、且 tick 连续”的上次存档时走增量；
/// 否则自动退回全量。每个周期（如每 10 次自动保存）强制一次全量基线。
pub fn save_incremental(w: &World, prev: &Manifest, dirty: &DirtySet) -> SavePlan {
    if prev.world_id != w.world_id || prev.rules != rule_hash(w)
        || prev.content != content_hash(w) || prev.gen_fp != generator_fp(w)
        || w.tick < prev.tick { return SavePlan::Full; }
    let mut plan = SavePlan::Delta { base_tick: prev.tick, base_seq: prev.seq };
    for ch in dirty.terrain_chunks() { plan.push(Section::TerrainChunk { idx: ch.idx, rle: w.chunk_rle(ch) }); }
    for id in dirty.entities()        { plan.push(EntityUpsert { id, row: w.row(id) }); }
    for id in dirty.removed_ids()     { plan.push(EntityRemove { id }); }
    for ev in w.events_since(prev.tick) { plan.push(EventAppend { ev }); }
    plan.push(Clock { tick: w.tick, seq: w.next_seq }).push(StateHash(state_hash(w, b"sim")));
    plan
}
```

| 机制 | 规则 | 依据 |
|---|---|---|
| 变更追踪 | 地形按 32×32 块脏位图；实体按写入入口置脏集（稳定 ID）；事件按 `event_id > prev.event_id` | 草案 12 `Change::{Terrain,Owner,Upsert,Remove}`；`01-ashfolk` 行位图/活跃集；`18-cataclysm-dda:src/level_cache.h:135-165` 版本号脏缓存 |
| 基准校验 | `world_id/seq/tick/rules/content/generator` 全等才允许增量；`prev_seq` 必须等于视图已应用 `seq`，否则请求全量 | 草案 12 `BatchHeader.prev_seq`；WBMP `Epoch` 门控（`34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-279`） |
| 滚动全量 | 每 N 次自动保存强制全量；维护 `Manifest` 链；缺一期则全量 | WBMP 30 秒滚动全量/roster 对账（`34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2453-2528`） |
| 安全合并 | 补丁合并禁止 `IgnoreAndPopulate`（会重置缺省字段、列表追加翻倍），必须 `Replace + Include` | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:1871-1893` |
| 默认策略 | **P0 全量；P2 才开增量**；先拿 profile 证明全量保存超过预算（草案 13 默认档 ≤8 MiB、小档 ≤2 MiB） | 草案 13 存档预算表 |

### A8. 确定性并行归约（顺序保持）

```rust
pub fn run_parallel_phase<T: Send>(
    world: &World, part_count: usize, budget_ms: u64,
    f: impl Fn(&World, usize) -> Vec<T> + Sync,
) -> Vec<T> {
    // 1) 只读并行：每个分区只写私有 Vec；分区由 entity_id % part_count 决定（编译期常量）
    let parts: Vec<Vec<T>> = (0..part_count).into_par_iter()
        .map(|p| f(world, p))
        .collect();                         // rayon 的 indexed collect 保持分区序（必要时再按分区号显式重排）
    // 2) 有序合并：产物自带唯一 OrderKey；排序后由单写者串行提交
    let mut all: Vec<(OrderKey, T)> = parts.into_iter().enumerate()
        .flat_map(|(p, v)| v.into_iter().map(move |t| (t.key(p), t)))
        .collect();
    all.sort_unstable_by(|a, b| a.0.cmp(&b.0));      // OrderKey 唯一 ⇒ 与输入序无关
    all.into_iter().map(|(_, t)| t).collect()
}
// OrderKey = (tick, phase, priority, stable_id, salt)；Widelands 的 pairid 即此思想的特例。
```

| 规则 | 说明 | 反例/依据 |
|---|---|---|
| 并行段只读世界 | 共享 `&World`；不允许 `&mut` 共享、`RwLock` 写、`static mut` | `17-project-alice` 串行→并行块→串行提交；`05-stella-dei:src/simulation/planet.zig:791` 并行读改写入邻居错误 |
| 私有缓冲分区按稳定哈希 | `part = stable_id_hash % P` 或空间块；不可按槽位/线程号 | 草案 12 §3（分区由 entity_id % PARTS） |
| 合并不做浮点归约 | 浮点 `sum()`/`reduce()` 结果依赖分块；须用整数定点或固定树 | 草案 02 §5；`17-project-alice:tests/determinism_tests.cpp:36-75`（结合律测试） |
| 随机在分区内用无状态键 | `stream(seed, sys, entity, tick, salt)`；不得共享一个 `Rng` | 草案 12 §2；`17-project-alice:src/gamestate/system_state.cpp:5592-5627` |
| 空间边界写入 | 块边界只读邻居快照 + 自己写自己（owner-computes）；或双缓冲读旧写新 | `02-gaia-maker:src/planet/heat_transfer.rs:53-102`；`14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.LINDA.cs:11-40` |
| 调试断言 | 同一阶段 `threads=1` 与 `threads=8` 产物 `OrderKey` 序列逐项相等 | 草案 14 L4；`17-project-alice:tests/determinism_tests.cpp:95-119` |

### A9. 分频/错峰与累计 dt（避免“跳帧改行为”）

```rust
/// 错峰相位：用稳定 ID 的哈希；不得用运行时 rand 或线程号。
#[inline] fn phase(id: u64, period: u32) -> u32 {
    (splitmix64(id ^ 0xD1B5_4A32_D192_ED03) % period as u64) as u32
}
/// 慢系统：每 period 个 tick 跑一次，把 dt 累计成 period*DT 传入，而不是丢弃。
fn tick_slow(sim: &mut World, sys: u16, period: u32) {
    for ch in sim.chunks_by_phase(sys, period) {          // 按 (chunk_id + tick) % period
        let dt_ticks = period;                            // 世界时间单位
        sys_run(sim, sys, ch, dt_ticks);
    }
}
// 反例：每 10 tick 只做一次“单 tick 量”的更新（速率变 1/10）；或存 0.1% 概率但 dt 丢失（16-veloren 累计 dt 正确）。
```

| 项 | 建议 | 依据 |
|---|---|---|
| 错峰键 | `hash(stable_id, salt) % period`，偏移可存档也可纯函数重算 | `06-rim-rs` `hash_offset(id_number, period)`；`01-ashfolk` 行分片 |
| 累计 dt | 周期 `P` 的慢系统传 `dt = P × 100 ms`（或按需要缩放）；随机概率按 `dt` 折算 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-149`（累计 10 tick dt） |
| 错峰与热点 chunk | 热块精算不能用“相位抽样”跳步，见 D12-08；`INTEGRATE` 默认关（`enabled=false`，〔R0:C-02/SYS-0018〕），严格等价（DA-11 同 tick `world_hash` 相等）通过后才启用，未通过 fallback=`DeferredSettlement` | 草案 13 §5；R0 v0.3 §F-14/T-01 |
| 上限 | 每 tick 预算/游标（SS14 3ms、Mindustry 12ms）只影响“何时算完”，不影响结果 | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-700` |

## 选型决策树 / 决策矩阵

### 场景决策树

```text
Q1 是否需要“同输入可重放 / 读档后继续等价 / 联机验证”？
├─ 否（纯原型、无存档要求）→ 仅定 tick + 版本头 + 基本存档；不投入迁移/回放（但别把随机写死）
└─ 是 → Q2 目标平台/规模？
   ├─ A. 单机 ≤512²，1–2 平台 → DetL1 确定性 + 全量二进制 WBSV + 命令日志回放（同机构建）+ 最小迁移框架
   ├─ B. 单机 1024² 默认档（《新世界盒》目标）→ A + 段目录/分段哈希 + 冷热分离 + RLE/zstd + 自动存档挂 tick
   │      + 迁移夹具 + D1–D9 不变量 + `--replay --verify` + 损坏/篡改注入
   ├─ C. 大规模/多人 → 先做 B；联机选“单权威主机 + 事件镜像 + 按需快照交接四件套 + Epoch”
   │      （不要先锁步；锁步需 DetL2 跨平台哈希通过 + 周期 StateHash + desync dump）
   └─ D. Web/GPU/无头服务端 → CPU 权威（或 WASM worker 同构确定性）+ GPU 只做视觉层
          + 内容/版本由服务端固定；不使用 GPU 纹理当权威状态
```

### 方案对比矩阵（对《新世界盒》）

| 维度 | 方案 A：草案 12 原始（二进制 19 段 + 无状态流 + 裁决键） | 方案 B：全文本 JSON（Rim-rs/CDDA 风） | 方案 C：极简种子+差分（Ashfolk 风） | 方案 D：全定点 DetL3 | 方案 E：服务端权威快照（Mindustry/WBMP 风） |
|---|---|---|---|---|---|
| 同构建同平台逐字节（DetL1） | ✅ 设计即保证 | ⚠️ 需禁 HashMap/浮点，文本层易漏 | ⚠️ 只在生成器锁定下成立 | ✅ | ❌ 不要求（客户端不重算） |
| 跨平台 DetL2 | ⚠️ 裁决整数化后可达，需查表/自研数学 | ⚠️ 同左 | ❌ 跨浏览器数学未处理 | ✅（但表达力/成本差） | ❌ 不要求 |
| 存档体积/速度 | ✅ 二进制+压缩最优 | ⚠️ 1024² 实体图体积大、解析慢 | ✅ 最小（但生成器一变就坏档） | ✅ | ⚠️ 带宽随实体数增长 |
| 可调试/可检查 | ⚠️ 需要 `dump --json` 工具 | ✅ 直接可读 | ✅ | ⚠️ 定点难读 | ✅ 协议可抓包 |
| 版本迁移/Mod | ✅ 段目录+版本链+内容名重映射 | ⚠️ 默认值易被当迁移（反例多） | ❌ 指纹拒绝、不迁移生成器 | ⚠️ 需另设计 | ⚠️ 依赖宿主/协议版本 |
| 回放 | ✅ 命令日志+哈希（需补文件格式） | ✅ 可直接录 JSON 命令 | ❌ 无回放格式 | ✅ | ❌ 需另录消息流（SS14 模式） |
| 多人 | ⚠️ 依赖 DetL2；可用权威主机 | ⚠️ 同左 | ❌ | ⚠️ | ✅（但主机迁移/带宽另算） |
| 实施成本 | 中（1 人周级基础设施 `[推断]`） | 低起步、高维护 | 低起步、高事故风险 | 高 | 高（事件钩子/对账） |
| 综合建议 | **采纳为主干**（含本专题补丁） | 仅作 `meta`/调试导出 | 仅作 P2 超大图选项（带指纹+基座） | 仅热点定点 | **P1 联机首选** |

### 场景 × 机制勾选矩阵

| 机制 | 512² 原型 | 1024² 单机（默认） | 2048² / 多人 | Web/GPU |
|---|---|---|---|---|
| 固定 tick + tick 计倍速 | ✓ | ✓ | ✓ | ✓ |
| 无状态 RNG 流 + 有状态入档 | ✓ | ✓ | ✓ | ✓ |
| OrderKey + 稳定 ID tie-break | ✓ | ✓ | ✓ | ✓ |
| 段目录 + 分段哈希 + zstd | ⚠️ 可先固定段 | ✓ | ✓ | ✓ |
| 内容名重映射 + 内容指纹 | ⚠️ 少量内容可后补 | ✓ | ✓ | ✓ |
| 迁移链 + 旧档金样 | ⚠️ 最小版本头 | ✓ | ✓ | ✓ |
| 回放文件格式 + `--verify` | ✓（命令日志最小版） | ✓ | ✓（另含联机校验） | ✓（服务端权威时录消息流） |
| 增量/脏快照存档 | ✗ | ⚠️ P2 | ⚠️ P2（先全量基线） | ✗ |
| 跨平台 DetL2（自研数学/定点） | ✗ | ⚠️ 设计预留 | ✓（若锁步） | ⚠️ WASM 同构时天然近 DetL1 |
| 权威主机事件镜像 + 快照交接 | ✗ | ✗ | ✓（P1） | ✓（19 的语义下行） |
| 预测/回滚 | ✗ | ✗ | ⚠️ 本项目不建议 | ✗ |

## 避坑清单

| # | 坑 | 现象/后果 | 代表项目证据 | 规避做法 |
|---|---|---|---|---|
| 1 | 用 `serde(default)`/缺字段静默忽略当迁移 | 旧档能读、新字段全是默认，语义错误不可见；`version` 不变造成“看似兼容” | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:60-124`；`02-gaia-maker` RON 冗余静默忽略 | 显式版本链 + `migrate()` + `Assumption` 记录；反序列化层禁 default 兜底 |
| 2 | 内容引用存运行时下标 | Mod/更新一改下标全错，存档不可跨数据 | `06-rim-rs` `DefId` 存表下标（`sim/save.rs:8-10`）；`09-goblin-camp` 部分索引整数化 | `namespace:id` 字符串表 + 读档重映射 + 缺失哨兵（Mindustry content header） |
| 3 | 全局/未入档随机 | 读档后随机序列改变；回放分叉 | `07-keeperrl:util.h:888`（时间播种、不入档）；`02-gaia-maker:src/planet/sim.rs:97`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:182`；`21-sandspiel` `Math.random`；`04-songs-of-foss` 存档无 RNG | 统一 `wb_core::rng` 无状态流；有状态流入档；CI 禁 `thread_rng`/`Math.random`/`SystemTime` |
| 4 | 只存 `UnityEngine.Random.state` 却混用多套随机 | 只恢复其中一套，另一套继续漂移 | `11-porcupine-fork`（`Random`/`System.Random`/`UnityEngine.Random` 混用） | 单一随机抽象 + 禁止绕过；lint |
| 5 | 种子+差分无指纹/无基座 | 生成器一改，旧档编辑“贴到新地形” | `01-ashfolk:docs/plan.md:80-101`（0.6.4 河流事故）；`src/simulation/saved-world.ts:335-344` | 内嵌压缩基础层；若用差分必带 `generator_fp`+玩家知情 UI+回退基座 |
| 6 | 版本不符直接清空玩家可见数据 | NPC/关系/历史全部重置，玩家投入归零 | `16-veloren:rtsim/src/data/mod.rs:37`（CURRENT_VERSION=11 清空）；`33-zhulu-rebuild` v<5 硬切；`06-rim-rs` 直接拒绝 | 只对纯缓存硬切；玩家可见数据必须有迁移或只读降级；拒绝时保留原档并提示 |
| 7 | 非原子写/无备份/写爆盘 | 崩溃或磁盘满留下半截档，唯一存档损坏 | Widelands `13-widelands:src/logic/generic_save_handler.cc:28-82,117-190`、`13-widelands:src/logic/filesystem_constants.h:24-25`（256MB 保护）；Zhulu `ZhuluSaveCore.cs:89-158`（正例） | `.tmp`→`fsync`→`rename` + 3 代备份 + 剩余空间检查 + 坏档隔离 `quarantine` |
| 8 | 整对象图 + `TypeNameHandling.Auto`/裸指针 | 反序列化类型绑定宿主程序集；Boost 裸指针需读档后重连；改字段极易漏 | `08-dwarfcorp` SaveJson；`09-goblin-camp:Source/Config/Serialization.cpp:255-258`（Translate/ProvideMap）；`11-porcupine-fork` 静态原型直引 | 只序列化 DTO/SoA 列；引用用稳定 ID；读档显式重建；不序列化“原型对象本身” |
| 9 | 手写序列化写漏/只写首键 | 多参数家具只剩第一个；Stats 写进 Needs；读档丢进度 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`；`Character.ToJSon`；`11-porcupine-fork` `JobManager` 不入档 | 每段实现 `canonical_bytes` + 往返测试（save→load→save 字节/哈希相等）+ 字段清单生成 |
| 10 | 内容指纹只哈希名字 | 改字段值（伤害/价格/速度）不触发告警，旧档按新规则跑 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:92-124`（FNV-1a over defName only） | 指纹含所有模拟相关字段值（排序后规范序列化）；`rule_hash`/`content_hash`/`generator_fp` 三分 |
| 11 | 依赖 `HashMap`/指针序/不稳定排序 | 同分不同选、跨机结果不同；`HashSet` 迭代顺序改变任务选择 | `08-dwarfcorp` `TaskManager.GetBestTask`；`13-widelands` `economy.cc:998,1052` `std::map<Request*>` 指针序 `[推断]` | 全部顺序敏感集合用 `BTreeMap`/排序 `Vec` + 显式 `OrderKey`；lint 禁用 `HashMap::iter` |
| 12 | 用帧间隔/真实毫秒/渲染帧驱动规则或自动保存 | 帧率/倍速/卡顿改变世界；自动存档时机不可复现 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71`；`13-widelands:src/logic/game.cc:878-881`（TODO）；`02-gaia-maker:src/manage_planet.rs:79,160-245`；`13-widelands` `lua_globals.cc:474-479` `ticks()` 返真实毫秒 | 逻辑只读 `sim.tick`；自动存档/冷却/定时事件挂 tick；`Instant/SystemTime` 列入模拟禁用 API |
| 13 | 浮点数学/跨平台 libm/浮点累加进裁决 | 同种子不同平台/不同优化级别结果不同；`f32` 尾数长期累加失真 | `17-project-alice:tests/determinism_tests.cpp:77-91`；Ashfolk 仅同 V8（`docs/roadmap.md`）；`22-sands-of-rust` `f32 timeStep mod 4` `[推断]` | 裁决整数/定点；禁 `sin/cos/exp/pow` 于规则；必须时查表或自研/钉版 `libm`；并行禁浮点归约 |
| 14 | 回放=重跑但前提不成立；或回放录了帧级信息 | 回放与实机不一致；跨版本/跨构建播放直接分叉 | `12-mindustry`（无回放，自认非确定）；`04-songs-of-foss` README 声称的多人校验查无实现 | 回放前校验 `build/content/rule/gen` 哈希；录 tick 级命令 + 周期 StateHash；`--verify` 门禁 |
| 15 | 存档不包含“进行中”的状态（命令/任务/计时器/LLM 输出） | 读档进行中任务全丢；LLM 评语读档后翻变；pending 编辑与快照不同步 | `11-porcupine-fork` `JobManager` 不入档；`01-ashfolk` `#hasPendingEdits` 返回 `null`（正例）；`33-zhulu-rebuild` `LlmCommentStore.cs:25-44`（评语入档） | 存档前 `flush`/等空闲；把命令队列/outbox/定时器/工单/叙事结果全列入段表；`snapshot()` 在 pending 时返回 busy 或先冲刷 |
| 16 | 周期全量快照重载当兜底；或每帧全量 Actor JSON | 整世界重载打断操作/卡顿；带宽打满；客户端落后数分钟 | `34-worldbox-multiplayer`（`PeriodicSnapshotSeconds=0`；旧版每秒全量 JSON 的教训） | 事件+差分+滚动对账；按需快照走 `Mark/缓冲/重放/Epoch`；限流轮转 |
| 17 | 把宿主 `custom_data`/引擎容器当复杂状态权威 | 读档时序不可靠→状态消失/串档；字段位置协议易错位 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158`（事故注释）；`35-dfhack` 旁路无版本 | 自有快照为权威；宿主只存 `world_id` 指针；旁路文件也必须带 schema 版本 |
| 18 | 读外部/上传存档无防护 | 路径穿越、超大文件 OOM、撕裂读、阻塞主线程 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104` | 路径规范化包含判定、stat-before-open、大小上限、撕裂读检测、解析离主线程、加载编组主线程 |
| 19 | 旧类型分支/双轨长期堆积 | “legacy mess”的 if 链、历史 type 分支、双物理路径，越改越不敢动 | `12-mindustry` `BuildingComp.writeBase/readBase` + `TypeIO.writeController`（type 4/6/7/8/9）；CDDA `savegame_json.cpp` 大量版本分支；Powder Toy `PSv/fuC` 旧格式 | 用段目录/每段版本/TLV/位图；旧段只读不写；设淘汰版本窗口并在窗口外硬切（需产品决策） |
| 20 | 快照/历史漏掉“非模拟但影响体验”的状态 | 读档后画面全灰/重力开关丢失/任务状态重置 | Powder Toy `Snapshot` 不含牛顿引力开关（`Editing.cpp:76-78` TODO）；`11-porcupine-fork` 读档后 `CanSee` 全 false `[推断]` | 显式“存档字段清单”评审（规则开关、可见性、选择态、叙事）+ 读档截图/冒烟测试 |

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 落点沿用草案 crate 划分：`wb_core::rng`、`wb_core::order`、`wb_sim::step`、`wb_save`、`wb_headless`（`草案:12-确定性存档与重放.md:1-4`）。工作量为人日估算（单人、含测试），风险为“改错代价/不确定性”。

### Must（P0，M1–M3 必须完成）

| # | 动作 | 技术方案（可直接落地） | 参考项目与锚点 | 预估工作量/风险 |
|---|---|---|---|---|
| M1 | 落《确定性规则手册》+ 机器门禁 | 一页纸：DetL1 目标、固定 10 tick/s、整数裁决、浮点只做表现、禁 `HashMap::iter`/`thread_rng`/`SystemTime`/`Instant`/`sin/cos/exp/pow`（模拟 crate）；`#[deny(clippy::disallowed_methods)]` + 自定义 lint + 代码评审清单 | `草案:02-技术栈与架构.md:187-194`；`06-rim-rs` §7.2；`w04-widelands-site:page-61.txt:24-54`；`13-widelands` `economy.cc:856-878` | 1–2 人日 / 低 |
| M2 | `wb_core::rng` 无状态流 + 有状态 `Rng` + 锚定向量 | 按 A1 实现 `splitmix64`/`stream`/`below`/`chance_permille`/`frac24`；测试向量表（前 4 个输出 + `below` 边界 + 同键一致）；`SystemId` 常量表（现为 74 行，含 `0x008B–0x0094`）；`salt` 用固定 `SaltTag`（**无 salt 计数器入档**，〔R0:C-02/HASH-01〕） | `17-project-alice:src/gamestate/system_state.hpp:890`、`tests/determinism_tests.cpp:12-28`；`03-worlds:Terrain/TerrainCell.cs:960-991`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56`；`06-rim-rs:crates/rimworld_sim/src/rand.rs:64-83` | 2–3 人日 / 低 |
| M3 | 固定步时钟 + 命令队列（seq 去重）+ `OrderKey` + 发布三缓冲 | 按草案 12 §1–§5；`pump()` 用 A2（tick 计倍速、自动存档挂 tick）；`Command{seq,kind}`；命令时间戳；`BatchHeader{world_id,epoch,seq,prev_seq}`；`ArcSwap` 发布只读帧 | `草案:12-确定性存档与重放.md:29-47,156-211`；`17-project-alice:src/gamestate/commands.cpp:6120-6165`；`06-rim-rs` `app/main.rs:116,235-241`；`14-space-station-14` `GameLoop.cs:140` | 4–6 人日 / 中（与调度器耦合，需联调） |
| M4 | `wb_save` v1 容器 + 段目录 + 分段 blake3 + zstd + 原子写 + 3 代备份 + 坏档隔离 | 按 A4：`WBSV` 头/`TOC`/每段 hash/`file_hash`；`meta` 用 JSON；热段二进制；`save.tmp→fsync→rename`；`.bak.1/.bak.2`；读失败复制 `quarantine/`；菜单只读 `meta` | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158`；`12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88`；`20-powder-toy:src/client/GameSave.cpp:466-606`；草案 12 §6 | 5–8 人日 / 中 |
| M5 | 稳定内容 ID + 三分指纹（`rule_hash`/`content_hash`/`generator_fp`） | 原型表用 `namespace:name`（或 intern 字符串表写头）；`content_hash` 覆盖影响模拟的字段值（排序规范序列化）；读档按名重映射；缺失内容 → 哨兵 + 告警 + 清单 | `12-mindustry:…SaveVersion.java:627-676`；`08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`；反例 `06-rim-rs` `sim/save.rs:92-124` | 3–5 人日 / 中（需先定内容 schema） |
| M6 | 迁移链框架 + `Assumption` + fixture 测试 | `format_major/minor` + 每段 `version`；`MIGRATIONS[v]` 纯函数；`Loaded{assumed}` 展示；`saves/fixtures/vN/*.wbsv` 金样哈希；高版本拒绝；`serde(default)` 禁入存档结构 | 草案 12 §8；`18-cataclysm-dda:src/savegame.cpp:84-160`；`23-thrive:doc/saving_system.md:16-160`；`25-fantasy-map-generator:src/services/io/auto-update.ts:131-176` | 3–4 人日（框架）/ 每个迁移另计 / 风险：旧分支累积 |
| M7 | 回放格式 NWRP v1 + `--replay --verify` + 失步 dump | 按 A6：头（build/content/rule/gen 哈希）+ 初始快照 + tick/seq 命令 + 轻量 `StateHash`（每 50 tick）+ 全图 `world_hash` 检查点（默认 400 tick 或命令驱动 `HashCadence`，M-08-2）+ `ExternalInput`（段 22）+ End；`first_diverge` 定位 tick/phase/part/entity；`desync-*.zip`；CI 录 2000 tick 回放验证 | `13-widelands:src/logic/replay.cc:53-56,201-268`；`17-project-alice:tests/determinism_tests.cpp:95-119`；草案 12 §10；`14-space-station-14` `IReplayRecordingManager.cs:29`（消息流对照） | 4–6 人日 / 中 |
| M8 | 存档/确定性测试矩阵（提交级） | D1 threads 1/8、D2 batch 1/2/5、D3 意图逆序、D4 槽位交换、D5 逐步=成批、D6 存读续跑、D7 篡改检出、D8 短动作保留、**D9 镜头/热块不变性**；存读往返字节/哈希相等；损坏/截断/高版本注入 | 草案 12 §0、§10；草案 14 §5；`03-worlds:Assets/Scripts/Tests/SaveLoadTest.cs:15-80`；`13-widelands` `regression_test.py`；`26-worldengine` RNG 锁 | 5–8 人日 / 低–中（长程用例时间成本高） |
| M9 | 派生重建清单 + `fill_unsaved` 幂等 + 存档前 `forget_unsaved` | 文档化重建顺序；每 tick/每测试断言重建前后哈希不变；保存前清理临时缓存（候选列表/搜索 tick/缓存 mood）；`snapshot()` 在 pending 时返回 busy | `17-project-alice:tests/determinism_tests.cpp:240-276`；`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:133-152,199-253`；`02-gaia-maker:src/saveload.rs:57-189` | 2–3 人日 / 低 |
| M10 | 进行中状态全部入档（命令/outbox/定时器/工单/叙事结果） | 段表（A4）中列出；`Sim::snapshot()` 前 `flush_pending()`（命令/编辑/路径）；LLM 评语/史书入 `events` 或 `narrative` 段，不重算 | `01-ashfolk:src/game/game-session.ts:132-145`（`GameSession.saveWorld` 先 `whenIdle/update(0)`）、`src/simulation/simulation.ts:272-278,340-343`（`#hasPendingEdits` 时 `snapshot()` 返回 `null`）；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:25-44`；反例 `11-porcupine-fork` `JobManager` 未存 | 2–3 人日 / 低（前提是系统状态机可序列化） |
| M11 | 自动存档与周期事件挂 tick；暂停/读档不漂移 | 自动存档排队为固定 `tick % N == 0` 的命令；暂停冻结 tick；读档后时间由 `clock` 段恢复（无墙钟累加器）；存档时间戳只进 `meta` | `15-ss14-docs:…prediction-guide.md:433-507`；`13-widelands:src/logic/game.cc:878-881`（反例）；`17-project-alice:system_state.cpp:4937-5570` | 1–2 人日 / 低 |
| M12 | 读档安全与失败原子性 | 先解码到临时 `World`，全部校验通过再 `mem::swap`；失败不覆盖当前世界/原档；损坏隔离；外部存档走路径包含+大小上限+撕裂读检测 | 草案 12 §7；`32-worldbox-mcp:…SaveFileReader.cs:43-104`；`33-zhulu-rebuild:ZhuluSaveCore.cs:164-242` | 1–2 人日 / 低 |

### Should（P1）

| # | 动作 | 技术方案 | 参考 | 工作量/风险 |
|---|---|---|---|---|
| S1 | 修订《草案 12》为“可执行实现稿” | 在 §6 加 TOC/每段版本/每段 hash/`checksums` 段/`chunks_state` 段；§10 加 NWRP 文件格式与 `--verify`；§0 加 D9（镜头/热块不变性）；§8 加迁移夹具与 source 表；补“文本 vs 二进制”说明与 `wb_save dump --json` | 本专题 A4/A6/D12-08；`草案:12-确定性存档与重放.md:256-309,420-446` | 1–2 人日 / 低 |
| S2 | 增量/脏快照存档 | 按 A7：`DirtySet`+`Manifest`+滚动全量；默认关，profile 显示全量保存 >预算再开；补丁合并 `Replace+Include` | `34-worldbox-multiplayer:MirrorManager.cs:1871-1893,2453-2528`；`01-ashfolk` 行位图/脏区 | 5–8 人日 / 中（一致性风险高，必须有哈希校验） |
| S3 | 回放关键帧/拖动 + 叙事与模拟双哈希 | 每 N tick 存可选快照；`world_hash` 只含模拟事实（不含 `narrative_log`），`NarrativeLog` 哈希/`file_hash` 校验评语/史书（段 21）；回放 UI 用关键帧跳转 | Powder Toy `Snapshot`；`33-zhulu-rebuild` 评语入档；`14-space-station-14` `PrototypeCache` 差异；〔R0:C-03/SAVE-21〕 | 3–5 人日 / 中 |
| S4 | `wb_save` 调试/巡检工具 | `dump --json`、`verify`、`--diff a b`（首个不同 tick/字段）、段懒加载、冷热分离（传记/事件页 4KiB） | 草案 12 §6 冷热分离；`18-cataclysm-dda:src/mapbuffer.cpp:114-365` 懒加载 | 2–4 人日 / 低 |
| S5 | 内容数据迁移表（obsoletion/migration） | RON 表 `{old_id → new_id | null | {to, fields}}`；加载期应用并记录；与 `migration.yml` 思想一致 | `18-cataclysm-dda:src/item_factory.cpp:4694`；`14-space-station-14:Resources/migration.yml:1`；`12-mindustry` revision | 2–3 人日 / 低–中 |
| S6 | 跨平台 DetL2 逐步达标 | 模拟内禁超越函数；需要时查表/自研 + 与 libm 误差测试；位置/概率热点定点化（全定点仅热点，`DetL3`）；CI 两个平台跑同种子 2000 tick 对比 `world_hash`/`StateHash` 并记录差异 | `17-project-alice:tests/determinism_tests.cpp:77-91`；`01-ashfolk` roadmap；`draft 02:189-194` | 按需 5–15 人日 / 风险中（不能阻塞主线） |
| S7 | 确定性并行阶段 | 按 A8：分区并行只读 + 私有缓冲 + OrderKey 合并；benchmark `threads 1 vs 8` 哈希相同；先用于感知/规划/场扩散 | 草案 12 §3；`17-project-alice:system_state.cpp:4937-5570`；`02-gaia-maker:heat_transfer.rs:53-102` | 4–6 人日 / 中 |
| S8 | Mod 数据分区 + 数据版本 | `mods` 段 `{mod_id, data_version, payload}`；自研内容 RON 与存档结构解耦；禁用宿主容器当权威 | `31-neomodloader` `SerializedCustomData`；`33-zhulu-rebuild` 分区注册表；`12-mindustry` `custom` 块 | 3–4 人日 / 中 |
| S9 | 联机 P1：单权威主机 + 事件镜像 + 快照交接 | 若多人进 P1：King/权威端跑唯一模拟；离散事件 + 分档差分 + 30 s 对账；`SnapshotMark`/缓冲/重放/`Epoch`；Follower 全写入口拦截；主机迁移协议（id 计数器/AI/脏队列/epoch） | `34-worldbox-multiplayer:Packets.cs:267-279`、`MirrorManager.cs:2657-2801`；`12-mindustry:NetClient.java:630-633`；`19-citybound` 语义下行 | 8–15 人日 / 高（若多人不在主线则仅留接口） |
| S10 | 失步/OOS 取证包与回放分享 | `desync-*.zip`（JSON+双状态+32 条同步事件）；回放头带内容哈希，社区分享时提示内容不符；`wb_headless` 无头回放 CI | `13-widelands:game.cc:147-182,976-1015`；`17-project-alice:network/network.cpp:1583`；`21-sandspiel` md5 内容寻址 | 2–3 人日 / 低 |
| S11 | 周期全量基线 + 滚动校验 | 存档 `Manifest` 链；每 N 次自动保存全量；读档发现 `seq` 断档请求全量/报错；避免“增量链断一节全坏” | `34-worldbox-multiplayer:MirrorManager.cs:2453-2528`；草案 12 `prev_seq` | 2–3 人日 / 中 |
| S12 | 时间/存读冒烟测试 | 不同速度×不同存档点×暂停/恢复/读档组合矩阵；断言同 tick `StateHash`/`world_hash` 相同；无头 `--save-every 400 --resume` | 草案 14 §5；`17-project-alice:determinism_tests.cpp:278-344` | 2–3 人日 / 低 |

### Nice（P2）

| # | 动作 | 说明 | 参考 |
|---|---|---|---|
| N1 | 锁步联机 | 在 `DetL2` 通过、内容可锁定后，做“只同步命令 + 周期 `StateHash` + `.wbd` 式 dump + 晚加入快照”；须全过〔R0:C-03/NET-01〕门控（同 `build_hash`+同平台/架构或 `DetL2`、`data_hash`/`rule_hash`、`D` 1–4 默认 2、按档快照/超时）；不要提前 | Widelands、Alice；Mindustry 被否笔记；R0 v0.3 §F-15 |
| N2 | 内容寻址回放/存档分享与 Fork | `blake3(replay/save 规范内容)` 作 ID，`parent_id` 记 Fork；可做“世界种子挑战” | `21-sandspiel:functions/src/index.ts:138-139` |
| N3 | 回放查看器/时间线 | 关键帧拖动、差分 overlay、事件标记、跳到分歧 tick；对调试/叙事均有用 | `06-rim-rs` `--play`；草案 12 §10 |
| N4 | 全定点/确定性数学库模式 | 编译期开关 `fixed-point`；仅跨平台联机或哈希对比失败时启用；先覆盖坐标/弹道/概率 | `33-zhulu-rebuild` 24 位定点；Alice 自研数学 |
| N5 | 冷热页/懒加载优化 | 传记/事件页 4KiB 页表；只读菜单/观察器按页 seek；减少读档耗时 | 草案 12 §6；CDDA `mapbuffer` |
| N6 | 压缩与体积调参 | 地形分字节平面 RLE + zstd 级别扫描；默认档目标 ≤8 MiB；测量 `[需实测]` | 草案 13；Mindustry `FastDeflater`；Powder Toy bzip2 |
| N7 | 积分/热块等价形式验证 | 对“逐步精算”与“积分补结”做 property test（随机切换热/冷状态，断言同 tick `world_hash` **严格相等**；DA-11；误差界只作观测、不作通过判据；`INTEGRATE` 默认关，未通过保持 `DeferredSettlement`） | 草案 13 `SimMode`；`16-veloren` 累计 dt；D12-08；〔R0:C-02/SYS-0018〕、〔R0:C-04/GATE-04〕 |

## 证据锚点汇总

> 说明：以下锚点均回查 `reports/<id>/REPORT.md` 对应章节或直接回读 `repos/<id>/` 对应位置；标注 `（核验）` 的是本次直接打开仓库确认文件存在且行号内容对应；标注 `（报告核验）` 的是报告作者已逐行核验、本次抽查起止行一致。共 90 条（≥40）。行号随上游版本可能漂移，复核时以符号名检索。

### 13-widelands（确定性锁步/回放/同步流/包版本）

1. `13-widelands:src/logic/game.h:67-107` — `enum SyncEntry`（4 位类型+4 位长度，`kDesync=0x14`…`kBobSetPosition=0xB8`）（核验 70）
2. `13-widelands:src/logic/game.cc:147-182` — `Game::SyncWrapper::data()`：写 `.wss`、32 段环形 excerpt、喂 MD5（核验 147）
3. `13-widelands:src/logic/game.cc:976-1015` — `Game::report_desync()` 写 `.wse`（核验 976）
4. `13-widelands:src/logic/game.cc:1027-1032` — `Game::logic_rand()`：`rng().rand()` + 写 `kRandom` 入同步流（核验 1027）
5. `13-widelands:src/logic/game.h:258-262` — `logic_rand_seed(seed)` 写 `kRandomSeed`（报告核验）
6. `13-widelands:src/logic/replay.cc:53-56` — `kReplayMagic = 0x2E21A102`、`kCurrentPacketVersion = 4`（核验 53）
7. `13-widelands:src/logic/replay.cc:201-268` — `ReplayWriter` 先 `save_game` 写 `.wgf` → 再重载初始档 → 写 `RNG::write_state`（核验 201/220）
8. `13-widelands:src/commands/cmd_replay_sync_write.h:26` — `kReplaySyncInterval(200)` ms（核验）
9. `13-widelands:src/network/gamehost.cc:2105-2180` — `GameHost::request_sync_reports()`（核验 2105）
10. `13-widelands:src/commands/cmd_queue.h:28-46` — 65536 桶时间轮；全局 `priority_queue` 性能史注释（核验 28）
11. `13-widelands:src/commands/queue_cmd_ids.h:39-124` — `QueueCommandTypes` 稳定枚举，“DO NOT CHANGE THE ORDER”（核验 39）
12. `13-widelands:src/economy/economy.cc:856-878` — `RequestSupplyPair` 的 `pairid` 确定性 tie-break 注释（核验 856）
13. `13-widelands:src/scripting/persistence.cc:151-300` — `kPersistentGlobals` 白名单与 Eris `persist_object`（核验 151）
14. `13-widelands:src/map_io/map_object_saver.h:30-90` — `MapObjectSaver` 文件序号替代指针（核验 30）
15. `13-widelands:src/ai/defaultai.cc:552` — `RNG::static_rand(30)` 非同步随机抖动（核验 552）
16. `13-widelands:src/map_io/map_scripting_packet.cc:90-147` — Lua 全局环境 `globals.dump` 版本≥5 持久化（报告核验）
17. `13-widelands:src/scripting/lua_globals.cc:474-479` — `ticks()` 返回真实毫秒（会破坏同步的陷阱）（报告核验）

### 17-project-alice（确定性测试矩阵/校验和/无状态随机/存档）

18. `17-project-alice:src/gamestate/system_state.cpp:5592-5627` — `get_save_checksum/get_mp_state_checksum/get_state_checksum`（核验 5592）
19. `17-project-alice:tests/determinism_tests.cpp:95-119` — `compare_game_states` 双实例校验和 + OOS 报告 + 状态 bin（核验 95）
20. `17-project-alice:src/gamestate/system_state.hpp:890` — `uint32_t game_seed = 0; // do *not* alter this value, ever`（核验 890）
21. `17-project-alice:src/gamestate/system_state.cpp:4937-5570` — `state::single_game_tick()` 固定阶段顺序（核验 4937）
22. `17-project-alice:src/gamestate/serialization.cpp:114-125` — `write_compressed_section` 用 Zstd 写“原始长度+压缩长度+数据”（核验；注：位于 `src/gamestate/` 非 `src/serialization/`）
23. `17-project-alice:src/gamestate/commands.cpp:6120-6165` — `advance_tick` / `execute_advance_tick` 校验和失配置 `out_of_sync`（核验 6120）
24. `17-project-alice:src/network/network.cpp:1583` — `dump_oos_report`（核验 1583）
25. `17-project-alice:src/headless_run.hpp:62-116` — `headless::run` 无头年跑 + 月度 CSV（核验 62）
26. `17-project-alice:tests/determinism_tests.cpp:12-119` — PRNG/浮点/自研数学/双实例/long replay 测试矩阵（报告核验）
27. `17-project-alice:tests/determinism_tests.cpp:240-405` — `fill_unsaved_data` 幂等、1826 天存读、1846–1926 十年夹具（报告核验）

### 20-powder-toy（快照/差分/OPS1/RNG 入档）

28. `20-powder-toy:src/simulation/Snapshot.cpp:3-45` — `Snapshot::Hash()` FNV-1a 32 位（核验 3）
29. `20-powder-toy:src/simulation/SnapshotDelta.cpp:5-75` — `SnapshotDelta` 连续差异段 + 粒子 14×u32 前缀 diff（核验 5）
30. `20-powder-toy:src/client/GameSave.cpp:466-606` — `readOPS`：'OPS1' 12B 头 + BSON 长度上限 200MB（核验 466）
31. `20-powder-toy:src/client/GameSave.cpp:2689-2695` — `EnsureDeterminism` 写 `rngState`（核验 2689）
32. `20-powder-toy:src/client/GameSave.cpp:2732-2777` — `serialiseOPS` 写头与 bzip2 BSON（核验 2732）
33. `20-powder-toy:src/common/tpt-rand.cpp:12-23` — `RNG::next()` xorshift128+（核验 12）
34. `20-powder-toy:src/simulation/SnapshotDelta.cpp:71-75,210-216` — 粒子 `ParticleUint32Count=14` diff（报告核验）

### 12-mindustry（区段存档/自动迁移/内容重映射/放弃锁步）

35. `12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88` — 7 个 `readRegion`/`writeRegion` 区段（核验 70/83）
36. `12-mindustry:core/src/mindustry/io/SaveVersion.java:213-288` — 地图 RLE 与方块/多方块中心/建筑 7 字节 savedata（核验 213 起）
37. `12-mindustry:core/src/mindustry/io/SaveVersion.java:604-676` — `writeDataPatches`、`readContentHeader`（按名重映射）、`writeContentHeader`（核验 604/627/656）
38. `12-mindustry:core/src/mindustry/io/SaveIO.java:39-63` — `'MSAV'` 头、备份重命名与回退（核验 45/49/59/63）
39. `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123` — revisions 加载、写短 REV、读 `short REV` 按字段表、未知 revision 抛错（核验 47/83/100/121）
40. `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:131-231` — `writeSync`/`writeInterpolate`（核验 131/207）
41. `12-mindustry:core/src/mindustry/core/NetClient.java:630-633` — 作者注释：同步随机种子远非保证（核验 630）
42. `12-mindustry:core/src/mindustry/core/NetServer.java:754-903` — `clientSnapshot` 校验 `maxMove` 与建造计划（报告核验）
43. `12-mindustry:core/src/mindustry/core/NetServer.java:1148-1149` — `stateSnapshot` 广播 `rand.seed0/seed1`（核验 1148）

### 18-cataclysm-dda（版本号/迁移表/严格字段审计）

44. `18-cataclysm-dda:src/savegame.cpp:84-160` — `savegame_version=40`、`savegame_loading_version`、`serialize_json`（核验 84/91）
45. `18-cataclysm-dda:src/savegame.cpp:170-197` — `scent_map::serialize` RLE（核验 170）
46. `18-cataclysm-dda:src/savegame_json.cpp:721-2218` — 多处 `savegame_loading_version` 分支（核验 721/947/2180/2218）与 `:3296`
47. `18-cataclysm-dda:src/item_factory.cpp:4674-4835` — 物品 `MIGRATION`/`migrate_item`（核验 4694 附近）
48. `18-cataclysm-dda:src/mapbuffer.cpp:233` — `mapbuffer::save_quad` 子地图压缩保存（核验 233）
49. `18-cataclysm-dda:src/savegame.cpp:443-560` — `overmap::unserialize` 无效 `oter_id` → `oter_omt_obsolete`（报告核验）

### 06-rim-rs（最小确定性存档/指纹/独立随机流/差分 trace）

50. `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:28-124` — `SAVE_VERSION=1`、`SaveGame` 权威字段、`defs_fingerprint` FNV-1a（只含 defName）（核验 28/40/92）
51. `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:133-152` — `forget_unsaved_state`（核验 133）
52. `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:199-253` — `Sim::load` 重建派生、检查版本/指纹（核验 199）
53. `06-rim-rs:crates/rimworld_sim/src/rand.rs:64-83` — `push_state`/`push_state_seeded`/`pop_state` 独立子流（核验 64/69）
54. `06-rim-rs:crates/rimworld_sim/src/sim.rs:150` — `rng: Rand`（核验 150，注：手稿/SUMMARY 写 155 为近似）
55. `06-rim-rs:crates/rimworld_sim/src/sim.rs:729-882` — `Sim::tick` 固定顺序（报告核验）
56. `06-rim-rs:crates/rimworld_sim/src/camera.rs:28-42,82-90` — 视野内 1–5 tick、外 15 tick 逻辑更新率（报告核验）

### 01-ashfolk（种子+稀疏差分/生成指纹/保存状态机）

57. `01-ashfolk:src/simulation/saved-world.ts:204-224` — `savedWorldStateSchema` 顶层字段（核验 204）
58. `01-ashfolk:src/simulation/saved-world.ts:335-344` — `hasLandChanged` 与指纹比较（核验 335）
59. `01-ashfolk:src/simulation/saved-world.ts:241-266` — 无指纹旧档的“≥90% 河流点”启发式（核验 241）
60. `01-ashfolk:src/generation/generation-fingerprint.ts:45-111` — `generationFingerprint()` 32 位哈希（核验 45）
61. `01-ashfolk:src/simulation/simulation.ts:375-410` — `restore(snapshot)` 固定恢复顺序（核验 375）
62. `01-ashfolk:docs/plan.md:80-101` — 0.6.4 河流改动坏旧档事故与长期方案（核验 80）
63. `01-ashfolk:docs/plan.md:685-694` — No ECS/No event bus/No per-version save migrations 治理清单（报告核验）

### 07-keeperrl（cereal+gzip/版本窗口/序列化门禁）

64. `07-keeperrl:main_loop.cpp:96-98` — `isCompatible`: `>2 && <=saveVersion && /100 相同`（核验 96）
65. `07-keeperrl:game.cpp:52-68` — `Game::serialize` 的 `version==1` 分支（核验 54/60/62）
66. `07-keeperrl:pretty_archive.cpp:130-290` — `PrettyInputArchive` 文本 DSL 解析（核验 130）
67. `07-keeperrl:util.h:888` — `extern RandomGen Random;` 全局随机（核验 888）

### 08-dwarfcorp（名称重映射/TypeNameHandling/非确定反例）

68. `08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97` — `ChunkFile` 5 字节数组 + 3 张 ID→名映射 + `Remap`（核验 18/31/65）
69. `08-dwarfcorp:DwarfCorp/World/WorldManager-Saving.cs:14-63` — 后台 `SaveThreadRoutine` 与目录文件集（核验 14）
70. `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71` — `ElapsedGameTime.Milliseconds * Speed`（核验 71）

### 16-veloren（分层存档/版本硬清/对账/非确定随机）

71. `16-veloren:rtsim/src/data/mod.rs:37` — `CURRENT_VERSION: u32 = 11`（核验 37）
72. `16-veloren:rtsim/src/rule/migrate.rs:21-205` — `impl Rule for Migrate` 读档后对账站点/NPC（核验 21）
73. `16-veloren:rtsim/src/rule/npc_ai/mod.rs:182` — `ChaChaRng::from_seed(rand::rng().random())`（核验 182）
74. `16-veloren:server/src/persistence/mod.rs:46-52` — `refinery::embed_migrations!` 71 个 SQL 迁移（报告核验）
75. `16-veloren:world/src/sim/mod.rs:545-586` — `WorldFile::Veloren0_5_0/0_7_0` 版本化枚举与 `into_modern`（报告核验）

### 14-space-station-14 / 15-ss14-docs（原型差异存档/回放=消息/预测/时间戳）

76. `14-space-station-14:RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:38-43,102` — `MapFormatVersion = 7`、`PrototypeCache`（核验 43/102/686）
77. `14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704` — `PredictTicks` / `ResetPredictedEntities`（核验 637/704）
78. `14-space-station-14:RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29` — `RecordServerMessage`（核验 29）
79. `14-space-station-14:RobustToolbox/Robust.Shared/CVars.cs:288-348` — `net.pvs_range=25`、优先 32.5、预算 50/200/250（核验 288）
80. `14-space-station-14:Resources/migration.yml:1` — 旧实体原型 ID→新 ID/`null` 映射表（核验 1）
81. `15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-507` — `NextUpdate += Interval` + `[AutoPausedField]` + `TimeOffsetSerializer`（报告核验）

### 33-zhulu-rebuild / 34-worldbox-multiplayer / 19-citybound（快照权威/权威主机/内容哈希）

82. `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158` — `Save`/`StrictSave`/`AtomicWrite`/`RotateBackups`（核验 55/89/127 附近）
83. `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:164-242,326-351` — `Load` 回退链/版本/world_id（核验 164/326 附近）
84. `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveSchema.cs:25-132` — `ISnapshotSection<TState>` 注册表（核验 25）
85. `33-zhulu-rebuild:Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60` — `LooksGzip`/gzip 自动识别（核验 25）
86. `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56` — FNV-1a+盐+24 位定点 `Roll01`（核验 16）
87. `34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-279` — `MirrorMessage.Epoch`（核验 267/275）与 `:336-355` `SnapshotMark{transferId,target,Epoch}`
88. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:2657-2801` — 分块快照与加载后重放（核验 2657）
89. `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:1871-1893,2310-2448,2453-2528` — 补丁合并陷阱、轮转 Patch、30 秒对账（核验 1871/2310）
90. `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702` — Follower 关闭 AI/写入口（核验 680）

### 其余项目与蓝图（节选）

91. `19-citybound:cb_server/main.rs:51-107` — `ActorSystem::new_mmap_persisted`（核验 51）
92. `19-citybound:cb_planning/src/lib.rs:632-643` — `PrototypeID::from_influences` 内容哈希（核验 636）
93. `02-gaia-maker:src/saveload.rs:57-189` — `save_to`/`load_from` rmp+zstd 与 `SaveFile` 头（核验 57/87/128）
94. `02-gaia-maker:src/planet/sim.rs:97` — `rng: misc::get_rng()`（派生不存档）（核验 97）
95. `02-gaia-maker:src/manage_planet.rs:227-232,307-345` — 自动存档周期与存读分支（报告核验）
96. `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991` — `GetLocalRandomInt(date, offset, max)`（核验 960）
97. `03-worlds:Assets/Scripts/WorldEngine/World.cs:618-723` — `Synchronize()` 折叠运行时容器（核验 618）
98. `03-worlds:Assets/Scripts/WorldEngine/World.cs:2350-2514` — `FinalizeLoad()` 八段重建（核验 2350）
99. `03-worlds:Assets/Scripts/Tests/SaveLoadTest.cs:15-80` — 存读续跑确定性回归（核验 15）
100. `23-thrive:src/saving/serializers/EntityWorldSerializers.cs:27-120` — `(Id, WorldId, Version)` 映射与 `WriteEntityWorldToArchive`（核验 27/86）
101. `24-alien:source/Persister/Interface/SerializerService.cpp:1928-1970` — `serializeSimulationToFiles` zstd+cereal+版本串（核验 1928）
102. `24-alien:source/Base/VersionParserService.cpp:67-81` — `isVersionOutdated` 主版本闸门（核验 67）
103. `25-fantasy-map-generator:src/services/io/save.ts:72-221` — `prepareMapData()` 行式 `.map` 格式（核验 72）
104. `25-fantasy-map-generator:src/services/io/auto-update.ts:131-176` — `isOlderThan` 迁移块（核验 131）
105. `26-worldengine:worldengine/generation.py:218-233` — `RandomState(w.seed)` 派生 100 个子种子（核验 218）
106. `26-worldengine:worldengine/world.py:220,289-370` — `worldengine_version` 只写不读（核验 220）
107. `26-worldengine:worldengine/World.proto:44-49` — `GenerationData{seed,n_plates,ocean_level,step}` 缺气候参数（核验 44）
108. `04-songs-of-foss:sote/engine/bitser.lua:396-440` — `serialize_async` 协程分帧（核验 396）
109. `21-sandspiel:crate/src/lib.rs:28-36` — `Cell{species,ra,rb,clock}` 4 字节（核验 31）
110. `21-sandspiel:functions/src/index.ts:138-139` — `md5(cells)` 内容 ID（核验 138）
111. `09-goblin-camp:Source/Config/Serialization.cpp:45-97` — 头部注释、`saveMagicConst=0x47434d50`（核验 45/94）
112. `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255` — `ToJson` 只写首个子键（核验 242）
113. `11-porcupine-fork:Assets/Scripts/Models/Area/World.cs:350-371` — `World.ToJson()` 存档状态清单（核验 350）
114. `27-neighborly:src/neighborly/simulation.py:516-546` — `to_json` 导出（核验 516）
115. `05-stella-dei:src/states/play.zig:1073-1137` — `saveGame`：metadata.json + planet.dat 6 组 f32（核验 1073）
116. `35-dfhack:library/modules/Persistence.cpp:202` — 旁路 `save/current/dfhack-*.dat`（核验 202）
117. `36-df-structures:df.world.xml:686` — `original_save_version` 字段（核验 686）
118. `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104` — 安全存档读取（核验 43）
119. `22-sands-of-rust:shaders/compute.frag:46-122` — 块 CA 片元（GPU 状态无回读）（核验 46）
120. `w04-widelands-site:page-61.txt:24-54` — 确定性三要素与禁用指针序（web 快照，报告核验）
121. `blueprint:从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md:61-118,256-309,355-382,420-446` — 草案随机流/存档 19 段/迁移/重放测试（核验章节标题行 61/256/355/420）
122. `blueprint:从零开始的全新worldbox文档大全（也是最初的草案）/13-性能工程与基准.md:143-165` — `SimMode::Integrated{last_tick}` 活跃块积分（核验 143–165）
123. `blueprint:从零开始的全新worldbox文档大全（也是最初的草案）/14-测试与验证策略.md:181-193,251-252` — 重放矩阵与中途读档/损坏存档验收（核验 181）

## 覆盖缺口与置信度

1. **总体置信度：高（机制层）/ 中（数值与性能）**。43 份 `SUMMARY.md` 全部通读；30+ 份 `REPORT.md` 的“存档、序列化、数据驱动与 Mod”“确定性”“网络/回放”章节逐段回查；直接打开 `repos/` 核验 60 余条源码锚点（见上）。**未运行、未构建任何项目**，因此性能数字（哈希耗时、zstd 压缩率、8 MiB 预算、快照体积）均为设计目标或他人自述，不是实测。
2. **未充分覆盖/缺失材料**：
   - 任务提到的 `12-mindustry/DEEP_DIVE_netcode_entityc*.md` 在 `reports/12-mindustry/` 中**不存在**（仅有 `REPORT.md`/`APPENDIX.md`/`ESSENCE.md`/`READING_LOG.md`/`notes/`/`parts/00..05.md`）；本专题已用 `REPORT.md` §9–10 与两篇 Agent Note 补齐，并回读 `SaveVersion.java`/`EntityIO.java`/`NetClient.java`。
   - `13-widelands/DEEP_DIVE_economy_lua_network.md` 与 `18-cataclysm-dda/DEEP_DIVE_map_perf_data.md` 已检索相关段落（确定性/同步/版本），其余章节未通读；Widelands `SYNCREPORT_INTERVAL` 精确值、`RNG::write_state` 字节布局、`MapObjectSaver` 序号分配细节仍未逐行核对（Q8 部分未验证）。
   - `16-veloren` 的 `CURRENT_VERSION` 精确版本窗、`RTSIM_IGNORE_VERSION` 分支与离线 NPC 总量未运行验证（Q9 部分未验证）；`rtsim/data.dat` 保存时是否锁世界只读到注释级证据。
   - `18-cataclysm-dda` “无 RNG 状态序列化/无输入回放”是源码检索后的 `[推断]`（未找到不等于不存在）；旧版 `savegame_json.cpp` 分支只抽查 4 处。
   - `06-rim-rs` 的差分 trace（`differential_*.rs`）与 `--play` 未运行；“308 处 COMPATIBILITY TODO”“6 处 DIFFERENTIAL VERIFIED”沿用报告统计。
   - `05-stella-dei`、`21-sandspiel`、`22-sands-of-rust`、`23-thrive`、`24-alien` 的随机/时间相关缺陷有静态证据，未运行复现；`23-thrive` Auto-Evo 非确定度对存档/回放的真实影响仍是 `[推断]`。
   - `27-neighborly`、`29-phos`、`30-worldbox-llm`、`35-dfhack`、`36-df-structures` 与 w01–w06 在本专题只作旁证或反例；`w04-widelands-site` 的锚点是网页文本快照 `web_refs/w04-widelands-site/page-*.txt`，不是仓库源码。
3. **路径/行号校正（供后续复用）**：报告锚点与仓库相对路径有几处差异已在本专题校正——`17-project-alice` 的 `serialization.cpp`、`commands.cpp` 在 `src/gamestate/` 下；`05-stella-dei` 的 `planet.zig` 在 `src/simulation/` 下；`26-worldengine` 的 `World.proto` 在 `worldengine/` 下；`11-porcupine-fork` 的 `Scheduler.cs` 在 `Assets/Scripts/Models/Scheduler/` 下；`06-rim-rs` `sim.rs` 的 `rng: Rand` 实测在 `:150`（SUMMARY 写 155）。行号可能随上游提交漂移，复核请用符号名检索。
4. **需要后续用原型验证的结论**：
   - `wb_core::rng` 的 SplitMix64 每调用成本；全图 `world_hash` 已有 save-bench 原型实测（1024²/20k 实体 23.2 ms、2048²/100k 93.7 ms，标量 blake3，`[原型未迁移]`，M-08-2）；轻量 `StateHash` 需按 50 tick 预算（`STG-8` 0.15 ms 内）与生产 SIMD blake3 约 5–7 ms@1024²【推断】复测（GAP-P18）。
   - 增量存档的实际收益（全量 RLE+zstd 是否已满足 ≤8 MiB 预算）；若已满足，P2 增量可不做。
   - “积分补结 == 逐步精算”能否严格成立（DA-11：同 tick `world_hash` 相等）；`INTEGRATE` 默认关（`enabled=false`）、fallback=`DeferredSettlement`；需原型/生产规则实测（〔R0:C-02/SYS-0018〕、§F-14、T-01）。
   - 联机 P1 是否进主线（SHARED_CONTEXT Q4）未决；若做，需按 34 报告补主机迁移协议与安全边界；锁步 P2 须过〔R0:C-03/NET-01〕门控。
   - 全定点/自研数学是否必要取决于是否要求跨平台锁步（当前裁决为 `DetL1` 优先、`DetL2` 预留、`DetL3` 仅热点）。
5. **术语与冲突**：本专题使用了统一术语表 T01–T06（tick/固定步长/倍速/双时钟）、T10（命令队列）、T36–T49（确定性/锁步/状态同步/预测/快照/增量/种子/PRNG/回放/校验和/版本迁移/内容指纹/原子写）、T50–T51（权威主机/NetEntity+Epoch）；未新增术语。`CONFLICT_PRESCAN` 的 G03/G12/G20/G21、共识 C-02 以及 Q8/Q9/Q18/Q28/Q29 已在本专题逐条回应；新增 D12-08、D12-09 两条议题并写入 `INBOX.md`。

## 详实附录索引

> 本专题主文件之外，另生成一份附录（已登记到 `synthesis/themes/EXTRA_INDEX.md`）：
> `synthesis/themes/12-save-determinism-replay.appendix.md` — 逐项目存档格式/确定性事实卡、草案 12 逐节校核表、105 条锚点核验台账、补充伪代码（desync 包、内容指纹、迁移测试矩阵）、回查清单与未验证项 — 约 8,200 中文字（53 KB）— 专题 12。

**本专题实际回查/引用的项目材料（READING_LOG / ESSENCE / APPENDIX / 笔记）：**

- `reports/12-mindustry/REPORT.md`（§9 存档、§10 网络）；`reports/12-mindustry/APPENDIX.md`；`reports/12-mindustry/ESSENCE.md`；`reports/12-mindustry/READING_LOG.md`；`reports/12-mindustry/notes/implemented/architecture/2026-12-17-server-authoritative-snapshot-sync.md`；`reports/12-mindustry/notes/rejected/architecture/2026-12-17-lockstep-random-seed-sync.md`
- `reports/13-widelands/REPORT.md`（§6 表、§9 存档/同步/回放、§10 网络、§12 避坑）；`reports/13-widelands/DEEP_DIVE_economy_lua_network.md`（§3 多人/确定性）；`reports/13-widelands/APPENDIX.md`；`reports/13-widelands/ESSENCE.md`；`reports/13-widelands/READING_LOG.md`；`reports/13-widelands/notes/implemented/testing/2026-12-17-headless-regression-test-pipeline.md`
- `reports/17-project-alice/REPORT.md`（§9 存档、§16.1 无头/确定性测试、§16.3 网络）；`reports/17-project-alice/APPENDIX.md`；`reports/17-project-alice/ESSENCE.md`；`reports/17-project-alice/READING_LOG.md`；`reports/17-project-alice/notes/implemented/testing/2026-12-17-determinism-dual-instance-checksum-tests.md`
- `reports/18-cataclysm-dda/REPORT.md`（§9 存档/迁移/校验）；`reports/18-cataclysm-dda/DEEP_DIVE_map_perf_data.md`（§6 数据/§7 迁移段）；`reports/18-cataclysm-dda/APPENDIX.md`；`reports/18-cataclysm-dda/ESSENCE.md`；`reports/18-cataclysm-dda/READING_LOG.md`；`reports/18-cataclysm-dda/notes/implemented/process/2026-12-17-versioned-save-and-data-migration.md`
- `reports/06-rim-rs/REPORT.md`（§7.2 确定性约束、§9 存档）；`reports/06-rim-rs/APPENDIX.md`；`reports/06-rim-rs/ESSENCE.md`；`reports/06-rim-rs/READING_LOG.md`；`reports/06-rim-rs/notes/implemented/architecture/2026-12-17-engine-free-deterministic-sim-core.md`
- `reports/01-ashfolk/REPORT.md`（§9 存档/IndexedDB/确定性）；`reports/01-ashfolk/APPENDIX.md`；`reports/01-ashfolk/ESSENCE.md`；`reports/01-ashfolk/READING_LOG.md`；`reports/01-ashfolk/notes/implemented/feature/2026-12-17-sparse-save-with-generation-fingerprint.md`；`reports/01-ashfolk/notes/rejected/architecture/2026-12-17-per-version-save-migrations.md`
- `reports/07-keeperrl/REPORT.md`（§9 存档/迁移/门禁）；`reports/07-keeperrl/APPENDIX.md`；`reports/07-keeperrl/ESSENCE.md`；`reports/07-keeperrl/READING_LOG.md`；`reports/07-keeperrl/notes/implemented/process/2026-12-17-build-time-serialization-guard.md`
- `reports/08-dwarfcorp/REPORT.md`（§9 存档/数据/Mod）；`reports/08-dwarfcorp/APPENDIX.md`；`reports/08-dwarfcorp/ESSENCE.md`；`reports/08-dwarfcorp/READING_LOG.md`；`reports/08-dwarfcorp/notes/implemented/architecture/2026-12-17-json-content-overlay-and-name-remap-save.md`
- `reports/16-veloren/REPORT.md`（§9 存档分层/序列化/确定性）；`reports/16-veloren/DEEP_DIVE_rtsim_worldsim_economy_SUMMARY.md`；`reports/16-veloren/APPENDIX.md`；`reports/16-veloren/ESSENCE.md`；`reports/16-veloren/READING_LOG.md`；`reports/16-veloren/notes/implemented/architecture/2026-12-17-versioned-snapshot-and-migrate.md`；`reports/16-veloren/notes/rejected/architecture/2026-12-17-keep-unloaded-in-ecs.md`
- `reports/14-space-station-14/REPORT.md`（§9 存档/§10 预测/PVS）；`reports/14-space-station-14/APPENDIX.md`；`reports/14-space-station-14/ESSENCE.md`；`reports/14-space-station-14/READING_LOG.md`；`reports/15-ss14-docs/REPORT.md`（预测/时间/随机）；`reports/15-ss14-docs/READING_LOG.md`
- `reports/20-powder-toy/REPORT.md`（§9 存档/快照/差分）；`reports/20-powder-toy/APPENDIX.md`；`reports/20-powder-toy/ESSENCE.md`；`reports/20-powder-toy/READING_LOG.md`；`reports/20-powder-toy/notes/implemented/feature/2026-12-17-snapshot-delta-undo-and-ops1-save.md`
- `reports/33-zhulu-rebuild/REPORT.md`（§9 快照 v5/迁移）；`reports/33-zhulu-rebuild/APPENDIX.md`；`reports/33-zhulu-rebuild/ESSENCE.md`；`reports/33-zhulu-rebuild/READING_LOG.md`；`reports/33-zhulu-rebuild/notes/implemented/architecture/2026-12-17-snapshot-v5-single-source-of-truth.md`
- `reports/34-worldbox-multiplayer/REPORT.md`（§9 存档、§10 协议）；`reports/34-worldbox-multiplayer/APPENDIX.md`；`reports/34-worldbox-multiplayer/ESSENCE.md`；`reports/34-worldbox-multiplayer/READING_LOG.md`；`reports/34-worldbox-multiplayer/notes/implemented/architecture/2026-12-17-three-tier-change-sync-and-snapshot-cutover.md`；`reports/34-worldbox-multiplayer/notes/rejected/architecture/2026-12-17-periodic-full-snapshot-and-full-actor-json.md`
- `reports/19-citybound/REPORT.md`（§9/§10）；`reports/19-citybound/READING_LOG.md`；`reports/02-gaia-maker/REPORT.md`（存档/调度）；`reports/02-gaia-maker/APPENDIX.md`；`reports/02-gaia-maker/notes_probe/rejected/architecture/2026-12-17-save-without-migration.md`
- `reports/03-worlds/REPORT.md`（§9）；`reports/03-worlds/READING_LOG.md`；`reports/03-worlds/notes/implemented/testing/2026-12-17-deterministic-save-load-regression.md`
- `reports/23-thrive/REPORT.md`（§9）；`reports/24-alien/REPORT.md`（§9）；`reports/25-fantasy-map-generator/REPORT.md`（§9）；`reports/26-worldengine/REPORT.md`（§9）；`reports/26-worldengine/notes/implemented/architecture/2026-12-17-layered-world-and-dual-serialization.md`
- `reports/27-neighborly/REPORT.md`（§9）；`reports/30-worldbox-llm/REPORT.md`（持久化缺失）；`reports/09-goblin-camp/REPORT.md`（§9）；`reports/10-project-porcupine/REPORT.md`（§9）；`reports/11-porcupine-fork/REPORT.md`（§9）；`reports/04-songs-of-foss/REPORT.md`（§9 bitser）；`reports/21-sandspiel/REPORT.md`（存档/内容寻址）；`reports/22-sands-of-rust/REPORT.md`；`reports/05-stella-dei/REPORT.md`（存档）；`reports/35-dfhack/REPORT.md`（§9 旁路）；`reports/36-df-structures/REPORT.md`（版本/IDL）；`reports/32-worldbox-mcp/REPORT.md`（安全存档）；`reports/w04-widelands-site/REPORT.md`（官网确定性红线）
- 蓝图草案：`从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md`（铁律 5）、`02-技术栈与架构.md`（§4–§5 确定性清单）、`12-确定性存档与重放.md`（全文）、`13-性能工程与基准.md`（§5 活跃块/积分）、`14-测试与验证策略.md`（§5 重放确定性）


