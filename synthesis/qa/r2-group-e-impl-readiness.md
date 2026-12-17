# R2 E 组审校报告：实现可落地性 / I0–I6 ↔ M/C/A/V 映射 / 追溯性

> 审校人：R2 E 组审校子进程（只读审校 + 写报告）｜日期：2026-12-17（UTC 12:48Z 观测快照）
> 基线：文档仓库 `参考项目`（`CONTRACTS-R0.md` v0.3.1、`SHARED_CONTEXT.md` §9–§14、草案 28 章 R1/R2-early 稿、`synthesis/qa/impl-review-*.md`）；实现仓库 `E:/新worldbox项目调查/game` **main `68ad7c2`**（观测期间主进程持续推进：`d99793a` → `68ad7c2`，合入 `feat/i6-econ`；`feat/i2-wbdata` 新增 `47cdb63` 修复提交；worktree 31→32 个）。
> 范围：R2_REVIEW_PLAN §2 E 组 12 项检查 + 任务书 6 大项；只读草案/契约/蓝图/状态表/`game/` 各分支与 worktree；不改任何章节或源码（仅写本报告、`-SUMMARY.md` 与 INBOX 追加 1 条）。
> 证据路径缩写：`草案/` = `从零开始的全新worldbox文档大全（也是最初的草案）/`；`game` = `E:/新worldbox项目调查/game`；`wt/` = `E:/新worldbox项目调查/game-worktrees/`；`qa/` = `synthesis/qa/`。

---

## §0 结论与统计

**总评：不完全通过（PARTIAL）。** 实现仓库 I0 基础扎实、合并链路在推进（I1/I3/I4/I6-worldgen/I6-econ 已进 main），但 **16 §1.6（T-24 权威映射表）与 `impl_tasks.csv` 严重过期**、**哈希/blake3 实现四处分裂**、**19/21 元素/天气契约与 2b 预算未走 R0 v0.4 裁决**、**M5 迁移/物流、M2 气候、美术工具链、CI 门禁覆盖存在大片空白**，尚不满足 R2 出口门槛第 9 条（"E 组 12 项通过；16 §1.6 与 impl_tasks.csv 一致；无阻塞 I2/I3 的契约缺口"）。

| 组 | 数量 |
|---|---:|
| 问题总数 | **28** |
| **P0** | **2**（E2-01、E2-02） |
| **P1** | **16**（E2-03…E2-18） |
| **P2** | **10**（E2-19…E2-28） |

| 检查清单（R2_REVIEW_PLAN §2 E 组 12 项） | 结果 |
|---|---|
| E-01 实现轴映射 | **FAIL**（E2-03/04/05/06） |
| E-02 crate 落地 | **PASS**（Cargo.toml 13 active + `wb_script` 未建；CI `deps` 校验方向；`wb_api` 仅依赖 `wb_core`） |
| E-03 数据结构可编码 | **PARTIAL**（E2-02/23） |
| E-04 算法可编码 | **PARTIAL**（E2-07/08/10/11） |
| E-05 RON/数据可加载 | **PARTIAL**（E2-14/23） |
| E-06 存档可迁移 | **PARTIAL**（E2-02/18） |
| E-07 无头/CI 可执行 | **FAIL**（E2-09/17） |
| E-08 渲染/视图可落地 | **PARTIAL**（E2-13/15） |
| E-09 里程碑可验收 | **PARTIAL**（E2-06/27） |
| E-10 风险与回退 | **PARTIAL**（E2-16） |
| E-11 未决项台账 | **FAIL**（E2-18/23） |
| E-12 性能预算到实现 | **PARTIAL**（E2-10/11/12） |

**观测快照（game @ `68ad7c2`，2026-12-17T12:48Z）**
- **main 已合入**：I0（`393da1a`/`9d94a75`）、I1 `wb_api`+`wb_world`（terrain/chunk/eco/elem/gen）、I1 `wb_core`、I3 `wb_sim` 核心（8 阶段/分频/时间轮/命令/预算）+ `wb_path`、I4 `wb_save`+`wb_headless`、I6 `wb_world::gen`、I6 `wb_sim::econ`、`fix-toolchain`。main 上 `wb_data`/`wb_mod`/`wb_render`/`wb_narrative`/`wb_net`/`wb_app` 仍为 1 文件占位。
- **有提交未合入（待审/待修）**：`feat/i1-wbedit`（ad0a891）、`feat/i1-wbhash`（c063d99）、`feat/i2-wbdata`（47cdb63，审校 P1 已修）、`feat/i2-wbmod`（f16f1d5）、`feat/i3-wbai`（04f5be4）、`feat/i3-wbnarrative`（f37f15b）、`feat/i5-wbrender`（cdc9501）、`feat/i6-life`（fe29d50）、`feat/i6-poli`（5fd73ee）、`feat/i6-audio`（48dcf40）、`feat/i6-content`/`feat/content-batch2`（0f4eb17）、`feat/i6-eco`（db24436）。
- **仅有脏工作区/未提交**：`wt/i1-wbblake3`、`wt/i3-wbnet`、`wt/i5-atlas`、`wt/i6-wx`、`wt/i6-story`、`wt/i6-timeline`、`wt/i6-baseline`、`wt/i6-perf-regress`、`wt/i6-pipeline-roundtrip`、`wt/content-batch2`、`wt/i6-life`（合并在飞）。
- **tag**：仅 `impl-i0`；I1/I3/I4/I6 合并后无 `impl-i1…` tag。
- **impl 审校报告 18 份**：i0、fix-i0-contract、fix-toolchain、i1-wbapi、i1-wbworld、i1-wbelem、i2-wbdata、i3-wbsim、i3-wbpath、i3-wbai、i3-wbnarrative、i4-wbsave、i4-wbheadless、i5-wbrender、i6-worldgen、i6-econ、i6-life、i6-poli；**缺审校**：i1-wbedit、i1-wbhash、i1-wbblake3、i3-wbnet、i5-atlas、i6-audio、i6-content、i6-eco、i6-story、i6-timeline、i6-wx、i6-baseline、i6-perf-regress、i6-pipeline-roundtrip。

---

## §1 I 轴 ↔ M/C/A/V 映射（T-24 权威对齐）

### 1.1 I 轴一行一表（`草案/16-里程碑路线图.md:75-89` vs 实况）

| I 轴 | 16 §1.6 现状（文档写的） | 实况（main `68ad7c2` / 分支） | 对应 M/C/A/V | 偏差 |
|---|---|---|---|---|
| I0 脚手架 | I0-scaffold done、I0-docs done、review-i0 done | 一致；另 `fix-i0-contract`/`fix-toolchain` 已合并 | M0（部分） | M0 出口未闭合（E2-06） |
| I1 内核基础件 | "wb_api/wb_world 已合并；i1-wbelem dispatched；i3-wbsim done_pending_review；i3-wbpath、i3-wbai dispatched" | `wb_api`/`wb_world`/`wb_world::elem` 已合并；`i1-wbedit`、`i1-wbhash` 有提交未合入；`i1-wbblake3` 脏工作区；`i3-wbsim`/`i3-wbpath` 已合并；`i3-wbai` 待审 | M0→M1→M2（+M3 调度） | **多项过期**（E2-03） |
| I2 内容与数据 | "i2-wbdata dispatched" | `feat/i2-wbdata` 47cdb63 已修审校 P1（ron 0.12.3、原子、patch 次序、单次哈希、CI 白名单）**待合入**；`i2-wbmod` 待审；`wb_data` 在 main 仍占位 | M0/M3 前置、C1/C2、C6（Mod） | 过期 + 占位 schema（E2-20） |
| I3 模拟循环与 AI | "i3-wbsim done_pending_review；i3-wbpath、i3-wbai dispatched" | `wb_sim` 核心、`wb_path` 已合并；`i3-wbai`、`i3-wbnarrative` 合并 main 后待修 P1；`i3-wbnet` 脏工作区 | M2/M3/M4/M5/M6、C6/24 | 过期；M5 无任务（E2-07） |
| I4 存档/回放/无头 | "i4-wbsave dispatched" | `wb_save`、`wb_headless` 均已合并（仅 `scenario`/`bench` + ToyDriver）；真实 `SimDriver` 适配器未立项 | M7、M0/M1/M9 入口 | 过期；入口缺口（E2-09） |
| I5 渲染/表现层 | "I5-render queued（待 render-demo 实测）" | `i5-wbrender` 待审（P1×2）；`i5-atlas` 空 worktree；`i6-audio` 分支有提交未审 | M9（渲染轨从 M1 并行）、A1–A3 | 过期；美术工具链无任务（E2-15） |
| I6 内容与玩法闭环 | "i6-worldgen dispatched；I6-gameplay queued" | `worldgen`、`econ` 已合并；`life`/`poli`/`eco`/`content` 分支待审/未审；`wx`/`story`/`timeline`/`baseline` 未提交；`i6-perf-regress`/`i6-pipeline-roundtrip` 新建 | M1–M8 收口、C1–C6、A1–A3、V0–V4 | 过期最严重（E2-03/04） |

### 1.2 M/C/A/V 覆盖矩阵（已合并代码 / 在飞分支 / 仅文档）

图例：●=main 已有实质代码；◐=分支有提交待审/待修；○=仅脏工作区或无任务（仅文档）。

| 里程碑 | 覆盖 | 已有/在飞 | 缺口（无任务或未闭合） |
|---|---|---|---|
| **M0 骨架与工具链** | ◐ | 13 crate 占位、CI fmt/clippy/test/deps、`wb_core`、`wb_api`、`wb_headless` 入口骨架 | **`verify` 一条命令、证据台账脚本/`docs/evidence/`、`wb_app` 窗口 + 2,000 tick 与 headless 哈希一致**（E2-06）；`scripts/`/`tests/`/`demos/` 目录缺；6 篇决策笔记未在 game 仓库 |
| **M1 世界生成** | ◐ | ● `wb_world` 16B/Chunk/eco、`wb_world::gen` 17 步；◐ `wb_world::edit`+`rehydro`（i1-wbedit）；● `wb_world::hash` 未合入（i1-wbhash） | `wb_headless gen/map-preview` 子命令；`spin_up_cycles=150`（O-16-06 落点未定）；1024²/2048² 基线报告入仓（`wt/i6-baseline` 空）；生成性能 2.3–3.0× BUD（E2-10） |
| **M2 网格/元素/气候** | ◐ | ● `wb_world::elem`（4KiB 块/五阶段/桥接骨架）；◐ `i6-eco`（PFT/NPP/放牧/Auto-Evo-lite） | **气候粗格/WIND/季节/火 SPREAD_LUT/水枯荣/演替（04 章）无任何 impl 任务**；天气基础 `WeatherState` 在 `wt/i6-wx` 脏区未提交；元素层不达标且 18C 契约未裁（E2-02/11） |
| **M3 具名个体+需求+AI** | ◐ | ● 8 阶段/分频/时间轮/命令/预算、`wb_path` 空间桶/A*/流场/PathQueue；◐ `wb_sim::ai`（效用/Job 规则/Claim/LifeEvent 宏）、`i6-life`（Person/Roster/需求/健康/死亡/情绪/关系/生命周期） | 观察器数据结构与 `FirstDivergence` 生产版（wb_headless 仅 toy）、`first-accident --profile m3` 场景文件与断言、`kill`/`DeathCause` 唯一入口落地（04/06 共 owner） |
| **M4 生态账本** | ◐ | ◐ `i6-eco`、`i6-content` batch1（41 物种）；● 物种原语在 `wb_world::eco` | `Ledger` 13 列、`DeathCause` 映射、`--eco-run`、内容三层门禁 CLI、`CN-*` 夹具、火后留种恢复仿真（04）均未落地 |
| **M5 劳动/建造/物流** | ○ | 仅 `wb_sim::ai` 的 JobClaim/规则（局部） | **整章 07 无 impl 任务**：`custody::transfer`/`Receipt`/`ops` 窗口/`Job/JobStep/Reservation`/`BlueprintDef` 四阶段/`Stockpile`/`RecipeDef`/载具/沉没撤港/守恒校验器（E2-07）。**主链最大空白** |
| **M6 聚落/政权/外交** | ◐ | ● `wb_sim::econ`（T0–T3-lite）；◐ `i6-poli`（聚落/领土/Realm/外交/战争/迁居最小切片） | `presim_ticks=800` 开局预演；科技 DAG 全表与研读（M-07-2 40 tick）；T2/T3 完整版；`RealmFell`/遗民去向闭环；`ignite_to_realm` 场景与 S0–S4 断言 |
| **M7 存读档/确定性/回放** | ◐ | ● `wb_save`（段 0–22+footer、TOC、快照往返、`world_hash`、轻量 `StateHash`+`HashCadence`、NWRP 回放骨架）；`wb_headless bench` | 字段级迁移与样例档库/`migrate_all_samples`；21/22 仍 PassThrough；18C/16C 未接；`wb_headless replay` 子命令与 `--compare-threads/--compare-batch/--verify/--diff`；撤销页历史（C-20）；自动存档时间轮 |
| **M8 文化/宗教/历史** | ○ | `wt/i6-story`、`wt/i6-timeline` 仅脏工作区 | 文化双缓冲/四型信仰/Favor（21）/程序化语言/王朝继承；`EventLog`/`ChronicleEntry`/故事筛选；`first-year` 入口——**全部无已审实现** |
| **M9 最小可玩闭环** | ◐ | ◐ `i5-wbrender`（相机/缩放/裁剪/48B 实例/光照契约 + wb_app 骨架）；`i6-audio` 分支 | `wb_app` UI/输入/线程桥、`PowerOp` 管线 + `powers.ron` + V0 神力集、`dragon` 状态表、`v0_slice`/`first-minute`/`first-accident`/`first-year` 场景与截图 → **V0b 门无路径** |
| **C1 物种量产** | ◐ | ◐ `i6-content`（batch1 41 物种、96+8 规则、lore 14、goods/recipes/buildings/tech/jobs、weather/hazards/powers 52、biomes 26、lineage、manifest）；`content-batch2` 在建 | 距 40→≥120→300–500 尚远；三组测试自动生成；三层门禁 CLI；未读字段审计接入 |
| **C2 规则/科技/建筑扩表** | ○ | `i6-content` 含基础表；`i6-econ` T0–T3-lite | 规则模板展开 10k/20k、稀疏交互矩阵索引（20 §4）、完整科技/建筑/配方表与 T2/T3 完整版——无专门任务 |
| **C3 神话 18 种** | ○ | 无 | `sm_*.ron` 状态表、类别模板、`summon_myth`/Favor/祭品；`dragon` 示范——无任务 |
| **C4 文化/宗教/语言/王朝** | ○ | 无 | M8 内容表与场景——无任务 |
| **C5 天气/灾害/神力全谱** | ○ | `wt/i6-wx` 脏工作区；content 有 52 条数据 | 13 天气/9 类灾害 FSM/41 神力+10 E/信仰奇迹/末日——**无已审代码、无 impl 任务书**（E2-18） |
| **C6 Mod/编辑器/联机/LLM** | ◐ | ◐ `i2-wbmod`（待审）；◐ `i3-wbnarrative`（待审，P1×4）；`i3-wbnet` 脏区；`wb_narrative` 在 main 占位 | P2 锁步 `NET-01` 五门控、编辑器接口（GAP-11）、`--llm-replay` 接入原位——无正式任务 |
| **A1–A3 美术** | ○ | `wt/i5-atlas` 仅 1 文件脏区 | `palette.ron`/`pack_atlas`/`check_art`/`artgen`/`artqa`/`fx_check`/`art.lock.json`/LFS/contact sheet/Credits/AI 台账、T0 素材——**无 impl 任务**（E2-15） |
| **V0–V4 验证** | ○ | 仅 `wb_headless` 命令骨架 + `ToyDriver` | 全部剧本场景文件、官方三入口、72 张截图矩阵、跨平台 DetL2、DetL1 CI 激活——无任务（E2-09/17） |

### 1.3 缺口清单（按 I0–I6 归组；建议任务名 + 依赖）

| 组 | 建议任务名 | 内容 | 依赖 |
|---|---|---|---|
| I0 | `i0-verify-entry` | `scripts/verify.*`（fmt→clippy→test→deps→内容→replay→scenario 冒烟）、`docs/evidence/` 骨架、数字戳/证据台账脚本、`.gitattributes`、LICENSE | 无（I0 遗留，闭合 M0） |
| I1 | `i1-hash-unify` | blake3/HashCadence/`StateHash`/`world_hash` 收到 `wb_core::hash` 单源，删 wb_save/wb_world 重复实现、重录金值（E2-01） | 主进程裁决 owner；`i1-wbhash`+`i1-wbblake3` |
| I1 | `i1-wbedit-review` / `i1-wbhash-review` | 补齐两分支独立审校 + 合并（含 `WorldMap::edit`/`rehydro`） | `i1-hash-unify` |
| I2 | `i2-wbdata-merge` | 合入 47cdb63（CI 白名单、ron=0.12.3）；随后 `i2-wbdata-cli`（`--validate/--stats/--lint`）与占位 schema 替换（03/07/08/20/21 owner 定稿） | CI 白名单随分支合入（E2-14/23） |
| I2 | `i2-wbmod` 审修复合 | 依 `impl-review-i2-wbmod` 待补审 | `i2-wbdata` |
| I3 | `i3-ai-fix` | `i3-wbai` 改 `wb_core::rng::derive_seed`、OC profile 重录 bench（4u 集成 104.7% 已超） | `i2-wbdata` |
| I3 | `i3-m2-climate`（新） | 04 章 `ClimateGrid`/WIND/季节/SPREAD_LUT/水枯荣/演替/`Ledger` 13 列/`kill` 唯一入口 | `i1-hash-unify`、`wb_data` |
| I3 | `i3-m5-custody-jobs`（新） | 07 章 custody/transfer/Receipt/ops 窗口/Job/Reservation/Blueprint/Stockpile/RecipeDef/载具/守恒校验 | `wb_sim` 核心 + `wb_data` |
| I4 | `i4-simdriver-replay`（新） | 真实 `SimDriver` 适配器 + `wb_headless replay/longrun/fault/chaos/validate-content/eco-run/gen/map-preview` 子命令 + `migrate_all_samples` + 样例档库 | `wb_sim`+`wb_save`+`i1-wbedit`+`wb_data` |
| I5 | `i5-wbrender-fix-ui` | 修 review P1（季节色偏、Bevy 入根 `[workspace.dependencies]`/依赖授予）；`wb_app` 窗口/UI 面板/线程桥/`--screenshot` | `fix-toolchain` 依赖白名单（bevy） |
| I6 | `i6-climate-eco-wiring` | 把 `i6-eco` 接入 `wb_sim` 8 阶段、`--eco-run`、CN 门禁、物种批量 | `i3-m2-climate`、`i6-content` |
| I6 | `i6-presim-poli` | `presim_ticks=800`、科技 DAG、T0–T3 接入、`i6-poli` 修 P1-1 战争复活后合入、S0–S4 断言 | `i6-econ`、`i6-poli`、`i6-life` |
| I6 | `i6-wx-powers` | `i6-wx` 提交审校：WeatherState 13/9 类 Hazard/PowerOp 41+dragon | `i2-wbdata`、`i6-content` |
| I6 | `i6-story-chronicle` | `i6-story`+`i6-timeline` 提交审校：`HistoryEvent`/`ChronicleEntry`/Sifting/NarrativeLog 边界 | `i6-life`、`i6-poli`、`i3-wbnarrative` |
| I6 | `i6-art-pipeline`（新） | 25 章 `tools/artgen`/`artqa`/`pack_atlas`/`check_art`/`fx_check`/palette/Credits/AI 台账 + A1 首批资产 | `i0-verify-entry`、`content` |
| I6 | `i6-v0-slice`（新） | 官方三入口 + `v0_slice` 场景 RON、截图矩阵、`PowerOp` UI 闭环 → V0b 门 | 以上多任务 |

---

## §2 章节验收 ↔ 实现可落地性

### 2.1 检查项逐项（R2_REVIEW_PLAN §2 E 组扩展）

| # | 检查项 | 结果 | 证据/问题 |
|---|---|---|---|
| E-01 | 实现轴映射（16 §1.6 权威、与 CSV/`IMPLEMENTATION_PHASE_PLAN`/`game` 一致） | **FAIL** | `草案/16-里程碑路线图.md:79-89` 六行均与 main/分支不符；`workspace/state/impl_tasks.csv:1-33` 缺 11 个在飞任务、第 12 行起列结构漂移、状态陈旧 → E2-03/04/05 |
| E-02 | crate 落地（13 active + 1 reserved；`wb_api` 无引擎依赖；`wb_data` 不改名；`wb_ui` 非独立 crate） | **PASS** | `game/Cargo.toml:3-17` members = 13 active、无 `wb_script`；`ci.yml:126,189-201` 校验直接依赖与禁止边；`wb_api` 仅 `wb_core`。注：第三方依赖授予在 main 为空，`feat/i2-wbdata` 47cdb63 已带白名单（E2-17 备注） |
| E-03 | 数据结构可编码（MUST 结构有 Rust 草案/字段/断言；`size_of` 齐全） | **PARTIAL** | 已落地断言：`TerrainBase` 16 B（`wb_world/src/lib.rs:28`）、`Chunk`（`chunk.rs:279`）、`EcoDynamic==8200`（`eco.rs:48`）、`ElemChunk==4096`（`elem.rs:274`）；但 19 `ElemKind`/`ElemId` 并存未裁（`草案/19…:190,1226`）、`HeatSources`/18C 子块未登记（`草案/19…:1220`）、21/22/23/24/25 类型未在代码中落地（E2-02/20） |
| E-04 | 算法可编码（8 阶段/CA/A*/流场/经济/编年史/Sifting/Adjudicator 无空节、无「待补」） | **PARTIAL** | 19–25 正文「待补/TODO」0 命中；已实现：8 阶段（`wb_sim`）、元素五阶段、A* poll/流场、17 步 worldgen、经济 T0–T3-lite；未实现/未提交：07 全部、22 编年史/Sifting、21 灾害/神力、04 气候火水、`wb_narrative` 仅在分支 |
| E-05 | RON/数据可加载（`freq.ron`/`biomes.ron`/样例/weather 等 + 校验步骤 0–5 + `content_hash` 分层） | **PARTIAL** | `i2-wbdata` 分支：47+40+15 原子、阶段 0–5、三层哈希、`ron=0.12.3`、单次哈希修复；`i6-content` 分支：content/ 包（41 物种、96+8 模板、52 天气/灾害/神力、biomes 26）；未合入；`wb_data --validate/--stats/--lint` CLI 未实现（`草案/20…:1166-1170`）；5 个 schema 仍为占位（E2-20/21） |
| E-06 | 存档可迁移（段 0–22、TOC/file_hash、迁移器、`Assumption`、`SaveSectionProvider` 边界） | **PARTIAL** | `wb_save` 已合并（段表/footer/往返/`world_hash`/NWRP/解码上限/`HashCadence`）；边界合规（`wb_save` 不依赖 `wb_sim`，`ci.yml:196`）；但迁移仅最小、无样例档库/`migrate_all_samples`、21/22 PassThrough、18C/16C 未落（E2-02/18） |
| E-07 | 无头/CI 可执行（`wb_headless` 子命令与 14/26 CLI 名/输出 schema 一致） | **FAIL** | `wb_headless/src/cli.rs:618-623` 仅 `scenario`/`bench`（+version/list/help），`SimDriver` 仅 `ToyDriver`（`docs/I4_WBHEADLESS_REPORT.md` §0 自述）；缺 `replay`/`longrun`/`fault`/`chaos`/`validate-content`/`eco-run`/`gen`/`map-preview`/`audit`；14 §5.3/§11 与 26 §9 阶段 3–7 无法执行（E2-09） |
| E-08 | 渲染/视图可落地（`ViewSource`/`WorldView`/`FrameDelta`/三缓冲/`Publish`/`FxEvent`/`OverlayLayer`、Bevy 0.20.1、ENV-01） | **PARTIAL** | `wb_api` 已有 `view.rs`/`ui.rs`/`power.rs` 类型；`i5-wbrender` 待审（季节色偏 P1-1、bevy 未入根 workspace/授予 P1-2）；`rust-toolchain.toml` = 1.100.1 ✓；`wb_app` 仅 `lib.rs` 占位；三缓冲/Publish/FxEvent 未在 main 出现 |
| E-09 | 里程碑可验收（16 24 张卡字段齐；M0 首轮目标与 18 章一致；V0–V4 与 14/26 一致） | **PARTIAL** | 24 卡字段/风险/回退/工作量齐全（`草案/16…:106-626`）；V0–V4 在 14/16/26 已对齐（M-08-1）；但 M0 出口（`草案/16…:119`）无实现；`T-MILE-09`/`MUST-16-xx` 登记未收口（`草案/16…:871,877`）→ E2-06/27 |
| E-10 | 风险与回退/决策记录一致 | **PARTIAL** | 16 每卡有风险与回退/回退锚点；冲突：16 `MUST-16-04` 以 00 §6 为准（`草案/16…:831`），而 `草案/00…:318-322` 并行上限 ≤3/20–32 与 D31/D32（64/≥48）冲突 → E2-16 |
| E-11 | 未决项台账（`O-*`/`T-*`/`R0-OPEN-*` 登记、主进程入口无遗漏、DIF-01…18 关闭/排期） | **FAIL** | `qa/R2_REVIEW_PLAN.md:263-265`：DIF 18 项中偏离 11、待核 7；19/21 的 CONTRACT-CHANGE 与开放问题（O-19-01/04/05/06、O-21-01/02/03/05/07/13/15）未裁；`[EV-P 待分配]` 数值被引用（R0-OPEN-11）→ E2-18/20/21 |
| E-12 | 性能预算到实现（13 §8 命令/阈值可执行；GATE 激活状态与 CI 阶段一致） | **PARTIAL** | 13 §13.2（`:905-919`）仅 GATE-01/02/14 已激活；GATE-03/05/06/15 代码已在 main（wb_save/replay）但 CI 未接、13 未更新；GATE-04/07/08/09/10/11/12/13 待激活；`wb_headless` 无 `bench-econ/eco-run` 等（E2-10/11/12/17） |

### 2.2 01 MUST 可落地性（51 条）

- 计数：W1–W6、P1–P5、H1–H7、C1–C7、E1–E7、PW1–PW6、U1–U7、S1–S6 = **51 条 MUST**（`草案/01…:20-112`），每条均有验收方式与测试 ID（R-01…R-25 + 跨族）；26 §3.1–3.2 覆盖矩阵已建立（`草案/26…:146-218`）。
- **可落地性分层**：
  - 已有/在飞可对位：W1（worldgen + `content_hash`）、W2（biomes 26 规则）、P3（Person/世代槽位 — i6-life 分支）、H1/H2/H3/H6（i6-life + i3-wbai 分支）、H5/C2/C4（部分：econ + i6-poli；custody 缺）、E2/E6（eco 分支）、E7（i6-wx 脏区）、S1–S4（wb_save 骨架 + 缺 replay CLI）、S5/S6（缺 `wb_app`/打包）、U1/U3/U4/U7（缺 wb_app/UI）。
  - **只有文档没有可执行路径（无代码/无任务）**：W3/W4/W5/W6（W4 四时段光照/法线与 A 组全部）、P1/P2/P4/P5（开局火种、抽象人口、`display_count_equals_roster`、人数面板——M9/UI 未立项）、H4（动画脚点/步态断言无渲染任务）、H7 全灾害（C5）、C1/C3/C5/C6/C7（科技 DAG、载具、Realm 六条件、战争后果、文化/信仰/语言——i6-poli 仅最小切片）、E1/E3/E4/E5（批量物种/关系/群聚/神话 18 种）、PW1–PW6（`PowerOp` 管线 41+10 未立项）、U1–U6（UI/图标/图层/速度/小地图无 wb_app 任务）。
- **验收路径依赖**：01 的多数验收方式直接调用 `wb_headless gen/scenario/bench --content`、`wb_app`、`wb_data --validate/--stats`、`wb_headless replay/validate-content` —— 这些入口目前**均未实现**（`wb_headless` 仅 toy），属于「验收写了命令、命令不存在」的共性缺口（E2-09）。

### 2.3 19–25 新章验收 ↔ 接口契约 ↔ 代码

| 章 | 验收条目（计数/位置） | 接口契约节 | 指向的 crate/模块 | 可落地判断 |
|---|---|---|---|---|
| 19 | M-19-01…15 + T-ELEM-01…26（`草案/19…:1190-1215`） | §8.4 接口契约总表（`:866-883`） | `wb_world::elem`（已存在）、`wb_data`（ElemReaction）、`wb_core::sys`、18C 存档 | **部分可执行**：`wb_world::elem` 已合并并有 T-ELEM 部分单测；2b 预算不达标、18C/`HeatSources` 未登记、`ElemProps` 归属未裁（E2-02/11/18） |
| 20 | MUST-20-01…12 + CN-*（`草案/20…:1151-1166`） | **无独立接口契约节**（散见 §2/§3/§8/§9） | `wb_data::content`/`dsl::atoms`、`wb_data --validate/--stats`、`wb_headless bench --content c2` | **部分**：`i2-wbdata` 分支覆盖 62 原子/部分 schema；`--validate/--stats` 与批量内容、CN-L1/L2/L3 命令未落地；5 schema 占位（E2-20） |
| 21 | M-21-01…14（`草案/21…:1254-1268`）+ 81 用例 | **无独立接口契约节**（§1 数据流/§8 映射） | `wb_sim`（WX/HAZARD/POWER/FAITH SystemId）、`wb_world`（moist/SNOW/`world_map::edit`）、`wb_app`、`wb_save` 16C/16D | **尚无已审代码**：`wt/i6-wx` 脏区；`WeatherState`/`Hazard`/`PowerOp`/`dragon` 均未落地；O-21-01/02/03/05/07/13/15 未决（E2-18） |
| 22 | M-22-01…14（`草案/22…:1351-1378`） | §8 与相邻章的接口（`:992`），无总表 | `wb_sim`（history/chronicle/story）、`wb_save` 段 14/21、`wb_data` lore/命名 | **尚无已审代码**：`wt/i6-story`/`wt/i6-timeline` 脏区；`T-HS-*` 全部 `[未运行]` |
| 23 | 验收条目 MM-23-*（SHOULD，`草案/23…:1374-1430`） | §8? 无独立「接口契约」节（接口散见 §2/§3/§7） | `wb_mod`、`wb_net`、`wb_save` 段 17/19/20/22、`wb_api` | **分支有提交未审**：`i2-wbmod`（待审）、`i3-wbnet`（脏区）；`HookId`/`PatchOp`/`NET-01` 无已审代码 |
| 24 | M-24-01…12（`草案/24…:954-983`）+ LLM-T01…24 | §8 接口契约汇总（`:818`） | `wb_narrative`（`wb_core+wb_api+wb_save`）、`wb_save` 段 21/22、`wb_headless --llm-replay` | **分支有提交待修**：`feat/i3-wbnarrative` P1×4（判别值序/段 21/22 字段/重试预算）；默认关契约符合 M-08-5 |
| 25 | 13 组 MUST 断言（`草案/25…:1067-1095`）+ ART-T01…26 | §11.1 接口契约（`:1036`）+ §10 CI 校验 | `tools/artgen`、`tools/artqa`、`pack_atlas`、`check_art`、`fx_check`、`palette_lint`、`wb_data` `species_art` 双向校验、`wb_render` | **无对应代码/任务**：game 仓库无 `tools/`、`assets/`、`content/`（仅分支）；25 的 `M25-*` 断言无可执行路径（E2-15） |

**结论**：19/24/25 有显式接口契约节且指向的 crate 名与 R0 的 13+1 crate 集合一致（`wb_world::elem`/`wb_data`/`wb_narrative`/`wb_render`/`tools/*`）；20/21/22/23 缺独立接口契约节（E2-19，P2），且 21/22/23 的核心类型尚无已审代码或任务。**「只有文档没有可执行路径」的条目**：01 的 W3–W6/P1–P2/P4/P5/H4/H7/C1/C3/C5–C7/E1/E3–E5/PW1–PW6/U1–U6；19 的 2b 预算/18C/HeatSources；20 的 `--validate/--stats` 与 CN 门禁命令；21 全章；22 全章；23 编辑器中段；25 全部工具链与验收断言；26 的场景文件/72 截图/官方三入口。

---

## §3 实现现状 vs R2 口径：需在 I2/I3 关闭的偏差清单

| ID | crate/分支 | 偏差（按现行 R2 口径） | 证据 | 关闭阶段 |
|---|---|---|---|---|
| D-1 | `wb_save`（main）↔ `feat/i1-wbhash` ↔ `wt/i1-wbblake3` ↔ `wb_data` | **blake3 与 `HashCadence` 四处实现**：`wb_save/src/blake3.rs`（自写）、`feat/i1-wbhash:crates/wb_world/src/hash/blake3.rs`+`cadence.rs`（第二套，另含 `state.rs/world.rs`）、`wt/i1-wbblake3` 的 `wb_core/src/blake3.rs`、`wb_data` 直依赖 `blake3 =1.8.9`；12 章/M-08-2 要求单一口径，`wb_save` 金样与 `wb_world::hash` 金值将不一致 | `game/crates/wb_save/src/blake3.rs:253`、`world_hash.rs:133`；`git diff --stat main...feat/i1-wbhash`；`wt/i1-wbblake3` 脏文件 4；`wt/i2-wbdata@47cdb63` `wb_data/Cargo.toml:22` | **I1/I2 合入前（P0 E2-01）** |
| D-2 | `wb_world::gen`（main） | 三档生成 161.1/665.4/3002.0 ms（OC）≈ **2.3–3.0× BUD-GEN** 未达；生成期临时峰值 31 B/格 > 20 B/格；粗格气候偏离（precip/humidity 全格均值、`temp_sea` 行中心纬度、`wind_speed` 恒 128、抖动作用于全部规则）；`content_hash` 为草案 hash 非 blake3（待 `wb_core`）；无并行 8T 实现 | `docs/I6_WORLDGEN_REPORT.md:9,160-168,242`；`qa/impl-review-i6-worldgen-SUMMARY.md` P1-1/P2×12 | I6/I2（blake3 随 D-1） |
| D-3 | `wb_world::elem`（main） | 64k 4.50 ms（审校复测；原型 4.956）/16k 1.15 ms/粗格 0.426 ms，仍超 `STG-2B` 0.25/0.50 ms（9–18×）；运行时表/参数未接入 `step`；0/100 °C 阈值逐 tick 振荡；19 章 §2.4/§6.1 Snow/Ash 冲突未裁；`alloc_per_step` 门禁未测 | `docs/I1_WBELEM_REPORT.md:108,128`；`qa/impl-review-i1-wbelem-SUMMARY.md` 复验段与 P2-3/4/10 | I2/I3（与 E2-02/11 联动） |
| D-4 | `wb_path`（main） | 流场 256² Dijkstra **9.32–10.26 ms** 未达 ≤8 ms 量级（原型 path-bench 6.08 ms 的 1.5–1.7×，单片 0.73 ms/1 片每 tick≈13 tick）；异质代价 384 预算 Unknown 30%；`RegionIndex` 仅最小版（MUST-09-09 未达，无粗路线/细化/误差界）；`alloc_per_step` 未测；报告 O-1/O-3/O-4/O-5 | `docs/I3_WBPATH_REPORT.md:39,152,190-195,207-212,224` | I3/M13 |
| D-5 | `wb_sim` 核心（main） | 合并后已含 65 测；P1 已修；`Command` 占位命名/批次校验与 `wb_api` 类型统一待后续；单 tick 管线集成用例缺（review P2） | `qa/impl-review-i3-wbsim-SUMMARY.md` | I3 |
| D-6 | `wb_save`（main） | NWRP_VERSION 仍 1 但头已插 `hash_cadence` 5 B（与旧录制不兼容）；`ReplaySim::state_hash_light` 默认回退全图；`HashCadence` 待上移 `wb_core`；段 21/22 仍 PassThrough | `qa/impl-review-i4-wbsave-SUMMARY.md` 复验段 P3×4；`docs/I4_WBSAVE_REPORT.md` §0.2 | I4（随 D-1） |
| D-7 | `wb_headless`（main） | 仅 `scenario`/`bench` + `ToyDriver`；真实 `SimDriver` 适配器未立项；缺 `replay/longrun/fault/chaos/validate-content/eco-run/audit`；`--batch/--dual` 等参数缺/占位；哈希为占位（FNV-1a 128 只用于 report 占位） | `crates/wb_headless/src/cli.rs:618-623`；`docs/I4_WBHEADLESS_REPORT.md` §0、§2.1 | I4 |
| D-8 | `feat/i2-wbdata`（47cdb63） | 已闭合 P1-1…5（原子/RecipeDef/patch 次序/精确锁/单次哈希/CI 白名单），但 `GoodDef`/`BiomeDef`/`PowerDef`/`ElemReaction`/`SpeciesPrototype` 仍为占位（已在报告 §2.4-B 登记）；`blake3` 直依赖待 `wb_core` 包装；`hash_offset`/盐表占位；`Index` 非 `Sync` | `wt/i2-wbdata` 上 `docs/I2_WBDATA_REPORT.md:9,97-106,218-222` | I2（合入）；占位替换 I6 |
| D-9 | `feat/i3-wbai`（04f5be4） | 本地 `derive_seed`（GAMMA splitmix）≠ `wb_core::rng::derive_seed`（TODO 未切）；基准在无 `overflow-checks` profile 测得（main 开启后 1.8–2.2× 变慢，集成 think=1 314 µs=104.7% 超 4u；4096 规则 903% 超） | `git show feat/i3-wbai:crates/wb_sim/src/ai/mod.rs:31,129-131`；`qa/impl-review-i3-wbai-SUMMARY.md` P1-1/2 | I3 合入前 |
| D-10 | `feat/i6-life`（fe29d50） | P1-1 非户主死亡也触发继承并改写户主（婴儿死把户主换成长者）；P1-2 `LIFE_EVENT` 季评估上限 64 无游标（2000 人 96.8% 永不被评估）；P2：出生不查 Loaded 上限、迁居不扣路粮、`state_hash` 漏字段、`due_with` 硬编码 NEEDS 等 | `qa/impl-review-i6-life-SUMMARY.md`；`feat/i6-life` 仅 merge commit 未修 | I6 合入前 |
| D-11 | `feat/i6-poli`（5fd73ee） | P1-1 `cycle_war` 快照战争列表，吞并后把已 `Settled` 战争复活为 `Active` 并输出幻影 `BorderClash`；P1-2 需按 main OC profile 复测（0.26–0.36/0.83–0.88/3.21–5.90 ms，512² 全量超 BUD-CYC 已披露）；T-07 税未实现 | `qa/impl-review-i6-poli-SUMMARY.md` §0 | I6 合入前 |
| D-12 | `feat/i3-wbnarrative`（f37f15b） | P1-1 `LlmTaskKind` 判别值序与 24 章相反；P1-2 `NarrativeRecord` 多 2 字段且 `locale: String`；P1-3 `ExternalInput` 与 R0 段 22 字段集不符；P1-4 重试不扣预算（可发出 3× 调用） | `qa/impl-review-i3-wbnarrative.md` §0 | I3/I4 合入前 |
| D-13 | `feat/i5-wbrender`（cdc9501） | P1-1 四季色偏 `SeasonTint::for_season` 与 10 §5.6 不一致；P1-2 bevy 写在 `wb_app/Cargo.toml` 未入根 `[workspace.dependencies]`/依赖授予表/`TOOLCHAIN_COMPLIANCE_REPORT`；P2 WGSL 未校验、`visible_chunks` 空图下溢 | `qa/impl-review-i5-wbrender-SUMMARY.md` | I5 合入前 |
| D-14 | `feat/i6-econ`（已合并 68ad7c2） | P1-1/P1-2 已修；余 open：T2/T3 完整版、领域整合 `custody`/Scheduler、`Market`/`RecipeDef` 命名未用共享 07 类型、年度税 `tick/40 % 10` 触发替代 `due()`、CPU 溢出钳制 | `qa/impl-review-i6-econ-SUMMARY.md`；`git log 814c5bf` | I6 后续 |
| D-15 | `feat/i6-eco`、`feat/i6-content`、`feat/i6-audio` | 无审校报告；生态原型提示 1024² 外推 full_pft ≈1.8–2.5 ms/tick 远超 `STG-7` 0.30 ms 峰值；content 仅 batch1 41 物种；audio 未审 | `synthesis/blueprint/prototype-results-ecosystem.md`（INBOX 2026-12-17T20:40）；`git log` 分支 | I6 审校 |

**另**：`wb_core` 无 `blake3` 实现（`qa/impl-review-i4-wbsave-SUMMARY.md`/I6 worldgen P2-11）；`wb_world::hash` 分支自带第三份 blake3 与第二份 `HashCadence`（D-1 根因）。

---

## §4 工作流 / 协作（`COLLAB_WORKFLOW.md` / `IMPLEMENTATION_PHASE_PLAN.md` vs D22/D29/D32）

### 4.1 一致性

| 项 | 文档现状 | D20–D32 现状 | 判定 |
|---|---|---|---|
| 双仓隔离 | `COLLAB_WORKFLOW.md:9-11` 表格正确（文档→`new-worldbox-blue`；实现→独立 repo），但**第 10 行/15 行仍写 game 推 `new-worldbox-blue` 的 `game` 分支 orphan**；§六（`:52-56`）已改为 `new-worldbox-game`；`IMPLEMENTATION_PHASE_PLAN.md:8` 同样写错 | CLAUDE.md §九 / D22（notes `2026-12-17-concurrency…:32`）：`new-worldbox-game` 独立私有仓；worktree 分支可由主进程推同名 `feat/*` 备份 | **不一致（E2-16，P1）**：过期表/推送命令须改；并补 worktree 分支可推远端说明 |
| worktree 命名 | `<task-id>` / `feat/<task-id>`；实际 `wt/i1-wbedit` 等与 CSV 不一致（11 个任务未入 CSV）；`fix-toolchain` 分支为 `fix/toolchain-docs`（非 `fix/fix-toolchain`） | D22：worktree 隔离、主进程合并/审校/推送/tag | **部分不一致（E2-04）**：CSV↔worktree 双向缺口；命名规则未写明 `fix/` 前缀差异；worktree 清理未规定（E2-25） |
| 审校→修复→合并→推送→tag | `COLLAB_WORKFLOW.md:20-23` 五步；`IMPLEMENTATION_PHASE_PLAN.md:12-13` 同 | 实际：合并 25+ 次，但**tag 只有 `impl-i0`**；`impl_tasks.csv` 未登记 reviewer/审校报告路径（如 `impl-review-*.md`）；无 `impl-i1…` 里程碑 tag | **不一致（E2-05）**：补 tag 与 CSV 字段 |
| 并发 | `COLLAB_WORKFLOW.md`：实现期每里程碑 ≤3（经 00 §6）；`草案/00…:316-322` 写"实现期 ≤3、调研 20–32"；`草案/16…:73,831` 以 00 §6 为准；`IMPLEMENTATION_PHASE_PLAN.md` 未写并发 | **D31：48；D32：上限 64、在飞常态 ≥48**（`workspace/state/directives.csv:44-45`）；CLAUDE.md D03 仍 32，AGENTS.md:49 仍 48 | **冲突（E2-16，P1）**：`00 §6.3` 为 C-27 唯一 owner 却与 D32 冲突；须主进程裁决并回写 00/16/AGENTS/CLAUDE |
| 双仓推送脚本/token | `COLLAB_WORKFLOW.md:13-15` 已用 `.secrets/gh_token.txt` | D22 一致（不落盘）；`push_game_github.sh` 已存在 | PASS（仅修仓库地址行） |
| 审校独立 | `COLLAB_WORKFLOW.md:35` | 18 份审校报告；缺审校 14 项（见 §0） | 部分（E2-25） |

### 4.2 需更新的过期内容（最小机械修）

1. `synthesis/blueprint/COLLAB_WORKFLOW.md:10,15`：改为 `new-worldbox-game` `main`，删 orphan/`game` 分支表述；§一补「worktree 分支可推同名远端备份（D22）」。
2. `synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md:8`：同步 `new-worldbox-game`；§一补 D31/D32 并发与 worktree 上限说明；里程碑表加「当前状态/对应 I 任务」列。
3. `草案/00-总纲要.md:316-322`、`草案/16-里程碑路线图.md:73,844`、`CLAUDE.md` D03、`AGENTS.md:49`：并发数字统一为 D32（上限 64/在飞 ≥48；平台实际为准），并注明 C-27 以主进程规则为准。
4. 文档标题/版本行补「2026-12-18 R2」与 `impl_tasks.csv` 对齐说明。

---

## §5 CI / 门禁覆盖

### 5.1 现状（`game/.github/workflows/ci.yml`）

已接入：`fmt --all --check`、`clippy --workspace --all-targets --locked -D warnings`、`test --workspace --locked`、`nextest`（非阻断，仅验证）、`deps`（依赖闭包白名单/保留名 `wb_script`/直接依赖/禁止边/unsafe 文本扫描）。CI 触发：push main + PR；无 Windows job、无 schedule。

| 14 §11 / 26 §9 阶段 | CI 现状 | 判定 |
|---|---|---|
| 1 fmt/clippy | 有（`ci.yml` fmt/clippy job） | PASS |
| 2 快测 `cargo test --workspace` | 有（`test` job，`--locked`） | PASS |
| 3 内容门 `wb_headless validate-content --content C0 --lint` | **无**（命令未实现；CI 无 job） | **未接入** |
| 4 确定性快集 `wb_headless replay --compare-threads 1,8` / `--compare-batch 1,2,5` / 双实例 | **无**（`replay` 子命令未实现；wb_save 有单测但 CI 不跑确定性金值） | **未接入** |
| 5 基准冒烟 `bench --profile small --json` + 字段校验 + `invariants` | **无**（`wb_headless bench` 存在，但 CI 无 job） | **未接入** |
| 6 生成金值 `gen --seed 3271 --size 1024 --threads 1,8` 对比 `gen_golden.json` | **无**（`gen` 子命令未实现；`docs/benchmarks/` 仅 `i6-baseline` 脏区） | **未接入** |
| 7 截图子集 `wb_app --screenshot-script` | **无**（wb_app 占位；无 `tests/screenshots/`） | **未接入** |
| 8 笔记/数字戳 `verify-notes` + 数字口径 | **无**（game 仓库无 `.agents/notes`/scripts） | **未接入** |
| 9/10 夜间与发布前（全矩阵/长跑/fault/chaos/migrate_all_samples/verify.ps1） | **无**（无 schedule workflow） | **未接入** |

- **DEV_STANDARDS/TESTING 对齐**：`game/docs/TESTING.md`（v1.1）§2 T0–T9 与 14 §1 层级、§4 种子（135/136/3271/7/42/256/777/1024/31337/65537…）、§5 确定性 L1、§6 基准、§7 CI 门禁（`:234-256`）大体对齐；`DEV_STANDARDS.md` §2.4 依赖授予表（serde/ron/blake3/bevy 0.20.1 等）已与 `TOOLCHAIN_DECISIONS` 对齐，但主仓 `Cargo.toml` 仍零第三方、`[workspace.dependencies]` 未建、bevy/wgpu 仅在 `i5-wbrender` 分支的 `wb_app/Cargo.toml`（E2-13/D-13）。
- **依赖策略门禁**：当前 main `ci.yml:135-136` 两个白名单为空字符串；`feat/i2-wbdata@47cdb63` 已更新 `normal_third_party`（含 arrayvec/bitflags/blake3/…/serde/ron）并通过本地演练，**合入后生效**；Bevy 相关（bevy/wgpu/winit/…）未授予、无 `bevy_view` 可选 job。
- **其他**：`cargo deny`/`audit`/`machete`、`gungraun` 夜间、proptest/insta、artifact upload 全部注释未启用；测试 job 的 `--locked` 在 main 零第三方下可行，i2 合入后需同步 `Cargo.lock`；`nextest-optional` 仅非阻断。
- 结论：CI 与 14/26 对齐度 ≈ **2/10 阶段**（仅 1–2 通过）；**bench 回归/内容校验/确定性快集/生成金值/截图/verify-notes/夜间长跑均未接入**（E2-17，P1）。

---

## §6 风险与优先级

### 6.1 最影响 I2–I6 推进的 10 件事（排序）

| # | 事项 | 风险/影响 | 严重度 |
|---:|---|---|---|
| 1 | **哈希/blake3/`HashCadence` 四处分裂**（D-1） | I1 hash、I2 data_hash、I4 存档/回放、I6 生成金值互相对不上；合并即产生双套金值 | **P0** E2-01 |
| 2 | **19 元素 2b 预算未重裁 + 18C/`HeatSources`/`PendingBridge` 未登记 + `ElemKind`/`ElemId` 未裁**（O-19-01/04/05/06） | `wb_save` 临时以 `elements` 承载 18B；I6 元素/天气/生态存档与 `world_hash` 无法定稿 | **P0** E2-02 |
| 3 | **16 §1.6 / `impl_tasks.csv` / tag 与实况脱节** | T-24 权威映射失效；R2 出口第 9 条不满足；看板无法调度 | P1 E2-03/04/05 |
| 4 | **M5（07 章劳动/建造/物流）整章无任务** | M5→M6→M9 主链断开；守恒/回执/ops 窗口无实现 | P1 E2-07 |
| 5 | **M2 气候/风/季节/火/水/演替（04）无任务** | M2 仅元素层；M3/M4 生态、天气基础无输入 | P1 E2-08 |
| 6 | **`wb_headless` 仅 toy、缺 9 个子命令与真实 `SimDriver`** | 14/26 的 CI 阶段 3–7、V0–V4 门、`bench` 验收均无法运行 | P1 E2-09/17 |
| 7 | **未审分支带 P1（i3-wbai / i6-life / i6-poli / i3-wbnarrative / i5-wbrender）** | 合入即带确定性/正确性/契约缺陷（继承越权、战争复活、derive_seed 分叉、判别值序、季染色偏） | P1 E2-13 |
| 8 | **wb_data 占位 schema 与内容规模**（5 schema + 41 物种/96 规则） | I3/I6 建在占位类型上；C1 40→≥120→300–500、C2 10k–20k 无路径 | P1 E2-14/20 |
| 9 | **美术/工具链与 V0b 无任务**（A1–A3、artgen/artqa/pack_atlas、`PowerOp`/dragon/场景） | V0 门不可关闭；PL-12 禁止内容广度前置缺失 | P1 E2-15 |
| 10 | **CI 门禁与工作流文档过期**（无 bench/内容/确定性/截图；00 §6 并发冲突；双仓地址错） | 退化无法拦截；协作规范自相矛盾 | P1 E2-16/17 |

### 6.2 对主进程的派发建议（下一批 12 项，含依赖顺序）

1. **`i1-hash-unify`（最高优先，主进程先裁 owner）**：把 blake3/`HashCadence`/`StateHash`/`world_hash` 收到 `wb_core::hash`（或明确 12 章 owner 模块）单源；删除 `wb_save`/`wb_world::hash` 重复实现；重录存档/生成金值；为 `feat/i1-wbhash`、`wt/i1-wbblake3` 出审校并清理。依赖：主进程 R0 v0.4/owner 裁决（E2-01）。
2. **`i2-wbdata-merge`**：审校并合入 `feat/i2-wbdata` 47cdb63（CI 白名单、ron 0.12.3、patch 次序、单次哈希）；同步 `wb_data` 升 v0.2 报告；随后派 **`i2-wbdata-cli`**（`--validate/--stats/--lint --coverage`，20 §14.3 门禁命令）。依赖：1（blake3 包装）。
3. **`i2-wbmod-review`**：对 `feat/i2-wbmod` 补独立审校并合入；依赖 2。
4. **`i3-ai-fix`**：`feat/i3-wbai` 切 `wb_core::rng::derive_seed`、OC profile 重录 bench（修 P1-1/P1-2）；审校通过合入。依赖 2。
5. **`i6-life-fix` / `i6-poli-fix` / `i3-wbnarrative-fix` / `i5-wbrender-fix`**：四路并行修审校 P1 后复审合入（life P1-1/2；poli 战争复活 + OC 复测；narrative 判别值/段21-22/重试预算；render 季节色偏 + bevy 入根依赖授予）。依赖 2；render 另依赖依赖白名单更新。
6. **`i0-verify-entry`**：`scripts/verify.*`、`docs/evidence/`、证据台账/数字戳脚本、LICENSE/`.gitattributes`、`.agents/notes`；闭合 M0 出口（E2-06）。
7. **`i3-m2-climate`**（新，04 章）：`ClimateGrid`/WIND/季节/`SPREAD_LUT`/水枯荣/演替/`Ledger` 13 列/`kill` 唯一入口；依赖 1/2/6。
8. **`i3-m5-custody-jobs`**（新，07 章）：custody/transfer/`Receipt`/ops 窗口/`Job`/`Reservation`/`BlueprintDef`/`Stockpile`/`RecipeDef`/载具/守恒校验器；依赖 2 + `wb_sim`。
9. **`i4-simdriver-replay`**（新）：真实 `SimDriver` + `wb_headless replay/longrun/fault/chaos/validate-content/eco-run/gen/map-preview` 子命令 + `migrate_all_samples` + 样例档库；依赖 1/2/4/7（至少 wb_sim+wb_save+wb_data）。
10. **`i6-wx-commit` + `i6-story-commit` + `i6-eco-review`**：把三处脏工作区/分支提交成独立 worktree 并派审校（weather/hazards/powers、history/chronicle/story、ecology wiring）；依赖 2/8。
11. **`i6-content-batch2` + `i6-art-pipeline`**：物种 batch2（→≥120）、规则模板展开至 10k/20k 基准；`tools/artgen|artqa|pack_atlas|check_art|fx_check` + palette/art.lock/Credits/AI 台账 + A1 首批资产；依赖 2/6。
12. **`i6-v0-slice`**：`v0_slice`/`first-minute`/`first-accident`/`first-year` 场景 RON + `PowerOp` 管线 + `powers.ron` + `dragon` 状态表 + `wb_app` 窗口/UI + 截图；依赖 5/6/7/9/11。

**测试/审校配套**：每项合入前保留独立审校子进程（现缺审校 14 项优先补：i1-wbedit、i1-wbhash、i1-wbblake3、i3-wbnet、i5-atlas、i6-audio、i6-content、i6-eco、i6-story、i6-timeline、i6-wx、i6-baseline、i6-perf-regress、i6-pipeline-roundtrip）；`i6-perf-regress` 作为常驻性能回归/基线任务，专门维护 BUD-GEN/2b/path/eco 的差距复测。

---

## §7 未覆盖 / 局限

- 未在实现侧运行 `cargo fmt/clippy/test/bench`（只读审校，未执行构建；数字均引自 `impl-review-*.md`、`game/docs/I*_REPORT.md`、`game-worktrees` 状态与提交记录）；未重读全部源码，只读关键文件、提交日志与报告。
- `game` 仓库在审校期间持续变动（`main d99793a→68ad7c2`；`feat/i2-wbdata` 新提交 47cdb63；worktree 31→32 个），本报告为 2026-12-17T12:48Z 快照；主进程合并新分支后 E2-03/04/05/13 需按新状态刷新。
- 18 §启动提示词首轮目标与 16 M0 的逐字对照、27 章决策台账与 game 实现记录的逐条对表未做全量交叉（抽检为主）。
- 未评估 d 组（内容/美术）与 C 组（性能/确定性）的章节账；E2-10/11/12 只列实现偏差，预算裁决归 C 组/R0 owner。

---

### 问题台账（E2-xx，可直接导入 `R2_ISSUES.csv`）

| id | group | chapter | severity | title | evidence | owner | fix | status | refs |
|---|---|---|---|---|---|---|---|---|---|
| E2-01 | E | multi | P0 | blake3/`HashCadence`/`StateHash` 四处分裂且均未统一到 12 章单一口径 | `game/crates/wb_save/src/blake3.rs:253`；`wb_save/src/world_hash.rs:133`；`git diff --stat main...feat/i1-wbhash`（wb_world/src/hash/{blake3,cadence,state,world}.rs）；`wt/i1-wbblake3`（wb_core/src/blake3.rs）；`feat/i2-wbdata:crates/wb_data/Cargo.toml:22` | 主进程/R0+12+wb_core | 裁 owner → 收 `wb_core::hash` 单源 → 删 wb_save/wb_world 重复 → 删 wb_data 直依赖 → 重录金值 | open | M-08-2；12 §8；T-24；R0-OPEN-11 |
| E2-02 | E | 19+12+13+21 | P0 | 元素层 2b 预算 9–10× 不达标与 18C/`HeatSources`/`PendingBridge`/`ElemKind-ElemId` 契约未裁，`wb_save` 临时以 elements 承载 18B | `草案/19…:190,1220,1226,1240`；`草案/21…:1289`；`docs/I4_WBSAVE_REPORT.md` §0.2（elements 临时承载）；`docs/I1_WBELEM_REPORT.md:128`；`qa/impl-review-i1-wbelem-SUMMARY.md` | 主进程+R0 v0.4/19/12/21 | 走 R0 v0.4 裁 2b 上限/预算与 18C/10 子区登记、命名；回写 12/13/19/21；重测 | open | O-19-01/04/05/06；O-21-01；GAP-P15；T-24 |
| E2-03 | E | 16 | P1 | 16 §1.6 T-24 权威映射表现状过期（六行均与 main/分支不符） | `草案/16-里程碑路线图.md:79-89`；`game` main 68ad7c2；`git branch --merged` 清单 | 16 | 按当前 main/分支/标签重写 §1.6 状态列并加「观测日期」；O-16-03 关闭 | open | T-24；O-16-03 |
| E2-04 | E | state | P1 | `impl_tasks.csv` 与 worktree/分支/主仓三方不一致：缺 11 个在飞任务、schema 漂移、状态陈旧、重复 ID | `workspace/state/impl_tasks.csv:1-33`；`game-worktrees/` 32 项；`git log --all` | 主进程/state owner | 重建统一列（id,milestone,title,worktree,branch,agent,status,commit,review,merged_at,tag,notes）；补缺失 11 项；状态词表固定；每合并回写 | open | T-24；D22；D29 |
| E2-05 | E | 16+game | P1 | game 仅 tag `impl-i0`；I1/I3/I4/I6 合并后无 `impl-i*` tag，16 §1.6 未回写 M/C/A/V 覆盖 | `git -C game tag -l`；`git log --oneline main` | 主进程 | 按合并节点补 tag（impl-i1/i3/i4/i6…）；16 §1.6 增「覆盖 M/C/A/V」列 | open | T-24；COLLAB_WORKFLOW §一 |
| E2-06 | E | 16+game | P1 | M0 出口未闭合：`verify`、证据台账/`docs/evidence/`、`wb_app` 窗口与 headless 哈希一致无实现且无任务 | `草案/16…:114-122`；`game` 无 `scripts/`/`tests/`/`demos/`/`.agents/notes`；`docs/I0_REPORT.md` 无 verify | 主进程/I0 | 派 `i0-verify-entry`；补 M0 差异登记（IMPLEMENTATION_PHASE_PLAN vs 16 M0） | open | M0；GAP-18；T-MILE-01/03 |
| E2-07 | E | 07/16 | P1 | M5（劳动/建造/物流）整章无 impl 任务 | `草案/07…`（owner 07）；`impl_tasks.csv` 无 custody/Job/Blueprint/Stockpile 任务 | 主进程/I3 | 派 `i3-m5-custody-jobs`（依赖 wb_sim+wb_data）；拆子任务 custody/Job/Blueprint/载具 | open | M5；C-14/C-23 |
| E2-08 | E | 04+03 | P1 | M2 气候/风/季节/火/水/演替无任务；M1 `WorldMap::edit`+`rehydro` 仅在未合入 `feat/i1-wbedit` | `impl_tasks.csv` 无 climate 任务；`feat/i1-wbedit` ad0a891（无 review/无 CSV） | 主进程/I3 | 派 `i3-m2-climate`；补审并合入 `i1-wbedit` | open | M1/M2；GAP-13 |
| E2-09 | E | 14+26+13 | P1 | `wb_headless` 仅 `scenario`/`bench`+ToyDriver；缺 `replay/longrun/fault/chaos/validate-content/eco-run/gen/map-preview` 子命令与真实 `SimDriver` | `game/crates/wb_headless/src/cli.rs:618-623`；`docs/I4_WBHEADLESS_REPORT.md` §0；`草案/14…:418-432,475`；`草案/26…:385-405` | I4 | 派 `i4-simdriver-replay`；按 14/26 锁定 CLI 名/参数/输出文件 | open | O-14-03；M-26-02；E2-17 |
| E2-10 | E | 03/I6 | P1 | `wb_world::gen` 2.3–3.0× BUD-GEN、临时峰值 31 B/格、粗格气候偏离、content_hash 非 blake3、无并行 8T | `game/docs/I6_WORLDGEN_REPORT.md:9,160-168,242`；`qa/impl-review-i6-worldgen-SUMMARY.md` | wb_world/I6 | 8T 并行+热点优化+对齐粗格公式+blake3 content_hash；重录 gen_golden；报告升 v0.4 | open | BUD-GEN；T-WG-03；DR-06 |
| E2-11 | E | 19/I1 | P1 | `wb_world::elem` 64k 4.50 ms/16k 1.15 ms/粗格 0.426 ms 超 0.25/0.50；运行时表未接 step；阈值振荡；Snow/Ash 冲突 | `docs/I1_WBELEM_REPORT.md:108,128`；`qa/impl-review-i1-wbelem-SUMMARY.md` | wb_world/I3 | 接运行时表/参数；给阈值加滞回；裁 Snow/Ash；按 E2-02 裁决调整上限/预算 | open | GAP-P15；M-19-14；O-19-01/07 |
| E2-12 | E | 09/I3 | P1 | `wb_path` 流场 9.32–10.26 ms 未达 ≤8 ms（1.5–1.7× 原型 6.08）；异质启发弱 Unknown 30%；`RegionIndex` MUST-09-09 未达；零分配未测 | `game/docs/I3_WBPATH_REPORT.md:39,152,190-195,207-212,224`；`qa/impl-review-i3-wbpath-SUMMARY.md` | wb_path/M13 | 流场优化（空 Blockers 快路径/4 叉堆/Dial）+异质启发改进+RegionIndex 分层或降标；补 `alloc_per_step` 计数 | open | O-1/3/4/5；MUST-09-09；GATE-08 |
| E2-13 | E | I3/I5/I6 | P1 | 5 个在飞分支带未修 P1：i3-wbai、i6-life、i6-poli、i3-wbnarrative、i5-wbrender | `qa/impl-review-i3-wbai-SUMMARY.md`；`-i6-life-SUMMARY.md`；`-i6-poli-SUMMARY.md`；`-i3-wbnarrative.md`；`-i5-wbrender-SUMMARY.md` | 各任务 owner | 按各 SUMMARY P1 逐条修并复审（见 §3 D-9…D-13） | open | impl-review-*；M-08-2/4/5 |
| E2-14 | E | 20/I2/I6 | P1 | 内容/数据管线缺口：`i6-content` 仅 batch1 41 物种/96+8 模板；`wb_data --validate/--stats` CLI 未实现；缺 batch2/3、C3 神话、41 神力数据；content/i6-eco/i6-audio 未审 | `git log feat/i6-content`；`草案/20…:1166-1170`；`草案/25…` | I2/I6 | 派 `i2-wbdata-cli`、`i6-content-batch2`；补审 i6-content/eco/audio；`tools` CLI 对齐 20 §14.3 | open | C1/C2；CN-01…12 |
| E2-15 | E | 25/16 | P1 | 美术工具链与 A1–A3 无 impl 任务（artgen/artqa/pack_atlas/check_art/fx_check/palette/Credits/AI 台账） | `草案/25…:1047-1145`；`game` 无 `tools/`/`assets/`；`wt/i5-atlas` 空 | 主进程/I6 | 派 `i6-art-pipeline`（+A1 首批资产）；纳入 `verify` 与 CI 截图门 | open | A1–A3；M-06；ART-T* |
| E2-16 | E | multi | P1 | 工作流文档过期/冲突：双仓地址错；00 §6.3 实现期≤3 与 D31/D32 冲突；CLAUDE/AGENTS/directives 并发数字不一致 | `COLLAB_WORKFLOW.md:10,15`；`IMPLEMENTATION_PHASE_PLAN.md:8`；`草案/00-总纲要.md:318-322`；`草案/16…:831`；`directives.csv:44-45`；`AGENTS.md:49` | 主进程/00+16 | 机械修 4 处（见 §4.2）；C-27 数字以 D32 为准并回写 | open | D22/D31/D32；C-27；MUST-16-04 |
| E2-17 | E | 14+26+ci | P1 | CI 仅 fmt/clippy/test/deps+nextest(非阻断)；缺内容门/确定性快集/生成金值/bench 回归/截图/verify-notes/夜间长跑与 fault/chaos/跨平台 | `game/.github/workflows/ci.yml`（jobs fmt/clippy/test/nextest-optional/deps）；`草案/14…:734-810`；`草案/26…:385-405` | 主进程/CI | 随 E2-09 落地逐阶段接入；加 schedule workflow；激活 GATE-03/05/06/15；补 `bevy_view` 可选 job | open | GATE-03/05/06/15；MUST-13-08 |
| E2-18 | E | 19–22/R0 | P1 | 阻塞 I6 的契约缺口未裁：O-19-01/05/06、O-21-01/02/03/05/07/13/15、O-20-13 等；EV-P36+ 未登记 | `草案/19…:1219-1243`；`草案/21…:1283-1302`；`qa/R2_REVIEW_PLAN.md:263-265`；`草案/26…`（`[EV-P 待分配]`） | 主进程/R0 owner | 逐条裁决并回写 R0 v0.4/01/02/12/13/21/26；分配 EV-P36+ 或改口径 | open | R0-OPEN-11；DIF-01…18 |
| E2-19 | E | 21–24 | P2 | 20/21/22/23 缺独立「接口契约」节（与 19 §8.4/24 §8/25 §11.1 不一致） | `草案/19…:866`；`草案/24…:818`；`草案/25…:1036`；20/21/22/23 标题 grep | 20/21/22/23 | R2 补「接口契约总表」指向 crate/模块/类型/02 登记簿 | open | 02 类型登记簿；C-07 |
| E2-20 | E | 20+02 | P2 | `i2-wbdata@47cdb63` 仍有 5 个占位 schema（GoodDef/BiomeDef/PowerDef/ElemReaction/SpeciesPrototype）与 `blake3` 直依赖 | `feat/i2-wbdata:docs/I2_WBDATA_REPORT.md:97-106,218-222` | I2/I6 | 各 owner 章 R2 定稿后替换；`wb_core` 包装就绪后移除直依赖 | open | P1-2/P1-4 后续；D-8 |
| E2-21 | E | 20/R0 | P2 | 占位与偏差登记须在 20 章/R0 可见：`wb_data` 内容定义字段与 07/08/20/21 篇最终稿不一致 | `feat/i2-wbdata:docs/I2_WBDATA_REPORT.md:102-106`；`草案/20…` §2/§4 | I2/20 | R2 在 20 §2 与 02 登记簿注明当前实现占位及替换计划 | open | DIF-01…18；GAP-04 |
| E2-22 | E | 19/I1 | P2 | `wb_world::elem` 余留 P2：运行时表未接 step、阈值滞回、Snow/Ash 冲突、bench 60 tick 内存口径 | `qa/impl-review-i1-wbelem-SUMMARY.md` 复验段（P2-3/4/10） | wb_world | 随 E2-11 一并修 | open | M-19-04/14 |
| E2-23 | E | 19/R0 | P2 | 12 章/R0 段表未列 `FieldBlockRec`/`PendingBridge`/`elem_backlog_cursor`/`coarse_backlog` 与 `HeatSources` 归属 | `草案/19…:1220`（O-19-05/06） | 12/R0 | R0 v0.4 登记并补 `world_hash` 覆盖面 | open | O-19-05/06；SAVE-18C/10 |
| E2-24 | E | I4 | P2 | `wb_headless` 余留 P2：`--batch/--dual` 缺、`FirstDivergence` 字段数、未注册断言 ID 不报错、`--ticks` 上限、`build.target` 等 | `qa/impl-review-i4-wbheadless-SUMMARY.md` P2 段 | I4 | 随 `i4-simdriver-replay` 对齐 14 §4.3/§4.4 | open | 14 §4.4；O-14-03 |
| E2-25 | E | multi | P2 | worktree 卫生：32 个 worktree，已合并未清理 14+、空/无提交若干、11 个脏区；缺清理/超时规则 | `game-worktrees/`；`git worktree list`；`COLLAB_WORKFLOW.md:23` | 主进程 | 合并后即 remove；WIP 设 24h 回收；审校对象锁定 commit | open | COLLAB_WORKFLOW §二；D29 |
| E2-26 | E | game | P2 | 许可/元数据未定稿：`license` TBD、无 LICENSE、缺 `.gitattributes`、`repository` 指向文档仓 | `game/Cargo.toml:24-29`；`ls game`；`qa/impl-review-fix-toolchain-SUMMARY.md` P2 | 主进程/I0 | 定许可证并落 LICENSE；补 `.gitattributes`；修 repository 字段 | open | DEV_STANDARDS §12；Q-TC-10 |
| E2-27 | E | 14+16+26 | P2 | `T-MILE-09`/`MUST-16-xx` 命名与 26/14 登记未收口；`ART-P*` 白名单待确认 | `草案/16…:824,871,877`；`草案/14…:45-76`；`草案/26…` | 14/16/25/26 | R2 收口登记/改名并跑脚本 | open | O-16-07/13；X-41 |
| E2-28 | E | 12/I4 | P2 | `wb_save` 复验 P3：NWRP_VERSION 仍 1 但头插 `hash_cadence`（旧录制不兼容）、`ReplaySim::state_hash_light` 回退全图、`max_tick_gap` 默认过大、`OnCommand` 命令密集时每命令全图 | `qa/impl-review-i4-wbsave-SUMMARY.md` 复验段 P3 | 12/wb_save | 升 NWRP 版本或注明预发布；随 D-1 上移 `HashCadence`；复核默认值 | open | M-08-2；DIF-05 |


---

## 修复清单（fix-r2-e，2026-12-18）

> 依据：`synthesis/qa/fix-r2-e-log.md`；状态口径 FIXED（本次文档/状态表改动）｜CLOSED（裁决/合并生效，核对一致）｜SKIPPED（实现仓/主进程或超范围，附原因）。统计：P0 2/2 CLOSED；P1 16 项 = FIXED 11 / CLOSED 4 / SKIPPED 1；P2 10 项 = FIXED 5 / CLOSED 1 / SKIPPED 4。

| 条目 | 级 | 状态 | 处理 / 落点 |
|---|---|---|---|
| E2-01 | P0 | CLOSED | M-14 裁决生效（blake3 单源 wb_core::blake3；纯类型 wb_api；实现 wb_world::hash；wb_save 只引用）；12 §8/§10.2、27 §3 M-14 行已对齐（12:4,468,503,506,518,519; 27:621; CH-12:102; CH-27:134） |
| E2-02 | P0 | CLOSED | 18C/HeatSources/PendingBridge/FieldBlockRec/chunks_state 由 M-13/R0 v0.3.2 闭合；2b 预算由 M-14 ④ + R-1 裁决（fix-r2-c 落文）；ElemKind/ElemId 命名在 19 §2.4 调和（O-19-04）（19:1223,1226,1227; CH-19:109; R0 v0.3.2 SAVE-18/10） |
| E2-03 | P1 | FIXED | 16 §1.6 重写为 2026-12-18T13:37Z 观测（game main 390dd67）：六行现状/在飞/缺口 + 覆盖列 + 观测标签 + 结论；O-16-03 关闭（16:87-102,881; CH-16:122） |
| E2-04 | P1 | FIXED | impl_tasks.csv 9 列规范表；补 11 个缺失任务行；刷新 i1-wbhash/i2-wbmod/i6-poli/i6-eco/i6-wx/i6-content 状态；总 38 行（workspace/state/impl_tasks.csv:1-39） |
| E2-05 | P1 | FIXED | 16 §1.6 增「覆盖 M/C/A/V」列 + 观测 tag 清单（impl-i0/…/impl-i6-story-v1）；里程碑汇总 tag impl-i1/i3/i4/i6 尚未打 → 主进程（16:91-102） |
| E2-06 | P1 | FIXED | IMPLEMENTATION_PHASE_PLAN §四 登记 i0-verify-entry + M0 出口差异；16 §1.6 注明 M0 缺口（实现待派发）（IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:92） |
| E2-07 | P1 | FIXED | §四 登记 i3-m5-custody-jobs；16 §1.6 I3 行标注 M5 无任务（待主进程派发）（IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:97） |
| E2-08 | P1 | FIXED | i1-wbedit 已合入（d422a0c，tag impl-i1-wbedit-v1）；§四 登记 i3-m2-climate；16 §1.6 标注（IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:96） |
| E2-09 | P1 | FIXED | §四 登记 i4-simdriver-replay；16 §1.6 标注 wb_headless 仅 scenario/bench+ToyDriver；feat/i6-realdriver 85b060b 在飞（IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:98） |
| E2-10 | P1 | CLOSED | R-2 裁决（BUD-GEN 1024² 1T≤550 ms / 8T≤250 ms、rehydro ≤250 ms；fix-r2-c 落 03/13）；content_hash 切 wb_core::blake3 入 i1-hash-unify（master-rulings-r2-perf.md R-2; IMPLEMENTATION_PHASE_PLAN.md:34-48） |
| E2-11 | P1 | CLOSED | R-1 裁决（ENV-02 1024² 8k–12k/tick；粗格 ~6k 或 ENV-04 0.25–0.30 ms；STG-2B 不变）+ M-14 ④；19 §15 #1 已更新；Snow/Ash 核对无冲突（19:1223,288,732-733） |
| E2-12 | P1 | CLOSED | R-5 裁决（PATH-01：ASTAR_SHORT_BUDGET 512、PATH_EXPANSIONS_PER_TICK=2048、PATH_SLICES_PER_TICK=32、FLOW 4096=1 片/tick；fix-r2-c 落 09/13）（master-rulings-r2-perf.md R-5） |
| E2-13 | P1 | CLOSED | 5 分支均修复：i3-wbai→merged a74f142；i6-life→e557e4f；i3-wbnarrative→ec15ce0；i5-wbrender→4122a55；i6-poli 复验通过（impl-review-i6-poli-fix.md）待合（game git; impl-review-i6-poli-fix.md） |
| E2-14 | P1 | FIXED | 审校已补（i6-eco/i6-audio/i6-story/i6-wx/i3-wbnet/i1-wbblake3/i1-wbedit）；i6-content/content-batch2 待审；§四 登记 i2-wbdata-cli 与 batch2 审校（IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:94,100） |
| E2-15 | P1 | FIXED | §四 登记 i6-art-pipeline；feat/i5-atlas 6661e8a 在飞（未审）；16 §1.6 标注美术工具链无任务（IMPLEMENTATION_PHASE_PLAN.md:34-48; 16:99） |
| E2-16 | P1 | FIXED | 并发口径统一 D34/D41（37 槽位/主进程自限 34）：00 §6.3+D-00-09+M-00-08+C-27、16 §1.5(4)+C-27+M-16-04+O-16-12、AGENTS.md:49、CLAUDE.md:16；双仓地址已由 M-13/R2I-0172 修复（00:318-319,599,624,642; 16:85,845,858,890; AGENTS.md:49; CLAUDE.md:16; CH-00:119; CH-16:122） |
| E2-17 | P1 | SKIPPED | 原因：game 仓 CI（仅 fmt/clippy/test/deps+nextest 非阻断 = 2/10）非文档子进程范围；已在 IMPLEMENTATION_PHASE_PLAN §四 登记「CI 阶段 3–10 接入」（IMPLEMENTATION_PHASE_PLAN.md:34-48） |
| E2-18 | P1 | FIXED | EV-P36–P87 已登记（evidence-ledger v1.3）；O-19-05/06 关闭（M-13/R0 v0.3.2）；O-19-01→R-1；O-19-04 文档侧调和；19 §15 #1/#4/#5/#11 更新；O-21-* 余项归 owner/R0 v0.4（19:1223,1226,1227,1233; evp-registration-log.md） |
| E2-19 | P2 | SKIPPED | 原因：20/21/22/23 缺独立「接口契约」节，各章已有散见接口节（21 §8、22 §8、23 §2/§5/§6）；补总表需章节结构级重构，超出精确小修范围，交各章 owner R2 收口（） |
| E2-20 | P2 | FIXED | 20 §2 新增「实现占位与替换计划」块：5 占位 schema + blake3 直依赖/常量占位 + CLI 缺（wb_data 已合入 5e37b6e）；替换待 i1-hash-unify/i2-wbdata-cli（20:108; CH-20:111） |
| E2-21 | P2 | FIXED | 同上（占位/偏差在 20 章可见）；02 登记簿补登待 02 owner（20:108; CH-20:111） |
| E2-22 | P2 | SKIPPED | 原因：实现侧残留（运行时表接 step、阈值滞回、bench 60 tick 内存口径）；预算随 E2-11/R-1，其余归 i1-wbelem 后续优化任务（） |
| E2-23 | P2 | CLOSED | M-13/R0 v0.3.2 已登记 ElemChunkRec/FieldBlockRec/BridgeRec + HeatSources→18C、elem_backlog_cursor/coarse_backlog；12/19 核对一致（12:340,360,519; R0 SAVE-18C/10; 19 §10.2） |
| E2-24 | P2 | SKIPPED | 原因：wb_headless 实现侧残留（--batch/--dual、FirstDivergence 字段数、未注册断言 ID、--ticks 上限、build.target）；随 E2-09 i4-simdriver-replay（） |
| E2-25 | P2 | FIXED | COLLAB_WORKFLOW §二 step 4 增「worktree 卫生（E2-25）」规则（合并即 remove+branch -d；WIP 24h 回收；审校锁定 commit）；实际清理归主进程（COLLAB_WORKFLOW.md:23） |
| E2-26 | P2 | SKIPPED | 原因：license 占位待主进程裁、LICENSE/.gitattributes 属 game 仓；repository 已改 new-worldbox-game（提交 390dd67）；已列入 i0-verify-entry（game/Cargo.toml:35; IMPLEMENTATION_PHASE_PLAN.md:34-48） |
| E2-27 | P2 | FIXED | 10 §10.2 美术阶段 M0–M6 → ART-P0…ART-P6（与 25 §9.4/16 A1–A3 对齐，X-26）；14/26 T-MILE-01…09 与 M-<NN>-xx 规范已核对一致（10:1062-1072; CH-10:135） |
| E2-28 | P2 | FIXED | 12 §10.2 新增「预发布说明」（NWRP_VERSION 仍 1 但头含 hash_cadence 5 B；正式冻结前升版本号/注记；state_hash_light 回退/max_tick_gap/OnCommand 归 i4-wbsave 复核）（12:602; CH-12:102） |
