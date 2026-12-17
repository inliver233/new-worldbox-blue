# 文档索引维护与文档树一致性报告（docs-index-maintenance）

> 执行时间：2026-12-17 19:26–19:31（本地，UTC 11:26–11:31）｜角色：文档维护子进程（只写索引/报告，不改章节稿、契约、分册正文、主状态 JSON）
> 工作根：`E:\新worldbox项目调查\参考项目`｜快照口径：EXTRA_INDEX 11:27Z、audit r2 11:26:50Z、blueprint 文档清单 11:30Z、prototype 结果 11:30Z。

## 0. 产出文件

| 文件 | 动作 | 说明 |
|---|---|---|
| `synthesis/volumes/EXTRA_INDEX.md` | 追加 4 行 | 补登 01–04 册主文；未触碰他人条目（追加前重读，去重后 append） |
| `synthesis/qa/blueprint-audit-r2.md` | 新建 | 审计 r2 快照（脚本默认输出重命名，时间戳 2026-12-17T11:26:50.650Z） |
| `synthesis/qa/blueprint-audit-r2.json` | 新建 | 同一次运行的 JSON |
| `synthesis/qa/blueprint-audit-r2-notes.md` | 新建 | 28 章完成/缺失清单、r1→r2 变化、top 10 问题、预期缺章 vs 真实问题 |
| `synthesis/qa/docs-index-maintenance.md` | 新建 | 本报告 |
| `synthesis/qa/blueprint-audit-r1.{md,json}` | **未动** | 已校验 sha256 与任务前一致（`19772fae…` / `7414f92d…`） |

---

## 1. EXTRA_INDEX 补登记（已完成）

- 落盘前核对：`synthesis/volumes/` 下共 22 份应登记文档（7 册主文 + 04 附录 + 14 篇 `notes/`），当时 `EXTRA_INDEX.md` 已有 18 条（05/06/07 主文、04 附录、14 篇 notes），**缺 01/02/03/04 主文 4 条**（与 `volumes-review-round1.md` VR-20 一致）。
- 本次追加 4 行（沿用头部规则 `- <相对路径> — 一句话内容 — 字数 — 第 NN 册`，使用「约 X 万中文字（Y 万字符）」的既有格式；字数统计口径：CJK `[\u4e00-\u9fff]` 与总字符数）：

| 文件 | 中文字（CJK） | 字符数 | 追加行字数栏 |
|---|---:|---:|---|
| `synthesis/volumes/01-overview-reference-architecture.md` | 31,347 | 130,170 | 约 3.13 万中文字（13.0 万字符） |
| `synthesis/volumes/02-world-grid-physics-climate.md` | 21,066 | 111,197 | 约 2.11 万中文字（11.1 万字符） |
| `synthesis/volumes/03-time-entities-ai-pathfinding.md` | 18,716 | 96,624 | 约 1.87 万中文字（9.7 万字符） |
| `synthesis/volumes/04-macro-civilization-economy-ecology-narrative.md` | 26,954 | 144,916 | 约 2.70 万中文字（14.5 万字符） |

- 补登后：`EXTRA_INDEX.md` 共 **22 条**（`^- ` 行），22/22 卷文档均有条目；ID 均为相对路径、无重复（脚本核对全部命中）。未新增 05–07 notes/附录（核对为已登记；`notes/` 14 篇齐全）。
- 说明：VR-20 的“作者/主进程代为追加”关单可由主进程在本报告基础上确认；未改 `volumes-review-round1.md`（非本任务授权路径）。

---

## 2. 蓝图审计快照 r2（已完成，详细分析见 `blueprint-audit-r2-notes.md`）

- 命令：`node workspace/scripts/audit_blueprint.mjs`（0.59 s；脚本默认写死输出 `blueprint-audit-r1.{md,json}`——执行前备份 r1 → 运行 → 将新输出改名 r2 → 还原 r1 并校验 sha256 一致）。
- 关键数字（r1 11:06Z → r2 11:26Z）：
  - 章节 28：存在 19→**26**，缺失 9→**2**（仅 26、27）；带 R1 头信息 15→**24**（01–17、19–25）；v0 形态 4→**2**（00、18）。
  - **errors 91→56（−35）；warnings 178→214（+36）**。
  - 无戳数字 2698→5473 处；锚点 905→1352（失效 22→22，同一批）；C/GAP 提及 102→151/174；禁用词 1→2；term_review 111→135；跨章引用 7（失效 2）→17（失效 1）；失效链接 27→29。
  - error 构成（r2）：预期缺章/未落盘 32 条（00 的 19 + 18 的 10 + 26/27 缺失 2 + 14 引用 26 章 1）；真实 24 条（`invalid_anchor` 22 条：03×3/07×1/08×9/11×4/15×5，全部 file_missing；`forbidden_term` 2 条：16:596 `相机决定 LOD`、18:20 `最多 3 个子进程`）。
- 附带发现：脚本 `r2.md` 内部标题仍为硬编码“blueprint-audit-r1”，未改生成物（保持快照原样），已在 notes 中标注。
- **不覆盖旧 r1**：r1 两个文件 sha256 与任务前一致。

---

## 3. 文档树一致性检查（只读，结果如下）

### 3.1 `synthesis/blueprint/` 文档是否进入索引类文件

- 现状：`synthesis/blueprint/` 下 **66 份顶层 `.md`**（11:30Z 快照）；**不存在 `synthesis/blueprint/INDEX*.md`**，也不存在仓库根 `README.md` 索引；索引类文件实际只有：
  1. `synthesis/blueprint/SHARED_CONTEXT.md` §2「证据地图」（第 23–30 行，仅列 `00-baseline-review.md`、`art-baseline-research.md`、`research-*.md`、`ext-research-*.md`、`prototype-results.md`、`review-rounds.md`、`iteration-log.md` 7 个模式/名字）；
  2. `synthesis/MASTER_OUTLINE.md`（只写专题/分册/总纲层，**未列任何 blueprint 文档**，全文仅出现 `research-content-creature-rules` 1 次）。
- 按 §2 现有 7 个模式判定，**未登记顶层文档 32 份**（其中 18 份主文档 + 14 份 `-SUMMARY.md`；`research-*.md`/`ext-research-*.md` 通配符已覆盖各自的主文档与 `-SUMMARY.md`，含 19:30Z 新落盘的 `ext-research-deterministic-testing-tooling-SUMMARY.md`）：

| 类别 | 未登记文档 | 建议登记位置 |
|---|---|---|
| 权威契约/裁决/修订 | `CONTRACTS-R0.md`、`CONTRACTS-R0-SUMMARY.md`、`DECISIONS-BASELINE.md`、`DECISIONS-BASELINE-SUMMARY.md`、`r0-v02-changes.md` | SHARED_CONTEXT §2 新增“契约与裁决”条目（置于证据地图首行）；MASTER_OUTLINE §五/§六 引用 |
| 数字/预算/证据台账 | `PERF_BUDGET.md`、`PERF_BUDGET-SUMMARY.md`、`evidence-ledger.md`、`evidence-ledger-SUMMARY.md` | SHARED_CONTEXT §2 明列（当前仅 SHARED_CONTEXT 正文散见，§2 无字面条目）；与 PERF/EV 的权威指针同列 |
| R1 施工材料 | `R1_CHAPTER_BRIEFS.md`、`R1_CHAPTER_BRIEFS-SUMMARY.md`、`CHANGES-R1.md`、`DEMO_VALIDATION_PLAN.md`、`DEMO_VALIDATION_PLAN-SUMMARY.md`、`IMPLEMENTATION_PHASE_PLAN.md`、`COLLAB_WORKFLOW.md` | SHARED_CONTEXT §2 新增“施工/流程”一行（R1 完成后 CHANGES-R1、R1_CHAPTER_BRIEFS 标归档） |
| 内容/美术/音频计划 | `ART_CONTENT_PIPELINE_PLAN.md`、`ART_CONTENT_PIPELINE_PLAN-SUMMARY.md`、`AUDIO_PLAN.md`、`AUDIO_PLAN-SUMMARY.md`、`CONTENT_BESTIARY_EXPANDED.md`、`CONTENT_BESTIARY_EXPANDED-SUMMARY.md`、`CONTENT_BUILDINGS_ITEMS_TECH.md`、`CONTENT_BUILDINGS_ITEMS_TECH-SUMMARY.md`、`CONTENT_WORLD_LORE.md`、`CONTENT_WORLD_LORE-SUMMARY.md` | SHARED_CONTEXT §2 新增“内容与美术输入（R1 章节输入）”条目；或建 `synthesis/blueprint/INDEX.md` 分组列出 |
| 协作入口 | `SHARED_CONTEXT.md`、`INBOX.md` | SHARED_CONTEXT §2 增“协作入口”一行（自指可接受） |
| 原型结果 | `prototype-results-save.md`（19:28Z 新增，save-bench 详细结果；`prototype-results.md` 末尾与 `-SUMMARY.md` 已引用） | 归入 `prototype-results*` 条目（§2 现有 `prototype-results.md` 改为 `prototype-results*.md`） |
| SUMMARY 未覆盖（3 份） | `00-baseline-review-SUMMARY.md`、`art-baseline-research-SUMMARY.md`、`prototype-results-SUMMARY.md` | 与对应主文档合并写“主文档 + `-SUMMARY.md`”或把 §2 模式改为 `*.md`/补 `*-SUMMARY.md` |
| 子目录（非 .md） | `synthesis/blueprint/data/`（4 个 `.ron` 样例：creatures/items_buildings_tech/lore/rules）、`synthesis/blueprint/r1-changes/`（CH-01…17、20、22–25 共 21 份）、`synthesis/blueprint/parts/r1-11/`（13 份）、`parts/r1-14/`（1 份） | SHARED_CONTEXT §2 加 `synthesis/blueprint/{data,r1-changes,parts}/` 一行说明 |
| 过期指针 | `review-rounds.md`（§2 第 28 行点名，但文件不存在；审校实际在 `synthesis/qa/*review*`：theme-review-round1/2、volumes-review-round1、r2-early-review、decisions-redteam-review 等） | 主进程更新 §2：删 `review-rounds.md`，改指 `synthesis/qa/` |

- 说明：本任务未修改 `SHARED_CONTEXT.md`（主进程维护）与 `MASTER_OUTLINE.md`；以上为建议登记位置，建议优先在 SHARED_CONTEXT §2 一次性补全（或新建 `synthesis/blueprint/INDEX.md` 作为全量清单，由主进程在下一轮维护）。

### 3.2 `CONTRACTS-R0-SUMMARY.md` 是否 v0.2 摘要

- **是**。第 1 行 `# R0 冻结契约摘要（CONTRACTS-R0 v0.2）`；列出 v0.2 四表规模、6 项关键改动（SystemId 补登、8 阶段+Publish、13 active+1 reserved、存档段 0–22、GAP-P17 常规 2.32/峰值 4.00 ms、R2 必改等）、主文件 `CONTRACTS-R0.md`（v0.2，2026-12-17）与 `r0-v02-changes.md` 互指。与 `r0-v02-changes.md` 第 23 项“CONTRACTS-R0-SUMMARY.md 重写为 v0.2 摘要”一致，无需修改。

### 3.3 `prototype-results.md` 与 `-SUMMARY.md` 章节覆盖

以 `ls prototype/` 实际目录（12 个）对照（11:30Z 快照；`prototype-results.md` 于 19:28Z 刚追加 save-bench 索引节）：

| prototype 目录 | `prototype-results.md` 章节 | `-SUMMARY.md` 节 | 备注 |
|---|---|---|---|
| sim-core | ✅ §sim-core（L7） | ✅ | EV-P01…P16 |
| script-bench | ✅ §script-bench（L80） | ✅ | EV-P25…P28 |
| content-schema | ✅ §content-schema（L173） | ✅ | EV-P29…P32 |
| render-demo | ✅ §render-demo（L230） | ✅ | EV-P17…P24 |
| pixelfx-demo | ✅ §pixelfx（L330） | ✅ | EV-P33…P35 |
| mini-sim-demo | ✅ §mini-sim-demo（L399） | ✅ | 不在任务示例列表但已覆盖 |
| save-bench | ✅ §save-bench（L468，19:28Z 追加索引节）+ 独立详表 `prototype-results-save.md`（19:28Z 新建） | ✅（19:28Z 已更新） | **SUMMARY 标题仍写“v2；含 6 节”，实际已有 7 节**（需改成 v3/7 节或删旧计数） |
| **path-bench** | ❌ **缺章节** | ❌ 缺 | `prototype/path-bench/results/run1-3.txt` 已落盘（19:25Z，含 8×8 CSR/A*/流场/PathQueue 等），结果等待写入 |
| **ai-bench** | ❌ 缺章节 | ❌ 缺 | 仅 `results/trial.txt`（在飞） |
| **economy-bench** | ❌ 缺章节 | ❌ 缺 | 仅 `src/`，无 results（在飞） |
| **weather-elem-bench** | ❌ 缺章节 | ❌ 缺 | 仅 `results/run1.txt`（在飞） |
| **worldgen-bench** | ❌ 缺章节 | ❌ 缺 | 仅 `Cargo.toml`+`src/`，无 results（在飞） |

- 结论：**已落盘原型 7 个全部有主文章节与 SUMMARY 摘要**；**缺章节 5 个**：`path-bench`、`ai-bench`、`economy-bench`、`weather-elem-bench`、`worldgen-bench`（其中 path-bench 结果文件已齐、缺口最近）。
- 另：`prototype-results.md` 中的章节顺序为 sim-core → script-bench → content-schema → render-demo → pixelfx → mini-sim-demo → save-bench，与 `-SUMMARY.md` 的 sim-core → mini-sim-demo → script-bench → … 顺序不一致（非错误，建议后续统一）。

### 3.4 `synthesis/volumes/` 每册 NOTES / EXTRA_INDEX 条目

以 `ls synthesis/volumes/`（+ `notes/` 递归）为准，共 22 份文档；本次补登后 **全部 22/22 已在 `EXTRA_INDEX.md` 有且仅有 1 条**：

| 册 | 主文 | 附录 | `notes/`（每册 2 篇，全部已登记） | EXTRA_INDEX 条数 |
|---|---|---|---|---:|
| 01 | ✅ `01-overview-reference-architecture.md`（本次补登） | — | 2/2 | 3 |
| 02 | ✅ `02-world-grid-physics-climate.md`（本次补登） | — | 2/2 | 3 |
| 03 | ✅ `03-time-entities-ai-pathfinding.md`（本次补登） | — | 2/2 | 3 |
| 04 | ✅ `04-macro-civilization-economy-ecology-narrative.md`（本次补登） | ✅ `04-….appendix.md`（既有） | 2/2 | 4 |
| 05 | ✅ 既有 | — | 2/2 | 3 |
| 06 | ✅ 既有 | — | 2/2 | 3 |
| 07 | ✅ 既有 | — | 2/2 | 3 |
| **合计** | 7/7 | 1/1 | 14/14 | **22** |

- 无新增/缺失的 notes 或附录（`synthesis/volumes/notes/` 共 14 篇，均为 `implemented/architecture/2026-12-17-vol-0N-*.md`）。

---

## 4. 未做什么 / 需主进程决定的事项

1. **未改 `SHARED_CONTEXT.md` §2 与 `MASTER_OUTLINE.md`**（主进程维护）：建议主进程按 §3.1 表把 18 份主文档（含 CONTRACTS-R0、PERF_BUDGET、evidence-ledger、CONTENT_*/AUDIO/ART 计划、R1 施工材料等）写入 §2，或新建 `synthesis/blueprint/INDEX.md` 全量索引；并删去 §2 中不存在的 `review-rounds.md` 指针（改指 `synthesis/qa/`）。
2. **未改草案章节/契约/分册正文**（任务硬约束）。真实审计问题交 owner/R2：
   - **19/20 章嵌套目录（Windows 路径问题）**：`workspace/state/blueprint.json.planned_new_chapters` 中 19、20 章名含 `/`，实际落成 `19-元素与网格物理(CA/气压/热/化学).md` → 顶层目录 `19-元素与网格物理(CA/` 与 `20-内容数据大全-生物图鉴与交互规则(数百种生物/`，审计 `unauthorized_files` 报 2 项（虽能按嵌套路径读到内容：19 18,017 字 / 20 20,356 字）。建议：改名去 `/`（如 `19-元素与网格物理(CA、气压、热、化学).md`、`20-内容数据大全-生物图鉴与交互规则.md`），同步 `blueprint.json`、R1 任务书及跨章引用链接。
   - **invalid_anchor 22 条**（03:3、07:1、08:9、11:4、15:5；全部 `file_missing`，3 条含 `...` 省略如 `Scripts/.../KingdomStateVm.cs`）：需 owner 回填真实相对路径/行号；03 章若在飞可随收尾修复。
   - **forbidden_term 2 条**：16:596 `相机决定 LOD`（owner 改）；18:20 `最多 3 个子进程`（18 章波次 4 重写时修）。
   - **broken_link 29 条**：08（14 条）/12（13 条）的 `../research/*.md`、`../industry.md`、`../simulation.md`、`../realms.md` 等模板残留链接；21（2 条）指向不存在的 `21-天气灾害与神话神力.fusion-notes.md`。建议统一改锚点为 `synthesis/...` 真实路径或删链接。
   - **warning 批量项**：无戳数字 5473 处（25/10/20/13/21 章最多）、term_review 135 条、not_found_mention 24 条（均限定语境、asFact 0）——属 R2 批量清理/人工复核，不阻塞结构门禁。
3. **`prototype-results.md`/`-SUMMARY.md` 缺 5 个 prototype 章节**（path-bench、ai-bench、economy-bench、weather-elem-bench、worldgen-bench；以 11:30Z 快照为准，可能随后续落盘消失）：由对应原型子进程追加；并请修正 `-SUMMARY.md` 标题“v2；含 6 节”（实际 7 节，含 save-bench）；另 `prototype-results-save.md` 需在主索引登记。
4. **审计脚本输出路径/标题硬编码 r1**（`workspace/scripts/audit_blueprint.mjs` 的 `PATHS.outMd/outJson` 固定 `blueprint-audit-r1.*`，md 标题“蓝图审校基线报告（R1 / blueprint-audit-r1）”）：本次以备份→运行→改名 r2→还原 r1 规避；建议主进程给脚本增加 `--out-prefix`/`--out-dir` 参数（非本任务授权范围，未改脚本）。
5. **状态建议（未写 `workspace/state/*.json`，供主进程采纳）**：
   - `volumes-review-round1.md` VR-20 可标“已由 docs-index-maintenance 修复（EXTRA_INDEX 22/22）”。
   - 如 `blueprint.json` 有 audit 快照记录项，可登记 r2 快照路径与时间 2026-12-17T11:26:50Z、error 56 / warning 214；r1 仍在原位。
   - `r1_chapters.json` 与磁盘状态存在滞后（wave2 `03/06` 标 dispatched、wave4 `22/24/18` 标 dispatched，但 03/06/22/24 已落盘带 R1 头；19/21/23/25/20 等新章状态未见于该文件）——建议主进程核对更新，非本任务修改范围。

---

*本报告为只读检查 + 索引/报告写入的产物；所有数字均出自 2026-12-17 11:26–11:31Z 快照与盘上 `ls`/脚本实测。*
