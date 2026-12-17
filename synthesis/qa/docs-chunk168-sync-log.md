# docs-chunk168-sync 同步日志（D45 C-15/Q-13 Chunk 168 B + patrol-F r2 文档残余）

- **任务**：`docs-chunk168-sync`（文档同步子进程）｜**日期**：2026-12-18｜**工作根**：`E:\新worldbox项目调查\参考项目`（docs 仓，分支 `main`）
- **依据**：`synthesis/qa/master-rulings-r0-v04.md`（D45：**C-15/Q-13 裁 Chunk 元数据 168 B/块**，旧 156 B/152 B 为名义值，02/03/13/PB 同步，不压紧；C-01/Q-01 `TYPE-36/37/38`；C-09/Q-06 `wb_net` `TimeCtrl` 已登记偏差；C-22 `DetL1–3`/`LOD0–LOD3`）、`synthesis/qa/fix-patrol-f-r2-log.md`、`synthesis/qa/patrol-f-consistency-r2.md`、`CONTRACTS-R0.md`（v0.3.2 权威，**不改版本号**）。
- **执行方式**：只改 docs 仓；精确字符串替换 + 受控表格行追加；未读 `repos/`、未改 game 仓、未运行 cargo、未 push。
- **起始快照**：docs 仓 `main` HEAD `3463d19`（工作树含他进程未提交改动：`INBOX.md`、`game_merge_runbook.md`、`workspace/scripts/*`、`workspace/state/*`、若干 QA/评审报告等，未触碰）。
- **收尾说明（并发提交）**：执行期间另一并行子进程在 00:50 提交了 `f03cbf3`（`fix(patrol-e): D44 gates sync, ...`），其 `git add -A` 将本任务全部文档改动一并纳入该提交（`git status` 随后为空）。核对 `git show --stat f03cbf3` 确认本任务 14 个改动文件均在其中且内容正确；本任务随后仅提交本日志 1 个新文件（commit message：`docs(r0): sync Chunk 168B (D45) & patrol-F r2 residuals`）。

---

## 一、① Chunk 字节数统一为 168 B/块（D45 已裁，v0.4 生效）

统一口径：**块元数据 168 B/块**（D45 C-15/Q-13 已裁，v0.4 生效；旧 156 B 名义预算、game main `9a12f0e` 旧快照实测 152 B 均为名义值）。同时换算元数据总量：`512²=256 块→42 KiB`、`1024²=1,024 块→168 KiB`、`2048²=4,096 块→672 KiB`（旧名义 39/156/625 KiB；按旧 152 B 实测为 38/152/608 KiB）。

| # | 文件:位置 | 改动 |
|---:|---|---|
| 1 | `从零开始…/02-技术栈与架构.md:209` | 「156 B/块（名义；main 实测 152 B，v0.4 候选 168 B 待裁（H-53））」→「**168 B/块**（D45 C-15/Q-13 已裁，v0.4 生效；旧 156 B 名义、旧实测 152 B 均为名义值）」 |
| 2 | `02-技术栈与架构.md:260` | 登记簿行 13「156 B/块（名义；实测 152 B；v0.4 候选 168 B 待裁）」→「**168 B/块**（D45 已裁，v0.4 生效；旧 156 B 名义/152 B 旧实测为名义值）」 |
| 3 | `从零开始…/03-世界生成与地形.md:272` | 块级元数据改为 **168 B**；修正「摊到每格约 0.16 B」；删「待裁/冲突」，改写为「C-04/MEM-05 表头保留 156 名义→168（D45 已裁，v0.4 生效）；旧 152 B 快照为名义值；1024²=168 KiB、2048²=672 KiB」 |
| 4 | `03-世界生成与地形.md:937` | `Chunk` 元数据口径段改为「D45 C-15/Q-13 已裁 168 B/块（v0.4 生效）；旧 156 B 名义预算 / 152 B 旧实测为名义值；v0.4 发布后代码对齐 168 B」，保留编译期断言要求 |
| 5 | `从零开始…/13-性能工程与基准.md:81-85` | 表头「156 B/块（…168 B 待裁）」→「**168 B/块**（D45 已裁，v0.4 生效；旧 156 B 名义/152 B 旧实测为名义值）」；`PB-06a/b/c` 元数据列 39/156/625 KiB → **42/168/672 KiB** |
| 6 | `synthesis/blueprint/PERF_BUDGET.md:39` | §0.4 `MEM-05` 对照行：候选列改「**168 B/块（D45 已裁，v0.4 生效；旧 156 B 名义、152 B 旧实测同为名义值）**」，删「冲突待裁（H-53/F2-P0-02）」 |
| 7 | `PERF_BUDGET.md:234-239` | §3.1 表头改 168 B/块；512²/1024²/2048² 元数据列 39/156/625 KiB → **42/168/672 KiB**；表下口注按 D45 重写（168 B 为权威口径；旧 156/152 B 名义值；代码对齐由实现/发布任务承接） |
| 8 | `synthesis/blueprint/CONTRACTS-R0.md:716-721` | **不改 v0.3.2 版本号**；`C-04/MEM-01…04` 表头改「块元数据（156 B/块（名义）→ **168 B/块**（D45 已裁，v0.4 生效））」；四行元数据列改「39/156/625 KiB（名义）→ 42/168/672 KiB（v0.4）」 |
| 9 | `CONTRACTS-R0.md:1052`（§8.6） | `C-15/Q-13` 行由「v0.4 拟改/冲突待裁」改为「**D45 已裁 168 B/块（v0.4 生效）**·文档已同步；旧 156/152 B 仅名义值；代码侧对齐由实现/发布任务承接」 |
| 10 | `synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md:7,158,360` | 顶部「D45 裁决后补注」更新为已裁 168 B/已同步；`V04-55` 行落地状态补「D45 后已裁 168 B，02/03/13/PB/卷册已同步 42/168/672 KiB」；§4.7 同步项标「✅ 已执行（docs-chunk168-sync）」 |
| 11 | `synthesis/volumes/02-world-grid-physics-climate.md:150` | 「元数据 156 KiB/块另计」→「元数据 168 KiB/块另计；D45 已裁 168 B/块，v0.4 生效」 |
| 12 | `synthesis/volumes/05-architecture-performance-gpu.md:492,513,528-532` | 块元数据 `156 B/块`→**168 B/块**（注 D45 已裁）；口径段同步；表头改 168 B/块、三档 39/156/625 → **42/168/672 KiB** |

> 覆盖位置汇总：**02 章（2 处）、03 章（2 处）、13 章（表头+3 行）、PERF_BUDGET（§0.4 + §3.1 表头/3 行/表下注）、CONTRACTS-R0（C-04/MEM-01…04 表头+4 行、§8.6）、v0.4 草案（顶注/V04-55/§4.7）、卷册 02/05**。
> **未改（历史/研究/审计快照，保留原貌）**：`synthesis/blueprint/research-worldgen-climate-gridphysics.md:87,90`（R-WG 研究稿）、`r1-changes/CH-02.md:14`、`DECISIONS-BASELINE.md:75`、`synthesis/volumes/notes/implemented/.../2026-12-17-vol-05-...md:51`、`synthesis/qa/*` 审计/审校报告、`INBOX.md`（仅追加式且并发）。

---

## 二、② patrol-F r2 文档侧残余同步

| 项 | 文件:位置 | 改动 |
|---|---|---|
| C-01/Q-01 `TYPE-36/37/38` | `CONTRACTS-R0.md:965`（`V04-03`） | `WorldSeedDoc` 类型号 `TYPE-36`→**`TYPE-38`**，注明 D45 已裁 `TYPE-36=ArtDef/SpeciesArt`、`TYPE-37=OverlayOp+PatchOp` |
| 同上 | `CONTRACTS-R0.md` §8.6 新增 1 行 | 登记 `C-01/Q-01`：`TYPE-36/37/38` 口径与 v0.4 发布登记安排；R0 TYPE 表冻结止于 `TYPE-35` 不动 |
| 同上 | `从零开始…/02-技术栈与架构.md:244,306` | §3.6 规则 ④ 后补 D45 裁决注（36/37/38 归属与发布前暂引 02 行 59/57、25 §2.3）；行 59 `ArtDef` 版本列「R1」→「R1（D45 已裁 `TYPE-36`，v0.4 登记）」 |
| 同上 | `从零开始…/03-世界生成与地形.md:1133` | `WorldSeedDoc` 段「待主进程批准…`TYPE-36`」→「主进程 D45 已裁…`TYPE-38`（36=ArtDef、37=OverlayOp+PatchOp）」 |
| 同上 | `从零开始…/27-术语表与决策记录索引.md:422`（T293） | WorldSeedDoc 登记号 `TYPE-36`→`TYPE-38`（注明 D45 已裁） |
| 同上 | `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md:679`（F-188） | `TYPE-36`→`TYPE-38`（注明 D45 已裁 36/37） |
| C-22 DetL/LOD 旧称 | `从零开始…/27-…md:282`（T189）、`:298`（T205）、`:1474`（V-21） | 删除「12 章仍写 `L1/L2/L3`（V-21 待 R2 改）」过期注，改为「12 章已统一 `DetL1–3`（旧称仅别名，R2 已改）」；V-21 行补 R2 复核结论（12 现文已统一 `DetL1–3` 并含 `HashCadence`）；核对 12 章正文：`DetL1/DetL2/DetL3`、`LOD0–LOD3` 已统一，旧称仅作别名说明，无需改正文 |
| C-09/Q-06 `wb_net` `TimeCtrl` 偏差登记 | `从零开始…/23-多人联机与Mod架构.md:163`（§2.2）、`:317`（§2.5） | 各插入 1 段「已登记偏差（D45 C-09/Q-06，2026-12-18）」：`wb_net` 现行时间控制走 `PlayerOp::Time`+`TimeCtrl`/`TimeControlChannel`，作为已登记偏差保留于 23 章 §2.2/§2.5，迁移 `CommandKind::{Pause,Step,Speed}` 为后续优化、不阻塞 |
| H-55 `wb_net` HashCadence「修复中」 | `CONTRACTS-R0.md` §8.6 `C-03/Q-03` 行；`ARCHITECTURE_LAYERING_GUIDELINES.md:4`；`synthesis/qa/arch-layering-u38.md:5` | 均标「修复中：另一子进程正修 `wb_net` 代码；`fix/patrol-c-r2` `9c0a2bb` 改名 `NetHashCadence` 待合 main」 |
| D44 白名单文档遗留 | 核对：`TOOLCHAIN_DECISIONS.md:25`、`ARCHITECTURE_LAYERING_GUIDELINES.md:4,18,115`、`CONTRACTS-R0.md:483,1042` §8.5、`02:84` 已在 `3463d19` 同步；本轮无剩余文档遗留（门禁脚本由 e-r2 在 `f03cbf3` 已同步 `check_layering.mjs`；`game/scripts/check_deps_gate.sh` 属 game 仓/CI owner） | 无改动 |
| R0 §8.6 增补 | `CONTRACTS-R0.md:1052-1057` | 除 C-15/C-03 更新外，新增 `C-01/Q-01`、`C-22`、`C-09/Q-06` 三行注记（均不改版本号、冻结表不动） |
| 台账 | `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md:127-128,133` | H-54：文档侧 **FIXED**（168 B 已统一，代码对齐待 v0.4）；H-55：标「修复中」；追加 1 行变更记录（`docs-chunk168-sync`） |

---

## 三、跳过 / 不属本任务

- `synthesis/blueprint/SHARED_CONTEXT.md`：文件头声明由主进程维护、子进程不得直接改；未改（其 §15② 已由 `3463d19` 记录 M-14 现状，`wb_net` 副本可待主进程追加「修复中」）。
- `workspace/scripts/check_layering.mjs` / `verify_all.mjs`：e-r2/scripts owner（已在 `f03cbf3` 更新；本轮只读运行）。
- `game/scripts/check_deps_gate.sh`、`game/README.md`、`game/docs/ARCHITECTURE.md`、`BASELINE_METRICS`：game 仓（另一子进程/owner）。
- `wb_net` 代码修复（`HashCadence`→`NetHashCadence`）：另一子进程正在修复，本任务只在文档标「修复中」。
- 历史/研究/审计快照（`research-worldgen-climate-gridphysics.md`、`r1-changes/`、`DECISIONS-BASELINE.md`、`synthesis/qa/` 既有报告、`volumes/notes/`、`INBOX.md`）：保留原值，不做追溯改写。
- `workspace/state/*`、`queue.md`、`tasks.csv`、`impl_tasks.csv`：state steward 域，未触碰。

---

## 四、校验结果

- `node workspace/scripts/audit_reports.mjs`：`total=43 ok=37 warn=6`（error 0，与基线一致）。
- `node workspace/scripts/audit_deep.mjs`（只读）：`rows=43 ok=35 warn=8`（与基线一致）。
- `node workspace/scripts/audit_blueprint.mjs --strict`：章节 28/28；锚点 1446（失效 0）；C/GAP 174/174；跨章引用 27（失效 0）；**错误 0 / 警告 255**；已刷新 `synthesis/qa/blueprint-audit-r1.{md,json}`。
- `node workspace/scripts/verify_all.mjs --fast --no-write --json`：37 项 **24 PASS / 1 FAIL / 2 WARN / 10 SKIP**；唯一 FAIL 为 `notes.themes.tree`（`evidence: Node.js v24.11.1`，属 `npx tsx` 瞬时/并发环境失败）；随后单独重跑 `AGENT_NOTE_ROOT=synthesis/themes/notes npx --yes tsx .agents/skills/write-notes-like-deepseek/scripts/verify-agent-note-tree.ts` → `ok: 20 note(s) tree and relative links verified`，确认非本轮改动引起。2 项 WARN：`arch.layering`（存量架构债）、`arch.gate_config`（D44 第 3 套门禁 `game/scripts/check_deps_gate.sh` 待 CI owner）。
- 全量 grep 复核：live 文档（02/03/13/PB/CONTRACTS/卷册）已无「156 B/块（…待裁）/168 B 待裁/冲突待裁（H-53）」；仅历史快照与「156 名义 → 168 v0.4」说明性文字保留旧值。
- 自检：表格列数与原文一致（`audit_blueprint` E0）；UTF-8 无 BOM、未引入 emoji；未修改既有链接目标（失效 0）。
- **说明**：`E:` 盘在执行中一度报满（`verify_all` 首跑因临时目录写失败退出），随后恢复 12G 可用后重跑完成上述校验；未删除任何他人文件。

---

## 五、提交

- 本任务 14 个改动文件已随并行子进程提交 **`f03cbf3`**（`fix(patrol-e): D44 gates sync, cargo doc links, verify heavy handling, perf CI, runbook gate matrix`）入库；核对 `git show --stat f03cbf3` 含全部 14 文件。
- 本日志作为单独提交：`docs(r0): sync Chunk 168B (D45) & patrol-F r2 residuals`（仅 `git add synthesis/qa/docs-chunk168-sync-log.md`，不 push）。
