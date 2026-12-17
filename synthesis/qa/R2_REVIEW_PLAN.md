# R2 全量审校计划（R2_REVIEW_PLAN）

> **版本**：v1.0（2026-12-17，R1 波 5 文档收口子进程起草）｜**读者**：主进程、R2 各组/各章审校子进程、R0 契约 owner。
> **目标**：在 R1 初融 28 章全部落盘、`CHANGES-R1` 与接口差异扫描完成之后，对「29 章 + 7 册 + 20 专题 + R0 契约 + 原型/证据」做一次**可机器复核、可逐项关闭**的全量 R2 审校，使蓝图达到「只差填代码」的 R2 出口门槛。
> **输入基线**：`CONTRACTS-R0.md` **v0.3.1**（2026-12-18，唯一权威）、`SHARED_CONTEXT.md` §5–§12（M-01…M-09）、`CONFLICT_ADJUDICATION.md`、`DECISIONS-BASELINE.md`、`R1_CHAPTER_BRIEFS.md`、`PERF_BUDGET.md`、`evidence-ledger.md`、`R1_CHANGES_CONSOLIDATED.md`、`R1-interface-diff.md`、既有早期审校 `synthesis/qa/r2-early-review*.md` 与 `r1-open-items-triage.md`。
> **只读原则**：审校阶段**只读**草案/专题/分册/契约/原型；问题写入 `synthesis/qa/` 台账；修复由主进程派发到对应 owner 章子进程，逐条回填状态。

---

## 1. 范围

### 1.1 章节（任务口径「29 章」；盘上实为 28 章 00–27）
- **实际范围**：`从零开始的全新worldbox文档大全（也是最初的草案）/` 下 **28 章**：`00–18`（19 份基础章）+ `19–27`（9 份新增章；19/20 为 Windows 嵌套路径，审校脚本必须用 `resolve(DRAFT_DIR, blueprint.json 文件名)` 或递归遍历，不得只按 basename 匹配）。
- 任务书口径「29 章」比盘上多 1 章：本计划按 28 章执行，**预留 1 章槽位**（若主进程后续补第 28/29 号章或把 `27` 拆分为两册，则按同模板直接纳入，不另立规则）。
- 每章审校对象：头信息块、§0 结论、正文各节、`调研依据`、`决策记录`、`验收与测试`、`开放问题`、`读完必须能回答`、表格/代码块/RON 样例、`.fusion-notes.md`（作为证据附录，不单独计分但需核对主文引用）。
- 配套 R1 记录：`CHANGES-R1.md`、`r1-changes/CH-00…CH-27.md`、`R1_CHANGES_CONSOLIDATED.md`、`R1-interface-diff.md`。

### 1.2 分册（7 册 + 附录）
`synthesis/volumes/01-overview-reference-architecture.md`、`02-world-grid-physics-climate.md`、`03-time-entities-ai-pathfinding.md`、`04-macro-civilization-economy-ecology-narrative.md`（+ `.appendix.md`）、`05-architecture-performance-gpu.md`、`06-data-save-modding-reverse-engineering.md`、`07-engineering-pitfalls-project-matrix.md`；核对与 R0 v0.3.1 / 28 章 R1 稿的数字、编号、术语一致，无第二套口径。

### 1.3 专题（20 专题 + 6 附录）
`synthesis/themes/01…20-*.md`（+ `.appendix.md`、`notes/`、`EXTRA_INDEX.md`）；核对被 R1 章引用的结论/参数与专题现行版一致；专题 01/12/13 已按 R0 v0.3 修订（见 `CHANGES-R1.md` 行），其余专题抽查引用锚点。

### 1.4 R0 契约与台账
`CONTRACTS-R0.md`（v0.3.1）、`CONFLICT_ADJUDICATION.md`、`DECISIONS-BASELINE.md`、`SHARED_CONTEXT.md`、`PERF_BUDGET.md`、`evidence-ledger.md`、`IMPLEMENTATION_PHASE_PLAN.md`、`DEMO_VALIDATION_PLAN.md`、`TERMINOLOGY_GLOSSARY.md`、`MASTER_OUTLINE.md`、`synthesis/ideas/I-01…I-03/verdict.md`。核对 R0 自身残留（如 R0:574 `Wake`、R0:747 `GATE-03` 字面、R0 `SAVE-21` 侧车）是否走 v0.4 变更。

### 1.5 原型与证据
`prototype/*`（sim-core、worldgen-bench、weather-elem-bench、path-bench、save-bench、ai-bench、economy-bench、lod-catchup-bench、net-loopback-bench、content-schema、mini-sim-demo、render-demo、pixelfx-demo、script-bench、artqa-pipeline、ecosystem-bench）、`prototype-results*.md`、`reports/<id>/ESSENCE.md`/`SUMMARY.md`（抽查锚点，不重读全报告）、`evidence-ledger.md`（EV/EV-P/EV-R 编号与状态戳）、`workspace/state/{blueprint.json, impl_tasks.csv}`。

### 1.6 不在范围
`repos/`、`reports/` 全文、`web_refs/` 不改；不新增调研；不重写章节；`game/` 实现仓库只读对照（`impl_tasks.csv` / `16 §1.6` 映射）。

---

## 2. 分组与检查清单（5 组，每组 ≥10 项）

### A 组｜契约 / 接口一致性（owner：02 + R0 契约 owner；输入：`R1-interface-diff.md`）
1. **唯一真源**：字段/偏移/位域（`TerrainBase` 16 B、`state`/`flags`、`flow_dir`）、`SystemId` 74 行、crate 13+1、存档段 0–22、阶段 8+`Publish`、时间轮 4096、预算数字只在 R0/owner 章定义一次；其余章只引用（grep 定义处计数）。
2. **类型登记**：`struct/enum/trait/type` 定义在 owner 章唯一（02 登记簿不复制字段）；逐项关闭 DIF-01（`Wake` owner）、DIF-06（`Event/EventKind`）、DIF-07（`Item` 字段）、DIF-08（`Receipt` 同名）、DIF-09（`PatchOp`/`overlay_ops`）、DIF-10（`ArtDef`）、DIF-11（`NarrativeLog` 侧车）、DIF-18（`Chunk` 156 B、`GroupAgent`、`FaithState`、`OrderKey` 双处、`FreqSpec`、`HazardId/WeatherId` 宽度、`night_sight`、`DoomOmen`、`EventKind` 词表）。
3. **命名口径**：确定性 `DetL1–3`、模拟档位 `LOD0–LOD3`、测试层 `T0–T9`、`L0–L9` 分层不互借（DIF-02/03）；K2 禁混用词对逐条 grep（27 章 K2 表）。
4. **存档段**：0–22 + 16B `ecology_state`/16C/16D/18B/18C/18D/11/17/19/20/21/22 全章引用一致；关闭 DIF-12（04 的 16E/18B 过时）与 19 的 `HeatSources`/`PendingBridge` 段归属。
5. **`SystemId`**：`SystemId::*`/`SYS-XXXX` 全量重扫；0 未知核心名、0 保留区占用、0 旧别名当现行（`BATTLE/WORLD_GEN/Fire/Wind/...`）；21:1259 版本号改 v0.3.1。
6. **哈希契约**：`StateHash`/`world_hash`/`HashCadence`/`PartsHash` 口径（M-08-2）；关闭 DIF-05（12:617、14:404、12 落 `HashCadence` 结构、R0:253/747 措辞）。
7. **预算引用**：13 §1.3/§8 与 R0 C-04 逐数字对照（2.32/4.00、0.55/1.10、0.80=0.30+0.50、0.50=0.20+0.30、PathQueue 1.0 峰值/0.20–0.40、`BUD-GEN`、`BUD-CMD`、`BUD-SCRIPT`=0、`ENV-01` 0.13）；DIF-17 四组残留走 R0 v0.4 裁决。
8. **里程碑/验证编号**：`V0–V4` 唯一、旧 V1–V6 仅映射（DIF-15）；旧 `M10–M14` 全量映射（DIF-04，150 处）；I0–I6 与 M/C/A/V 不合并（T-24）。
9. **测试 ID 族**：14 §1.3 命名空间表为唯一；关闭 DIF-16（`M25-*`→`M-25-xx`、`MUST-<NN>-xx` 统一、`T-MILE-*` 登记）；`WX-xx` 研究号 vs `T-WX-xx` 测试号注明。
10. **跨章引用**：`见 NN 章 §x` 目标节存在（audit `cross_refs` 24/24 + 全量重扫）；markdown 链接 0 断链；`00 §2.1` 接口表 30 行与各章 owner 一致。
11. **R0 自洽**：R0 v0.3.1 内部（`SAVE-16` 与 `SAVE-18` 子区、`TYPE-*` 行、`C-02/SYS-*` 与 `freq.ron` 一致性、`C-04` 两列加总）与 `CONFLICT_ADJUDICATION`/`SHARED_CONTEXT` M-01…M-09 无冲突；残留项登记为 v0.4 变更。
12. **术语**：27 术语总表（T01–T158 存续 + 增补）与 00 §7 精选 83 条一致；K1 旧词无混用；新章术语（19–26）全部登记。

### B 组｜跨章流程闭环：个体→家庭→聚落→政权→经济→战争→叙事
1. **链路总图**：画出一张跨章数据流（05 生物/06 个体 → 06 家庭 → 07 工单/保管 → 08 聚落/市场/政权/战争 → 22 事件史 → 24 叙事），逐条标注 owner 章、数据结构、SystemId、阶段、存档段。
2. **个体生命周期**：出生（`REPRO`/`SPAWN`）→ 需求/情绪（`NEEDS`/`MOOD`）→ 健康/死亡（`HealthState`/`kill` 唯一入口/`DeathCause` 15 变体/`Ledger` 13 列）→ 事件 `Event`/`EventKind`（06）→ `HistoryEvent`（22）全链字段对得上。
3. **家庭与关系**：`Where`/`Presence`/`where_`（06）与 07 `Location`、09 `PassGrid`、`kin_edges` 段 8、`RELATION` 流、继承/分家/迁居与 08 聚落成员变更闭合。
4. **劳动与物流**：`Job`/`JobStep`/`Reservation`/`BlueprintDef`/`RecipeDef`/`Stockpile`（07）→ `JOB_CLAIM`/`JOB_EXEC`/`JOB_CYCLE`/`CUSTODY` → `Receipt`（保管 vs 命令回执消歧）→ 段 11 `ops` 窗口 → 13 预算。
5. **聚落与经济**：`SETTLEMENT`/`TRADE`/`ECONOMY`（T0–T3）、`Price(i64)`/`GoodMap`、`TAX` 单写者 08、`Market`/库存 16B、与 07 `Stock`/`RecipeDef` 共享不另起同名类型。
6. **政权与战争**：`REALM`/`DIPLOMACY`/`WAR`/`TREATY`/`REALM_JOIN`/`TERRITORY`/`CULTURE`/`FAITH`（08 与 21 的 `FaithState`/`FaithWorld` 边界，R0-DEC-06）；`COMBAT`（阶段 6）vs `WAR`（阶段 7）；`RealmFell` 与遗民去向。
7. **生态与灾害**：04 生态三层（`EcoDynamic`/`Ledger`）↔ 19 元素层（`ElemChunk`/桥接）↔ 21 天气/灾害（`WeatherState`/`Hazard`/`flood_depth`/`disturb`）↔ 05 神话生物；无越权写者（热层字段只经 owner 写入口）。
8. **空间与移动**：09 `PassGrid`/`Reach`/`Wake::Path`/`PathRequest`/流场/Portal → 06 移动提交 → 05 感知 → 07 工单唤醒 → 21 灾害通行（`flood_depth`）闭合；`Unknown≠No`。
9. **历史与叙事**：22 `HistoryEvent`/`EventCategory`/`ChronicleEntry`/`StoryCard`/`StoryThread` ↔ 24 `NarrativeLog`/`NarrativeRecord`/`NarrativeCmd`/`ExternalInput` ↔ 12 段 14/21/22 与 `world_hash` 边界（`Fact` 进、`Narrative` 不进）；LLM 无写权（`Issuer::Narrative`）。
10. **联机与 Mod 边界**：23 `CommandBatch`/`NET-01` 五门控/快照 cut-over/`PatchOp`/`H01–H19`/段 17/19/20 ↔ 12 命令/回放 ↔ 24 外部输入 ↔ 20 `overlay_ops`；锁步门控与回放等式（D11）不矛盾。
11. **时间与阶段边界**：8 阶段 + `Publish` 子步的跨阶段传递（阶段 3/4/6 不增删实体→`DeferredOps`；阶段 6 提交在 7 可见；阶段 8 append-only）；`OrderKey` 全序；无阶段越界写。
12. **存档/读档闭环**：每类状态可定位到段 0–22 的唯一段/子区；读档重建（`shadow`、`ClimateGrid`、`rehydro`、`moved`、派生）与 `world_hash` 覆盖清单一致；`Assumption`/迁移。
13. **闭环用例**：26 的 V0–V4 剧本卡与 14 的 `DA/FT/CN/SA` 用例覆盖上述每条链路，且每个 MUST 至少 1 个测试 ID（14 §11 / 26 §2 矩阵无空洞）。

### C 组｜性能 / 确定性
1. **预算唯一源**：13 §1.3/§8 与 R0 C-04 一致，无第二套数字；`STG-SUM` 两列加总正确（2.32/4.00）。
2. **阶段预算**：8 阶段 + `Publish` 逐项与 R0 §4.2 对照；`STG-4=4u+4p`、`BUD-PATH` 峰值/常规、`BUD-SCRIPT`=0、`BUD-VIEW`/`BUD-GEN`。
3. **实测与设计分离**：EV-P/EV 编号存在且状态戳正确（【原型实测·开发机】[原型未迁移] 等）；未登记原型（`mini-sim-demo`/`path-bench`/`weather-elem-bench`/`save-bench`/`ai-bench`/`economy-bench`）不得引用为阈值（`R0-OPEN-11`）。
4. **降级顺序**：`DEG-01…07` 与 PB §3.6/§4.7 一致；降级不静默丢步、不改变单步结果；固定工作量配额 `PATH-01`。
5. **确定性分级**：`DetL1/DetL2/DetL3` 口径全章统一（DIF-02）；`DetL1` 硬门禁定义（同构建×同平台×同线程×同 `data_hash`×同命令序列×同外部输入）；`DetL2` 生成金值双平台；`DetL3` 仅热点。
6. **随机与哈希**：`derive_seed`/`stream(seed, sys, entity, tick, salt)`、`SaltTag` 固定标签、无 salt 计数器入档；`world_hash` 懒层规范化（`INV-09`）；`StateHash` vs `world_hash`（DIF-05）；禁 FNV-1a 全图。
7. **确定性禁用项**：`f32/f64` 不进裁决/`world_hash`；`HashMap` 迭代序不进结果；`HashMap::iter`/`serde(default)` 迁移/相机决定 LOD/每 tick 移动一格 等 audit 禁用词 0 命中。
8. **降级/预算与内容规模**：M-01 口径（C0/C1/C2=40/150/300+；门槛 40→≥120→300–500；规则 20k–50k 可求值、C2 基准 10k/终验 20k）在 01/13/16/20 一致。
9. **时间轮/分频**：`WHEEL_BUCKETS=4096`、`FD-01…FD-73` 与 R0 `SYS-*` 74 行一致；`freq.ron` 校验规则（C-02/SYNC）；`INTEGRATE`/`EVO` 默认关；`DeferredSettlement` fallback。
10. **性能验收**：`GATE-01…15` 与 13 §13.2/14 §5 映射完整；`GATE-09/10/11/12` 阈值（P95/P99、RSS 512 MiB/1 GiB、存档 8/32 MiB、渲染 60 FPS/128 MiB）与 R0 一致。
11. **原型复核**：`prototype-results*.md` 与 `evidence-ledger.md` 的 EV 编号/数字/主机/fixture 一致；`[未运行]` 项不得写成通过；`O-13-13/O-13-14/O-20-04/O-26-08`（DIF-17）走 R0 v0.4。
12. **路径/空间性能**：09 的 `PATH-01` 参数（256/64/384/512/2048/4096/8）、PathQueue 1.0 ms 守卫、CSR 内存（`BlockPresence` 768 B/chunk 口径）与 13/PB 一致。

### D 组｜内容 / 美术 / 音频 / 可测试性
1. **内容规模**：物种 40→≥120→300–500（M-01）、规则 20k–50k、神话 18 种、神力 41+E 10、天气 13、灾害 10/12 类（DIF-13 统一）、生物群系 26（16 陆+10 水/冰）、建筑/物品/科技清单与 20/21 章一致。
2. **Schema 与样例**：20 `CreatureDef` 12 组字段、RON 样板、`overlay_ops`、`variants/stages`、`validate()` 三层门禁；21 `weather.ron`/`hazards.ron`/`powers.ron`/`faiths.ron`/`deities.ron`/`dooms.ron`；`data/creatures.sample.ron`/`rules.sample.ron`/`lore.sample.ron` 可解析。
3. **美术规格**：25 与 10 的 16 px/格基线、8 维观感 `M-01…M-28`、尺寸五元组、调色板 64 唯一色（P60=`#ff3b30`）、过渡帧 581、动画默认表/事件帧、`ArtDef` 与 20 `art` 对齐（DIF-10）、13 天气视觉（含 Gale）。
4. **素材管线**：Aseprite+`pack_atlas`+`artgen`+`artqa` 工具链、许可五步法/AI 登记、T0–T3 五轴复用、`ART-T01…T26` 三道闸、帧数/工时估算与 `check_art` 门禁。
5. **UI/图标**：11 面板字段、图层 `LayerId` 12 项 + 3 子模式、图标 82 张/16 共用、字体 ≤2/字号档、UI ≤1 ms、撤销映射 `History.snaps`、与 25 素材路径一致（Q-25-14）。
6. **音频**：`AUDIO_PLAN.md` 与 10/11/25 的音频事件/资源/许可/预算引用一致；无孤立音频需求（若 R1 章未覆盖，登记为 R2 补丁项）。
7. **文本/叙事**：`CONTENT_WORLD_LORE` 与 22 历法/纪元/命名、24 `StoryCard`/`NarrativeLog` 模板回退、20 文本键 `text_key`/`StrId`、本地化键一致。
8. **可测试性**：每个 MUST 有测试 ID/验收方式；`CN-01…14` 内容门、`ART-T*` 美术验收、`FT-01…16` 故障注入、`DA-01…20` 确定性、`LLM-T01…24`、`MP/MOD/HK` 用例与 26 总索引登记一致。
9. **证据戳**：数字六档戳（【前作实测·现行】/【旧构建】/【推算】/【代码事实】/【复盘记录·待复现】/【未找到依据】）+ `[未运行]`/`[设计估算]`/`[原型未迁移]` 合规；`unstamped_numbers` 28 条逐条消解或豁免；`【未找到依据】` 不当事实（18:317 误报语境修正）。
10. **锚点**：`invalid_anchor` 2 条（21:902）修复或替换；锚点抽检 ≥10/章可定位；`reports/` 缺失文件路径改指有效报告或删除。
11. **开放问题收敛**：各章 `O-xx-yy` 有 owner/验证方式；已裁决项标「已关闭」；`O-20-09`（`night_sight`）、`O-20-04`、`O-21-03`、`O-21-13`、`O-22-06`、`O-26-03/08/11` 逐条关闭或转 R0 v0.4。
12. **内容可量产性**：20 的 148/189/201 清单与 25 的 300 物种帧估算、`CN-*` 内容门、量产批 C1/C2 出口门一致；「不做」清单（地精、3D、GOAP/JPS、抽象乡民默认等）全章一致。

### E 组｜实现可落地性与 I1–I6 映射
1. **实现轴映射**：16 §1.6 `I0–I6` ↔ `M0–M9/C1–C6/A1–A3/V0–V4` 映射表为权威（T-24）；与 `workspace/state/impl_tasks.csv`、`IMPLEMENTATION_PHASE_PLAN.md`、`game/` 现状（I0 完成、I1 进行中）一致。
2. **crate 落地**：13 active + 1 reserved（`wb_script` 不建）与 `game/` workspace 成员一致；`wb_api` 无引擎依赖；`wb_data` 不改名；`wb_ui` 非独立 crate。
3. **数据结构可编码**：每个 MUST 级结构有 Rust 草案/字段/类型/断言；`TerrainBase`/`Chunk`/`ElemChunk`/`EcoDynamic`/`Command`/`Receipt`/`StateHash` 等 `size_of` 断言齐全（补 `Chunk` 断言）。
4. **算法可编码**：关键伪代码（8 阶段、CA/元素五阶段、A*/流场、经济 T0–T3、编年史、Story Sifting、Adjudicator）无占位空节、无「待补」；参数表有默认/范围/来源戳。
5. **RON/数据可加载**：`freq.ron`/`biomes.ron`/`creatures.sample.ron`/`rules.sample.ron`/`lore.sample.ron`/`weather.ron` 等样例与 schema 校验步骤 0–5 可执行；`content_hash` 分层。
6. **存档可迁移**：段 0–22 写入序、TOC/`file_hash`、旧档迁移器、`Assumption`；`SaveSectionProvider` 边界（`wb_save` 不依赖 `wb_sim`）。
7. **无头/CI 可执行**：`wb_headless` 子命令（scenario/replay/bench/eco-run/validate-content/audit）与 14/26 的 CLI 名、参数、输出文件名（`events.jsonl` 统一，O-14-03）、JSON schema 一致。
8. **渲染/视图可落地**：`ViewSource`/`WorldView`/`FrameDelta`/三缓冲/`Publish` 子步/`FxEvent`/`OverlayLayer` 与 10/11/25 的 `FrameContract`、Bevy 0.20.1 API 注记一致；`game/rust-toolchain.toml` 与 ENV-01（Rust 1.100.1）对齐（O-18-07）。
9. **里程碑可验收**：16 的 24 张卡每张有退出条件/风险/回退/Demo 命令/工作量；M0 首轮目标与 18 章启动提示词一致；V0–V4 门措辞与 14/26 一致。
10. **风险与回退**：每章 `决策记录` 有被否方案+最强论据+重访触发条件；关键决策（`D-xx-yy`）与 27 台账、`DECISIONS-BASELINE`、`CONFLICT_ADJUDICATION` 一致。
11. **未决项台账**：`O-*`/`T-*`/`R0-OPEN-*` 统一登记到 27 台账；主进程裁决入口（INBOX）无遗漏；阻塞 I2/I3 的契约缺口（DIF-01…18）全部关闭或排期。
12. **性能预算到实现**：13 §8 基准命令/阈值与 `prototype-results*.md` 可执行性；`GATE-*` 激活状态（已激活/待激活）与 `IMPLEMENTATION_PHASE_PLAN` 的 CI 阶段一致。

---

## 3. 所需只读脚本 / 命令

> 所有命令在仓库根 `E:\新worldbox项目调查\参考项目` 运行；`node` v24。除 `audit_blueprint.mjs` 默认写报告外，其余均为只读；审计前先 `git status` 记录基线。

### 3.1 官方/半官方
```bash
# 1) 全量严格审计（不写文件；--json 仅 stdout；退出码 1 表示有 error）
node workspace/scripts/audit_blueprint.mjs --strict --json > /tmp/audit-r2.json; echo "exit=$?"
# 2) 全量审计并刷新报告（工具默认写 synthesis/qa/blueprint-audit-r1.{md,json}）
node workspace/scripts/audit_blueprint.mjs --strict
# 3) 单章严格
node workspace/scripts/audit_blueprint.mjs --doc 12 --strict
# 4) 自测（工具自身回归）
node workspace/scripts/audit_blueprint.mjs --self-test
# 5) 既有 QA 工具
node workspace/scripts/audit_deep.mjs --update        # 报告深审（只读报告目录，按需）
node workspace/scripts/audit_reports.mjs
npm run verify-notes                                  # 决策库笔记门禁（只读校验）
```

### 3.2 自定义只读扫描（建议固化为 `workspace/scripts/qa_r2_scan.mjs`，零依赖）
- **类型唯一性**：`grep -rnE '^\s*(pub\s+)?(struct|enum|trait|type)\s+(TerrainBase|Chunk|ChunkHot|EcoDynamic|ElemChunk|Wake|PassGrid|Ledger|HealthState|MoodState|Persona|HistoryEvent|StoryCard|NarrativeLog|NarrativeRecord|PatchOp|ArtDef|Command|CommandBatch|Receipt|Item|Location|OrderKey|TerritoryField|Price|GoodMap|WeatherState|Hazard)\b' 从零开始的全新worldbox文档大全（也是最初的草案）/*.md`（需递归含 19/20 嵌套路径；对照 R0 §3.2 owner）。
- **`SystemId` 对照**：抽取 R0 `C-02/SYS-*` 表 → 扫描 `SystemId::[A-Z_]+` 与 `SYS-[0-9A-F]{4}`；未知/保留区/旧别名 0 命中。
- **存档段**：扫描 `SAVE-\d\d`、`段\s*\d+`、`16[A-E]/18[A-D]`、旧 `23–28/段 26`；旧值只允许出现在 deprecated 语境。
- **预算数字**：抽取 R0 C-04 表数字 → 扫描各章 `\d+(\.\d+)?\s*ms`；与白名单（含 EV-P 实测）差集人工复核。
- **哈希节奏**：`grep -rnE '50\s*tick[^\n]{0,20}world_hash|world_hash[^\n]{0,20}50\s*tick'`；`HashCadence` 定义处计数（期望 12 章 ≥1 个 struct）。
- **里程碑**：`grep -rnE '\bM1[0-4]\b'`（期望只剩 16/00/27 的废弃说明与历史记录）；`V[0-4]` 与 `V[1-6]` 映射表核对。
- **确定性命名**：`grep -rnE '(确定性|分级)[^\n]{0,20}(?<!Det)\bL[123]\b'`；`LOD[0-3]` vs 裸 `L[0-3]`。
- **测试 ID 族**：抽取 `\b(T-[A-Z]{2,5}-\d{2,3}|T-\d\d-\d{2,3}|M-\d\d-\d{2}|MUST-\d\d-\d{2}|M25-[A-Z0-9-]+|ART-T\d{2}|LLM-T\d{2}|CN-\d{2}|FT-\d{2}|DA-\d{2}|WX-\d{2}|AP-\d{2}|PF-\d{2})\b` → 与 14 §1.3 命名空间表/26 总索引比对。
- **均分/均衡检查（脚本输出 JSON）**：
  - 字数均衡：28 章 `cjk` 的 min/median/mean/max/CV，与下限比 `cjk/min` 分布（期望 0 章 < 下限；CV 仅作观感报告，不作门槛）。
  - 章节结构均衡：每章 `## 调研依据/决策记录/验收与测试/开放问题` 四节行数/表行数，空节=0。
  - 问题分布均衡：按组/章统计 P0/P1/P2 数量与均分（每章得分 = 100 − 10×P0 − 3×P1 − 1×P2，下限 0），报告均值/最低 5 章。
  - 证据密度：每章锚点数/千字、`[未运行]`/`[待验证]` 占比，供 D 组抽检。
- **引用/链接**：`见 NN 章 §x` 目标节存在；`](…/xx.md)` 目标存在；`reports/` 锚点文件存在（覆盖 audit `invalid_anchor`）。
- **`未运行`/`待验证`/`待裁决` 清单**：`grep -rnE '\[(未运行|待验证|待实测|待裁决|设计估算|原型未迁移|推断)\]|【未找到依据】'` → 逐章计数，确认不冒充已通过。

### 3.3 人工/抽样
- 每章锚点抽检 ≥10 条（R1 自检要求）；每章 `决策记录` 抽 2 条核对被否方案/重访触发；B 组链路每条抽 1 个 MUST 用例追踪到 26 索引。

---

## 4. 输出 schema

### 4.1 问题 ID 规则
- 跨章/组级：`R2-<组>-<NNN>`（组 ∈ `A/B/C/D/E`，NNN 三位递增，如 `R2-A-001`）。
- 章内：`R2-<NN>-<NN>`（章号两位 + 两位序号，如 `R2-12-03`）。
- 与 R1 差异项关联：在 `refs` 字段写 `DIF-xx` / `O-xx-yy` / `R0:行号` / `CH-xx`。
- 关闭后不改 ID；状态字段改为 `fixed`/`waived` 并追加 `resolution` 与 `verified_by`。

### 4.2 问题字段（CSV/JSONL 共用；`R2_ISSUES.csv` 表头）
`id, group, chapter, severity, title, evidence, impact, owner, fix, status, refs, round, resolution, verified_by, updated_at`

| 字段 | 取值/说明 |
|---|---|
| `group` | `A/B/C/D/E` |
| `chapter` | `00…27`、`vol-01…07`、`theme-01…20`、`R0`、`proto`、`multi` |
| `severity` | **P0**＝契约/事实错误，阻断实现或导致错误结论（如 R0 冲突、错字段、错段号、错预算、伪引用、断链、错误 owner）；**P1**＝重要不一致/缺口，影响 R2 出口或 I1–I6 排期（如旧编号残留、开放项未关、命名不统一、缺测试 ID）；**P2**＝表述/格式/优化（措辞、重复、锚点格式、表格对齐） |
| `evidence` | `文件:行` 或 `文件:行-行`（必须可定位；多处以 `; ` 分隔） |
| `impact` | 一句话说明影响章/里程碑 |
| `owner` | 主责章号/角色（如 `12`、`R0 owner`、`16+14`） |
| `fix` | 可执行修法（改哪节/哪行、改成什么；或「登记豁免：理由+重访触发」） |
| `status` | `open → in_progress → fixed → verified`；或 `waived`（仅限 P2/工具误报，须 `resolution` 写理由与批准人） |
| `refs` | `DIF-xx; O-xx-yy; R0:nnn; CH-xx` |
| `round` | `R2.0/R2.1/R2.2/R2.3/R2.4` |

### 4.3 分组报告 schema（`R2-<组>-report.md`）
头部（组名/审校人/日期/基线 commit/范围）→ §1 结论（P0/P1/P2 数、均分、覆盖清单）→ §2 检查清单逐项结果表（项 | 通过/失败/不适用 | 证据/问题 ID）→ §3 问题表（按 P0→P1→P2）→ §4 跨组移交 → §5 未覆盖/局限。

### 4.4 汇总（`R2_SUMMARY.md`）
- 总览：范围计数、问题总数按组/严重度/状态、均分、audit 前后对比。
- P0/P1 清单（带 owner、修法、状态）。
- 出口门槛判定（见 §6）。
- 下一步（R3 技术验证/demo 与 R4 美术内容）。

---

## 5. 产出文件

| 文件 | 内容 | 产出方 |
|---|---|---|
| `synthesis/qa/R2_ISSUES.csv` | 全量问题台账（唯一真源；字段见 §4.2） | R2 协调子进程汇总 |
| `synthesis/qa/R2_ISSUES.jsonl` | 同上的机器可读镜像（可选，便于脚本统计） | 同上 |
| `synthesis/qa/R2-A-contract-report.md` | A 组报告（含 DIF-01…18 关闭矩阵） | A 组审校子进程 |
| `synthesis/qa/R2-B-flow-report.md` | B 组报告（跨章流程闭环图 + 断链清单） | B 组审校子进程 |
| `synthesis/qa/R2-C-perf-det-report.md` | C 组报告（预算/确定性/证据戳） | C 组审校子进程 |
| `synthesis/qa/R2-D-content-art-report.md` | D 组报告（内容/美术/音频/可测试性） | D 组审校子进程 |
| `synthesis/qa/R2-E-implementation-report.md` | E 组报告（I1–I6 映射与可落地性） | E 组审校子进程 |
| `synthesis/qa/R2_ACCEPTANCE.md` | 出口验收记录（门槛逐项判定 + 豁免清单 + 复核命令与输出） | 主进程/验收子进程 |
| `synthesis/qa/R2_SUMMARY.md` | R2 总结（≤1,200 字 + 表） | 主进程/R2 协调 |
| `synthesis/qa/R2_CHANGES_CONSOLIDATED.md` | R2 修订合并总表（若 R2 进入逐章修订；格式同 R1_CHANGES_CONSOLIDATED） | 收口子进程 |
| `synthesis/qa/blueprint-audit-r2.{md,json}` | `audit_blueprint.mjs` 全量输出（工具生成） | 工具 |
| `synthesis/blueprint/CHANGES-R2.md`（可选，追加式） | 各章 R2 修订摘要行 | 主进程汇总 |

> 注：审校子进程**不直接改章节**；修复由主进程派发 owner 章子进程（或主进程裁决后统一批改），每项修复在 `R2_ISSUES.csv` 回填 `status=fixed` 与 `resolution`，复核后置 `verified`。

---

## 6. 轮次与验收门槛

### 6.1 轮次
| 轮次 | 名称 | 内容 | 产出 | 建议并发 |
|---|---|---|---|---:|
| **R2.0** | 准备与基线 | 冻结基线 commit；跑 audit/扫描；导入 R1 遗留（DIF-01…18、O-*、CHANGES-R1 缺登记 15 章）；初始化 `R2_ISSUES.csv` | 基线快照、台账骨架 | 1–2 |
| **R2.1** | 机械全量 | `audit_blueprint --strict`、自定义只读扫描（§3.2）、均分/均衡统计；自动生成 P0/P1 候选；人工分类 | 机器报告、候选问题表 | 1–2 |
| **R2.2** | 分组审校 | A–E 五组并行（可再按章拆子进程，32 槽位）；每项检查清单落到通过/失败/问题 ID | 5 份分组报告 + 台账更新 | 5–12 |
| **R2.3** | 裁决与修复 | 主进程裁决跨章冲突/R0 v0.4 变更；派发 owner 章子进程修复；逐条回填 | 修订后的章/契约 + `R2_CHANGES_CONSOLIDATED.md` | 8–20 |
| **R2.4** | 复核与验收 | 重跑 audit + 扫描；逐项 `fixed→verified`；门槛判定；遗留豁免登记 | `R2_ACCEPTANCE.md`、`R2_SUMMARY.md` | 2–4 |

> 允许 R2.1/R2.2 与 R1 收尾并行（本计划 §7 现状即 R2.0 输入）；发现 P0 可提前插入 R2.3 热修（既有 `r2-early-review*.md` 先例）。

### 6.2 验收门槛（出口条件，全部满足）
1. **P0 = 0**（台账 `severity=P0` 且 `status∈{open,in_progress}` 计数为 0；`waived` 仅限主进程书面批准的工具误报，≤3 且逐条有理由）。
2. **关键 P1 = 0 或 100% 已登记**：涉及契约/接口/存档/预算/哈希/里程碑/测试 ID 的 P1（含 DIF-01…16 中的偏离项）必须 `verified`，或 `waived` 且写明 owner、重访触发与截止波次；非关键 P1 关闭率 ≥90%，其余有登记。
3. **`audit_blueprint.mjs --strict`**：`errors = 0`（或全部为已批准豁免的误报）；`missing = 0`；`words_below_min = 0`；`header_ok = 28/28`；`sections_ok = 28/28`；`links_broken = 0`；`crossrefs_broken = 0`；`cgap 174/174`；`terms_forbidden = 0`；`invalid_anchor = 0`；`warnings` 较 R1 基线（246）不增加且 P0/P1 类 warning 清零（`term_review` 逐条确认、`not_found_mention`/`unstamped_numbers` 消解或登记）。
4. **接口差异**：DIF-01…18 全部 `closed`（fixed 或 R0 v0.4 登记）；无新增 DIF 类偏离。
5. **跨章闭环（B 组）**：7 条主链路（个体→家庭→聚落→政权→经济→战争→叙事）+ 联机/Mod/存档闭环无断链；每条 MUST 至少 1 个测试 ID 并登记到 26 总索引。
6. **字数与结构**：28 章中文字数不低于 R1 基线（初融字数合计 595,593）；四节齐全；每章 ≥10 条可定位锚点；无空节/占位「待补」。
7. **测试 ID 命名空间**：14 §1.3 为唯一表；`M25-*`/`MUST-<NN>-xx` 别名 0 或已登记；`T-MILE-*` 已登记；`WX-xx`/`T-WX-xx` 区分注明。
8. **证据戳**：`[未运行]`/`[待验证]`/`[设计估算]` 不被写成已通过；`evidence-ledger` EV 编号与正文引用一致；`[EV 待分配]` 项全部登记（可延后分配但不悬空）。
9. **实现映射**：E 组 12 项通过；`16 §1.6` 映射与 `impl_tasks.csv` 一致；无阻塞 I2/I3 的契约缺口。
10. **分册/专题**：7 册与 20 专题无与 R0/28 章冲突的旧口径（数字/编号/术语）；引用锚点抽检通过率 ≥95%。
11. **产出齐全**：§5 列出的文件全部落盘；`R2_SUMMARY.md` 通过主进程复核并归档；`R2_ACCEPTANCE.md` 记录复核命令与原始输出摘要。

---

## 7. 现状（只读核对，2026-12-17T12:13Z）

**命令**：`node workspace/scripts/audit_blueprint.mjs --strict`（`--strict` 支持；有 error 时退出码 1；该工具默认写 `synthesis/qa/blueprint-audit-r1.{md,json}`，本次未改任何章节正文）。

**结果**：`exit=1`；阶段提示「R1 尚在进行中（快照：带 R1 头信息 28 章 / v0 形态 0 章）」。

| 项 | 现状 | 门槛 |
|---|---|---|
| 章节 | 28 存在 / 28（缺失 0） | 0 缺失 |
| 字数低于下限 | **0/28**（下限见 R1_CHAPTER_BRIEFS §2.0；最小余量 07 10,866/5,000） | 0 |
| `header_block` / `skeleton_sections` | 28/28 OK / 28/28 OK | 28/28 |
| `terms_forbidden` | 0 | 0 |
| `cross_refs` | 24 条 / 失效 0 | 0 失效 |
| `markdown_links` | 0 断链 | 0 |
| `cgap_coverage` | 174/174 | 174/174 |
| 锚点 | 1,379 条；校验 395 条，失效 **2**（21:902，`reports/25-fantasy-map-generator/REPORT.md:216-232`、`reports/01-ashfolk/REPORT.md:301` 文件缺失） | 0 失效 |
| 无戳数字 | 7,332（`unstamped_numbers` warning 28 条） | 消解/登记 |
| `not_found_as_fact` | **1**（18:317，提问句中的 `【未找到依据】` 误报） | 0 或豁免 |
| **错误 / 警告** | **3 E / 246 W** | E=0（或豁免）；W 不增 |
| 警告构成 | `term_review` 185、`not_found_mention` 33、`unstamped_numbers` 28 | 逐条确认 |

**按章 error/warning（audit JSON）**：
- 有 error：`18`（1E/2W，`not_found_as_fact`）、`21`（2E/4W，`invalid_anchor`×2）。
- 其余 26 章 0E；warning 最高：`15`(34)、`27`(31)、`00`(23)、`13`(17)、`04`(16)、`02`(14)、`03`(14)、`19`(12)、`17`(10)。
- warning 最少：`07`(1)、`22`(1)、`24`(1)、`11`(2)、`23`(2)、`25`(2)、`01`(3)、`09`(3)。

**R1 收口状态（同期核对）**：
- `CH-00…CH-27` 28/28 存在；`CHANGES-R1.md` 19 行，覆盖 13 章 + 3 专题行 + 1 任务卡行；**15 章（01–13、15、17）未登记**（见 `R1_CHANGES_CONSOLIDATED.md` §2.2）。
- 接口差异扫描：18 项 DIF，其中 **偏离 11**、**待 R2 核对 7**（见 `R1-interface-diff.md`）。
- 既有 R2 早期审校已覆盖 20 章（`r2-early-review.md`、`r2-early-review-wave34.md`、`r2-early-review-wave34b.md`）；未修订 8 章（00、18、20、21、22、24、26、27，其中 22/24/26 有 12-18 对齐/回改/收口登记）。
- `workspace/state/blueprint.json` 的 R1 阶段状态仍为 `phase2_research_in_progress` / `r1_phase_status: in_progress`（audit `meta`）；R2.0 启动时由主进程更新。

**R2.0 建议首批动作**：
1. 主进程补录 `CHANGES-R1.md` 缺失 15 章行（CH-01/10 可直接搬汇总行）；
2. 修 2 个 `invalid_anchor`（21:902）与 1 个误报 `not_found_as_fact`（18:317）；
3. 建立 `R2_ISSUES.csv`，导入 DIF-01…18、R1 开放问题、CHANGES-R1 缺登记、21 灾害计数不一致；
4. 派发 A–E 五组审校（本计划 §2 清单）并同步重跑 `audit_blueprint.mjs --strict --json` 存档基线。
