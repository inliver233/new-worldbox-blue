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

<!-- CONTINUE -->
