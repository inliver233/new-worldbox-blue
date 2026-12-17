# 专题 12 附录：存档/确定性项目事实卡、《草案 12》逐节校核与锚点核验台账

> 主文件：`synthesis/themes/12-save-determinism-replay.md`。本附录只放可复用的原始事实卡、校核表与核验台账，不重复主报告的裁决论述。行号基于 2026-12-17 的本地 `reports/` 与 `repos/` 快照；未运行任何项目。

## A. 逐项目存档格式 / 确定性工程事实卡

> 每张卡：**容器与编码**、**版本与迁移**、**内容引用与 Mod**、**随机与确定性**、**回放/验证**、**可抄 / 不可抄**、**锚点**。

### A-1 13-widelands（确定性锁步与 `.wry` 回放的完整样本）

- **容器**：`.wgf` 存档 / `.wmf` 地图 = zip（或目录文件系统）；`GameSaver` 按固定顺序写 packet：`GamePreloadPacket → GameClassPacket → GamePlayerInfoPacket → GameMapPacket(MapSaver) → GamePlayerEconomiesPacket → GamePlayerTradesPacket → GamePlayerAiPersistentPacket → GameCmdQueuePacket → GameInteractivePlayerPacket`；`MapSaver` 内 `MapElemental → … → MapFlag → Road → Waterway → Building → MapObject → … → MapScripting`，每个 packet 一个 `binary/*` 文件。
- **版本与迁移**：无统一迁移器，各 packet 自带版本号并在 `read` 里分支（如 `CmdAttack` 5..5、`LuaCoroutine` 5、`MapScriptingPacket` ≥5、`ReplayReader` 4）；`PostOneWorldLegacyLookupTable` 做旧名称→新名称；`GamePreloadPacket.required_addons()` 决定加载哪些 add-on；`kMinimumDiskSpace=256MB`。
- **内容引用**：`MapObjectSaver` 把对象指针换成存档内文件序号（`fileserial`），读档先建空对象表再 `load_pointers` 回填；Mod 为 `addon`（`preload.lua/postload.lua/modify_unit`、`__skip_if_exists/__replace_if_exists`、`sync_safe` 标记；非 `sync_safe` 的 add-on 会 `set_write_replay(false)`）。
- **随机与确定性**：逻辑只由种子 RNG + 初始条件 + 进入 `Cmd_Queue` 的命令序列决定；`Game::logic_rand()` 把 `kRandom` 值写入同步流；Lua 的 `math.random` 被重定向到 `logic_rand`；`ticks()` 暴露真实毫秒并在注释中提醒会破坏同步；同步流同时记录 11 类不在命令队列里的经济事件（`kProcessRequests`、`kHandleActiveSupplies`、`kStartTransfer` 等）——这是“手写补丁”的样本，自研应把这类逻辑收进命令队列。
- **回放/验证**：`.wry` = 魔数 `0x2E21A102` + 版本 4 → 初始 `.wgf`（u32 长度 + zip 字节）→ `RNG::write_state` → 命令包（`pkt_playercommand=3`：日志时间/duetime/cmdserial/`PlayerCommand` 载荷）→ MD5 包（`pkt_syncreport=4`，每 200 ms）→ `pkt_end=2`。`ReplayWriter` **先保存再重载**刚写的初始档再开始记录，消除启动差异。`regression_test.py` 无头 + 随机 homedir + `stable_save` 存档-重启-读档 + 周期哈希。
- **可抄**：确定性三要素；`SyncEntry`/摘要流/`.wse` 取证；回放“先存再重载”；命令类型枚举“永不重排”；`pairid` 确定性 tie-break；包级版本。
- **不可抄**：全局堆命令队列（历史瓶颈）；双线程 `kObjects` 粗锁与锁序；自动保存挂帧（TODO）；`std::map<Request*>` 等指针序容器（报告标 `[推断]` 风险）；无统一迁移器的 packet 版本堆积。
- **锚点**：`13-widelands:src/logic/game.h:67-107`；`src/logic/game.cc:147-182,976-1032`；`src/logic/replay.cc:53-56,201-268`；`src/commands/cmd_queue.h:28-46`；`src/commands/queue_cmd_ids.h:39-124`；`src/economy/economy.cc:856-878`；`src/scripting/persistence.cc:151-300`；`src/map_io/map_object_saver.h:30-90`。

### A-2 17-project-alice（数据导向的确定性与测试矩阵）

- **容器**：scenario = 起始世界（地图/文本/初始状态），save = 相对 scenario 的可变量；文件头 `version/count/timestamp/checksum/tag/...`；段 = `uint32 原始长度 + uint32 压缩长度 + Zstd 数据`（`write_compressed_section`）；header 中 `blake2b` 校验；`save_file_version=45`、`scenario_file_version=184`。
- **版本与迁移**：版本不等直接拒绝（无迁移器）；靠“存/场景分离 + 手写段 + DataContainer schema 字段 tag”降低版本压力；`fill_unsaved_data` 重建不存档的派生值并要求幂等。
- **内容引用**：生成自 `dcon_generated.txt`（54 对象/78 关系）的 `dcon::*_id` 句柄与关系遍历；字段 tag `scenario/save/keep_after_state_reload/mp_checksum_excluded` 同时控制存档范围与校验范围；联机读档用 `make_serialize_record_store_save()` 只覆盖需同步字段。
- **随机与确定性**：`game_seed`（“do not alter, ever”）+ 无状态 `rng::get_random(state, key)`；单线程固定 `single_game_tick()`；月更按 `(day+offset)%days_in_month` 交错摊日；并行只在“只读→并行块→串行提交”两阶段；自研 `sqrt/acos/sin/cos` 并与 libm 做误差界；`f64`/`f32` 结合律用 `launder` 防优化。
- **回放/验证**：三套 checksum（save/scenario/mp）；`tests/determinism_tests.cpp` 592 行：PRNG、浮点、数学、双实例逐 tick、`fill_unsaved` 幂等、1826 天存读等价、1846–1926 十年档回放；`--headless --years N --dump DIR` 输出月度 CSV。
- **可抄**：字段 tag 同时驱动存/校验/并行；双实例校验和测试矩阵；无状态随机键；场景+差异的双层存档；无头 CSV 回归。
- **不可抄**：版本不等直接拒绝（无迁移，玩家存档寿命短）；手写固定段新增字段需同步改两处；`save_file_formats.md` 写 zlib 实际 Zstd 的文档漂移（引用前回代码）。
- **锚点**：`17-project-alice:src/gamestate/system_state.cpp:4937-5570,5592-5627`；`src/gamestate/system_state.hpp:890`；`src/gamestate/serialization.cpp:114-125`；`src/gamestate/commands.cpp:6120-6165`；`src/network/network.cpp:1583`；`tests/determinism_tests.cpp:12-119,240-405`；`src/headless_run.hpp:62-116`。

### A-3 20-powder-toy（快照/差分/容器/随机入档）

- **容器**：OPS1（12B 头：`'O','P','S','1'`、版本主号、`CELL=4`、粗格 `blockS.X/Y`、解压后 BSON 长度 u32 LE 且 ≤200MB）+ bzip2 压缩 BSON；旧 `fuC`/`PSv`（77.0 前）分支；顶层字段含 `parts/partsPos`、各粗格图、选项、`rngState`、`frameCount`、`signs`、`authors`、`origin{minorVersion,releaseType}`。
- **版本与迁移**：按 `origin` 判断“来自更新/不稳定版”并提示；语义补丁只在 `Simulation::Load` 中做（STKM `fan=true`、旧压力藏 `tmp3` 等）；元素 ID 用 `paletteLookup` 重映射并记录 `MissingElements`。
- **内容引用**：粒子携带子类型字段按 palette 重映射；Lua 可在运行时改元素表（`offsetof` 写入）与工具。
- **随机与确定性**：单线程固定阶段顺序（Transition→Update→Move）；`RNG::next()` 为 xorshift128+；`Snapshot` 含 `RngState`、`FrameCount`；`Snapshot::Hash()` 对全字段（除 signs/Authors）做 FNV-1a 32；`EnsureDeterminism` 写 `rngState` 并强制 `hasPressure/hasAmbientHeat`。
- **回放/验证**：无录制格式；`CreateSnapshot()->Hash()` 暴露给 Lua 供测试比较；`SnapshotDelta` 双向差分支撑撤销/重做（历史只在用户操作前打点）。
- **可抄**：RNG 入快照、快照哈希做确定性比较、版本化头、元素 ID 重映射、差分撤销；增量字段的 `HunkVector` 做固定大小场 diff。
- **不可抄**：legacy 双轨物理/旧格式长期保留；`Snapshot` 漏掉编辑器开关（重力启用态不在历史，TODO）；无存档版本迁移链（靠 per-version 补丁散落）。
- **锚点**：`20-powder-toy:src/client/GameSave.cpp:466-606,2689-2695,2732-2777`；`src/simulation/Snapshot.cpp:3-45`；`src/simulation/SnapshotDelta.cpp:5-75`；`src/common/tpt-rand.cpp:12-23`。

### A-4 12-mindustry（构建期自动迁移与内容名重映射）

- **容器**：`'M','S','A','V'` + int 版本号；`Save1..Save13` 版本类；`SaveIO` 先备份旧档再写、失败回退 `-backup.msav`；`FastDeflaterOutputStream` 压缩；`SaveVersion` 7 个带长度区段：meta / patches / content / map / entities / markers / custom；`CounterInputStream` 校验长度。
- **版本与迁移**：实体 `write/read` 由注解生成；写 `short REV`（最新 revision），读时按历史 revision 字段表逐字段读、缺失字段读出即丢、未知 revision 抛 `IllegalArgumentException`；构建期若字段集合变化自动写 `revisions/<Entity>/<n>.json` 并告警（205 个 revision JSON）；`DataPatch`（数据补丁）可内嵌/哈希引用内容资产（SHA-256）。
- **内容引用**：content 区段写“每类型按 ID 顺序的名字表”，读时按名映射 `temporaryMapper`；缺失方块回退 `fallback`、其它回退第 0 个；`EntityMapping` 自定义 ID 映射；`ContentType` “Do not rearrange, ever!”；`customIdMap` 供 Mod 实体对齐；`custom` 块未知名字 `skipChunk`。
- **随机与确定性**：不追求锁步；`NetClient.java:630-633` 注释自认同步种子不可靠；`Team` 静态块 `setSeed(8)`+3 次 `random` 修补随机序；`EntityGroup.fixedUpdate` 存在但未用于主循环；全局 `Time.delta`。
- **回放/验证**：无回放；服务端权威快照（66ms 上报、≤800B 实体快照、`alpha=min(dt/spacing,2)` 插值、6 秒方块对齐、0.5 秒血量批量）。
- **可抄**：构建期 revision 自动迁移；7 区段/长度校验；内容名表重映射；meta 摘要单独可读；`custom` 块向前兼容。
- **不可抄**：`BuildingComp.writeBase/readBase`“legacy mess”式 if 链与 `TypeIO.writeController` 历史 type 分支；`ControlPathfinder` 主线程读/寻路线程写；把“种子同步”当确定性。
- **锚点**：`12-mindustry:core/src/mindustry/io/SaveIO.java:39-63`；`io/SaveVersion.java:64-88,213-288,604-676`；`annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123`；`core/src/mindustry/core/NetClient.java:630-633`；`core/src/mindustry/core/NetServer.java:754-903,1148-1149`。

### A-5 18-cataclysm-dda（三年不衰的版本分支与 ID 迁移）

- **容器**：JSON（`game::serialize_json` 写 `# version`、turn、debug_mode、calendar_start、dimension_prefix、map 位置、scent RLE、active monsters、player、EOC、全局变量、消息、unique NPC 等）+ overmap 序列化（地形 RLE、map_data 位图、怪物群、城市、河流等）+ submap 的 quad 文件（zzip，zstd 帧 + flexbuffer footer，可 `compact_to`）。
- **版本与迁移**：`savegame_version=40`；`savegame_loading_version` 多处阈值分支（`<=31`、`<=28`、`<36`、`<40`、`<=38`、`<34` 等）；物品 `MIGRATION` JSON + `migrate_item`；`vpart_migration`；`migrate_oter_ids`/`oter_omt_obsolete`；`doc/OBSOLETION_AND_MIGRATION.md` 与数据目录 `obsoletion_and_migration_0.I/0.J/0.K`。
- **内容引用**：`generic_factory` + `string_id`（`_cid/_version` 缓存）；`load_deferred` 延迟重试；`check_consistency`；`report_unvisited` 未读字段审计；Mod 迁移 `mod_migrations.json`。
- **随机与确定性**：单线程 + 全局 RNG；噪声用全局坐标+seed 保证跨 overmap 连续；无完整 RNG 状态序列化/回放系统的证据（`[推断]`）；无网络层。
- **回放/验证**：无输入回放；用存档当快照；测试 `tests/` 278 个 Catch2 文件 + 数据一致性门禁 + 旧档金样（报告所述）。
- **可抄**：三层迁移（版本分支 + ID 迁移表 + 遗留桩）；`report_unvisited`；蓝图 `string_id` 的稳定内容引用；延迟加载 + 一致性检查。
- **不可抄**：版本分支与遗留桩长期不删；迁移规则分散三处易漏；`savegame_json.cpp` 5658 行的巨型分支；全局 RNG 不入档（若做回放必须改）。
- **锚点**：`18-cataclysm-dda:src/savegame.cpp:84-160,170-197,443-560`；`src/savegame_json.cpp:721,947,2180-2218,3296`；`src/item_factory.cpp:4694`；`src/mapbuffer.cpp:233`。

### A-6 06-rim-rs（最小确定性存档的正面与反面）

- **容器**：自有 JSON（`serde_json`）；`SaveGame` 只含权威字段（version、defs_fingerprint、tick、map、pawns、next_pawn_id、rng: Rand、reservations、destinations、next_job_id、ingest_order、use_work_priorities、enroute、wander、default_update_rate、latitude/outdoor_temperature/wild/start_day_of_year/climate/longitude、next_temperature_refresh、room_signatures、queued_roof_rooms、roof_collapse、steady_cycle、steady_seed、room_temps、corpses、power、research、projectiles、bills）。
- **版本与迁移**：`SAVE_VERSION=1` 不等直接 `LoadError::Version`；`defs_fingerprint` = FNV-1a 遍历 16 张 Def 表 defName（0 分隔），不一致 `LoadError::Defs`；无迁移代码；`DefId` 序列化为表下标；新字段 `#[serde(default)]` 只是“能读旧 JSON”。
- **内容引用**：`DefId<T>` 句柄指向 `GameDefs` 内索引；继承在 XML 层合并（`loader→xml(MayRequire)→inherit→DefDatabase→GameDefs`），`DefDatabase` 后加载同 defName 覆盖。
- **随机与确定性**：单线程；`Sim.rng: Rand`；独立子流 `push_state_seeded(hash(...))` + `pop_state`；顺序敏感表用 `BTreeMap`；平局复刻 4 叉堆/`.NET` 内省排序/稳定排序；`f64` 宽算再收窄 + `round_ties_even`。
- **回放/验证**：`--play` 脚本化 UI 回放（`script.rs`、`autotest.rs`）；`differential_*.rs` 本地录制 trace 逐 tick 对拍；`forget_unsaved_state` 使“运行中继续 == 读档继续”。
- **可抄**：权威/派生边界；`forget_unsaved_state`；独立子流栈；`BTreeMap` 约束；差分 trace 方法论。
- **不可抄**：`serde(default)` 冒充迁移；`DefId` 存下标；指纹只含名字；单线程大 `Sim` 与线性表（≥千人需索引）。
- **锚点**：`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:28-124,133-152,199-253`；`rand.rs:64-83`；`sim.rs:150,729-882`；`camera.rs:28-42,82-90`。

### A-7 01-ashfolk（种子+差分 + 指纹告知）

- **容器**：`SavedWorldState{generationFingerprint, plantSpecies, request, simulation, summary, version:1}`；IndexedDB 两仓 `worlds`（元数据：id/name/seed/shape/size/summary/savedAt/version/fingerprint/isLandChanged）与 `states`（journal + state）；zod `z.literal(1)` 严格匹配版本；`snapshotShapeSchema` 用 `z.looseObject` 保留未知字段。
- **版本与迁移**：无逐版本迁移（政策）：名称表 `PLANT_SPECIES_NAMES` 重映射植物；`migrateSavedResources` 把旧 `stone`→`wood`；可选字段缺省按空；生成器变更由 32 位 `generationFingerprint` 检测 → `LandChangedDialog`；无指纹旧档用“≥90% 河流点”启发式。
- **内容引用**：物种名表 + 科技 ID；存档保存 `technology ids` 与物种名；无 Mod 加载器。
- **随机与确定性**：xoroshiro128+ 状态数组 `random` 入快照；但“随机流按固定常数派生、未独立保存”，跨浏览器数学未处理、无 tick 哈希/回放；确定性仅同 V8；作者路线图列“每系统独立随机流、命令化 replay、生成指纹”。
- **回放/验证**：Vitest 370 测试文件/2089 个 it + Playwright；`generation-fingerprint.test.ts`；无回放格式。
- **可抄**：诚实指纹弹窗；保存状态机（`whenIdle`、pending→`null`、busy 重试 6×500ms、60s 自动保存、leave/lost-device `saveNow`）；名称表；IndexedDB 元数据/状态分离；按 `buffersWithin` transfer。
- **不可抄**：把“不写迁移”当通用；只存差分不留基座（事故：0.6.4 河流）；`#hasPendingEdits` 导致的 busy 体验（应尽量令快照可冲刷）。
- **锚点**：`01-ashfolk:src/simulation/saved-world.ts:204-224,241-266,335-344`；`src/generation/generation-fingerprint.ts:45-111`；`src/simulation/simulation.ts:272-278,340-343,375-410`；`src/game/game-session.ts:132-145`；`docs/plan.md:80-101,685-694`。

### A-8 07-keeperrl（主版本窗口 + 构建期序列化守卫）

- **容器**：gzip + cereal 二进制；头写 `saveVersion`、`name`、`SavedGameInfo`；`.kep/.sit/.cam/.war/.aut` 后缀；先写 `.tmp` 再 `copyTo`；`loadFromFile` 读头丢弃再 `>> obj`。
- **版本与迁移**：`isCompatible = loadedVersion > 2 && <= saveVersion && /100 相同`；`serialize()` 内 `version==1` 分支；`CEREAL_CLASS_VERSION`；读档后重建 `getSectors(WALK)`、`updateTickingFurniture`、`FieldOfView` visibility、`TaskMap` 索引；`check_serial.sh` 在 CMake 里对 `SERIAL`/`HASH` 名字做集合 diff（只比名字集合，不防顺序/条件分支漂移）。
- **内容引用**：`PrettyInputArchive` 文本 DSL（`Def…End`、宏、`inherit/append`、`KeyVerifier`）与二进制用同一 `serialize()`；Mod = 按目录拼接同名文件；`ContentFactory` 顺序加载并做交叉校验。
- **随机与确定性**：`extern RandomGen Random;` 用 `time(nullptr)` 播种、不入档；`TribeId::switchForSerialization` 全局切换；文件级静态暂存表；单线程；无回放。
- **可抄**：主版本窗口；读档后重建派生；构建期序列化字段守卫（升级为“字段集合 + 顺序/条件”更好）；文本/二进制同构 `serialize()`。
- **不可抄**：全局未入档 RNG；全局序列化开关；只比名字的 `check_serial.sh`；5k 行 god file 与扁平根目录。
- **锚点**：`07-keeperrl:main_loop.cpp:96-98,135-146`；`game.cpp:52-68`；`pretty_archive.cpp:130-290,378-436`；`util.h:888`；`level.cpp:61-84`。

### A-9 08-dwarfcorp（名称重映射 + 序列化反例）

- **容器**：目录 `Worlds/<name>/<origin>/`：`NewOverworldFile`、`Metadata.json`（版本/相机/渲染设置/公司）、`World.json`（Components/Tasks/PersistentData/Camera/Stats/Factions/ConversationMemory/Tutorial）、`Chunks/X_Y_Z.chunk`（每块 JSON：5 个 byte 数组 + `VoxelTypeMap/GrassTypeMap/DecalTypeMap`）、`screenshot.png`（128×128）。
- **版本与迁移**：`Program.Version` + `CompatibleVersions` 白名单；无自动迁移；靠默认值 + Newtonsoft 忽略删字段 + 名称重映射；`TypeNameSerializationBinder` 把 `$type` 程序集名映射到 Mod 标识，加载需同 Mod 启用。
- **内容引用**：JSON 目录 `DwarfCorpContent/World/*` + `Entities/*`；Mod 优先（`DirectorySearchList` Mod 在前，`LoadJsonListFromDirectory` 重复名不加入）；`VoxelLibrary` 按目录枚举顺序重编 `VoxelType.ID` 并校验 ≤256——**ID 不稳定**，所以存档用名称映射。
- **随机与确定性**：无固定种子快照；`MathFunctions.Random` 全局 `Random` 被多线程共享；`Dictionary/HashSet` 遍历序影响 `TaskManager.GetBestTask` 同分；`WorldTime.Update` 用 `ElapsedGameTime.Milliseconds`（只取毫秒余数）；非确定，无回放/锁步。
- **可抄**：区块名称重映射；元数据与世界分离；缩略图在渲染线程生成；Mod 类型进档（但应改为显式 schema 而非 `$type`）。
- **不可抄**：`TypeNameHandling.Auto`/`PreserveReferencesHandling`；全局静态 `Library`/`GameSettings.Current`/`EntityFactory.World`；`.Milliseconds`；`catch(Exception){}`。
- **锚点**：`08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`；`World/WorldManager-Saving.cs:14-63`；`AssetManagement/FileUtils-SaveJson.cs:13-70`；`World/WorldTime.cs:71`；`TaskManagement/TaskManager.cs:33,63-99`。

### A-10 16-veloren（按数据寿命分层的持久化）

- **容器**：① 角色数据 SQLite（`saves/db.sqlite`，`refinery::embed_migrations!` 71 个 SQL 迁移，WAL、busy_timeout 250ms）；② rtsim 世界状态 MessagePack（`rtsim/data.dat`，每 60 秒整对象克隆给专用线程）；③ 世界地图 bincode `WorldFile::Veloren0_5_0/0_7_0` + `into_modern`；④ 区块方块改动 bincode（`persistent_world` 实验 feature，启动 warn “may break…without migration”）；⑤ `.ron`/toml 配置。
- **版本与迁移**：玩家数据用 SQL 迁移；rtsim `CURRENT_VERSION=11` 不匹配即回退重新生成（清空 NPC/关系/资源丰度）；读档后 `Migrate` rule 按最新 world 对账（删不存在站点/建新站点/无家 NPC 选站/按航线停靠点重配飞艇）；方向性状态 `Actor::mode/controller/brain/inbox` 用 `#[serde(skip)]`。
- **内容引用**：RON 资产 + `.ftl` 本地化；WASM 插件（`wasm32-wasip2`，`plugin.toml` + WIT）。
- **随机与确定性**：`Actor.seed` + `RandomPerm/RandomField` 用于外观/名字/错峰；`Data::generate` 由世界种子派生 `SmallRng`；**rtsim 每 tick 用 `ChaChaRng::from_seed(rand::rng().random())`**→非确定；saves 主线程整对象克隆 60s 一次（TODO slow jobs）。
- **可抄**：按“寿命/可变性”分层（SQL 迁移 / 版本化枚举 / 整包）；读档后对账 `Migrate`；方向性状态不持久化。
- **不可抄**：rtsim 版本不符清空玩家可见历史；在线路径不 tick 的经济；`rand::rng()` 进入模拟。
- **锚点**：`16-veloren:rtsim/src/data/mod.rs:37-42`；`rtsim/src/rule/migrate.rs:21-205`；`rtsim/src/rule/npc_ai/mod.rs:182`；`server/src/persistence/mod.rs:46-52,166-181`；`world/src/sim/mod.rs:545-586`；`server/src/rtsim/tick.rs:540-547`。

### A-11 14-space-station-14（原型差异存档 + 预测/回滚 + 回放=消息流）

- **容器**：地图 YAML + 实体按原型分组：`EntityData` 以 YAML uid 为键存 `MappingDataNode`，`Prototypes` 按原型 ID 分组；`PrototypeCache` 缓存相对原型未改动的字段，从而压缩体积并让原型改动自动影响旧地图；`MapFormatVersion=7`（v3 按原型分组、v5 瓦片 TypeId 改 int、v6 加元数据）；`EntityUid/NetEntity/MapId` 自定义节点类型。
- **版本与迁移**：`Resources/migration.yml` 仅做旧实体原型 ID→新 ID/`null`；字段级靠 `[DataField]` 别名/`ISerializationHooks`/自定义 TypeSerializer 容错；`MapFormatVersion` 与 `migration.yml` 是两套独立机制；玩家永久数据用 EF Core（SQLite/Postgres）迁移。
- **内容引用**：YAML 多父继承/`abstract`/partial 覆盖；`[UnsavedComponent]`/`BeforeSerializationEvent` 控制存档范围；`HTNComponent.Plan` 等运行时缓存不存（TODO）。
- **随机与确定性**：非确定性锁步；预测随机按 `NetEntity+tick` 播种且不得用于重大随机（15-ss14-docs）；定时循环用 `NextUpdate += Interval` + `[AutoPausedField]` + `TimeOffsetSerializer`；客户端预测：输入队列 + `PredictTicks` + `ResetPredictedEntities`（按服务器状态回填被预测修改的组件、删预测实体、补回被预测删除的组件）；`ComponentHandleState` 需幂等。
- **回放/验证**：`IReplayRecordingManager.RecordServerMessage` 记录服务器网络消息 + 初始状态，`Content.Replay` 播放客户端；不是确定性重算；`Content.YAMLLinter` 起 server/client 校验全部原型；310 个集成测试文件。
- **可抄**：原型差异压缩；`migration.yml`；时间戳循环与暂停偏移；预测回滚的 Dirty 集合思路；PVS 预算与 20 tick 脏缓冲。
- **不可抄**：把“回放”当确定性重算（它是消息录制）；字典枚举式查询；每 tick 全量遍历；`PauseUpdating` 单 bool。
- **锚点**：`14-space-station-14:RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:38-43,102,686`；`RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704`；`RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29`；`RobustToolbox/Robust.Shared/CVars.cs:288-348`；`Resources/migration.yml:1`；`15-ss14-docs:src/en/ss14-by-example/prediction-guide.md:433-507`。

### A-12 33-zhulu-rebuild / 34-worldbox-multiplayer（快照权威与权威主机镜像）

- **33 容器**：`<saveFolder>/zhulu_snapshot.json`（gzip 可选，读端按 `1F 8B` 识别）；`ZhuluSnapshotV5{Version=5, WorldId, SavedAtYear, Sections}`；25 个分区注册 `ISnapshotSection<TState>{CaptureStates, ApplyStates}`；`StrictSave` 失败抛 `ZhuluSaveBlockedException` 上抛阻断宿主存档；`.tmp`+`File.Replace`、`.bak.1/.bak.2`（`BackupDepth=3`）；读档回退链主→bak1→bak2→旧 `.bak`；`world_id` 与宿主 `MapStats.custom_data["zlr_world_id"]` 交叉校验；`Version<5` 硬切。
- **33 内容/随机**：强类型 POCO 分区（摒弃竖线串）；`LlmCommentStore` 评语/断代史入快照（读档不重算）；`DeterministicRandom.Roll01` FNV-1a+盐+24 位；`_pendingNameSync` 处理 `loadWorld` 时 `World.world` 仍为旧世界的时序。
- **34 容器/协议**：复用 WorldBox 原生 `SavedMap.toZip()`（zlib JSON）作快照；协议 `WBMP/4` 握手不匹配拒绝；`MirrorMessage{Kind, SenderId4, Epoch, Payload}`；`SnapshotMark{TransferId, TargetId4, Epoch}`；快照独立 channel 1 分 48KB 块；三同步层：事件钩子 + 100ms/500ms/1s/2s/5s 差分轮询 + 30s roster 对账；每秒最多 60 actor 轮转 Patch；Patch 合并 `ObjectCreationHandling.Replace + DefaultValueHandling.Include`；`PeriodicSnapshotSeconds=0`；晋升 King 时 `RaiseIdCounters`/清脏 zone/重置 AI/清销毁队列。
- **可抄**：快照即权威 + 严格存档；原子写/多代备份；world_id 防串档；LLM 结果入档；权威主机 + 事件镜像 + 按需快照交接；Epoch 门控；轮转预算。
- **不可抄**：硬切 v<5 对旧玩家档不友好（原型期可接受）；宿主 `custom_data` 当业务权威；34 无服务端世界持久化、无主机迁移协议、`string.GetHashCode()` 指纹；周期全量快照。
- **锚点**：`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158,164-242`；`Scripts/Persistence/ZhuluSaveSchema.cs:25-132`；`Scripts/Persistence/ZhuluSnapshotCodec.cs:25-60`；`Scripts/Core/DeterministicRandom.cs:16-56`；`Scripts/Interop/LlmCommentStore.cs:25-44`；`34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267-279,336-355`；`src/Client/Mirror/MirrorManager.cs:159,1871-1893,2310-2448,2453-2528,2657-2801`；`src/Client/Mirror/GameHooks.cs:680-702`。

### A-13 其余项目速卡（每条 3–5 行）

- **19-citybound**：`ActorSystem::new_mmap_persisted` mmap 持久化；`PrototypeID::from_influences` 内容哈希；`KnownState` 增量同步；服务端权威 + WASM Actor；`thread_rng` 用于 `uuid()`/`TripCreator` 破坏跨会话内容 ID；无回放。锚点 `cb_server/main.rs:51-107`、`cb_planning/src/lib.rs:632-643`。
- **02-gaia-maker**：`Planet` 即存档（rmp + `SaveFile` 头 + zstd level 3），`Sim` 读档重建；自动存档 `cycles % 1000`；`Sim.rng` 不存档、`FixedUpdate` 用 `Time<Real>` 自门控；RON 冗余被 serde 忽略；CI 跑 `cargo test` 但 0 测试。锚点 `src/saveload.rs:57-189`、`src/planet/sim.rs:97`、`src/manage_planet.rs:227-232`。
- **03-worlds**：XML `XmlSerializer` 整对象图；`Synchronize` 折叠运行时容器；`DoNotSerialize` 事件由 `CellGroup.FinalizeLoad` 重建；地形只存修改格列表、读档重算后覆盖；局部 RNG `hash(Seed, cell, date, offset)` 无状态；`SaveLoadTest` 存读续跑回归；无显式保存版本字段。锚点 `TerrainCell.cs:960-991`、`World.cs:618-723,2350-2514`、`SaveLoadTest.cs:15-80`。
- **23-thrive**：`.tar.gz` = `save_info` JSON + 二进制归档 + `screenshot.png`；`IArchivable` 逐类 `SERIALIZATION_VERSION` + `CanBeReferencedInArchive`（环引用）；`ThriveArchiveManager` 注册表；`SaveUpgrader`/`ISaveUpgradeStep`；ECS 存档写 `world.Id/Size`、引用写 `(Id,WorldId,Version)` 再 `OldToNewEntityMapping`；Auto-Evo 显式种子不保证整体确定。锚点 `EntityWorldSerializers.cs:27-120`、`doc/saving_system.md:16-160`、`ThriveArchiveManager.cs:20-40`。
- **24-alien**：`.sim` = zstd（level 13、≤8 线程）+ cereal `PortableBinaryArchive` + 版本串；主版本 <5 拒绝（不做迁移）；`.genome` 是单构造器细胞的 `ContentDesc`，复用 `.sim` 容器；字段号 `SerializationScope` + `defaultObject` 省略缺省；外部只碰 `*Desc`，运行时 `TO` 可重排，稳定 ID 不变；随机来自主机 `rand()` 不可复现。锚点 `SerializerService.cpp:1928-1970`、`VersionParserService.cpp:67-81`。
- **25-fantasy-map-generator**：`.map` 为 CRLF 行记录、按固定行号下标存放；头 `VERSION|license|date|seed|width|height|mapId`；`auto-update.ts`（2705 行）按版本顺序只在旧版加载时迁移一次；`options.map` 随图存、`options.generation`/`options.app` 不随图存；`Grid.generate` 首行 `Math.random = Alea(seed)`（新增随机调用即改全图）；4 套重建路径漂移；战斗模拟器可 headless 重放。锚点 `src/services/io/save.ts:72-221`、`auto-update.ts:131-176`。
- **26-worldengine**：`.world` protobuf proto2，tag `'Woen'` + 版本 `0x00140000`；`GenerationData` 只存 `seed/n_plates/ocean_level/step`，不存 `temps/humids/gamma/curve`；`worldengine_version` 只写不读；HDF5 可选但 CLI 只读 protobuf；100 个子种子冻结并由测试锁 RNG 序列；无回放。锚点 `generation.py:218-233`、`world.py:220,289-370`、`World.proto:44-49`。
- **04-songs-of-foss**：bitser 自研二进制对象图（`registerClass`、`serialize_async` 每 1000 Tile `yield`）；整世界含 raws 实例引用；无存档版本号、无 RNG 状态；运行期用未种子化 `love.math.random`；`align_rng` 用 `randomness:new(seed+19832)` 对齐原 C++ RNG 序列；岩层选择用 `pcg_hash`。锚点 `sote/engine/bitser.lua:155-440,396-440`、`sote/libsote/gen-rocks.lua:13-20`。
- **21-sandspiel**：4B `Cell{species,ra,rb,clock}` 同时是状态/RGBA/PNG；存档丢弃 `clock`；`md5(cells)` 内容 ID + `parent_id` Fork 树；撤销 50 快照×360KB；不保存 `winds/burns/rng/generation`；`js_sys::Math::random()` 破坏固定种子；写戳 u8 约 128 tick 回绕 `[推断]`。锚点 `crate/src/lib.rs:28-36,42,286-301`、`functions/src/index.ts:138-139`。
- **09-goblin-camp**：Boost 二进制 + 魔数 `0x47434d50` + 1B 版本 `0x01` + 压缩标志（zlib level 6）+ 保留；`BOOST_CLASS_VERSION` 逐类迁移（Map 0/1/2、JobManager 0、Camp 0/1/2、NPC/Job ≥1）；读档后 `TranslateContainerListeners/ProvideMap/TranslateMembers` 重连裸指针；实体类型按名、物品类型/类别按整数；全局 `Random` 时间播种；无回放。锚点 `Source/Config/Serialization.cpp:45-97,148-262`、`Source/Util/Game.cpp` 等（报告 §9）。
- **10-project-porcupine / 11-porcupine-fork**：JSON `.sav`（`World.ToJson`）；`Parameter.ToJson` 只写第一个子键（多参数家具丢失）；`Character.ToJSon` stats/needs 读档不恢复；无版本号；`Scheduler.FromJson` 按原型名重新排程；11 分叉增加可序列化 `ScheduledEvent`/自动存档；`JobManager` 任务队列完全未序列化；`Seed` + `UnityEngine.Random.state` 但混用 `System.Random`/`UnityEngine.Random`；可变帧 `TimeManager`。锚点 `Parameter.cs:242-255`、`World.cs:308-329,350-371`、`Scheduler.cs:32-233`。
- **27-neighborly / 30-worldbox-llm**：27 只有 `to_json` 导出（seed/gameobjects/events/data_tables），无读档、无版本、无 RNG 状态、`LifeEvent.to_dict` 不含 `_data`；30 无持久化、刷新回 `INITIAL_STATE`、无 `schemaVersion`、日志只存最后一条响应。二者共同教训：导出≠存档、LLM 世界也需要事件日志/版本/tick 编号。
- **05-stella-dei**：`saves/abc/metadata.json` + `planet.dat`（6 组 f32 小端），无读档函数、无版本、无 RNG；主线程渲染与更新线程竞争写读同一批数组 `[推断]`。锚点 `src/states/play.zig:1073-1137`。
- **35-dfhack / 36-df-structures**：35 旁路 JSON `save/current/dfhack-*.dat` + 负数伪 ID、无版本字段；轮询差分 `EventManager`；`CoreSuspender` 协作暂停点；36 用 XML IDL 生成布局/反射/查找，`write_file/read_file(loadversion)`、`save_version/original_save_version`、CI 类型尺寸 PR diff、单调 u32 ID + `max_id` 恢复。锚点 `Persistence.cpp:202`、`df.world.xml:686`、`StructFields.pm:667-793`。
- **32-worldbox-mcp**：`SaveFileReader` 的 stat-before-open/大小上限/撕裂读检测、`LoadWorldCommand` 主线程编组、路径规范化包含判定；世界通过游戏原生字节与 `bytes_b64`；`GetMethod(name,flags)` 遇重载抛 `AmbiguousMatchException`（反射缓存教训）。锚点 `SaveFileReader.cs:43-104`。
- **22-sands-of-rust / 05-… / 21-…**：GPU 纹理状态没有 `readPixels`/存档；`f32 timeStep mod 4` 长期失真 `[推断]`；结论：权威状态必须留在 CPU 可序列化层，GPU 只做视觉/独立小游戏。

## B. 《草案 12-确定性存档与重放》逐节校核与修订建议

> 结论：草案 12 的骨架（术语/不变量 D1–D8、8 阶段、SplitMix64 无状态流、裁决四元组、三缓冲发布、差量按 ID、命令 epoch、19 段 WBSV、9 步读档、10 项结构校验、`Assumption` 迁移、内容寻址撤销、`world_hash`、重放测试命令）与项目群证据高度一致，**建议保留**；以下是逐节“保留/补强/风险”与可直接写入草案的修订点。

| 草案节 | 现状要点 | 证据评估 | 修订建议（可执行） |
|---|---|---|---|
| §0 术语与不变量 | 10 tick/s、400 tick/年；D1–D8 八条不变量；验收“与线程数/分批/帧率/槽位复用无关” | ✅ 与 Widelands/Alice/Rim-rs 一致；⚠️ 缺“镜头/活跃块”与“跨平台/跨构建”两条 | 增加 **D9 镜头/热块不变性**（全图常热 vs 默认热块+相机移动，同 tick `world_hash` 相同）与 **D10 速度不变性**（1×/10×/暂停恢复，同 tick `world_hash` 相同）；在验收后加括注“L1=同构建同平台；跨平台另立 L2”（`草案:12-确定性存档与重放.md:6-27`；本专题 D12-03/D12-08） |
| §1 单步阶段时序 | 8 阶段，3/4 并行、其余单写者；§1.1 截止点表 | ✅ 与 Alice `single_game_tick`、Widelands 命令/同步流一致；⚠️ 未写阶段 2 并行的边界冲突处理 | 明确阶段 2“按空间块各写各的脏格”的跨块规则：只读邻块快照 + 自己写自己（owner-computes）或双缓冲；若火/流体跨块，需在阶段 2 用双缓冲或归档（SS14 LINDA 思路）；每阶段开始/结束各打一个 `phase_hash` 调试钩子（开发模式） |
| §2 随机流 | SplitMix64 `stream(seed, sys, entity, tick, salt)`；五条硬规则；`salt` 计数器入档 | ✅ 与 Alice/Worlds/Zhulu 一致；⚠️ `below()` 为乘法降偏差、未写 rejection；未列测试向量 | 补 SplitMix64 测试向量表；注明 `below` 偏差 < n/2^32（概率用途可接受；严格无偏加一次 rejection）；补 `SysId` 固定表“只追加、不重排”（参考 Widelands `queue_cmd_ids.h` 的 DO NOT CHANGE 注释）；`stream()` 里 `sys+1` 的域分离写进注释防止 `sys=0` 退化 |
| §3 裁决四元组 | `OrderKey{tick, phase, priority, id}`；`merge()` 分区分区索引+全排序 | ✅ 与 Widelands `pairid`、Rim-rs `BTreeMap` 一致 | 明确 `id` 单调稳定（不复用）；若同一 `(tick,phase,priority,id)` 可能多条（如一次攻击多个目标），加 `salt: u32` 作第五键或保证 `id` 唯一；补“意图逆序/槽位交换测试”实现（已列） |
| §4 快照与差量 | 三缓冲 + `ArcSwap`；`Delta{head, changes}`；`Change::{Upsert,Remove,Terrain,Owner}`；短动作保留 | ✅ 与 Ashfolk `WorldMirror`/WBMP `SnapshotMark`/Powder Toy 快照差分一致；⚠️ 只有发布侧，无“发布→回放/存档”共用的序列化 | 让 `Delta` 的 `BatchHeader` 与 `wb_save` 的 `Manifest` 同构（`world_id/epoch/seq/prev_seq/from_tick/to_tick/data_hash`）；`Change` 支持 `FromSnapshot` 以重建回放关键帧；明确 `seq` 单调与丢批次检测（`prev_seq`） |
| §5 命令 | `Command{seq, kind}`；去重；暂停/撤销/读档/换世界作废在途 + epoch | ✅ 与本专题 A2/A6 一致；⚠️ 自动存档不在 `CommandKind` 示例中；`Speed` 写进命令但未定义它与状态的关系 | 把 `AutoSave`、`RecordReplay(bool)`、`SetReplayMarker` 加入命令（或独立系统命令）；明确 `Speed` 只改墙钟节奏、**不进** `world_hash`（与 D10 一致）；`CommandKind` 枚举用 `#[repr(u16)]` 显式判别号，追加不重排 |
| §6 存档格式 | magic `"WBSV"`、19 个固定段、`blake3` 全文；分块 RLE；冷热分离；批次头 | ✅ 与 Mindustry 区段/Alice 段/Thrive 冷热一致；⚠️ 固定段序缺 TOC/每段版本/每段 hash；缺压缩说明（00 说 CRC 而 12 用 blake3）；缺 `chunks_state`/`mods`/`patches` 段 | 加 **段目录 TOC**（id/version/flags/offset/comp_len/raw_len/section_hash）；`file_hash` 放尾；每段可选 zstd（01 段 meta 用 JSON）；新增段 11 `chunks_state`（`SimMode/last_tick`）、段 12 `mods`（`mod_id/data_version`）、段 13 `patches`；头中加 `format_major/minor`（草案现无显式 major/minor 字段，段 1 仅 `major/minor` 在头）；`rule_hash/content_hash/generator_fp` 写进头并进入 `world_hash`/校验；明确 `content_hash` 含字段值；`meta` 可单独读供菜单（Mindustry `SaveMeta`/Thrive `save_info`） |
| §7 读档流程 | 9 步：头/长度 → CRC → 迁移 → 解码 → 10 项结构校验 → 重建索引 → 核账 → 比对 hash → swap；异常档隔离 | ✅ 与 Alice `fill_unsaved`、Zhulu 严格存档、CDDA 审计一致；⚠️ 第 2 步写“校验 CRC（段 19）”，但段 19 是全文 blake3，且未说“每段先验 hash”；`Swap` 前应校验 `world_id` | 第 2 步改为“逐段 `section_hash` + 文件 `file_hash`”；第 5 步前加 `world_id` 比对（`Loaded.world_id != expected` → 拒绝，参考 Zhulu）；第 8 步 `content_hash/generator_fp` 不一致时分三档：仅提示（规则/内容未影响状态）、禁用回放、拒绝（结构不兼容）；`save.tmp` + `fsync` + `rename` + `.bak` 保留 3 代；读档前检查磁盘空间（Widelands 256MB） |
| §8 迁移 | `major/minor`、`migrate_vN_to_vN+1`、`Assumption` 四类、禁止静默补传记、旧档副本 | ✅ 与 CDDA/KeeperRL/Azgaar/Zhulu 一致；⚠️ 缺“内容 ID 迁移表”与“旧档夹具测试”；“只允许向前迁移一步”与“minor 可跳版本”表述可更精确 | 明确“`major` 迁移函数可链式串接（v1→v2→v3）但每步函数只向前一步；`minor` 仅追加字段可跳读”；增加 `content_migration` 表（RON：`old_id → new_id | null | {to,fields}`，CDDA `MIGRATION`/SS14 `migration.yml` 模式）；每个历史 `major` 留金样（`saves/fixtures/vN/*.wbsv`）与迁移后 `world_hash`；数据/规则/生成器三个指纹变化各有告知策略（Ashfolk 弹窗；Mindustry 内容名重映射） |
| §9 编辑撤销 | 8KiB 不可变页 + 内容寻址 + `BTreeMap` 页表 + cap 4096 页 | ✅ 与 Powder Toy 快照差分、Citybound 内容哈希一致；⚠️ 页面大小/共享需与地形/实体变更粒度匹配；未说“撤销与回放/存档的关系” | 明确“撤销是编辑历史（用户神力），不是模拟历史”；撤销后 `tick` 不回退、只回滚编辑（与草案 §9 `on_undo` 一致）；将“编辑页哈希”与 `world_hash` 解耦；考虑采用 Powder Toy 差分（`SnapshotDelta`）作为页内压缩替代每页全拷贝；`cap_pages` 触发淘汰时保留“用户锁定页” |
| §10 重放测试 | `world_hash` 只吃稳定 ID + 事实列；四条 CLI（threads/batch/step/save-every）；失败输出首分歧 tick/phase/entity | ✅ 与 Alice/Widelands/草案 14 一致；⚠️ 缺“回放文件格式（录制/回放/分享）”与“速度/暂停/恢复矩阵”“损坏注入”“迁移夹具” | 增加 **NWRP v1 回放格式**（本专题 A6：头含 build/content/rule/gen 指纹 + 初始快照 + tick/seq 命令 + 周期 StateHash + End）；`wb_headless replay --record/--verify/--diff a b`；新增 D9/D10 测试；损坏注入矩阵（翻转一字节/截断/伪造长度/高版本）；CI 分层（快集 vs 夜间长程） |
| §11 前作证据 | 11 条前作现象→对策表 | ✅ 与本专题项目证据方向一致；⚠️ 仅前作，未覆盖项目群 | 扩展为“项目群证据 → 对策”两张表：一张“可抄”（Widelands/Alice/Powder Toy/Mindustry/Zhulu/Ashfolk），一张“禁抄”（Rim-rs serde default/DefId、DwarfCorp TypeNameHandling、Mindustry legacy if、Veloren purge、Porcupine ToJson） |
| §12 读完必须能回答 | 5 个问题 | ✅ | 增补：① 为什么“同构建同平台”是 L1、跨平台要另付什么代价？② 活跃块积分与确定性冲突怎么测？③ `content_hash/generator_fp/rule_hash` 各覆盖什么？④ 为什么回放必须校验 build_hash/content_hash？⑤ 为什么 TOC/分段 hash 优于固定段序+全文 hash？ |

### B-1 对草案 13/14 的交叉影响

- **草案 13 §5 活跃块/积分**：`SimMode::Integrated{last_tick}`、按块错相、激活补结必须满足 D9（详见主文 D12-08）；若求值函数与步进函数不是同一语义，则把“积分”降级为“延迟结算”（每 tick 仍走同一函数，仅分帧执行），不允许近似替换。
- **草案 13 存档预算（默认 ≤8 MiB、小 ≤2 MiB）**：以全量 RLE+zstd 为基线；若 1024² 存档实测超预算，再启用 A7 增量（S2），不要一开始就上增量。
- **草案 14 §5**：已含 threads/batch/step/save-every、损坏存档“指出偏移、原档不变、进程不 panic”；建议补 D9/D10、跨速度矩阵、迁移夹具、回放 `--verify`；把长程用例放夜间。
- **草案 02 §4–§5**：确定性清单 1–6 条（无状态随机、浮点只做显示、并行合并顺序固定、禁 HashMap、CI `replay`）与主报告一致；建议补“禁 `thread_rng/SystemTime/Instant`、禁模拟内 `sin/cos/exp/pow`（除非查表/自研）、`Speed` 不入哈希、`build_hash` 记录”。

## C. 本次源码锚点核验台账（直接回读 `repos/`）

> 方法：用脚本按“文件存在 + 行数 ≥ 行号 + 该行文本包含符号名/关键字”检查；`核验`=命中；`起行命中`=锚点区间起始行命中但区间内未逐行复读；`路径校正`=报告路径与仓库不一致，已给出正确路径。核验日期 2026-12-17。

| # | 锚点 | 行数 | 核验行文本/符号（摘要） | 状态 |
|---|---|---|---|---|
| 1 | `12-mindustry:annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-54` | 363 | `revisions.add(json.fromJson(Revision.class, fi))` / `revisions.sort(r -> r.version)` | 核验 |
| 2 | `12-mindustry:…/EntityIO.java:92` | 363 | `st("write.s($L)", revisions.peek().version)` | 核验 |
| 3 | `12-mindustry:…/EntityIO.java:100,119-121` | 363 | `short REV = read.s()`；`throw new IllegalArgumentException("Unknown revision '...")` | 核验 |
| 4 | `12-mindustry:…/EntityIO.java:131,207` | 363 | `void writeSync(...)`；`void writeInterpolate(...)` | 核验 |
| 5 | `12-mindustry:core/src/mindustry/io/SaveVersion.java:70,83` | 677 | `readRegion("map", …)`；`writeRegion("content", …)` | 核验 |
| 6 | `12-mindustry:…/SaveVersion.java:213` | 677 | `public void writeMap(DataOutput stream)`（RLE 起段） | 核验 |
| 7 | `12-mindustry:…/SaveVersion.java:604,627,656` | 677 | `writeDataPatches`；`readContentHeader`；`writeContentHeader` | 核验 |
| 8 | `12-mindustry:core/src/mindustry/io/SaveIO.java:45,49,59,63` | 204 | `file.moveTo(backupFileFor(file))`；`backupFileFor(file).moveTo(file)`；`isSaveFileValid(backupFileFor(file))` | 核验 |
| 9 | `12-mindustry:core/src/mindustry/core/NetClient.java:630` | 837 | 注释 “far from a guarantee that random state is synced…” | 核验 |
| 10 | `12-mindustry:core/src/mindustry/core/NetServer.java:1148` | 1490 | `Call.stateSnapshot(state.wavetime, state.wave, …)` | 核验 |
| 11 | `13-widelands:src/logic/game.h:70` | 588 | `enum SyncEntry : uint8_t {` | 核验 |
| 12 | `13-widelands:src/logic/game.cc:147` | 2030 | `void Game::SyncWrapper::data(void const* const sync_data, size_t const size)` | 核验 |
| 13 | `13-widelands:src/logic/game.cc:958,976,1027` | 2030 | `StreamWrite& Game::syncstream()`；`void Game::report_desync(int32_t)`；`uint32_t Game::logic_rand()` | 核验 |
| 14 | `13-widelands:src/logic/replay.cc:53,201,220` | 306 | `constexpr uint32_t kReplayMagic = 0x2E21A102;`；`save_handler.save_game(...)`；`"Reloading the game from replay"` | 核验 |
| 15 | `13-widelands:src/commands/cmd_replay_sync_write.h:26` | — | `constexpr Duration kReplaySyncInterval(200);` | 核验 |
| 16 | `13-widelands:src/network/gamehost.cc:2105` | 2750 | `void GameHost::request_sync_reports()` | 核验 |
| 17 | `13-widelands:src/commands/cmd_queue.h:28` | 99 | `constexpr uint32_t kCommandQueueBucketSize = 65536;` | 核验 |
| 18 | `13-widelands:src/commands/queue_cmd_ids.h:39` | 131 | `// The command types are used by the QueueCmdFactory…`（DO NOT CHANGE 注释在文件头） | 起行命中 |
| 19 | `13-widelands:src/economy/economy.cc:856` | 1390 | `cost = best_route.get_totalcost();`（`pairid` tie-break 在 856-878 区间内） | 起行命中 |
| 20 | `13-widelands:src/scripting/persistence.cc:151` | 303 | `/* Those are the globals that will be regenerated…`（`kPersistentGlobals`） | 核验 |
| 21 | `13-widelands:src/map_io/map_object_saver.h:30` | 109 | 注释块起（`MapObjectSaver` 类） | 起行命中 |
| 22 | `13-widelands:src/ai/defaultai.cc:552` | 8408 | `gametime + kDiplomacyInterval + Duration(RNG::static_rand(30) * 1000)` | 核验 |
| 23 | `13-widelands:src/logic/filesystem_constants.h:25` | — | `constexpr unsigned long long kMinimumDiskSpace = 256*1024*1024;` | 核验 |
| 24 | `17-project-alice:src/gamestate/system_state.cpp:4937` | 6932 | `void state::single_game_tick() {` | 核验 |
| 25 | `17-project-alice:src/gamestate/system_state.cpp:5592` | 6932 | `sys::checksum_key state::get_save_checksum() {` | 核验 |
| 26 | `17-project-alice:src/gamestate/system_state.hpp:890` | 1243 | `uint32_t game_seed = 0; // do *not* alter this value, ever` | 核验 |
| 27 | `17-project-alice:src/gamestate/serialization.cpp:114-124` | 1447 | `write_compressed_section(...)` + `ZSTD_compressBound` + 两个 uint32 长度 | 核验（路径校正：`src/gamestate/`） |
| 28 | `17-project-alice:src/gamestate/commands.cpp:6120,6130` | 8402 | `void advance_tick(...)`；`void execute_advance_tick(...)` | 核验（路径校正：`src/gamestate/`） |
| 29 | `17-project-alice:src/network/network.cpp:1583` | 2506 | `void dump_oos_report(sys::state& state_1, sys::state& state_2)` | 核验 |
| 30 | `17-project-alice:tests/determinism_tests.cpp:95` | 592 | `void compare_game_states(sys::state& ws1, sys::state& ws2)` | 核验 |
| 31 | `17-project-alice:src/headless_run.hpp:62` | 118 | `inline void run(sys::state& state, int years, std::string const& dump_dir)` | 核验 |
| 32 | `18-cataclysm-dda:src/savegame.cpp:84` | 2163 | `const int savegame_version = 40;` | 核验 |
| 33 | `18-cataclysm-dda:src/savegame.cpp:170,443` | 2163 | `std::string scent_map::serialize(bool is_type) const`；`void overmap::unserialize(...)` | 核验 |
| 34 | `18-cataclysm-dda:src/savegame_json.cpp:721,947,2180,2218,3296` | 5658 | 多处 `if (savegame_loading_version <= 31)` / `<= 28` / `< 40` / `<= 38` / `< 36` | 核验 |
| 35 | `18-cataclysm-dda:src/item_factory.cpp:4694` | 5434 | `jo.throw_error("`id` of `MIGRATION` is neither string nor array")` | 核验 |
| 36 | `18-cataclysm-dda:src/mapbuffer.cpp:233` | 452 | `void mapbuffer::save_quad(...)` | 核验 |
| 37 | `06-rim-rs:crates/rimworld_sim/src/sim/save.rs:28,40,92,133,199` | 255 | `SAVE_VERSION: u32 = 1`；`struct SaveGame`；`/// FNV-1a over every Def table's names in order.`；`forget_unsaved_state`；`pub fn load(...)` | 核验 |
| 38 | `06-rim-rs:crates/rimworld_sim/src/rand.rs:64,69` | 403 | `pub fn push_state(&mut self)`；`pub fn push_state_seeded(&mut self, seed: i32)` | 核验 |
| 39 | `06-rim-rs:crates/rimworld_sim/src/sim.rs:150` | 4258 | `rng: Rand,`（SUMMARY 写 155，实际 150） | 核验（行号校正） |
| 40 | `06-rim-rs:crates/rimworld_sim/src/camera.rs:28-42,82-90` | 134 | `ZoomRange::from_root_size`（28-42）；`pub fn update_rate(...)`（82-90，注释“zoom range + 1 when in view, else 15”） | 核验 |
| 41 | `01-ashfolk:src/simulation/saved-world.ts:204,241,335` | 363 | `export const savedWorldStateSchema = z.object({`；`function doRiversFollowTerrain(...)`；`function hasLandChanged(...)` | 核验 |
| 42 | `01-ashfolk:src/generation/generation-fingerprint.ts:45` | 111 | `export function generationFingerprint(world: GeneratedWorld, legacy?: LegacyVegetation): number {` | 核验 |
| 43 | `01-ashfolk:src/simulation/simulation.ts:272,340,375` | 969 | `#hasPendingEdits`；`snapshot(): SimulationSnapshot | null`；`restore(snapshot)` | 核验 |
| 44 | `01-ashfolk:docs/plan.md:80` | 730 | `## Saves come first`（0.6.4 事故段起始附近） | 核验 |
| 45 | `07-keeperrl:main_loop.cpp:96-98` | 1541 | `bool MainLoop::isCompatible(int loadedVersion)` 与返回式 | 核验 |
| 46 | `07-keeperrl:game.cpp:54,60,62` | 1004 | `void Game::serialize(Archive& ar, const unsigned int version)`；`ar(enemyAggressionLevel)`；`NONE` | 核验 |
| 47 | `07-keeperrl:pretty_archive.cpp:130` | 567 | `PrettyInputArchive::parseDefs(...)` | 核验 |
| 48 | `07-keeperrl:util.h:888` | 1919 | `extern RandomGen Random;` | 核验 |
| 49 | `08-dwarfcorp:DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:18,31-33,65` | 137 | `public class ChunkFile`；`VoxelTypeMap/GrassTypeMap/DecalTypeMap`；`private void Remap(...)` | 核验 |
| 50 | `08-dwarfcorp:DwarfCorp/World/WorldManager-Saving.cs:14` | 65 | `public void Save(WorldManager.SaveCallback callback = null)` | 核验 |
| 51 | `08-dwarfcorp:DwarfCorp/World/WorldTime.cs:71` | 125 | `…ElapsedGameTime.Milliseconds * Speed…` | 核验 |
| 52 | `16-veloren:rtsim/src/data/mod.rs:37` | 166 | `pub const CURRENT_VERSION: u32 = 11;` | 核验 |
| 53 | `16-veloren:rtsim/src/rule/migrate.rs:21` | 206 | `impl Rule for Migrate {` | 核验 |
| 54 | `16-veloren:rtsim/src/rule/npc_ai/mod.rs:182` | 1781 | `rng: ChaChaRng::from_seed(rand::rng().random::<[u8; 32]>())` | 核验 |
| 55 | `16-veloren:server/src/persistence/mod.rs:46` | 255 | `// See: … refinery::embed_migrations…` | 核验 |
| 56 | `16-veloren:server/src/rtsim/mod.rs:56` | 383 | `let ignore_version = std::env::var("RTSIM_IGNORE_VERSION").is_ok();` | 核验 |
| 57 | `14-space-station-14:RobustToolbox/Robust.Shared/EntitySerialization/EntitySerializer.cs:43,102,686` | 1158 | `public const int MapFormatVersion = 7;`；`PrototypeCache` 声明与使用 | 核验 |
| 58 | `14-space-station-14:RobustToolbox/Robust.Client/GameStates/ClientGameStateManager.cs:637,704` | 2054 | `public void PredictTicks(GameTick predictionTarget)`；`public void ResetPredictedEntities()` | 核验 |
| 59 | `14-space-station-14:RobustToolbox/Robust.Shared/Replays/IReplayRecordingManager.cs:29` | 246 | `void RecordServerMessage(object obj);` | 核验 |
| 60 | `14-space-station-14:RobustToolbox/Robust.Shared/CVars.cs:288` | 2252 | `CVarDef.Create("net.pvs_range", 25f, …)` | 核验 |
| 61 | `14-space-station-14:Resources/migration.yml:1` | 1184 | `# This is a basic dictionary that maps old entity prototype ids to new ids…` | 核验 |
| 62 | `20-powder-toy:src/client/GameSave.cpp:466,2689,2732` | 2914 | `readOPS(...)`；`if (ensureDeterminism)`；`serialiseOPS` 函数体（`finalData`） | 核验 |
| 63 | `20-powder-toy:src/simulation/Snapshot.cpp:3` | 45 | `uint32_t Snapshot::Hash() const` | 核验 |
| 64 | `20-powder-toy:src/simulation/SnapshotDelta.cpp:5` | 293 | 注释 “A SnapshotDelta is a bidirectional difference type…” | 核验 |
| 65 | `20-powder-toy:src/common/tpt-rand.cpp:12-23` | 70 | `RNG::next()` xorshift128+（`rotl(s0,55)` / `rotl(s1,36)`） | 核验（路径：`src/common/`） |
| 66 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55,89,164` | 446 | `Save(string saveFolder)`；`AtomicWrite(...)`；`Load(string savePath)` | 核验 |
| 67 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveSchema.cs:25,32` | 141 | `ISnapshotSection` / `ISnapshotSection<TState>` | 核验 |
| 68 | `33-zhulu-rebuild:Scripts/Persistence/ZhuluSnapshotCodec.cs:25` | 62 | `public static bool LooksGzip(byte[] data)` | 核验 |
| 69 | `33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-26` | 67 | `Roll01`：FNV-1a、`2166136261u`、`return (h & 0xFFFFFF) / 16777216f;` | 核验 |
| 70 | `34-worldbox-multiplayer:src/Shared/Protocol/Packets.cs:267,275,340` | 356 | `class MirrorMessage`；`public byte Epoch;`；`SnapshotMark` 区段 | 核验 |
| 71 | `34-worldbox-multiplayer:src/Client/Mirror/MirrorManager.cs:159,1871,2310,2657` | 2847 | `public float PeriodicSnapshotSeconds = 0f;`；Patch merge 注释；`extra_long_poll`；`// ── Snapshots …` | 核验 |
| 72 | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680` | 978 | `// Suppress autonomous AI decisions on followers…` | 核验 |
| 73 | `19-citybound:cb_server/main.rs:51` | 109 | `ActorSystem::new_mmap_persisted(` | 核验 |
| 74 | `19-citybound:cb_planning/src/lib.rs:636` | 777 | `pub fn from_influences<H: Hash>(influences: H) -> PrototypeID {` | 核验 |
| 75 | `02-gaia-maker:src/saveload.rs:57,87,128` | 341 | `pub fn save_to(...)`；`pub fn load_from(...)`；`fn to_bytes(&self)` | 核验 |
| 76 | `02-gaia-maker:src/planet/sim.rs:97` | 240 | `rng: misc::get_rng(),` | 核验 |
| 77 | `02-gaia-maker:src/manage_planet.rs:227` | 399 | `if conf.autosave_enabled && planet.cycles % conf.autosave_cycle_duration == 0 {` | 核验 |
| 78 | `03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960` | 1381 | `public int GetLocalRandomInt(long date, int queryOffset, int maxValue)` | 核验 |
| 79 | `03-worlds:Assets/Scripts/WorldEngine/World.cs:618,2350` | 5002 | `public void Synchronize()`；`public void FinalizeLoad(…)` | 核验 |
| 80 | `03-worlds:Assets/Scripts/Tests/SaveLoadTest.cs:15` | 1330 | `public class SaveLoadTest : AutomatedTest` | 核验 |
| 81 | `23-thrive:src/saving/serializers/EntityWorldSerializers.cs:27,86` | 245 | `WriteEntityReferenceToArchive(...)`；`WriteEntityWorldToArchive(...)` | 核验 |
| 82 | `23-thrive:src/saving/serializers/ThriveArchiveManager.cs:20` | 725 | `public class ThriveArchiveManager : DefaultArchiveManager, ISaveContext` | 核验 |
| 83 | `24-alien:source/Persister/Interface/SerializerService.cpp:1928` | 2884 | `bool SerializerService::serializeSimulationToFiles(...)` | 核验 |
| 84 | `24-alien:source/Base/VersionParserService.cpp:67` | 119 | `bool VersionParserService::isVersionOutdated(...)` | 核验 |
| 85 | `25-fantasy-map-generator:src/services/io/save.ts:72,77` | 252 | `function prepareMapData(viewOnly = false): string`；`VERSION,` | 核验 |
| 86 | `25-fantasy-map-generator:src/services/io/auto-update.ts:131` | 2705 | `const isOlderThan = ...` | 核验 |
| 87 | `25-fantasy-map-generator:src/model/graph/grid-generator.ts:31` | 293 | `generate(seed: string, settings…)`（`Math.random = Alea(seed)` 在函数体内） | 起行命中 |
| 88 | `26-worldengine:worldengine/generation.py:218` | 270 | `rng = numpy.random.RandomState(w.seed)` | 核验 |
| 89 | `26-worldengine:worldengine/world.py:220` | 915 | `p_world.worldengine_version = self.__version_hashcode__()` | 核验（路径校正：`model/world.py`） |
| 90 | `26-worldengine:worldengine/World.proto:44-49` | 116 | `message GenerationData { optional int32 seed = 1; … step = 4; }` | 核验（路径校正：`worldengine/World.proto`） |
| 91 | `04-songs-of-foss:sote/engine/bitser.lua:396,962` | 1018 | `local function serialize_async(value)`；`registerClass = function(...)` | 核验 |
| 92 | `21-sandspiel:crate/src/lib.rs:31` | 440 | `pub struct Cell { species: Species, … clock: u8 }` | 核验 |
| 93 | `21-sandspiel:functions/src/index.ts:138` | 881 | `const id = crypto.createHash("md5").update(cells).digest("hex");` | 核验 |
| 94 | `09-goblin-camp:Source/Config/Serialization.cpp:94` | 267 | `const boost::uint32_t saveMagicConst = 0x47434d50;` | 核验 |
| 95 | `10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242` | 286 | `public JToken ToJson()` | 核验 |
| 96 | `11-porcupine-fork:Assets/Scripts/Models/Area/World.cs:350` | 672 | `public JObject ToJson()` | 核验 |
| 97 | `11-porcupine-fork:Assets/Scripts/Models/Scheduler/Scheduler.cs:32` | 281 | `public Scheduler()`（列表在 34-35 行） | 核验（路径校正：`Models/Scheduler/`） |
| 98 | `27-neighborly:src/neighborly/simulation.py:516` | 546 | `def to_json(self, indent: Optional[int] = None) -> str:` | 核验 |
| 99 | `05-stella-dei:src/states/play.zig:1073` | 1144 | `pub fn saveGame(self: *PlayState) !void {` | 核验 |
| 100 | `35-dfhack:library/modules/Persistence.cpp:202` | 437 | `void Persistence::Internal::save(color_ostream& out) {` | 核验 |
| 101 | `36-df-structures:df.world.xml:686` | 797 | `<int32_t name='original_save_version' …>` | 核验 |
| 102 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43` | 224 | `public static class SaveFileReader` | 核验 |
| 103 | `22-sands-of-rust:shaders/compute.frag:46` | 242 | `int gridIndex(vec2 coord) {` | 核验（路径：`shaders/`） |
| 104 | `05-stella-dei:src/simulation/planet.zig:791` | 1654 | `newTemp[neighbourIndex] += temperatureGain;` | 核验（路径校正：`src/simulation/`） |
| 105 | `13-widelands:src/logic/game.cc:1027` | 2030 | `uint32_t Game::logic_rand()` | 核验 |

**路径校正汇总（报告/SUMMARY 写法 → 仓库实际路径）**：`17-project-alice`：`src/serialization/serialization.cpp` → `src/gamestate/serialization.cpp`；`src/network/commands.cpp` → `src/gamestate/commands.cpp`。`05-stella-dei`：`src/planet/planet.zig` → `src/simulation/planet.zig`。`26-worldengine`：`worldengine/world.py` → `worldengine/model/world.py`；`world.py`? `World.proto` → `worldengine/World.proto`。`11-porcupine-fork`：`Assets/Scripts/Scheduler/Scheduler.cs` → `Assets/Scripts/Models/Scheduler/Scheduler.cs`。`20-powder-toy`：`src/simulation/tpt-rand.cpp` → `src/common/tpt-rand.cpp`。`22-sands-of-rust`：`src/compute.frag` → `shaders/compute.frag`。`06-rim-rs`：`sim.rs` 的 `rng: Rand` 在 `:150`（SUMMARY 写 155）。

## D. 补充伪代码与测试矩阵

### D1. 失步取证包（desync bundle）

```rust
pub struct DesyncBundle {
    pub meta: DesyncMeta,             // world_id, tick, phase, entity, field, a_hash, b_hash,
                                      // build_hash, content_hash, rule_hash, generator_fp, has_local_snapshot
    pub a_state: Option<Vec<u8>>,     // wb_save 格式（可只存分歧实体/关联域以控制体积）
    pub b_state: Option<Vec<u8>>,
    pub sync_tail: Vec<SyncEvent>,    // 最近 32 条"会改变世界"的事件：cmd applied / economy step / transfer / despawn ...
    pub replay_tail: Option<ReplayTail>, // 最近 K tick 的已应用命令（用于从最近检查点重放）
}
// 触发条件：StateHash 失配（联机/回放验证/CI 双实例）或同 tick 双实例对照失败
// 落盘：saves/desync/<world_id>-<tick>.zip；日志只写摘要，不打断玩家（单机 dev 可直接 pause）
```

| 字段 | 参考实现 | 说明 |
|---|---|---|
| 最近 32 条同步事件 | Widelands `SyncEntry` + `kExcerptSize=32` 环形 `excerpts_buffer_`（`13-widelands:src/logic/game.cc:147-182`） | 存“摘要过的类别 + 关键 ID”，不存全量状态，控体积 |
| 双方状态 bin | Alice `generate_full_oos_report` 写 `*_OOS_SAVE_STATE*.bin`（`17-project-alice:tests/determinism_tests.cpp:95-119`） | 单机 CI 可只存分歧实体邻域；联机全量按开关 |
| 首分歧定位 | 草案 12 `diverge tick=… phase=… entity=…`（`草案:12-确定性存档与重放.md:420-446`） | 逐段比较时记录首个不同字段；若只有哈希则二分 tick 定位 |
| 命令尾日志 | 回放 NWRP 自带，可复用 | 用于“从上一检查点重放到分歧 tick”复现 |

### D2. 内容指纹与生成指纹（区分三种指纹）

```rust
/// 规则指纹：所有影响"规则语义"的代码/常量/公式版本。编译期常量或启动时算一次。
pub fn rule_hash() -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(env!("CARGO_PKG_VERSION").as_bytes());
    h.update(rules::VERSION.to_le_bytes());                 // 规则表/公式版本，改语义即升
    h.update(&rules::CODE_HASH);                            // 构建期生成：所有规则常量/表哈希
    h.finalize().into()
}

/// 内容指纹：所有原型的"命名空间:名字" + 影响模拟的字段值（按稳定顺序规范序列化）。
/// 不含纯美术/本地化/描述文本（它们进 asset_hash，不进模拟指纹）。
pub fn content_hash(defs: &Defs) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    for def in defs.iter_sorted_by_namespaced_id() {
        h.update(def.id.namespace.as_bytes()); h.update(b":");
        h.update(def.id.name.as_bytes());      h.update(b"\0");
        h.update(&def.sim_fields_canonical_bytes());        // 固定字段序 + LE 整数；浮点须已定点/量化
    }
    h.finalize().into()
}

/// 生成指纹：在规则/内容之外，世界生成器的参数与版本；种子+参数由 script 记录。
pub fn generator_fp(gen: &GenConfig) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(&gen.generator_version.to_le_bytes());
    h.update(&gen.seed.to_le_bytes());
    h.update(&gen.canonical_params());                      // 全部默认/非默认生成参数
    h.finalize().into()
}
```

| 指纹 | 变化时 | 是否进 `state_hash` | 是否进存档头 | 参考/反例 |
|---|---|---|---|---|
| `rule_hash` | 公式/规则表/常量改变 | 间接（状态变） | ✅ | 草案 12 段 3 |
| `content_hash` | 原型增删/字段数值改 | 间接 | ✅ | 反例 Rim-rs 只哈希名字（`save.rs:92-124`）；正例 Mindustry 内容名表 |
| `generator_fp` | 生成器版本/参数改变 | 否（生成层） | ✅ | Ashfolk `generationFingerprint`（`generation-fingerprint.ts:45-111`）；`26-worldengine` 参数未持久化反例 |
| `build_hash` | 编译器/目标/特性开关改变 | 否 | 头/回放头 | Alice 自研数学；Ashfolk 仅同 V8 |
| `asset_hash` | 美术/音频/本地化 | 否 | 可选 | 不要与模拟指纹混用 |

### D3. 迁移测试矩阵（可直接转成 `wb_save` 测试文件清单）

| 测试名 | 构造 | 断言 | 来源 |
|---|---|---|---|
| `roundtrip_current` | 生成随机世界→save→load→save | 两次字节相等（或 `state_hash` 相等且 `meta` 去掉时间戳后相等） | 通用；`26-worldengine` `serialization_test.py:52` 被注释掉的全等断言是反面 |
| `continue_after_load` | 同一 world 跑 N tick vs 跑到 N/2 存档、读档、再跑 N/2 | 第 N tick `state_hash` 相等（D6） | 草案 12 D6；Alice `do_save_game_with_saveload`；`03-worlds` `SaveLoadTest` |
| `save_from_mid_action` | 角色处于“搬运中/战斗中/建造中/旅行中/对话中”时存档读档 | 读档后继续到完成，结果与不读档一致；任务/工单不丢 | 反例 Porcupine `JobManager` 未存；草案 12 D8 |
| `migrate_fixtures_vN` | 每个历史 `major` 的 `saves/fixtures/vN/*.wbsv` | 加载成功 + `Assumption` 命中预期 + 迁移后 `state_hash` 等于 golden | CDDA/KeeperRL/Alice 思路 |
| `newer_version_rejected` | 头 `format_major=CURRENT+1` | 返回 `UnsupportedNewer`；原档字节不变；不 panic | 草案 14 §5 “损坏存档”；Alice 拒绝版本不等 |
| `tamper_detected` | 翻转任意 1 字节 / 截断 / 伪造段长度 / 改 `RLE run` 总和 / 重复 ID / 悬空引用 | 返回具体 `LoadError` 或 `Invalid`；坏档进 `quarantine`；当前世界和原档不被覆盖 | 草案 12 §7 十项；草案 14 §5 |
| `content_missing` | 删一个内容原型后加载旧档 | 不崩；按名重映射失败项进哨兵与清单；`state_hash` 稳定或在预期差异内 | Mindustry fallback；Ashfolk 物种名表；SS14 `migration.yml` |
| `fingerprint_mismatch` | 改内容字段值 / 改生成器参数 | `content_hash`/`generator_fp` 变；弹提示或拒绝；不静默按新规则跑 | Ashfolk `LandChangedDialog`；反例 Rim-rs 只含名字 |
| `speed_invariance` | 1× / 10× / 暂停-恢复 / 100× 尽力 | 同 tick `state_hash` 相等（D10） | 草案 12 D1/D2 延伸；Widelands autosave TODO |
| `camera_hotchunk_invariance` | 全图常热 vs 默认热块 + 相机来回移动 | 同检查点 `state_hash` 相等（D9） | 本专题 D12-08；草案 13 §5 |
| `threads_batch` | threads 1/8、batch 1/2/5、stepwise | `state_hash` 相等；分区输出 `OrderKey` 序列相同 | 草案 12 D1/D2/D5；Alice |
| `replay_verify` | 录 2000 tick（含神力/倍速/暂停/读档）再 `--verify` | 每检查点哈希相等；篡改一条命令 → 首个分歧 tick/phase/entity 正确 | 草案 12 §10；Widelands `.wry` |
| `rng_vectors` | SplitMix64 seed=0 前若干输出；同键 10k 次；`below(n)` 边界 | 与固定向量一致；见 D4 | 草案 12 §2；Alice 原语测试 |

### D4. SplitMix64 测试向量（seed=0 起始，6 个输出，建议写入 `wb_core::rng` 单测）

```text
state0 = 0
1: 0xE220A8397B1DCDAF
2: 0x6E789E6AA1B965F4
3: 0x06C45D188009454F
4: 0xF88BB8A8724C81EC
5: 0x1B39896A51A8749B
6: 0x53CB9F0C747EA2EA
（算法：s = s + 0x9E3779B97F4A7C15; z = s; z = (z ^ z>>30)*0xBF58476D1CE4E5B9;
 z = (z ^ z>>27)*0x94D049BB133111EB; return z ^ z>>31）
```

- 若为保证完全无偏，`below(n)` 可用 rejection：`let m = (u64::from(n) * u64::from(u32::MAX))...` 或标准 Lemire 64→32：`let m = u64::from(self.next_u32()) * u64::from(n); let l = m as u32; if l < n { threshold = n.wrapping_neg() % n; while l < threshold { … } } return (m >> 32) as u32;`。草案 12 的乘法法在模拟概率场景（`chance(千分比)`）偏差可忽略，但若用于“抽卡/掉落”需评审是否接受 2^-32 量级偏差。

### D5. 回放关键帧/拖动（Should 阶段）

```text
NWRP-K（可选段）: 每 K tick（如 400 = 1 世界年）在 Records 中追加 kind=6 Keyframe:
  tick:u64 | seq:u32 | payload_len:u32 | payload = zstd(wb_save 的差异段: 仅热段或全量)
索取任意 tick T 的播放：
  1) 取 <=T 的最近 Keyframe（或 header.initial_snapshot）；
  2) 从该状态以 wb_save 读档 + 迁移（同版本无需迁移）；
  3) 仅重放 Keyframe.tick..T 的命令（跳过 hash 校验以加速；到检查点再做校验）。
限制：每个 Keyframe 都带 state_hash，防止“关键帧本身算错”。
```

### D6. 增量存档的变更追踪数据结构（P2）

```rust
pub struct DirtySet {
    pub terrain_chunks: BTreeSet<ChunkIdx>,     // 32×32 块脏位图；set 保证顺序
    pub upserts: BTreeMap<EntityKey, ()>,       // 稳定 ID 排序
    pub removes: BTreeSet<EntityKey>,
    pub events_from: Option<EventId>,           // 事件只追加：id > last_saved_event_id
}
// 写入入口（单一 setter）负责置脏；模拟只读路径绝不置脏；保存成功后清空对应脏位并记录 seq/tick。
// 与 P0 全量存档共用同一 canonical_bytes()，不得有两套序列化。
```

## E. 本次回查清单（供复核）

- **通读**：`workspace/manifest.json` 的 43 项 `name/language_hint/focus`；43 份 `reports/*/SUMMARY.md`（核心 12 份全文，其余按“存档/确定性/回放/序列化/同步/版本/快照/随机/校验”关键词抽取相关段并回看要点）。
- **章节回查（30+ 份 REPORT.md 的 §9/§10 或对应章节）**：12-mindustry（§9、§10）、13-widelands（§9、§10、§12，及 `DEEP_DIVE_economy_lua_network.md` §3）、17-project-alice（§9、§16.1、§16.3、§10）、18-cataclysm-dda（§9，及 `DEEP_DIVE_map_perf_data.md` 的存档/迁移相关检索）、06-rim-rs（§7.2、§9）、01-ashfolk（§9、§10.3）、07-keeperrl（§9）、08-dwarfcorp（§9）、16-veloren（§9、§10.2）、14-space-station-14（§9、§10.2–10.4）、20-powder-toy（§9）、33-zhulu-rebuild（§9、§9.3）、34-worldbox-multiplayer（§9、§10）、19-citybound（§9 相关）、02-gaia-maker（§9/存档相关检索）、03-worlds（§9）、23-thrive（§9）、24-alien（§9 相关检索）、25-fantasy-map-generator（§9）、26-worldengine（§9）、27-neighborly（§9）、09-goblin-camp（§9）、10-project-porcupine（§9）、11-porcupine-fork（§9）、04-songs-of-foss（§9 相关检索）、21-sandspiel（存档/内容寻址相关）、05-stella-dei（存档相关检索）、32-worldbox-mcp（安全存档/加载相关）、35-dfhack（Persistence 相关）、15-ss14-docs（预测/时间相关）、w04-widelands-site（确定性相关）。
- **Agent Notes**：12-mindustry 2 篇（server-authoritative、rejected lockstep）；01-ashfolk 2 篇（sparse-save、rejected per-version migrations）；17-project-alice 1 篇（determinism dual-instance）；18-cataclysm-dda 1 篇（versioned save & migration）；33-zhulu-rebuild 1 篇（snapshot v5）；34-worldbox-multiplayer 1 篇（three-tier sync；并参见 rejected periodic snapshot 条目）；w04-widelands-site 1 篇（determinism redlines）。
- **蓝图**：`00-总纲要.md`（铁律 5、常量）、`02-技术栈与架构.md`（§4–§5）、`12-确定性存档与重放.md`（全文）、`13-性能工程与基准.md`（§1/§5 活跃块与预算）、`14-测试与验证策略.md`（§5 重放确定性、验收项）。
- **源码核验**：见附录 C 的 105 条（其中 90+ 条通过脚本比对；个别仅“起行命中/报告核验”已标注）。

## F. 未验证项与后续核验建议

| # | 未验证项 | 现状 | 建议 |
|---|---|---|---|
| 1 | 任何项目的运行期确定性/性能 | 全部静态阅读，未构建/运行 | 用《新世界盒》原型实测 `wb_core::rng` 与 `state_hash` 成本；若需引用具体数字，在 `wb_headless` 跑 `bench --size 1024 --persons 2000 --ticks 20000` |
| 2 | Widelands `SYNCREPORT_INTERVAL` 精确值、`RNG::write_state` 字节格式、`MapObjectSaver` 序号分配 | 只读到回报/注释级；`SyncEntry`/`logic_rand`/回放头已核验 | 查 `src/network/gamehost.cc` 常量与 `src/logic/game.cc` 的 `RNG` 实现（`rng.h/.cc`） |
| 3 | Veloren rtsim 版本窗口与离线 NPC 总量 | `CURRENT_VERSION=11` 与 `RTSIM_IGNORE_VERSION` 已核验；升级实际影响未跑 | 检查 `server/src/rtsim/mod.rs:56-104` 的 `ignore_version` 分支与 `wanted_population` 常量 |
| 4 | 18-cataclysm-dda 无 RNG 序列化/回放 | 源码检索未发现，标 `[推断]` | 全仓 grep `rng_set_engine_seed`/`random` 的序列化点；读 `src/random.cpp` |
| 5 | 06-rim-rs 差分 trace / 308 处 TODO 统计 | 只用报告统计；未运行差分 | 在具备 RimWorld 安装时跑 `differential_*.rs`；或只验证 `save-load` 场景 |
| 6 | 22-sands-of-rust `f32 timeStep mod 4`、21-sandspiel 写戳回绕、05-stella-dei 竞争 | 推断，未运行 | 纯浏览器小实验或读源码数学推导（20 分钟级） |
| 7 | 草案 13 积分/热块与逐步精算等价性 | 设计需求，未实现 | 原型实现 `SimMode::Integrated` 后跑 D9 property test；不通过则降级为“分帧延迟结算” |
| 8 | 存档 8 MiB 预算与增量收益 | 草案目标，未实测 | 原型生成 1024² 世界、2000 具名个体、20k 抽象后测量 RLE+zstd 大小 |
| 9 | 《新世界盒》多人是否进 P1（SHARED_CONTEXT Q4） | 未决 | 若进：按本专题 D12-05 的 S9 做“单权威主机 + 事件镜像 + 快照交接”，并安全边界/主机迁移协议；若不进：只保留 `wb_headless replay` 与确定性核心 |
| 10 | 跨平台 L2 的数学函数差异清单 | 只引用 Alice/Ashfolk 的经验 | 在 Rust 中列出模拟可能用到的 `f32/f64` 超越函数，逐一用查表/定点/自研替换并加跨平台哈希 CI |
| 11 | `12-mindustry/DEEP_DIVE_netcode_entityc*.md` | 不存在 | 若主进程后续补产出，再回填 12 的 RPC/实体生成网络细节；当前结论基于 REPORT §9–10 + 两篇 Agent Note + 源码 |
| 12 | `13-widelands/DEEP_DIVE_economy_lua_network.md` 未覆盖网络协议的余下部分 | 只读 §3 与相关 grep | 若做锁步，回读其网络时间/落后追赶/`check_hung_clients` 细节（`gamehost.cc:1952-2015`） |

## G. 术语与冲突回应索引

- **术语（`TERMINOLOGY_GLOSSARY.md`）**：使用 T01 渲染帧 / T02 逻辑刻 / T03 固定步长 / T04 可变步长 / T05 双时钟 / T06 倍速 / T07 分频更新 / T08 哈希错峰 / T09 时间轮 / T10 命令队列 / T13 帧预算 / T36 确定性 / T37 锁步 / T38 状态同步 / T39 预测/回滚 / T40 PVS / T41 快照 / T42 增量 / T43 种子 / T44 PRNG / T45 回放 / T46 校验和 / T47 存档版本与迁移 / T48 内容指纹 / T49 原子写与备份 / T50 权威主机 / T51 网络实体 ID/世界代际 / T52 内容寻址。未新增术语；未使用“帧同步”指代锁步（统一写“锁步（Lockstep）”）。
- **`CONFLICT_PRESCAN.md` 回应**：G03 → D12-03、D12-05；G12 → D12-01、D12-02；G20 → D12-06；G21 → D12-07；共识 C-02 → D12-04；Q8 → D12-07（部分未验证）；Q9 → D12-02（部分未验证）；Q18 → D12-02 末尾（“差分 trace 非迁移测试”）；Q28 → D12-02；Q29 → D12-01。新增议题 D12-08（活跃块/积分/镜头 LOD vs 全局确定性）与 D12-09（文本 vs 二进制编码）已写入 `synthesis/blueprint/INBOX.md`。
- **对术语表的补充观察（供主进程合并，不直接改术语表）**：① “回放（Replay）”在项目群中实际有两种语义——**命令回放**（Widelands/Alice/本专题）与**消息流回放**（SS14 `IReplayRecordingManager` 录制网络消息），建议在术语表 T45 的“反例/易混点”补“消息回放（Message Replay）”子类；② “确定性”建议在 T36 注明等级（L1 同构建同平台 / L2 跨平台 / L3 全定点/形式化），避免把“同 V8 内一致（Ashfolk）”与“跨平台锁步（Alice）”同称确定；③ 新增“生成指纹（GeneratorFingerprint）”与“规则指纹（RuleHash）”作为 T48 内容指纹的子类（当前 T48 只写 `generationFingerprint` 例子）。

