# 主进程裁决 M-13 · 落实日志（apply-master-rulings-r2，2026-12-18）

> 任务：把主进程对 `synthesis/qa/R2_ISSUES_REGISTRY.md` 中 NEEDS-MASTER 条目的批量裁决 **M-13**（全部采纳 registry 各条建议/默认方案，与 M-08/M-09 一致者重申）落到文档并记台账。
> 性质：最小勘误/精确字符串替换；未改任何冻结数字与编号；未提交 git（由主进程统一提交）。
> 并发说明：编辑期间 `00/26/27` 被 `fix-r2-0026`、`10–27` 被 `apply-ideas-verdicts`、`02/12` 被其它 R2 修复子进程并发改动；本任务全部用「写前重读 + 精确替换」，未覆盖并行改动（diff 中可见 00/27 同时含本任务与并行修订的行；12 的 `ecology_state`/`HashCadence` 段为并行子进程所加，非本任务）。

## 1. 裁决表（M-13 条目 → 处置 → 落点）

| 台账条目 | 级 | 裁决（M-13） | 落点（文件） | 状态 |
|---|---|---|---|---|
| R2I-0141（X-04） | P2 | R0 §3.2.1「`Wake` 由 09 权威定义」→ **07 为 owner**（`enum Wake` 在 07 §1.2；09 只约定 `Wake::Path(Cell)` 触发） | `synthesis/blueprint/CONTRACTS-R0.md` §3.2.1 归属说明 | FIXED |
| R2I-0059（X-20） | P1 | `HeatSources` 存档段定为 **18C**（入 `world_hash`）；02 旧写 18B/16C 作废 | `CONTRACTS-R0.md` §3.4 `C-03/SAVE-18` + §3.4 引言 v0.3.2 段 + `r0-v032-changes.md`；`02-技术栈与架构.md` 登记行 19；`02-技术栈与架构.fusion-notes.md` 行 10；`12-确定性存档与重放.md` §6 段表/§6.3/§8 清单；`19-元素与网格物理.md` §10.2 清单 | FIXED |
| R2I-0060（X-21） | P1 | 18C 增三子块 `ElemChunkRec`/`FieldBlockRec`/`BridgeRec`；`chunks_state`（段 10）增 `elem_backlog_cursor`（及 `coarse_backlog`） | `CONTRACTS-R0.md` `C-03/SAVE-18` 18C 与 `C-03/SAVE-10`；`12-确定性存档与重放.md` §6 段表/§6.3/§8；`19-元素与网格物理.md` §10.2 两行 | FIXED |
| R2I-0175（X-34） | P2 | 登记 `StageSeeds[16]=GEN_HISTORY` 槽及派生式：`StageSeeds[16]=derive_seed(world_seed, WORLDGEN, 16, Tick(0), GEN_STAGE_SALT)`；`attempt_seed(attempt)=derive_seed(StageSeeds[16], WORLDGEN, attempt as u64, Tick(0), GEN_HISTORY_ATTEMPT_SALT)`（`attempt=0..MAX_ATTEMPTS` 默认 8；固定标签非计数器；不新增 SystemId；槽 17–31 仍预留） | `CONTRACTS-R0.md` §2.1 新增要点 + §2.4 世界生成子种子 + `C-02/SYS-0001`；`22-宏观历史与涌现叙事.md` §7.2/§8.2（O-22-01 关闭）；`27-术语表与决策记录索引.md` O-22-01 行 | FIXED |
| R2I-0143（N-13） | P2 | FD 计数口径改 **`FD-01…FD-73`**（以 13 章为准；74 SystemId − 1 非周期 `WORLDGEN` = 73） | `CONTRACTS-R0.md` §7 `R0-OPEN-09`；`CONTRACTS-R0-SUMMARY.md` | FIXED |
| R2I-0094 / R2I-0112（R0V-P1-10 / theme R2-07/08） | P1 | **渲染 LOD 唯一口径**：以 10 章为渲染 LOD/截图基线/可见实体与阈值唯一来源（远<4 / 中 4–16 / 近 ≥16 px/格；滞回 4.0/3.2、16.0/12.8；截图 3.5/14/48；D-10-07 实测阈值取代「约 2000 实例」）；**模拟 LOD 由持久状态决定，渲染 LOD 由像素密度/缩放（`px_per_cell`）派生、不改变模拟 LOD**；19/15 章改为引用 10 章 | `15-经验教训清单.md` L43 与「铁律 2」新项目规则行各加引用句（不另立阈值）；`19-元素与网格物理.md` §8.3 规则 ⑤ 加引用注；`synthesis/themes/19-rendering-ui-god-tools.md` L86/L192 裁决议注（L82 已含“模拟 LOD 不由相机决定”）；10 章本身为唯一来源未改 | FIXED |
| R2I-0158 | P2 | 19/20 章平铺改名：`19-元素与网格物理(CA/气压/热/化学).md` → **`19-元素与网格物理.md`**；`20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md` → **`20-内容数据大全-生物图鉴与交互规则.md`**；空目录清理；引用全量更新 | 见 §2.1 | FIXED |
| R2I-0171（X-25） | P2 | 22↔06 Event 映射裁决：06 `Event` 为事实源、22 `HistoryEvent` 为账本行（`event_id` 引用）；`tags→bitset`（`EventTags` u32 + 可选 TagId ≤4）、`participants↔actors`（`ActorRef{role,id}`）、`data+args+amounts→payload_ref`；`parent_event_id↔cause_event_id`、`cause_ids` 入 payload；关闭 O-06-06 | `22-宏观历史与涌现叙事.md` §1.3 字段映射表（`tags` 行改「已裁」+ 表后新增裁决行）；`06-人类个体与家庭.md` O-06-06 行改「已关闭」 | FIXED |
| R2I-0172（X-31） | P2 | `COLLAB_WORKFLOW.md` §一/§二/§五、`IMPLEMENTATION_PHASE_PLAN.md` §一：game 推 `new-worldbox-blue` 的 `game` 分支 → 独立仓库 **`https://github.com/inliver233/new-worldbox-game.git`** 的 **`main`** 分支；补并发上限 **37 子进程槽位（D34，总 38 含主进程）**；`game/Cargo.toml` `repository` 改 `new-worldbox-game` | `synthesis/blueprint/COLLAB_WORKFLOW.md`（表格行 10/11、L15 推送命令、L23、L48、§三 并发条目、文首更新日期）；`synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md`（L3、L8、L13、§一 并发条目）；`E:/新worldbox项目调查/game/Cargo.toml` L35 `repository`（**在 game main 工作区未提交，待主进程随下次合并提交**） | FIXED（Cargo.toml 待主进程提交） |
| R2I-0189 | P2 | 13 章版本号统一为 **`v0.5`**（以盘上 CH-13 §7 为准；正文头/27 索引一致；00 O-00-03 版本部分关闭，措辞部分仍归 R2I-0093） | `13-性能工程与基准.md` 头行 `v0.4→v0.5`；`13-性能工程与基准.fusion-notes.md` 头行；`00-总纲要.md` §3 第 13 行、O-00-03 行；`00-总纲要.fusion-notes.md` 第 3 条；`18-启动提示词.md` 引用行（`R1 v0.4→R2 v0.5`）；`27-术语表与决策记录索引.md` §4 C-08/C-16 两行（“版次待主进程裁定”→已统一） | FIXED |

> 未在本任务范围的其余 NEEDS-MASTER（R2I-0118/0120/0135/0153/0225/0230/0232/0233/0236/0237/0239/0240/0241/0245/0246/0247/0250/0251/0252/0258）保持原状，由主进程后续批次裁决（registry 中 NEEDS-MASTER 31→20）。

## 2. 改动清单

### 2.1 改名（R2I-0158）

- 用 `node:fs.renameSync` 精确路径搬出（草案根目录）：
  - `19-元素与网格物理(CA/气压/热/化学).md` → `19-元素与网格物理.md`；随后 `rmdirSync` 清理空目录 `19-元素与网格物理(CA/气压/热`、`…/气压`、`19-元素与网格物理(CA`。
  - `20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md` → `20-内容数据大全-生物图鉴与交互规则.md`；`rmdirSync` 清理 `20-内容数据大全-生物图鉴与交互规则(数百种生物`。
  - 草案根 `ls` 复核：仅剩 28 章主文件 + 28 份 `*.fusion-notes.md` + `EXTRA_INDEX.md`（若存在）；`audit_blueprint` 的 `unauthorized_files` 归零。
- 引用同步（旧嵌套名 → 新平铺名）：
  - `workspace/state/blueprint.json`（`planned_new_chapters` 两行）
  - `从零开始…/00-总纲要.md`（§3 第 19/20 行改为 Markdown 链接 + 平铺说明；§3 引言 161 行；§8 文件名不改名条；D-00-07；O-00-02 关闭）、`00-总纲要.fusion-notes.md`（§3 行 102/103 改平铺）
  - `从零开始…/18-启动提示词.md`（§2 第 19/20 行、105 行嵌套说明、O-18-04 关闭）
  - `从零开始…/20-内容数据大全-生物图鉴与交互规则.md` 头部「文件落盘形态说明」改「文件名说明（M-13/R2I-0158）」
  - `从零开始…/19-元素与网格物理.fusion-notes.md`（3 处）、`20-…fusion-notes.md`（1 处）、`26-…fusion-notes.md`（2 处）
  - `从零开始…/27-术语表与决策记录索引.md`（CH19/CH20 链接、O-00-02 行、O-27-04 行）
  - `synthesis/blueprint/r1-changes/CH-19.md`、`CH-20.md`（目标文件行）
  - `synthesis/ideas/I-03-content-api-system/debate.md`、`synthesis/ideas/I-08-evolution-lab/exploration.md`
  - `synthesis/themes/19-rendering-ui-god-tools.md`（M-13 注记同批）
- **未改（历史快照/原始记录，按裁决保留）**：`synthesis/qa/blueprint-audit-r1/r2/r3.{md,json}`（其中 r1 已被本次 `--strict` 重写为新快照）、`synthesis/qa/r2-early-review*.md`、`r2-group-*.md`、`fix-*-log.md`、`synthesis/qa/R1_CHANGES_CONSOLIDATED.md`、`synthesis/qa/evp-registration-log.md`、`synthesis/qa/blueprint-audit-r2-notes.md`、`synthesis/blueprint/INBOX.md`（历史条目）、`synthesis/blueprint/R1_CHAPTER_BRIEFS.md`（R1 任务书原文）、`synthesis/blueprint/research-worldgen-climate-gridphysics.md`（研究稿原文）。
- `workspace/state/r1_chapters.json`、`workspace/scripts/audit_blueprint.mjs`、`workspace/scripts/README.md`、`synthesis/blueprint/CHANGES-R1.md`、`synthesis/volumes/EXTRA_INDEX.md`、`SHARED_CONTEXT.md`、`synthesis/ops/*`：核查后**无旧嵌套文件名字符串**（只写“19 元素与网格物理/20 内容数据大全”短名，不含 `(CA/…` 或 `(数百种生物/…`），无需改。

### 2.2 R0 v0.3.2（`CONTRACTS-R0.md` / `CONTRACTS-R0-SUMMARY.md` / 新 `r0-v032-changes.md`）

- 头行版本 v0.3.1→**v0.3.2**（含 v0.3.2 说明）；§0 第 1 条 `（v0.3.1）`→`（v0.3.2）`；四表标题 `Cell Registry / Schedule Registry / Crate & Type Registry / Budget Registry v0.3.1`→`v0.3.2`；尾部「**完**」版本行改 v0.3.2 并列入 `r0-v032-changes.md`。
- §2.1 新增「生成期 / Genesis 子种子槽」要点；§2.4「世界生成子种子」条补槽 16=`GEN_HISTORY` + attempt 两步派生式；`C-02/SYS-0001` 行末加 v0.3.2 注。
- §3.2.1 归属说明 `Wake` owner=07。
- §3.4 `C-03/SAVE-10` 行增 `elem_backlog_cursor`、`coarse_backlog`；`C-03/SAVE-18` 行 18C 改「元素层稀疏子区…`ElemChunkRec`/`FieldBlockRec`/`BridgeRec`＋`HeatSources`（归 18C、入 `world_hash`）」，入 `world_hash` 列同步；§3.4 引言追加 v0.3.2 段。
- §6 变更记录新增 v0.3.2 行；§6.1 新增 `R0-DEC-24`；§7 `R0-OPEN-01` 加 v0.3.2 说明；`R0-OPEN-09` `FD-01..FD-74`→`FD-01…FD-73`（附口径）。
- `CONTRACTS-R0-SUMMARY.md`：标题/主文件版本 v0.3.2，新增「v0.3.2 最小勘误（M-13）」条，FD 计数同步。
- 新 `synthesis/blueprint/r0-v032-changes.md`：条目表 + 版本/索引 + 自检。

### 2.3 章级改动（精确替换）

| 章 | 改什么 | 依据 |
|---|---|---|
| 02 | 登记行 19 `Burns / HeatSources` 存档段：`Burns` 18B / `HeatSources` **18C**（v0.3.2 勘误，旧写 16C 作废）；fusion-notes 行 10 同步 | R2I-0059 |
| 06 | O-06-06 行改「已关闭（M-13/R2I-0171）」并指向 22 §1.3 裁决行 | R2I-0171 |
| 12 | §6 段表 18 行 18C 注三子块+`HeatSources`；§6.3 18C 条补 v0.3.2 登记；§8 清单 `chunks_state` 行加 `elem_backlog_cursor`/`coarse_backlog` | R2I-0059/0060 |
| 13 | 头行 `v0.4`→`v0.5`（含 M-13/R2I-0189 注）；fusion-notes 头行同步 | R2I-0189 |
| 15 | L43 新项目规则行、铁律 2 新项目规则行：各加一句「渲染 LOD 阈值/截图基线/可见实体只引 10 §4.3/§9.3（`R10-LOD-01`）；渲染缩放只影响渲染 LOD、不改变模拟 LOD」 | R2I-0094/0112 |
| 19 | §8.3 规则加 ⑤ 渲染 LOD 唯一口径引用注；§10.2 `FieldBlockRec`/`HeatSources` 两行改「已裁（18C，入 `world_hash`）」 | R2I-0094/0112、0059/0060 |
| 22 | §1.3 `tags` 行改「已裁」；表后新增 M-13/R2I-0171 裁决行；§7.2/§8.2 `StageSeeds[16]`/attempt 派生式改「R0 v0.3.2 已登记，O-22-01 关闭」；O-22-01 行关闭 | R2I-0171、0175 |
| 00 | §3 第 13/19/20 行、161 行、547 行、D-00-07、O-00-02 关闭、O-00-03 关闭（版本部分）；fusion-notes 第 3 条与 §3 19/20 行 | R2I-0158、0189 |
| 18 | §2 第 19/20 行、105 行说明、O-18-04 关闭、237 行 `R1 v0.4`→`R2 v0.5` | R2I-0158、0189 |
| 20 | 头部文件名说明（平铺改名）；正文旧名替换为平铺名 | R2I-0158 |
| 27 | CH19/CH20 链接、O-00-02/O-27-04 关闭、C-08/C-16 两行 13 版次、O-22-01 关闭 | R2I-0158、0189、0175 |
| theme-19 | L86/L192 裁决议注（10 章唯一口径；旧 2000 实例阈值作废、D-10-07 实测阈值）；L82 原已写“模拟 LOD 不由相机决定”，未改 | R2I-0112 |

### 2.4 协作/仓库文档

- `COLLAB_WORKFLOW.md`：最后更新 2026-12-18；§一表格 game 行→`new-worldbox-game` 的 `main`；worktree 行“推 `main`”；L15 推送命令→`new-worldbox-game.git main --tags`（或 `push_game_github.sh`）；L23/L48 “推 `main`”；L26 V1–V6→V0–V4；§三 新增「并发槽位（D34）：37 个子进程槽位」条。
- `IMPLEMENTATION_PHASE_PLAN.md`：L3 worktree 说明；L8 远程改 `new-worldbox-game.git` `main` + `.secrets/gh_token.txt`；L13 推 `main`；§一 新增 D34 并发条。
- `E:/新worldbox项目调查/game/Cargo.toml`：`repository = "https://github.com/inliver233/new-worldbox-game"`（**仅此 1 行；game 仓工作区改动，未 commit——主进程合并时一并提交**；首次写入后疑似被并行 game 合并覆盖，已二次写入并 `git diff` 确认）。

### 2.5 台账/登记

- `synthesis/qa/R2_ISSUES_REGISTRY.json`：11 条 NEEDS-MASTER→FIXED（R2I-0059/0060/0094/0112/0141/0143/0158/0171/0172/0175/0189），`fix_ref` 填落点，`verify_needed=true`；`stats.by_status`（FIXED 170 / NEEDS-MASTER 20）、`by_level_status`（P1: FIXED 79 / NEEDS-MASTER 2；P2: FIXED 69 / NEEDS-MASTER 18）、`open_p0_p1_count=26`、`fixed_verify_count=64`、`top20_open_p01`、`closure_gate.blockers`、`fixed_needing_verify`、`conflicts`（渲染 LOD 项改「已裁」）同步重算；新增 `master_rulings_m13` 字段。
- `synthesis/qa/R2_ISSUES_REGISTRY.md`：文首更新行；§1 统计（FIXED=170 / NEEDS-MASTER=20；未关闭 P0/P1=26；FIXED 需复核 64；级别×状态 P1 行 24/79/0/0/2、P2 行 36/69/3/6/18）；§2 标题 30→26；§4 冲突项渲染 LOD 改已裁；§5 当前是否满足计数 30→26；主表中 11 行 NEEDS-MASTER→FIXED（前 20 清单与主表两处）。
- `synthesis/qa/R2_ISSUES_REGISTRY-SUMMARY.md`：总数/未关闭/需复核同步。
- 因可直接编辑自动生成的 registry 文件，无需 `R2_ISSUES_REGISTRY-UPDATE-1.md`。

## 3. audit_blueprint 前后（`node workspace/scripts/audit_blueprint.mjs --strict`）

| 时点 | 章节 | 错误 | 警告 | 说明 |
|---|---|---:|---:|---|
| 改前（本任务起点） | 28/28 | **0** | **249** | 含 19/20 嵌套目录未授权文件警告（unauthorized_files 2 项） |
| 改名+全部编辑后（终态） | 28/28 | **0** | **255** | 锚点 1423/失效 0；跨章引用 26/失效 0；C/GAP 174/174；无戳数字 7432；28 文件存在 28、缺失 0 |
| 其中本任务引入 | — | 0 | 0（净） | 15 章一度 35W（新句“相机只影响渲染 LOD”命中 `camera-lod-mention`），改写措辞后回 34W；19/22/27/06/00/18 警告数不变 |
| 其中并行子进程引入 | — | 0 | +6 | 04 章 16→18W、12 章 7→11W（`fix-r2-a`/`fix-r2-c` 等对 04/12 的并行修订；12 的 +4 为 `ecology_state`/`HashCadence` 等新增行的 `old-16b-manual` 提示，非本任务） |

- 改名前 `global.unauthorized_files` = `19-元素与网格物理(CA`、`20-内容数据大全-生物图鉴与交互规则(数百种生物`；改名+rmdir 后该 2 项消失（目标 error 0 达成）。
- 警告 249→255 的 +6 全部来自并行任务对 04/12 的改动，本任务自身净增 0。

## 4. 遗留（交主进程）

1. **`game/Cargo.toml` repository 行**：已在 `E:/新worldbox项目调查/game` 工作区改为 `new-worldbox-game`，但未 commit（子进程不碰 git）——请主进程随下一次 game 合并提交；若被并行合并覆盖需重放该 1 行。
2. **`synthesis/blueprint/r0-v031-changes.md` §3 Q5 的历史文字 `FD-01..FD-74`** 未改（历史快照）；现行口径以 `CONTRACTS-R0.md` §7 与 `r0-v032-changes.md` 为准。
3. **`synthesis/blueprint/INBOX.md`、`R1_CHAPTER_BRIEFS.md`、`research-worldgen-climate-gridphysics.md`、`synthesis/qa/evp-registration-log.md`、`R1_CHANGES_CONSOLIDATED.md`、历史 `r2-*`/`fix-*` 日志** 中旧嵌套文件名未改（历史原文）；如需可加注“已改名见 M-13”。
4. **`blueprint-audit-r2.md/json`、`blueprint-audit-r3.md/json`** 历史快照保留旧名（r1 已被本次 `--strict` 重写为新快照 `blueprint-audit-r1.*`）。
5. **13 章「唯一来源」措辞**（R2I-0093 / R0-OPEN-13）不在本任务范围，仍由 13 owner 改；00 O-00-03 仅关闭版本号部分。
6. 其余 20 条 NEEDS-MASTER 未动（见 §1 末注），待主进程后续裁决。
7. 0/1/2 轮次前 `10 章 §4.3` 本身未改（已是唯一来源）；`10-渲染与像素美术.md` §9.3 的旧“§9.3 又写 low 4/20/32”一句在盘上已不存在（R1 修订摘要称已删），本次仅复核未改。
8. 并发记录：写入 `00/26/27` 时检测到 `fix-r2-0026` 与 `apply-ideas-verdicts` 的行级改动；本任务用写前重读+精确替换，未发生覆盖；`02/12` 存在其它 R2 修复子进程并发改动（diff 中可见），未冲突。
