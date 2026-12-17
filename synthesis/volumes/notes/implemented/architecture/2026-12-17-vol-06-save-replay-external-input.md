# Agent Note: 第 06 册存档/回放/外部输入契约：段 0–22、NWRP v1 与叙事不进 world_hash

Status: implemented

## Problem

《新世界盒》锁定 Rust 无引擎内核、10 tick/s、1024² 瓦片、400 tick/年、单线程确定性模拟与 8 MiB 级默认存档预算。要让"读档继续与不读档续跑等价、回放可验证、旧档可迁移、Mod/LLM 可共存"，必须一次定死四个互相咬合的契约：① 存档容器存什么、如何分段与懒读、如何校验与原子写；② 版本迁移与内容引用如何不靠 `serde(default)` 蒙混；③ 回放文件格式与外部输入（LLM、手动补丁、热重载）如何录制与重放；④ 哪些状态进 `world_hash`、哪些只进 `file_hash`。

跨项目反面教训高度集中：`serde(default)` 与数组下标冒充迁移（`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:28-124`）、`16-veloren:rtsim/src/data/mod.rs:37` 版本不符清空玩家历史、`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255` 手写序列化只写首键、`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158` 宿主 `custom_data` 致串档后改快照 v5 权威、`01-ashfolk` 生成器改动坏旧档、`34-worldbox-multiplayer` 周期全量快照破坏性、`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46` 读档重请求 LLM 致评语翻变。专题 12 与蓝图研究稿已给出骨架（WBSV 头 + TOC + 分段哈希 + zstd、NWRP v1、段 20 `mod_data`/21 `narrative_log`/22 `external_inputs`、D9–D11），但分散在专题、研究稿与 R1 简报中且段号存在碰撞，需要一份分册级整合契约。

## Decision

**按 R0 v0.3.1（`CONTRACTS-R0.md`，唯一权威，行内以 `〔R0:…〕` 引用）采用 WBSV 容器（`C-03/SAVE-00…22` + footer `file_hash`）+ 权威全量分区与地形分块 RLE + 纯函数迁移链 + NWRP v1 回放（初始快照 + 命令 + 外部输入 + 周期 `StateHash`）；`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；`NarrativeLog` 与展示类 `mod_data` 进 `file_hash` 但不进 `world_hash`。**

### 1. 容器与段表（按 R0 v0.3.1 §3.4）

- 段 0 `magic`（`"WBSV"` 4 B）；段 1 `header_toc`（`format_major:u16, format_minor:u16, flags:u32`、`generator_fp:[u8;32]`、可选 meta JSON、TOC 每项 `id:u8, version:u16, flags:u32, offset:u64, raw_len:u64, section_hash:[u8;32]` 按 id 升序）；段 2 `world_id`（16 B）；段 3 `rule_hash`；段 4 `data_hash/content_hash`；段 5 `clock_rng_root`（`tick, epoch, seq, world_seed`；原段 17 随机根并入，**无 salt 计数器**）；段 6 `id_highwater`（13 域×u64＝104 B）；尾 `file_hash`（`C-03/SAVE-FOOTER`：blake3 覆盖段 0–22，含 TOC/段头/段体，不含 footer 自身，原段 19 迁此）。读档校验顺序：magic→版本→TOC 范围/重叠→逐段 hash→`file_hash`→`rule_hash`/`content_hash` 比对→段内校验→重建派生（〔R0:C-03/SAVE 约束②〕）。冷段按 4 KiB 页懒读。
- 段 0–22 唯一方案（〔R0:C-03/SAVE-00…22〕、〔R0:R0-DEC-08〕）：7 `roster`；8 `kin_edges`；9 `custody_reservations`（旧预留并入）；10 `chunks_state`；11 `jobs_ops`（含 `ops` 窗口 W=4096/硬顶 65536）；12 `beliefs`；13 `outbox`；14 `facts`；15 `transport`；16 `world_state`（16A 政权、16B 聚落经济、16C 天气灾害含 `ScheduledOp`、16D 信仰神话、16E 可选规则）；17 `mods`（Mod pin、依赖图、SystemId 分配表 0x8000–0xFFFF、未知/禁用 pin 保留）；18 `terrain`（18A `ChunkHot` 16 KiB/块字节平面 RLE、18B 暖层、18C `ElemChunk` 独立分区、18D `gen_version/gen_t/edit_log/warm_alloc`）；19 `patches`（未知 patch 保留，不替代段 4）；**20 `mod_data`（`ModData{schema_version,state}`，未知命名空间原样保留，仅登记为影响模拟的键经注册槽进 `world_hash`）、21 `narrative_log`、22 `external_inputs`（`kind: Llm/Manual/Patch`，大体积可外置、段内保留 key 索引）**。DB 0–19/20–28 与 BL-C-26 23–28 作废；元素层/天气/信仰不另占段号。
- 只存权威状态；派生（寻路场/空间桶/区域/任务候选/渲染缓存）读档按固定顺序重建且幂等；进行中状态（命令窗口、outbox、定时器、工单、在途战斗、LLM 文本、Mod 数据）必须入档；保存前 `flush_pending`，忙时 `snapshot()` 返回 `Busy`。

### 2. 迁移与读档

- 读档九步（门禁〔R0:C-04/GATE-05〕）：段 0/1 与 TOC 范围/重叠上限 → 逐段 hash + `file_hash` → 逐段解码到临时 `World` → 结构校验（+ `chunks_state`/`mod_data`/`ids` 一致性）→ 规则/内容哈希比对 → `major` 迁移链 `migrate_vN→vN+1`（纯函数、`Assumption` 显式记录、原档只读、产物另存）→ 内容 ID 名称重映射（缺失进哨兵 + 清单）→ 派生重建 → 核账 → `mem::swap`。旧档无 20–22 视为空并记 `Assumption::MissingField`；草案 12 旧编号旧档必须经 12 章迁移器重编号，不能按新表直接读（〔R0:C-03/SAVE 约束③〕、〔R0:R0-OPEN-06〕）。失败不覆盖当前世界与原档；损坏复制 `quarantine/`。
- **反序列化层禁止 `serde(default)` 静默回退**：旧字段缺省只在 `migrate()` 内显式补默认并记 `Assumption::MissingField`；更高版本存档拒绝并保留原档；内容改名走独立 RON 迁移表（`18-cataclysm-dda:src/savegame.cpp:84-160`、`item_factory.cpp:4674-4835` 思想）；每个历史 `major` 留旧档金样夹具与哈希断言；`content_hash` 覆盖影响模拟的字段值（反例：`06-rim-rs` 只哈希 `defName`）。
- 原子写：`save.tmp → fsync → rename → fsync(dir)`；`.bak.1/.bak.2` 三代；磁盘余量检查；外部/上传存档路径规范化包含判定、`stat`-before-open、大小上限、撕裂读检测（`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104`）。

### 3. 回放与外部输入

- NWRP v1 头：`magic/ver`、`build_hash`、`content_hash`、`rule_hash`、`generator_fp`、`tick_hz/dt_ms/ticks_per_year`、`seed/start_tick`、内嵌初始快照（同一 `wb_save` 加载管线）、`header_hash`。记录：`Cmd (tick, seq)`、`StateHash{tick, world_hash, parts}`（〔R0:C-03/TYPE-17〕）、`Speed`、`Pause/Resume`、`ExternalInput{kind: Llm|Manual|Patch, prompt_hash, body_canonical}`（〔R0:C-03/SAVE-22〕）、`End{end_tick, final_world_hash, narrative_hash}`。
- 录制范围：所有外部输入统一为 `Command`（神力/笔刷/建造/倍速/暂停/读档/换世界/Mod 或 LLM 裁决后的命令）；AI/天气由种子派生不入日志；LLM 原始提案、手动补丁、热重载记为 `ExternalInput`（与 `Command` 共用单调 `seq` 命名空间）；禁止把"每帧实际跑了几 tick"写进日志。回放中热重载视为外部输入（记 `kind: Patch`）或禁用；段 22 的 `kind` 只取 R0 冻结的 `Llm/Manual/Patch`。
- 叙事与哈希分离：`NarrativeRecord` 的"是否生成"由种子化判定决定（`hash01(world_seed, SystemId::NARRATIVE, fact.id, fact.tick) < p`；〔R0:C-02/SYS-0084〕），"生成什么"来自模板/LLM；文本进段 21 `narrative_log` 与回放包、进 `file_hash`，不进 `world_hash`，世界 RNG 永不取自 LLM。`PartsHash{roster, fauna, custody, jobs, realms, terrain, rng, mods, narrative}` 先分栏再按稳定 ID 二分 `first_diff`；失步落 `desync-*.zip`（`diverge.json`、双侧状态、最近命令/同步事件）。
- 编码：热段手写列式或 `postcard 1.2.0`，冷段 `zstd 0.14.5`、自动存档/差量可用 `lz4_flex 0.14.2`；校验 `blake3 1.8.9`；**禁用 `bincode`**（3.0.0 墓碑版）；**禁 FNV-1a 逐字节校验**（5.34 MiB 占 5.52 ms，`EV-P14`）。

### 4. 测试门禁

提交级：`roundtrip_current`、`save_from_mid_action`、`migrate_fixtures`、D1–D11（threads/batch/意图逆序/槽位交换/逐步=成批/存读续跑/篡改注入/短动作保留/镜头热块不变/速度暂停不变/外部输入录制/内容不匹配拒绝/loopback 两实例）、REPLAY-T01…T04、SAVE-T01…T07；对应 R0 门禁 `C-04/GATE-03/05/15`（`DetL1` 每 50 tick `StateHash` 逐字节一致、全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`；1T vs 8T 亦一致、存档往返、确定性回放；当前待激活）。解码/压缩/校验选型按 〔R0:C-03/ENV-01〕（Rust 1.100.1、edition 2024、`#![forbid(unsafe_code)]`、`bincode`/`rand` 不进内核）。

**锚点**：`synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（〔R0:C-03/SAVE-00…22〕、〔R0:C-03/SAVE-FOOTER〕、〔R0:C-03/TYPE-17〕、〔R0:C-02/HASH-01〕、〔R0:C-01/INV-09〕、〔R0:C-04/GATE-03/05/15〕、〔R0:R0-OPEN-06〕）；`synthesis/themes/12-save-determinism-replay.md` §A4/A5/A6、D12-01…D12-09；`synthesis/themes/14-multiplayer-networking.md` §C5/C7/C8/K7；`synthesis/themes/17-llm-agent-world-sim.md` §11、K17-6、P6/P10；`synthesis/blueprint/research-multiplayer-mod-llm.md` §5.1.3；`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158,164-242`；`12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88,627-676`；`13-widelands:src/logic/replay.cc:201-268`；`17-project-alice:tests/determinism_tests.cpp:12-119`；`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:28-124,133-152`；`01-ashfolk:src/generation/generation-fingerprint.ts:45-111`；`16-veloren:rtsim/src/data/mod.rs:37`（反例）；`20-powder-toy:src/simulation/Snapshot.cpp:3-45`。

**适用边界**：512²–2048²、单机为主、`DetL1`（旧称 L1）确定性（同构建同平台）；`DetL2` 跨平台只做方向性预留（`build_hash` 告警/拒绝）；不适用于把 GPU 纹理或渲染结果当权威状态。相关扩展契约见 [数据与 Mod 扩展契约](2026-12-17-vol-06-content-overlay-hooks-script-layer.md)。

## Alternatives considered

**备选 1：全文本 JSON 存档 + `serde(default)` 缺省兜底（Rim-rs/CDDA 风）。** 最强论据：实现最快、可读可 diff、Mod 工具成本低；Rim-rs 的 `serde_json` + `forget_unsaved_state` + 指纹已能跑最小确定性存档，CDDA 用 JSON + 版本分支 + `report_unvisited` 维持长期社区数据。否定理由：① 1024² + 上万实体 + 全量事件的 JSON 体积/解析时间与 8 MiB 预算冲突 `[推断]`；② 文本层极易滑向 `serde(default)` 冒充迁移（Rim-rs 自身反例：旧档能读但语义错、字段缺省不可见）；③ `DefId` 存表下标、指纹只含 `defName` 正是本项目要避免的；④ 折中保留为 `meta` 段与 `dump --json`/图鉴导出，热段用二进制。

**备选 2：种子 + 稀疏差分存档（Ashfolk 风，只存种子/参数与相对生成结果的差量）。** 最强论据：存档体积最小、自动保存快、天然奖励"世界可复现"；Ashfolk 用 32 位 `generationFingerprint` + `LandChangedDialog` 把风险变成可见产品提示。否定理由：① 生成器持续迭代时旧档编辑会贴到新地形（Ashfolk 0.6.4 河流事故，`docs/plan.md:80-101`）；② 本作地形承载所有权/文明/历史，错位代价远高于小岛沙盒；③ 1024² 全量地形可用分块 RLE 压入预算；故裁决为"内嵌全量压缩基座为主，差分仅作 P2 超大图可选且必须带 `generator_fp` 守卫与回退"。

**备选 3：固定段序 19 段草案容器（无 TOC/无分段哈希/全文单校验）。** 最强论据：实现最简单、与草案 12 原表一一对应；Widelands 的 packet 顺序与 CDDA 固定头部证明可行。否定理由：加段/改段只能靠版本分支；无法懒读冷段、并行校验；元素层/天气/信仰/Mod/叙事/外部输入无处安放；故主进程在 R0 v0.3.1 §3.4 裁决改为 `C-03/SAVE-00…22` + TOC + 每段 version/hash + footer `file_hash`（旧随机根并入段 5、旧预留并入段 9、旧校验迁 footer、新增 20–22；〔R0:R0-DEC-08〕），本 Note 采纳之。

**备选 4：LLM 输出当系统随机源，或把叙事正文纳入 `world_hash`。** 最强论据：实现简单、所有"意外"来自模型、历史文本读档重算即可。否定理由：模型版本/温度/供应商漂移不可复现；读档重请求会让历史评语翻变（Zhulu 已踩坑并明确注释）；世界 RNG 不能依赖外部服务；故录为 `ExternalInput`、文本进段 21 与 `file_hash`、不进 `world_hash`。

**备选 5：周期性全量快照/短间隔全量重载做兜底。** 最强论据：实现简单、任何分叉都能被覆盖。否定理由：整世界重载卡顿/内存峰值/打断操作（`34-worldbox-multiplayer` 把 `PeriodicSnapshotSeconds=0` 并注释 far too disruptive）；故只在入房/重连/换世界/手动 Resync 做快照 cut-over（`SnapshotMark`+缓冲+重放+`Epoch: u64`）。

## Consequences

- **收益**：① 存档、读档继续、回放、失步取证与 CI 共用同一套状态定义与哈希，分叉可定位到 part/稳定 ID；② 旧档寿命可控（迁移链 + 金样 + 内容名重映射 + 指纹告警），不再依赖"生成器永不变"；③ 回放日志小（命令级）且能覆盖 LLM/手动补丁等外部输入，`--llm-replay strict` 让"启用 LLM 后仍可复现"成为可测契约；④ Mod 数据与叙事有独立、可保留的命名空间分区；⑤ `bincode`/FNV-1a 两个已知陷阱被制度性绕开。
- **代价与已知上限**：① 额外 TOC/每段哈希与一次整体 blake3，比原始布局多几十字节×段与一次全文哈希；② `world_hash` 每次 1–3 ms `[推断]`，只能按 40/400 tick 采样（开发期逐 tick）；③ 迁移分支与旧档金样需长期维护；④ `ExternalInput` 录制会增大回放包，大体积内容需外置 key 索引（存档段 22 体积口径待确认）；⑤ `mod_data` 内部迁移由 Mod 自担，缺 Mod 时只能保留而无法验证语义；⑥ `DetL1` 不保证跨平台逐字节，`DetL2` 需另付自研数学/定点成本。
- **重访信号**：① 全量存档实测 > 8 MiB 或 > 150 ms → 启用增量/滚动全量（S-06-04）；② 跨平台回放/锁步成为产品需求 → 启动 L2（查表/自研数学/定点）并复评；③ 活跃块积分与逐步精算 D9 不等价 → 改为"按预算分帧、每 tick 同函数"；④ `ExternalInput` 体积/语义漂移导致 Strict 频繁 miss → 升级录制键规范化与 schema 迁移；⑤ 若主进程后续发布 R0 新版本调整 `C-03/SAVE-*`/预算/SystemId → 按 `[CONTRACT-CHANGE]` 流程原地同步本 Note 与第 06 册 §3.2/§3.3（段号碰撞已由 R0-DEC-08 关闭）。
