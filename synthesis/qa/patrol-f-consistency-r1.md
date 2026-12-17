# F 线巡检第一轮：文档—契约—实现一致性（patrol-f-consistency-r1）

> 任务：常设「架构/健康度巡检」F 线（文档-契约-实现一致性）第一轮严格巡检（对应 U39/D39、U38/U40）。
> 性质：**只读巡检**；全程未修改任何既有文件、未 commit、未建 worktree、未读 `repos/`。
> 工作根：`E:/新worldbox项目调查/参考项目`（docs 仓，起始 HEAD `d16a622` + 约 117 个未提交的并发修复改动）；游戏仓 `E:/新worldbox项目调查/game`（只读）。
> 巡检时刻：2026-12-18（UTC+8 深夜批次）。**重要说明——巡检期间两个仓库都在被并发修复/合并子进程实时改动**：
> - `CONTRACTS-R0.md` 在巡检开始读到时为 v0.3.1（952 行），巡检中由 `apply-master-rulings-r2` 落盘为 **v0.3.2（955 行）**；本报告以最新落盘（v0.3.2）为准，v0.3.1→v0.3.2 的变化已复核。
> - 游戏仓 `main` 在巡检期间连续前进：`5e37b6e` → `7ccccd7`（i1-wbblake3）→ `4122a55`（i5-wbrender）→ `ec15ce0`（i3-wbnarrative）→ `5bc164b`（i6-audio）→ `a74f142`（i3-wbai）→ `4d45329`（i6-story）→ **`d422a0c`（i1-wbedit，巡检收尾时 HEAD）**；未合分支从 18 降到 **12**。本报告的实现侧核对以 `d422a0c` 为准，并标注“巡检中合并/修复中”以免重复计入。
> - `synthesis/ideas/I-07-world-seed-dsl/verdict.md`、`I-08-evolution-lab/verdict.md`、`I-09-arena-programming/verdict.md` 在巡检期间先后落盘（均日期 2026-12-17）；`synthesis/qa/master-rulings-m13-log.md`、`synthesis/blueprint/r0-v032-changes.md`、`fix-volumes-final-log.md`、`fix-themes-final-log.md`、`evp-registration-log.md` 等均为并发修复新增。
> 交付：本文件 + `synthesis/qa/patrol-f-consistency-r1-SUMMARY.md`。台账文件本轮**不创建**（按任务要求仅在报告中给建议表头与首行示例）。

---

## 〇、巡检结论速览

| 严重度 | 数量 | 说明 |
|---|---:|---|
| **P0** | **5** | 契约自相矛盾 1 条（GATE-03 哈希节奏字面）、`GAME_DEV_REQUIREMENTS` 当前实现基线/状态失真 2 条、阶段表与子区号写错 1 条、M-14 哈希单源契约与 main 现状冲突 1 条 |
| **P1** | **19** | 权威文档版本/日期滞后、I-07/I-08/I-09 回填缺失、R2 台账与修复日志不同步、状态 CSV 结构损坏、`verify_all` 自身规格过期、过期“当前状态”报告、主题/分册残留旧版引用等 |
| **P2** | **14** | EXTRA_INDEX 字数声明偏差、章节字数声明微漂移、断链 10 条、旧路径/旧名残留、编号口径小瑕疵、队列/任务状态滞后、巡检制度文件名与目录约定不统一等 |

**总体判断**：R0 契约本体（v0.3.2：74 行 SystemId、23 段 0–22、35 个 TYPE、14 个 CRATE 行、15 个 GATE、24 条 R0-DEC、16 条 R0-OPEN、69 条 freq.ron）与 `wb_core`/`wb_world`/`wb_sim`/`wb_save`/`wb_path`/`wb_data`/`wb_render` 的关键常量（16 B 热层、16 KiB ChunkHot、4096 B ElemChunk、768 B BlockPresence、4096 桶、2320/4000 µs 预算、GEN_VERSION=2、HashCadence Every(400)/StateHash@50、TOC 55 B、8 阶段枚举）**逐项对得上**；主要风险集中在三类：① 头部“权威摘要/状态”文档（`GAME_DEV_REQUIREMENTS`、`TOOLCHAIN_DECISIONS`、`SHARED_CONTEXT`、`PERF_BUDGET` 头）滞后于 12-18 晚的密集合并与裁决；② 契约与实现之间的“过渡期双口径”（哈希/ blake3 单源、R0 GATE-03 字面、18C/16B 占位）；③ 部分“当前状态”类 QA/ops 报告未标历史快照，且 `R2_ISSUES_REGISTRY`、`ideas.json`、`VERIFY_ALL_STATUS` 等状态文件回写滞后。

---

## 一、权威状态一致性

### 1.1 编号引用可解析性（机械扫描）

对 28 章（`00–27`，含改名后的 `19-元素与网格物理.md`、`20-内容数据大全-生物图鉴与交互规则.md`）、20 篇专题、7 分册逐文件扫描 `C-01/…`、`C-02/…`、`C-03/…`、`C-04/…` 形态的契约引用（共约 3344 个 token），与 `CONTRACTS-R0.md` v0.3.2 表体/正文行号比对：

- **28 章中不可解析 2 个 token**：
  - `从零开始的世界.../04-气候与生态.md:1194` 出现 `C-01/A-01/D-01`（误把裁决号写成 `C-01/A-01`，应写 `裁决 A-01 / D-01`）。
  - `从零开始的世界.../15-经验教训清单.md:270` 出现 `C-02/DR-05`（`DR-05` 是裁决号，不属 `C-02` 表前缀，应单写 `DR-05`）。
- **7 分册中不可解析 2 个 token**：`synthesis/volumes/02-world-grid-physics-climate.md` 的 `C-01/A-01`；`synthesis/volumes/07-engineering-pitfalls-project-matrix.md` 的 `C-03/P-08`（`P-08` 是路径/测试编号，非 C-03 表项）。
- 20 篇专题：不可解析 0。
- `R0-OPEN-09` 原列的四章“R2 必改”项已就地完成：`13-性能工程与基准.md` 已有唯一 `FD-01…FD-73`（73 条）、planning 0.80 = 0.30+0.50、时间轮 4096；`12-确定性存档与重放.md` 已引至 `SYS-0094`；但 `R0-OPEN-09` 行仍以“R2 必改”记录（状态未同步关闭，见 P2-07）。
- `19/20` 章改名（M-13 R2I-0158）已落盘为平铺文件；但 `synthesis/blueprint/R1_CHAPTER_BRIEFS.md:63-64,372` 与部分 `INBOX.md` 历史条目仍引用旧嵌套路径（旧嵌套空目录已被清理；R1 任务书属历史文档，按 P2-04 处理）。

### 1.2 表规模与裁决编号

| 项 | 权威文件现状 | 一致性判定 |
|---|---|---|
| `SystemId` 行数 | `CONTRACTS-R0.md:270` 称“总计 74 行（核心 73 + Mod 区间 1）”；实测表行 74 行（核心 73 + `SYS-8000`） | ✓ 与 `wb_core/src/sys.rs` 73 个常量、`ALL.len()==73` 一致 |
| `freq.ron` 条目 | R0 §2.3 草案 69 条 `FreqSpec`（62 系统 + 变体）；`wb_core/src/sys.rs` `DEFAULT_FREQ_SPECS.len()==69`、测试断言 62 系统 | ✓ |
| `TYPE`/`SAVE`/`CRATE`/`GATE` | TYPE 35 行、SAVE 24 行（0–22 + FOOTER）、CRATE 14 行（13 active + `wb_script` 保留）、GATE 15 行 | ✓ 与 R0 正文相符 |
| `R0-DEC` / `R0-OPEN` | 24 条（含 v0.3.2 `R0-DEC-24`）/ 16 条（含 15、16） | ✓ |
| 裁决编号 M-xx | `SHARED_CONTEXT.md` §9–§15 有 M-01…M-11 与 **M-14**；**缺 M-12、M-13 两节**（§14 为 M-11，§15 直接为 M-14）。`R0 v0.3.2`（行 847、901）与 `synthesis/qa/master-rulings-m13-log.md` 使用“M-13（R2 NEEDS-MASTER 批量裁决）”，但 `SHARED_CONTEXT` 无对应 §；**M-12 在整个 `synthesis/` 中未找到定义**（仅见 `M-12-xx` 等章内/表格误撞）。 | ✗ 编号链断档（P1-01） |
| M-13 同名冲突 | `R0:669,900,924`、`13-性能工程与基准.md:519` 写“M13 压测/M13 修订”（旧里程碑 M13 压测节点）；`R0:847/901`、`master-rulings-m13-log` 写“M-13”（主进程裁决）；`27-术语表`“口径说明”只说明 M-xx 两义（裁决/里程碑），未覆盖 M-13 碰撞 | ✗ 同名不同义风险（P2） |
| 版本头 | `CONTRACTS-R0.md:3` v0.3.2；`CONTRACTS-R0-SUMMARY.md:1,3` v0.3.2；`PERF_BUDGET.md:3` v1.2；`evidence-ledger.md:3` v1.3；`TOOLCHAIN_DECISIONS.md:3` v1.0（内容日期 12-18） | 主文件一致；引用处有滞后（见下） |
| 引用版本 | `evidence-ledger.md:3` 仍写“CONTRACTS-R0.md（v0.3.1，C-04…）”；`GAME_DEV_REQUIREMENTS.md:5` 权威顺序写 v0.3.1；`PERF_BUDGET.md:3` 写“预算数字的权威在 CONTRACTS-R0.md **v0.2** §C-04” | ✗ 版本引用滞后（P1-04、P1-05） |
| `SHARED_CONTEXT.md` | 第 3 行“最后更新：2026-12-17”，但 §10–§15 全是 2026-12-18 的 M-07…M-14；§15 ③ 仍写“R0 v0.3.2（apply-master-rulings-r2 在写）”（已落盘）；§4 开放问题 Q1–Q6 仍列“待裁决”（多数已被 D-03/D-04/I-03 等关闭）；§5 A-01 摘要仍是 10 字段旧措辞（`rsv→state`） | ✗ 权威单点过期（P1-01） |
| 专题数 | `CONTRACTS-R0.md:3`“适用：R1 全部 28 章与 **19 个专题**”，实际 `synthesis/themes/` 为 **20** 篇（themes.json=20） | ✗ 小口径错（P1-02） |
| `GAME_DEV_REQUIREMENTS` 内部章节引用 | 文件第 7 行“详见 **§6** NFR/ARCH”，实际 NFR/ARCH 为 **§8**（v2.0 扩展后） | ✗ 内部断引（P1-03） |

### 1.3 关键数字抽查（同一事实多处比对）

| 事实 | 文档口径 | 另一处/实现口径 | 判定 |
|---|---|---|---|
| SystemId 数 | 74 行（核心 73 + Mod 1；`R0:270`、`00-总纲要:133`、`02:452`） | `wb_core/src/sys.rs:238,831` 73 常量；旧 64 行只出现在 R0 v0.1 变更记录（历史） | ✓ 一致 |
| 存档段 | 0–22 共 23 段 + footer（`R0` §3.4，`SAVE-00..22` 24 行） | `wb_save/src/sections.rs` `SECTION_COUNT=23`；`container.rs:14` TOC 条 55 B | ✓ 一致 |
| 状态哈希节奏 | `SYS-0086`（`R0:254`）：`StateHash` 50 tick 轻量 / 全图 `world_hash` 默认 400 tick 或命令驱动；`TYPE-17`（`R0:546`）同；`C-03/NET-01`（`R0:497`）“周期 StateHash（每 50 tick）” | **`C-04/GATE-03`（`R0:748`）仍写“每 50 tick `world_hash`/`StateHash` 逐字节一致”**；`GATE-15`（`R0:760`）“双实例 loopback 每 50 tick 哈希一致”；实现 `wb_save/src/world_hash.rs:111-146` 默认 `Every(400)`、轻量 50 tick；`14 章:446`、`16 章:878` 自注“R0 v0.4 待回写 GATE-03 措辞” | ✗ **R0 内部自相矛盾**（P0-01，已知待 v0.4） |
| 热层/块字节 | `TerrainBase` 16 B/格、12 字段；`ChunkHot` 16 KiB（`R0` C-01 K-01/K-04/H-01..H-12） | `wb_world/src/chunk.rs:35-43` `CHUNK=32`、`CHUNK_HOT_BYTES=CHUNK_CELLS*16`，测试 `chunk.rs:763-766` 16*1024 | ✓ |
| 元素块 | `ElemChunk` 4 B/格 ×1024 = 4 KiB；`moved [u64;16]` 128 B 瞬态（`R0:113`） | `wb_world/src/elem.rs:76,486` `ELEM_CHUNK_BYTES=4096`、`size_of==4096` | ✓ |
| 生态暖层 | `EcoDynamic` 64×64、基础 2 B/格、可选 aux 1 B（`R0:112`） | `wb_world/src/eco.rs:26` `ECO_BLOCK=64` | ✓ |
| BlockPresence | T-02：768 B/chunk（6 层×1024 bit；1024² 768 KiB）（`R0:723`） | `wb_path/src/spatial.rs:29,58` `PRESENCE_WORDS=16`（128 B/层）× 6 层 `Layer`（Ground/Water/Bed/Air/Cave/Sky）= 768 B/chunk | ✓ |
| 预算阈值 | 1024² 常规 2.32 / 峰值 4.00 ms；规划峰值 0.80=4u 0.30+4p 0.50；PathQueue 1.0 峰值上限（`R0` §4.2/§4.3） | `wb_sim/src/budget.rs:53,64,527-531` `STAGE_BUDGET_1024_TOTAL_US=(2320,4000)`、`STAGE_BUDGET_1024_US[3].1==800`；`wb_path/src/astar.rs:27,33,39,45` 384/512/2048/64 | ✓ |
| 时间轮 | 4096 桶（`R0:430` `WHEEL-01`） | `wb_sim/src/timewheel.rs:35` `DEFAULT_WHEEL_BUCKETS=4096` | ✓ |
| `GEN_VERSION` | 8 章/03 章按 `GEN_VERSION` 入档；`r0-v032-changes.md` ① X-34 登记 `StageSeeds[16]=GEN_HISTORY` | `wb_world/src/gen/rng.rs:36` `GEN_VERSION=2`；测试 `gen/tests.rs:120`；**`StageSlot` 枚举仅 0–15（16–31 预留），无 `GEN_HISTORY` 槽** | 部分（实现未跟 v0.3.2，P1-15） |
| 预算/内容规模 | 物品 271（244+27）建筑 105 配方 87 科技 55 职业 52；T0 价表 24 商品；`items_buildings_tech.sample.ron` 71 条（`SHARED_CONTEXT.md:97`、`CONTENT_BUILDINGS_ITEMS_TECH-SUMMARY.md:7`） | `synthesis/blueprint/data/items_buildings_tech.sample.ron` grep `id:` 计 71 条 | ✓ |
| 物种首批 | M-01：C0=40；`GAME_DEV_REQUIREMENTS.md:433` “40 种（main 内容包为 41 物种）”；同文 `:570` “content/creatures/batch1 41 种” | `content/` 未在 main（`feat/i6-content` `0f4eb17` 未合）；41 与 60（batch2）为分支内容 | ✗ 表述易混（P2） |
| `art.lock` | 25 章/ART 规范只定义 `art.lock.json` 逐帧字段与路径；**未发现任何“art.lock 条目数/帧数”的固定声明**；artqa 原型实测 232 帧生成/4,060 帧合成规模（INBOX:1028） | 无对撞 | ✓（未发现数字冲突） |
| `evidence-ledger` 号段 | 行 3/行 18：“已分配 EV-P01…EV-P87；预留 EV-P88+”但行 18 首列写 `EV-P01 … EV-P99` | 实测 `evidence-ledger.md` 出现 `EV-P01..P88,P99` 共 89 个不同号；P88/P99 应只在“预留/号段上界”语境 | △ 表述含混（P2-06） |

### 1.4 状态回写遗漏（“已发生但未写入状态/索引”）

1. **20 专题 4 条 P1（TH-01…TH-04）**：实读当前文件已修复——`themes/01-worldgen-terrain.md:13,72` 已改 12 字段 `TerrainBase`（含 `resource`/`state[7:4]=stage`/`SPARE7`）；`themes/03-...:158,379` 已改 `ElemChunk kind+aux+temp_cx10` + 瞬态 `moved`；`themes/14-...:81,257-264` 已改 `StateHash@50 / world_hash@400`；`themes/19-...:18,82` 已改“模拟 LOD 由持久模拟状态分区决定”。`synthesis/qa/fix-themes-final-log.md` 记有逐条修法。**但 `themes-final-signoff-SUMMARY.md` 仍写“需小修 4 篇 / 残余 P1 = 4”**，读者若先读摘要会误以为未修（应加“已修/历史快照”标注）；另 `27` 章 / `themes` 中残留 `theme-20` 旧 EV-P 表述：`themes/20-engineering-pitfalls-community.md:136,548,720` 仍称 `PERF_BUDGET v1.0`、`evidence-ledger v1.1`、`EV-P01…P16`、`script-bench 尚未分配 EV-P 号（预留 EV-P25…P28）`，与 ledger v1.3（P25–P28 已分配、P36–P87 新增）冲突；`themes/09-economy-trade-production.md:294` 的 `Good` 枚举仍含 `Potion`、`Coin` 与 16 槽“不含 Potion”（M-07-1）矛盾。（P1-12、P1-13）
2. **7 分册残留 P1 8 条**：`fix-volumes-final-log.md` 记录“P1 8 条全部关闭”；抽查 `05:679` 已改 `StateHash@50/world_hash@400`、`04:566` 已为 `Price(pub i64)`、`06:272` 已 `SAVE-08 owner 06/22`、`06:194` 已补 INV-09 行。**但 `R2_ISSUES_REGISTRY.md` 主表仍把 `R2I-0076…R2I-0084` 列 OPEN**（见 `R2_ISSUES_REGISTRY.md:177` “未关闭 P0/P1 共 26 条”），且 `R2_ISSUES_REGISTRY.md:6`“未落盘输入：r2-group-a/b/c/d/e/f-*.md；themes-final-signoff*；triage-closure-verification*”与事实不符（`synthesis/qa/` 下 `r2-group-a-contracts.md`、`b-flow`、`c-perf`、`e-impl-readiness`、`f-links-index`、`themes-final-signoff.md`、`triage-closure-verification.md` 均已落盘，仅 `r2-group-d-*` 未见）。（P1-06）
3. **I-07 / I-08 / I-09 裁决回填缺失**（核心缺口）：
   - 三份 `verdict.md` 已落盘（I-07 采纳 B 分阶段 / B-P0 SeedShare v2；I-08 采纳 B 分阶段 / 观察台；I-09 驳回进 V1、延后/离线可选）。
   - `workspace/state/ideas.json:68-90` 仍将 I-07/I-08/I-09 标 `"status": "exploring"` 且注“尚无 verdict”，`reconciled_at` 停在 `2026-12-17T12:51:03Z`。
   - `synthesis/ideas/IDEAS_REGISTRY.md` 只有 I-01…I-03 三行且全写 `open`（无 I-04…I-09，未反映 adopted/deferred/rejected）。
   - **28 章正文对 I-07/I-08/I-09 的引用数为 0**（对比 I-01:17 文件、I-02:9、I-03:10、I-04:8、I-05:5、I-06:7 个章节有引用）；`27-术语表与决策记录索引.md` 的 T 回填只有 I-04/I-05/I-06（§1.3.7 T281–T292），无 I-07/I-08/I-09；专题/分册亦无。
   - `GAME_DEV_REQUIREMENTS.md:66,136,142` 已需求侧引用 I-07（UI-SCR-03 新世界创建参数）与 I-08（UI-SCR-10 生态观察台/演化实验室），但对应蓝图章（03/11/04/10/20/26）尚未登记 → 需求与蓝图之间“单向引用”。（P1-07）
   - **巡检收尾时的并发更新（2026-12-18，`apply-ideas-verdicts` 批次已落盘，需复检确认）**：`workspace/state/ideas.json` 已被更新为 `I-07/I-08: adopted_B_staged`、`I-09: adopted_partial_v2_gated`；28 章中 `03/04/20/21/24/27` 已出现 I-07/I-08/I-09 引用（I-07 3 文件、I-08 1、I-09 1）；`27-术语表与决策记录索引.md` 含 I-07/08/09 共 24 处；`synthesis/ideas/IDEAS_REGISTRY.md` 仍只有 I-01…I-03 三行（未补 I-04…I-09）。故 P1-07/P1-08 降级为“**修复中（部分落盘，待复检覆盖度与 IDEAS_REGISTRY/11 章等）**”。
4. **`GAME_DEV_REQUIREMENTS` 基线/状态列与 main 不同步**：第 23 行“当前实现基线：gate main HEAD `7ccccd7`……`wb_mod`/`wb_narrative`/`wb_net`/`wb_render`/`wb_app` 在 main 仅 I0 占位；`content/` 在 main 为空”，第 24 行“18 未合 main”；实测 main 已到 `d422a0c`（`7ccccd7` 之后依次合入 `i5-wbrender 4122a55`、`i3-wbnarrative ec15ce0`、`i6-audio 5bc164b`、`i3-wbai a74f142`、`i6-story 4d45329`、`i1-wbedit d422a0c`），未合分支 12 个；`wb_render` 12 模块 + `wb_app` 截图（`tests/screenshots/i5_wbrender.png`）已是 main 事实；`wb_render::audio` 已在 main（`5bc164b`）；`wb_sim::ai`/`wb_sim::story`/`wb_world::edit` 已合。`UI-SCR-07` 状态（`:108`）仍写“feat/i5-wbrender 仅有相机/裁剪/实例契约”，`§3`（`:52`）写“wb_render 12 模块+wb_app 截图”已实现——同一文件自相矛盾；`§4` 说 `wb_render::audio … 审校 P1×2 修复中` 但已合并。（P0-02）
5. **`TOOLCHAIN_DECISIONS.md` 仓库事实过期**：`:4` “`game`（main，10 crate）与 `fix-i0-contract` worktree（13 active＋1 保留名）均为零第三方依赖”，`:75` “main game 仍 stable、worktree 已钉 1.100.1”，`:318,324` “当前 game 仓库为零第三方依赖 / main 待合并”，`:489-490` D-01/D-02 行仍以“main 仅 10 crate（无 `wb_mod`/`wb_net`/`wb_narrative`）/ stable”为现行。实测 main `Cargo.toml` 13 个 active crate、`rust-toolchain.toml` 已 `channel = "1.100.1"`、`wb_data/Cargo.toml:22` 依赖 `blake3 = "=1.8.9"`（另 serde/ron）、根 `Cargo.toml [workspace.dependencies]` 有 `bevy = "=0.20.1"`（wb_app optional）。应刷新或加“历史快照（2026-12-17）”头。（P1-05）
6. **`impl_tasks.csv` / `tasks.csv` / `queue.md` 滞后**：`impl_tasks.csv` 已把 i5-wbrender、i3-wbnarrative、i3-wbai、i6-audio、i6-story(?) 等更新为 merged（`grep` 显示行 15/16/19/21/25 等），但 `i1-wbedit`（行 10）仍 `done_pending_review`（main `d422a0c` 已合并，巡检收尾时点，可能正在回写）；`workspace/state/tasks.csv` 中 `BP-R2` 仍 `in_progress`、`BP-R3/R4/R5` 仍 `queued`、`BIBLE` `pending`、`P2-probes` `in_progress`，未覆盖 R2 收口/I0–I6/巡检/U38–U40 事项；`queue.md:3-53` 仍是 2026-12-17“Wave-1 在飞（32）/队列 A 剩余目标（11）”的旧队列，只有尾部 60–70 行是 12-18 巡检/V0 待办（全为未勾选）。会误导新子进程读“当前队列”。（P2-08、P2-09）
7. **R2 台账 / VERIFY_ALL / game_merge_status 过期**：`synthesis/qa/R2_ISSUES_REGISTRY.md:3` 生成 2026-12-17 20:46 快照并附 M-13 增量（26 条未关 P0/P1），未反映 `fix-volumes-final`（8 条关闭）与 `fix-themes-final`（4 条关闭）；JSON `generated_at` 仍为 2026-12-17；`R2_ISSUES_REGISTRY-SUMMARY.md:4` 同为 26 条。`synthesis/qa/VERIFY_ALL_STATUS.md:3` 生成于 `2026-12-17T12:48:11.911Z`（28 检查），仍显示 `dir.ideas_verdicts FAIL（6/7，缺 I-07）`、`state.csv.directives rows=34`、`impl_tasks rows=32`；现状是 I-07/I-08/I-09 verdict 均已存在、`directives.csv` 40 行、`impl_tasks.csv` 27 行。`synthesis/ops/game_merge_status.md:3-12` 写 `main=e557e4f`、17 个未合、只有 1 个 tag；现状 `d422a0c`、12 个未合、6 个 tag。这些报告均无“历史快照”头，极易误导后续子进程。（P1-06、P1-09、P1-10）
8. **`workspace/state/directives.csv` 结构损坏 21 行**：表头 6 列（`id,date,source,summary,implementation,status`），D20–D40（行 22–53，共 21 行）只有 5 列（缺 `implementation`，末列直接是 `active`）；`verify_all.mjs` 已报 WARN（旧报告 rows=34 亦不符）。按 `D08`/状态表是主进程调度依据，解析器取 status 会错位。（P1-17）
9. **`verify_all.mjs` 自身规格过期两处**：`workspace/scripts/verify_all.mjs:565` 对 `impl_tasks.csv` 期望表头 `["id","milestone","title","agent","status","output","notes"]`（7 列），实际表头为 `id,milestone,title,agent,status,commit,merge_commit,evidence,notes`（9 列）——`missingCols=["output"]` 会直接判 **FAIL**（若重跑）；`STATE_CSV_SPECS` 的 directives 期望 6 列与损坏行对撞。应更新 spec 或修 CSV。（P1-16）

---

## 二、文档 ↔ 实现一致性抽样（24 点，游戏仓 `main@d422a0c` 只读核对）

> 说明：`docs/I*_REPORT.md` 是各任务当次提交的实施记录，天然带“历史实现报告”性质；本轮重点核对其宣称的**关键数字/类型/段号/测试数**是否仍能在 main 复现，以及**契约（R0 v0.3.2）声明**与 main 的差距。下表“判定”中 ✓=一致/可复现，△=部分/已知过渡，✗=冲突/缺失。

| # | 抽样点 | 文档/契约声明 | main 实现证据 | 判定 |
|---:|---|---|---|---|
| 1 | `SystemId` 数 | R0 `:270` 74 行（核心 73 + Mod 1） | `wb_core/src/sys.rs:238` `ALL: [Self; 73]`、`:831` 断言 73；`DEFAULT_FREQ_SPECS.len()==69`（`:962`）、62 系统（`:1010`） | ✓ |
| 2 | 8 阶段枚举 | R0 `C-02/STAGE-01..08` + `Publish` 子步（`R0:175-185`） | `wb_sim/src/phase.rs:49-66`：`Command=1 … Event=8`，`Publish` 在阶段 8 注释中 | ✓ |
| 3 | 热层 16 B/ChunkHot 16 KiB | R0 `C-01/K-01/K-04`、`INV-01/02` | `wb_world/src/chunk.rs:35-43,70,763-766`；`grid.rs:809` 1024² 热层 16 MiB | ✓ |
| 4 | 元素块 4096 B | R0 `C-01/W-02`、`INV-07` | `wb_world/src/elem.rs:76,486`；`elem/tests.rs:47,740` | ✓ |
| 5 | EcoDynamic 64×64 / 2 B 基础 | R0 `C-01/W-01`、`K-02` | `wb_world/src/eco.rs:26-37` | ✓ |
| 6 | BlockPresence 768 B/chunk | R0 `C-04/MEM-05` T-02（`R0:723`） | `wb_path/src/spatial.rs:29,58`（16×u64=128 B/层）×6 层 = 768 B；`wb_path/src/types.rs:92-105` 6 个 `Layer` | ✓ |
| 7 | 预算 2320/4000 µs、规划峰值 800 µs | R0 §4.2 `STG-SUM`/`STG-4`；PB §3.3 引用 | `wb_sim/src/budget.rs:53,64,527-531` | ✓ |
| 8 | 路径固定工作量（384/512/2048/64） | R0 `C-04/PATH-01`（`R0:687`） | `wb_path/src/astar.rs:27,33,39,45`（`ASTAR_BUDGET_SHORT_EXTEND_MAX` 768 注释待 v0.4，已自标） | ✓ |
| 9 | 时间轮 4096 桶 | R0 `C-02/WHEEL-01`（`R0:430`） | `wb_sim/src/timewheel.rs:35,143` | ✓ |
| 10 | `StateHash` 结构/大小 | R0 `C-03/TYPE-17` `{tick, world_hash:[u8;32], parts}` | `wb_api/src/command.rs:282,341`；`wb_api/tests/size_report.rs:43-45` 296 B（Tick 8 + 32 + PartsHash 8×32=256） | ✓ |
| 11 | `PartsHash` 8 部件 | D-03/TYPE-17 列出 terrain/roster/items/jobs/realms/weather/elements/events | `wb_save/src/world_hash.rs` 与 `I4_WBSAVE_REPORT.md:22`：8 字段一致；`elements` 临时映射 18B 暖层（自标临时） | △（已自标） |
| 12 | 存档段 0–22（23 段）+ TOC 55 B | R0 `C-03/SAVE-00..22` + footer（`R0:594-619`） | `wb_save/src/sections.rs` `SECTION_COUNT=23`、常量 0–22；`container.rs:14` 55 B/条 | ✓ |
| 13 | 哈希节奏（M-08-2） | `HashCadence` 默认 `Every(400)`；轻量 `StateHash` 50 tick；禁止每 50 tick 全图 | `wb_save/src/world_hash.rs:111-146` `DEFAULT_WORLD_HASH_INTERVAL=400`、`HashCadence::default()==Every(400)`、头部注 `STATE_HASH_INTERVAL=50`、禁 `Every(50)` 全图 | ✓（但 R0 GATE-03 字面相反，见 P0-01） |
| 14 | `GEN_VERSION=2` | `I6_WORLDGEN_REPORT.md` 变更摘要：1→2；`r0-v032-changes.md` 记 `StageSeeds[16]=GEN_HISTORY` | `wb_world/src/gen/rng.rs:36` `GEN_VERSION=2`、`gen/tests.rs:120`；**`StageSlot` 枚举 0–15、注释“16–31 预留”，无 `GEN_HISTORY` 槽** | △（v0.3.2 新增未实现） |
| 15 | 测试计数（`docs/I2_WBDATA_REPORT.md:11` 64+1 doctest） | 报告称 64 测试 | `crates/wb_data` `#[test]` 计 64 | ✓ |
| 16 | `wb_core::blake3` 官方向量 | `I1_WBBLAKE3_REPORT.md:50` 105 条（35 长度×3 模式） | `wb_core/src/blake3.rs:11,570` 同；`#[test]` 12、含 1 `#[ignore]` 基准（对照审校 P2-1 已修）；`wb_core/src/lib.rs:15` 写“35 组全过” | ✓ |
| 17 | blake3 单源（M-14 ①） | `SHARED_CONTEXT.md:170`：blake3 单源 = `wb_core::blake3`；`wb_world::hash`/`wb_save` 临时/自写哈希合并时统一改引 | main 同时存在三处：`wb_core/src/blake3.rs`（纯 Rust）、**`wb_save/src/blake3.rs`**（`world_hash.rs:50`、`container.rs:37` 用 `crate::blake3`）、**`wb_data/Cargo.toml:22` 外部 `blake3 = "=1.8.9"`**（`wb_data/src/hash.rs:15-16` 仍注“待 wb_core 提供统一 blake3 包装后再切换”，该注释在 7ccccd7 后已过期） | ✗ 过渡期三实现并存（P0-05） |
| 18 | 哈希实现单源（M-14 ②） | `wb_save` 只引用 `wb_world::hash`（或 `wb_api` 类型），不再自建 `HashCadence`/`StateHash` | main 无 `wb_world::hash` 模块（`i1-wbhash` 分支 `cbce11c` 未合）；`wb_save/src/world_hash.rs:133` 自建 `HashCadence`、`:349` `FirstDivergence`、自建 `world_hash/state_hash_light/compute_full_state_hash`；`wb_api` 只有 `StateHash`/`PartsHash`（无 `HashCadence`/`FirstDivergence`） | ✗ 冲突（P0-05，修复中：i1-wbhash 待合） |
| 19 | 18C/16B 子区（v0.3.1 T-03 / v0.3.2） | R0 `SAVE-18`（`R0:615`）18C `ElemChunkRec`/`FieldBlockRec`/`BridgeRec` + `HeatSources`；`SAVE-16` 16B `ecology_state`；`SAVE-10` 增 `elem_backlog_cursor`/`coarse_backlog` | `wb_save/src/terrain.rs:1,678` “18C 占位”；`sections.rs:81-94` 仅 `SUB_16A..16E`、`SUB_18A..18D`（无 ecology_state 常量）；`I4_WBSAVE_REPORT.md:116,131,139,202` 已诚实登记 18C 占位；`GAME_DEV_REQUIREMENTS.md:422` 却写 `[已实现-最小]（wb_save 有 elements 部件）` | △ 实现缺口（已登记）+ 文档误标（P0-03/P1-15） |
| 20 | crate 依赖方向 | R0 `C-03/CRATE-01..14` + §3.1 允许依赖图；`wb_data` 允许 `wb_core`、`wb_api` | 实测 `crates/*/Cargo.toml`：13 个成员（无 `wb_script`）；`wb_sim` 依赖 wb_core/wb_api/wb_world/wb_path/wb_data（符合 CRATE-09）；`wb_render` 仅 wb_core/wb_api（比允许更严）；`wb_save` wb_core/wb_api/wb_data/wb_world；`wb_data` 另有 `serde/ron/blake3`（TOOLCHAIN 授予表有 serde/ron/blake3，但 **R0 CRATE-03 “允许依赖（直接）”栏只列 wb_core/wb_api**，未纳入第三方授予，权威表与工具链授予表有口径缝） | △（P2 级口径缝；依赖方向本身 ✓） |
| 21 | 报告/截图存在性 | `GAME_DEV_REQUIREMENTS.md:52` “wb_render 12 模块 + wb_app Bevy 截图 `tests/screenshots/i5_wbrender.png`” | main `crates/wb_render/src` 12 模块 + lib + `audio/`（i6-audio 合后 13 模块）；截图文件存在；`docs/I5_WBRENDER_REPORT.md`、`I1_WBBLAKE3_REPORT.md`、`I3_WBNARRATIVE_REPORT.md`、`I6_AUDIO_REPORT.md` 均已在 main docs（25 份 md） | ✓（“12 模块”已变 13，小滞后） |
| 22 | `docs/BASELINE_METRICS.md` | 任务清单期望核对；`i6-baseline` 分支有该文件 | main docs 下无 `BASELINE_METRICS.md`（仅 worktree `i6-baseline/docs/`）；正文未发现断链引用 | △ 缺口登记（P2-13） |
| 23 | docs 报告数字与 `results/` | 各 `I*_REPORT` 引用 `crates/*/results/*` 原始日志 | 抽查 `wb_core/results/blake3_run1.txt`、`wb_data/results/run{1,2,3}.txt`、`wb_world/results/gen_{check,hash_p1,hash_p2,run1..3}.txt`、`wb_sim/results/{econ,life}_run{1..3}.txt`、`wb_save/results/run{1..3}.txt` 等均存在；`wb_data` 64 测试、`wb_sim` 226（含 life 48、econ 47）、`wb_render` 134、`wb_narrative` 89、`wb_headless` 80、`wb_save` 63、`wb_path` 64、`wb_world` 149、`wb_core` 148、`wb_api` 13、`wb_app` 7 | ✓（报告为当次快照，测试总数已随合并增长） |
| 24 | main `docs/ARCHITECTURE.md` / `README.md` | — | `ARCHITECTURE.md:3` “状态：I0（2026-12-17）”、`README.md:6` “当前处于 I0 脚手架阶段”、`:78` `wb_render … I0 占位（I5）`、`:87` “当前 13 个 active crate 零第三方依赖” | ✗ 与 main（已合 i5/i2/audio/ai/story/edit；wb_data 有第三方依赖）矛盾（P1-19） |

补充核验：`wb_sim` 依赖白名单未出现 `bevy_*`/`wb_net`/`wb_script`/`wb_mod`/`wb_narrative`（✓）；`wb_core` 仍 std-only（✓）；`wb_script` 未创建（✓，符合 I-01 B / `CRATE-06` 保留名）；`wb_mod`/`wb_net` 在 main 仍为 1 文件占位（✓，与 `GAME_DEV_REQUIREMENTS` 的 `[待合]/[缺口]` 大体相符）；`tests/screenshots/i5_wbrender.png` 存在（✓）。

---

## 三、文件结构与维护性

### 3.1 EXTRA_INDEX / 索引与实体（抽查 30 条 → 实查 50 条）

- `synthesis/themes/EXTRA_INDEX.md`：28 条全部指向存在的文件（28/28 命中）；`synthesis/themes/notes/implemented/architecture/` 下 20 篇 Note 全部在索引中（缺 0）。
- `synthesis/volumes/EXTRA_INDEX.md`：22 条全部命中（22/22）；14 篇分册 Note 全部在索引中。
- 抽查声明字数 vs 实测（CJK/字符）：`themes/EXTRA_INDEX.md` 中 34 个数字声明里 5 条偏差 >25%：`theme-20` Note（decl CJK 2,400 / 实际 3,537）、`theme-16` Note（5,900 / 3,147）、`theme-18` Note（4,300 / 3,151）、`15-combat-health-items-building.appendix.md`（decl 14,000 字符/4,600 中文；实际 26,001 字符/2,531 中文）。`volumes/EXTRA_INDEX.md` 中 12 条声明 2 条偏差 >25%：`vol-05-cpu-authoritative-gpu-visual` Note（8,300 字符 / 实际 12,809）、`vol-01-reference-architecture` Note（9,565 / 14,268）。（P2-01）
- 注意：20 篇专题主文与 7 分册主文本身不在 EXTRA_INDEX（其规则是“额外文档”追加式登记；主文由 themes.json/volumes.json/27 章索引覆盖），不作为缺陷。

### 3.2 断链

- 28 章正文相对 `.md` 链接 89 条，断链 0。
- `synthesis/{blueprint,themes,volumes,qa,ops,ideas}` 全量扫描得 10 条断链（剔除 `blueprint-audit-r*.md` 这类“审计报告内引用的章节文件名文本”误报）：
  - `synthesis/blueprint/r1-changes/CH-08.md:63 -> ../research/x.md`（占位 `x.md`）；
  - `synthesis/qa/fix-r2-0026-log.md:32 -> 27-术语表与决策记录索引.md`（相对路径应回退两级）；
  - `synthesis/qa/fix-r2-batch-log.md:53 -> ../research/current-architecture.md, ../industry.md, ../research/politics-research.md, ../simulation.md, ../research/settlement-chains.md, ../realms.md`（6 条，复制前作路径）；
  - `synthesis/qa/fix-r2-batch2-log.md:105 -> ../research/current-architecture.md`；
  - `synthesis/qa/R2_REVIEW_PLAN.md:144 -> *.md`（模式文本）。
- 与 `VERIFY_ALL_STATUS.md` 旧报告的 “checked=116 broken=7” 一致（verify_all 的 `docs.links_spotcheck` 只扫 310 文件中的 116 链接，覆盖面过窄，见 §6 建议）。（P2-03）

### 3.3 过期标题/旧名/旧路径

- 旧章名（如 `16-渲染动画`）、`R2/RE2` 字样在全仓正文 grep **0 命中**（仅 `fusion-notes` 历史中可忽略），通过。
- 19/20 章已被 `apply-master-rulings-r2`（M-13/R2I-0158）平铺改为 `19-元素与网格物理.md`、`20-内容数据大全-生物图鉴与交互规则.md`，旧嵌套空目录已清理；但 `synthesis/blueprint/R1_CHAPTER_BRIEFS.md:63-64,372` 仍写带 `/` 的旧名（`19-元素与网格物理(CA/气压/热/化学).md` 等），`synthesis/blueprint/INBOX.md:879,1023` 等多条历史条目亦引旧路径（INBOX 为追加式历史，可接受）。（P2-04）
- `synthesis/qa/R2_ISSUES_REGISTRY.md:6` 仍称 `r2-group-a/b/c/d/e/f-*.md；themes-final-signoff*；triage-closure-verification*`“未落盘”，而 `synthesis/qa/` 下除 `r2-group-d-*` 外均已落盘。（P1-06）
- `synthesis/blueprint/R1_CHAPTER_BRIEFS.md` 作为历史任务书整体保留，但建议在顶部加“历史文档（R1 派发时快照）”提示，避免新子进程按旧路径找文件。

### 3.4 字数声明 vs 实际（抽查 10 个）

| 文件 | 声明 | 实测 | 偏差 |
|---|---|---|---|
| `00-总纲要.md`（`27 章:10` 称“686 行 / 21,287 中文字”） | 686 行 / 21,287 CJK | 687 行 / 21,229 CJK | 1 行 / 0.3% |
| `27-术语表与决策记录索引.md`（`00:32` 称“1,571 行/56,395 字”） | 1,571 行 / 56,395 | 1,572 行 / 56,354 CJK | 1 行 / 0.07% |
| `26-Demo与逻辑验证用例集.md` | 532 行 / 13,095 CJK（0026 快照，后来已扩写） | 541 行 / 14,613 CJK | 快照漂移 +11% |
| `10-渲染与像素美术.md` | — | 1,229 行 / 27,269 CJK | — |
| `25-美术素材规格与像素动画管线.md` | INBOX 记“约 2.34 万中文字” | 1,186 行 / 24,306 CJK | 约 +3.9% |
| `themes/01…20` 主文 | 无统一声明（附录/Note 有） | 见 §3.1 声明偏差 5+2 处 | — |
| `volumes/01…07` 主文 | 无统一声明 | 01:1,207 行/214,143 字符；05:1,088 行/180,372 字符；06:1,183 行/171,685 字符 | — |
| `themes/EXTRA_INDEX` 28 条 | 逐条声明 | 5 条偏差 >25% | 见 §3.1 |
| `volumes/EXTRA_INDEX` 22 条 | 逐条声明 | 2 条偏差 >25% | 见 §3.1 |

结论：正文级“声明字数”仅 00/27/26 等少量有，且误差 ≤1%（属并发编辑快照漂移）；偏差集中在 EXTRA_INDEX 备注的旧字数。（P2-02）

### 3.5 过期/易误导“当前状态”类报告（需加“历史快照”头或重生成）

| 报告 | 现状问题 | 建议 |
|---|---|---|
| `synthesis/qa/VERIFY_ALL_STATUS.md`（+`verify_all_status.json`/`verify_all.log`） | 生成于 `2026-12-17T12:48:11Z`；28 项、21 PASS/1 FAIL/6 WARN；FAIL 项为 `dir.ideas_verdicts`（6/7 缺 I-07）现已有 I-07/I-08/I-09 verdict；`directives rows=34`、`impl_tasks rows=32` 已过时；且 `impl_tasks.csv` 表头已 9 列会让旧 spec 判 FAIL | 重跑 verify_all 覆盖，或在报告头加“历史快照（2026-12-17）——以最新 verify_all 运行结果为准” |
| `synthesis/ops/game_merge_status.md` | 写 `main=e557e4f`、17 未合、tag 仅 `impl-i0`；现状 `d422a0c`、12 未合、tag 6 个（`impl-i0`、`impl-i1-wbblake3-v1`、`impl-i2-wbdata-v1`、`impl-i3-wbnarrative-v1`、`impl-i5-wbrender-v1`、`impl-i6-audio-v1`） | 加“历史快照（2026-12-17 20:57）”头或刷新；并入 `merge-*-2026-12-17.md` 系列 |
| `synthesis/qa/themes-final-signoff-SUMMARY.md`/`.md` | 写“需小修 4 篇 / 残余 P1=4”，`fix-themes-final-log.md` 已修 | 加“已由 fix-themes-final 关闭”或“历史快照”头 |
| `synthesis/qa/volumes-final-signoff-SUMMARY.md` | 写“残留 P1 8 条”“严格口径暂缓冻结”，`fix-volumes-final-log.md` 已关闭 P1 8 | 加“已修复/最新见 volumes-freeze-readiness.md” |
| `synthesis/qa/R2_ISSUES_REGISTRY-SUMMARY.md` | 26 条未关闭 P0/P1（含已修的 volumes F-01…F-08 与 themes 4 条） | 按修复日志回写状态后重生成 |
| `synthesis/ops/merge-i6-econ-2026-12-17.md`、`merge-i6-life-…`、`merge-i2-wbdata-…` | 事件型报告（文件名带日期）相对可靠；可保持 | 建议统一加“快照（合并时点）”头 |
| `synthesis/ops/state-steward-log.md` | 2026-12-18 轮次记录；引用的“tasks.csv 40 行”等与现状（47 行）不同 | 加“本轮记录/历史”头 |

---

## 四、巡检制度自身检查（`synthesis/ops/ARCH_HEALTH_PATROL.md`）

1. **已有定义**：§1 定义 7 类（A–G）巡检类别表，F 行与本次任务一致（“R0 v0.3.x 契约 ↔ 分册 ↔ 28 章 ↔ game 实现；实现报告数字与代码/实测一致；状态文件与 git 事实一致；过期宣称/断链/锚点失效”）；§2 定义节奏（Quick 合并后/每波次、Standard 每 3–5 轮、Deep 里程碑前）；§3 定义闭环 5 步（检查→建议→派修复→复验→登记台账）与硬规则（P0=0、P1 全 FIXED/WONTFIX/DEFERRED；连续 5 轮无巡检违规）；§4 轮值 4 个角色（A/B 组、C/D 组、E/F/G 组、汇总）；§5 定义台账字段（id/date/patrol/category/severity/scope/finding/suggestion/owner/status/recheck）。
2. **缺口/不一致**：
   - 文件名：§3.5 与 §5 写 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`；`queue.md:64` 同；任务说明提到 `ARCH_HEALTH_LEDGER.md`——两种叫法并存，建议统一为 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`。
   - 台账文件与 `synthesis/ops/patrols/` 目录**均不存在**（本轮是 F 线首轮）；本轮任务把报告定在 `synthesis/qa/patrol-f-consistency-r1.md`，与制度 §2 的 `synthesis/ops/patrols/…` 路径不一致，建议制度里补一行“并行/专线报告可落 `synthesis/qa/patrol-<line>-<round>.md` 并在台账 patrol 列登记”。
   - 制度说“7 类（A–G）”与“轮值角色（A/B、C/D、E/F/G 三组）”是两套切分；任务所称“A–G 线”在制度中未按“线”命名，建议 §4 表把“组”和“线”对齐（如“F 线=文档-契约-实现一致性”）。
   - 制度 §3.6 硬规则依赖台账统计未关闭 P0/P1；台账缺位时无法执行，需在首轮后立即建台账。
   - **建议台账表头（不创建文件，供主进程建表）**：
     `| id | date | patrol | category | severity | scope | finding | suggestion | owner | status | recheck |`
     首行示例：`| ARCH-20261218-01 | 2026-12-18 | synthesis/qa/patrol-f-consistency-r1.md | F | P0 | synthesis/blueprint/CONTRACTS-R0.md:748 (C-04/GATE-03) vs :254/:546 | GATE-03 字面写“每 50 tick world_hash/StateHash”，与 SYS-0086/TYPE-17/M-08-2“StateHash@50、world_hash@400/命令驱动、禁止 50 tick 全图”矛盾 | v0.4 回写 GATE-03/GATE-15 措辞为 StateHash@50 + 低频 world_hash；14/16 章 O-14-11/O-16-14 关闭 | R0 owner / apply-master-rulings | OPEN | — |`
   - `queue.md:60-64` 常设巡检条目仍是未勾选 `[ ]`，无 agent id/轮次记录；`tasks.csv` 无巡检行；建议建台账时同步登记。
3. **F 线可自动化检查脚本建议（伪代码）**：
   - **契约引用检查**：扫描 28 章 + 20 专题 + 7 分册中 `〔R0:…〕` 与 `C-0[1-4]/…` token，在 `CONTRACTS-R0.md` 表行/正文 ID 集合中做存在性校验；本轮脚本 3344 token 仅 2–4 错，误报可过滤（排除 `C-0x/D-0x` 等串联）。输出 `token, file:line`。
   - **版本/口径检查**：正则抽取各权威头版本（`CONTRACTS-R0.md` `v0\.3\.\d`、ledger `v1\.\d`、PB `v1\.\d`、TOOLCHAIN v1.0）与引用处版本号，凡“被引版本 < 实际版本”报 WARN；`SHARED_CONTEXT` 的“最后更新”日期 < 文中最晚 `M-xx（2026-…）` 日期报 WARN。
   - **状态字段同步检查**：读 `git -C game rev-parse --short HEAD` 与 `impl_tasks.csv` 的 `merge_commit`；凡 `status==merged` 且 commit 不在 `git branch --merged main` 祖先 → FAIL；反之以“在飞/待合”列出且已在 main → WARN；`ideas.json` 的 `status` 与 `synthesis/ideas/I-*/verdict.md` 存在性互相校验（verdict 存在而 status==exploring → FAIL）；`GAME_DEV_REQUIREMENTS` 的 `HEAD \`xxxxxxx\`` 与真实 main HEAD 不同 → WARN。
   - **数字口径清单**（脚本化常量表）：SYS=74、freq=69、SAVE 段=23(0–22)、TOC 条=55、TerrainBase=16、ChunkHot=16 KiB、ElemChunk=4096、EcoDynamic=64/2 B、BlockPresence=768、WHEEL=4096、预算 2320/4000/800/1000 µs、GEN_VERSION=2、StateHash@50 / world_hash@400；对文档 grep 旧值（`96 B/chunk`、`1024 桶`、`planning 1.00`、`段 23–28`、`9 阶段`）出现即报；对 `game` 源码 grep 常量核对。
   - **回填覆盖检查**：`synthesis/ideas/I-*/verdict.md` 存在 → 统计 28 章 + 27 章 T 台账 + `GAME_DEV_REQUIREMENTS` 对 `I-0x` 的引用数，若新增 verdict 对应引用=0 → WARN（I-07/I-08/I-09 现状 0）。
   - **字数/索引检查**：解析 EXTRA_INDEX 每行 `约 N 字符（中文约 M 字）` 与实测 `length`/CJK 数，偏差 >25% 报 WARN；章节头部声明行数/中文字数与实测比对（阈值 5%/2%）。
   - **断链检查**：全仓 `.md` 相对链接解析（排除 `blueprint-audit-*` 等审计文本与占位符 `*.md`），当前 10 条断链可直接白名单或修。
   - **状态 CSV 检查**：按表头列数校验行数（`directives.csv` 21 行 5 列、`impl_tasks.csv` 表头 9 列），与 `verify_all.mjs` 的 `STATE_CSV_SPECS` 同源。

---

## 五、问题清单（P0 / P1 / P2）

> 编号 `ARCH-20261218-F-xx` 仅用于本报告；正式台账编号由主进程按 `ARCH-YYYYMMDD-nn` 分配。每条含：证据（文件:行）、影响、最小修法、建议归属。“修复中”标注表示本轮巡检时已有并发修复子进程或已知 R0 v0.4 待办，避免重复派工。

### P0（会误导实现 / 造成返工或契约冲突）—— 5 条

**P0-01 `CONTRACTS-R0.md:748` `C-04/GATE-03` 与同文件 `SYS-0086`/`TYPE-17`/M-08-2 自相矛盾**
- 证据：`synthesis/blueprint/CONTRACTS-R0.md:748` GATE-03 写“每 50 tick `world_hash`/`StateHash` 逐字节一致”；同文件 `:254` SYS-0086 写“禁止每 50 tick 全图 `world_hash`（实测 1024²≈23.2 ms…）”、`:546` TYPE-17 写“`StateHash` 轻量增量每 50 tick；全图 `world_hash` 低频（默认 400 tick 或命令驱动）”；`:760` GATE-15 “loopback 每 50 tick 哈希一致”未区分类型（与 `C-03/NET-01:497` 的“周期 StateHash”尚可对齐）；`14-测试与验证策略.md:446`、`16-里程碑路线图.md:878`（O-16-14）已注明“R0 v0.4 待回写 GATE-03 措辞”；实现 `wb_save/src/world_hash.rs:111-146` 已是 Every(400)。
- 影响：按最高权威 R0 字面实现的子进程会每 50 tick 做全图 blake3（23.2 ms/2048² 93.7 ms）→ 帧尖峰、返工。
- 最小修法：v0.4 把 GATE-03 改为“每 50 tick 轻量 `StateHash` 一致；`world_hash` 在 `HashCadence` 到期点（默认 400 tick/命令驱动/存档/检查点）一致”，GATE-15 同步限定为 `StateHash`；关闭 14/16 章 O-14-11/O-16-14。
- 归属：R0 契约 owner / `apply-master-rulings-r2`（标注：**修复中，v0.4 待回写**）。

**P0-02 `GAME_DEV_REQUIREMENTS.md:23-24` 的“当前实现基线”失真，且与同文 §3/§4/UI-SCR-07 自相矛盾**
- 证据：`:23` 写 “game `main` HEAD `7ccccd7`……`wb_mod`/`wb_narrative`/`wb_net`/`wb_render`/`wb_app` 在 main 仅 I0 占位；`content/` 在 main 为空”；`:24` “18 未合 main”；`:108` UI-SCR-07 写 “`feat/i5-wbrender` 仅有相机/裁剪/实例契约”；`:52` 却写“当前：wb_render 12 模块+wb_app Bevy 截图（`tests/screenshots/i5_wbrender.png`）”。实测 main `d422a0c`：`i5-wbrender`（4122a55，12 模块+screenshot）、`i3-wbnarrative`（ec15ce0）、`i6-audio`（5bc164b）、`i3-wbai`（a74f142）、`i6-story`（4d45329）、`i1-wbedit`（d422a0c）均已合；未合 12 个；`wb_core` BLAKE3 已合（7ccccd7）；`wb_data` 已合（5e37b6e）；`wb_sim::life/econ`、`wb_world::gen`、`wb_save`、`wb_headless`、`wb_path` 已在 main。
- 影响：D36/D37 要求每轮以该总账对照缺口派发；基线失真会把已合模块继续当“在飞/占位”或误判缺口，导致重复派工或 V0 切片排期错误。
- 最小修法：合并/状态子进程在每次 main 推进后回写 `:23-24` 的 HEAD 与已合/未合列表（或改为由 `impl_tasks.csv`+`git` 生成），并统一 §3/§4/UI-SCR 状态列；`:5` 权威顺序同步 `v0.3.2`。
- 归属：`game-dev-requirements` 子进程 / 主进程（标注：**并发修改中，需在下一合并后复检**）。

**P0-03 `GAME_DEV_REQUIREMENTS.md:422` F-22 把元素层子区写成 `18B` 且把占位误标 `[已实现-最小]`**
- 证据：`:422` “元素层 **18B** 部件/`ecology_state` 16B 子区归属（R0 T-03）……`[已实现-最小]`（wb_save 有 elements 部件）”。R0 `SAVE-18`（`:615`）与 v0.3.2 errata：元素层为 **18C**（`ElemChunkRec`/`FieldBlockRec`/`BridgeRec`+`HeatSources`）；18B 是暖层。`wb_save/src/terrain.rs:1,678`：18C 占位、解码跳过；`I4_WBSAVE_REPORT.md:131,139`：18C 缺席、`elements` 部件为临时映射 18B 暖层。
- 影响：需求总账的“已实现”是验收口径；按此会认为元素层已入档、可跳过实现，且子区号错误会带进实现/测试。
- 最小修法：子区号改 18C；状态改为 `[缺口]/[待实现]`（附注 `elements` 临时映射与 `I4_WBSAVE_REPORT` 的 18C 占位说明）；`ecology_state` 16B 同为待实现。
- 归属：`game-dev-requirements` 子进程 / i4-wbsave 后续任务。

**P0-04 `GAME_DEV_REQUIREMENTS.md:472` F-57 的“8 阶段”名称与个数错误**
- 证据：`:472` 写“8 阶段（**Command/2a 环境/2b 元素/Perceive/Plan/Adjust/Move/Cycle/Event**）+ `Publish` I/O 子步”。列出的是 9 个片段，且 `Perceive`/`Plan`/`Adjust` 不是契约枚举名。R0 `C-02/STAGE-01..08`（`:175-185`）与实现 `wb_sim/src/phase.rs:49-66` 均为：`Command, Environment（含 2a/2b 子步）, Perception, Planning, Adjudicate, Move, Cycle, Event`。
- 影响：F-57 是“8 阶段 tick + Publish”验收条目；名称错会让用例/实现按错枚举写，且与 `C-02/STAGE` 冲突。
- 最小修法：按 R0 枚举重写为“8 阶段：`Command→Environment(2a/2b)→Perception→Planning→Adjudicate→Move→Cycle→Event` + `Publish` I/O 子步”。
- 归属：`game-dev-requirements` 子进程。

**P0-05 M-14 哈希单源契约与 main 现状冲突（三份 BLAKE3 + wb_save 自建哈希子系统）**
- 证据：`SHARED_CONTEXT.md:170-171`（M-14）：① blake3 单源=`wb_core::blake3`（`i1-wbblake3 af70113` 已合 `7ccccd7`）；② 哈希纯类型单源=`wb_api`（`StateHash`/`PartsHash`/`HashCadence`/`FirstDivergence`），实现单源=`wb_world::hash`，`wb_save` 只引用 `wb_world::hash`（或 `wb_api` 类型），**不再自建同名 `HashCadence`/`StateHash`**。实测 main：`wb_world` **无 hash 模块**（`ls crates/wb_world/src` 无 hash；`i1-wbhash` 分支 `cbce11c` 处于 `review_conditional` 未合）；`wb_save/src/world_hash.rs:133` 自建 `HashCadence`、`:349` `FirstDivergence`、自建 `world_hash`/`state_hash_light`；`wb_save/src/blake3.rs` 仍被 `world_hash.rs:50`、`container.rs:37`、`replay.rs:37` 等引用；`wb_data/Cargo.toml:22` 依赖外部 `blake3 = "=1.8.9"`，且 `wb_data/src/hash.rs:15-16` 注“待 wb_core 提供统一 blake3 包装后再切换”（`wb_core::blake3` 已合入后该注释过期）。M-14 允许“过渡期允许存在但须标注待切换”，但 `wb_save::HashCadence` 与 `wb_api` 预期类型同名不同源、且 `wb_world::hash` 未合期间两套 `world_hash` 字节流并存（`impl-review-i1-wbhash` P1-3 已指出）。
- 影响：一旦 `i1-wbhash` 合入或 `wb_save` 接线，两套 HashCadence/StateHash/world_hash 都可能产生不同哈希/域标签；直接造成存档金值、回放、联机校验返工。
- 最小修法：主进程裁决并推进 `feat/i1-wbhash`（复核 P1×5 修复 `cbce11c`）合入 → `wb_save` 改用 `wb_world::hash` 与 `wb_api` 类型；`wb_data` 改用 `wb_core::blake3` 并删外部 `blake3` 依赖（或明确书面豁免并同步 R0/M-14 口径）；删除 `wb_save/src/blake3.rs`。
- 归属：i1-wbhash / i4-wbsave / i2-wbdata / 主进程裁决（标注：**修复中/待合并**）。

### P1（应尽快统一）—— 19 条

| 编号 | 证据（文件:行） | 影响 | 最小修法 | 建议归属 |
|---|---|---|---|---|
| P1-01 | `SHARED_CONTEXT.md:3` “最后更新 2026-12-17” 但 §10–§15 为 12-18；`:172` “R0 v0.3.2（…在写）”；无 M-12/M-13 节；`:37-44` 开放问题 Q1–Q6 仍待决；`:48` A-01 摘要含旧 `rsv→state` 10 字段措辞 | 子进程开工必读的“信息同步单点”过期，可能按旧开放问题/旧字段措辞实现 | 更新日期；补 M-12/M-13（或注明“仅在 R0 变更记录/`master-rulings-m13-log.md` 登记”）；§15 改“已落盘 v0.3.2”；§4 标“历史/看 INBOX”并给关闭引用；§5 改引 R0 `C-01` | 主进程 / state-steward |
| P1-02 | `CONTRACTS-R0.md:3` “R1 全部 28 章与 19 个专题”；实际 20 专题（`themes.json=20`，`synthesis/themes/01..20`） | 小口径错，易被 R2 审计抓 | 改“20 个专题” | R0 owner |
| P1-03 | `GAME_DEV_REQUIREMENTS.md:5` 权威顺序写 `CONTRACTS-R0.md v0.3.1`；`:7` “详见 §6 NFR/ARCH”而 NFR/ARCH 是 §8 | 权威版本与内部章节指向错 | 改 v0.3.2 与 §8 | game-dev-requirements |
| P1-04 | `PERF_BUDGET.md:3` 写“13 章仍是‘性能预算总表唯一来源’（C-16）”“预算数字的权威在 CONTRACTS-R0.md v0.2 §C-04”；与 R0 `:627` 三层分工（预算数字唯一权威=`C-04`；实测=`PB`/EV-P；13 章执行引用）冲突；`R2_ISSUES_REGISTRY.md` 的 R2I-0093 仍 OPEN | 与 R0 权威冲突；数字来源口径两套 | 按 R0 v0.3.2 三层分工改写头；版本号改 v0.3.2；关 R2I-0093 | PB owner / 13 章 / R2 |
| P1-05 | `TOOLCHAIN_DECISIONS.md:4,75,318,324,489-490` 以 “main 10 crate / main 仍 stable / 零第三方依赖 / worktree 待合并” 为当前事实；实测 main 13 crate、`rust-toolchain.toml` `1.100.1`、`wb_data` 依赖 serde/ron/blake3、根 `Cargo.toml` `bevy = "=0.20.1"`（wb_app optional） | 与 main 事实相反，影响工具链/依赖门禁判断 | 刷新“当前仓库事实”与 D-01/D-02/D-17 行；或加“历史快照（2026-12-17）”头 | TOOLCHAIN owner / fix-toolchain |
| P1-06 | `R2_ISSUES_REGISTRY.md:6` “未落盘输入：r2-group-a/b/c/d/e/f-*.md；themes-final-signoff*；triage-closure-verification*”与磁盘不符（a/b/c/e/f、signoff、closure 已存在）；`:15` 未关闭 P0/P1=26 仍含 `fix-volumes-final` 已关的 F-01…F-08 与 `fix-themes-final` 已关的 4 条；JSON `generated_at` 仍 2026-12-17 | 收口门槛误判，派修重复 | 按 `fix-volumes-final-log.md`/`fix-themes-final-log.md`/`master-rulings-m13-log.md` 回写状态，重生成 MD/JSON；删除“未落盘输入”过时项 | R2 台账维护 / state-steward |
| P1-07（**修复中：巡检收尾时 apply-ideas-verdicts 已落盘 03/04/20/21/24/27 的回填与 27 章 T 台账，IDEAS_REGISTRY 仍未补 I-04…I-09；需下轮复检覆盖 11/10/26 章与专题/分册**） | 巡检中段实况：`ideas.json` I-07/I-08/I-09 为 exploring（`verdict.md` 均已存在）；`IDEAS_REGISTRY.md` 仅 I-01…I-03 三行全 open；28 章对 I-07/I-08/I-09 引用 0；`27-术语表` T 台账只有 I-04/05/06；themes/volumes 0 引用；`GAME_DEV_REQUIREMENTS.md:66,136,142` 已在需求侧引 I-07/I-08。收尾时 ideas.json 与 03/04/20/21/24/27 已更新（见 §1.4 第 3 条） | 新裁决未被蓝图/目录吸收（“裁决→回填”断链），后续实现无法从章查到权威 | 出新批次“I-07/I-08/I-09 回填清单”：03/11/26/24 章引 I-07（SeedShare v2/WorldSeedDoc）；04/10/20/11/26 引 I-08（观察台 P0/实验档 P1）；23/05/26/27 标注 I-09 驳回；27 章加 T 条目；ideas.json/IDEAS_REGISTRY 更新 | apply-ideas-verdicts（下一批） |
| P1-08（**部分修复：ideas.json 收尾时已更新；IDEAS_REGISTRY.md 仍 3 行**） | 巡检中段：`workspace/state/ideas.json:68-90` I-07/I-08/I-09 exploring、`reconciled_at`=2026-12-17T12:51；`synthesis/ideas/IDEAS_REGISTRY.md` 只列 3 行、状态全 open；收尾时 ideas.json 已改 adopted_* | 状态文件与磁盘 verdict 不一致 | 仍应重写 IDEAS_REGISTRY（I-01…I-09 9 行+状态）；`verify_all` 的 `dir.ideas_verdicts` 改为结合 ideas.json 的 exploring 态 | state-steward / verify_all owner |
| P1-09 | `synthesis/qa/VERIFY_ALL_STATUS.md:3,46` 生成 2026-12-17T12:48Z，FAIL 缺 I-07 verdict（现 I-07/I-08/I-09 均有）；`directives rows=34`、`impl_tasks rows=32` 过时；无历史快照头 | 新子进程会以为门禁 FAIL / 行数现状 | 重跑 `verify_all` 覆盖或加“历史快照”头 | state-steward / verify_all owner |
| P1-10 | `synthesis/ops/game_merge_status.md:3-12` main=`e557e4f`、17 未合、tag 仅 `impl-i0`；现状 `d422a0c`、12 未合、6 tag | 合并盘点误判 | 刷新或加“历史快照（2026-12-17 20:57）”头（GAME_DEV_REQUIREMENTS:23 也提示以其为准，需改指向） | merge runner / state-steward |
| P1-11 | `synthesis/volumes/01-overview-reference-architecture.md:39` “`PERF_BUDGET.md` v1.1（EV-P01…P35，已并入 evidence-ledger v1.2 §7.2）”；`:1012` “evidence-ledger v1.2 / PERF_BUDGET v1.1”；现行 PB v1.2 / ledger v1.3（EV-P01…P87） | 分册首册引用旧版实测台账，与新章 EV-P 号段冲突 | 改 v1.2/v1.3 与 EV-P01…P87（保留 P88+ 预留说明） | fix-volumes-final 复核 / evidence-ledger-v13 |
| P1-12 | `synthesis/themes/20-engineering-pitfalls-community.md:136,548,720` 仍引 `PERF_BUDGET v1.0`、`evidence-ledger v1.1`、`EV-P01…P16`、`GAP-P01…P20`、“script-bench 尚未分配 EV-P 号（预留 EV-P25…P28）”、“render-demo 未出数” | 专题正文与 v1.3 台账（P17–P24、P25–P28、P36–P87 均已登记）矛盾 | 按 `evp-registration-log.md` 回填映射更新 | fix-themes-final 后续 / evidence-ledger owner |
| P1-13 | `synthesis/themes/09-economy-trade-production.md:294` `Good { … Cloth, Potion, Coin, Luxury, Seed }`（16 项含 Potion/Coin）vs `SHARED_CONTEXT.md:93` M-07-1 “16 核心商品不含 Potion；药水走 ext 槽”及 `08-文明经济与政权.md:269`（不含 Potion，含 Weapon） | 主题数据结构与 M-07-1 冻结口径冲突 | 按 M-07-1/08 章改 `Good` 枚举（Potion 移 ext，Weapon/Coin 口径对齐） | 专题 09 owner / R2 |
| P1-14 | `synthesis/volumes/06-data-save-modding-reverse-engineering.md:253` “`raw_len` 设全局上限（默认单段 256 MiB、**总 512 MiB `[设计]`，与快照上限一致**）”；R0 `C-03/NET-01:498` 明确按档 `max_snapshot_bytes` 2/8/32/64 MiB 且“**不再使用 512 MiB 总上限**” | 存档/快照上限口径冲突（两套） | 改为 2/8/32/64 MiB 对齐 R0 `NET-01`/`MEM-06` | 分册 06 owner / R2 |
| P1-15 | R0 v0.3.2（`r0-v032-changes.md`）新增：`StageSeeds[16]=GEN_HISTORY` 及两步派生式、18C 三子块 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec`+`HeatSources`、段 10 `elem_backlog_cursor`/`coarse_backlog`；v0.3.1 T-03 `16B ecology_state`。main：`wb_world/src/gen/rng.rs:78-108` `StageSlot` 仅 0–15（无 16）；`wb_save/src/terrain.rs:678` 18C 占位；`sections.rs` 无 `ecology_state` 子区常量、无 `elem_backlog_cursor` 编码；`I4_WBSAVE_REPORT.md:116,131,202` 自认占位 | 契约新增项无实现承接与任务登记，GAME_DEV F-22 却称已实现（见 P0-03） | 派 i6-worldgen/i4-wbsave 后续任务承接（`GEN_HISTORY` 槽、18C 三子块、16B `ecology_state`、段 10 游标），并在 GAME_DEV 状态列标 `[缺口]` | 主进程派发 / i6-worldgen / i4-wbsave |
| P1-16 | `workspace/scripts/verify_all.mjs:565` `impl_tasks.csv` 期望表头 7 列（含 `output`），实际表头 9 列（`id,milestone,title,agent,status,commit,merge_commit,evidence,notes`）→ `missingCols=["output"]` 判 **FAIL**；`dir.ideas_verdicts`（`:731-760`）对所有 `I-*` 目录要求 `verdict.md`，I-09 现已有；但若将来有合法 exploring 无 verdict 亦会 FAIL；`docs.links_spotcheck` 只查 116/310 文件；`dir.r2_deliverables` 列 9 个旧命名（`R2_ISSUES.csv`、`R2_ACCEPTANCE.md` 等）与现行 `R2_ISSUES_REGISTRY.{md,json}` 不一致 | 门禁自身误报/漏报（旧 spec 把正确状态判 FAIL） | 更新 `STATE_CSV_SPECS`（impl_tasks 9 列）；`dir.r2_deliverables` 改认 registry；`dir.ideas_verdicts` 结合 ideas.json 的 exploring 状态；扩大链接检查范围 | verify_all owner |
| P1-17 | `workspace/state/directives.csv` 表头 6 列；D20–D40（行 22–53，共 21 行）只有 5 列（缺 `implementation` 列，最后字段直接是 `active`）；`verify_all` 已 WARN | 状态表解析错位；D33–D40 的 implementation 丢失 | 给 21 行补 `implementation` 列（可填空或引用 `CLAUDE.md` §九）；重跑 CSV 检查 | state-steward |
| P1-18 | `CONTRACTS-R0.md:753-755` GATE-09/10/11 现状写“待激活（`wb_headless bench` 不存在；GAP-P18）”；`evidence-ledger.md:539,641` 与 `PERF_BUDGET.md:...` 同写“`wb_headless bench` 仍不存在”；main 已有 `wb_headless` CLI `bench`（`I4_WBHEADLESS_REPORT.md:10,22`，`ToyDriver` 骨架，真实 driver 未接，`d99793a` 已合） | 门禁状态表述与 main 事实不一致；“不存在” vs “骨架存在” | 改措辞为“`wb_headless bench` 骨架已合（ToyDriver 占位，非生产指标）；真实 driver/整机基线待产（EV-P88+）” | R0 owner / PB / ledger owner |
| P1-19 | `game/docs/ARCHITECTURE.md:3` “状态：I0（2026-12-17）”；`game/README.md:6` “当前处于 I0 脚手架（经 fix-i0-contract）阶段”、`:78` `wb_render … I0 占位（I5）`、`:87` “当前 13 个 active crate 零第三方依赖”；main 已有 wb_render/wb_app/wb_narrative/audio/ai/story/edit、wb_data 第三方依赖 | 实现仓入口文档过期，误导审校/新子进程 | 更新 README 状态段与 crate 表（按 `Cargo.toml`/`git log`），或注明“I0 快照，现状见 docs/I*_REPORT” | game docs owner / state-steward |

### P2（排期清理）—— 14 条

| 编号 | 证据 | 最小修法 | 建议归属 |
|---|---|---|---|
| P2-01 | `themes/EXTRA_INDEX.md` 5 条、`volumes/EXTRA_INDEX.md` 2 条声明字数/字符偏差 >25%（详见 §3.1） | 按实测重写这些行的字数（或标“约”+旧值） | themes/volumes owner |
| P2-02 | `00-总纲要.md`（实际 687 行/21,229 CJK vs `27:10` 称 686/21,287）；`27` 实际 1,572 行/56,354 CJK vs `00:32` 称 1,571/56,395；`26` 从 0026 快照 532 行/13,095 扩到 541/14,613 | 下次 R2 修订时刷新字数；或删除固定字数声明只留 audit 输出 | R2/27 章 owner |
| P2-03 | 10 条断链（见 §3.2） | 修相对路径或改纯文本（日志类） | qa/ops owner |
| P2-04 | `synthesis/blueprint/R1_CHAPTER_BRIEFS.md:63-64,372` 旧嵌套 19/20 路径；INBOX 历史同 | 加“历史任务书（路径已改平铺）”注并修 63-64/372 | R1 任务书 owner |
| P2-05 | 4 处不可解析 R0 token：`04-气候与生态.md:1194` `C-01/A-01`；`15-经验教训清单.md:270` `C-02/DR-05`；`volumes/02-world-grid-physics-climate.md` `C-01/A-01`；`volumes/07-engineering-pitfalls-project-matrix.md` `C-03/P-08` | 改为 `裁决 A-01` / `DR-05` / `测试 P-08` | 04/15/vol-02/vol-07 owner |
| P2-06 | `evidence-ledger.md:18` 号段首列 `EV-P01 … EV-P99`；`evidence-ledger.md:3` 引 R0 v0.3.1 | 首列改 `EV-P01 … EV-P87（预留 EV-P88+）`；引 R0 v0.3.2 | ledger owner |
| P2-07 | `CONTRACTS-R0.md:944` `R0-OPEN-09` 仍把“13 章 FD-01..63/planning 1.00/1024 桶、12 章 SYS-0001…008A、24 章行号失效”列为未办；13 章已 `FD-01…FD-73`、12 章含 `SYS-0094` | 标“已关闭（已核 13/12）”，24 章行号引用另核 | R0 owner |
| P2-08 | `workspace/state/queue.md:3-53` 旧 12-17 队列（Wave-1 在飞 32/队列 A 11 项）仍在文件头；`:60-64` 巡检项未勾无 agent/轮次 | 旧段折叠/移历史；巡检节登记本轮/后续 agent | state-steward |
| P2-09 | `workspace/state/tasks.csv`：`BP-R2 in_progress`、`BP-R3/R4/R5 queued`、`BIBLE pending`、`P2-probes in_progress`；缺 I0–I6/巡检/U38–U40/V0 任务行 | 同步状态或转历史（已完成项可合并） | state-steward |
| P2-10 | 物种口径：`GAME_DEV_REQUIREMENTS.md:433` “40 种（main 内容包为 41 物种）”、`:570` “batch1 41 种”；`SHARED_CONTEXT:84` M-01 C0=40；实际 `content/` 未在 main（`feat/i6-content` 0f4eb17 41 种，batch2 60 种未审） | 统一表述“C0 门槛 40；batch1 实产 41（超 1）；batch2 60 待审（未合 main）” | content owner / game-dev-requirements |
| P2-11 | 巡检制度约定：`ARCH_HEALTH_PATROL.md` §3.5/§5 写 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`，任务称 `ARCH_HEALTH_LEDGER.md`；`synthesis/ops/patrols/` 不存在；本轮报告在 `synthesis/qa/`；§4 用“组”而非“A–G 线” | 统一文件名/目录；§4 与任务线命名对齐；建 ledger | 主进程 / patrol owner |
| P2-12 | `synthesis/qa/fix-themes-final-log.md:3` 日期写“2026-12-17（21:00–21:20 +08:00）”，但其内容与依据引 R0 v0.3.1（2026-12-18）与 `master-rulings-m13-log`（12-18） | 日期改 2026-12-18（或注明 17 日夜班跨日） | fix-themes-final owner |
| P2-13 | `docs/BASELINE_METRICS.md` 只在 `game-worktrees/i6-baseline/docs/`，main docs 无；正文未见引用 | 合入 main 或确认不采用后清理引用/分支 | i6-baseline owner / 主进程 |
| P2-14 | 编号同名：“M-13”（主进程裁决批次）/“M13”（旧里程碑压测节点，见 `R0:669,900,924`、`13 章:519`）“M-12/M-13”（r2-group-c-perf 的测量行号）三义并存；`27-术语表` 口径说明只写了 M-xx 两义 | 在 27 章口径/术语注中约定 M-xx 裁决用连字符、里程碑/测量行用 Mxx；SHARED_CONTEXT 补 M-12/M-13 节（与 P1-01 联动） | 27 章 owner / 主进程 |

### Top 5 最需要马上统一的“事实源冲突”

1. **哈希节奏（GATE-03 字面 vs SYS-0086/TYPE-17/M-08-2）**：同属 R0 权威文件内部矛盾（`:748` vs `:254/:546`），实现已按 M-08-2 落地；需 v0.4 回写，否则任何读表行的人会实现“每 50 tick 全图 world_hash”。
2. **游戏实现基线（`GAME_DEV_REQUIREMENTS:23-24` 的 `7ccccd7`/占位/18 未合 vs 真实 main `d422a0c`/已合 6 个分支/12 未合）**：D36/D37 要求按此总账派发与对照 V0，失真会直接影响派工与验收。
3. **工具链/仓库事实（`TOOLCHAIN_DECISIONS:4,75,318,489` “main 10 crate / stable / 零第三方依赖” vs main 13 crate / `1.100.1` / wb_data serde+ron+blake3 / wb_app optional bevy）**：两处“当前仓库事实”互相打脸，且 R0 CRATE 表未把第三方授予纳入，会影响 `cargo tree` 门禁与依赖评审。
4. **哈希/BLAKE3 单源（M-14 ①② vs main 三份 BLAKE3 与 wb_save 自建 HashCadence/StateHash、`wb_world::hash` 未合）**：契约要求“合并时统一改引/删除重复实现”，但 i1-wbhash 未合并、wb_save 自建、wb_data 外部 crate；合并顺序与归属未决前，任何哈希/存档金值都会二次返工。
5. **18C/16B 子区与 v0.3.2 新勘误（R0 `SAVE-10/18` + `GEN_HISTORY` 槽 vs `wb_save` 18C 占位/无 `ecology_state`/gen 槽 0–15；且 `GAME_DEV_REQUIREMENTS` F-22 写 `18B` 并标 `[已实现-最小]`）**：文档既有错号又有超前契约，状态台账误标“已实现”，会让“占位”被当作完成通过验收。

---

## 六、下一轮 F 线复检清单与 `verify_all.mjs` 新增检查建议

### 6.1 下一轮 F 线复检清单（按优先级）

1. **复检 P0-01**：R0 是否升 v0.4 并改 GATE-03/GATE-15 字面（若未改，维持 P0）；14/16 章 O-14-11/O-16-14 是否关闭。
2. **复检 P0-02/P0-03/P0-04/P1-03**：核对 `GAME_DEV_REQUIREMENTS.md` 的 HEAD/已合/未合、F-22 的 18C 与状态、F-57 的 8 阶段名、`v0.3.2`/§8 引用（与 `game git rev-parse --short HEAD`、`git branch --no-merged main` 逐项比对）。
3. **复检 P0-05**：`feat/i1-wbhash` 是否合入；`wb_save/src/blake3.rs` 是否删除/切 `wb_core::blake3`；`wb_save::HashCadence/FirstDivergence` 是否迁 `wb_api`/`wb_world::hash`；`wb_data/Cargo.toml` 是否去 `blake3` crate。
4. **复检 P1-07/P1-08**：I-07/I-08/I-09 是否进 28 章/27 章 T 台账/themes/volumes；`ideas.json`、`IDEAS_REGISTRY.md` 是否更新为 adopted/rejected/deferred。
5. **复检 P1-06/P1-09/P1-10**：重生成 `R2_ISSUES_REGISTRY.{md,json}`（清零 fix-volumes-final/fix-themes-final 已修项）；重跑 `verify_all` 覆盖 `VERIFY_ALL_STATUS.md`；刷新 `game_merge_status.md`（或加历史快照头）。
6. **复检 P1-05/P1-04/P1-11/P1-12**：TOOLCHAIN_DECISIONS/PB 头/卷 01/主题 20 的版本与 EV-P 号段是否对齐（PB v1.2/ledger v1.3/R0 v0.3.2）。
7. **复检 P1-14/P1-15/P1-18**：卷 06 512 MiB 口径；R0 v0.3.2 各项是否进实现任务与 GAME_DEV 状态；GATE-09/10/11 与 wb_headless bench 状态措辞。
8. **复检 P1-16/P1-17**：`verify_all.mjs` spec 是否更新（impl_tasks 9 列/registry 交付物/ideas 探索态）；`directives.csv` 21 行是否补列可被正确解析。
9. **复检 P1-13/P1-01/P1-02/P1-19**：theme-09 `Good` 枚举、SHARED_CONTEXT 头/M-12/M-13/§4/§5、R0 头“20 个专题”、game README/ARCHITECTURE 状态。
10. **P2 清理**：EXTRA_INDEX 7 条字数、3 处章节字数、10 条断链、R1 任务书旧路径、4 处不可解析 token、R0-OPEN-09 关闭、queue/tasks 同步、`BASELINE_METRICS.md` 归属、M-13 命名消歧。
11. **制度落地复检**：`synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md` 是否创建并登记本轮 5 P0/19 P1/14 P2；`synthesis/ops/patrols/` 是否建立；Quick/Standard/Deep 各线是否按周期留有记录（§3.7 红线）。
12. **下一轮抽样扩面**：本轮实现侧抽查 24 点；下轮建议加抽 `wb_sim::econ`（tax/Price i64 与 TYPE-35）、`wb_sim::ai/story`（RELATION/MOOD/REPRO/FACT/NARRATIVE 系统边界）、`wb_narrative`（SAVE-21/22 字段）、`wb_render::audio`（音频预算/文件）、`wb_mod`/`wb_net` 分支报告；并对 `docs/I*_REPORT.md` 逐份核对测试数 vs main `#[test]` 计数（见 §6.2）。

### 6.2 建议纳入 `verify_all.mjs` 的新检查项（≥5，附伪代码/判据）

1. **`contracts.refs`（契约引用可解析性，FAIL 级）**
   ```
   tokens = scan("从零开始…/*.md", synthesis/themes/*.md, synthesis/volumes/*.md)
            .match(/C-0[1-4]\/[A-Z][A-Z0-9\-]*/)
   rows   = set(ids in CONTRACTS-R0.md table rows + pseudo ids)
   bad    = tokens where !rows.has(t) and !is_concat_artifact(t)  # 过滤 C-0x/D-0x 串联
   status = bad.length ? FAIL : PASS; 证据列出 file:line
   ```
   本轮基线：3344 token，4 处真实错（列出即可）。
2. **`contracts.version_sync`（权威版本/日期同步，WARN 级）**
   ```
   actual = {r0: v(R0 header), ledger: v(evidence-ledger), pb: v(PERF_BUDGET), tc: v1.0}
   refs   = grep in evidence-ledger/PB/GAME_DEV_REQUIREMENTS/volumes/themes for v0.3.x / v1.x
   warn if cited < actual; warn if SHARED_CONTEXT.最后更新 < max(M-xx date in SHARED_CONTEXT)
   ```
3. **`state.ideas_sync`（想法裁决与状态一致，FAIL 级）**
   ```
   for each synthesis/ideas/I-*: hasVerdict = exists(verdict.md)
   for each ideas.json entry: if hasVerdict && status=="exploring" → FAIL
                              if !hasVerdict && status!="exploring" → FAIL
   warn if IDEAS_REGISTRY 行数 < ideas.json 条数；warn if verdict 对应章节引用数为 0
   ```
   （当前：I-07/I-08/I-09 都会命中 FAIL/WARN——正好暴露 P1-07/P1-08。）
4. **`docs.extra_index_counts`（索引声明字数核对，WARN 级）**
   ```
   for line in EXTRA_INDEX: m = 约 N 字符（中文约 M 字）; actual = len(file), cjk(file)
   warn if |actual/N - 1| > 0.25 or |cjk/M - 1| > 0.25
   ```
   当前会报 5+2 条（P2-01）。
5. **`docs.links_full`（全量断链，WARN 级）**
   扩展现有 `docs.links_spotcheck`（仅 116/310 文件）到全部 `.md`（排除 `reports/`、`repos/`、`web_refs/`、`prototype/` 与审计误报文件）；解析 `](relative.md)` 与 `EXTRA_INDEX` 路径；当前应报 10 条。
6. **`state.csv_schema`（CSV 表头/列数校验更新，WARN/FAIL）**
   更新 `STATE_CSV_SPECS`：`impl_tasks.csv` 表头 `id,milestone,title,agent,status,commit,merge_commit,evidence,notes`（9 列）；逐行 `fields.length==header.length`；`directives.csv` 当前 21 行会 WARN（P1-17）；增加 `status ⊆ {done,merged,in_progress,queued,pending,review_conditional,done_pending_review}` 枚举校验。
7. **`game.impl_sync`（文档状态 ↔ git 事实，WARN 级）**
   ```
   head = git -C game rev-parse --short HEAD
   warn if GAME_DEV_REQUIREMENTS 的 HEAD token != (head 前缀)
   for impl_tasks rows status==merged: assert commit 是 main 祖先 (git merge-base --is-ancestor)
   warn if 分支在 "在飞/待合" 段但已在 main（如本轮 i5-wbrender/i3-wbnarrative/i6-audio）
   ```
8. **`docs.wordcount`（声明字数核对，WARN 级）**
   抽取章节/卷头 `N 行 / M 中文字` 与实测 `lines`/CJK 比较，偏差 >5%/2% 报 WARN（当前 00/27 有 1 行/0.3% 内偏差，26 为 +11% 快照漂移）。
9. **`patrol.ledger`（巡检台账与节奏，WARN/FAIL）**
   检查 `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md` 存在、表头 11 列齐、未关闭 P0/P1 数、`synthesis/qa/verify_all_status.json` 的 `generated_at` 在最近 N 天内；违反 §3.7 报 WARN。
10. **`docs.stale_reports`（过期“当前状态”报告提示，WARN 级）**
    对 `synthesis/qa/*STATUS*.md`、`synthesis/ops/game_merge_status.md` 等检查头 10 行是否含 `历史快照`/`生成时间`；生成时间早于对应被引文件 mtime 30 天或含已解 FAIL 时提示加历史头。

> 说明：`verify_all.mjs` 现为 28 项检查（`VERIFY_ALL_STATUS.md:11`），旧报告中 21 PASS/1 FAIL/6 WARN；`state.csv.directives`、`state.csv.impl_tasks`、`dir.ideas_verdicts`、`dir.r2_deliverables`、`docs.links_spotcheck` 等项目前状态已与旧报告不同，建议一并重跑刷新。

---

## 七、备注与局限

1. 本轮为严格只读，未跑 `cargo test/clippy`（避免写构建目录）；实现侧结论来自源码常量/测试断言静态核对 + 各 `I*_REPORT.md` + `git` 事实；测试计数为 `#[test]` 属性计数，非 `cargo test` 运行输出。
2. 巡检快照为 2026-12-18 深夜；重读窗口内 docs 与 game 均发生并发写入（`CONTRACTS-R0.md` v0.3.1→v0.3.2、game HEAD `5e37b6e`→`d422a0c`、I-07/08/09 verdict 落盘、`fix-themes-final` 修复落盘、`R2_ISSUES_REGISTRY` M-13 更新）；凡标“修复中”项可能在主进程处理时已变化，下一轮以文件最新内容复核为准。
3. 本轮未读 `repos/`、未读 `reports/` 大报告、未修改任何文件；产出仅本报告与 `patrol-f-consistency-r1-SUMMARY.md`。

> 完。F 线第一轮巡检（patrol-f-consistency-r1）——报告正文。


---

## 附：巡检收尾期间并发落盘事项（下轮复检优先确认）

- 巡检收尾时 `apply-ideas-verdicts` 批次已落盘：`workspace/state/ideas.json` 的 I-07/I-08/I-09 状态更新为 `adopted_B_staged` / `adopted_partial_v2_gated`；28 章 `03/04/20/21/24/27` 出现 I-07/I-08/I-09 引用（`27` 章 24 处）；`synthesis/ideas/IDEAS_REGISTRY.md` 仍只列 I-01…I-03（未补 I-04…I-09）→ P1-07/P1-08 由“未回填”更新为“部分修复/修复中”，下轮复检确认 11/10/26 章及专题/分册是否也已覆盖。
- 同时落盘/提交的还有 `R0 v0.3.2`、`master-rulings-m13-log.md`、`r0-v032-changes.md`、`fix-volumes-final-log.md`、`fix-themes-final-log.md`、`evidence-ledger v1.3`/`PERF_BUDGET v1.2`、`GAME_DEV_REQUIREMENTS` v2.0、`apply-ideas-verdicts-log.md` 及 `docs` 仓提交 `9513d96`。上述改动与本报告“修复中”标注一致，下一轮以最新盘上内容复核。
