# VERIFY_ALL 统一门禁状态报告

> 生成时间：`2026-12-17T12:48:11.911Z`｜模式：**full**（full）｜总耗时：**43.6 s**
> 入口：`node workspace/scripts/verify_all.mjs`｜工作根：`E:\新worldbox项目调查\参考项目`｜Node v24.11.1 / win32-x64
> 只读声明：本脚本不修改 `workspace/state/*`、`reports/`、`synthesis/` 既有内容；仅写本报告、`verify_all_status.json` 与 `verify_all.log`。

## 1. 总览

| 指标 | 值 |
|---|---:|
| 检查项总数 | 28 |
| PASS | 21 |
| FAIL | 1 |
| WARN | 6 |
| SKIP | 0 |
| 门禁结论 | **FAIL**（FAIL=0 通过；WARN/SKIP 仅提示） |

## 2. 检查明细

| # | 检查项 | 结果 | 计数 | 耗时 | 证据/备注 |
|---:|---|---|---|---:|---|
| 1 | `notes.agents.tree` — 决策库 .agents/notes — tree 校验 | **PASS** | 23 notes | 5.14s | ok: 23 note(s) tree and relative links verified |
| 2 | `notes.agents.format` — 决策库 .agents/notes — format 校验 | **PASS** | 23 notes | 4.18s | ok: 23 note(s) verified |
| 3 | `notes.agents.archived` — 决策库 .agents/notes — archived 校验 | **PASS** | 0 notes | 4.41s | ok: 0 archived note(s) verified, 0 seal(s) in manifest |
| 4 | `notes.themes.tree` — 专题 synthesis/themes/notes — tree 校验 | **PASS** | 20 notes | 9.26s | ok: 20 note(s) tree and relative links verified |
| 5 | `notes.themes.format` — 专题 synthesis/themes/notes — format 校验 | **PASS** | 20 notes | 3.76s | ok: 20 note(s) verified |
| 6 | `notes.themes.archived` — 专题 synthesis/themes/notes — archived 校验 | **PASS** | 0 notes | 4.07s | ok: 0 archived note(s) verified, 0 seal(s) in manifest |
| 7 | `notes.volumes.tree` — 分册 synthesis/volumes/notes — tree 校验 | **PASS** | 14 notes | 3.75s | ok: 14 note(s) tree and relative links verified |
| 8 | `notes.volumes.format` — 分册 synthesis/volumes/notes — format 校验 | **PASS** | 14 notes | 2.96s | ok: 14 note(s) verified |
| 9 | `notes.volumes.archived` — 分册 synthesis/volumes/notes — archived 校验 | **PASS** | 0 notes | 3.57s | ok: 0 archived note(s) verified, 0 seal(s) in manifest |
| 10 | `audit.blueprint` — audit_blueprint.mjs --strict --json（28 章机械审计） | **PASS** | E0/W247 | 0.69s | exit=0 chapters=28/28 missing=0 words_below_min=0 header_ok=28 sections_ok=28 terms_forbidden=0 anchors_invalid=0/428 links_broken=0 crossrefs_broken=0 cgap=174/174 not_found_as_fact=0 unstamped=7411 |
| 11 | `audit.reports` — audit_reports.mjs（43 目标 REPORT/SUMMARY 机械审查） | **WARN** | 37/43 ok | 0.33s | total=43 ok=37 warn=6; warn: 20-powder-toy, 23-thrive, w01-gleba-itch, w03-keeperrl-wiki, w04-widelands-site, w05-ss14-docs-site |
| 12 | `audit.deep` — audit_deep.mjs（43 目标深度产物审查） | **WARN** | 35/43 ok | 1.10s | rows=43 ok=35 warn=8 |
| 13 | `state.json.themes` — workspace/state/themes.json 可解析 + 顶层结构 | **PASS** | themes=20 | 0.00s | themes=20 |
| 14 | `state.json.volumes` — workspace/state/volumes.json 可解析 + 顶层结构 | **PASS** | volumes=7 | 0.00s | volumes=7 |
| 15 | `state.json.ideas` — workspace/state/ideas.json 可解析 + 顶层结构 | **PASS** | ideas=6 | 0.00s | ideas=6 (I-01,I-02,I-03,I-04,I-05,I-06) |
| 16 | `state.json.probes` — workspace/state/probes.json 可解析 + 顶层结构 | **PASS** | probes=151 | 0.00s | probes=151 done=109 |
| 17 | `state.json.blueprint` — workspace/state/blueprint.json 可解析 + 顶层结构 | **PASS** | phases=6 | 0.00s | phases=6 planned_new_chapters=9 draft_dir=从零开始的全新worldbox文档大全（也是最初的草案） |
| 18 | `state.json.r1_chapters` — workspace/state/r1_chapters.json 可解析 + 顶层结构 | **PASS** | entries=25 | 0.00s | wave1=6 wave2=9 wave3=4 wave4=6 all_done=true |
| 19 | `state.json.ext_sources` — workspace/state/ext_sources.json 可解析 + 顶层结构 | **PASS** | categories=4 | 0.00s | categories=4 items=0 |
| 20 | `state.csv.directives` — workspace/state/directives.csv 表头/行数/列数 | **WARN** | rows=34 | 0.00s | rows=34 header=6 cols; 15/34 行列数≠表头(6)，如行 22,24,26,28,30,32,34,36… |
| 21 | `state.csv.tasks` — workspace/state/tasks.csv 表头/行数/列数 | **PASS** | rows=47 | 0.00s | rows=47 header=8 cols ok |
| 22 | `state.csv.impl_tasks` — workspace/state/impl_tasks.csv 表头/行数/列数 | **WARN** | rows=32 | 0.00s | rows=32 header=7 cols; 21/32 行列数≠表头(7)，如行 12,13,14,15,16,17,18,19… |
| 23 | `dir.qa_core` — synthesis/qa 关键报告存在性 | **PASS** | 11/11 | 0.00s | 全部存在（11 份） |
| 24 | `dir.r2_deliverables` — synthesis/qa R2 交付物（R2_ISSUES/各组报告/SUMMARY/ACCEPTANCE） | **WARN** | 0/9 | 0.00s | 未落盘（9）：R2_ISSUES.csv, R2_ISSUES.jsonl, R2-A-contract-report.md, R2-B-flow-report.md, R2-C-perf-det-report.md, R2-D-content-art-report.md, R2-E-implementation-report.md, R2_ACCEPTANCE.md, R2_SUMMARY.md |
| 25 | `dir.ideas_verdicts` — synthesis/ideas/I-0*/verdict.md 存在性 | **FAIL** | 6/7 | 0.00s | 缺失 verdict.md：I-07-world-seed-dsl |
| 26 | `dir.contracts_r0` — synthesis/blueprint/CONTRACTS-R0.md 版本头 | **PASS** | v0.3.1 | 0.00s | v0.3.1（2026-12-18） |
| 27 | `dir.prototype` — prototype/ 原型目录列表 | **PASS** | 18 dirs | 0.00s | ai-bench, artqa-pipeline, content-schema, economy-bench, ecosystem-bench, lod-catchup-bench, mini-sim-demo, multiscale-pyramid, net-loopback-bench, path-bench, pixelfx-demo, render-demo, save-bench, script-bench, sim-core, time-machine-branch, weather-elem-bench, worldgen-bench |
| 28 | `docs.links_spotcheck` — 文档链接抽检（草案/blueprint/qa/ideas/themes/volumes 相对 .md 链接） | **WARN** | checked=116 broken=7 | 0.30s | files=310/310 checked=116 broken=7; synthesis/qa/fix-r2-batch-log.md -> ../research/current-architecture.md; synthesis/qa/fix-r2-batch-log.md -> ../industry.md; synthesis/qa/fix-r2-batch-log.md -> ../research/politics-research.md; synthesis/qa/fix-r2-batch-log.md -> ../simulatio… |

## 3. 失败 / 警告项与可安全机械修复建议（未自动修改）

| 检查项 | 结果 | 证据 | 建议修法（未自动改） |
|---|---|---|---|
| `audit.reports` | **WARN** | total=43 ok=37 warn=6; warn: 20-powder-toy, 23-thrive, w01-gleba-itch, w03-keeperrl-wiki, w04-widelands-site, w05-ss14-docs-site | 运行 `node workspace/scripts/audit_reports.mjs` 查看逐项；补齐/修订未达标报告（字数下限/必备章节/SUMMARY） |
| `audit.deep` | **WARN** | rows=43 ok=35 warn=8 | 运行 `node workspace/scripts/audit_deep.mjs` 查看逐项（REPORT 字数/READING_LOG/ESSENCE/APPENDIX/notes 深度产物）；网页类目标为统计口径差异时登记豁免 |
| `state.csv.directives` | **WARN** | rows=34 header=6 cols; 15/34 行列数≠表头(6)，如行 22,24,26,28,30,32,34,36… | 手工/脚本修正 workspace/state/directives.csv：字段含逗号请加双引号、补缺失列或删多余逗号（行 22,24,26,28,30,32,34,36）；本脚本只读不自动改 |
| `state.csv.impl_tasks` | **WARN** | rows=32 header=7 cols; 21/32 行列数≠表头(7)，如行 12,13,14,15,16,17,18,19… | 手工/脚本修正 workspace/state/impl_tasks.csv：字段含逗号请加双引号、补缺失列或删多余逗号（行 12,13,14,15,16,17,18,19）；本脚本只读不自动改 |
| `dir.r2_deliverables` | **WARN** | 未落盘（9）：R2_ISSUES.csv, R2_ISSUES.jsonl, R2-A-contract-report.md, R2-B-flow-report.md, R2-C-perf-det-report.md, R2-D-content-art-report.md, R2-E-implementation-report.md, R2_ACCEPTANCE.md, R2_SUMMARY.md | R2 审校产出进行中：完成后重跑本脚本；若已归档到其他路径，更新 QA_R2_DELIVERABLES 清单 |
| `dir.ideas_verdicts` | **FAIL** | 缺失 verdict.md：I-07-world-seed-dsl | 补齐 synthesis/ideas/I-07-world-seed-dsl/verdict.md |
| `docs.links_spotcheck` | **WARN** | files=310/310 checked=116 broken=7; synthesis/qa/fix-r2-batch-log.md -> ../research/current-architecture.md; synthesis/qa/fix-r2-batch-log.md -> ../industry.md; synthesis/qa/fix-r2-batch-log.md -> ../research/politics-r… | 修复/移除断链（历史日志中的相对链接改绝对仓库路径或纯文本）：synthesis/qa/fix-r2-batch-log.md |

## 4. 与上次运行差异

首次运行（无历史 `verify_all_status.json`），本次结果作为基线。

## 5. 日志与复现

- 原始命令输出：`synthesis/qa/verify_all.log`
- 机器可读状态：`synthesis/qa/verify_all_status.json`
- 复现：`node workspace/scripts/verify_all.mjs`（快速：`--fast`；自定义 JSON 路径：`--out <file>`；只读调试：`--no-write`）

