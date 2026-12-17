# R2 全量审校 · F 组：文档间链接 / 锚点 / 索引一致性（r2-group-f-links-index）

> 审校角色：R2 全量审校 F 组子进程（只读 + 报告；未改任何章节正文/契约/分册）｜工作根 `E:\新worldbox项目调查\参考项目`
> 快照时点：2026-12-17T12:41:10Z（本地 20:41），`audit_blueprint.mjs` 严格全量运行；报告落盘时点 20:5x。
> **状态说明（主进程收尾通知）**：接主进程通知「立即停止当前任务」后，本报告为**已完成部分的落盘**；未完成项在 §7 明确列出（`verify-notes` 未跑、嵌套改名全量受影响引用 grep 未跑完、机械修复未应用）。没有半写文件。

---

## §0 统计

| 指标 | r2 快照（19:26） | r3 快照（20:41，本次） | 变化 |
|---|---:|---:|---:|
| 章节 存在/缺失 | 26/2 | **28/28（缺失 0）** | +2 |
| 头信息 / 五节骨架 OK | 24/24 | **28/28 / 28/28** | +4 |
| 字数低于下限 | 2 | **0** | −2 |
| **errors** | 56 | **0** | −56 |
| **warnings** | 214 | **247** | +33 |
| 无戳数字（处 / 行） | 5473 / 2567 | **7357 / 3209** | +1884 / +642 |
| 锚点 总 / 校验 / 失效 | 1352 / 368 / 22 | **1416 / 427 / 0** | 失效清零 |
| 跨章引用 总 / 失效 | 17 / 1 | **24 / 0** | 失效清零 |
| Markdown 断链 | 29 | **0** | −29 |
| C/GAP 提及 | 151/174 | **174/174** | +23 |
| 禁用表述 terms_forbidden | 2 | **0** | −2 |
| term_review（人工复核） | 135 | **186** | +51 |
| not_found 提及（as_fact） | 24（0） | **33（0）** | +9（asFact 恒 0） |
| 未授权顶层项 unauthorized_files | 2 | **2**（19/20 嵌套目录） | 0 |

- 产出文件：`synthesis/qa/blueprint-audit-r3.json`（1,073,494 B）、`synthesis/qa/blueprint-audit-r3.md`（278,993 B）。r1/r2 四个文件 sha256 与运行前一致（未覆盖；r1 在 20:21 已被他进程刷新过，本次未触碰）。
- 本次运行方式：因脚本默认输出路径硬编码 `blueprint-audit-r1.{md,json}`（`PATHS.outMd/outJson`，`--json` 不写文件），采用临时副本把输出路径改为 r3 → `--strict` 运行（exit=0）→ 删除临时脚本；未改 `workspace/scripts/audit_blueprint.mjs`。r3.md 内部标题仍是脚本硬编码的「R1 / blueprint-audit-r1」（同 r2 已知问题）。
- 警告构成（247 条）：`unstamped_numbers` 28 条（每章 1 条汇总，7357 处/3209 行）、`not_found_mention` 33 条、`term_review` 186 条。

---

## §1 audit r3 结果

### 1.1 每章 error / warning / 无戳数字 / 锚点（0E 全书）

| 章 | E/W | 无戳数字 | 锚点(失效) | 章 | E/W | 无戳数字 | 锚点(失效) |
|---|---|---:|---:|---|---|---:|---:|
| 00 | 0E/23W | 192 | 12/0 | 14 | 0E/6W | 236 | 14/0 |
| 01 | 0E/3W | 34 | 1/0 | 15 | 0E/34W | 75 | 460/0 |
| 02 | 0E/14W | 117 | 0/0 | 16 | 0E/6W | 241 | 7/0 |
| 03 | 0E/14W | 180 | 46/0 | 17 | 0E/10W | 117 | 7/0 |
| 04 | 0E/16W | 101 | 15/0 | 18 | 0E/2W | 28 | 0/0 |
| 05 | 0E/7W | 254 | 45/0 | 19 | 0E/12W | 339 | 68/0 |
| 06 | 0E/5W | 183 | 66/0 | 20 | 0E/4W | 503 | 72/0 |
| 07 | 0E/1W | 42 | 36/0 | 21 | 0E/4W | 427 | 129/0 |
| 08 | 0E/6W | 169 | 39/0 | 22 | 0E/1W | 241 | 5/0 |
| 09 | 0E/3W | 394 | 72/0 | 23 | 0E/2W | 262 | 71/0 |
| 10 | 0E/6W | 541 | 3/0 | 24 | 0E/1W | 72 | 90/0 |
| 11 | 0E/2W | 225 | 46/0 | 25 | 0E/2W | 805 | 26/0 |
| 12 | 0E/7W | 142 | 53/0 | 26 | 0E/7W | 69 | 11/0 |
| 13 | 0E/18W | 645 | 21/0 | 27 | 0E/31W | 723 | 1/0 |

- 警告最多：15（34）、27（31）、00（23）、13（18）、04（16）、02/03（14）、19（12）、17（10）。
- 所有 r1/r2 的 error（失效锚点 22、断链 29、禁用词 2、缺章/缺节/字数/C-GAP/跨章引用 等）在 r3 均已为 0；`unauthorized_files` 仍报 2 项（19/20 嵌套目录，见 §4）。
- **失效锚点**：0 条（1416 条锚点中 427 条可校验全部有效；`invalid_anchors=[]`）。
- **禁用表述**：0 条（`terms_forbidden=0`）。
- **跨章引用**：24 条全部有效（`broken_cross_refs=[]`）。
- **Markdown 链接**：全书断链 0。
- **无戳数字**：7357 处 / 3209 行；最多：25(805)、27(723)、13(645)、10(541)、20(503)、21(427)、09(394)、19(339)。
- **`term_review` 186 条（13 规则）**：`old-16b-manual` 109、`old-term-behavior-tree` 20、`camera-lod-mention` 15、`9600w` 11、`old-river_flow` 10、`serde-default-migrate` 6、`3d-geometry` 4、`old-MAX_TOWNS` 3、`old-6-texel` 3、`old-abstract-villagers` 2、`old-17b` 1、`old-12ms-flowfield` 1、`biome-23` 1。集中在 27(28)、00(18)、15(19)、04(15)、02/03(13/13)、13(11)、19(11)、16(4)、26(4)、17(9) 等（均为 review 级，需 owner 抽样确认语境）。
- **`not_found_mention` 33 条（asFact=0）**：00×4、10×1、13×6、14×1、15×14、16×1、18×1、25×1、26×2、27×2（均为限定/说明语境，无当事实）。
- **r3 快照后漂移提示**：20:41 之后仓库仍有新文件落盘（如 `prototype-results-multiscale.md`、`synthesis/qa/impl-review-i3-wbnarrative.md`、`impl-review-i6-poli.md`、INBOX 新增 20:50 条目），本快照数字以 20:41 为准。

---

## §2 索引覆盖缺口（EXTRA_INDEX / blueprint 新文档 / QA）

### 2.1 `synthesis/volumes/EXTRA_INDEX.md`
- 22 条 `- ` 行 = 7 册主文 + 04 附录 + 14 篇 `notes/`，与盘上 `synthesis/volumes/` 文档 **22/22 全对应**，无缺口（与 `docs-index-maintenance.md` §3.4 一致）。唯一建议：该文件只覆盖 volumes，不索引 blueprint/qa（设计即如此，不视为缺口）。

### 2.2 `synthesis/blueprint/` 顶层 `.md`（89 份，20:41 快照）覆盖
- **完全未被 00 §3 / 17 三层索引 / 27 台账按名提及**：
  1. `TOOLCHAIN_DECISIONS.md` + `-SUMMARY.md`（0 处；只在 INBOX / `impl-review-*` 被引用）→ 建议 00 §3.2「证据库入口」新增一行（权威工具/依赖/版本/许可清单；关联 02/13/18 与 I2–I6），17 §2.4/§3.3 同行登记。
  2. `r0-v03-changes.md`、`r0-v031-changes.md`（0 处；17 只列 `r0-v02-changes.md`）→ 17 §3.3 CONTRACTS-R0 行补「修订清单：r0-v02/v03/v031-changes.md」，00 §3.2 同行补。
  3. `CONTENT_ONBOARDING_TUTORIAL.md` + `-SUMMARY.md`（仅被 00 的 `CONTENT_*.md` 通配覆盖，17 §3.3 未列）→ 17 §3.3 内容底稿行补列。
  4. `ext-research-audio-assets.md`、`ext-research-llm-narrative-local.md`、`ext-research-multiscale-world-zoom.md`（共 3 份）：17 §2.3 表无对应行（仅前两份被 `ext-research-*.md` 通配字面覆盖；multiscale 仅在 26/SHARED_CONTEXT 出现，00/17 均未按名/通配在 §2.3 表列出）→ 17 §2.3 增 E-AA/E-LN/E-MZ 三行；如 27 需索引，在 §7.2 数字/研究依据入口补名。
  5. `prototype-results-*.md` 明细文件 10 份中 17 §3.3 只列 `-save.md/-ai.md/-weather-elem.md`，未列 `-economy.md`、`-ecosystem.md`、`-lod.md`、`-multiscale.md`（20:41 后新增）、`-net.md`、`-render-ext.md`、`-worldgen.md`（7 份）；00 由 `prototype-results*.md` 通配覆盖 → 17 §3.3 / §2.4 改写为 `prototype-results*.md`（含 10 份明细）。
- **通配/计数过时**：
  - 00 §3.2 写「11 份扩展调研」；盘上 `ext-research-*.md` 实际 **12 份**（另 `art-baseline-research.md` 单列）。
  - 17 §2.4 / §3.3 写「10 份 `ext-research-*.md`」（E-SF/RA/AT/WS/AI/AS/DT/OSM/PX 9 个 + E-ART）实际 12 份。
  - 17 §3.3 写 `CONTRACTS-R0.md（v0.2 19:11 终稿）`、`volumes notes 8 篇`；实际已 v0.3.1、volumes notes **14 篇**（EXTRA_INDEX 22 条佐证）。
  - 17 §3.4 写「分册决策 Note 草稿 8 篇」→ 应为 14 篇。
  - 00 §3.2 写 `blueprint-audit-r1/r2` → 应补 `r3`。
- **子目录**：`synthesis/blueprint/data/`（4 个 `.ron`）、`r1-changes/`（CH-01…17,20,22–25 等 21 份，缺 CH-18/19/21/26/27 的核查建议主进程确认）、`parts/` 已由 00 §3.2 泛引；17 只列 `r1-changes/`，建议补 `data/`、`parts/`。

### 2.3 `synthesis/qa/` 最新 QA 报告覆盖（85 份 .md，20:4x 快照）
- 00 §3.2 `synthesis/qa/` 行明确列举：`r2-early-review.md`、`r1-open-items-triage.md`、`blueprint-audit-r1/r2`、`r0-v02-verification.md`、`decisions-redteam-review.md`、`theme-review-round1/2`、`volumes-review-round1`、`docs-index-maintenance.md`、各 fix-log；17 §3.4 只列 theme-review-round1/2、volumes-review-round1、r0-v02、decisions-redteam、r2-early；27 只零星引用。
- **未在 00/17/27 被按名提及的 QA 文件（71/85）**，按类：
  - R2/R1 流程与审校：`R2_REVIEW_PLAN.md`、`R1-interface-diff.md`、`R1_CHANGES_CONSOLIDATED.md`、`r1-wave5-SUMMARY.md`、`r2-early-review-wave34.md`、`r2-early-review-wave34b.md`、`r2-early-review-0026.md`、`blueprint-audit-r2-notes.md`、`blueprint-audit-r3.md/.json`（新增）。
  - 实现审校（`impl-review-*` 约 30 份，含 SUMMARY；i0/i1/i2/i3/i4/i5/i6 各任务）：全部未登记。
  - 分册/专题收口：`volumes-review-round2.md`、`volumes-final-signoff.md`、`volumes-revision-spotcheck.md`、`theme-02/07/10/11/13/15/17/20-fix-log.md`、`demo-validation-plan-sync-log.md`、`perf-sync-v02-log.md`、`fix-r0v03-residuals-log.md`、各 `-SUMMARY.md`。
- **建议**：在 00 §3.2 QA 行补通配/类别说明：「`synthesis/qa/`：R2 审校（`R2_REVIEW_PLAN.md`、`R2-*-report.md`、`r2-*.md`）、audit 快照（`blueprint-audit-r1/r2/r3`）、实现审校（`impl-review-*`）、分册/专题审校与 fix-log、`*-SUMMARY.md`」；或新建 `synthesis/qa/README.md` 索引（推荐，主进程维护）。
- 27 章为术语/决策索引，不对 blueprint/qa 承担文档地图职责（仅引用性提及）；建议在其 §9.5 互链补一句 `synthesis/qa/` 入口，避免误判为缺口。

---

## §3 27 索引一致性

### 3.1 T159–T280 新增术语（122 条）
- 27 §1.3 表行 **122/122 齐全**（T159…T280 无缺号）；每条有统一用词/定义/owner/反例。
- 全量脚本核对（把每行反引号标识符/英文词对全 28 章正文 grep；27 自身不计）：
  - **全部条目在 00–26 正文至少有一处命中**，除 **T260 `SimZone`**（27 自标「候选未采用」，0 命中属规则内合规）。
  - **在 owner 章缺用**：**T189 `DetL1/DetL2/DetL3`** 未在 owner 12 章出现（27 §8.2 V-21 已自记「12 现文缺 DetL1–3」）；T248/T252 owner=27（自指，正常）。
  - **命名/用词差异（P2，建议登记不改编号）**：T269 的「第七类原型戳」0 命中正文（`六档数字戳` 仅 00 命中；`【旧规则】` 正常命中）；**T277 `PixelPerfect`** 在 owner 10/25 0 命中，正文用「像素完美」「整数缩放」（00/10/11/25/26 均用中文词）；若 `PixelPerfect` 是建议统一英文名，需 owner 10/25 决定采纳或把 27 栏改为「像素完美（整数缩放）」。
  - T204（C0/C1/C2 内容档 / X1–X8）、T245（L0–L9 测试分层）、T258（M0–M9/C1–C6/A1–A3/V0–V4/I0–I6）为组合条目，分组分写均已在正文命中（已人工复核）。
- 反例旧名：`SimZone` 0（合规）；其余反例规则属 A/C 组复核范围，本次未重扫（audit 禁用词 0）。

### 3.2 章节 D-xx ↔ 27 §3.2（全量 28 章，超过抽样 20 章要求）
- 解析各章 `## …决策记录` 表首列 `D-NN-xx` 与 27 §3.2 的 `### CHnn` 行：**28/28 章完全一致，总 353 = 353，无漏登、无多登**（19/20 嵌套章各 12 条亦匹配；27 表头「353 条」正确）。
- 27 §3.3 状态登记（D-14-04 superseded、D-16-07 accepted、D-23-02 待 R2 复核、D-26-03 依赖 12 R2 等）与 `r1-open-items-triage` / M-08-1 口径一致。

### 3.3 27 中 GAP / C 状态 vs `r1-open-items-triage`
- `r1-open-items-triage.md` 基于 **R0 v0.2 + 16 章**（19:2x 快照，213 条 open：CLOSED-BY-R0 32、CLOSED-BY-M 18、NEEDS-CHAPTER-FIX 19、NEEDS-MASTER-RULING 41＝T-01…T-32、DEFERRED 103；T-33…T-40 已闭）。
- 27 §8.1 现写：T-01…T-32「已采纳（M-09 / R0-DEC-15 等）」、T-33…T-40「已关闭」——与 `SHARED_CONTEXT.md` §12 M-09 一致，属后续裁决升级，不是矛盾；**triage 文档已过时，建议标注「以 M-09 为准」**。
- 差异/待核（供主进程裁决）：
  1. **T-13 `world_hash` 口径**：27 §8.1 T-13 写「入段 12 `beliefs` … 并入 `world_hash`」；`r2-early-review-27` V-38 指出 SHARED §12 M-09 终裁为「入档；**不直接入 `world_hash`**，按 12 章规则」——27 与 M-09 冲突（已在 27 专项审校报出，此处交叉确认）。
  2. **T-19 `nuclear`**：triage 建议「不首版」，M-09 T-19 定为「首版照常交付」，27 写「首版照常交付」——与 M-09 一致（triage 旧建议），非 27 错误。
  3. **T-03/C-26 子区措辞**：triage T-03 为「16B 子区 `ecology_state`」，27 §4 C-26 写「16B/18B」；建议统一为 M-09 T-03 的最终提法。
  4. **GAP 计数自洽**：27 §5 共 24 项，19 闭合 + 5 部分（GAP-06/10/21/22/24），与表内逐行状态一致；GAP-21 说明里仍有「4 扩展调研」旧计数（实际 12），属陈旧措辞。
  5. triage §4 的 50 条已关闭（32+18）与 27 §8.3 注一致。
- 结论：C/GAP 状态主干一致；仅上述 T-13（实质冲突）、T-03 措辞、GAP-21 旧计数需 27 owner 修订。

---

## §4 嵌套文件名 / 过时文本清单

### 4.1 19/20 嵌套路径现状与统一改名方案
- 盘上实际（Windows 按 `/` 拆成多级目录）：
  - `19-元素与网格物理(CA/气压/热/化学).md` → 目录 `19-元素与网格物理(CA/` → `气压/` → `热/` → 文件 `化学).md`（3 级嵌套）。
  - `20-内容数据大全-生物图鉴与交互规则(数百种生物/几万条规则).md` → 目录 `20-内容数据大全-生物图鉴与交互规则(数百种生物/` → 文件 `几万条规则).md`（2 级嵌套）。
  - audit 仍能按 `blueprint.json` 字符串读到内容（19：20,336 字；20：20,802 字），但 `global.unauthorized_files` 报 2 项顶层目录名。
- **建议统一名（消除 `/`，全角顿号最安全，Windows/git/链接均合法且不截断语义）**：
  - 19 → `19-元素与网格物理(CA、气压、热、化学).md`（备选短名 `19-元素与网格物理-CA-气压-热-化学.md`）
  - 20 → `20-内容数据大全-生物图鉴与交互规则(数百种生物、几万条规则).md`（备选短名 `20-内容数据大全-生物图鉴与交互规则.md`，并保留括号说明在正文头）
- **受影响引用（全量 grep 结果：50 个文件命中旧名串；排除 repos/reports/web_refs/prototype）**：
  - 状态/脚本：`workspace/state/blueprint.json`（`planned_new_chapters` 19/20 `file` 字段）；`workspace/tmp_r2/a01…a17.json`（14 个临时快照，可忽略/清理；`r1_chapters.json` 未命中）。
  - 草案正文/笔记：`00-总纲要.md`（§3 引言 + §3.1 两行 + `O-00-02`）、`00-总纲要.fusion-notes.md`、`18-启动提示词.md`、`19-元素与网格物理(CA/气压/热/化学).md`（自身头注/形态说明）、`19-…fusion-notes.md`、`20-内容数据大全…(数百种生物/几万条规则).md`、`20-…fusion-notes.md`、`26-Demo与逻辑验证用例集.fusion-notes.md`（26 主文未命中）、`27-术语表与决策记录索引.md`（CH19/CH20 链接）。
  - blueprint：`R1_CHAPTER_BRIEFS.md`、`r1-changes/CH-19.md`、`CH-20.md`、`INBOX.md`、`research-content-creature-rules.md`、`research-worldgen-climate-gridphysics.md`、`ext-research-ai-pixel-art-2d-presentation.md`。
  - ideas：`synthesis/ideas/I-02-tiny-decision-models/debate.md`、`I-03-content-api-system/debate.md`。
  - QA/历史报告（建议不追改，仅注历史）：`R1_CHANGES_CONSOLIDATED.md`、`blueprint-audit-r1/r2/r3.{json,md}`、`blueprint-audit-r2-notes.md`、`docs-index-maintenance.md`、`fix-wave34-batch-log.md`、`impl-review-i1-wbelem.md`、`impl-review-i3-wbai.md`、`r2-early-review-27.md`、`r2-early-review-wave34*.md`。
  - **未命中（无需改）**：`17-参考资料与学习清单.md`、`26-Demo与逻辑验证用例集.md`、`synthesis/volumes/EXTRA_INDEX.md`、`CHANGES-R1.md`、`CONTRACTS-R0.md`、`SHARED_CONTEXT.md`。
  - `workspace/scripts/audit_blueprint.mjs` 自身不含硬编码 19/20 文件名（按 blueprint.json 解析）→ 改 blueprint.json + 移文件即可。
- **风险**：① 改名后 27 的 `CH19/CH20` 链接、00 的 2 行链接、20 章自身头注与 fusion-notes 会断，须同批复改；② 历史 QA / audit r1–r3 报告内旧路径字符串失效（历史快照可保留原样）；③ Windows 长路径：新名去掉嵌套但括号+全角字符仍长，建议同时确认 git 配置 `core.quotepath` 不影响脚本读取（Node 读盘无碍）；④ 改名后必须重跑 `audit_blueprint.mjs` 并刷新 r4 快照；⑤ git 历史重命名可由主进程一次 `git mv`/删除旧目录提交（子进程不碰 git）。建议主进程裁决选「全角顿号」全长名或短名。

### 4.2 `IMPLEMENTATION_PHASE_PLAN.md` / `COLLAB_WORKFLOW.md` 过时文本清单
- `synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md`：
  - L3：`子进程按任务书在该目录内读写` → 现行为 worktree 隔离（`game-worktrees/<task-id>`，`feat/<task-id>`），子进程不推不合。
  - L4：`启动条件…在飞/落盘中` 历史表述（可保留为历史，建议注「已满足」）。
  - L8：`备份远程：https://github.com/inliver233/new-worldbox-blue.git 的 game 分支（…token 不落盘）` → 实际独立仓库 `https://github.com/inliver233/new-worldbox-game.git` 的 `main` 分支；token 存于仓库外 `E:/新worldbox项目调查/.secrets/gh_token.txt`（+ 环境变量 GH_TOKEN；仓库内仍不落盘）。
  - L10：crate 规划仅列 10 个（`wb_core…wb_headless`），与 R0 v0.3.1 `C-03/CRATE-01..14`（13 active+1 reserved）口径；建议改引 R0 不复制清单。
  - L12：`禁止 unsafe（除非评审批准 + 注释说明）` → 现行 `#![forbid(unsafe_code)]`（review 口径）。
  - L13：`推送到 game 分支` → 推 `new-worldbox-game` 的 `main`（+ tag）。
  - L21：`500 生物/5,000 规则基准` → M-01 口径（C0/C1/C2 40/150/300+；规则 20k–50k，C2 ≥10k/20k 达标线）。
  - L22：`V1–V3 Demo 化测试`、L25：`V1–V6 Demo 通过；M0–M6 门禁` → 16 §1.6 现行 `V0–V4`、`M0–M9/C1–C6/A1–A3/V0–V4`。
  - 并发上限 32：**两文件均无「32/20–32」字样**（并发口径仅在 00 §6.3、16 §1.5、18 §1.2，统一为「实现期 ≤3；调研/融合期 20–32」）；无需在 PLAN/COLLAB 改 32，只建议加一句引 00 §6。
- `synthesis/blueprint/COLLAB_WORKFLOW.md`：
  - L10 表格：GitHub 分支 `new-worldbox-blue` 的 `game` 分支（orphan） → `new-worldbox-game` 的 `main` 分支（§六 已更新，§一 表格滞后）。
  - L11：`合并后由主进程推 game` → `推 main`。
  - L15 推送命令：`…new-worldbox-blue.git main:game --tags` → `…new-worldbox-game.git main --tags`（或用 `workspace/scripts/push_game_github.sh`）。
  - L23：`推送 game 分支 + 里程碑 tag` → `推 main`。
  - L26：`DEMO_VALIDATION_PLAN 的 V1–V6` → `V0–V4`（旧编号）。
  - L48：`推 game 分支` → `推 main`。
  - L3 `最后更新 2026-12-17` 与 §六 2026-12-17 更新并存，建议合并版本日期。
  - 同样无并发 32 过时文本。

---

## §5 可机械修复项（≤20；仅列建议，未应用）

> 说明：本组为只读审校，**未改任何文件**。以下为安全机械修（不涉及裁决；O 编号保留）。带行号的按本轮实读确认；`§` 表示表中行/段内唯一字串、执行时以 `grep -n` 定位。

| # | 文件:行 | 旧 → 新 | 依据 |
|---:|---|---|---|
| 1 | `COLLAB_WORKFLOW.md:10` | `new-worldbox-blue` 的 `game` 分支（与 `main` 无共同历史，orphan 推送） → `new-worldbox-game` 的 `main` 分支 | §六 L54–56 |
| 2 | `COLLAB_WORKFLOW.md:11` | `合并后由主进程推 game` → `合并后由主进程推 main` | 同上 |
| 3 | `COLLAB_WORKFLOW.md:15` | `https://x-access-token:${GH_TOKEN}@github.com/inliver233/new-worldbox-blue.git main:game --tags` → `…new-worldbox-game.git main --tags`（或用 `push_game_github.sh`） | §六 L55 |
| 4 | `COLLAB_WORKFLOW.md:23` | `推送 game 分支 + 里程碑 tag` → `推送 main 分支 + 里程碑 tag` | §六 |
| 5 | `COLLAB_WORKFLOW.md:26` | `DEMO_VALIDATION_PLAN 的 V1–V6` → `V0–V4` | 16 §1.6 / M-08-1 |
| 6 | `COLLAB_WORKFLOW.md:48` | `推 game 分支` → `推 main 分支` | §六 |
| 7 | `IMPLEMENTATION_PHASE_PLAN.md:8` | `备份远程：…new-worldbox-blue.git 的 game 分支（…token 不落盘）` → `远程：…new-worldbox-game.git 的 main 分支（token 在仓库外 .secrets/gh_token.txt，不写入仓库/日志/.git/config）` | §六 / CLAUDE.md §九 |
| 8 | `IMPLEMENTATION_PHASE_PLAN.md:13` | `推送到 game 分支` → `推送 main（new-worldbox-game）` | 同上 |
| 9 | `IMPLEMENTATION_PHASE_PLAN.md:3` | `子进程按任务书在该目录内读写` → `子进程在 game-worktrees/<task-id> worktree 内读写` | 00 §6.3 / COLLAB §一 |
| 10 | `IMPLEMENTATION_PHASE_PLAN.md:22,25` | `V1–V3 Demo` / `V1–V6 Demo 通过；M0–M6 门禁` → `V0–V4` / `V0–V4 + M0–M9/C1–C6/A1–A3` | 16 §1.6 |
| 11 | `IMPLEMENTATION_PHASE_PLAN.md:21` | `500 生物/5,000 规则基准` → `C2 容量基准（物种 300+、可求值规则 ≥10k，达标线 20k）` | M-01 |
| 12 | `IMPLEMENTATION_PHASE_PLAN.md:12` | `禁止 unsafe（除非评审批准 + 注释说明）` → `#![forbid(unsafe_code)]` | review 口径 / §7 |
| 13 | `00-总纲要.md` §3.2 QA 行 | `blueprint-audit-r1/r2` → `blueprint-audit-r1/r2/r3`；`CONTRACTS-R0.md`（v0.3）→（v0.3.1） | 盘上现状 |
| 14 | `00-总纲要.md` §3.2 研究稿行 | `11 份扩展调研` → `12 份扩展调研（+ art-baseline-research.md）` | `ls synthesis/blueprint/ext-research-*.md` |
| 15 | `17-参考资料与学习清单.md` §2.3/§3.3 | `10 份 ext-research-*.md` → `12 份`；`CONTRACTS-R0.md（v0.2 19:11 终稿）` → `v0.3.1` | 盘上现状 |
| 16 | `17-参考资料与学习清单.md` §2.4 / §3.4 | `notes/（8 篇草稿）` / `8 篇草稿` → `14 篇` | EXTRA_INDEX 22 条 |
| 17 | `17-参考资料与学习清单.md` §3.3 | `prototype-results.md（+ -save.md/-ai.md/-weather-elem.md…）` → `prototype-results*.md`（10 份明细） | `ls synthesis/blueprint/prototype-results*` |
| 18 | `27-术语表与决策记录索引.md` §3.2 CH19/CH20 链接 | `19-元素与网格物理(CA/气压/热/化学).md` → 新平铺名（待 §4 改名裁决后同批） | §4.1 |
| 19 | `27-术语表与决策记录索引.md` §5 GAP-21 说明 | `7 研究稿+4 扩展调研` → `7 研究稿+12 扩展调研` | 现计数 |
| 20 | `synthesis/blueprint/TOOLCHAIN_DECISIONS.md` 新增登记行 | 在 00 §3.2 / 17 §2.4 加一行（非替换；见 §2.2-1） | 索引覆盖缺口 |

> 未列入机械修（需 owner 判断/裁决）：17 的 CONTRACTS-R0 行数/版本细目复核、00 §3.1 27 行状态（写「在飞（未落盘）」与 §3 引言「27 已落盘 v0.1」自相矛盾——建议 owner 改状态）、27 T-13 hash 口径（V-38）、T-277 `PixelPerfect`、T-269「第七类原型戳」、T-03/C-26 措辞。

---

## §6 待裁决

1. **D-F1 嵌套章改名**（§4.1）：选全长名（全角顿号）或短名；何时执行 `git mv`；历史 QA 报告是否保留旧路径不追改；是否同批更新 `EXTRA_INDEX`。
2. **D-F2 索引登记策略**：00 §3.2/17 §2.4/§3.3 补全（`TOOLCHAIN_DECISIONS`、r0-v03/v031-changes、CONTENT_ONBOARDING_TUTORIAL、3 份新 ext-research、7 份 prototype-results 明细、QA 通配）vs 新建 `synthesis/blueprint/INDEX.md` + `synthesis/qa/README.md`（推荐后者降低 00/17 膨胀）。
3. **D-F3 Q/A 与 blueprint 文档的 owner 归属**：建议主进程统一维护；本组只读未改 `SHARED_CONTEXT §2`/`MASTER_OUTLINE`。
4. **D-F4 27 残余一致性**：T-13 `world_hash` 口径（V-38，与 M-09 冲突，交 27 owner）；T-03/C-26「16B/18B」措辞；GAP-21 旧计数；T-277/T-269 术语名与正文对齐；00 §3.1 27 状态「在飞」刷新。
5. **D-F5 `r1-open-items-triage.md` 过期标注**：建议在 triage 头部加一行「M-09 已整体采纳 T-01…T-32，以 SHARED_CONTEXT §12 为准」，避免后续误读；不重写历史报告。
6. **D-F6 audit 脚本输出路径/标题硬编码 r1**：建议主进程加 `--out-prefix`/`--out-dir` 与标题参数（本组以临时副本规避，未改脚本）；r3.md 内部标题仍「R1 / blueprint-audit-r1」。

---

## §7 未完成项（因主进程收尾通知中断）

1. `npm run verify-notes`、themes/volumes notes verify 未运行（只读门禁结果缺）。
2. （已补：后台 grep 在收尾后返回，50 个旧名命中文件已回填 §4.1；不阻断结论。）
3. §5 机械修复仅为建议清单，**未应用**；§6 裁决未执行。
4. 27 T159–T280「owner 章缺用」仅自动+抽查（T189/T248/T252/T260/T269/T277 已人工复核），其余 116 条以标识符 grep 为准（对组合词条做了人工复核）。
5. `r1-open-items-triage` 与 27 的 GAP/C 逐条对比以 27 现行文为主，未回读 16/13 章最新落盘的 open 表逐条核对（非本组主范围）。

*本报告为只读审校产物；`blueprint-audit-r3.{json,md}` 已落盘且 r1/r2 未被覆盖。*
