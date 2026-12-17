# 第 06 册：数据、存档、Mod、工具链与逆向工程

> 分册定位：把专题 12（存档、序列化、确定性与回放）、13（数据驱动、Mod 架构与逆向 API）、14（联机中的命令/快照/校验和与存档复用）、17（LLM 外部输入的录制回放）、18（生成器、编辑器与工具）的结论，连同专题 04/11/20 的跨切面约束与蓝图研究稿（`research-multiplayer-mod-llm.md`、`research-content-creature-rules.md`、`ext-research-sim-foundations.md`、`ext-research-art-tools-assets.md`、`research-prior-lessons.md`、`PERF_BUDGET.md`、`prototype-results.md`），融合成一册"数据工程师 + 工具链工程师"可直接开工的手册：**内容如何用数据声明并被严格校验、存档与回放如何做到可迁移可取证、Mod 如何无侵入扩展且不破坏确定性、闭源/遗留项目逆向经验如何转化为自研的内建扩展点与工具链**。
>
> 证据口径：遵循 `CONFLICT_ADJUDICATION.md`（A-01/A-02/A-03、DR-01…DR-08、C-03/C-04、D-01…D-10、§E I-01）与 DR-04 数字状态戳。正文数字按以下戳记：`【代码事实】`＝被调研项目源码常量/结构；`【原型实测·开发机】`＝`synthesis/blueprint/prototype-results.md` 中 `prototype/sim-core` 在 i7-12700H/20T·Win11 上的 3 次中位实测（测试期约 50% 背景负载）；`【推算】`＝基于已核验数据的外推；`【设计】`＝尚无实测、按裁决拟定的初始参数；`【报告估算】`＝报告作者的算术估算。未实测项一律不作为验收阈值。
>
> 术语：统一使用 `synthesis/TERMINOLOGY_GLOSSARY.md`——原型（Prototype）、原型库（PrototypeLibrary）、构件型（Archetype，区别于原型）、数据驱动、加载管线、未读字段审计、补丁（Patch）、钩子（Hook）、反射 API、资源覆盖（ResourceOverlay）、插件数据（PluginData）、结构 IDL、快照（Snapshot）、增量（Delta）、回放（Replay）、校验和（StateHash）、内容指纹（ContentHash）、原子写与备份、锁步（Lockstep）、Epoch、暂停点（SuspendPoint）、叙事层（NarrativeLayer）、外部输入（ExternalInput）等。

---

## 本册导读

**先读哪几节。** 只要结论就开工的读者：读 §1（十四条铁律 + crate 地图）、§3.3（段 0–22 总表）、§4.2（NWRP 回放格式）、§5.2（阶段 0–5 加载管线）、§6.3（H01–H19 钩子表）、§9（Must/Should/Nice 清单）。负责存档/迁移的读者：§2（确定性内核）、§3（WBSV 容器、读档九步、迁移链、原子写）、§4（回放与失步取证）、§8.6（CI 门禁）。负责内容/Mod/编辑器的读者：§5（RON 原型库、继承与 Patch、规则 DSL、校验、热重载）、§6（Mod 启用计划、钩子、版本四层、资源/配置/本地化、治理）、§8（工具链、编辑器、调试、文档生成、素材许可）。关心"为什么不能照抄 WorldBox 的反射与 Harmony"的读者：§7（四条注入路线、df-structures 的 IDL codegen、内建扩展点教训）。

**本册与其它册的分工。** 第 02 册讲网格、地形、气候、群系与元素层的**字段与公式**；第 03 册讲时间、实体、AI、寻路；第 05 册讲内核骨架、性能与并发、确定性在并行下的边界；第 04 册讲文明、经济、生态与叙事内容。本册只回答横切问题：**内容数据如何定义/继承/补丁/校验/哈希；状态如何落盘、迁移、回放与取证；外部扩展（Mod/脚本/LLM/网络/工具）如何被约束在同一套命令/事实/钩子契约里；逆向工程的方法论与红线**。凡涉及具体玩法数值（如伤害矩阵、物种字段），引第 02/04 册与 `research-content-creature-rules.md`，本册只给契约骨架与验收。

**阅读约定。** "专题 NN §X"指 `synthesis/themes/NN-<slug>.md`；"研究稿"指 `synthesis/blueprint/research-*.md`；"草案 12/17"指 `从零开始的全新worldbox文档大全（也是最初的草案）/` 下的只读草案；锚点写作 `project_id:path:line`；引 `EV-Pxx` 即 `PERF_BUDGET.md` 的实测编号。所有"未实测/推断/待验证"均显式标出，不作为验收依据。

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

本册落定《新世界盒》的数据—存档—扩展—工具四条主线的最终施工口径。**确定性**取 L1 硬门禁（同构建×同平台×同种子×同命令→逐字节一致），统一 `SplitMix64` 无状态随机 `stream(seed, sys, entity, tick, salt)`（Mod 专用 `SystemId` 0x8000..=0xFFFF 按加载序分配）、`OrderKey` 全序、单写者提交；L2 跨平台/全定点 L3 仅作方向性预留。**存档**采用自有 `WBSV` 容器（头 + TOC + 段 0–22 + 尾 blake3），权威状态全量分区 + 地形 32×32 字节平面 RLE + 迁移链（`major` 纯函数 `migrate_vN→vN+1` + `Assumption` + 内容 ID 迁移表 + 旧档金样夹具 + 拒绝更高版本），禁 `serde(default)` 静默回退；段表覆盖 `clock/ids/roster/social/world_objects/macro/events/rng/terrain/chunks_state/mods/patches/life_archive/beliefs/transport/ops/checksums` 与 `20 mod_data / 21 narrative_log / 22 external_inputs`；原子写 `.tmp→fsync→rename` + 3 代备份 + 坏档隔离；热段编码用 `serde+postcard` 或手写列式，禁用墓碑版 `bincode`，校验用 `blake3`/xxh3 而非逐字节 FNV-1a。**回放**为 NWRP v1（头含 build/content/rule/gen 哈希 + 内嵌初始快照 + tick/seq 命令 + 周期 StateHash + End），外部输入（LLM 裁决、手动编辑、热重载）录为 `ExternalInput`；`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；叙事文本进段 21 与 `file_hash` 但不进 `world_hash`。**数据驱动**以 RON 强类型原型库为核心：阶段 0–5 加载管线、单父默认 + 多父显式顺序（首父优先、列表整体替换）的显式继承与闭集 Patch（Replace/Merge/Append/Prepend/Remove/Relative/When，每字段记最终来源）、加载期强校验与未读字段审计、`data_hash/content_hash/rule_hash` 三分、`Off/NewWorldOnly/SafeFields` 三档热重载（不承诺卸载）。**Mod** 走数据 overlay + 受控钩子（H01–H19 订阅点、只读视图 + 命令出箱 + fuel 预算 + 异常隔离 + 永久吊销 Harmony/反射/运行期热编译），依赖图三色 DFS + 事务式启用（Commit/Rollback），版本兼容四层（proto/api_version/data_schema/save_schema/game_version）。**脚本层**按 I-01 裁决：方案 B（数据 DSL + `wb_api` 类型/文档级扩展端口）adopted，C-lite 沙箱脚本 deferred（不建 `wb_script` crate、不公开 ABI），D 编程竞技场后置；五条硬约束（C-04）写入契约。**LLM** 仅作可选叙述外挂（默认关闭、模板兜底、预算熔断、不持世界锁、不写规则状态、不进 `world_hash`）。**逆向工程**：WorldBox 四条注入路线（NML/MCP/Zhulu/WBMP）证明"闭源宿主无扩展点→被迫反射/补丁"的代价，DFHack/df-structures 证明"结构 IDL 单一事实源 + 版本化符号表 + 显式 Fact 优于轮询差分"；自研据此从 M0 内建命令/只读视图/事实流/钩子/能力自省，不把私有成员当 ABI。**工具链**含 `wb_headless`（verify/dump/diff/mod-lint/replay/bench）与最小地图工作台（单一写入口、命令式撤销、四级重算、PNG+sidecar 导入、覆盖层注册表）、调试面板与由 schema 同源生成的文档/导出物；素材管线（Aseprite CLI + pack_atlas + 许可台账 `art_manifest.json/CREDITS.csv`）与 AI 辅助登记纳入 CI。

---

## 1. 本册铁律与裁决基线

### 1.1 十四条可执行铁律

下表把 `CONFLICT_ADJUDICATION.md` 中与本册相关的裁决，压缩成"违反即返工"的施工宪法。每条附依据与违反后的典型症状。

| # | 铁律 | 裁决/依据 | 违反后的症状 |
|---|---|---|---|
| E1 | **L1 确定性是首版硬门禁**：同构建×同平台×同种子×同命令→逐字节一致；L2 跨平台、L3 全定点只做预留 | D-02；专题 12 D12-03；`17-project-alice:tests/determinism_tests.cpp:95-119` | 回放/CI 哈希门禁失效，分叉无法定位 |
| E2 | **逻辑只读 `tick`，倍速只多跑刻**；自动存档/冷却/定时事件/哈希采样挂 tick，不挂帧与墙钟 | D-02 补丁；专题 12 D12-04；`13-widelands:src/logic/game.cc:878-881`（反例） | 10× 与 1× 同一 tick 状态不同，自动存档时机漂移 |
| E3 | **随机统一 `wb_core::rng`**：默认无状态 `stream(seed, sys, entity, tick, salt)`；有状态 `Rng` 必入档；禁 `thread_rng/Math.random/SystemTime/Instant` 进模拟 | 专题 12 C12-02/A1；`03-worlds:Assets/Scripts/WorldEngine/Terrain/TerrainCell.cs:960-991`；`33-zhulu-rebuild:Scripts/Core/DeterministicRandom.cs:16-56` | 读档后续抽偏移、回放分叉、同分不同选 |
| E4 | **排序/遍历显式全序**：`OrderKey=(tick, phase, priority, stable_id[, salt])`；顺序敏感集合用 `BTreeMap`/排序 `Vec`；禁 `HashMap::iter` 进模拟 | 专题 12 C12-03；`13-widelands:src/economy/economy.cc:856-878`；`06-rim-rs` `BTreeMap` 约束 | 跨机平局选到不同实体 |
| E5 | **只存权威状态；派生读档重建且重建幂等**；进行中状态（命令/工单/定时器/outbox/LLM 文本/Mod 数据）必须入档 | 专题 12 C12-04；`06-rim-rs:crates/rimworld_sim/src/sim/save.rs:133-152`；`17-project-alice:tests/determinism_tests.cpp:240-276` | 读档后任务全丢、评语翻变、世界漂移 |
| E6 | **存档 = WBSV 头 + TOC + 段 0–22 + 尾 blake3**；每段带 version/flags/codec/offset/comp_len/raw_len/section_hash；`meta` 用 UTF-8 JSON | 专题 12 A4/D12-09；`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:55-158` | 加段只能改版本分支；无法懒读/并行校验 |
| E7 | **迁移链是唯一升级路径**：`major` 走纯函数 `migrate_vN→vN+1`，缺字段记 `Assumption`，内容改名走 RON 迁移表，更高版本**拒绝并保留原档**；反序列化层禁 `serde(default)` 静默回退 | 专题 12 D12-02/D12-07；`18-catacatlysm-dda:src/savegame.cpp:84-160`（方法参照）；`06-rim-rs`、`16-veloren:rtsim/src/data/mod.rs:37`（反例） | "看似兼容"的语义错位、旧档寿命失控 |
| E8 | **内容引用只写稳定命名空间 ID（`mod_id:local_id` 或 `base:local`）+ 名称表**；读档按名重映射，缺失进哨兵并告警；内容指纹覆盖影响模拟的**字段值**而非仅名字 | 专题 12 C12-06/D12-07；`12-mindustry:core/src/mindustry/io/SaveVersion.java:627-676`；`08-dwarfcorp` `ChunkFile.cs:17-97`；反例 `06-rim-rs` `defs_fingerprint` | Mod 增删或更新即下标漂移，改数值不告警 |
| E9 | **原子写 + 3 代备份 + 坏档隔离 + 安全外部读取**：`save.tmp→fsync→rename→fsync(dir)`，`.bak.1/.bak.2`，损坏复制 `quarantine/`，永不覆盖当前世界与原档 | 专题 12 C12-05/A4；`33-zhulu-rebuild:ZhuluSaveCore.cs:55-158`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Control/SaveFileReader.cs:43-104` | 崩溃/写爆盘/恶意存档毁档或 OOM |
| E10 | **回放 = 初始快照 + 命令日志 + 周期 StateHash + 外部输入日志（NWRP v1）**；`Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog`；叙事文本进存档与 `file_hash`、不进 `world_hash` | 专题 12 A6；专题 14 K7；专题 17 K17-6；`13-widelands:src/logic/replay.cc:201-268`；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46` | 启用 LLM 后"同种子同世界"失效；读档重算文本翻变 |
| E11 | **内容 = RON 强类型原型库 + 阶段 0–5 加载管线 + 显式继承/Patch 语义 + 加载期强校验 + 未读字段审计**；`abstract` 不可实例化；列表继承是整体替换；Patch 操作是闭集且每字段记最终来源 | 专题 13 C1–C3/P1/P4；`18-cataclysm-dda:src/generic_factory.h:245-286`、`src/flexbuffer_json.cpp:249-288`；`14-space-station-14:Content.YAMLLinter/Program.cs:81-108` | 继承/补丁事故、字段"声明了不接线"、加载失败仍注册 |
| E12 | **Mod = 数据 overlay + 受控钩子（H01–H19）+ 事务式启用 + 版本四层兼容 + 段 20 `mod_data`**；拒绝 Harmony/私有成员反射/运行期 C# 热编译；不承诺运行期卸载；热重载三档默认 `NewWorldOnly` | 专题 13 C6/C7/C11/C12/C13/F4/F5；`31-neomodloader:services/InstalledMod.cs:76-85`（不能卸载）；`33-zhulu-rebuild:Scripts/Adapters/DegenerateCityGuardPatch.cs:9-16`（空枪事故） | 修改即碎、无法卸载、多个 Mod 抢占补丁、存档串档 |
| E13 | **脚本层按 I-01 裁决：方案 B adopted（数据 DSL + `wb_api` 类型/文档级扩展端口）；C-lite 沙箱脚本 deferred（不建 `wb_script`、不公开 ABI）；D 后置**；五条硬约束 C-04 写入契约 | I-01 verdict；C-04；D-09 | 提前背 VM/ABI 维护成本，热路径预算被脚本拖垮 |
| E14 | **LLM 只是可选叙述外挂**：默认关闭、模板兜底、预算熔断、不持世界锁、不写规则状态；其裁决结果录为 `ExternalInput`（段 22/回放包） | 专题 17 §10–12、K17-1/6；`research-multiplayer-mod-llm.md` §4.5 | 世界不可复现、成本失控、幻觉写进规则 |

### 1.2 确定性分级与适用范围

D-02 的三级口径在本册落到"数据/存档/回放"三个面上：

| 等级 | 定义 | 首版承诺 | 对存档/回放/Mod 的含义 |
|---|---|---|---|
| **L1** | 同构建 × 同平台 × 同种子 × 同命令序列 → 逐字节一致；与线程数、分批大小、帧率、槽位复用无关 | **硬门禁**（提交级 CI） | 存档头记录 `build_hash` + 三元组；回放只保证同构建/同平台；Mod 数据/脚本进入 `data_hash/rule_hash` |
| **L2** | 跨平台 / 跨构建逻辑一致（自研 `sqrt/acos/sin/cos` 或钉版 `libm` + 双实例夹具） | 方向性设计、Should；不阻塞主线 | 跨平台回放/存档打开时以 `build_hash` 告警或拒绝；锁步（P2）前必须过 |
| **L3** | 全定点（对概率、坐标、弹道热点启用） | 仅联机锁步/哈希失败时按需；**不作默认** | 定点仅覆盖热点；存档编码用整数/定点文本避免浮点文本表示抖动 |

对裁决的边界：**整数裁决 + 浮点只作表现**是 L1 的默认实现；凡进入 `world_hash` 的浮点必须先量化（或在编码前转整数）。叙事文本、Mesh、插值、相机、UI 选择态不进 `world_hash`；`NarrativeLog` 与 `mod_data` 的展示子集进 `file_hash` 但明确标注 `#[hashed]` 缺省为否。

### 1.3 crate 地图与依赖方向

在 `D-03` 的依赖方向上，本册落定以下与数据/存档/扩展相关的 crate（与 `research-multiplayer-mod-llm.md` §5.2 一致，`wb_script` 按 I-01 裁决不建）：

| crate | 职责 | 允许依赖 | 禁止依赖 | 状态 |
|---|---|---|---|---|
| `wb_core` | `rng`（SplitMix64/stream）、`sys`（`SystemId` 单一总表）、`order`（`OrderKey`）、`tick`、哈希包装 | 无引擎依赖 | Bevy、IO、网络 | M0 |
| `wb_api` | 稳定契约纯类型：`Command/Intent/Issuer/CommandKind`、`WorldView`、`Fact`、`NarrativeRecord`、`ModId/AssetId`、`HookId/HookCtx/CommandOutbox/Fuel`、`Capability`、`ExternalInput`、`PowerOp/Receipt/RefuseReason` | `wb_core` | 引擎、网络、存储实现、脚本 VM | M0 |
| `wb_data` | 原型库、阶段 0–5 加载管线、继承/Patch、校验、`data_hash/content_hash`、`DataRevision` | `wb_core`、`ron/serde` | `wb_sim` 内部、`bevy_*` | M0–M1 |
| `wb_mod` | 清单、依赖图与事务式启用计划、内容 overlay、`mod_data` 编解码、配置 schema/state、VFS 资源覆盖、钩子注册表 | `wb_data`、`wb_api`、`wb_core` | `wb_sim` 内部、`bevy_*` | M1 |
| `wb_save` | WBSV 容器、段编解码、迁移链、原子写/备份/隔离、`meta` 读取、外部存档安全导入 | `wb_core`、`wb_api`、`serde`、`blake3`、`zstd`（可选）、`lz4_flex`（可选） | `wb_sim` 实现（只依赖世界快照 DTO/稳定 ID） | M0–M1 |
| `wb_narrative` | `TaskSpec` 注册表、LLM 网关、录制/回放、解析校验、模板 fallback、预算熔断 | `wb_api`、`wb_core`、`wb_save`（仅段 21/22 类型或独立格式） | `wb_sim` 内部可变状态 | P3，默认 feature 关闭 |
| `wb_script` | 沙箱脚本 VM（WASM/WIT、fuel、内存上限） | — | — | **deferred（I-01）**；只保留设计草案与重访条件 |
| `wb_headless` | `replay --verify/--diff`、`dump --json`、`mod lint`、`save verify`、`map-preview`、`serve/join`、`scenario --script` | `wb_sim`、`wb_save`、`wb_mod`、`wb_data`（+ 可选 `wb_net/wb_narrative`） | `bevy_*` | M0 起 |

依赖规则：`wb_sim` **不依赖** `wb_mod/wb_net/wb_narrative/wb_script`；钩子、叙事输入、网络命令均由 `wb_app` 或 `wb_headless` 在启动时以 `wb_api` 的 trait 对象/函数表注入，保证内核零引擎、零 IO、零网络。

---

## 2. 确定性内核：存档、回放与 Mod 共享的地基

### 2.1 约束集而非开关

可回放、可验证的模拟同时要求六件事：**固定步长逻辑刻 + 显式随机源 + 显式全序裁决 + 稳定 ID + 单写者提交 + 禁墙钟/禁容器哈希序**。缺一项就会出现"看起来能用、偶尔分叉"。

- **固定 10 tick/s、`DT=100ms`、400 tick=1 年、DAY_TICKS=240**（DR-05 沿用常量）。倍速 = 每帧多跑整数个 tick，`target = floor(wall_ms * speed / 100)`，每帧补跑上限 `MAX_CATCHUP`；100× 跑不完记录"实际完成 tick 数"，状态只由 `sim.tick` 定义；自动存档挂 `tick % N == 0`。`Speed`/`Pause` 只改墙钟节奏，可录为命令但不进 `world_hash`（专题 12 A2/D12-04）。
- **单一系统顺序**：八阶段 `Command → Environment → Perception → Planning → Adjudicate → Move → Cycle → Event`（D-03；`research-multiplayer-mod-llm.md` §3.1），每阶段有唯一 `PhaseId` 并入 `OrderKey`；Mod 不得新增阶段、不得改序（只可订阅 H04/H05）。
- **单写者**：模拟线程独占 `World`；并行只允许在阶段 2/3/4 做"只读分区 → 私有缓冲 → 按固定分区序收集再按 `OrderKey` 全排序 → 单写者提交"（A8；`17-project-alice:src/gamestate/system_state.cpp:4937-5570`；原型实测 `threads=2/4/8/20` 与串行逐字节一致 `EV-P05/EV-P16`）。
- **禁止清单（可 lint）**：`std::collections::HashMap` 迭代进入模拟、`thread_rng/rand::random`、`SystemTime/Instant`、`sin/cos/exp/pow` 不查表进入裁决、`f32/f64` 直接进 `world_hash`、`std::time`、`thread::current()`、并行浮点归约。建议 `#[deny(clippy::disallowed_methods)]` + 自定义 check 脚本（专题 12 M1）。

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

/// 无状态派生：同 (seed, sys, entity, tick, salt) 必得同流；与遍历顺序无关。
pub fn stream(seed: u64, sys: SystemId, entity: u64, tick: u64, salt: SaltTag) -> Rng {
    let z = seed ^ splitmix64(sys as u64 + 1);
    let z = splitmix64(z ^ entity.wrapping_mul(GF));
    let z = splitmix64(z ^ tick.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    Rng { s: splitmix64(z ^ salt as u64 ^ 0x94D0_49BB_1331_11EB) }
}
pub struct Rng { s: u64 } // 有状态：仅牌堆/队列等"连续抽签"语义；存档段 9 写 s
impl Rng {
    pub fn next_u64(&mut self) -> u64 { self.s = splitmix64(self.s); self.s }
    /// Lemire 乘法降偏：high 32 bit × n >> 32；裁决只用整数。
    pub fn below(&mut self, n: u32) -> u32 { debug_assert!(n > 0); (((self.next_u64() >> 32) as u64 * n as u64) >> 32) as u32 }
    pub fn chance_permille(&mut self, p: u32) -> bool { self.below(1000) < p }
}
```

| 项 | 规则 | 依据/边界 |
|---|---|---|
| 流键 | `(seed, SystemId, entity, tick, salt_tag)`；`entity` 用稳定 u64 ID，`tick` 用逻辑 tick，`salt_tag` 是调用点常量枚举 | 专题 12 A1；`03-worlds` 位置哈希；`17-project-alice` `game_seed` 注释"永不改" |
| **salt 与计数器（R1 细化 C-09）** | 同一 `(sys, entity, tick)` 的多次抽样使用不同的编译期 `SaltTag`（登记进 `SystemId` 表），或使用 `Rng` 内部局部计数器；**不设全局"salt 计数器入档"**，因为有状态 `Rng { s }` 已把连续序列状态入档（段 9） | 对专题 12 A1"计数器写入段 17"的修订；有状态流仍完整入档 |
| `SystemId` 分配 | 核心系统 `1..=0x7FFF`，单一总表 `wb_core::sys`；Mod 专用 `0x8000..=0xFFFF` 由加载器按 `(topo_layer, mod_id)` 顺序分配，分配表写进 `content_hash` 元数据并随存档段 12 保存 | `research-multiplayer-mod-llm.md` §5.1.2；防止 Mod 顺序变化导致随机漂移 |
| 概率表示 | 千分比 `u16` 或 `num/den`（`den` 取 2 的幂优先）；禁 `f32` 随机进裁决；24 位定点仅用于表现 | 专题 12 A1；`33-zhulu-rebuild` `Roll01` |
| 新建入口 | 新系统必须先在 `wb_core::sys` 登记 `SystemId` 与 `SaltTag` 常量，再写调用点；CI 检查"未登记常量 = 失败" | 防止多章各定义一套 `SystemId`（R1 简报禁止项） |
| 测试向量 | SplitMix64 seed=0 前 6 输出；`below(0..=N)` 边界；同键 1 万次一致；`stream` 对 `entity` 顺序无关 | `17-project-alice:tests/determinism_tests.cpp:12-28` |

性能量级：`prototype/sim-core` 实测 PCG32 1.12 ns/u32、xoshiro256\*\* 0.96 ns/u32（`EV-P13`）；无状态 `splitmix64` 每次派生 2–3 ns `[推算]`，2000 具名个体/万级事件规模可忽略。

### 2.3 状态哈希：`world_hash`、`PartsHash` 与覆盖范围

命名统一：**`world_hash`** 指整世界模拟状态哈希（专题 12 文中的 `state_hash` 与专题 14 的 `world_hash` 为同一物，之所以定名 `world_hash` 是因它进回放/存档头与握手，`state_hash` 仅作历史别名）。实现：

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
| 有状态 RNG 状态 | 是 | 读档续跑等价前提 | `06-rim-rs` `rng: Rand`；`20-powder-toy` `RngState` |
| `mod_data` 中的 `#[hashed]` 登记槽 | 是 | 影响模拟的 Mod 状态进；展示类不进 | MM-02 注；`research-multiplayer-mod-llm.md` §3.5.2 |
| 派生索引/寻路场/空间桶/区域/任务候选/渲染缓存 | 否 | 读档按固定顺序重建且幂等 | `17-project-alice:tests/determinism_tests.cpp:240-276` |
| `NarrativeLog`（段 21）、UI/相机/选中/插值、墙钟/帧号/线程数/速度档 | 否 | 进 `file_hash` 与存档，但不进 `world_hash` | 专题 17 K17-6；`33-zhulu-rebuild` 评语入档 |
| `ExternalInput`（段 22） | 否 | 是输入日志；回放时按 `seq` 重放 | 专题 14 K7；专题 17 P6 |

**分部件哈希与定位**：`PartsHash { tick, roster, fauna, custody, jobs, realms, terrain, rng, mods, narrative }`（每栏 16 字节 blake3 截断）；失配时先报告哪一栏，再对该栏按稳定 ID 升序二分 `first_diff`（专题 14 P4）。`NarrativeLog` 单列 `narrative_hash` 以支持"世界一致但叙事不一致"的审计。哈希用 `blake3 1.8.9`（64 位快速采样可用 xxh3/FNV-1a 仅限调试热路径；发布存档以 32 字节摘要为准）。

**采样频率（建议 `[设计]`）**：开发/回放 `--hash-every 1`；CI 每 40 tick；正常游玩每 400 tick（1 世界年）或 4000 tick 打点。成本随实体与地形块线性，1024² 全量折叠估计 1–3 ms/次 `[推断]`，`wb_headless bench` 未出数前不作验收阈值。

### 2.4 确定性测试分层与 D1–D11

| 层 | 测试 | 断言 | 频率 |
|---|---|---|---|
| 单元原语 | RNG 向量、`below` 边界、浮点乘加结合律、自研数学与 `libm` 误差界（L2 时） | 同键同值；误差在界内 | 每次提交 |
| 短程双实例 | 同种子两实例跑 10,000 tick，每 50 tick 比 `world_hash` | 全等；失配落证据 | 每次提交 |
| 线程/分批不变 | **D1** threads 1/8；**D2** batch 1/2/5；**D3** 意图逆序；**D4** 槽位交换；**D5** 逐步=成批；**D7** 篡改/截断/高版本注入检出 | 哈希相同或按预期报错 | 每次提交 |
| 存读等价 | **D6** 中途存读续跑（含在途工单/定时器/战斗）；**D8** 短动作保留（同 ID 多次 Upsert）；`roundtrip_current`（save→load→save 字节/哈希相等） | 续跑后哈希一致 | 每次提交 |
| 镜头/速度不变 | **D9** 全图常热 vs 默认热块 + 正常相机移动，同 tick `world_hash` 相等；**D10** 1×/10×/暂停恢复同 tick 哈希相等 | 哈希相同 | 每次提交（需原型验证积分等价性） |
| 外部输入 | **D9'（LLM 录制）** 同 seed + 同命令 + 同录制 + 同内容包 → `world_hash` 与 `NarrativeLog` 哈希逐字节相同；**D10'** `content_hash/rule_hash` 不一致拒绝加载/加入；**D11** loopback 两实例每 50 tick 哈希一致 | 同上 | 每次提交（LLM feature 关时仅跑模板录制） |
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

### 3.2 WBSV 容器格式

```text
偏移 长度  字段
0    4     magic = "WBSV"
4    2     format_major (结构大版本)     6    2  format_minor
8    4     flags (bit0: zstd; bit1: footer_hash; bit2: external_recordings; bit3: encrypted=保留)
12   4     header_len
16   16    world_id (u128)
32   32    rule_hash   = blake3(常量/公式/脚本字节码版本)
64   32    content_hash= blake3(排序后的 原型 namespace:id + 影响模拟的字段值)
96   32    generator_fp= blake3(seed + 生成参数 + 生成器版本 + 选项)
128  8     tick (u64)  136: epoch (u64)  144: seq (u64)
152  8     saved_at_unix_ms (仅元数据，不参与哈希)
160  2     section_count     162: ... TOC: [SectionEntry; section_count] 按 id 升序
TOC 每项 56 B: { id:u16, version:u16, flags:u16, codec:u8(0=raw,1=zstd,2=lz4,3=rle),
                 reserved:u8, offset:u64, comp_len:u64, raw_len:u64, section_hash:[u8;32] }
...       sections（每段可独立压缩；comp_len/raw_len 上限校验；哈希对未压缩字节）
尾   32   file_hash = blake3(从头到尾部之前全部字节)
```

关键约束：`offset` 必须位于头/TOC 之后且 `offset+comp_len ≤ len-32`（防越界与重叠）；`raw_len` 有全局上限（默认 256 MiB/段、总 512 MiB，与快照上限一致 `[设计]`）；`section_hash` 对解压后字节计算，读档时先验段哈希再解码；`file_hash` 覆盖整档（含段 21/22）但不用于 `world_hash`。TOC 支持懒加载冷段（菜单只读段 1 `meta`，观察器按 4 KiB 页读段 14/15/21）、并行校验与未知段跳过（`flags.unknown_ok`）。旧读者遇到不认识的段按 flags 跳过；`format_major` 变才要求迁移（专题 12 A4）。

### 3.3 段 0–22 总表（本册权威段表）

段编号按主进程与 R1 简报收口：**段 0 为容器头与 TOC；段 1–19 沿用草案 12 的"头/权威/冷段/校验"语义并按专题 12/研究稿补齐 `chunks_state/mods/patches/ops/checksums`；段 20 `mod_data`、21 `narrative_log`、22 `external_inputs`**（与 `research-multiplayer-mod-llm.md` §5.1.3 一致）。与专题 12 旧编号的映射：`meta 1→1`、`clock 2→2`、`ids 3→3`、`roster 4→4`、`social 5→5`、`world_objects 6→6`、`macro 7→7`、`events 8→8`、`rng 9→9`、`terrain 10→10`、`chunks_state 11→11`、`mods 12→12`、`patches 13→13`、`checksums 254→18`。

| 段 | 名称 | 内容 | 编码/压缩 | 版本策略 | 进 `world_hash` | 保存样例参考 |
|---|---|---|---|---|---|---|
| 0 | `header` | `WBSV` 头 + TOC（含分段哈希） | 固定二进制 | major/minor | 否（含 tick/ids 的 hash 由段 1–3 进入） | 专题 12 A4；`12-mindustry:core/src/mindustry/io/SaveVersion.java:64-88` |
| 1 | `meta` | UTF-8 JSON：世界名、种子摘要、游玩时长、摘要计数、迁移 `Assumption`、内容缺失表、Mod/版本摘要 | JSON（不压缩/可选 zstd） | minor 追加 | 否 | Mindustry `SaveMeta`；Thrive `save_info` |
| 2 | `clock` | tick、epoch、seq、世界钟映射、速度档（仅记录，不影响哈希） | LE 定长 24 B + 扩展 | 固定 | tick/epoch/seq 进 | 草案 12 段 5 |
| 3 | `ids` | 各稳定 ID 高水位：person/agent/item/job/event/motion/city/realm/narrative_id/mod_cmd_seq | LE 定长/变长 | minor 追加 | 是 | `36-df-structures` `max_id` 思想 |
| 4 | `roster` | 具名个体热列 + 冷页指针（与生命档案页表） | 列式二进制 + zstd(可选) | 每 major 迁移 | 是 | 草案 12 段 7；`17-project-alice` 热/冷分离 |
| 5 | `social` | 家庭/亲属/关系/记忆/偏好/社会规则 | 二进制（列式/分页） | 每 major 迁移 | 是 | 草案 12 段 8、12 |
| 6 | `world_objects` | 建筑/物品/库存/容器/保管 `custody`/预留/工单状态机 | 列式二进制 | 每 major 迁移 | 是 | 草案 12 段 9–11；`33-zhulu-rebuild` `ModifierPipeline` 状态 |
| 7 | `macro` | 聚落/政权/外交/军队/战役/经济（市场/价格/库存池）/信仰 | 二进制 | 每 major 迁移 | 是 | 草案 12 段 16；D-05 |
| 8 | `events` | 事实 `Fact`（按 EventId 升序）/编年史/outbox（含 deliver_at）/定时器/待送消息 | 列式 + zstd | 每 major 迁移 | 是 | 草案 12 段 13–14；`18-cataclysm-dda` 懒加载页 |
| 9 | `rng` | `world_seed`、有状态 `Rng` 状态（s）、Mod `SystemId` 分配表（或放段 12）、`SaltTag` 版本 | 定长 | 固定格式（算法变更=rule_hash 变） | 是 | `20-powder-toy:src/client/GameSave.cpp:2689-2695` |
| 10 | `terrain` | 32×32 分块 RLE；`elev i16` 拆 2 字节平面、`owner u32` 拆 4 字节平面、`state/flags/flow_dir` 各 1 平面 | RLE（可选再 zstd） | 每 major 可换编码 | 是 | 草案 12 段 18；`12-mindustry` 地图 RLE |
| 11 | `chunks_state` | 活跃块/积分模式 `SimMode`/`last_tick`/模式版本/错峰参数 | 稀疏定长 + 变长 | minor 追加 | 是 | 专题 12 D12-08；`SimMode::Integrated{last_tick}` |
| 12 | `mods` | 已启用 Mod 清单：`id, version, api_version, data_schema, save_schema, content_hash, load_order, system_id_range, trust` | 二进制（或 JSON 明文） | 每 Mod 自带 | 是（清单与分配表） | NML `SerializedCustomData`；Mindustry `custom` 块 |
| 13 | `patches` | 内嵌数据补丁/内容资产（或 SHA-256 引用）；本地热重载记录 | 二进制/JSON | 按需 | 是（内容影响） | `12-mindustry` `writeDataPatches` |
| 14 | `life_archive` | 传记/事件冷页（4 KiB 页表，按需 seek） | 分页 + zstd | 每 major 迁移 | 是（事实部分） | 草案 12 段 7 冷页；CDDA `mapbuffer` 懒加载 |
| 15 | `beliefs` | `BeliefStore` 个人所知/记忆分页 | 分页 + zstd | minor 追加 | 是 | 草案 12 段 12 |
| 16 | `transport` | 路线/船只/在途 `Transfer`/商队 | 二进制 | 每 major 迁移 | 是 | 草案 12 段 15 |
| 17 | `ops` | 编辑/撤销/在途命令窗口（窗口化，BTreeMap 有序） | 二进制 + zstd | minor 追加 | 是（窗口内活跃状态） | R1 简报 C-23；`20-powder-toy` `SnapshotDelta` |
| 18 | `checksums` | 写作器 `build_hash`、平台三元组、迁移前原段哈希、`Assumption` 清单、导出工具版本 | JSON/二进制 | 固定 | 否（诊断） | 专题 12 A4 段 254；Alice `blake2b` 校验 |
| 19 | `reserved_ext` | 预留扩展分区（元素层/天气灾害信仰等独立分区；旧档无此段视为空） | 按定义 | 后分配 | 视内容 | A-02；R1 简报（待主进程统一段号） |
| 20 | `mod_data` | `BTreeMap<ModId, ModData{save_schema:u32, state:BTreeMap<String, Vec<u8>>}>`；未知命名空间原样保留 | 分页 + 可选 zstd | 每 Mod 自带 `save_schema` + `migrate` 钩子 | 仅 `#[hashed]` 登记槽 | MM-02；专题 13 F3/C13；NML 命名空间思想 |
| 21 | `narrative_log` | `Vec<NarrativeRecord>`（id, task, tick, locale, text, cited_fact_ids, prompt_hash, model, source） | 冷段 zstd | minor 追加 | **否**（进 `file_hash`） | 专题 17 K17-5；`33-zhulu-rebuild:LlmCommentStore.cs:24-46` |
| 22 | `external_inputs` | 外部输入索引与内容：`{seq, tick, kind: Llm/Manual/Patch/HotReload, prompt_hash, body|key_ref}` | 冷段 zstd 或外置 key 索引 | minor 追加 | 否（是输入日志） | 专题 17 P6；专题 14 K7 |

**段大小预算（`[设计]`/`[推算]`）**：1024² 热层 16 B/格＝16 MiB 原量（A-01）；分块 RLE + zstd 目标把默认档全包压到 ≤ 8 MiB（草案 13 预算，待实测）。10 万实体 SoA 14 列 × 56 B＝5.34 MiB，手写列式编码 1.22 ms/解码 1.38 ms【原型实测·开发机，`EV-P14`】；按 56 B/行，8 MiB 约可容纳 14 万同规模实体 `[推算]`；默认档（2000 具名 + 2 万乡民，行更轻）宽裕，20 万实体压力档必须靠冷热分离/分页/压缩。百年事件账本估算：热段近 2 年约 24 万条约 8 MB、温段 20 年约 25–40 MB、冷段按年分块 zstd 约 60–120 MB `【报告估算】`，需 `wb_headless bench` 实测。

### 3.4 三分指纹与内容引用

```text
file_hash(p)      = blake3(normalized_line_endings(bytes(p)))
data_hash         = blake3( concat over (mod_id, rel_path) sorted: mod_id || 0 || rel_path || 0 || file_hash(p) )
content_hash      = blake3( data_hash || sorted(schema_version, kind, id, effect-relevant fields canonical bytes) )
rule_hash         = blake3( content_hash || sim_version || sorted(script_module_blake3) || core_constants_hash || sim_table_versions )
generator_fp      = blake3( seed || gen_params || generator_version || options )
```

- 三者职责不同：`content_hash` 变＝内容版本变（握手/存档比较）；`rule_hash` 变＝行为可能变（回放必须同 `rule_hash`）；`generator_fp` 变＝生成结果可能不同（旧档提示且**不静默贴错**，见 `01-ashfolk:src/generation/generation-fingerprint.ts:45-111` 与 `saved-world.ts:335-344` 的 `LandChangedDialog` 思想）。`06-rim-rs` 的 `defs_fingerprint` 只哈希 `defName`（`crates/rimworld_sim/src/sim/save.rs:92-124`）是明确反例：改字段值不会告警。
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

pub fn load_save(bytes: &[u8], opt: &LoadOptions) -> Result<Loaded, LoadError> {
    // 1) 头/TOC：magic、major 上限、header_len、section_count、每段 offset/长度上限（不读正文）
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

**旧档金样（fixtures）**：每个历史 `major` 在 `saves/fixtures/vN/*.wbsv` 留一份真实档；`migrate_fixtures` 测试断言 `from` 与 `state_hash` 匹配 `GOLDEN_HASH`；CI 增加"含 `mod_data`/`narrative_log` 的往返"（`research-multiplayer-mod-llm.md` §5.1.3）。`[待裁决]` 是否 P0 就建 v1 夹具与迁移框架：本册建议 P0 只建版本头 + 框架 + 一个 v1 金样（成本 3–4 人日，专题 12 M6），在第一次对外发布前把迁移链与夹具补齐。

**生成器改动与"种子+差分"边界**：Ashfolk 的 `No per-version save migrations` 是生成器主导型小沙盒的治理选择，不是通用做法（专题 12 D12-01 对 Q29 的核验）；自研地形基础层内嵌 RLE，允许生成器迭代；如未来为超大图启用"种子+差分"选项，必须同时带 `generator_fp` 守卫、内嵌基座回退或玩家知情 UI，禁用静默。`04-songs-of-foss`、`21-sandspiel` 的"存档缺 RNG/风/种子"与 `26-worldengine` 的"版本只写不读"均列为反例。

### 3.7 原子写、备份、自动存档与编码/压缩选型

**原子写协议**（`33-zhulu-rebuild:ZhuluSaveCore.cs:55-158` 正例；`13-widelands` 的 256 MB 磁盘保护思想）：

1. `write save.tmp` → `flush` → `fsync(file)`；
2. 轮转 `.bak.2 ← .bak.1 ← 当前 save.wbsv`（保留 3 代）；
3. `rename(save.tmp → save.wbsv)`；4. `fsync(dir)`；
5. 任一步失败回滚 `.bak.1`；写前检查剩余磁盘（默认 < 256 MB 告警不写半截）；读失败/损坏复制 `quarantine/`，原档不动。

**自动存档**：写成 `tick % (400 * N) == 0` 的定时命令（可在暂停/任意时刻由玩家手动提前触发）；不由 `frame_count` 或"每 60 秒"触发（Widelands `game.cc:878-881` 的 fps 依赖是反例）；100× 倍速下按 tick 触发而非墙钟触发；存档期间世界可继续（快照在帧边界编码到 `Vec<u8>`，默认在模拟线程 1–2 ms 内完成，超 5 ms 再评估后台双缓冲 `[待实测]`）。

**编码与压缩选型**（`ext-research-sim-foundations.md` §7；`EV-P14`）：

| 用途 | 选型 | 理由/版本 | 禁止/注意 |
|---|---|---|---|
| 内容数据（人写） | `ron 0.12.3` + `serde 1.0.230` + `deny_unknown_fields` | 与 Rust 一对一、枚举变体、注释 | 不采用 YAML（解析歧义）；TOML/JSON 仅作导出 |
| 热段（实体/工单/事件列） | 手写 `put_u16_le/put_u32_le` 列式（推荐）或 `postcard 1.2.0`（结构化冷段） | 手写可控字节布局与解码上界；postcard 紧凑且有 wire spec | **禁用 `bincode`**（3.0.0 为墓碑版；1.3.3 仅原型对照，不进 `wb_save`）；`postcard::from_bytes` 需自检 `consumed == len` |
| 压缩 | `zstd 0.14.5`（归档/冷段，level 1–3）；`lz4_flex 0.14.2`（自动存档/热段/网络差量，纯 Rust） | 存档体积/速度可调；wasm 交叉编译时用 `lz4_flex` | zstd 默认 feature 编译 C 库 `zstd-sys`，Windows 需 C 编译器；热段不压缩（RLE 足够） |
| 哈希 | `blake3 1.8.9`（`world_hash`/文件名/段哈希/`file_hash`）；调试快速校验可 `xxh3`/CRC32 | 密码学输出跨实现一致，不依赖 `libm` | **禁 FNV-1a 逐字节校验**（5.34 MiB 花 5.52 ms，占含校验编码 80%，`EV-P14`）；`foldhash/ahash` 不得用于持久哈希；`DefaultHasher` 不可作稳定指纹（`34-worldbox-multiplayer` `string.GetHashCode()` 反例） |
| 内存/元数据 | `meta` 用 JSON；`bincode`/`rmp-serde`/`rkyv`/`savefile` 不默认引入 | `rkyv` 仅当读档 >500 ms 才评估冷段零拷贝；`savefile` 把版本控制交给宏，与 TOC/迁移链冲突 | 不在同段混用两种编码而不在 TOC `codec` 标明 |
| 版本化 | 容器 `format_major/minor` + TOC 每段 `version` + 每 Mod `save_schema` | `minor` 追加；`major` 走迁移链 | 禁止"整段重新设计 + 兼容 if 链"长期堆积（Mindustry `legacy`、CDDA 大量版本分支） |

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
- **不录什么**：派生数据、UI/镜头移动、叙事文本正文（随包携带但不重算）。热重载在回放中视为外部输入或禁用（`data_hash` 固定）；若在录制对局中发生热重载，记录 `ExternalInput::HotReload{old,new}` 并终止后续 `SafeFields` 之外的更改。
- **叙事与哈希分离**：`NarrativeRecord` 由种子化判定触发（`hash01(world_seed, SystemId::Narrative, fact.id, fact.tick) < p`），"是否生成"确定、"生成什么"来自 LLM；LLM 文本进段 21 与回放包，不进 `world_hash`（专题 17 P10/K17-6；`README` 原则：世界 RNG 永不取自 LLM）。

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
  kind=5 ExternalInput: { source: Llm|Manual|Patch|HotReload, prompt_hash:[32], body_canonical, parsed_hash? }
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
| 周期 `StateHash` | 校验与首分歧定位，也用于联机失步 | `13-widelands:src/logic/game.cc:147-182`；Alice 双实例 |
| `ExternalInput` | LLM/手动编辑/热重载作为外部输入重放，而非重新调用 | 专题 17 P6；MM §4.5；`33-zhulu-rebuild:LlmCommentStore.cs:24-46` |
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

失步/回放失败时自动生成 `desync-<world_id>-<tick>.zip`（或 `.wbd` 证据包，对齐 Widelands `.wse` 与 Alice `OOS_TEST.log`）：`diverge.json`（tick/phase/entity/字段/两侧哈希/构建与内容哈希）、`a.state`/`b.state`（`wb_save` 全量档或差异）、`commands.bin`（最近窗口命令）、`hash_reports.jsonl`、`sync_ring.jsonl`（最近 32/64 条同步事件与 `PartsHash`）、`perf`（可选）。`first_diff` 先按 `PartsHash` 指出哪一栏，再对该栏按稳定 ID 升序二分首行（O(log n) 次行哈希）。失步处置默认只重同步失步端并落证据包；全房暂停仅调试开关（专题 14 K3；`net.pause_on_desync=false`）。联机相关参数（`D=2` tick、`H=50` tick、`snapshot_chunk_bytes=49152`、`≤2 块/tick`、`buffer=50000`、`timeout=120s`、`snapshot_max_bytes=512 MiB`、`epoch: u64`）由 `wb_net` 持有，本册只固定其与存档/回放共享的契约：**快照＝`wb_save` 全量存档字节**；`epoch` 必须 `u64` 并持久化（`34-worldbox-multiplayer` 用 `byte` 且主机继承不迁移的缺口列为禁止照抄）。

### 4.4 回放/存档/联机测试矩阵（提交级摘要）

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
