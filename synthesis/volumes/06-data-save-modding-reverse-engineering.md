# 第 06 册：数据、存档、Mod、工具链与逆向工程

> 分册定位：把专题 12（存档、序列化、确定性与回放）、13（数据驱动、Mod 架构与逆向 API）、14（联机中的命令/快照/校验和与存档复用）、17（LLM 外部输入的录制回放）、18（生成器、编辑器与工具）的结论，连同专题 04/11/20 的跨切面约束与蓝图研究稿（`research-multiplayer-mod-llm.md`、`research-content-creature-rules.md`、`ext-research-sim-foundations.md`、`ext-research-art-tools-assets.md`、`research-prior-lessons.md`、`PERF_BUDGET.md`、`prototype-results.md`），融合成一册"数据工程师 + 工具链工程师"可直接开工的手册：**内容如何用数据声明并被严格校验、存档与回放如何做到可迁移可取证、Mod 如何无侵入扩展且不破坏确定性、闭源/遗留项目逆向经验如何转化为自研的内建扩展点与工具链**。
>
> 证据口径：遵循 `CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、DR-01…DR-08、C-03/C-04、D-01…D-10、§E I-01）与 DR-04 数字状态戳。正文数字按以下戳记：`【代码事实】`＝被调研项目源码常量/结构；`【原型实测·开发机】`＝`synthesis/blueprint/prototype-results.md` 中 `prototype/sim-core` 在 i7-12700H/20T·Win11 上的 3 次中位实测（测试期约 50% 背景负载）；`【推算】`＝基于已核验数据的外推；`【设计】`＝尚无实测、按裁决拟定的初始参数；`【报告估算】`＝报告作者的算术估算。未实测项一律不作为验收阈值。
>
> 术语：统一使用 `synthesis/TERMINOLOGY_GLOSSARY.md`——原型（Prototype）、原型库（PrototypeLibrary）、构件型（Archetype，区别于原型）、数据驱动、加载管线、未读字段审计、补丁（Patch）、钩子（Hook）、反射 API、资源覆盖（ResourceOverlay）、插件数据（PluginData）、结构 IDL、快照（Snapshot）、增量（Delta）、回放（Replay）、校验和（StateHash）、内容指纹（ContentHash）、原子写与备份、锁步（Lockstep）、Epoch、暂停点（SuspendPoint）、叙事层（NarrativeLayer）、外部输入（ExternalInput）等。

---

## 本册导读

**先读哪几节。** 只要结论就开工的读者：读 §1（十四条铁律 + crate 地图）、§3.3（段 0–22 总表）、§4.2（NWRP 回放格式）、§5.2（阶段 0–5 加载管线）、§6.3（H01–H19 钩子表）、§9（Must/Should/Nice 清单）。负责存档/迁移的读者：§2（确定性内核）、§3（WBSV 容器、读档九步、迁移链、原子写）、§4（回放与失步取证）、§8.5（测试/验收编号）与 §8.1（CI 命令面）。负责内容/Mod/编辑器的读者：§5（RON 原型库、继承与 Patch、规则 DSL、校验、热重载）、§6（Mod 启用计划、钩子、版本四层、资源/配置/本地化、治理）、§8（工具链、编辑器、调试、文档生成、素材许可）。关心"为什么不能照抄 WorldBox 的反射与 Harmony"的读者：§7（四条注入路线、df-structures 的 IDL codegen、内建扩展点教训）。

**本册与其它册的分工。** 第 02 册讲网格、地形、气候、群系与元素层的**字段与公式**；第 03 册讲时间、实体、AI、寻路；第 05 册讲内核骨架、性能与并发、确定性在并行下的边界；第 04 册讲文明、经济、生态与叙事内容。本册只回答横切问题：**内容数据如何定义/继承/补丁/校验/哈希；状态如何落盘、迁移、回放与取证；外部扩展（Mod/脚本/LLM/网络/工具）如何被约束在同一套命令/事实/钩子契约里；逆向工程的方法论与红线**。凡涉及具体玩法数值（如伤害矩阵、物种字段），引第 02/04 册与 `research-content-creature-rules.md`，本册只给契约骨架与验收。

**阅读约定。** "专题 NN §X"指 `synthesis/themes/NN-<slug>.md`；"研究稿"指 `synthesis/blueprint/research-*.md`；"草案 12/17"指 `从零开始的全新worldbox文档大全（也是最初的草案）/` 下的只读草案；锚点写作 `project_id:path:line`；引 `EV-Pxx` 即 `PERF_BUDGET.md` 的实测编号。所有"未实测/推断/待验证"均显式标出，不作为验收依据。

**契约基线（R0 v0.3.1，主进程裁决生效）**：本册涉及字段/SystemId/阶段/分频/crate/存档段号/预算/类型的表述，一律以 `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（2026-12-18，M-09 批量裁决勘误）为唯一权威，行内以 `〔R0:…〕` 引用（如 `〔R0:C-03/SAVE-18〕`、`〔R0:C-04/GATE-03〕`）；`DECISIONS-BASELINE.md` §4 与 DB 的 0–19/20–28 段号、PB §3.3 九行阶段预算均为 deprecated 旧口径，本册不再作为有效方案引用。

**全册一图（数据与持久化总流）。**

```text
 assets/base/*.ron ─┐                         ┌─▶ wb_headless replay --verify (NWRP)
 mods/<id>/         ├─▶ 阶段0..5 加载管线 ──▶ DataPack(Arc) ──▶ data_hash / content_hash
   mod.ron          │    Register→Load→Patch      │
   content/*.ron    │    →Interactions→Finalize    ├─▶ 内容/规则/LLM/工具 schema 同源导出
   patches/*.ron    │    →Hash/Publish             │
   interactions/*.ron                             ▼
   lang/ ui/ (WASM 可选,P3)            ┌─── wb_sim 八阶段(单写者) ───┐
                                       │ Command ← Issuer{Local,     │
 玩家输入/神力/网络意图 ──▶ Intent ──▶ │ Player,Mod,Narrative,Replay}│
 工具/调试桥 ──▶ 有界队列 ──▶ Command  │  ... Phase 8 Event → Fact   │
 Mod 钩子(只读视图+出箱) ──▶ Command   └──────────┬──────────────────┘
 LLM 提案 → Adjudicator → NarrativeCmd/ExternalInput │
                                                   ▼
        ┌──────────────── wb_save: WBSV 容器(头+TOC+段0..22+尾blake3) ───────────────┐
        │ 权威段全量(RLE/zstd) + 派生重建 + 进行中入档 + mod_data / narrative_log /   │
        │ external_inputs + 原子写(.tmp→fsync→rename) + 3 代备份 + quarantine        │
        └───────────────┬───────────────────────────────┬──────────────────────────┘
                        ▼                               ▼
             NWRP 回放包(初始快照+命令+周期StateHash)   Mod 数据 / 存档菜单(只读 meta)
```

---

## 执行摘要（≤800 字）

本册落定《新世界盒》的数据—存档—扩展—工具四条主线的施工口径，并按 R0 v0.3.1（`CONTRACTS-R0.md`，唯一权威，行内以 `〔R0:…〕` 引用）对齐。**确定性**取 `DetL1` 硬门禁（旧称 L1；确定性分级统一写 `DetL1/DetL2/DetL3`，旧称 L1/L2/L3 仅作别名；同构建×同平台×同种子×同命令×同线程数→逐字节一致；1T vs 8T 亦一致，〔R0:C-04/GATE-03〕），统一 `derive_seed(seed, sys, entity, tick, salt)` 固定 `SaltTag`、无计数器（〔R0:C-02/HASH-01〕），`OrderKey` 全序、单写者；`DetL2` 跨平台/`DetL3` 全定点仅预留。**存档**按 R0 `C-03/SAVE-00…22` + footer `file_hash`：0 magic、1 header_toc、2 world_id、3 rule_hash、4 data_hash/content_hash、5 clock_rng_root、6 id_highwater、7 roster、8 kin_edges、9 custody_reservations、10 chunks_state、11 jobs_ops（含 ops 窗口）、12 beliefs、13 outbox、14 facts、15 transport、16 world_state（16A–E，含 16C 天气灾害/16D 信仰神话）、17 mods（含 SystemId 分配表）、18 terrain（18A–D，含 18C 元素层）、19 patches、20 mod_data、21 narrative_log、22 external_inputs；权威全量 + 地形 16 KiB/块字节平面 RLE + 迁移链（`migrate_vN→vN+1` + `Assumption` + 内容 ID 迁移表 + 旧档金样 + 拒绝更高版本），禁 `serde(default)` 静默回退；原子写 + 3 代备份 + 隔离；禁用 `bincode` 与 FNV-1a，用 `blake3`。**回放**为 NWRP v1（初始快照 + 命令 + 周期 `StateHash` + `ExternalInput`，kind 为 `Llm/Manual/Patch`）；`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；叙事进段 21 与 `file_hash`、不进 `world_hash`。**数据驱动**以 RON 强类型原型库为核心：阶段 0–5、显式继承与闭集 Patch（每字段记来源）、加载期强校验与未读字段审计、规则原子 `wb_data::dsl::atoms` 单真源（M-04）、`data_hash/content_hash/rule_hash` 三分、三档热重载、不承诺卸载；I-01 方案 B adopted、C-lite deferred，I-02 B0 权重表，I-03 分阶段 B。**Mod** 走数据 overlay + 受控钩子 H01–H19 + 事务式启用 + 版本四层 + 段 20 `mod_data`；拒绝 Harmony/私有反射/运行期热编译；WASM 脚本运行时 deferred（P3 可选、`wasmi` 默认/`wasmtime` 仅离线）。**LLM** 仅可选叙述外挂（默认关闭、模板兜底、不进 `world_hash`）。**逆向工程**总结 WorldBox 四路线与 DFHack/df-structures 的 IDL 方法论，转向内建命令/只读视图/事实流/钩子/`capabilities`。**工具链**含 `wb_headless`、最小地图工作台、调试面板、schema 同源文档、素材许可管线与 CI 门禁。

---

## 1. 本册铁律与裁决基线

### 1.1 十四条可执行铁律

下表把 `CONFLICT_ADJUDICATION.md` 中与本册相关的裁决，压缩成"违反即返工"的施工宪法。每条附依据与违反后的典型症状。

| # | 铁律 | 裁决/依据 | 违反后的症状 |
|---|---|---|---|
| E1 | **`DetL1` 确定性是首版硬门禁**（旧称 L1）：同构建×同平台×同种子×同命令×同线程数→逐字节一致；1T vs 8T 亦一致为门禁子项；`DetL2` 跨平台、`DetL3` 全定点只做预留 | D-02；专题 12 D12-03；〔R0:C-04/GATE-03〕；`17-project-alice:tests/determinism_tests.cpp:95-119` | 回放/CI 哈希门禁失效，分叉无法定位 |
| E2 | **逻辑只读 `tick`，倍速只多跑刻**；自动存档/冷却/定时事件/哈希采样挂 tick，不挂帧与墙钟 | D-02 补丁；专题 12 D12-04；〔R0:C-02/STAGE〕〔R0:R0-DEC-13〕；`13-widelands:src/logic/game.cc:878-881`（反例） | 10× 与 1× 同一 tick 状态不同，自动存档时机漂移 |
| E3 | **随机统一 `wb_core::rng`**：默认无状态 `stream(seed, sys, entity, tick, salt)`；有状态 `Rng` 必入档；禁 `thread_rng/Math.random/SystemTime/Instant` 进模拟 | 专题 12 C12-02/A1；〔R0:C-02/HASH-01〕；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56` | 读档后续抽偏移、回放分叉、同分不同选 |
| E4 | **排序/遍历显式全序**：`OrderKey=(tick, phase, priority, stable_id[, salt])`；顺序敏感集合用 `BTreeMap`/排序 `Vec`；禁 `HashMap::iter` 进模拟 | 专题 12 C12-03；〔R0:C-03/ID-04〕；`13-widelands:src/economy/economy.cc:856-878`；`06-rim-rs` `BTreeMap` 约束 | 跨机平局选到不同实体 |
| E5 | **只存权威状态；派生读档重建且重建幂等**；进行中状态（命令/工单/定时器/outbox/LLM 文本/Mod 数据）必须入档 | 专题 12 C12-04；`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:133-152`；`17-project-alice:tests/determinism_tests.cpp:240-276` | 读档后任务全丢、评语翻变、世界漂移 |
| E6 | **存档 = R0 `C-03/SAVE-00…22` + 尾部 `file_hash`（`C-03/SAVE-FOOTER`）**；段 1 `header_toc` 含 TOC（`id:u8, version:u16, flags:u32, offset:u64, raw_len:u64, section_hash:[u8;32]`）与可选 `meta` JSON；子区 16A–16E/18A–18D；不另立段号 | 专题 12 A4/D12-09；〔R0:C-03/SAVE-00…22〕〔R0:C-03/SAVE-FOOTER〕〔R0:R0-DEC-08〕；`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158` | 加段只能改版本分支；无法懒读/并行校验 |
| E7 | **迁移链是唯一升级路径**：`major` 走纯函数 `migrate_vN→vN+1`，缺字段记 `Assumption`，内容改名走 RON 迁移表，更高版本**拒绝并保留原档**；反序列化层禁 `serde(default)` 静默回退 | 专题 12 D12-02/D12-07；`18-cataclysm-dda:src/savegame.cpp:84-160`（方法参照）；`06-rim-rs`、`16-veloren:rtsim/src/data/mod.rs:37`（反例） | "看似兼容"的语义错位、旧档寿命失控 |
| E8 | **内容引用只写稳定命名空间 ID（`mod_id:local_id` 或 `base:local`）+ 名称表**；读档按名重映射，缺失进哨兵并告警；内容指纹覆盖影响模拟的**字段值**而非仅名字 | 专题 12 C12-06/D12-07；`12-mindustry:core/src/mindustry/io/SaveVersion.java:627-676`；`08-dwarfcorp` `ChunkFile.cs:17-97`；反例 `06-rim-rs` `defs_fingerprint` | Mod 增删或更新即下标漂移，改数值不告警 |
| E9 | **原子写 + 3 代备份 + 坏档隔离 + 安全外部读取**：`save.tmp→fsync→rename→fsync(dir)`，`.bak.1/.bak.2`，损坏复制 `quarantine/`，永不覆盖当前世界与原档 | 专题 12 C12-05/A4；`33-zhulu-rebuild:ZhuluSaveCore.cs:55-158`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104` | 崩溃/写爆盘/恶意存档毁档或 OOM |
| E10 | **回放 = 初始快照 + 命令日志 + 周期 `StateHash` + 外部输入日志（NWRP v1）**；`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；叙事文本进段 21 与 `file_hash`、不进 `world_hash` | 专题 12 A6；专题 14 K7；专题 17 K17-6；〔R0:C-03/TYPE-17〕〔R0:C-03/SAVE-21/22〕〔R0:C-04/GATE-15〕；`13-widelands:src/logic/replay.cc:201-268`；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46` | 启用 LLM 后"同种子同世界"失效；读档重算文本翻变 |
| E11 | **内容 = RON 强类型原型库（`wb_data`，名称冻结）+ 阶段 0–5 加载管线 + 显式继承/Patch 语义 + 加载期强校验 + 未读字段审计**；`abstract` 不可实例化；列表继承是整体替换；Patch 操作是闭集且每字段记最终来源；I-03 分阶段 B（P0–P3） | 专题 13 C1–C3/P1/P4；〔R0:C-03/CRATE-03〕〔R0:§3.1.1〕〔R0:R0-DEC-04〕；`18-cataclysm-dda:src/generic_factory.h:245-286`、`src/flexbuffer_json.cpp:249-288`；`14-space-station-14:Content.YAMLLinter/Program.cs:81-108` | 继承/补丁事故、字段"声明了不接线"、加载失败仍注册 |
| E12 | **Mod = 数据 overlay + 受控钩子（H01–H19）+ 事务式启用 + 版本四层兼容 + 段 20 `mod_data`**；拒绝 Harmony/私有成员反射/运行期 C# 热编译；不承诺运行期卸载；热重载三档默认 `NewWorldOnly` | 专题 13 C6/C7/C11/C12/C13/F4/F5；〔R0:C-03/CRATE-07〕〔R0:C-03/SAVE-17/19/20〕〔R0:C-03/TYPE-19〕；`31-neomodloader:services/InstalledMod.cs:76-85`（不能卸载）；`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`（空枪事故） | 修改即碎、无法卸载、多个 Mod 抢占补丁、存档串档 |
| E13 | **脚本层按 I-01 裁决：方案 B adopted（数据 DSL + `wb_api` 类型/文档级扩展端口）；C-lite 沙箱脚本 deferred（`wb_script` 保留名、不创建、不公开 ABI）；D 后置；WASM 脚本化 Mod 运行时 deferred（P3 可选、`wasmi` 默认/`wasmtime` 仅离线）**；五条硬约束 C-04 写入契约 | I-01 verdict；C-04；D-09；〔R0:C-03/CRATE-06〕〔R0:C-02/SYS-0004〕〔R0:C-04/BUD-SCRIPT〕〔R0:C-04/GATE-13〕〔R0:R0-DEC-03〕 | 提前背 VM/ABI 维护成本，热路径预算被脚本拖垮 |
| E14 | **LLM 只是可选叙述外挂**：默认关闭、模板兜底、预算熔断、不持世界锁、不写规则状态；其裁决结果录为 `ExternalInput{kind: Llm|Manual|Patch}`（段 22/回放包） | 专题 17 §10–12、K17-1/6；〔R0:C-02/SYS-0084〕〔R0:C-03/SAVE-21/22〕；`research-multiplayer-mod-llm.md` §4.5 | 世界不可复现、成本失控、幻觉写进规则 |

### 1.2 确定性分级与适用范围

D-02 的三级口径在本册落到"数据/存档/回放"三个面上：

| 等级 | 定义 | 首版承诺 | 对存档/回放/Mod 的含义 |
|---|---|---|---|
| **`DetL1`**（旧称 L1） | 同构建 × 同平台 × 同种子 × 同命令序列 × 同线程数 → 逐字节一致（每 50 tick `StateHash` 逐字节一致；全图 `world_hash` 默认 400 tick 或命令驱动 `HashCadence`）；1T vs 8T 亦一致（GAP-P04）作为 `DetL1` 门禁子项；与分批大小、帧率、槽位复用无关（〔R0:C-04/GATE-03〕、〔R0:C-02/HASH-01〕） | **硬门禁**（提交级 CI；当前待激活，原型仅证明局部 CA/跳过/并行一致 EV-P16） | 存档头记录 `build_hash` + 三元组；回放只保证同构建/同平台；Mod 数据/脚本进入 `data_hash/rule_hash` |
| **L2** | 跨平台 / 跨构建逻辑一致（自研 `sqrt/acos/sin/cos` 或钉版 `libm` + 双实例夹具） | 方向性设计、Should；不阻塞主线 | 跨平台回放/存档打开时以 `build_hash` 告警或拒绝；锁步（P2）前必须过 |
| **L3** | 全定点（对概率、坐标、弹道热点启用） | 仅联机锁步/哈希失败时按需；**不作默认** | 定点仅覆盖热点；存档编码用整数/定点文本避免浮点文本表示抖动 |

本册所有确定性/预算/阶段表述以 R0 v0.3.1 为准：`〔R0:C-04/GATE-03…06/15〕`、`〔R0:R0-DEC-09〕`、`〔R0:R0-DEC-13〕`（墙钟毫秒仅作验收目标/降级触发/遥测，逻辑调度用固定工作量）。

对裁决的边界：**整数裁决 + 浮点只作表现**是 L1 的默认实现；凡进入 `world_hash` 的浮点必须先量化（或在编码前转整数）。叙事文本、Mesh、插值、相机、UI 选择态不进 `world_hash`；`NarrativeLog` 与 `mod_data` 的展示子集进 `file_hash` 但明确标注 `#[hashed]` 缺省为否。

### 1.3 crate 地图与依赖方向（按 R0 v0.3.1）

本册只展开与数据/存档/扩展/工具链相关的 crate 语义；**完整 crate 表、允许依赖与 `cargo tree` 门禁以 `CONTRACTS-R0.md` v0.3.1 为唯一权威（〔R0:C-03/CRATE-01…14〕、〔R0:C-03/CRATE-15〕、〔R0:C-04/GATE-02〕）**：**13 个 active crate + 1 个保留名**（`CRATE-06` `wb_script` 保留名、不创建）；**无 `wb_engine`、`wb_replay`、`wb_testkit` 独立 crate**；`wb_data` 名称冻结（不改名 `wb_content`）；`wb_ui` 不单列（UI 归 `wb_render::ui`/`wb_app` 插件）。下表为 R0 表的摘要（依赖列与 R0 逐项一致）：

| 编号 | crate | 层 | 职责（本册相关） | 允许依赖（直接） | 本册状态/边界 |
|---|---|---|---|---|---|
| C-03/CRATE-01 | `wb_core` | L0 | `Tick/Handle/PermId/SystemId`、`derive_seed`、`splitmix64/PCG32/xoshiro`、整数定点、`blake3` 包装、`OrderKey`、固定大小容器 | 仅 std/core（+哈希/序列化基础库，不含引擎） | 随机/哈希/ID 地基 |
| C-03/CRATE-02 | `wb_api` | L1 | 稳定纯类型：`FrameDelta/ViewSource/WorldView/PowerOp/PowerHandler/Receipt/RefuseReason/FxEvent/OverlayLayer/Tool/Pickable/DebugPanel/Observation/Intent/CommandBatch/StateHash/SnapshotSource/SaveSectionProvider/HookHost` 等（TYPE-01…34） | `wb_core` | 禁止引擎/网络/存储/模拟实现依赖；不得出现 `bevy_*` |
| C-03/CRATE-03 | `wb_data` | L1 | 内容定义 schema 与注册表、`validate()`、`data_hash`、`freq.ron`、原型库、规则原子 `wb_data::dsl::atoms`（M-04）、I-02 B0 权重/参数表 | `wb_core`、`wb_api` | 名称冻结不改；不依赖 `wb_world`/`wb_sim`/`wb_render`；不实现脚本层；不用 `bevy_asset` 作内容主加载器 |
| C-03/CRATE-04 | `wb_path` | L2 | A* poll、流场、CSR 空间桶、`PassGrid` 契约、`PathQueue`、路线/连通缓存 | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_world` |
| C-03/CRATE-05 | `wb_world` | L2 | 世界地图与字段（`TerrainBase`/`ChunkHot`/`ChunkWarm`/`EcoDynamic`/`ElemChunk`）、生成管线、`WorldMap::edit`、`rehydro`、`ClimateGrid`、`wb_world::elem` | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim`/`wb_path`/`wb_save`/`wb_render`；不读镜头 |
| C-03/CRATE-06 | `wb_script` | —（保留） | **保留名，不创建**；仅 `wb_api` 端口预留（`Observation/Intent/HookHost`、H01–H19） | 若重访通过：仅 `wb_core`、`wb_api`（+可选 VM 运行时） | I-01 B adopted、C-lite/D deferred（〔R0:R0-DEC-03〕）；不得出现在任何依赖 |
| C-03/CRATE-07 | `wb_mod` | L2 | 清单/依赖图、overlay 五阶段、补丁、`data_hash`/`content_hash`、`mod_data` 编解码、SystemId 分配表、事务式启用 | `wb_core`、`wb_api`、`wb_data` | 不依赖 `wb_sim` 内部、`bevy_*`；不改世界 |
| C-03/CRATE-08 | `wb_render` | L2 | Bevy 视图层：像素相机/分块瓦片/光照/精灵/覆盖层/`wb_render::ui`/调试面板 | `wb_core`、`wb_api`、`bevy_*`/`wgpu`（Bevy `=0.20.1`，〔R0:C-03/BEVY-01〕） | 不依赖 `wb_sim`/`wb_world`/`wb_save`；只消费 `WorldView`/`FrameDelta`/`FxEvent` |
| C-03/CRATE-09 | `wb_sim` | L3 | 八阶段模拟内核；实现 `ViewSource`/`PowerHandler`/`SaveSectionProvider`/`HookDispatch` | `wb_core`、`wb_api`、`wb_world`、`wb_path`、`wb_data` | **不依赖** `bevy_*`/`wb_render`/`wb_save`/`wb_net`/`wb_script`/`wb_mod`/`wb_narrative` |
| C-03/CRATE-10 | `wb_save` | L3 | 段 0–22 编解码、TOC/校验、压缩、迁移、`world_hash`/`PartsHash`/`StateHash` 实现（由 `wb_api::SaveSectionProvider` 取段） | `wb_core`、`wb_api`、`wb_world`、`wb_data` | 不依赖 `wb_sim` 实现、不依赖 `bevy_*` |
| C-03/CRATE-11 | `wb_net` | L3 | 传输/会话/`CommandSequencer`/`SnapshotService`/消息编解码/Epoch 门控/重连 | `wb_core`、`wb_api`、`wb_save` | 不被 `wb_sim` 依赖；不依赖 `bevy_*` |
| C-03/CRATE-12 | `wb_narrative` | L3 | `TaskSpec` 注册表、`LLMGateway`、录制/回放、解析校验、模板 fallback（默认 feature 关闭） | `wb_core`、`wb_api`、`wb_save` | 不依赖 `wb_sim` 内部、`bevy_*`；不持世界锁 |
| C-03/CRATE-13 | `wb_app` | L4 | Bevy 应用：窗口/输入/UI/渲染装配/线程桥、可见实体投影（ECS 仅视图） | `wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_render`；按 feature：`wb_mod`、`wb_net`、`wb_narrative`（不含 `wb_script`） | 不直接改模拟状态（走 `Command`） |
| C-03/CRATE-14 | `wb_headless` | L4 | 无头 CLI：`bench`/`replay`/`net-loopback`/`serve`/存档与内容校验 | `wb_core`、`wb_api`、`wb_sim`、`wb_save`、`wb_world`、`wb_path`、`wb_data`；可选 `wb_net`、`wb_narrative`、`wb_mod`（不含 `wb_script`） | 唯一性能验收入口；不依赖 `bevy_*`/`wb_render`/`wb_app` |

**关键边**（〔R0:C-03/CRATE-15〕）：`wb_sim` 不依赖 `wb_mod/wb_net/wb_narrative/wb_script`，钩子/叙事输入/网络命令由 `wb_app`/`wb_headless` 在启动时以 `wb_api` 的 `HookHost`/`HookDispatch` trait 对象注入（热路径开销不可接受时改编译期 feature+静态分发）；`wb_save`/`wb_render` 不依赖 `wb_sim` 实现；`wb_script` 当前不得出现在任何 crate 的依赖；`wb_core` 零领域依赖。CI 门禁：`cargo tree -p wb_sim` 出现 `bevy`、`wb_net`、`wb_script`、`wb_mod`、`wb_narrative` 之一即 FAIL（〔R0:C-04/GATE-02〕）。


---

## 2. 确定性内核：存档、回放与 Mod 共享的地基

### 2.1 约束集而非开关

可回放、可验证的模拟同时要求六件事：**固定步长逻辑刻 + 显式随机源 + 显式全序裁决 + 稳定 ID + 单写者提交 + 禁墙钟/禁容器哈希序**。缺一项就会出现"看起来能用、偶尔分叉"。

- **固定 10 tick/s、`DT=100ms`；历法：1 年＝400 tick、1 季＝100 tick、1 月＝40 tick（账期月）、1 日＝240 tick（仅相位）**（〔R0:C-02/STAGE〕、DR-05 沿用常量）。倍速 = 每帧多跑整数个 tick，`target = floor(wall_ms * speed / 100)`，每帧补跑上限 `MAX_CATCHUP`；100× 跑不完记录"实际完成 tick 数"，状态只由 `sim.tick` 定义；自动存档挂 `tick % N == 0`。`Speed`/`Pause` 只改墙钟节奏，可录为命令但不进 `world_hash`（专题 12 A2/D12-04）。
- **单一系统顺序**：**8 阶段 + `Publish` I/O 子步**：`Command → Environment → Perception → Planning → Adjudicate → Move → Cycle → Event`（不写"9 阶段"；〔R0:C-02/STAGE-01…08/STAGE-IO〕；D-03），每阶段有唯一 `PhaseId` 并入 `OrderKey`；Mod 不得新增阶段、不得改序（只可订阅 H04/H05）。
- **单写者**：模拟线程独占 `World`；并行只允许在阶段 2/3/4 做"只读分区 → 私有缓冲 → 按固定分区序收集再按 `OrderKey` 全排序 → 单写者提交"（A8；`17-project-alice:src/gamestate/system_state.cpp:4937-5570`；原型实测 `threads=2/4/8/20` 与串行逐字节一致 `EV-P05/EV-P16`）。
- **禁止清单（可 lint）**：`std::collections::HashMap` 迭代进入模拟、`thread_rng/rand::random`、`SystemTime/Instant`、`sin/cos/exp/pow` 不查表进入裁决、`f32/f64` 直接进 `world_hash`、`std::time`、`thread::current()`、并行浮点归约。建议 `#[deny(clippy::disallowed_methods)]` + 自定义 check 脚本（专题 12 M1；〔R0:C-02/HASH-01〕〔R0:C-04/GATE-14〕）。

### 2.2 `wb_core::rng`：无状态优先，有状态必入档

```rust
// 全项目唯一实现：SplitMix64；测试向量锁定（前 4 个已知输出 + below 边界 + 同键 1 万次一致）
const GF: u64 = 0x9E37_79B9_7F4A_7C15;
#[inline(always)] fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
#[inline(always)] pub fn splitmix64(z: u64) -> u64 { mix(z.wrapping_add(GF)) }

/// R0 唯一派生入口（〔R0:C-02/HASH-01〕，签名逐字一致）：salt 是固定标签，不是计数器。
pub fn derive_seed(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> u64 {
    let z = seed.0 ^ mix(sys.0 as u64 + 1);
    let z = mix(z ^ entity.wrapping_mul(GF));
    let z = mix(z ^ tick.0.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    mix(z ^ salt.wrapping_mul(0x94D0_49BB_1331_11EB))
}
pub fn stream(seed: WorldSeed, sys: SystemId, entity: u64, tick: Tick, salt: u64) -> Rng {
    Rng { s: derive_seed(seed, sys, entity, tick, salt) }
}
pub struct Rng { s: u64 } // 有状态：仅牌堆/队列等"连续抽签"语义；其状态作为所属权威状态字段随对应段保存（段 5 仅冻结 world_seed）
impl Rng {
    pub fn next_u64(&mut self) -> u64 { self.s = splitmix64(self.s); self.s }
    /// Lemire 乘法降偏：high 32 bit × n >> 32；裁决只用整数。
    pub fn below(&mut self, n: u32) -> u32 { debug_assert!(n > 0); (((self.next_u64() >> 32) as u64 * n as u64) >> 32) as u32 }
    pub fn chance_permille(&mut self, p: u32) -> bool { self.below(1000) < p }
}
```

| 项 | 规则 | 依据/边界 |
|---|---|---|
| 流键 | `(seed, SystemId, entity, tick, salt: u64)`；`entity` 用永久稳定 `PermId`（批次/全局动作用 0），`tick` 用当前逻辑 tick，`salt` 是编译期常量 `SaltTag as u64` | 专题 12 A1；〔R0:C-02/HASH-01〕；`03-worlds` 位置哈希；`17-project-alice` `game_seed` 注释"永不改" |
| **salt 与计数器（R0 已冻结）** | 同一 `(sys, entity, tick)` 的多个独立调用点必须使用不同编译期 `SaltTag`，不得依赖调用顺序；同一次调用内多次抽样由 `Rng` 内部状态顺序推进；**删除"各系统 salt 计数器入档"**，段 5 `clock_rng_root` 只含 `world_seed` | 〔R0:C-02/HASH-01〕〔R0:C-03/SAVE-05〕〔R0:R0-DEC-07〕；替代专题 12 A1 的旧写法 |
| `SystemId` 分配 | 核心系统 `0x0001..=0x7FFF`（总表 74 行，`C-02/SYS-0001…0094`；`0x0000` 非法；核心常量全大写、全项目只在 `wb_core::sys` 定义一次）；Mod 专用 `0x8000..=0xFFFF` 由加载器按 `(topo_layer, mod_id)` 顺序分配，分配表随存档写入**段 17 `mods`** 并进入 `content_hash` 元数据；`SYS-0004 SCRIPT` 保留未启用 | 〔R0:C-02/SYS 分配规则〕〔R0:C-02/SYS-0004〕〔R0:C-03/SAVE-17〕；`research-multiplayer-mod-llm.md` §5.1.2 |
| 概率表示 | 千分比 `u16` 或 `num/den`（`den` 取 2 的幂优先）；禁 `f32` 随机进裁决；24 位定点仅用于表现 | 专题 12 A1；`33-zhulu-rebuild` `Roll01` |
| 新建入口 | 新系统必须先在 `wb_core::sys` 登记 `SystemId` 与 `SaltTag` 常量，再写调用点；CI 检查"未登记常量 = 失败"；不得自造 `SystemId` 名/数值，缺项走 `[CONTRACT-CHANGE]` | 〔R0:§5.1 禁止事项〕〔R0:C-02/SYS〕；防止多章各定义一套 `SystemId` |
| 测试向量 | SplitMix64 seed=0 前 6 输出；`below(0..=N)` 边界；同键 1 万次一致；`stream` 对 `entity` 顺序无关 | `17-project-alice:tests/determinism_tests.cpp:12-28` |

性能量级：`prototype/sim-core` 实测 PCG32 1.12 ns/u32、xoshiro256\*\* 0.96 ns/u32（`EV-P13`）；无状态 `splitmix64` 每次派生 2–3 ns `[推算]`，2000 具名个体/万级事件规模可忽略。

### 2.3 状态哈希：`world_hash`、`PartsHash` 与覆盖范围

命名与类型按 R0：`StateHash { tick, world_hash: [u8;32], parts: PartsHash }`（〔R0:C-03/TYPE-17〕）；**`world_hash`** 指整世界模拟状态哈希（`state_hash` 仅历史别名），进回放/存档头与握手；覆盖范围与排除项由 `〔R0:C-04/GATE-06〕` 约束。实现：

```rust
pub fn world_hash(w: &World) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(b"WBH2"); h.update(&w.tick.to_le_bytes()); h.update(&w.world_id.to_le_bytes());
    for id in w.roster.alive_ids_sorted() { h.update(&id.0.to_le_bytes()); h.update(&w.roster.row_bytes(id)); }
    for (id, r) in w.realms.iter()      { h.update(&id.0.to_le_bytes()); h.update(&r.canonical_bytes()); }
    for (id, s) in w.settlements.iter() { h.update(&id.0.to_le_bytes()); h.update(&s.canonical_bytes()); }
    for ch in w.terrain.chunks_sorted() { h.update(&ch.idx.to_le_bytes()); h.update(&ch.canonical_rle()); }
    for (id, j) in w.jobs.iter()        { h.update(&id.0.to_le_bytes()); h.update(&j.canonical_bytes()); }
    for ev in w.timers_sorted()         { h.update(&ev.canonical_bytes()); }
    h.update(&w.rng_state_sorted()); h.update(&w.ids_high_water_canonical());
    h.update(&w.mod_hashed_slots_sorted()); h.update(&w.chunks_mode_canonical());
    h.finalize().into()
}
```

| 覆盖范围 | 进 `world_hash`？ | 说明 | 先例/依据 |
|---|---|---|---|
| tick、world_id、稳定 ID 高水位、`SimMode`/`last_tick` | 是 | 缺一即读档后 ID 复用或积分模式不等价 | 专题 12 A3；D-01/D-02 |
| 名册/聚落/政权/家庭/建筑/库存/工单/事件/定时器/进行中状态 | 是 | 按稳定 ID + 固定列序 | `17-project-alice` `get_mp_state_checksum` |
| 地形（RLE 归一化后字节） | 是 | 先归一化再哈希（同语义必须同字节） | `20-powder-toy:src/simulation/Snapshot.cpp:3-45` |
| 暖层/元素层全零规范化 | 是（规范化后） | 已分配但全零的暖层/元素层块按未分配处理（或阶段 8 确定性压实后再哈希）；`SPARE4/SPARE7` 恒 0（〔R0:C-01/INV-09〕；测试 `warm_sparse_hash_equiv`/`elem_empty_hash_equiv`/`save_load_hash_equiv`） | 〔R0:C-01/INV-09〕 |
| 有状态 RNG 状态 | 是 | 读档续跑等价前提 | `06-rim-rs` `rng: Rand`；`20-powder-toy` `RngState` |
| `mod_data` 中的 `#[hashed]` 登记槽 | 是 | 影响模拟的 Mod 状态进；展示类不进 | MM-02 注；`research-multiplayer-mod-llm.md` §3.5.2 |
| 派生索引/寻路场/空间桶/区域/任务候选/渲染缓存 | 否 | 读档按固定顺序重建且幂等 | `17-project-alice:tests/determinism_tests.cpp:240-276` |
| `NarrativeLog`（段 21）、UI/相机/选中/插值、墙钟/帧号/线程数/速度档 | 否 | 进 `file_hash` 与存档，但不进 `world_hash` | 专题 17 K17-6；`33-zhulu-rebuild` 评语入档 |
| `ExternalInput`（段 22） | 否 | 是输入日志；回放时按 `seq` 重放 | 专题 14 K7；专题 17 P6 |

**分部件哈希与定位**：`PartsHash { tick, roster, fauna, custody, jobs, realms, terrain, rng, mods, narrative }`（每栏 16 字节 blake3 截断）；失配时先报告哪一栏，再对该栏按稳定 ID 升序二分 `first_diff`（专题 14 P4）。`NarrativeLog` 单列 `narrative_hash` 以支持"世界一致但叙事不一致"的审计。哈希用 `blake3 1.8.9`（64 位快速采样可用 xxh3/FNV-1a 仅限调试热路径；发布存档以 32 字节摘要为准）。

**采样频率（建议 `[设计]`）**：`StateHash`（轻量增量）每 50 tick 或批次后校验（〔R0:C-02/SYS-0086〕）；全图 `world_hash` 低频（默认 400 tick 或命令驱动 `HashCadence`，禁止每 50 tick 全图；实测 1024²≈23.2 ms、2048²≈93.7 ms，不计入 `GATE-09` P99）；开发/回放 `--hash-every 1`；CI 每 50 tick `StateHash` 逐字节一致（门禁〔R0:C-04/GATE-03〕）；正常游玩每 400 tick（1 世界年）或 4000 tick 打点全图 `world_hash`。成本随实体与地形块线性，全图 `world_hash` 实测 1024²≈23.2 ms、2048²≈93.7 ms（〔R0:C-02/SYS-0086〕）；`wb_headless bench` 未出数前不作验收阈值。

### 2.4 确定性测试分层与 D1–D11

门禁映射：`〔R0:C-04/GATE-03〕`（`DetL1`/线程无关，每 50 tick `StateHash` 逐字节一致，全图 `world_hash` 默认 400 tick 或命令驱动；1T vs 8T 亦一致）、`〔R0:C-04/GATE-04〕`（脏块/并行/积分等价）、`〔R0:C-04/GATE-05〕`（存档往返）、`〔R0:C-04/GATE-06〕`（`world_hash` 范围）、`〔R0:C-04/GATE-15〕`（确定性回放 D9/D10/D11）。

| 层 | 测试 | 断言 | 频率 |
|---|---|---|---|
| 单元原语 | RNG 向量、`below` 边界、浮点乘加结合律、自研数学与 `libm` 误差界（L2 时） | 同键同值；误差在界内 | 每次提交 |
| 短程双实例 | 同种子两实例跑 10,000 tick，每 50 tick 比 `StateHash`（全图 `world_hash` 每 400 tick/检查点） | 全等；失配落证据 | 每次提交 |
| 线程/分批不变 | **D1** threads 1/8；**D2** batch 1/2/5；**D3** 意图逆序；**D4** 槽位交换；**D5** 逐步=成批；**D7** 篡改/截断/高版本注入检出 | 哈希相同或按预期报错 | 每次提交 |
| 存读等价 | **D6** 中途存读续跑（含在途工单/定时器/战斗）；**D8** 短动作保留（同 ID 多次 Upsert）；`roundtrip_current`（save→load→save 字节/哈希相等） | 续跑后哈希一致 | 每次提交 |
| 镜头/速度不变 | **D9** 全图常热 vs 默认热块 + 正常相机移动，同 tick `world_hash` 相等；**D10** 1×/10×/暂停恢复同 tick 哈希相等 | 哈希相同 | 每次提交（需原型验证积分等价性） |
| 外部输入 | **D9'（LLM 录制）** 同 seed + 同命令 + 同录制 + 同内容包 → `world_hash` 与 `NarrativeLog` 哈希逐字节相同；**D10'** `content_hash/rule_hash` 不一致拒绝加载/加入；**D11** loopback 两实例每 50 tick `StateHash` 一致（全图 `world_hash` 每 400 tick/检查点） | 同上 | 每次提交（LLM feature 关时仅跑模板录制） |
| 长程/迁移 | 十年历史夹具、每 major 旧档金样 `migrate_fixtures`、100× 长跑 | 迁移后哈希固定值；长跑不漂移 | 夜间 |

---

## 3. 存档：WBSV 容器、段 0–22、迁移与原子写

### 3.1 分层原则

存档回答四个问题：**存什么、怎么分层、怎么升级、怎么不坏档**。原则：

1. **权威全量 + 地形 RLE**：玩法层（个体/聚落/政权/事件/工单/随机/Mod 数据）一律全量权威分区（可 zstd）；地形基础层以内嵌全量压缩 RLE 保存，**不依赖"生成器永远不变"**；种子/生成参数/生成器版本仍写入头与 `meta` 作校验（专题 12 D12-01 裁决）。
2. **派生重建**：寻路场、空间桶、区域/房间、任务候选、渲染缓存一律不入档；读档按固定顺序重建，`fill_unsaved` 幂等（保存前 `forget_unsaved_state`/`flush_pending`）。
3. **进行中必入档**：命令窗口、outbox、定时器、工单状态机、战斗/建造在途、LLM 评语与断代史、`mod_data` 都在段表；存档前先冲刷待处理编辑，否则 `snapshot()` 返回 `Busy`（学 `01-ashfolk:src/simulation/simulation.ts:272-278,340-343`）。
4. **内容名稳定 ID + 三分指纹**：`rule_hash`（行为规则）、`content_hash`（内容字段值）、`generator_fp`（世界生成）；不写运行时下标。
5. **禁止反模式**：`serde(default)` 冒充迁移、整对象图 `TypeNameHandling.Auto`/裸指针、只存首键的手写序列化（`10-project-porcupine:Assets/Scripts/Models/Functions/Parameter.cs:242-255`）、把宿主 `custom_data` 当复杂状态权威（`33-zhulu-rebuild` 串档事故）、版本不符清空玩家可见数据（`16-veloren:rtsim/src/data/mod.rs:37`）。

### 3.2 WBSV 容器格式（按 R0 v0.3.1 §3.4）

容器布局严格按 `〔R0:C-03/SAVE-00…22〕` 与 `〔R0:C-03/SAVE-FOOTER〕`（唯一权威；本册只展开读写语义，不另立字段、不重编段号）：

```text
段 0  magic            "WBSV" 4 B（文件标识）
段 1  header_toc       format_major:u16, format_minor:u16, flags:u32；generator_fp:[u8;32]；
                       可选 meta JSON（世界名/种子摘要/游玩时长/迁移 Assumption/内容缺失表，供菜单与迁移说明）；
                       TOC 每项按段 id 升序：id:u8, version:u16, flags:u32, offset:u64,
                                           raw_len:u64, section_hash:[u8;32]
段 2  world_id         WorldId(u128)，16 B
段 3  rule_hash        [u8;32]（规则/构建哈希；加载前比对）
段 4  data_hash / content_hash  [u8;32]（内容最终态哈希：含影响模拟的字段值、Mod 最终 overlay、freq.ron、gen_version 参数）
段 5  clock_rng_root   tick:u64, epoch:u64, seq:u64, world_seed:u64（原段 17 随机根并入；无 salt 计数器）
段 6  id_highwater     13 域高水位 × u64 = 104 B（person, agent, item, job, build, event,
                       settlement, realm, motion, hazard, weather, narrative, mod_cmd_seq）
段 7–19, 20–22        见 §3.3 段表（段序即写入序）
尾   file_hash         C-03/SAVE-FOOTER：blake3 覆盖段 0–22（按文件顺序，含 TOC/段头/段体，不含 footer 自身）与文件长度
```

- **TOC 与校验**：`offset/raw_len/section_hash` 必须与段体一致；读档校验顺序为 **magic → 版本 → TOC 范围/重叠 → 逐段 hash → `file_hash` → `rule_hash`/`content_hash` 比对 → 段内校验 → 重建派生**（〔R0:C-03/SAVE 约束②〕）。每段压缩/编码方式由段 `flags`/段头声明并由 `wb_save` 解释（R0 TOC 无独立 `comp_len` 列）；`raw_len` 按档设上限：单段 ≤ 档位存档上限、总存档体积按 `C-03/NET-01`/`C-04/MEM-06` 分档 `max_snapshot_bytes` = 2/8/32/64 MiB（512²/1024²/2048²/压力档；**不再使用 512 MiB 总上限**）；单段防御性读上限 256 MiB 仅作安全护栏。
- **冷热与懒读**：段 1 的可选 meta JSON 供菜单/迁移说明；段 7 `roster` 含冷页指针；段 12 `beliefs`、段 14 `facts`、段 21 `narrative_log` 为冷段，观察器按 4 KiB 页懒读；`wb_headless` 校验全读。`saved_at` 等仅展示字段进 meta JSON、不进哈希。
- **旧档迁移**：旧档无 20–22 视为空并记 `Assumption::MissingField`；旧档（草案 12 编号）必须经迁移器重编号，不能按新表直接读（〔R0:C-03/SAVE 约束③〕、〔R0:R0-OPEN-06〕）。
- **子区独立性**：元素层必须能从段 18C 独立恢复；天气/灾害/信仰必须能从段 16C/16D 独立恢复（〔R0:C-03/SAVE 约束⑤〕）。

### 3.3 段 0–22 总表（按 R0 v0.3.1 §3.4 引用）

**段 0–22 为唯一权威**（〔R0:C-03/SAVE-00…22〕、〔R0:C-03/SAVE-FOOTER〕、〔R0:R0-DEC-08〕）；本表是 R0 的引用与展开，**不是独立权威**。`DECISIONS-BASELINE §4`/DB 的旧 0–19 与 20–28（`weather_hazard/faith_myth/elem_layer/ops_receipts/ecology/edit_history`）与 BL-C-23 段 26 `ops_receipts` 均标 deprecated 作废：`jobs_ops`（含 `ops` 窗口）归段 11，`edit_history` 归 18D `edit_log`，`weather_hazard`→16C，`faith_myth`→16D，`elem_layer`→18C，`ScheduledOp` 随 16C 入档。相对草案 12 旧表的四处 R0 调整（〔R0:C-03/SAVE §3.4 引言〕）：① 旧段 17 随机根并入段 5，段 17 让给 `mods`；② 旧段 10 预留并入段 9，段 10 让给 `chunks_state`；③ 旧段 19 全文 blake3 迁为 footer，段 19 让给 `patches`；④ 新增段 20 `mod_data`、21 `narrative_log`、22 `external_inputs`；元素层与天气/信仰不另占段号（分别为 18C 与 16C/16D）。

| 行号 | 段 | 名称 | 内容/owner（按 R0） | 编码 | 入 `world_hash` | 入 `file_hash` | 本册用法/备注 |
|---|---:|---|---|---|---|---|---|
| `C-03/SAVE-00` | 0 | `magic` | `"WBSV"` 4 B；文件标识 | 定长 | 否 | 是 | 文件标识 |
| `C-03/SAVE-01` | 1 | `header_toc` | `format_major:u16, format_minor:u16, flags:u32`；`generator_fp:[u8;32]`；可选 meta JSON；TOC（见 §3.2） | 定长头＋变长 TOC | 否 | 是 | 菜单只读 meta；迁移说明 |
| `C-03/SAVE-02` | 2 | `world_id` | `WorldId(u128)` | 16 B | 否 | 是 | 防串档（`Zhulu` `world_id` 思想） |
| `C-03/SAVE-03` | 3 | `rule_hash` | 规则/构建哈希 `[u8;32]`；加载前比对 | 32 B | 否 | 是 | 回放/读档前置比对 |
| `C-03/SAVE-04` | 4 | `data_hash` / `content_hash` | 内容最终态哈希 `[u8;32]`（含影响模拟的字段值、Mod 最终 overlay、`freq.ron`、`gen_version` 参数等；不只文件名） | 32 B | 否 | 是 | 见 §3.4 |
| `C-03/SAVE-05` | 5 | `clock_rng_root` | `tick:u64, epoch:u64, seq:u64, world_seed:u64`（原段 17 随机根并入；**无 salt 计数器**） | 32 B | 否（`tick` 进 `StateHash` 头） | 是 | 取代旧"段 2 clock/段 9 rng"拆分 |
| `C-03/SAVE-06` | 6 | `id_highwater` | 13 域高水位（C-03/ID-02）：person/agent/item/job/build/event/settlement/realm/motion/hazard/weather/narrative/mod_cmd_seq；13×u64＝104 B | 定长 | 否 | 是 | 新增域走 minor 并登记 |
| `C-03/SAVE-07` | 7 | `roster` | 名册热列 SoA＋冷页指针（`PersonId/AgentId`、位置、需求、动作、意图、Job 引用、flags、冷档案页表）；owner 05/06/20 | 变长，分页 | 是 | 是 | 冷热分离 |
| `C-03/SAVE-08` | 8 | `kin_edges` | 亲属/关系边（父母、配偶、子女、关系边表）；owner 06/22 | 变长 | 是 | 是 | 旧"social"归此 |
| `C-03/SAVE-09` | 9 | `custody_reservations` | 容器（`custody` 全量 `Item` 与 `Location`）＋预留额度表（原段 10 并入；`Reservation`、`ops` 按段 11）；owner 07 | 变长 | 是 | 是 | 配往返测试 |
| `C-03/SAVE-10` | 10 | `chunks_state` | 每 `Chunk` 的模拟模式（`Loaded/Settled/Periphery/Background` 或 `Active/Integrated`）、`last_tick`、`revision`、暖层分配位图、`elem_active`、`elem_backlog`、`elem_backlog_cursor`、`coarse_backlog`、`active`；**不存**可重算的 `dirty` 位图；owner 02/03/13 | 变长（稀疏块表） | 是（模式/`last_tick` 影响积分结果） | 是 | D9/D12-08 积分等价性依赖 |
| `C-03/SAVE-11` | 11 | `jobs_ops` | 工单状态机全字段（`Job/JobStep/phase/pre_reqs`）＋`ops` 窗口（`custody.ops`：在途 `op` 区间＋最近 `W=4096` 条已结算 `Receipt`，硬顶 65536，按 `op` 升序）；owner 07 | 变长 | 是 | 是 | BL-C-23 段 26 作废，`ops` 归本段 |
| `C-03/SAVE-12` | 12 | `beliefs` | `BeliefStore` 分页（个人所知）；owner 05/09 | 变长，冷段 | 是 | 是 | 观察者投影 |
| `C-03/SAVE-13` | 13 | `outbox` | 待送消息（`deliver_at` 等）；owner 05/08 | 变长 | 是 | 是 | 进行中状态必入档 |
| `C-03/SAVE-14` | 14 | `facts` | `Fact` 分页（按 `EventId` 升序）、事件账本、编年史索引（只存事实/索引；`Narrative` 文本不在此）；owner 12/22 | 变长，冷段 | 是（`Fact`/事件事实） | 是 | 事实与叙事分离 |
| `C-03/SAVE-15` | 15 | `transport` | 路线、船只、在途 `Transfer`、商队；owner 08/09 | 变长 | 是 | 是 | 商队/贸易在途 |
| `C-03/SAVE-16` | 16 | `world_state` | 子区：**16A** 政权（`Realm/Treaty/Motion/Army/Battle/归档`）；**16B** 聚落与经济（`Settlement/Market/GoodMap/库存`）＋**16B `ecology_state`**（`Ledger`/`corpses`/`meals`/`detritus_pool`，稀疏，入 `world_hash`；R0 v0.3.1 T-03）；**16C** 天气与灾害（`WeatherState/WeatherCell[]/Hazards/Embers/ScheduledOp/PowerState`）；**16D** 信仰与神话（`FaithState/Modifiers/Relics/Ruins/DoomRun`）；**16E** 可选世界规则；owner 08/21/12 | 变长，分区 | 是 | 是 | 天气/灾害/信仰必须能从 16C/16D 独立恢复 |
| `C-03/SAVE-17` | 17 | `mods` | 已启用 Mod pin（`ModId/version/content_hash/enabled`）、加载拓扑序、依赖图、**SystemId 分配表（0x8000–0xFFFF）**；未知/禁用 Mod 的 pin 保留；owner 23 | 变长 | 否（由段 4 `content_hash` 单独门禁；模拟相关状态在段 20 登记槽入哈希） | 是 | 取代旧"段 12 mods" |
| `C-03/SAVE-18` | 18 | `terrain` | 子区：**18A** 热层 `ChunkHot` 16 KiB/块（分块按字节平面 RLE/压缩）；**18B** 暖层 `EcoDynamic`/`TerritoryChunk`（稀疏）＋`Burns` 稀疏（`C-01/W-04`）；**18C** 元素层 `ElemChunk` 稀疏（独立分区；R0 v0.3.2 三子块 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec`＋`HeatSources` 入 `world_hash`）；**18D** `gen_version`、`gen_t`、`edit_log`（撤销页/编辑账本）、`warm_alloc`、**`resources`**（`OreVein` 侧表，入 `world_hash`）、**`gen_meta`**（`WorldHeader` 生成参数，入 `data_hash`）；owner 03/04/12/19 | 变长，分块压缩 | 是（18A/18B/18C 已分配部分＋`edit_log` 事实＋`resources`） | 是 | 1024² 热层 16 MiB 超 8 MiB 上限，压缩是必选前提（GAP-P13） |
| `C-03/SAVE-19` | 19 | `patches` | 已应用内容 patch 的来源/顺序/操作摘要/校验（`source_mod, patch_id, target_id, op_kind, content_hash`）；未知 patch 保留；不替代段 4 的最终 `content_hash`；owner 23 | 变长 | 否（最终数据由段 4 覆盖） | 是 | 取代旧"段 13 patches" |
| `C-03/SAVE-20` | 20 | `mod_data` | `BTreeMap<ModId, ModData{schema_version:u32, state:BTreeMap<String, Vec<u8>>}>`；未知命名空间原样保留；owner 23 | 变长，分页 | 仅登记为"影响模拟"的键经注册槽进哈希；展示类不进 | 是 | `schema_version`＝旧文 `save_schema`；未知命名空间保留 |
| `C-03/SAVE-21` | 21 | `narrative_log` | `Vec<NarrativeRecord{id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source}>`（严格等于 R0 SAVE-21）＋侧车 `briefs`/`meta`（24 章 `NarrativeLog`，待 R0 v0.4 登记，不进 `world_hash`、进 `file_hash`）；owner 24 | 变长，冷段 | **否**（进整档校验，防读档后评语翻变） | 是 | 不进 `world_hash`；另算 `narrative_hash` |
| `C-03/SAVE-22` | 22 | `external_inputs` | 回放所需外部输入索引与内容：`{seq, tick, kind: Llm/Manual/Patch, prompt_hash, body}`；大体积可外置，段内保留 key 索引与路径校验；owner 24/14 | 变长，冷段 | 否 | 是 | `--llm-replay strict` |
| `C-03/SAVE-FOOTER` | 尾 | `file_hash` | `blake3` 覆盖段 0–22（按文件顺序，含 TOC/段头/段体，不含 footer 自身）与文件长度；原段 19 校验迁此 | 固定尾 | 否 | 自身 | 取代旧"段 19 全文 blake3"与"checksums 段" |

**table 约束（〔R0:C-03/SAVE §3.4〕）**：① 段序即写入序；TOC `offset/raw_len/section_hash` 必须与段体一致；② 读档校验：magic→版本→TOC 范围/重叠→逐段 hash→`file_hash`→`rule_hash`/`content_hash` 比对→段内校验→重建派生；③ 旧档无 20–22 视为空并记 `Assumption::MissingField`；旧档（草案 12 编号）必须经迁移器重编号，不能按新表直接读；④ `mod_data`/`narrative_log`/`external_inputs` 不混入 `world_hash`，但全部进入 `file_hash`（整档校验）；⑤ 元素层必须能从段 18C 独立恢复，天气/灾害/信仰必须能从段 16C/16D 独立恢复；⑥ 段内容 owner 变更不改变段号；新增段只能从预留/新 major 迁移，不得挤占 0–22 语义。

**段大小预算（`[设计]`/`[推算]`）**：1024² 热层 16 B/格＝16 MiB 原量（A-01）；分块 RLE + zstd 目标把默认档全包压到 ≤ 8 MiB（〔R0:C-04/MEM-06〕〔R0:C-04/GATE-11〕，压缩体积/耗时 `[待实测 GAP-P13]`）。10 万实体 SoA 14 列 × 56 B＝5.34 MiB，手写列式编码 1.22 ms/解码 1.38 ms【原型实测·开发机，`EV-P14`】；按 56 B/行，8 MiB 约可容纳 14 万同规模实体 `[推算]`；默认档（2,000 具名 + 20,000 统计群体（单位），行更轻）宽裕，压力档才用 20 万抽象人口（须靠冷热分离/分页/压缩）。百年事件账本估算：热段近 2 年约 24 万条约 8 MB、温段 20 年约 25–40 MB、冷段按年分块 zstd 约 60–120 MB `【报告估算】`，需 `wb_headless bench` 实测。

### 3.4 三分指纹与内容引用

```text
file_hash(p)      = blake3(normalized_line_endings(bytes(p)))
data_hash         = blake3( concat over (mod_id, rel_path) sorted: mod_id || 0 || rel_path || 0 || file_hash(p) )
content_hash      = blake3( data_hash || sorted(schema_version, kind, id, effect-relevant fields canonical bytes) )
rule_hash         = blake3( content_hash || sim_version || sorted(script_module_blake3) || core_constants_hash || sim_table_versions )
generator_fp      = blake3( seed || gen_params || generator_version || options )
```

- R0 段 3/4 分别记 `rule_hash` 与 `data_hash/content_hash`（`content_hash` 含影响模拟的字段值、Mod 最终 overlay、`freq.ron`、`gen_version` 参数；〔R0:C-03/SAVE-03/04〕）。三者职责不同：`content_hash` 变＝内容版本变（握手/存档比较）；`rule_hash` 变＝行为可能变（回放必须同 `rule_hash`）；`generator_fp` 变＝生成结果可能不同（旧档提示且**不静默贴错**，见 `01-ashfolk:src/generation/generation-fingerprint.ts:45-111` 与 `saved-world.ts:335-344` 的 `LandChangedDialog` 思想）。`06-rim-rs` 的 `defs_fingerprint` 只哈希 `defName`（`crates/rimworld_sim/src/sim/save.rs:92-124`）是明确反例：改字段值不会告警。
- 内容引用一律写 `namespace:id`（`base:wolf_grey`、`alice.more_beasts:ice_wolf`）；读档构建 `旧 ID → 新对象` 映射：缺失进哨兵占位 + 告警 + 清单（段 1），UI 显示"内容缺失：N 项"，不崩溃。参考 Mindustry 的 content header 按名重映射（`SaveVersion.java:627-676`）与 DwarfCorp `ChunkFile` 的 3 张 ID→名映射（`ChunkFile.cs:17-97`）。
- 内容改名/删除走**独立 RON 迁移表**（`{old_id → new_id | null | {to, fields}}`），不升结构 `major`（或随 major）；加载期应用并记录（专题 12 S5；`18-cataclysm-dda:src/item_factory.cpp:4674-4835` `MIGRATION` 思想；`14-space-station-14:Resources/migration.yml:1`）。
### 3.5 读档九步、结构校验与失败语义

```rust
pub enum LoadError {
    UnsupportedVersion(u16, u16),            // 更高 major：拒绝并保留原档
    ChecksumMismatch { section: u16, got: [u8; 32], want: [u8; 32] },
    DecodeLimit { section: u16, declared: u64, actual: u64 },
    Invalid(InvalidKind),                    // 十项结构校验的具体变体
    LedgerMismatch(String),                  // 人口/物资/物种守恒
    MigrationFailed { from: u16, to: u16, reason: String },
    ContentMissing { count: u32 },           // 不阻断：哨兵 + 告警 + 清单
    Io(std::io::Error),
}

pub struct Loaded { pub world: World, pub assumed: Vec<Assumption>, pub from: (u16, u16), pub missing: Vec<MissingContent> }

// 校验顺序按 〔R0:C-03/SAVE 约束②〕：magic→版本→TOC 范围/重叠→逐段 hash→file_hash→
// rule_hash/content_hash 比对→段内校验→重建派生；门禁 〔R0:C-04/GATE-05〕。
pub fn load_save(bytes: &[u8], opt: &LoadOptions) -> Result<Loaded, LoadError> {
    // 1) 段 0/1：magic、major 上限、header_toc、TOC 范围/重叠/长度上限（不读正文）
    let hdr = parse_header(bytes)?;
    if hdr.format_major > CURRENT_MAJOR { return Err(LoadError::UnsupportedVersion(hdr.format_major, CURRENT_MAJOR)); }
    check_limits(&hdr, bytes.len())?;
    // 2) 完整性：先验尾 file_hash（整体），再按需段哈希（懒读只验目标段）
    verify_file_hash(bytes, &hdr)?;
    // 3) 逐段解码到临时世界；每段 raw_len 上限 + section_hash；未知段按 unknown_ok 跳过/保留
    let mut w = decode_sections(bytes, &hdr, opt)?;
    // 4) 结构校验十项（长度/范围/解码上界/重复 ID/悬空引用/亲缘环/非法位置/重复保管/人口守恒/未来事件）
    structural_validate(&w)?;
    // 5) 迁移链（仅 major；纯函数；产物是新副本，原档只读）
    let from = (hdr.format_major, hdr.format_minor);
    let mut assumed = Vec::new();
    for v in hdr.format_major..CURRENT_MAJOR {
        w = MIGRATIONS[(v - MIN_SUPPORTED) as usize](w, &mut assumed)?;
    }
    // 6) 内容引用：name 重映射 + 缺失哨兵 + 清单；校验 content_hash 并给"数据已变"标记
    let missing = remap_content_refs(&mut w, &hdr)?;
    // 7) 重建派生：id_to_slot、空间桶、区域图、寻路场、任务候选（固定顺序、幂等）
    rebuild_derived(&mut w)?;
    // 8) 核账：人口/物资/物种/财务守恒；失败 LedgerMismatch
    check_ledgers(&w)?;
    // 9) 调用方 mem::swap 替换当前世界；失败时当前世界与原档不变
    Ok(Loaded { world: w, assumed, from, missing })
}
```

**十项结构校验**（沿用草案 12 并补两个新项）：① 段长与实际字节一致；② 范围（坐标越界、`Tick` 超前、数量为负）；③ 解码上界（RLE `run` 总和＝1024，集合长度 ≤ 声明上限）；④ 重复 ID（同 ID 出现两次）；⑤ 悬空引用（`home`/`job`/`city` 等指向不存在对象）；⑥ 亲缘环（自己是自己的祖先）；⑦ 非法位置（层与地形冲突，如陆上生物在水层）；⑧ 重复保管（同一 `ItemId` 出现在两个 `Location`）；⑨ 人口守恒（各聚落人口之和＝名册活人 `Some` 数）；⑩ 未来事件（`Fact.tick > save.tick`、`outbox.deliver_at <= save.tick`）。新增：⑪ `chunks_state` 与地形/实体一致（活跃块引用的块存在、`last_tick ≤ tick`）；⑫ `mod_data` 每段有 `save_schema` 且大小 ≤ 上限、未知 `ModId` 允许但必须原样保留；`ids` 高水位 ≥ 实际最大 ID。失败**不覆盖当前世界与原档**：解码到临时 `World`，全部通过才 `mem::swap`；失败时把原文件复制到 `saves/quarantine/<world_id>-<tick>-<reason>.wbsv` 并在日志写 `LoadError` 全文（`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:164-242` 的回退链思想）。

**外部/上传存档的安全读取**（`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104`）：路径 `canonicalize` 后做前缀包含判定；先 `stat` 再限量读（默认 ≤ 256 MiB）；检测撕裂读（读前后 size/mtime 比对）；解析离主线程、加载编组回主线程；返回可重试/参数错误的区分。

### 3.6 迁移链、`Assumption` 与旧档金样

```rust
pub enum Assumption {
    MissingField { section: u16, field: &'static str },
    DefaultedLaw(&'static str),
    DerivedFromPopulation(&'static str),
    PresumedBiography(PersonId),
    MissingModData { mod_id: ModId, reason: String },
}
```

| 变化类型 | 版本动作 | 处理 | 测试 |
|---|---|---|---|
| 加字段（可默认） | `minor+1`；旧档读缺省并记 `Assumption::MissingField` | 只允许在 `migrate()` 内显式补默认，**不在反序列化层用 `serde(default)` 偷补** | 旧档金样加载后哈希 |
| 字段改名/语义变 | `major+1` + 纯函数 `migrate_vN_to_vN+1` | 新副本文件带 `-migrated-from-v{major}-{minor}`；原档只读 | 迁移前后语义断言 + 哈希 |
| 内容 ID 改名/拆分 | RON 数据迁移表，不升结构 major（或随 major） | 加载期应用；缺失 → 哨兵 + 清单 | 映射表覆盖测试 |
| 生成器/算法改动 | `generator_fp` 变 | 提示并允许回退内嵌地形基座；不静默贴错 | 指纹不一致弹窗/回退测试 |
| 更高版本存档 | 拒绝 + 可读提示升级，不猜测 | 原档不变；副本进 quarantine | 伪造高版本 → `UnsupportedVersion` |
| 内容缺失（Mod 卸载） | 名称重映射失败 → 哨兵 + 告警 | 存档可打开、清单可查；未知 `mod_data` 保留 | 缺失原型加载不崩、清单可查 |
| Mod 自身数据 | 每 Mod `save_schema` + 其 `migrate` 钩子 | 缺失字段记假定；未知命名空间原样保留 | `MOD-T07` 往返不丢失 |

**旧档金样（fixtures）**：每个历史 `major` 在 `saves/fixtures/vN/*.wbsv` 留一份真实档；`migrate_fixtures` 测试断言 `from` 与 `world_hash` 匹配 `GOLDEN_HASH`；CI 增加"含 `mod_data`/`narrative_log` 的往返"（`research-multiplayer-mod-llm.md` §5.1.3）。`[待裁决]` 是否 P0 就建 v1 夹具与迁移框架：本册建议 P0 只建版本头 + 框架 + 一个 v1 金样（成本 3–4 人日，专题 12 M6），在第一次对外发布前把迁移链与夹具补齐；段号相对草案 12 旧表的迁移细节（旧档→新 0–22 段号重编号器）由 12 章 owner 给出并配金样，迁移失败必须报 `LoadError`，不得静默读错（〔R0:R0-OPEN-06〕、GAP-P19）。

**生成器改动与"种子+差分"边界**：Ashfolk 的 `No per-version save migrations` 是生成器主导型小沙盒的治理选择，不是通用做法（专题 12 D12-01 对 Q29 的核验）；自研地形基础层内嵌 RLE，允许生成器迭代；如未来为超大图启用"种子+差分"选项，必须同时带 `generator_fp` 守卫、内嵌基座回退或玩家知情 UI，禁用静默。`04-songs-of-foss`、`21-sandspiel` 的"存档缺 RNG/风/种子"与 `26-worldengine` 的"版本只写不读"均列为反例。

### 3.7 原子写、备份、自动存档与编码/压缩选型

**原子写协议**（`33-zhulu-rebuild:ZhuluSaveCore.cs:55-158` 正例；`13-widelands` 的 256 MB 磁盘保护思想）：

1. `write save.tmp` → `flush` → `fsync(file)`；
2. 轮转 `.bak.2 ← .bak.1 ← 当前 save.wbsv`（保留 3 代）；
3. `rename(save.tmp → save.wbsv)`；4. `fsync(dir)`；
5. 任一步失败回滚 `.bak.1`；写前检查剩余磁盘（默认 < 256 MB 告警不写半截）；读失败/损坏复制 `quarantine/`，原档不动。

**自动存档**：写成 `tick % (400 * N) == 0` 的定时命令（可在暂停/任意时刻由玩家手动提前触发）；不由 `frame_count` 或"每 60 秒"触发（Widelands `game.cc:878-881` 的 fps 依赖是反例）；100× 倍速下按 tick 触发而非墙钟触发；存档期间世界可继续（快照在帧边界编码到 `Vec<u8>`，默认在模拟线程 1–2 ms 内完成，超 5 ms 再评估后台双缓冲 `[待实测]`）。

**工具链与构建环境**按 `〔R0:C-03/ENV-01〕`：Rust 1.100.1、edition 2024、`#![forbid(unsafe_code)]`、`bincode` 与 `rand` 不进内核、核心 crate `overflow-checks=true`、`-C target-cpu=native` 禁用。

**编码与压缩选型**（`ext-research-sim-foundations.md` §7；`EV-P14`）：

| 用途 | 选型 | 理由/版本 | 禁止/注意 |
|---|---|---|---|
| 内容数据（人写） | `ron 0.12.3` + `serde 1.0.230` + `deny_unknown_fields` | 与 Rust 一对一、枚举变体、注释 | 不采用 YAML（解析歧义）；TOML/JSON 仅作导出 |
| 热段（实体/工单/事件列） | 手写 `put_u16_le/put_u32_le` 列式（推荐）或 `postcard 1.2.0`（结构化冷段） | 手写可控字节布局与解码上界；postcard 紧凑且有 wire spec | **禁用 `bincode`**（3.0.0 为墓碑版；1.3.3 仅原型对照，不进 `wb_save`）；`postcard::from_bytes` 需自检 `consumed == len` |
| 压缩 | `zstd 0.14.5`（归档/冷段，level 1–3）；`lz4_flex 0.14.2`（自动存档/热段/网络差量，纯 Rust） | 存档体积/速度可调；wasm 交叉编译时用 `lz4_flex` | zstd 默认 feature 编译 C 库 `zstd-sys`，Windows 需 C 编译器；热段不压缩（RLE 足够） |
| 哈希 | `blake3 1.8.9`（`world_hash`/文件名/段哈希/`file_hash`）；调试快速校验可 `xxh3`/CRC32 | 密码学输出跨实现一致，不依赖 `libm` | **禁 FNV-1a 逐字节校验**（5.34 MiB 花 5.52 ms，占含校验编码 80%，`EV-P14`）；`foldhash/ahash` 不得用于持久哈希；`DefaultHasher` 不可作稳定指纹（`34-worldbox-multiplayer` `string.GetHashCode()` 反例） |
| 内存/元数据 | `meta` 用 JSON；`bincode`/`rmp-serde`/`rkyv`/`savefile` 不默认引入 | `rkyv` 仅当读档 >500 ms 才评估冷段零拷贝；`savefile` 把版本控制交给宏，与 TOC/迁移链冲突 | 不在同段混用两种编码而不在 TOC `codec` 标明 |
| 版本化 | 段 1 `format_major/minor`（〔R0:C-03/SAVE-01〕）+ TOC 每段 `version` + 每 Mod `ModData.schema_version`（〔R0:C-03/SAVE-20〕） | `minor` 追加；`major` 走迁移链；全档校验用 footer `file_hash`（〔R0:C-03/SAVE-FOOTER〕） | 禁止"整段重新设计 + 兼容 if 链"长期堆积（Mindustry `legacy`、CDDA 大量版本分支） |

### 3.8 增量/脏快照存档（P2 可选，必须带全量基线）

```rust
pub fn save_incremental(w: &World, prev: &Manifest, dirty: &DirtySet) -> SavePlan {
    if prev.world_id != w.world_id || prev.rules != rule_hash(w)
        || prev.content != content_hash(w) || prev.gen_fp != generator_fp(w)
        || w.tick < prev.tick || prev.seq != w.applied_seq { return SavePlan::Full; }
    let mut plan = SavePlan::Delta { base_tick: prev.tick, base_seq: prev.seq };
    for ch in dirty.terrain_chunks() { plan.push(Section::TerrainChunk { idx: ch.idx, rle: w.chunk_rle(ch) }); }
    for id in dirty.entities()        { plan.push(EntityUpsert { id, row: w.row(id) }); }
    for id in dirty.removed_ids()     { plan.push(EntityRemove { id }); }
    for ev in w.events_since(prev.tick) { plan.push(EventAppend { ev }); }
    plan.push(Clock { tick: w.tick, seq: w.next_seq }).push(WorldHash(world_hash(w)));
    plan
}
```

- 变更追踪：地形按 32×32 块脏位图；实体按写入入口置脏集（稳定 ID）；事件按 `event_id > prev.event_id`。
- 基准校验：`world_id/seq/tick/rules/content/generator` 全等才允许增量；缺一期即退回全量；每 N 次自动保存强制全量基线（滚动全量）；补丁合并必须以 `Replace` 语义覆盖，不得 `IgnoreAndPopulate`（会重置缺省字段/列表翻倍，`34-worldbox-multiplayer` 反例）。
- **默认 P0 全量；P2 仅在 profile 证明全量保存超预算后启用**。若全量 RLE+zstd 已满足 ≤8 MiB 与 ≤150 ms 预算，增量可不做（重访信号）。

---

## 4. 回放：NWRP v1、StateHash 与失步取证

### 4.1 回放等式与录制范围

```text
Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog
展示附带：NarrativeLog（不参与重算）、初始快照（WBSV）、可选的 build_hash / 平台 / 关键帧快照
```

- **录什么**：所有外部输入统一为 `Command`（神力 `PowerOp`、笔刷/地形编辑、建筑计划、暂停/倍速、读档/换世界、Mod/脚本经裁决的 `Command`、LLM 裁决后的 `NarrativeCmd`）；LLM 原始提案与手动补丁录为 `ExternalInput`（顺序键与 `Command` 同一 `seq` 命名空间）；AI/天气等由种子派生，不入日志；**禁止**把"每帧实际跑了几 tick"（来自墙钟）写入日志作为状态输入。
- **不录什么**：派生数据、UI/镜头移动、叙事文本正文（随包携带但不重算）。热重载在回放中视为外部输入或禁用（`data_hash` 固定）；若在录制对局中发生热重载，记 `ExternalInput{kind: Patch}` 或终止后续 `SafeFields` 之外的更改（段 22 的 `kind` 只取 R0 冻结的 `Llm/Manual/Patch`，〔R0:C-03/SAVE-22〕）。
- **叙事与哈希分离**：`NarrativeRecord` 由种子化判定触发（`hash01(world_seed, SystemId::NARRATIVE, fact.id, fact.tick) < p`；〔R0:C-02/SYS-0084〕），"是否生成"确定、"生成什么"来自 LLM；LLM 文本进段 21 `narrative_log` 与回放包，不进 `world_hash`（〔R0:C-03/SAVE-21〕；专题 17 P10/K17-6；`README` 原则：世界 RNG 永不取自 LLM）。

### 4.2 NWRP v1 文件格式

```text
ReplayHeader（不压缩，定长 + 变长尾）:
  magic[4]="NWRP" | ver:u16=1 | flags:u16 (bit0: 初始快照 zstd; bit1: 外部录制内嵌; bit2: 含关键帧)
  build_hash:[32]      // 编译器/目标三元组/特性开关；不同构建拒绝或警告
  content_hash:[32] | rule_hash:[32] | generator_fp:[32]
  tick_hz:u16=10 | dt_ms:u16=100 | ticks_per_year:u16=400
  seed:u64 | start_tick:u64
  initial_snapshot_len:u32 | initial_snapshot[zstd WBSV]   // tick 0 或中途续录
  header_hash:[32]

Records（每条：len:u32 + payload；按 (tick, seq) 升序）:
  tick:u64 | seq:u32 | kind:u8 | payload
  kind=1 Cmd          : CommandKind(bincode/自描述) + 参数；seq <= last_seq 丢弃（去重）
  kind=2 StateHash    : [32] world_hash + [PartsHash 可选]
  kind=3 Speed        : u8（仅墙钟节奏，不改变状态）
  kind=4 Pause/Resume : u8
  kind=5 ExternalInput: { kind: Llm|Manual|Patch, prompt_hash:[32], body_canonical, parsed_hash? }  // 〔R0:C-03/SAVE-22〕
  kind=6 End          : u64 end_tick + [32] final_world_hash + [32] narrative_hash
```

```rust
pub fn verify_replay(r: &ReplayFile, strict: bool) -> Result<VerifyReport, Diverge> {
    let mut sim = load_embedded_snapshot(&r.header)?;            // 同一 wb_save 管线
    sim.assert_rules(&r.header, strict)?;                         // build/content/rule/gen 不符→警告或拒绝
    let mut ext = ExternalInputCursor::new(&r.records);           // 按 seq 提供录制
    for rec in &r.records {
        while sim.tick < rec.tick { sim.step(); }                 // 恰好推进到命令归属 tick
        match rec.kind {
            Cmd => sim.apply_command(rec.cmd.clone())?,           // 经 Phase::Command；seq 去重
            ExternalInput => sim.apply_external_input(ext.next()?)?,
            StateHash => if world_hash(&sim.world) != rec.hash {
                let d = first_diverge(&sim, rec.tick);           // part → 稳定 ID 二分首行
                dump_desync(&sim, &r.header, d, rec.tick)?;       // desync-*.zip
                return Err(d);
            },
            Speed => sim.wall_speed = rec.speed,
            Pause => sim.paused = rec.paused,
            End => { assert_eq!(world_hash(&sim.world), rec.final_hash); return Ok(VerifyReport::from(&sim)); }
        }
    }
    Err(Diverge::Truncated)
}
```

| 字段 | 为什么必须有 | 来源证据 |
|---|---|---|
| `build_hash` / 平台 | 跨构建/跨平台回放会分叉；先告警/拒绝 | Alice 自研数学；Ashfolk 仅同 V8；`17-project-alice:tests/determinism_tests.cpp:77-91` |
| `initial_snapshot` | 回放从同一初始档重放，消除启动差异；中途续录可只带快照 | `13-widelands:src/logic/replay.cc:201-268`（先存再重载） |
| `tick + seq + kind` | 命令按 tick 归属、seq 去重、类型可扩展 | 草案 12 §5；`17-project-alice:src/gamestate/commands.cpp:6120-6165` |
| 周期 `StateHash` | `StateHash{tick, world_hash, parts: PartsHash}`（〔R0:C-03/TYPE-17〕）；校验与首分歧定位，也用于联机失步 | `13-widelands:src/logic/game.cc:147-182`；Alice 双实例 |
| `ExternalInput` | LLM/手动补丁作为外部输入重放，而非重新调用；`kind ∈ {Llm, Manual, Patch}`，大体积可外置、段内保留 key 索引 | 〔R0:C-03/SAVE-22〕；专题 17 P6；MM §4.5；`33-zhulu-rebuild:LlmCommentStore.cs:24-46` |
| 关键帧（Should） | 拖动/快进用每 N tick 快照 | `20-powder-toy` `Snapshot`；`13-widelands` 每 200 ms 同步 |
| 拒绝策略 | 版本/构建/内容不符时明确失败，不假装成功 | Mindustry `Unknown revision` 抛错；草案 12 §10 |

**CLI（可直接用于 CI）**：

```sh
wb_headless replay --verify game.nwrp --hash-every 50
wb_headless replay --seed 3271 --ticks 2000 --inputs external.jsonl --recordings rec/ --compare-threads 1,8
wb_headless replay --seed 3271 --ticks 2000 --llm-record rec/ --llm-replay strict
wb_headless save verify save.wbsv --json | wb_headless save dump save.wbsv --json
wb_headless save diff a.wbsv b.wbsv        # 首个不同段/字段
wb_headless mod lint mods/ --strict         # 校验 + 未读字段审计 + 引用可达
wb_headless net-loopback --peers 2 --seed 3271 --ticks 10000 --script mp_t01.txt
```

### 4.3 失步取证包与首分歧定位

失步/回放失败时自动生成 `desync-<world_id>-<tick>.zip`（或 `.wbd` 证据包，对齐 Widelands `.wse` 与 Alice `OOS_TEST.log`）：`diverge.json`（tick/phase/entity/字段/两侧哈希/构建与内容哈希）、`a.state`/`b.state`（`wb_save` 全量档或差异）、`commands.bin`（最近窗口命令）、`hash_reports.jsonl`、`sync_ring.jsonl`（最近 32/64 条同步事件与 `PartsHash`）、`perf`（可选）。`first_diff` 先按 `PartsHash` 指出哪一栏，再对该栏按稳定 ID 升序二分首行（O(log n) 次行哈希）。失步处置默认只重同步失步端并落证据包；全房暂停仅调试开关（专题 14 K3；`net.pause_on_desync=false`）。联机相关参数（`D=2` tick、`H=50` tick＝`StateHash` 间隔、`snapshot_chunk_bytes=49152`、`≤2 块/tick`、`buffer=50000`、`timeout=120s`、`max_snapshot_bytes` 分档 2/8/32/64 MiB（`C-03/NET-01`；不再使用 512 MiB 总上限）、`epoch: u64`）由 `wb_net` 持有，本册只固定其与存档/回放共享的契约：**快照＝`wb_save` 全量存档字节**；`epoch` 必须 `u64` 并持久化（`34-worldbox-multiplayer` 用 `byte` 且主机继承不迁移的缺口列为禁止照抄）。

### 4.4 回放/存档/联机测试矩阵（提交级摘要）

对应 R0 门禁：`〔R0:C-04/GATE-05〕`（存档往返）、`〔R0:C-04/GATE-15〕`（确定性回放 D9–D11）、`〔R0:C-04/GATE-03〕`（L1）。

| 编号 | 断言 | 方法 |
|---|---|---|
| SAVE-T01 | 当前版本 save→load→save 字节/哈希相等 | `roundtrip_current` |
| SAVE-T02 | 中途存档续跑等价（含在途工单/定时器/战斗/Mod 数据/叙事） | 双实例：连续跑 vs 中存读续跑，同 tick `world_hash` 与 `narrative_hash` 相等 |
| SAVE-T03 | 每个历史 `major` 金样加载成功且迁移后哈希＝固定值 | `migrate_fixtures` |
| SAVE-T04 | 篡改任一段/截断/高版本/超长 `raw_len` 均被拒绝且原世界不变 | 损坏注入 |
| SAVE-T05 | 旧档缺新字段只记 `Assumption`，不静默补默认 | 删字段 fixture |
| SAVE-T06 | 内容缺失/改名：哨兵 + 清单 + 不崩；`mod_data` 未知命名空间往返保留 | 删 Mod 加载 |
| SAVE-T07 | 原子写：模拟写中崩溃不损坏 `.bak.1`；磁盘不足拒写并告警 | 故障注入 |
| REPLAY-T01 | 录 2000 tick 回放逐检查点哈希一致；`--compare-threads 1,8` 一致 | `replay --verify` |
| REPLAY-T02 | 改写一条命令/删一条 ExternalInput → 命中 `first_diverge` 并落 desync 包 | 负向测试 |
| REPLAY-T03 | `--llm-replay strict`：miss 即失败；录制命中时 `world_hash`+`NarrativeLog` 哈希一致 | 专题 17 D9' |
| REPLAY-T04 | 不同 `content_hash/rule_hash` 回放被拒绝/警告 | D10' |

---

## 5. 数据驱动内容体系：RON 原型库、继承、Patch、校验与规则 DSL

### 5.1 总原则：数据定义与行为执行分离，热点不进脚本 VM

**结论**：内容（物种/群系/物品/建筑/科技/神力/事件/规则/UI 文案）用声明式数据写；规则用闭集动作/条件 DSL 表达并在加载期编译为强类型动作；只有低频、确需任意逻辑的扩展才考虑沙箱脚本，且必须计费。自研首版主路线：**RON 强类型原型库 + 显式 Patch + 加载期强校验 + 未读字段审计 + 三分哈希**；不把 Lua、运行时 C#、Harmony、私有成员反射作为首选。

**代表项目证据**：`18-cataclysm-dda` 的 `generic_factory<T>` 统一工厂 + `copy-from` 延迟重试 + `report_unvisited` 未读字段审计（`src/generic_factory.h:245-286`、`src/flexbuffer_json.cpp:249-288`、`src/init.cpp:955-960`），是"统一注册表 + 延迟继承 + 最终校验"的教科书；`14-space-station-14` 用 YAML 多父继承 + partial 覆盖支撑 11,537 个实体原型并由 `Content.YAMLLinter` 起真实实例全量校验（`Content.YAMLLinter/Program.cs:81-108`、`RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157`）；`13-widelands` 的 `register.lua` 只登记名字、`init.lua` 按需执行，生产程序用 `consume=/produce=/callworker=/return=` 声明并由 C++ `ProductionProgram` 解释，热点不进 Lua VM（`src/logic/map_objects/description_manager.cc:74-100`、`tribes/production_program.cc:1231-1410`）；`07-keeperrl` 的 `PrettyArchive` 用同一 `serialize()` 服务文本配置与二进制存档并用 `KeyVerifier` 校验跨表引用（`pretty_archive.cpp:130-160`、`content_factory.cpp:329-360`）；`12-mindustry` 的 revision JSON 让"字段表即版本"（`annotations/.../EntityIO.java:47-123`）。

**I-03（内容 API 体系）主进程裁决：分阶段 B adopted**（〔R0:§3.1.1〕、〔R0:R0-DEC-04〕）：P0＝Rust 类型 SSOT＋RON＋`ContentDiagnostic`＋未读字段审计＋稳定内容 ID＋`schema_version`＋`content_hash` 分层＋闭集 Patch＋加载阶段 0–5；P1＝生成派生物/JSON Schema/文档/Mod overlay 校验＋`mod_data`（段 20）＋H01–H19；P2＝lint/单向 CSV/AST 迁移链/`SafeFields` 离线原型；P3＝可视化编辑器后置；**不新建 `wb_content`，`wb_data` 名称冻结**；C rejected；D 仅吸收 LDtk/Tiled/Aseprite/JSON Schema 编辑体验；不实现脚本层。

反面：`10-project-porcupine` 的 `PrototypeMap.LoadPrototype` 捕获异常后仍 `Set(prototype)`（`Assets/Scripts/Models/Prototypes/PrototypeMap.cs:176-190`）；`02-gaia-maker` 的 RON 冗余项被 serde 静默忽略；`06-rim-rs` 的 `DefId` 序列化为表下标（反例）。

**格式选型**（`research-content-creature-rules.md` §2.3；专题 13 决策矩阵）：

| 格式 | 定位 | 理由 | 禁止/注意 |
|---|---|---|---|
| **RON** `.ron` | 主格式（手写、可 diff、可审核） | 与 `serde` 一对一、支持枚举变体 `Effect::Heal{..}`、注释、`deny_unknown_fields` 抓拼写错误 | 非 Rust 工具链解析成本高（用 JSON 导出桥接） |
| TOML | 图鉴/设计师参数表导出 | 扁平配置友好 | 嵌套枚举变体别扭；不作为运行时主格式 |
| JSON | 编译产物/导出：Web 图鉴、Mod 编辑器、LLM/工具消费 | 工具链最广 | 不手写；不承载运行时权威 |
| YAML | **不采用**（只借鉴 SS14 的继承/partial 思想） | 解析歧义（缩进/布尔）、无 schema 直连 | 需要 YAML 作者时走 JSON 中转 |
| 文本 DSL + 二进制同构 | 借鉴 KeeperRL 思想：同一 `CreatureDef` 既是内容定义也是存档内"实体快照基础" | 零漂移；扩展需改 Rust 结构体 | 不手写文本 archive 解析器（用 serde） |

**单一 schema → 代码生成**（专题 13 C4；`36-df-structures` 的 IDL 思想在自研的轻量落法）：用过程宏 `#[derive(Def)]` 同时产出 `serde` 反序列化、字段元数据（`DefSchema`）、校验器钩子、编辑器/LLM 工具 JSON Schema、文档表；可选 `build.rs` 导出 `content.schema.json`；`since`/`original-name` 作为字段迁移注释放进宏属性。不必抄 Perl/XSLT；先覆盖 2–3 类核心 Def 再推广（`36-df-structures:StructFields.pm:667-690`、`12-mindustry:EntityIO.java:47-80`、`17-project-alice` DataContainer schema 54 对象/78 关系 DDL 的"一处定义、多处生成"思想）。

### 5.2 原型库数据模型与阶段 0–5 加载管线

**DefId 与命名空间**：`DefId = (mod_id, local_id)`，全局唯一键 `"<mod_id>:<local_id>"`（官方内容 `base:*`；Mod 强制 `mod_id` 前缀，形如 `alice.more_beasts:ice_wolf`，沿用 NML 的"作者.名字"约定）。实例、存档、UI、缓存**只保存 `AssetId`（稳定 ID），不保存 `&Asset` 引用**——Porcupine 的 `ActorAsset` 被实例直引导致热替换后旧对象不更新是反例（专题 13 C10；`w06-modloader-wiki:Mod进阶教程8-模组重载.md:21`）。

**数据模型（Rust 骨架）**：

```rust
pub struct RawDef { pub kind: DefKind, pub id: String /* "mod:local" */, pub file: FileId,
                    pub line: u32, pub abstract_: bool, pub inherit: Vec<String>,
                    pub attrs: ron::Value, pub src: DefSource }
pub struct DefEntry { pub raw: RawDef, pub resolved: Option<ResolvedDef>,
                      pub provenance: Vec<Prov>, pub tags: SmallVec<[TagId; 4]> }
pub struct Prov { pub field_path: FieldPath, pub source: ProvSource } // Inherit(parent) | Patch(mod_id,file,index)
pub struct DataPack { pub registry: BTreeMap<DefId, DefEntry>, pub tag_index: TagIndex,
                      pub data_hash: [u8; 32], pub content_hash: [u8; 32], pub revision: u64 }
```

**阶段 0–5 加载管线**（专题 13 P1 + `research-content-creature-rules.md` §2.6 的 8 步合一）：

```text
fn load_content(base_dir, mods_enabled /* 已按拓扑序 */, lax: bool) -> Result<DataPack, Vec<LoadError>>:
  # stage 0 Register：只登记 id/类型/源路径；不解析交叉引用
  for src in [base_dir] + mods_enabled:
    for file in walk_bfs(src):                 # BFS，同层字典序；根先于子目录（18 的目录序）
      doc = parse_ron(file)                    # 错误带 file:line:col
      for def in doc.defs:
        key = def.id                           # 必须含 mod 前缀；无前缀按 base 处理并报 warning
        if key in registry: error(DuplicateId, key, registry[key].src, file)
        registry[key] = DefEntry{ raw: def, resolved: None, ... }
  # stage 1 Load：解析 inherit；未知基进 deferred（最多 MAX_DEFER_ROUNDS 轮）
  deferred = queue(defs where raw.inherit 非空)
  for round in 0..MAX_DEFER_ROUNDS:            # 18：整轮无进展即判环/缺基
    progressed = false
    for item in deferred.copy():
      match resolve_parents(item, registry):
        Ok(parents) => { item.resolved = merge_inherit(item, parents); deferred.remove(item); progressed = true }
        Err(Cycle)  => error(InheritCycle, item.chain)          # DFS 三色
        Err(Missing) => continue                                 # 留待下一轮
    if !progressed: for item in deferred: error(CircularOrMissing, item.id); break
  # 展开 variants / stages（按 patch 编译成扁平派生条目，保留 source 指针）
  expand_variants_stages(&mut registry)
  # stage 2 Patch：按 Mod 拓扑序（Kahn，同层 mod_id 字典序）应用 patches/*.ron
  for mod in topo_sorted(mods_enabled):
    for patch in sort_by_path(mod.patches): apply_patch(&mut registry, patch, &mut provenance)
  # stage 3 Interactions：最后应用对"他人内容"的交互补丁（18 的 mod_interactions 思想）
  for mod in topo_sorted(mods_enabled):
    for patch in sort_by_path(mod.interactions): apply_patch(&mut registry, patch, &mut provenance)
  # stage 4 Finalize：校验 + 未读字段审计；错误聚合，不 fail-fast 丢弃其他
  errors += validate(&registry)                  # 见 §5.4 校验清单
  if !lax && !errors.is_empty(): return Err(errors)
  # stage 5 Hash/Publish：按稳定键排序求和；冻结为不可变 Arc
  data_hash    = blake3(sorted (mod_id, rel_path, file_hash))
  content_hash = blake3(data_hash || sorted def effect-fields canonical bytes)
  return Ok(DataPack::freeze(registry, data_hash, content_hash))   # 不可变 Arc
```

**复杂度与性能注意**：登记 O(文件数 + 定义数)；继承解析最坏 O(轮数 × 延迟数)，建议 `MAX_DEFER_ROUNDS ≥ 8` 或"无进展即停"；补丁 O(补丁数 × 字段数)；哈希 O(总字节)。`18-cataclysm-dda` 的 `string_id` 内联缓存版本在每次 `insert` 时失效，加载期最坏近似 O(n²)（`REPORT.md:525-536`），自研把 `find` 缓存放到 `freeze()` 之后再建（`IndexMap`/`FxHashMap`，仅用于查表、不用于迭代裁决）。热重载的 `content_hash` 变化使全部派生缓存按 `DataRevision` 失效。

### 5.3 继承与 Patch 语义（必须写死并测试）

**继承语义（本册裁决，供主进程确认，见 §11 O-06-2）**：

- 单父默认；多父必须显式声明顺序，采用 **首父优先（first-parent-wins）**（与 SS14 规范一致：`15-ss14-docs:.../yaml-inheritance-guide.md:116-293`）；字段冲突时给出最终来源；需要覆盖时用显式 `override: ["field"]` 列表或派生后再 Patch。
- **列表字段整体替换**，不自动合并（SS14 语义；`06-rim-rs` 的 `merge_into` 则规定 `Inherit="False"` 替换、`<li>` 追加、同名节点递归合并，属另一套；自研只取一套并测全矩阵）。
- `abstract: true` 的原型不可实例化（SS14 `Abstract` 思想）；`abstract` 在 `finalize` 后清空（CDDA 的 abstracts 处理）。
- 继承来源缺失进 `deferred` 延迟重试；继承环在 `finalize` 前报错并带环路径。
- 设计意图：给 Mod 作者一个"只写差异"的机制，同时让"字段最终来自哪里"可查询（`provenance` 写进编辑器提示与 CLI `mod explain <def> <field>`）。

**Patch 闭集操作**（专题 13 P4；`research-multiplayer-mod-llm.md` §3.2.3；R0 `wb_data` I-03 P0 把闭集 Patch 概括为 append/override/remove 三类（〔R0:C-03/CRATE-03〕），本表 `Replace`≈override、`Append/Prepend/Merge/Relative` 属 append+数值修正、`Remove/RemoveList`＝remove）：

| 操作 | 语义 | RON 示例（伪代码） | 备注 |
|---|---|---|---|
| `inherit` | 复制基原型字段（多父显式顺序） | `Species(id:"mod:ice_wolf", inherit:["base:wolf_grey"])` | 解析失败进 deferred；环检测 |
| `Replace` | 整字段替换（含数组整体替换） | `Patch(target:"base:wolf_grey", op:Replace, path:"diet", value:[...])` | 禁止跨类型（整数→数组报错，除非 `convert`） |
| `Merge` | 结构字段递归合并（同名字段后者胜） | `Patch(..., op:Merge, fields:{moves:{walk:1.6}})` | 字段必须已存在于目标 schema |
| `Append`/`Prepend` | 数组尾/头追加（按 `id` 或全等去重） | `op:Append, path:"diet", value:[Prey("boar")]` | 防"列表翻倍"（WBMP `PatchSettings` 陷阱） |
| `Remove` | 删除数组元素/清空字段；`RemoveList` 清整表 | `op:Remove, path:"relations", match:{kind:"FearIfArmed"}` | 删不存在项 → warning 不报错 |
| `Relative` | 数值相对修改，固定顺序 `(base + Σadd) × Πmul` | `op:Relative, fields:{moves:{walk:(mul:1.2)}}` | 缺省 `Mult` 必须为 1（Zhulu 曾因 `default(Agg).Mult==0` 整通道恒 0）；与 `33-zhulu-rebuild:Scripts/Gameplay/ModifierPipeline.cs:48-70` 同构 |
| `When` | 条件补丁（仅当某 Mod 存在/标签成立） | `Patch(..., when: HasMod("bob.seasons"), op:Merge, ...)` | 条件在加载期求值并进 `data_hash` |
| `New` | 新增顶级定义 | `Species(id:"alice.more_beasts:ice_wolf", ...)` | ID 强制命名空间 |

- **应用顺序（确定）**：Mod 外层按依赖拓扑序（Kahn 分层，同层 `mod_id` 字典序）→ 文件按相对路径字典序 → 文件内 `PatchList([...])` 声明序；每个字段记录 `final_source = (mod_id, patch_file, patch_index, op)`，CLI `mod explain` 可查，编辑器高亮"由 Mod X 覆盖"。`Style`/`privilege`：官方内容只读，Mod 只能通过 Patch 改；Mod 之间的覆盖顺序由依赖图与 `load_after` 决定。
- **测试矩阵**：列表替换/追加、多父冲突、`abstract` 实例化报错、`When` 求值、`Relative` 缺省乘数、删除不存在项 warning、字段来源追踪、`interactions` 晚于 `patches` 生效（对应 `MOD-T01`…`MOD-T04`、`MOD-T10`）。

### 5.4 规则 DSL（闭集 ActionSpec）与 I-01 脚本层裁决

**RuleDef 五元组 + 元数据**（`research-content-creature-rules.md` §3.1）：

```rust
pub struct RuleDef {
    pub id: RuleId,            // 全局唯一；Fact/账本写 rule_id 以便"可解释"
    pub on: Trigger,           // Event(..) | Tick(every) | Enter(..) | Contact | Death | Timer(..) | Zone(..)
    pub when: Condition,       // 闭集变体：All/Any/Not/Tag/Hunger/HealthPct/InBiome/Dist/CanReach/HasEffect/Chance/...
    pub then: Vec<Effect>,     // 闭集变体：Damage/Heal/Kill/ApplyEffect/AddTrait/SetIntent/MoveTo/Spawn/Transform/Chain/Choose/If/ForEach/Once/...
    pub priority: i32,         // 同事件多规则命中：大者先；同优先级按 (rule_id, subject_id, target_id) 升序
    pub weight: u16,           // Q12：0=禁用，4096=1.0；越界由 lint 报错
    pub cooldown: u16,         // 同 (rule, subject[, target]) 冷却 tick
    pub tags: Vec<TagId>,      // 来源/类别/可被模组覆盖
    pub source: RuleSource,    // Handwritten | Derived{template} | Variant{def}
}
```

- **规则原子单真源（M-04）**：`Trigger/Condition/Effect` 枚举、标签、参数域统一以 `wb_data::dsl::atoms` 为唯一真源，`RuleDef` 反序列化、LLM 工具 schema、编辑器/文档生成与统计均从该处派生（〔R0:C-03/CRATE-03〕）；新增原子必须改 Rust 枚举并升 `api_version`。
- **I-02 B0（无新 crate，〔R0:R0-DEC-12〕）**：行为权重/效用曲线/参数系数由离线工具调优后固化为可读 RON 数据表（`wb_data` 的 `weights.ron`/`RuleDef` 扩展，5–32 维线性权重/参数向量），运行时由纯 Rust 确定性函数求值（整数/Q12 或受控浮点＋派生种子），每条权重对应命名考虑项并可输出"理由"；失败/缺省回退规则 AI；B1（小 MLP）/C（推理框架）deferred、D（GPU 推理）rejected。
- **求值语义写死**：`All([...])` 按序短路；`Chance(p)` 使用确定性流 `stream(seed, SystemId::PLANNING, subject, tick, salt_tag)`（规则/效用求值在阶段 4，归 `PLANNING`〔R0:C-02/SYS-0030〕；同规则同 tick 同主体结果可重放）；`then` 按序执行，`Kill` 后不再作用于该主体；`priority` 降序、平局稳定排序；规则求值**不依赖 `HashMap` 迭代顺序**，所有随机只用 `stream`，效果提交走 `(tick, phase, priority, id)` 裁决四元组（`research-content-creature-rules.md` §3.6）。
- **三层边界**：决策层数据化（触发/条件/权重/冷却）；条件层以"谓词原子"注册（新增谓词改 Rust 枚举 + 反序列化，不改规则数据）；执行层为代码（移动/寻路/伤害结算/事务提交），规则只发 `Effect`，不直接写世界。
- **编译期展开**：`Derived` 规则（标签对模板）在加载期展开为扁平的 `CompiledRule` 数组，运行时不解析模板（否则每 tick 有字符串/枚举分发成本）；保留 `source` 以便 `rule_id` 回溯源模板。手写约 800–1,200 条，展开后约 16,000–33,000 条 `【设计估算】`（`research-content-creature-rules.md` §3.5）。
- **静态校验**：`id` 唯一；`on` 的 `Event("x")` 必须在事件注册表；`when/then` 引用的 effect/trait/biome/item/loc key 必须存在；`weight ∈ [0,4096]`、`priority ∈ [-1000,1000]`、`cooldown ∈ [0,65535]`；禁 `Not(Not(..))` 与恒真/恒假（`True/False` 仅测试模板）。与 LLM 共享同一"合法动作清单"：`ActionSpec` 是闭集（每个有 `can_start/step/finish` 元数据），LLM 的候选枚举与 Mod 规则引用同源（修 29 的"枚举错配→条约奖励恒 0"）。

**I-01 脚本层裁决与五条硬约束（C-04）**：

- 裁决（`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`）：**方案 B adopted**——生物/规则行为由内置数据 DSL（RON RuleDef：`trigger → when → then`）与 Mod 数据 overlay 承载；在 `wb_api` 中预留扩展端口（`AgentFacts/Observation/Intent/Effect` 纯类型与 H01–H19 订阅点），R1 蓝图写端口但**不实现脚本 VM**。
- **C-lite deferred**：不建 `wb_script` crate、不公开 ABI、不承诺兼容；重访条件全部满足才评估：① P1 核心玩法闭环稳定、数据 DSL schema v1 冻结；② 内容/Mod 作者出现 DSL 无法表达的真实需求清单（≥5 个具体用例）；③ `prototype/script-bench` 显示脚本调用可控制在 0.2–0.4 ms / 4 ms 预算内且确定性/回放可验证；④ 具备 6–9 人周独立排期。D（开放编程竞技场：WASM ABI + ELO + 幽灵回放）后置，8–16 人周起，仅在 C-lite 落地并验证后作为独立外围模式。
- **五条硬约束（冻结，进 `wb_api` 类型与评审清单）**：① 脚本只扩展四类——考虑项/条件纯函数（只读 `AgentFacts`/事件）、权重/效用曲线（数据）、Effect/任务完成回调（宿主事务内、可按 `source` 回滚）、自定义工作/事件/节点元数据（注册到宿主类型表 + schema 校验）；② 每 tick 核心循环不调脚本，脚本只在决策边界/事件/任务完成被调用；③ 不得直接改世界或持有实体引用；④ 宿主提供只读快照、派生 RNG `derive_seed(entity, feature, time_bucket)`、限时/限调用沙箱、错误告警与降级；⑤ 脚本 VM（Rhai/Lua/WASM）阶段只做离线评估不承诺。预算约束按 R0-DEC-09（〔R0:R0-DEC-09〕、〔R0:C-04/STG-SUM〕）：1024² 单步上限 4.00 ms（常规 2.32 ms）；CA 全图扫描最坏 1.79 ms 禁作常态（2a 常规 0.30/峰值 0.60 ms）；规则/效用 ≤0.30 ms（`STG-4U`）；规划峰值 0.80 ms＝4u 0.30＋4p 0.50（`STG-4`/`STG-4P`）；PathQueue 1.0 ms 为峰值上限/硬守卫（常规 0.2–0.4 ms 摊销，`GATE-08`）；脚本预算键 `BUD-SCRIPT` 为保留键、当前恒 0，若 I-01 重访通过起点 0.10–0.20 ms（〔R0:C-04/BUD-SCRIPT〕）。
- **WASM 脚本化 Mod 运行时 deferred**：I-01 裁决 B adopted、C-lite/D deferred，`wb_script` 保留名不创建、不公开 ABI（〔R0:C-03/CRATE-06〕〔R0:R0-DEC-03〕〔R0:C-04/GATE-13〕）；P3 若重访通过，WASM 运行时默认 **`wasmi`**、`wasmtime` 仅作离线评估/基准工具；host imports 仅整定点/只读分页/`rng_stream`/`emit_intent`/`log`，fuel 默认 100,000/tick/模块、内存 16 MiB、禁 WASI fs/net/env、模块字节码哈希进 `rule_hash`、状态导出/导入进段 20 `mod_data`；参考 `16-veloren:common/state/src/plugin/module.rs:33-41` 与 `35-dfhack` 的插件 ABI 校验；Lua 仅作受限子集、联机默认禁用，不作首选（专题 13 P8/取舍表）。

### 5.5 加载期强校验与未读字段审计

**校验清单（stage 4 `validate()`，与 02 §7 合并）**：① `DefId` 唯一且命名空间合法；② 继承环；③ 引用可达（species→item→building→biome→loc key）；④ 范围/单位（如 `birth` 0..=100 而非 0..=1；`weight` 0..=4096；`mood`、`morale` 等显式单位）；⑤ 科技/进化 DAG 无环；⑥ 捕食/恐惧等关系表对称性/有向性声明；⑦ `params` 候选来源存在；⑧ 枚举/量纲；⑨ 本地化键齐全（`zh-CN` 与 `en` 各一条，缺一失败或 `--allow-missing-loc` 告警）；⑩ schema 版本可迁移；⑪ **未读字段审计**（报告"定义了但代码没读"的字段与文件）；⑫ 未接线文件/字段（`Rules` 有消费点、`UI/Layout` 有引用）；⑬ 数据体积上限（单 Mod 默认 64 MiB）与 RON 嵌套深度上限。

**未读字段审计的两种实现**：RON 侧用 `#[serde(deny_unknown_fields)]` 直接把未知/拼错键变成错误（最简单）；若需报告"结构体有字段但代码从不读"（`27-neighborly` 的 `DefaultJobRoleDef.requirements=[]` 硬编码致技能门槛失效；`33-zhulu-rebuild` 的 `Offices.json/UiLayout.json/Traits.json.condition` 零引用），则用字段访问位图：每个 `Def` 的字段读取器包一层 `mark_visited(field_id)`，在 `finalize` 析构时报告未访问字段（CDDA `report_unvisited` 思想，`flexbuffer_json.cpp:249-288`）。每个字段至少一个消费点测试；启动期报告"未接线文件/字段"清单。

**错误格式与严格/宽松档**：默认严格——启动失败，列出 `(mod_id, file:line:col, path, 期望/实际)` 与"是谁的补丁导致"（`provenance`）；Mod 作者用 `--mods.lax` 降级为警告（如缺 Locale、未知字段、删除不存在项），但**宽松档不得进入多人严格房**（`mod_policy=strict` 时只回退严格结果）。解析失败的定义**不得注册**（修 Porcupine 的 `catch` 后仍 `Set`）；`--validate-mods` CI 门禁跑全量校验（对应 `MOD-T05`、`MOD-T14`、`MOD-T11`）。"文档/注释与实现漂移"列为坑：关键契约由测试锁定或从代码生成文档；引用前回码（`35-dfhack` 文档写 `LUA_MASKCOUNT,256` 实为 16384；`17-project-alice` 文档写 zlib 实为 Zstd）。

### 5.6 热重载三档与`DataRevision`失效

| 档 | 触发 | 允许变化 | 进行中世界 | 多人 |
|---|---|---|---|---|
| `Off` | — | — | — | — |
| `NewWorldOnly`（默认） | 手动"应用"或重启 | 任意内容（新增/删除/改字段） | 环境记录 `data_hash`，不一致提示"数据已变，仅新世界生效" | 只影响新房间 |
| `SafeFields`（可选） | 显式 `#[hot]` 白名单字段 | 名称/描述/图标/音效/纯调参（不改规则拓扑的数值） | `ArcSwap<DataPack>` 原子换包 + `DataRevision += 1` 失效派生缓存 + 发布 `Fact::DataHotReloaded{hash}` | 排序者广播新 `content_hash`，不一致端刷新或踢出；不允许"半新半旧" |
| `RestartRequired` | schema 变更/增删定义/脚本字节码变化 | — | 禁止 | 禁止 |

**实施要点**：① 实例只存 `AssetId`，查表读新 `DataPack`（防旧引用）；② 所有派生缓存（UI 图标/文本、AI 观察者、寻路/区域、工具 schema、LLM 候选清单）按 `DataRevision` 失效，加载期强制登记缓存所有者（SS14 要求所有系统订阅 `PrototypesReloadedEventArgs`，漏订即读旧数据，`PrototypeManager.cs:341-350`）；③ 回放中热重载视为外部输入或禁用；④ **不承诺运行期卸载/替换代码模组**（NML `InstalledMod.cs:76-85` 自认不能卸载；泛型/async/闭包类 IL 热修降级或必须重启）；"停用/卸载"做成下次启动生效的计划；⑤ 多人握手 `content_hash` 包括脚本字节码哈希；`rule_hash` 变即要求重新握手。

---

## 6. Mod 架构：清单、事务式启用、受控钩子与版本治理

### 6.1 清单、依赖求解与事务式启用计划

**目录与清单**（`research-multiplayer-mod-llm.md` §3.2.2；专题 13 C7/C12）：

```text
mods/<mod_id>/
  mod.ron              # 清单（见下）
  content/*.ron        # 新定义（可 inherit 官方或其它 Mod）
  patches/*.ron        # 对既有定义的补丁
  interactions/*.ron   # 最后加载的"对他人内容的交互补丁"（CDDA mod_interactions 思想）
  lang/*.ftl|*.json    # 本地化（扁平键；缺键加载期告警/严格报错）
  ui/*.ron             # 可选表现层（H15）
  assets/...           # 可选资源（经 VFS 覆盖，记录来源）
  (scripts/*.wasm 仅 P3 重访后；当前不建、不承诺 ABI)
```

```ron
ModManifest(
  id: "alice.more_beasts",          // 稳定 ID：作者.名字（NML 约定）
  name: "更多异兽",
  version: "1.2.0",                 // semver
  api_version: "^1.0",              // 宿主内容/脚本 API 版本（SemVer 范围）
  game_version: "^0.1",             // 目标游戏版本
  data_schema: 1,                   // 内容 schema 版本（可迁移）
  save_schema: 1,                   // Mod 自身存档数据版本
  depends: [ModDep(id: "base.core", range: "^1.0")],
  optional_depends: [ModDep(id: "bob.seasons", range: ">=0.3")],
  load_after: ["alice.flora"],      // 仅排序提示（不构成依赖）
  incompatible_with: [],
  content_hash: "blake3:…",         // 安装/启用时由加载器回填校验
  signature: None,                  // 可选（P3）
  trust: Unverified,                // Verified | Unverified（NML 信任分级思想）
)
```

**启用计划（三色 DFS + Kahn 分层 + Commit/Rollback）**——参考 `31-neomodloader` 的 `ModEnablePlan`/`ModDepenSolveService`（`services/ModEnablePlan.cs:5-20`、`services/ModDepenSolveService.cs:84-109,144-172`），并补 NML 缺失的版本范围校验（NML 的 `ParseVersion` 全仓无调用者、依赖只匹配 UID、`targetGameBuild` 未校验，见 `31-neomodloader:REPORT.md:438-444`）：

```text
fn build_enable_plan(graph, roots: Set<ModId>) -> ModEnablePlan:
  snapshot = { n.id: n.desired_enabled for n in graph.nodes }     # 修改前抓快照（回滚依据）
  plan = Plan{requested: roots, auto: {}, enabled: {}, load_order: [], snapshot, failure: None}
  color = {}                                                       # 0 白 / 1 灰 / 2 黑
  fn visit(n):
    if color[n]==1: plan.fail(Cycle, n); return false
    if color[n]==2: return true
    color[n]=1
    if n.incompatible_with.any(|m| m in plan.enabled): plan.fail(Conflict, n); return false
    for dep in n.depends sorted by dep.id:                         # 确定顺序
      if !graph.contains(dep.id): plan.fail(MissingDep, n, dep); return false
      if !semver_range_contains(graph[dep.id].version, dep.range): plan.fail(VersionMismatch, n, dep); return false
      if !visit(graph[dep.id]): return false
      if dep.id !in plan.requested: plan.auto.add(dep.id)
    if !api_compatible(n.api_version, HOST_API): plan.fail(ApiMismatch, n); return false
    color[n]=2; plan.enabled.add(n); return true
  for r in roots sorted by id: if !visit(graph[r]): return plan
  plan.load_order = kahn_layers(plan.enabled, tie = mod_id)         # 同层按 mod_id 字典序
  return plan

fn try_enable(roots):
  plan = build_enable_plan(roots)
  if plan.has_failure: return Err(plan.failure)                     # 计划阶段不写盘、不加载
  for node in plan.load_order:                                      # 三段栅栏：全部 content → 全部 hooks → 全部 runtime
     register_content(node) and register_hooks(node) or { rollback(plan); return Err(...) }
  commit(plan)                                                      # 写 enabled 标记；失败按 snapshot 回滚
```

**阶段化生命周期**：`content`（数据注册）→ `hooks`（钩子注册）→ `runtime`（世界挂载）；全部 `Init` 先于全部 `PostInit`（NML 两段栅栏 `OnLoad→Awake→OnEnable→Start→Update` / `IStagedLoad.Init/PostInit` 的教训：插件数 >5 时单段初始化几乎必然出顺序 bug，`31-neomodloader:api/IMod.cs:10-13`、`WorldBoxMod.cs:180-196`）。新安装 Mod 默认禁用，首次启用需显式安全确认（NML `ModDownloadService.cs:204-227`）。

### 6.2 Mod 数据 overlay 与补丁来源追踪

已在 §5.2/§5.3 定义加载管线与 Patch 语义；本节只补 Mod 特有约束：

- **只读官方基准**：`assets/base/` 为只读基准，Mod 只能 `New`/`Patch`/`inherit`，不能原地改（避免"两个真相"）。
- **冲突策略**：同一字段被多个 Mod 改时按确定性顺序（依赖拓扑 → `mod_id` → 文件路径 → 声明序）后写胜出，并在 `provenance` 记录全部历史；`mod lint --conflicts` 列出"被覆盖的覆盖"；`When` 条件可减少无谓冲突；`interactions` 晚于所有 `patches` 应用，专门用于"给别人的内容加交互规则"（CDDA 两阶段 `mod_interactions`）。
- **未知字段/未知类型**：严格模式失败；`--mods.lax` 记录 warning 并跳过；失败的定义不注册。
- **字段来源可查询**：`wb_headless mod explain <def_id> <field>` 输出最终值与来源链（`base → modA patch#2 Replace → modB patch#0 Relative×1.2`）；编辑器数据预览同源显示。

### 6.3 受控钩子 H01–H19 与 `HookDispatch`

**事件枢纽规范**（专题 13 C6/P3；`research-multiplayer-mod-llm.md` §3.4）：每个钩子点只允许引擎注入一次，Mod 通过注册处理器参与；**不做"抢补丁"**（NML `AbstractListener/AbstractHandler` 正是为消除多 Mod 各自 Prefix/Postfix 冲突与性能问题，见 `w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16`）。注册在启动/加载期完成，`freeze()` 后不可变；热重载重建整张 `HookDispatch` 后以 `ArcSwap` 替换。处理器拿到 `&WorldView`（只读、分页、按稳定 ID 排序、从不给 `&mut`）与 `CommandOutbox`；写世界必须经 `Command`（`Issuer::Mod`）走同一裁决路径。

接口以 `〔R0:C-03/TYPE-19〕` 的 `HookHost { emit_intent, emit_command, rng }` / `HookId`（H01–H19）为准；下例中的 `CommandOutbox`/`WorldView` 是 `HookHost` 的实现细节（Mod/脚本只能经 `&WorldView` + 出箱 + `emit_intent`，写世界必须走命令）。

```rust
pub struct HookDispatch { hooks: BTreeMap<HookId, Vec<Handler>> }   // freeze 后不可变
pub struct Handler { pub mod_id: ModId, pub rank: (u8, u8, u16), pub handler_id: u32,
                     pub budget: Fuel, pub f: HandlerFn }
fn emit(hook: HookId, w: &World, tick: Tick, hooks: &HookDispatch) {
    let Some(list) = hooks.get(&hook) else { return };
    let view = WorldView::new(w, tick);                 // 只读、分页；隐藏内部可变性
    for h in list {                                      // 已按 (phase_rank, priority, mod_load_rank, handler_id) 排序
        let mut fuel = Fuel::new(h.budget);              // 默认等价 2 ms 指令数；WASM 时为 fuel
        let mut outbox = CommandOutbox::new();
        match catch_unwind(AssertUnwindSafe(|| (h.f)(&view, tick, &mut outbox, &mut fuel))) {
            Ok(Continue) => w.defer_commands(outbox.take()),            // 写意图经裁决，不直接改 World
            Ok(SkipRest) => break,
            Ok(Error) | Err(_) => w.push_fact_once_per_tick(Fact::ModFault { mod_id: h.mod_id, hook, .. }),
        }
        if fuel.exhausted() { w.push_fact_once_per_tick(Fact::ModBudgetExceeded { mod_id: h.mod_id, hook }); break; }
    }
}
```

**订阅点总表（v0 必建 = Must；其余 Should/Nice）**：

| # | 订阅点 | 触发时机 | 处理器权限 | 顺序/预算键 | 级别 | 先例/备注 |
|---|---|---|---|---|---|---|
| H01 | `content.pre_register` / `content.post_register` | 数据加载阶段边界 | 数据 Mod 注册/改内容 | 阶段序 | Must | Widelands preload/postload（`lua_root.cc:943-960`） |
| H02 | `content.finalize` | 校验前（只读）/后（事件） | 只读；可追加校验规则 | — | Must | 允许 Mod 注册自定义校验 |
| H03 | `world.gen_stage(stage)` | 世界生成各阶段 | 只读视图 + 生成贡献（须用 stream） | stage 序 | Should | 加群系/物种投放 |
| H04 | `sim.tick_begin(tick)` | 八阶段前 | 只读 + 出箱（仅产下一 tick 命令） | 每 tick | Must | — |
| H05 | `sim.phase_begin(phase)` / `sim.phase_end(phase)` | 每阶段前后 | 只读 + 出箱（仅串行阶段） | 阶段序 | Must | SS14 `UpdatesAfter/Before` 显式化（`EntitySystemManager.cs:243-255`） |
| H06 | `cmd.received(cmd)` | 命令进入 `Phase::Command` | 只读 + 可拒绝/白名单改写 | seq 序 | Must | 裁决前拦截/审计 |
| H07 | `cmd.applied(cmd, receipt)` | 命令应用后 | 只读 | seq 序 | Must | 审计/日志/成就 |
| H08 | `terrain.pre_change(cell, old)` / `terrain.changed(cell, old, new)` | 地形改写前后 | 只读 + 出箱 | 格序/块序 | Must | Mindustry `TilePreChange/TileChange` 双事件（`Tile.java:240-299,609-705`） |
| H09 | `entity.spawned/died/removed(key, kind, cause)` | 名册/动物/物品变化 | 只读 + 出箱 | ID 序 | Must | 派生订阅 `Fact` |
| H10 | `item.transferred(receipt)` | `custody::transfer` 回执 | 只读 | seq 序 | Should | 物流/任务 Mod |
| H11 | `job.created/claimed/completed/failed(job)` | 工单状态机迁移 | 只读 + 出箱 | ID 序 | Should | 与第 03 册一致 |
| H12 | `realm.*` / `war.*` / `treaty.*` / `settlement.*` / `disaster.*` | `Phase::Cycle/Event` 产生事实时 | 只读 + 出箱 | (tick, ID) | Must | 文明扩展类 Mod |
| H13 | `fact.published(fact)` | `Phase::Event` 事实归档后 | 只读 | EventId 序 | Must | 叙事/UI/回放入口；**有结构化 Fact 就不需轮询高水位推导事件** |
| H14 | `save.before(world)` / `save.after(bytes)` / `load.after(world)` / `world.unload` | 存读档边界 | 读；Mod 状态读写（写 `mod_data`） | — | Must | DFHack `SC_WORLD_LOADED/UNLOADED` 生命周期（`Core.cpp:1817-1933`）；`unload` 清定时器 |
| H15 | `ui.toolbar` / `ui.panel` / `ui.overlay` / `ui.command_palette` | 客户端 UI 构建/每帧 | 仅客户端本地 | 客户端帧 | Should | NML 页签→栏目→按钮 + 本地化键 |
| H16 | `render.overlay(cell)` / `render.sprite_override` | 渲染查询 | 只读、必须快；按块缓存 | 按块 | Should | 覆盖层须有缓存与预算（Porcupine 每帧 `valueAt` 反例） |
| H17 | `net.mod_channel(channel, payload, from_authority)` | 收到 `ModChannel` | 只读 + 出箱（仅权威端执行） | 通道序 | Should | 命名通道 + `IsAuthority`（`WbmpApi.cs:23-41`）；schema/大小/频率限制 |
| H18 | `narrative.before_task` / `narrative.after_adjudicate` | LLM 任务入队前/裁决后 | 只读（脱敏/替换模板/审计） | 任务序 | Nice | 允许 Mod 提供内容，不允许写规则 |
| H19 | `capabilities.query` | 启动/连接握手 | 只读 | — | Must | 宣告 Mod 提供的命令/资产/事件，供工具/UI 发现（32 `capabilities`） |

**钩子契约的纪律**：钩子点表是永久 API，宁少勿滥（v0 先建 10–12 个最核心点：H01/H02/H04/H05/H06/H07/H08/H09/H12/H13/H14/H19）；每个 HookId 带 `since_version`；新增/变更走版本化；并行阶段不派发可写钩子；处理器 panic/超 fuel/超时被捕获并记 `Fact::ModFault`/`ModBudgetExceeded`（每 Mod 每 tick 限 1 条，不打断 tick、不因错误日志改变哈希）；单处理器默认预算约 2 ms 等效指令（`mods.hook_budget_ms=2`），总钩子预算计入每 tick 遥测；异常隔离只影响该处理器，不影响后续处理器与其他 Mod（对应 `MOD-T09`/`MOD-T10`）。

**为什么内建而非补丁**（WorldBox 五个教训 → 自研反向要求，`research-multiplayer-mod-llm.md` §3.6.1）：

| 教训（闭源宿主） | 证据 | 自研反向要求 |
|---|---|---|
| 无公开 API → 插件访问私有成员、Harmony 补丁面大，宿主一更新就碎 | `31-neomodloader:NeoModLoader.csproj:73-75`、`ModCompileLoadService.cs:1051-1071` | 从 M0 起定义稳定 `wb_api`（显式、带版本）；不把私有实现当 API |
| 外部调试工具只能靠反射猜委托字段/探测能力 | `32-worldbox-mcp:docs/game-api-notes.md:15-183`、`InvokePowerCommand.cs:157-185` | 内建三原语 `apply_power/spawn/paint_tile` + `list_*` 发现 + `capabilities` 自省 |
| 多 Mod 抢补丁冲突、Prefix/Postfix 性能差 | `w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16` | 单注入点 + 有序处理器 + 预算/异常隔离 |
| 事件只能靠轮询高水位/集合差推导（黑盒宿主） | `35-dfhack:library/modules/EventManager.cpp:316-460,557-562` | 直接发布结构化 `Fact`（带 `EventId/source/subjects/place/caused_by/is_major`） |
| 模拟与外部调用没有协作边界：主线程阻塞 I/O、线程归属不明、权限/回合晚于准入 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Threading/MainThreadDispatcher.cs:25-40,94-116` | 一切外部动作 = 命令入队；I/O 不进模拟线程；显式准入闸与线程归属；有界调试桥仅 debug 构建 |

### 6.4 `wb_api` 四件套：命令、只读视图、事实流、能力自省

| 能力 | 接口形态（纯类型，`wb_api` 持有） | 阶段 | 说明 |
|---|---|---|---|
| 命令与来源 | `Command{seq, commit_tick, issuer: Issuer, kind: CommandKind}`；`Issuer::{Local, Player(PeerId), Mod(ModId), Narrative(NarrativeId), Replay}`；`CommandBatch{head: BatchHeader, commit_tick, cmds}`，`BatchHeader{world_id, epoch, seq, prev_seq, from_tick, to_tick, data_hash}`；`Receipt`/`RefuseReason`（〔R0:C-03/TYPE-15/16/06/07〕）；`CommandKind` 只表示动作类型，不用来源枚举复制来源 | P0 | 单机先走同一路径；Mod/LLM/网络只是不同 Issuer；去重规则：`seq <= last_seq` 丢弃；联机要求 `commit_tick == tick && seq == last_seq+1`，缺口请求补发 |
| 只读世界视图 | `WorldView`（〔R0:C-03/TYPE-03〕）：`tile(cell) -> TerrainView`、`entity(id, kind) -> Option<EntityView>`、`in_rect/in_radius`（分页、按稳定 ID 升序）、`settlement_summary`、`visible_chunks`；由 `ViewSource`（TYPE-02）提供快照/`FrameDelta`；禁止返回 `&mut`、不暴露内部容器 | P0–P1 | 供 UI/调试/LLM/Mod 共用；避免全量拷贝（32 的 `GetSimpleList` 教训） |
| 事实事件流 | `Fact{ id: EventId, tick, kind, subjects: SmallVec<[EntityRef;4]>, place, source: FactSource, caused_by: Option<EventId>, is_major: bool }`；只追加、按 `EventId` 有序；`Fact.source` 可标 `Narrative` 仅用于展示性事实，不进规则结算与规则记忆索引 | P1 | 叙事层/成就/统计/回放/测试断言共用；规则事实与叙事分离（专题 17 K17-5） |
| 能力自省与资产注册表 | `AssetRegistry<T>`（`list_*`/`get_*`，模板过滤 `$`/`_` 前缀）；`capabilities()` 实时返回命令/钩子/资产/事件 schema；对外工具面固定为少量原语 | P0 | 32 的"内容规模与工具面解耦"；新增内容不需要新增工具 |
| 钩子注册表 | `HookHost` / `HookId`（〔R0:C-03/TYPE-19〕）+ `CommandOutbox` + `Fuel` | P1 | §6.3；编译期/加载期冻结；端口预留（I-01 B） |
| 有效暂停模型 | `PauseSources { user, modal, loading, script, llm_wait } → effective_paused()`；提供解除阻塞命令；缺失来源不得合并成"未暂停" | P1 | 32 的"用户意图暂停 vs 阻塞源分离"教训（`GameUiAccess.cs:12-15,42-98`） |
| 分阶段可观测性 | `PerfCounter`：每 phase/系统/钩子/Mod 耗时与计数；脚本/调试可读快照 | P0 | Mindustry `PerfCounter`、DFHack `PerfCounters`、Zhulu 分帧预算 |

**明确不内建/禁止**：私有字段访问、Harmony 式运行时字节码补丁、跨线程直接调用 `World`、无界反射桥、在模拟线程里做阻塞 I/O、未版本化的"万能"事件对象、Mod 自定义新阶段打乱八阶段顺序、下载即执行/自动提权解压。`wb_mod` 只提供数据 overlay 与钩子；`wb_script` 为保留名、不创建（I-01 B adopted、C-lite deferred，〔R0:C-03/CRATE-06〕）。本表类型名以 `〔R0:C-03/TYPE-01…34〕` 为准，只可加私有辅助、不得改公共字段含义。

### 6.5 版本兼容四层与段 20 `mod_data`

| 层 | 清单字段 | 协商时机 | 不匹配后果 |
|---|---|---|---|
| 协议版本 | `proto`（`wb_net`，如 `WBMP/4` 思想） | `Hello/Welcome` | 拒绝连接并告知双方版本 |
| 宿主内容/脚本 API | `api_version`（SemVer 范围） | Mod 加载 | 拒绝加载或降级禁用，给出可读原因（DFHack ABI 校验思想：`PluginManager.cpp:283-300`） |
| 内容 schema | `data_schema` | 加载期迁移链 `migrate_vN_to_vN+1` | 可迁移则迁移，否则拒绝；迁移只读原文件、产物另存 |
| Mod 存档数据 | `save_schema`（每 Mod） | 读档 | 调 Mod `migrate` 钩子；缺失字段记 `Assumption`；未知命名空间原样保留 |
| 游戏版本 | `game_version` | 加载 | 警告（`--allow-mismatch`）；多人严格模式拒绝 |

**段 20 `mod_data` 契约**（〔R0:C-03/SAVE-20〕；专题 13 C13/F3；MM §3.5.2）：`BTreeMap<ModId, ModData{schema_version: u32, state: BTreeMap<String, Vec<u8>>}>`（清单协商字段 `save_schema` 与段内 `schema_version` 同义）；键 = `(mod_id, key)`；所有值自描述（`schema_version` + 字节）；只经 `save.before/load.after` 钩子写入；未知 Mod 的命名空间在加载时**保留而不是丢弃**（`MOD-T07`：再保存不丢失）；`mod_data` 写坏只丢该 Mod 的分区（分区隔离），不连坐整档；影响模拟的 Mod 状态必须进入 `World` 的登记槽并参与 `world_hash`（`#[hashed]`），展示类不进（〔R0:C-03/SAVE-20〕）；禁止把 Mod 状态散落到宿主实体字段的未声明位置或以竖线串/位置协议存储（`33-zhulu-rebuild` 旧版交通事故；`35-dfhack` 旁路 `dfhack-*.dat` 无版本字段反例）；Mod 数据版本独立、不混入 `wb_save` 主迁移链（仅在段 20 内解析）；多 Mod 的 `SystemId` 分配表随**段 17 `mods`** 入档（0x8000–0xFFFF，未知/禁用 pin 保留；〔R0:C-03/SAVE-17〕）；已应用内容 patch 的来源/顺序/摘要随**段 19 `patches`** 入档（未知 patch 保留；〔R0:C-03/SAVE-19〕）。

### 6.6 资源覆盖 VFS、配置、本地化与素材资产

- **资源覆盖（ResourceOverlay）**：所有资源经唯一入口 `load(path)` 进入；优先级 `base → 依赖拓扑 → 启用的 Mod（后者优先）`，覆盖来源可查询（`08-dwarfcorp:AssetManager.cs:54-62` 的 `DirectorySearchList` 思想、`10-project-porcupine:ModsManager.cs:204-221`）；同名文件整份替换对"只微调"不友好，故内容走 Patch 合并、文本/图标等原子资源才整份覆盖；热替换时实例只持 ID、不直引资产（防 Porcupine/NML 旧引用问题；`w06:Mod进阶教程8-模组重载.md:21`）。
- **配置 schema/state 合并**：默认配置只当 schema，玩家配置只存值；类型变化宽松转换、越界夹取、缺项补默认；界面关闭统一触发回调并原子保存（`.tmp` + 原子替换）；默认值单一来源（从 Rust 默认值生成 schema，配 `config_version`）；避免"代码默认值 / 默认 JSON / 文档"三方漂移（Zhulu `SplitEventsEnabled` 三方矛盾、`PolicyManager` "JSON 存在即 return" 反例）；参考 `31-neomodloader:api/ModConfig.cs:423-440` 的 `MergeWith` 抽 schema/state 再合并。
- **本地化**：扁平键 + 命名空间（`creature.<id>.name`、`creature.<id>.plural`、`creature.<id>.desc`、`buff.<id>.name`）；缺键默认加载期报错/告警（严格模式失败，`--allow-missing-loc` 降级）；Mod 可覆盖 `base` 键但记录来源；避免模板/字典在 import 时静态绑定（SS14 Fluent `.ftl`、`w06` 的 `Locales/<语言>.json` 扁平键）；`zh-CN` 与 `en` 各至少一条。
- **素材/资产管线与许可**（`ext-research-art-tools-assets.md` §0/§2/§3/§6）：主编辑器 Aseprite（付费 $19.99，源码可见但二进制不可再分发；公司每人一份许可）+ 自研 `pack_atlas`/检查脚本 + 自建调色板 + 自绘素材；零预算替代 LibreSprite（GPL-2.0）或 Pixelorama（MIT）；**"免费下载 ≠ 可商用"**——逐个外部资产读许可正文、留快照、建台账；`art_manifest.json + CREDITS.csv + LICENSES/` 与 CI 绑定，外部素材 100% 登记；**商业游戏（WorldBox/Sea of Stars/Stardew Valley/RimWorld 等）的任何贴图/动画/UI 资产不得下载、提取、描摹、像素化重绘或作为 AI init image**；CC-BY-SA 与 GPL 素材默认不进主线仓库；AI 像素工具（PixelLab/Retro Diffusion）只作草稿与变体，T0 关键轮廓与图标禁 AI 直接定稿，产物须限色/重绘/对齐/登记 `ai_assisted`、`ai_tools`、`ai_prompt_digest`；管线：`src/*.aseprite → aseprite -b 导出 json-hash → pack_atlas + 检查器 → atlas_*.png/.ron + art.lock.json + contact_sheet/preview`，源与产物分层，禁止手改生成物，截图回归基线只能通过 `make art-accept` 显式更新；不使用 `pngquant` 类有损量化处理像素素材；首批 300 种总帧数约 4,000–4,500 帧、工作量约 1,470–2,610 人时 `【报告估算】`。

### 6.7 生态治理（P3，有公开分发时才需要）

- **下载即执行的反面**：NML 曾下载 Mod 后直接编译/加载、自动从 GitHub 下载并 `mklink` 需提权解压 BepInEx（`31-neomodloader:services/ModDownloadService.cs:204-226`、`WorkshopDownloadQueue.cs:100-285`）。自研：新下载默认保存为禁用；首次启用弹安全确认；主线程串行下载队列（250 ms 轮询、90 s/15 s 超时、失败退订/取消）；目录一次会话分页上限（NML `MaxPages=40` 后本地过滤排序）；信任分级 `Verified/Unverified`（官方/签名/白名单 vs 未验证）；AI 内容披露闭环（描述/缩略图徽章/商店标签）；上传治理最小形态；多人房间 `mod_policy` 可设为"只允许官方/已签名"或 `strict`（`content_hash` 一致）。
- **版本范围**：`depends: [{id, range}]` 必须实际校验（NML 无版本约束是空白，不能作"已有版本约束"的先例，INBOX theme-13 correction）；求解先做区间校验 + 三色 DFS，不做过度设计的 SAT。

---

## 7. 逆向工程：WorldBox 内部模型、四条注入路线与 DFHack/df-structures 的方法论

### 7.1 为什么要研究逆向：闭源宿主没有扩展点

本节不是教如何破解商业游戏，而是回答两个问题：**① 当宿主闭源、无公开 API 时，第三方 Mod/工具/联机分别付出了什么代价（从而自研应在 M0 内建哪些扩展点）？② 当未来必须对接闭源/遗留格式（导入社区内容、兼容旧工具）时，用什么方法论把"内存布局/对象模型"变成可维护的资产？** 证据口径为第三方反编译笔记与公开源码，按 DR-07 只写"公开/第三方观察"，不写"内部实现一定是"。同时遵守素材红线（§6.6）：商业游戏资产只参考规格与原则，不提取、不重绘、不用于训练/提示。

### 7.2 WorldBox 内部对象模型（第三方观察，基于 0.51.2 反编译笔记）

来源：`32-worldbox-mcp:docs/game-api-notes.md:15-183`（自述非权威，基于 0.51.2 对 v0.1.1 的验证；0.5.0/0.6.0 仅静态证据）、`AssetCatalog.cs:46-153`、`PowerDelegateSelector.cs:45-94`、`InvokePowerCommand.cs:157-590`、`GenerateWorldCommand.cs:14-24,55-71`。

| 观察 | 内容 | 置信/风险 |
|---|---|---|
| 地图网格 | `WorldTile[,]` 方形网格、`zone×64` 分区（4×4=256² 到 16×16=1024²）；`WorldTile{main_type, top_type, Height, x, y, _units}` | 中（反编译笔记）；与自研 1024² 方形格 + 16 B 热层一致 |
| 双类型瓦片 | `main_type`（地形基底）/`top_type`（上层覆盖）双层 | 中；自研用 `biome`/`state`/`flags` 等 16 B 热层字段表达（A-01） |
| 资产注册表 | `AssetManager` 的 `AssetLibrary<T>` 双层：模板资产库 vs 活体 `CoreSystemManager`；`Actor = data + ActorAsset` | 中；自研对应 `AssetRegistry<T>`（不可变 DataPack 模板）+ `World` 活体登记（稳定 ID） |
| 王国/城市 | `Kingdom{id,name,asset,king,capital,cities,units,wild,isAlive}`、`City{id,name,kingdom,leader,buildings,units,isRekt}` | 中；自研用 `realm`/`settlement` 表（`BTreeMap` + 稳定 ID） |
| 神力 | `GodPower` 的 5 个可驱动委托：`click_action / click_power_action / click_brush_action / click_power_brush_action / toggle_action`；笔刷半径经 `Config.current_brush="circ_N"` 注入（1–50） | 中；自研 `PowerOp` 命令化、可预览回滚（D-03） |
| 资产规模 | 少量 tiles（约 20）、约 322 actors、约 339 powers（0.51.2 运行时发现） | 中；工具面不随内容增长（固定原语 + `list_*` + `capabilities`） |
| 宿主缺陷/陷阱 | `GetMethod(name, flags)` 遇重载抛 `AmbiguousMatchException`；`System.ValueTuple` 不可靠；官方 `HttpListener` 文档实为 `TcpListener`；`MonoMod.Backports` 依赖升级导致发布 DLL 无法加载；`HttpListener` 静默不绑定；主线程排队 deadline 不是看门狗、阻塞 I/O 会冻结游戏 | 中；共 11 条 gotcha（`32-worldbox-mcp:REPORT.md:622-636`） |

**自研反照**：这些观察里最有价值的不是字段名，而是**"工具面固定、内容由注册表发现"**（三原语 + `list_*` + `capabilities`）、**"模板资产 vs 活体实例分离"**与**"一切外部调用经主线程帧边界入队"**三条；以及**不要模仿**闭源外挂对私有字段的依赖。

### 7.3 四条注入路线对照（NML / MCP / 逐鹿 / WBMP）

| 维度 | 31 NML（NeoModLoader） | 32 MCP（worldbox-mcp） | 33 逐鹿（Zhulu rebuild） | 34 MP（WorldBox multiplayer） |
|---|---|---|---|---|
| 注入方式 | 加载器 + Harmony + Roslyn 运行时编译 + publicized 公共化程序集 + Mono.Cecil 方法体 IL 热更 | BepInEx 插件 + Unity `PlayerLoop` 调度 + 纯反射 | NML 编译 mod + Harmony 补丁（登记表）+ 年事件 | NML 编译 mod + Harmony 写入口 Prefix + 事件/差分 |
| 是否改宿主程序集 | 是（publicized、热更 IL） | 否 | 否 | 否 |
| 扩展面 | 资产库/资源/本地化/UI/配置/Workshop | 29 工具命令面（3 原语 + 4 `list_*` + `capabilities` 等） | 玩法系统 + 快照 v5 分区 | 网络镜像 + 写入口拦截 + `WbmpApi` |
| 时间策略 | 生命周期事件（OnLoad→Awake→OnEnable→Start→Update，两段栅栏） | 命令即时；调用方轮询；`PlayerLoop` 注入 Update | 年边界 O(1) 入队 + 自建 Update 泵 4 ms/8 国 | 事件 + 100 ms/500 ms/1 s/4 s/30 s 轮询 |
| 一致性/事务 | `ModEnablePlan` Commit/Rollback | 并发闸 + 排队 deadline（非看门狗） | 快照原子写 + 3 代备份 + `world_id` | 快照标记 + 缓冲重放 + epoch + 30 s 基线对账 |
| 规模/代价 | 约 283 文件、31 MB 加载器；**不能卸载**已加载 mod（禁用仅下次启动生效）；`[Hotfixable]` 只对方法体、泛型/async/闭包降级；依赖无版本范围 | 11 条 gotcha；重载只能靠 `typeof` 精确签名；`GetMethod(name,flags)` 遇重载抛异常 | 36 项补丁登记 + 启动 `Harmony.GetPatchInfo` 回查 + `patch_mask.txt` 二分；**字符串类型名补丁解析到 0Harmony → 五个守卫空枪 → 船坞/扩区 NRE 炸断 `CityManager.update`，作者自述人口 3000→300**；数据文件零引用 | 约 51–94 处 Harmony（口径不同）；只关 AI 不够须逐写入口拦截；`Epoch` 用 `byte` 且主机继承不迁移；`TotalBytes` 未校验 |

**锚点**：`31-neomodloader:services/InstalledMod.cs:76-85`、`utils/ModReloadUtils.cs:1070-1089`、`services/ModCompileLoadService.cs:1051-1071`、`services/ModEnablePlan.cs:5-20`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-72`、`Threading/MainThreadDispatcher.cs:25-40,94-116`、`Commands/Action/InvokePowerCommand.cs:157-185`、`REPORT.md:622-636`；`33-zhulu-rebuild:Scripts/Core/ZhuluPatchRegistry.cs:56-80`、`Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`、`Scripts/Persistence/ZhuluSaveCore.cs:55-158`；`34-worldbox-multiplayer:src/Client/Api/WbmpApi.cs:23-41`、`src/Client/Mirror/GameHooks.cs:680-702`、`src/Client/Mirror/MirrorManager.cs:155-160,1871-1893,2657-2801`、`src/Shared/Protocol/Packets.cs:267-279`。

**四条路线的共同结论**：闭源宿主上的补丁式扩展"对观察/临时桥接有效，对写入语义/规则重写不可靠"——顺序、静态字段、旧程序集引用、字符串类型名都会坏；一旦可以自研/改源码，扩展点应做成一等公民。自研**把 32 的课程抄进 `wb_api`**（命令+能力自省+只读视图+调试桥有界），**把 33/34 的血泪抄进纪律**（补丁登记表/回查/字符串签名禁用、写入口清单、快照四件套）。

### 7.4 DFHack / df-structures：元数据驱动 codegen 的完整方法论

这是项目群中"把闭源内存变可编程表面"最成熟的一例，值得作为未来导入遗留/社区内容时的工具箱，而不是自研主路径：

- **规模与元语言**：`36-df-structures` 129 个 `df.*.xml`、65,398 行，承载约 1,139 struct、960 class、672 enum、551 bitfield；`original-name` 17,784 处、`since` 787 处、`ref-target` 2,553 处（`36-df-structures:REPORT.md:288-314`、`df.world.xml`）；字段容器频次 `stl-vector` 3,427、`static-array` 1,569、`compound` 1,230、`pointer` 1,198。
- **生成流水线**：`codegen.pl:43-54` 排序遍历 `df.*.xml` → XSLT lowering（结构规范化 → IR）→ `StructFields.pm:667-690` 生成结构/构造/`struct_field_info[]`/`type_identity_for<T>`/`bitfield_item_info[]` → `StructType.pm:43-60` 对 `instance-vector`/`key-field` 生成 `find(id)` 二分 → 生成虚表包装与继承链 → `dfhack` 侧用同一 XML 生成 C++ 头与 Lua 元数据；`symbols.xml` 按版本/渠道/OS 匹配 EXE 时间戳或 MD5；CI 做类型尺寸 PR diff（`check-type-sizes.yml` + `tools/compare-sizes.py`，新增类型也必须覆盖）。
- **迁移与版本**：`read_file(loadversion)`/`write_file(loadversion)` 在字段顺序变化时迁移（`df.world.xml:686` `original_save_version`）；"字段顺序即布局"，普通字段禁止手写 offset；`36` 中"不是 compound，注意对齐"与"不是 union，只是复用的位段"（如 `unit_health_flags` 高位含垃圾、某事件 `season` 枚举尺寸）不可学——位域应与布局集中定义。
- **运行时技术（可借鉴为接口思想）**：`VTableInterpose` 优先级链接管虚表（`35-dfhack:library/VTableInterpose.cpp:418-424`）；**协作式暂停点** `CoreWakeup.wait(toolCount == 0)`：模拟线程在帧末固定让路点等待外部工具批量进入，`CoreSuspender` 先登记 `toolCount` 再取递归锁、`ConditionalCoreSuspender` 100 ms 超时（`35-dfhack:library/Core.cpp:1662-1664`、`Core.h:412,468-545`）——自研的对应物不是粗锁，而是"外部动作 = 命令入队 + 帧边界消费"（`wb_api` 的 `enqueue(cmd)` + H04/H05）。插件 ABI 校验 6 项必需符号（`plugin_name/plugin_version/plugin_abi_version/plugin_self/plugin_init/plugin_globals`，`PluginManager.cpp:283-300`）；Lua 沙箱置空 `io.popen`/`os.execute`（`LuaTools.cpp:1934-1945`）并按指令计数 `lua_sethook(..., LUA_MASKCOUNT, 16384)`（文档写 256，代码为准，`LuaTools.cpp:507-509`）。
- **轮询差分事件（只作兜底的反面教材）**：`EventManager` 以高水位 ID + 快照差分 + `freq` 节流推导 15 类事件（`EventManager.cpp:316-460,557-562`）；工作完成判定同时依赖 `completion_timer` 与工人动作计时器，任务数收缩时需重建索引；且存在 `reportStr.find("severed part")` 未与 `npos` 比较的疑似恒真缺陷。结论：**核心事件必须由模拟侧显式 `Fact` 派发**；轮询差分仅用于无回调宿主的观测或兼容导入。
- **教训**：IDL 与生成器是长期维护资产（XSLT/Perl 难读）；字段顺序变更迫使偏移重算；文档/注释与实现漂移以代码为准；`symbols.xml` 每版本/渠道/OS 一张表。`35` 与 `36` 的生成器锚点均已回读，行为性结论（EventManager 误报率、VTableInterpose 成功率）未实测。

### 7.5 逆向方法论与对自研的映射

**方法论（若未来必须对接闭源/遗留格式，按序执行）**：

1. **探针优先**：先写"手工反编译笔记 + 运行时反射/探针"（如 `32` 的 `docs/game-api-notes.md` 361 行），每一条标 版本/渠道/置信度/验证方式；笔记是版本快照，不是契约。
2. **升格为 IDL**：当"要长期跨版本维护、被多个工具共用"时，把探针结果升格为结构 IDL（JSON Schema/RON schema 或 XML 式元语言 + `since`/`original-name`/`ref-target`），**单一事实源**生成读取器、校验器、反射元数据、调试面板与文档；版本化符号表 + CI 尺寸/摘要 diff。
3. **显式事件优先**：能在宿主侧接入回调/钩子就显式派发；只能用轮询差分的场景写明误报率与最小间隔，不作为核心玩法事件的依据。
4. **布局隔离**：位域集中注册表；`size_of`/偏移断言进 CI；禁止裸 `memcpy` 进存档；存档走显式版本化读写。
5. **兼容边界**：文档与代码冲突以代码为准（`35` 的 256 vs 16384、`17-project-alice` 的 zlib vs Zstd）；引用前回码；旧版分支设淘汰窗口（`12-mindustry` 的 legacy if 链、CDDA 大量版本分支不照抄）。
6. **法律与素材红线**：不提取商业素材（§6.6）；只借鉴公开规格、协议与设计原则；导入社区内容时保留来源/许可/作者台账（`CREDITS.csv`）。

**自研映射**：自研**不逆向自身**；需要向前兼容时用 `wb_data` 的 schema 版本/迁移表与 `wb_mod` 的 `data_schema` 四层；"内建扩展点"清单（§6.4）直接对应上述 1–4 的自研版——`wb_api` 纯类型 + `AssetRegistry` + `Fact` + `HookDispatch` + `PerfCounter` + 有界调试桥（仅 debug 构建、loopback、token、准入闸、存档路径沙箱、逐命令线程归属；对应 `MOD-T15`）。

---

## 8. 工具链、调试、编辑器与文档生成

### 8.1 `wb_headless` 子命令与 CI 命令面

`wb_headless` 是"无头验收唯一入口"，不依赖 Bevy，可在开发机/CI/服务器复用：

| 子命令 | 作用 | 关键参数/输出 | 备注 |
|---|---|---|---|
| `replay --verify` | 校验 NWRP 回放；周期比对 `world_hash` | `--hash-every 50`、`--strict`、`--llm-replay strict` | 失败输出 `diverge tick=… part=… entity=…` 并落 desync 包 |
| `replay --record` | 录制对局（命令 + ExternalInput + 初始快照） | `--out game.nwrp`、`--keyframe-every 400` | 与存档/联机共用命令路径 |
| `save verify / dump / diff` | 校验/导出 JSON/比较两份存档首个差异段字段 | `--json`、`--section <id>` | 调试与迁移审计 |
| `save migrate` | 对旧档跑迁移链输出新副本与 `Assumption` 清单 | `--from`、`--out` | 原档只读 |
| `mod lint` | 校验 + 未读字段审计 + 引用可达 + 本地化缺键 + 冲突清单 | `--strict`、`--lax`、`--conflicts`、`--explain <id> <field>` | CI 门禁（`MOD-T*`） |
| `bench` | 整机基准（四档 × 内容档 C0/C1/C2），输出 JSON 报告 | `--threads`、`--save-every`、`--dump-heatmap` | 性能数字唯一验收来源（D-10；尚未实现 `[待实测]`） |
| `map-preview` | 无头生成地图预览/金样图/覆盖率统计 | `--seed`、`--stages`、`--out dir` | 世界生成回归 |
| `serve / join / net-loopback` | 无头排序者/客户端/双实例回环测试 | `--peers 2 --ticks 10000` | `D11`/`MP-T01` |
| `scenario --script` | 脚本化脚本驱动场景（神罚/灾难/对话桩） | `--script scenario.ron` | 与回放同构 |

**CI 分层**（与第 05 册 §10 呼应）：提交级跑 RNG 向量、D1–D11、SAVE-T01…T07、REPLAY-T01（短）、MOD-T01…T16 快集、`wb_headless mod lint`、`cargo tree` 依赖门禁（`wb_sim` 不依赖 `bevy_*`/`wb_mod`/`wb_net`/`wb_narrative`）、`deny(clippy::disallowed_methods)`；夜间跑十年夹具、迁移金样、`--llm-replay strict` 全量录制、`net-loopback` 1 万 tick、跨平台哈希对比预研（L2）。

### 8.2 最小地图工作台：单一写入口、命令式撤销、四级重算

编辑器/工作台不是"主游戏的附属 UI"，而是内容/地图/存档/Mod 的共用基础设施（专题 18 冲突 4/5；`research-multiplayer-mod-llm.md` §3.6.2 的调试面）：

**编辑命令模型**：

```rust
pub struct EditCmd {
    pub id: EditId, pub kind: EditKind,   // Raise|Lower|Smooth|Flatten|PaintBiome|PaintOwner|PaintCulture|PlaceCity|PaintResource|...
    pub area: Area,                        // Circle|Rect|CellSet
    pub params: EditParams,
    pub before: Option<PatchBuf>, pub after: Option<PatchBuf>,   // 逆补丁（仅受影响字段）
    pub cost: Option<ResourceCost>, pub lock_check: bool, pub tick: Tick,
}
pub fn apply(sim: &mut Sim, cmd: EditCmd) -> Receipt {
    validate(sim, &cmd)?;                              // 边界/可编辑性/资源成本（先校验再改世界）
    let patch = capture(sim, &cmd.area, cmd.affected_fields());
    sim.world_map.edit(&cmd);                          // 唯一写入口：内部置 dirty、邻接、版本号
    sim.undo.push((cmd, patch)); sim.redo.clear(); sim.revision += 1;
    schedule_recompute(sim, tier_for(&cmd));           // T0..T3
    Receipt::Applied
}
```

- **单一写入口**：地形/归属/群系/资源的任何改动（神力、笔刷、灾难、读档重建后的编辑、Mod 命令）都必须走 `WorldMap::edit`（设置 dirty、邻接、统计、版本号）；禁止绕过直接写字段（反例 `01-ashfolk` 多路径与 `12-mindustry` 多处直接改 tile）。
- **撤销/重做**：命令对象 + 逆补丁（默认）+ 结构编辑的规划 diff（`19-citybound` 的 `Gesture→Plan→PlanHistory→Project` 思想，`cb_planning/src/lib.rs:489-568`）+ 里程碑快照（重生成/高度图风险操作/批量转换）；栈上限默认 100（`25-fantasy-map-generator` `history=100`）；世界代际/读档/换种子/换 `data_hash` 时清空重做栈；`ops` 段窗口化入档（R1 简报 C-23）。
- **I-03 分阶段对齐**：可视化编辑器后置 P3（〔R0:§3.1.1〕、〔R0:R0-DEC-04〕），本册工作台先做 P1/P2 所需的最小编辑/撤销/校验/导入与 `SafeFields` 离线原型，不新建编辑器 crate，只吸收 LDtk/Tiled/Aseprite/JSON Schema 的编辑体验。
- **四级重算**（专题 18 P7）：**T0** 立即（半径 ≤16 格单格派生：高度偏移、群系、占用、覆盖层脏块）；**T1** 去抖 250–700 ms（有界区域：沿 `flow_dir` 下游到汇流终点/海岸、区域图/寻路/邻接、建筑有效性，可取消、带 `generationRevision`）；**T2** 仅当海平面/全球温度/降雨倍率/CO₂ 改变时 256² 粗格气候重算 + 双线性上采样；**T3** 仅当 seed/尺寸/地形模板/导入时整条步骤表，先里程碑快照、事务回滚，重建期间 `snapshot()` 返回 `Busy`/`null` 禁止半结算存档（学 `01-ashfolk` 的 `#hasPendingEdits`）。连续笔刷合并为一次；编辑结果可标 `lock`（城市/道路不被重生成冲掉；`25` `MapRestoration` 思想）。
- **导入/导出**：PNG 8/16-bit 灰度高度图 + sidecar JSON（`schemaVersion、width/height、kind、seaLevelPx、elevRangeM、seed、generatorVersion、fingerprint、palette`）；校验尺寸/位深/范围/调色板颜色数 ≤ 上限/抗锯齿渐变（颜色图边界必须像素级锐利，否则每个渐变像素被当成独立小板块）/预览缩略图；三工作流 `Random / crust+plate / heightmap-only`；无 sidecar 必须让玩家确认海平面与高程范围；缩放用面积平均而非最近邻。导出 PNG/JSON/GeoJSON 供备份与分享，带 `fingerprint`（`25-fantasy-map-generator` `src/services/io/save.ts:72-221`、`auto-update.ts:131-176`；`26-worldengine` `imex/__init__.py:52-167`）。
- **覆盖层（Overlay）注册表**：`OverlayDesc{ id, label, kind: Continuous|Diverging|Categorical, source: FieldRef|DerivedFn, quantizer: Linear|Log|Quantile|Thresholds, palette/Lut64, granularity: Tile|Province|Mixed, update: DirtyDriven|Slow(sec)|Static, debug: bool, z, legend, persist: false }`；先做海拔/温度/湿度/资源/文化/冲突/疆域 7 层；渲染走"CPU 权威字段 → 每 64×64 区块 RGBA8 纹理或顶点缓冲 → GPU LUT/色带"，α≈0.4 半透明叠加；覆盖层永不落盘（`persist=false`），只在源字段 dirty/切层/读档时重建；不在每帧重画、不逐格建实体（`02-gaia-maker:src/overlay.rs:38-106`、`05-stella-dei` 数据视图、`03-worlds:Manager.cs:2624-2661`、`12-mindustry` 分块缓存）。
- **命名工具**：语义层 `Meaning{pattern, tokens, language_id, salt}` + 词库层 `NameBase`（中文名基：姓氏/城市前后缀/国号/年号词池，`33-zhulu-rebuild` `ChineseNames.json` 思想）+ 纯函数渲染 + 每实体独立随机流 + 三级去重（盐值重抽 → TRIES → 编号）；ID 递增、名与意分离、改名只重渲染不改 `meaning`（专题 18 P5/冲突 6）。

### 8.3 调试、可观测性与故障演练

- **调试控制台（DevConsole，仅 debug 构建）**：类型化命令注册（`[Command]`/参数解析器思想，`11-porcupine-fork` `DevConsole.cs:990-1012`）；命令像核心命令一样走 `World::enqueue`/帧边界，不直接摸 `World`；常用：`tick`、`spawn <species> <n>`、`power <id> <x> <y>`、`apply <patch>`、`save`、`load`、`hash`、`parts`、`why <fact_id>`、`trace on`、`perf`；只在 debug feature 编译，发布构建不存在（防作弊/防污染）。
- **调试面板（DebugPanel）**：F3 单点物理量面板（原始值 + 单位 + 来源，学 `05-stella-dei` `play.zig:986-1046`）；覆盖层数据视图（§8.2）；`PerfCounter` 分阶段/系统/钩子/Mod 耗时与分配计数；`alloc_per_step` 断言；视野/区块状态（热/暖/冷）；Mod 状态（加载顺序、`data_hash`、`content_hash`、钩子耗时、`ModFault` 列表）；`wb_headless dump --json` 可在无头环境拉同一份数据。
- **错误与失败可观测**：所有加载/读档/回放错误都有结构化错误码 + `(file:line:col)` + 修复建议；`LoadError` 8 变体；`RejectReason` 可读（给网络意图/命令）；`Fact::ModFault`/`ModBudgetExceeded` 限频；`Fact::LlmBudgetExhausted`；日志分级（error/warn/info）；`--trace <scope>` 只开局部；失步包（§4.3）；"诊断开关不改变哈希"（日志与 `Fact` 展示不参与 `world_hash`）。
- **确定性巡检**：`--hash-every`、`--parts`；每次存档/读档前后哈希断言（防静默漂移）；跨线程/分批对拍进 CI。

### 8.4 文档生成：一处 schema、多处产物

**原则**：文档是产物，不是第二真相；能生成的不要手写（"字段三处手工同步"是项目群高频坑，`01-ashfolk` 帧契约、`33-zhulu-rebuild` 自检常量与注册表漂移、`w06` 回调静态性文档矛盾均属此类）。

| 产物 | 来源 | 生成方式 | 验收 |
|---|---|---|---|
| `content.schema.json` | `wb_data` 的 `Def` 宏/注册表 | `build.rs` 或 `wb_headless schema dump` | CI 断言 schema 与结构体一致；PR diff 审阅 |
| 图鉴/参数表（TOML/JSON/CSV） | 同一 `DefSchema` + 游戏数值列 | `wb_data export --format json/toml/csv` | 与运行期 RON 往返等价；导出只含"可调参"子集 |
| Mod 作者文档（字段表、钩子表 H01–H19、Patch 语法、错误码） | `DefSchema` + `HookDispatch` 注册表 + 错误枚举 | 文档生成器（Markdown）；钩子 `since`、权限、顺序键从代码读出 | 缺字段/缺钩子文档即 CI 红 |
| LLM 工具/候选 schema | 同一 `ActionSpec`/`DefSchema`/`WorldView` 分页接口 | 代码常量渲染进 prompt + JSON Schema | 契约测试：prompt 中枚举/范围 = 代码常量（修 29 枚举错配） |
| 本地化键表 | RON 键引用扫描 + `.ftl/.json` | `wb_headless mod lint --loc` | 缺键/孤儿键报告 |
| 存档格式文档 | `WBSV` 头/TOC/段枚举（单一源） | 段注册表（每段声明 id/name/version/hash flag）→ 表格 | `file_hash`/段号/大小估算由脚本回填 |
| 测试/验收清单 | `MOD-T*/SAVE-T*/REPLAY-T*` 元数据 | 测试名 + 断言摘要导出 | 与实际测试计数一致 |
| 素材/许可报告（`art_report.html`、`CREDITS.csv`、`art.lock.json`） | `species_art.ron`/`parts.ron`/`licenses/SOURCES.csv` | `make art` 管线（§6.6） | 外部素材 100% 登记；AI 辅助字段齐全；截图回归 |

**文档纪律**：文档标版本与"已实现/未实现/实验"（`26-worldengine` README 宣称雨影而代码不读 elevation/风 的反面教训）；任何"性能/科学宣称"必须回代码核对；关键契约由测试锁定或从代码生成；不把 `README` 营销语当结论（DR-07）。

### 8.5 测试/验收编号总表（与蓝图 23 章对齐）

- **SAVE-T01…T07**：见 §4.4；迁移补齐 `migrate_all_samples`。
- **REPLAY-T01…T04**：见 §4.4。
- **MOD-T01…T16**（`research-multiplayer-mod-llm.md` §3.7）：T01 加载顺序与 `(base+add)*mul`；T02 延迟继承；T03 环/冲突与回滚；T04 补丁路径/类型/删除不存在项；T05 未读字段；T06 热重载 `data_hash` 变化默认拒绝 / `SafeFields` 白名单 + `Fact`；T07 未知 `mod_data` 命名空间保留；T08 缺 Mod 握手 `ContentMismatch`；T09 钩子 panic/超 fuel；T10 处理器顺序确定；T11 脚本（重访后）无文件/网络/墙钟 import；T12 意图顺序打乱仍同哈希；T13 脚本字节码进 `rule_hash` 回放一致；T14 `api_version`/模块哈希变化拒绝；T15 调试桥路径穿越/超限/符号链接/慢读被拒且主线程不阻塞；T16 新下载默认禁用 + 首次安全提示。当前脚本类用例标 `[C-lite deferred]` 仅保留模板。
- **DOC-T**：schema→导出往返、钩子文档齐全、缺 locale 检测。

---

## 9. 自研落地清单（Must/Should/Nice）

> 工作量以"1 名熟悉 Rust 的开发者日"计 `[设计估算]`；风险指返工/兼容风险。锚点与专题 12/13 的 M/S 表一致并合并去重。

### Must（P0–P1，不做就会在三个月内重构）

| # | 动作 | 技术方案（可直接落地） | 参考项目与锚点 | 工作量/风险 |
|---|---|---|---|---|
| M-06-01 | **`wb_core::rng` + `SystemId` 总表 + `OrderKey` + 测试向量** | `derive_seed/stream/below/chance_permille`（〔R0:C-02/HASH-01〕）；`wb_core::sys` 常量表（核心 0x0001..=0x7FFF，总表 74 行；Mod 0x8000..=0xFFFF）；每调用点 `SaltTag` 常量、无计数器；`#[deny(clippy::disallowed_methods)]`；RNG 向量测试 | `17-project-alice:tests/determinism_tests.cpp:12-28`；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991` 位置哈希；`33-zhulu-rebuild:DeterministicRandom.cs:16-56`；`06-rim-rs:rand.rs:64-83` | 2–3 日 / 低 |
| M-06-02 | **`wb_api` 四件套 + `Issuer`/`Command` 扩展** | `Command{seq,commit_tick,issuer,kind}`、`IntentEnvelope`、`Receipt/RejectReason`、`WorldView`（分页/只读/稳定 ID 序）、`Fact`、`AssetId/ModId`、`HookId/HookCtx/CommandOutbox/Fuel`、`Capability`；Mod/LLM/网络/回放只是不同 `Issuer` | `32-worldbox-mcp:AssetCatalog.cs:46-72`；`34-worldbox-multiplayer:WbmpApi.cs:23-41`；`13-widelands:production_program.cc:1231-1255` | 4–6 日 / 中 |
| M-06-03 | **`wb_data` 原型库（I-03 P0）+ 阶段 0–5 加载管线 + 继承/Patch 语义 + 校验 + 未读字段审计** | Rust 类型 SSOT + RON + `ContentDiagnostic` + `deny_unknown_fields`；`DefId=(mod_id,local)`；deferred 环检测；规则原子 `wb_data::dsl::atoms` 单真源（M-04）；`Replace/Merge/Append/Prepend/Remove/Relative/When`（闭集 append/override/remove 展开）；`provenance` 来源追踪；`validate()` 清单；`--mods.lax`；错误带 `(mod_id,file:line:col,path,期望/实际)` | `18-cataclysm-dda:src/generic_factory.h:245-286`、`flexbuffer_json.cpp:249-288`；`14-space-station-14:EntityPrototype.cs:140-157`、`Content.YAMLLinter/Program.cs:81-108`；`27-neighborly:definition_compiler.py:26-49`；`15-ss14-docs:yaml-inheritance-guide.md:116-293` | 8–13 日 / 中高 |
| M-06-04 | **三分指纹：`data_hash`/`content_hash`/`rule_hash`/`generator_fp`** | 按 §3.4 公式；字段值参与 `content_hash`；排序规范序列化；`DataRevision` 失效派生缓存；`06-rim-rs` 反例做测试负例 | `12-mindustry:SaveVersion.java:627-676`；`NetworkIO.java:120-133`；反例 `06-rim-rs:sim/save.rs:92-124` | 3–5 日 / 中 |
| M-06-05 | **`wb_save` WBSV 容器 + 段 0–22（〔R0:C-03/SAVE-00…22〕 + footer）+ 读档九步 + 原子写/3 代备份/quarantine + 安全外部导入** | 段 0 magic/1 `header_toc`/2 world_id/3 rule_hash/4 data_hash/content_hash/5 clock_rng_root/6 id_highwater…；TOC/段哈希/尾 `file_hash`；`meta` JSON 在段 1；热段列式/postcard；段 20/21/22 类型；`save.tmp→fsync→rename→fsync(dir)`、`.bak.1/.bak.2`、坏档隔离；路径包含/stat/上限/撕裂读检测 | `33-zhulu-rebuild:ZhuluSaveCore.cs:55-158,164-242`；`12-mindustry:SaveVersion.java:64-88`；`32-worldbox-mcp:SaveFileReader.cs:43-104` | 8–12 日 / 中 |
| M-06-06 | **迁移链框架 + `Assumption` + 内容 ID 迁移表 + 旧档金样夹具** | `format_major/minor` + 每段 version；`MIGRATIONS[v]` 纯函数；更高版本拒绝；禁 `serde(default)`；v1 金样 + `migrate_fixtures`；`Loaded{assumed}` 展示 | `18-cataclysm-dda:src/savegame.cpp:84-160`、`item_factory.cpp:4674-4835`；`25-fantasy-map-generator:auto-update.ts:131-176`；`23-thrive:docs/saving_system.md:16-160` | 4–6 日 / 中（旧分支长期成本） |
| M-06-07 | **NWRP v1 + `--replay --verify/--diff` + 失步证据包** | 头（build/content/rule/gen）+ 初始快照 + 记录（Cmd/StateHash/Speed/Pause/ExternalInput/End）；`first_diverge`；`desync-*.zip`；CI 录 2000 tick | `13-widelands:replay.cc:201-268`、`game.cc:147-182`；`17-project-alice:tests/determinism_tests.cpp:95-119`；`14-space-station-14:IReplayRecordingManager.cs:29` | 5–7 日 / 中 |
| M-06-08 | **确定性/存档/Mod 测试矩阵（提交级）** | D1–D11；SAVE-T01…T07；MOD-T01…T10/T16；损坏/截断/高版本注入；`roundtrip_current`；`save_from_mid_action` | 草案 12/14；`03-worlds:SaveLoadTest.cs:15-80`；`13-widelands:regression_test.py` | 6–9 日 / 低–中 |
| M-06-09 | **`wb_mod` 清单 + 依赖求解 + 事务式启用 + `mod_data` 编解码 + 热重载三档** | `ModManifest` 四层版本；三色 DFS + Kahn + 版本范围 + Commit/Rollback；三段栅栏；SystemId 分配表（段 17）+ patch 摘要（段 19）+ `mod_data`（段 20）；`ArcSwap<DataPack>` + `DataRevision`；`Off/NewWorldOnly/SafeFields`；不承诺卸载 | `31-neomodloader:ModEnablePlan.cs:5-20`、`ModDepenSolveService.cs:84-109,144-172`、`InstalledMod.cs:76-85`；`14-space-station-14:PrototypeManager.cs:341-350` | 8–12 日 / 中 |
| M-06-10 | **`HookDispatch` H01–H19（v0 先 10–12 个 Must 点）+ 预算/异常隔离/注册冻结** | §6.3 伪代码；顺序键 `(phase_rank, priority, mod_load_rank, handler_id)`；fuel/panic 隔离；`Fact::ModFault` 限频；`Fact::DataHotReloaded`；`capabilities.query` | `w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16`；`14-space-station-14:EntityEventBus.Directed.cs:533-570`；`35-dfhack:Core.cpp:1662-1664` | 5–8 日 / 中（钩子表是永久 API） |
| M-06-11 | **规则 DSL（RuleDef/条件/效果闭集）+ 加载期编译 + 校验** | `research-content-creature-rules.md` §3.2–3.6 的 `Trigger/Condition/Effect` 枚举；`Derived` 展开 `CompiledRule`；`weight/priority/cooldown` 范围；与 LLM 候选同源；`Chance` 走 `stream` | `13-widelands:production_program.cc:1231-1255`；`03-worlds:DecisionLoader.cs:64-89`；`07-keeperrl:effect_type.h:435-452`；`28-cultivation-world-sim` 动作注册表（只作正例） | 6–10 日 / 中（P2 也可，但 schema 预留） |
| M-06-12 | **工具链基础设施：`wb_headless` 子命令 + `dump --json` + `mod lint/explain` + CI 门禁** | §8.1 命令表；`cargo tree` 门禁；lint；`--validate-mods`；`--hash-every`；`--save-every --resume` | `14-space-station-14:Content.YAMLLinter/Program.cs:81-108`；`36-df-structures` CI 尺寸 diff 思想；`13-widelands:regression_test.py` | 5–7 日 / 低 |

### Should（P1–P2，显著提升可维护性与生态）

| # | 动作 | 技术方案 | 参考 | 工作量/风险 |
|---|---|---|---|---|
| S-06-01 | **编辑器最小工作台（单一写入口、EditCmd 撤销/重做、四级重算、PNG+sidecar、覆盖层注册表、F3 面板）** | §8.2；`ops` 段窗口化入档；重算可取消带 `generationRevision`；覆盖层 `persist=false`；7 个必需图层 | 专题 18 P6–P8；`01-ashfolk:water-recomputation.ts:11,101-117`；`25-fantasy-map-generator:map-restoration.ts:65-144`；`12-mindustry:Tile.java:240-299,609-705`；`02-gaia-maker:overlay.rs:38-106` | 10–15 日 / 中高 |
| S-06-02 | **`Def` 过程宏与 schema→文档/导出/JSON Schema** | `#[derive(Def)]` 生成 `serde`/校验/字段元数据/导出；`build.rs` 出 `content.schema.json`；文档生成器读钩子表与错误枚举 | `36-df-structures:StructFields.pm:667-690`；`12-mindustry:EntityIO.java:47-80`；`17-project-alice:REPORT.md:179-215` | 5–8 日 / 中 |
| S-06-03 | **资源覆盖 VFS + 配置 schema/state 合并 + 本地化缺键门禁** | 统一 `load(path)`（base→依赖→Mod）；配置默认值单一源 + 类型宽松转换/越界夹取 + 原子保存；`zh-CN`/`en` 双表；缺键严格告警 | `31-neomodloader:ModConfig.cs:423-440`、`ResourcesPatch.cs:157-180`；`08-dwarfcorp:AssetManager.cs:54-62`；`10-project-porcupine:ModsManager.cs:204-221` | 5–7 日 / 中 |
| S-06-04 | **增量/脏快照存档（默认关）+ 关键帧 + 冷热分页懒加载** | `DirtySet`+`Manifest` 链；每 N 次全量；`rkyv` 仅当解码超 500 ms 再评估；观察器按 4 KiB 页读 `life_archive/beliefs` | 专题 12 A7/S2/S4；`18-cataclysm-dda:mapbuffer.cpp:114-365` | 5–8 日 / 中（一致性风险高） |
| S-06-05 | **有界调试桥（仅 debug 构建）+ `PerfCounter` + 调试面板** | 固定三原语 + `list_*` + `capabilities`；loopback + token + 准入闸 + 存档路径沙箱 + 逐命令线程归属；`PerfCounter` 分阶段/钩子/Mod | `32-worldbox-mcp:MainThreadDispatcher.cs:25-40,94-116`、`HttpBridge` 四件套；`12-mindustry:Logic.java:464-500` | 5–8 日 / 中（安全边界） |
| S-06-06 | **`wb_narrative` 录制/回放 + `--llm-replay strict` + `ExternalInput` 段 22 + 预算熔断** | 录制键 `blake3(task‖schema‖template‖canonical context‖model‖params)`；`ReplayPolicy{Strict,RecordIfMiss,Record,Template}`；任务预算表与熔断；审计 JSONL；`source∈{Llm,TestFallback,Replay,Template}` | 专题 17 P6/P7；`research-multiplayer-mod-llm.md` §4.5–4.6；`33-zhulu-rebuild:LlmCommentStore.cs:24-46` | 6–10 日 / 中（默认 feature 关） |
| S-06-07 | **素材/许可管线入库 + CI** | `src/build/atlas` 分层；`aseprite -b` + `pack_atlas` + checker；`art_manifest.json`+`CREDITS.csv`+`LICENSES/`；`ai_assisted` 登记；截图回归显式审批 | `ext-research-art-tools-assets.md` §6；LPC 生成器模式（`parts.ron`/`palette ramps`/`credits[]`） | 5–8 日 / 中 |
| S-06-08 | **Workshop/本地分发的下载治理（P3 前）** | 本地目录默认禁用 + 首次确认 + 失败回滚；目录分页上限 + 串行队列 + 超时/退订；信任分级；`mod_policy` | `31-neomodloader:ModDownloadService.cs:204-226`、`WorkshopCatalog.cs:27-48`、`WorkshopDownloadQueue.cs:100-285` | 5–8 日 / 中 |
| S-06-09 | **`wb_headless map-preview` + 世界生成阶段金样 + 指纹** | 每阶段子种子/耗时/热图；金种子回归；`generator_fp` 入档；阶段可单独重跑 | 专题 18 P4/M2/M10；`26-worldengine:generation.py:218-233`；`25-fantasy-map-generator:generation-pipeline.ts:38-85` | 4–6 日 / 中 |

### Nice（P2–P3，有余力再做）

| # | 动作 | 说明 | 参考 |
|---|---|---|---|
| N-06-01 | **C-lite 沙箱脚本层重访评估** | 仅当 I-01 重访四条件全满足：不建 crate、不公开 ABI 前先跑 `prototype/script-bench`；WIT host imports/fuel/内存上限/模块哈希进 `rule_hash`；Lua 仅受限子集且联机禁 | I-01 verdict；专题 13 N1/N2；`16-veloren:plugin/module.rs:33-41` |
| N-06-02 | **内容/资产按哈希分发（Mindustry 式）** | 资产哈希列表 → 客户端 `has(hash)` → 请求缺失 → 增量流；本地缓存按哈希命名/去重/容量淘汰/白名单 | `12-mindustry:NetworkIO.java:120-133`；`31-neomodloader` 下载治理 |
| N-06-03 | **内容寻址回放/存档分享与 Fork** | `blake3` 规范内容作 ID + `parent_id` 记 Fork；带内容包清单；隐私清理 | `21-sandspiel:functions/src/index.ts:138-139`（仅思路） |
| N-06-04 | **模组工坊/浏览器/签名** | 页签→栏目→按钮 UI 扩展；Verified 签名；上传审核最小流程；AI 内容披露闭环 | `31-neomodloader:WorkshopCatalog.cs`；`w06` |
| N-06-05 | **CLI 迁移/巡检/导入工具完善** | `save diff --field`、`save migrate --batch`、`mod explain --all`、doc 生成 CI 报告、`art_report.html` | 专题 12 S4；`36-df-structures` |
| N-06-06 | **逆向/兼容工具链（仅观测或导入社区内容）** | IDL（JSON Schema + `since`/`original-name`/`ref-target`）→ 生成读取/校验/元数据；版本化符号表；CI 尺寸/摘要 diff；轮询差分只作兜底 | `36-df-structures:StructFields.pm:667-690`、`codegen.pl:43-54`；`35-dfhack:EventManager.cpp:557-562`（仅观测） |
| N-06-07 | **慢校验/压缩调参实测** | 对 5.34 MiB 档测 CRC32/xxh3/blake3 耗时；zstd level 1–3 压缩率与存档 ≤8 MiB 目标；地形字节平面 RLE 实测 | `EV-P14` 的 5.52 ms FNV-1a 陷阱；专题 12 N6 |
| N-06-08 | **多语言/异族语名基** | 中文名基（33 词池）+ 语义 `Meaning`；可选异族音系名基；三级去重；改名级联 | 专题 18 P5；`25-fantasy-map-generator:meanings.ts:163-196` |

---

## 10. 本册决策记录建议

本册已落盘两篇 Agent Note 草稿（严格格式，已通过 `verify-agent-note-tree`/`verify-agent-note-format`，路径供主进程审阅后择优晋升到 `.agents/notes/implemented/architecture/`）：

1. `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-06-save-replay-external-input.md` — **存档段 0–22、NWRP 回放与外部输入契约**：WBSV 容器/段表、迁移链与禁 `serde(default)`、原子写、`world_hash` 覆盖范围、`ExternalInput`/叙事不进哈希、失步取证。对应裁决 E5–E10。
2. `synthesis/volumes/notes/implemented/architecture/2026-12-17-vol-06-content-overlay-hooks-script-layer.md` — **数据驱动与 Mod 扩展契约**：RON 原型库 + 阶段 0–5、继承/Patch 语义、H01–H19 钩子与 `wb_api` 四件套、事务式启用、版本四层、I-01 方案 B 与 C-lite deferred、拒绝 Harmony/反射/热编译、不承诺卸载。对应裁决 E11–E14。

**建议主进程沉淀的决策要点（摘要）**：

- **D-ADR-06A 存档段号（按 R0 v0.3.1，唯一方案）**：`C-03/SAVE-00…22` + `SAVE-FOOTER` + 子区 16A–16E/18A–18D；段 0 `magic`、1 `header_toc`、2 `world_id`、3 `rule_hash`、4 `data_hash/content_hash`、5 `clock_rng_root`、6 `id_highwater`、7 `roster`、8 `kin_edges`、9 `custody_reservations`、10 `chunks_state`、11 `jobs_ops`（含 `ops` 窗口 W=4096/硬顶 65536）、12 `beliefs`、13 `outbox`、14 `facts`、15 `transport`、16 `world_state`（16C 天气/灾害含 `ScheduledOp`、16D 信仰/神话）、17 `mods`（含 SystemId 分配表）、18 `terrain`（18C 元素层、18D `edit_log`）、19 `patches`、20 `mod_data`、21 `narrative_log`、22 `external_inputs`；`DECISIONS-BASELINE §4`/DB 0–19 与 20–28 deprecated 作废；12/19/21/23/24 章统一引 `〔R0:C-03/SAVE-*〕`。
- **D-ADR-06B 确定性随机（按 R0 HASH-01）**：`derive_seed(seed, sys, entity, tick, salt: u64)` + 固定 `SaltTag`、无计数器（〔R0:C-02/HASH-01〕）；有状态 `Rng{s}` 状态随所属权威状态保存，段 5 只含 `world_seed`；Mod `SystemId` 0x8000–0xFFFF 按 `(topo_layer, mod_id)` 分配，分配表入段 17 `mods` 与 `content_hash` 元数据（〔R0:C-02/SYS 分配规则〕）。
- **D-ADR-06C 内容格式与继承语义**：RON 主格式、`wb_data` 名称冻结、`ContentDiagnostic` + 未读字段审计；多父"首父优先"+列表整体替换（仍待确认 O-06-2）；Patch 闭集与来源追踪；规则原子 `wb_data::dsl::atoms` 单真源（M-04）；I-02 B0 权重/参数表（`weights.ron`，无新 crate）；I-03 分阶段 B（P0–P3；P3 编辑器后置）；`data_hash/content_hash/rule_hash` 三分（〔R0:C-03/SAVE-03/04〕）。
- **D-ADR-06D 扩展边界**：I-01 B adopted / C-lite deferred / D 后置；`wb_script` 保留名、不创建（13 active + 1 reserved，〔R0:C-03/CRATE-06〕）；五条硬约束写入 `wb_api`（`Observation/Intent/HookHost/HookId`，〔R0:C-03/TYPE-19〕）；H01–H19 为永久钩子表（`since_version`）；WASM 脚本化 Mod 运行时 deferred（P3 可选、`wasmi` 默认/`wasmtime` 仅离线）；不公开 ABI、不承诺运行期卸载、不提供 Harmony/反射/热编译。
- **D-ADR-06E 回放与外部输入**：`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；`StateHash{tick, world_hash, parts}`（〔R0:C-03/TYPE-17〕）；`NarrativeLog` 进段 21 与 `file_hash`、不进 `world_hash`；`ExternalInput` 段 22 `kind ∈ {Llm, Manual, Patch}`；`--llm-replay strict` 进 CI（`GATE-15`）；LLM 默认关闭。
- **D-ADR-06F 工具链与预算一致性**：`wb_headless` 为无头验收唯一入口；`bincode`/`rand` 不进内核（〔R0:C-03/ENV-01〕）；`blake3` 校验；文档/schema/工具同源生成；素材许可台账与 AI 辅助登记进 CI；预算引用 `R0-DEC-09`（1024² 常规 2.32/峰值 4.00 ms；Planning 峰值 0.80＝4u 0.30＋4p 0.50；PathQueue 1.0 ms 峰值上限/硬守卫；时间轮 4096 桶〔R0:C-02/WHEEL-01〕），旧 PB 九行数字作废。
- **D-ADR-06G R0 引用纪律**：本册所有跨章契约以 `〔R0:…〕` 引用 `CONTRACTS-R0.md` v0.3.1；发现缺项走 INBOX `[CONTRACT-CHANGE]`，不在分册/章内另立。

---

## 11. 开放冲突与待裁决事项

> R0 v0.3.1（`synthesis/blueprint/CONTRACTS-R0.md`，2026-12-18）已由主进程裁决生效，为字段/SystemId/阶段/分频/crate/存档段号/预算/类型的唯一权威（〔R0:§0〕、〔R0:§6.1〕）；下列条目按该裁决更新。本册不自行改写其他文档。

### 11.1 已关闭（已按 R0 v0.3.1 对齐，不再待裁）

| 编号 | 原议题 | R0 裁决/落点 | 本册处理 |
|---|---|---|---|
| O-06-1 | 存档段号碰撞（元素层 19/天气 21 vs 20–22） | `R0-DEC-08`；`C-03/SAVE-00…22` + `SAVE-FOOTER` + 子区 16A–16E/18A–18D；`jobs_ops` 归段 11、`edit_log` 归 18D、`weather_hazard`→16C、`faith_myth`→16D、`elem_layer`→18C；DB 0–19/20–28 与 BL-C-26 23–28 作废 | §3.2/§3.3 已按 R0 逐行重写；删除"本册权威段表"字样 |
| O-06-3 | salt 计数器是否入档 | `C-02/HASH-01`：salt 为固定标签不是计数器，删除各系统 salt 计数器入档；段 5 只含 `world_seed` | §2.2 已按 HASH-01 改写 |
| O-06-4 | `state_hash` vs `world_hash` | `C-03/TYPE-17`：`StateHash{tick, world_hash, parts}` | §2.3 统一引用 TYPE-17 与 `GATE-06` |
| O-06-6 | `mod_data` 与严格校验边界 | `C-03/SAVE-20`：仅登记为"影响模拟"的键经注册槽进哈希，展示类不进；未知命名空间保留；全部进 `file_hash` | §3.3/§6.5 已对齐 |
| O-06-7 | `ExternalInput` 双落点与体积 | `C-03/SAVE-22`：`{seq,tick,kind:Llm/Manual/Patch,prompt_hash,body}`；大体积可外置，段内保留 key 索引与路径校验 | §3.3/§4.2 已对齐 |

### 11.2 仍开放/待确认

| 编号 | 事项 | 现状/依据 | 本册暂用口径 | 建议 |
|---|---|---|---|---|
| O-06-2 | 多父继承顺序（首父优先 vs 后者覆盖） | SS14 规范 / `research-multiplayer-mod-llm.md` §3.2.3；R0 未覆盖内容继承语义 | 首父优先 + 列表整体替换 + 显式 override | 主进程确认后同步 20/23 章 |
| O-06-5 | 迁移框架与旧档金样时点；草案 12 旧段号→R0 0–22 的重编号迁移器 | `R0:R0-OPEN-06` 要求 12 章给迁移器与金样（GAP-P19）；R0 只冻结新段号 | P0 建版本头 + 框架 + 一个 v1 往返夹具；首次对外发布前补齐迁移链与金样 | 12 章 owner + 主进程定 M 门 |
| O-06-8 | `SafeFields` 白名单判据与"不改规则拓扑"边界 | 专题 13 C11/F4；I-03 P2 仅"离线原型"（〔R0:§3.1.1〕） | 白名单字段 schema 标 `#[hot]`；增删定义/改枚举/改引用→`RestartRequired` | 23 章给判据示例 |
| O-06-9 | 未知段/未知 `mod_data` 再保存的 `file_hash`/`world_hash` | R0 SAVE 约束④：全部进 `file_hash`、不进 `world_hash`；未知 patch/pin 保留 | 再保存重算 `file_hash`，保留未知字节；`world_hash` 不含展示数据 | 留痕，无需裁决 |
| O-06-10 | `--llm-replay strict` 进 CI 与 LLM 默认关闭的张力 | 专题 17 K17-6；`C-04/GATE-15`（待激活） | CI 仅跑模板录制/确定性 fallback；真 LLM 录制放夜间/可选 job | 主进程定 CI 预算 |
| O-06-11 | I-02 B0 权重表在 20 章的内容字段落点 | `R0-DEC-12`：归 `wb_data`（`weights.ron`），无新 crate；字段表待 20 章 | 本册只给数据机制与"可解释理由"契约 | 20 章 owner 与 03 章对齐 |


---

## 12. 参考来源索引

### 12.1 专题（主来源）

- `synthesis/themes/12-save-determinism-replay.md`（§共识 C12-01…C12-12、分歧 D12-01…D12-09、算法 A1–A9、证据锚点 122 条）及附录 `12-save-determinism-replay.appendix.md`
- `synthesis/themes/13-data-driven-modding-reverse.md`（§C1–C16、F1–F6、P1–P8、锚点 A1–A26/B1–B18/C1–C19/D1–D13/E1–E32）
- `synthesis/themes/14-multiplayer-networking.md`（§C1–C13、K1–K10、P1–P10、避坑 14 条、锚点 88 条）
- `synthesis/themes/17-llm-agent-world-sim.md`（§0–12、K17-1…K17-7、P1–P10、死路径评述、锚点）
- `synthesis/themes/18-map-generators-editors.md`（§共识、冲突 1–6、P1–P8、避坑 16 条、Must/Should/Nice）
- `synthesis/themes/04-architecture-paradigms.md`、`11-performance-parallel-gpu.md`、`20-engineering-pitfalls-community.md`（跨切面；crate 边界/性能/工程纪律）
- `synthesis/themes/01-worldgen-terrain.md`、`02-ecology-biomes.md`、`03-cellular-automata-grid-physics.md`、`05-simulation-loop-scheduling.md`（L1/L2/L3、字段注册表、确定性与积分、A-01/A-02/A-03 落点）

### 12.2 蓝图研究稿与裁决/治理文件

- `synthesis/blueprint/CONTRACTS-R0.md` v0.3.1（**唯一权威**：C-01 字段、C-02 SystemId/阶段/分频/HASH-01、C-03 crate/TYPE-01…35/ID/SAVE-00…22、C-04 预算/GATE、§5 引用语法、§6.1 R0-DEC-01…21；本册以 `〔R0:…〕` 引用）
- `synthesis/CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、DR-01…DR-08、C-03/C-04、D-01…D-10、§E I-01/I-02、§F R0 裁决）
- `synthesis/blueprint/SHARED_CONTEXT.md`、`synthesis/blueprint/PERF_BUDGET.md` v1.1（EV-P01…P35；§2.3/§3；旧 §3.3 九行阶段预算已被 `R0-DEC-09` 取代）、`synthesis/blueprint/prototype-results.md`
- `synthesis/blueprint/evidence-ledger.md` v1.2（EV-01…EV-30；EV-P01…P35 已合入 §7.2；§1 状态戳体系、§6 检查建议）
- `synthesis/blueprint/research-multiplayer-mod-llm.md`（§0–§5：§2 命令/快照/校验、§3.1–3.7 Mod、§4 LLM、§5.1 段 20–22 与 D9–D11）
- `synthesis/blueprint/research-content-creature-rules.md`（§2.3–2.6 格式/管线、§3 规则 DSL、§6 制作与校验门禁、§7 性能预算）
- `synthesis/blueprint/ext-research-sim-foundations.md`（§7 序列化/存档 crate 选型、§10 Workspace、§12 SF-01…SF-22）
- `synthesis/blueprint/ext-research-art-tools-assets.md`（§0/§2 工具链、§3 素材许可、§4 动画规范、§5 观感验收、§6 生产管线、§7 素材组织）
- `synthesis/blueprint/research-prior-lessons.md`（K-01…K-16 有效做法、§4 数字治理 PL-01…PL-22、DR 请求）
- `synthesis/blueprint/R1_CHAPTER_BRIEFS.md`（12/13/17/23/24 章"必须吸收/禁止"；C-09/C-20/C-23/C-26；历史参考——其旧段号/旧预算以 R0 v0.3.1 为准）
- `synthesis/MASTER_OUTLINE.md`（分册 06 大纲）
- `synthesis/ideas/I-01-scriptable-creature-api/verdict.md`（B adopted / C-lite deferred / D 后置；重访四条件）
- 草案：`从零开始的全新worldbox文档大全（也是最初的草案）/12-确定性存档与重放.md`（§0–§12）、`17-参考资料与学习清单.md`（只读）

### 12.3 关键项目锚点（按 project_id）

- **13-widelands**：`src/logic/game.cc:147-182,976-1015,1027-1032`；`src/logic/replay.cc:53-56,201-268`；`src/economy/economy.cc:856-878`；`src/scripting/lua_root.cc:942-960`；`src/logic/map_objects/description_manager.cc:74-100`、`tribes/production_program.cc:1231-1410`；`src/network/gamehost.cc:706-721,2105-2180`；`src/logic/game.h:67-107,475-508`；`src/commands/cmd_queue.h:28-46`
- **17-project-alice**：`src/gamestate/system_state.hpp:890`；`src/gamestate/system_state.cpp:4937-5570,5592-5628`；`src/gamestate/commands.cpp:6118-6166`；`src/gamestate/serialization.cpp:114-125`；`src/network/network.cpp:1583`；`tests/determinism_tests.cpp:12-119,240-405`
- **20-powder-toy**：`src/simulation/Snapshot.cpp:3-45`；`src/simulation/SnapshotDelta.cpp:5-75`；`src/client/GameSave.cpp:466-606,2689-2695`；`src/common/tpt-rand.cpp:12-23`
- **12-mindustry**：`core/src/mindustry/io/SaveVersion.java:64-88,213-288,604-676`；`annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:47-123,131-231`；`core/src/mindustry/net/NetworkIO.java:120-133`；`core/src/mindustry/mod/DataPatcher.java:31-41`；`core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48`；`core/src/mindustry/core/NetClient.java:630-633`；`NetServer.java:38-44,848-851`
- **18-cataclysm-dda**：`src/generic_factory.h:245-286`；`src/flexbuffer_json.cpp:249-288`；`src/init.cpp:955-960`；`src/savegame.cpp:84-160`；`src/item_factory.cpp:4674-4835`；`src/mapbuffer.cpp:114-365`；`src/mod_manager.cpp:185-210`
- **14-space-station-14 / 15-ss14-docs**：`RobustToolbox/Robust.Shared/Prototypes/EntityPrototype.cs:140-157`；`PrototypeManager.cs:341-350`；`Content.YAMLLinter/Program.cs:81-108`；`RobustToolbox/Robust.Shared/GameObjects/EntityEventBus.Directed.cs:533-570`；`EntitySystemManager.cs:243-255`；`EntitySerializer.cs:43,102`；`Resources/migration.yml:1`；`15-ss14-docs:src/en/ss14-by-example/yaml-inheritance-guide.md:116-293`、`partial-prototypes.md:59-316`、`prediction-guide.md:433-507`
- **06-rim-rs**：`crates/rimworld_sim/src/sim/save.rs:28-124,133-152,199-253`；`crates/rimworld_sim/src/rand.rs:64-83`；`crates/rimworld_defs/src/inherit.rs:39-70`；`crates/rimworld_sim/src/camera.rs:28-42`
- **01-ashfolk**：`src/simulation/saved-world.ts:204-224,335-344`；`src/generation/generation-fingerprint.ts:45-111`；`src/simulation/simulation.ts:272-278,340-343,375-410`；`src/simulation/water-recomputation.ts:11,101-117`；`docs/plan.md:80-101,685-694`
- **07-keeperrl**：`main_loop.cpp:96-98`；`game.cpp:52-68`；`pretty_archive.cpp:130-160,378-436`；`content_factory.cpp:329-360`；`effect_type.h:435-452`
- **08-dwarfcorp**：`DwarfCorp/AssetManagement/GameSave/ChunkFile.cs:17-97`；`AssetManager.cs:54-62`；`WorldTime.cs:65-76`
- **16-veloren**：`rtsim/src/data/mod.rs:37`；`rtsim/src/rule/migrate.rs:21-205`；`common/state/src/plugin/module.rs:33-41`；`server/src/sys/entity_sync.rs:246-298`
- **31-neomodloader**：`services/ModEnablePlan.cs:5-20`；`services/ModDepenSolveService.cs:84-109,144-172`；`services/InstalledMod.cs:76-85`；`api/IMod.cs:10-13`；`api/ModConfig.cs:423-440`；`api/ModFeatureManager.cs:80-109`；`services/ModCompileLoadService.cs:1051-1071`；`utils/ModReloadUtils.cs:1070-1089`；`utils/ResourcesPatch.cs:157-180`；`general/game/extensions/DataExtension.cs:18-40`；`services/ModDownloadService.cs:204-226`；`services/WorkshopCatalog.cs:27-48`；`services/WorkshopDownloadQueue.cs:100-285`；`REPORT.md:411-457`
- **32-worldbox-mcp**：`mod/src/WorldBoxBridge/Reflection/AssetCatalog.cs:46-72`；`Threading/MainThreadDispatcher.cs:25-40,94-116`；`Commands/Action/InvokePowerCommand.cs:157-185`；`Commands/Control/SaveFileReader.cs:43-104`；`docs/game-api-notes.md:15-183,193,291-306,338-347`；`REPORT.md:622-636`
- **33-zhulu-rebuild**：`Scripts/Persistence/ZhuluSaveCore.cs:55-158,164-242,326-351`；`ZhuluSaveSchema.cs:25-132`；`Scripts/Core/DeterministicRandom.cs:16-56`；`Scripts/Core/ZhuluPatchRegistry.cs:56-80`；`Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`；`Scripts/Gameplay/ModifierPipeline.cs:48-70`；`Scripts/Interop/LlmCommentStore.cs:24-46`；`REPORT.md:520-550,660-685`
- **34-worldbox-multiplayer**：`src/Shared/Protocol/Packets.cs:267-280`；`NetProtocol.cs:15-36`；`src/Client/Mirror/MirrorManager.cs:155-160,812-830,930-938,1871-1893,2240-2246,2310-2322,2429-2448,2657-2801`；`GameHooks.cs:680-704,786-861`；`src/Client/Api/WbmpApi.cs:23-41`；`src/Server/Net/GameServer.cs:327-350`
- **35-dfhack**：`library/xml/StructType.pm:72-100`；`library/VTableInterpose.cpp:418-424`；`library/Core.cpp:1662-1664,1817-1933`；`library/Core.h:412,468-545`；`library/modules/EventManager.cpp:316-460,557-562`；`library/LuaTools.cpp:507-509,1934-1945`；`library/PluginManager.cpp:283-300`；`library/modules/Persistence.cpp:202`
- **36-df-structures**：`StructFields.pm:667-690`；`StructType.pm:43-60`；`codegen.pl:43-54`；`df.world.xml:2-46,640-665,686`；`REPORT.md:288-314,458-463`
- **10/11-porcupine**：`10-project-porcupine:Assets/Scripts/Models/Prototypes/PrototypeMap.cs:176-190`；`Functions/Parameter.cs:242-255`；`InputOutput/ModsManager.cs:204-221`；`11-porcupine-fork:Assets/Scripts/Models/Area/World.cs:350-371`、`Buildable/Components/BuildableComponent.cs:306-327`、`OverlayMap.cs:243-300,389-393`
- **27-neighborly**：`src/neighborly/defs/definition_compiler.py:26-49`；`libraries.py:95-117`；`systems.py:782-835`；`REPORT.md:605-635`
- **03-worlds**：`Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`；`Decisions/Decision Generation/DecisionLoader.cs:64-89`、`ModDecision.cs:191-223`；`World.cs:618-723,2350-2514`；`Manager.cs:2624-2661`；`Tests/SaveLoadTest.cs:15-80`
- **25-fantasy-map-generator**：`src/services/io/save.ts:72-221`、`auto-update.ts:131-176`；`src/model/map-restoration.ts:65-144`；`heightmap-editor.ts:443-507`；`paint-editor.ts:51-63`；`meanings.ts:163-196`；`toponyms-generator.ts:289-322`；`generation-pipeline.ts:38-85`；`layers.ts:264-411`
- **26-worldengine**：`worldengine/generation.py:218-233`；`worldengine/world.py:220,289-370`；`World.proto:44-49`；`imex/__init__.py:52-167`
- **其余**：`02-gaia-maker:src/saveload.rs:57-189`、`src/manage_planet.rs:75-85,158-168`；`03-worlds` 同上；`04-songs-of-foss:sote/engine/bitser.lua:396-440`；`05-stella-dei:src/states/play.zig:986-1046,1073-1137`；`09-goblin-camp:Source/Config/Serialization.cpp:45-97`、`Mods.cpp:135-181`；`19-citybound:cb_planning/src/lib.rs:146-160,489-568,632-643`；`21-sandspiel:functions/src/index.ts:138-139`、`crate/src/lib.rs:28-36`；`23-thrive:src/saving/serializers/EntityWorldSerializers.cs:27-120`、`doc/saving_system.md:16-160`；`24-alien:source/Persister/Interface/SerializerService.cpp:1928-1970`；`28-cultivation-world-sim:src/classes/action/param_options.py:11-40`、`static/config.yml`；`32-worldbox-mcp` 同上；`w01-gleba-itch:thread-15.body.txt:15-22`；`w04-widelands-site:page-61.txt:24-54`；`w06-modloader-wiki:Mod进阶教程2-监听与处理.md:3-16`、`Mod进阶教程6-模组依赖.md:5-55`、`Mod进阶教程8-模组重载.md:21`

### 12.4 本册引用证据锚点数（自检）

直接引用的源码/报告锚点超过 120 条（覆盖 30+ 项目）；引用的专题 ≥ 10；引用的蓝图/裁决/R0 契约文件 11 份；`〔R0:…〕` 引用 30+ 处；片段级伪代码 10 段；参数/字段表 18 张；验收/测试项 30+（D1–D11、SAVE-T01…T07、REPLAY-T01…T04、MOD-T01…T16、DOC-T）。

---

> 版本：v1.0（2026-12-17）。本册为分册阶段产物；任何与 `CONFLICT_ADJUDICATION.md` 后续裁决不一致之处，以主进程裁决与蓝图最终章为准，并在 `synthesis/blueprint/INBOX.md` 登记。
>
> 修订记录（2026-12-18，final-signoff 机械同步）：`SAVE-08` owner 改 06/22；哈希覆盖表补 `C-01/INV-09` 全零规范化行；`HASH` 区分 `StateHash`（50 tick）/`world_hash`（400 tick 或 `HashCadence`）；联机 H 参数注明＝`StateHash` 间隔；`DetL1–3` 别名注；版本引用统一 R0 v0.3.1 / PB v1.1 / ledger v1.2。
