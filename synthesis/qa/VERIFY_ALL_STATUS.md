# VERIFY_ALL 统一门禁状态报告

> 生成时间：`2026-12-17T14:24:32.960Z`｜模式：**full**（full）｜cargo 门禁：关（--with-cargo 启用）｜总耗时：**64.6 s**
> 入口：`node workspace/scripts/verify_all.mjs`｜工作根：`E:\新worldbox项目调查\参考项目`｜Node v24.11.1 / win32-x64
> 只读声明：本脚本不修改 `workspace/state/*`、`reports/`、`synthesis/` 既有内容；仅写本报告、`verify_all_status.json` 与 `verify_all.log`。

## 1. 总览

| 指标 | 值 |
|---|---:|
| 检查项总数 | 36 |
| PASS | 24 |
| FAIL | 0 |
| WARN | 8 |
| SKIP | 4 |
| 门禁结论 | **PASS**（FAIL=0 通过；WARN/SKIP 仅提示） |

## 2. 检查明细

| # | 检查项 | 结果 | 计数 | 耗时 | 证据/备注 |
|---:|---|---|---|---:|---|
| 1 | `notes.agents.tree` — 决策库 .agents/notes — tree 校验 | **PASS** | 23 notes | 5.61s | ok: 23 note(s) tree and relative links verified |
| 2 | `notes.agents.format` — 决策库 .agents/notes — format 校验 | **PASS** | 23 notes | 4.78s | ok: 23 note(s) verified |
| 3 | `notes.agents.archived` — 决策库 .agents/notes — archived 校验 | **PASS** | 0 notes | 5.46s | ok: 0 archived note(s) verified, 0 seal(s) in manifest |
| 4 | `notes.themes.tree` — 专题 synthesis/themes/notes — tree 校验 | **PASS** | 20 notes | 7.51s | ok: 20 note(s) tree and relative links verified |
| 5 | `notes.themes.format` — 专题 synthesis/themes/notes — format 校验 | **PASS** | 20 notes | 5.30s | ok: 20 note(s) verified |
| 6 | `notes.themes.archived` — 专题 synthesis/themes/notes — archived 校验 | **PASS** | 0 notes | 4.75s | ok: 0 archived note(s) verified, 0 seal(s) in manifest |
| 7 | `notes.volumes.tree` — 分册 synthesis/volumes/notes — tree 校验 | **PASS** | 14 notes | 9.89s | ok: 14 note(s) tree and relative links verified |
| 8 | `notes.volumes.format` — 分册 synthesis/volumes/notes — format 校验 | **PASS** | 14 notes | 6.67s | ok: 14 note(s) verified |
| 9 | `notes.volumes.archived` — 分册 synthesis/volumes/notes — archived 校验 | **PASS** | 0 notes | 5.75s | ok: 0 archived note(s) verified, 0 seal(s) in manifest |
| 10 | `audit.blueprint` — audit_blueprint.mjs --strict --json（28 章机械审计） | **PASS** | E0/W255 | 1.45s | exit=0 chapters=28/28 missing=0 words_below_min=0 header_ok=28 sections_ok=28 terms_forbidden=0 anchors_invalid=0/457 links_broken=0 crossrefs_broken=0 cgap=174/174 not_found_as_fact=0 unstamped=7499 |
| 11 | `audit.reports` — audit_reports.mjs（43 目标 REPORT/SUMMARY 机械审查） | **WARN** | 37/43 ok | 0.51s | total=43 ok=37 warn=6; warn: 20-powder-toy, 23-thrive, w01-gleba-itch, w03-keeperrl-wiki, w04-widelands-site, w05-ss14-docs-site |
| 12 | `audit.deep` — audit_deep.mjs（43 目标深度产物审查） | **WARN** | 35/43 ok | 2.79s | rows=43 ok=35 warn=8 |
| 13 | `state.json.themes` — workspace/state/themes.json 可解析 + 顶层结构 | **PASS** | themes=20 | 0.00s | themes=20 |
| 14 | `state.json.volumes` — workspace/state/volumes.json 可解析 + 顶层结构 | **PASS** | volumes=7 | 0.00s | volumes=7 |
| 15 | `state.json.ideas` — workspace/state/ideas.json 可解析 + 顶层结构 | **PASS** | ideas=9 | 0.00s | ideas=9 (I-01,I-02,I-03,I-04,I-05,I-06,I-07,I-08,I-09) |
| 16 | `state.json.probes` — workspace/state/probes.json 可解析 + 顶层结构 | **PASS** | probes=172 | 0.00s | probes=172 done=143 |
| 17 | `state.json.blueprint` — workspace/state/blueprint.json 可解析 + 顶层结构 | **PASS** | phases=6 | 0.00s | phases=6 planned_new_chapters=9 draft_dir=从零开始的全新worldbox文档大全（也是最初的草案） |
| 18 | `state.json.r1_chapters` — workspace/state/r1_chapters.json 可解析 + 顶层结构 | **PASS** | entries=25 | 0.00s | wave1=6 wave2=9 wave3=4 wave4=6 all_done=true |
| 19 | `state.json.ext_sources` — workspace/state/ext_sources.json 可解析 + 顶层结构 | **PASS** | categories=4 | 0.00s | categories=4 items=1 |
| 20 | `state.csv.directives` — workspace/state/directives.csv 表头/行数/列数 | **PASS** | rows=42 | 0.00s | rows=42 header=6 cols ok |
| 21 | `state.csv.tasks` — workspace/state/tasks.csv 表头/行数/列数 | **PASS** | rows=47 | 0.00s | rows=47 header=8 cols ok |
| 22 | `state.csv.impl_tasks` — workspace/state/impl_tasks.csv 表头/行数/列数 | **PASS** | rows=38 | 0.00s | rows=38 header=9 cols ok |
| 23 | `dir.qa_core` — synthesis/qa 关键报告存在性 | **PASS** | 11/11 | 0.00s | 全部存在（11 份） |
| 24 | `dir.r2_deliverables` — synthesis/qa R2 交付物（R2_ISSUES/各组报告/SUMMARY/ACCEPTANCE） | **WARN** | 0/9 | 0.00s | 未落盘（9）：R2_ISSUES.csv, R2_ISSUES.jsonl, R2-A-contract-report.md, R2-B-flow-report.md, R2-C-perf-det-report.md, R2-D-content-art-report.md, R2-E-implementation-report.md, R2_ACCEPTANCE.md, R2_SUMMARY.md |
| 25 | `dir.ideas_verdicts` — synthesis/ideas/I-0*/verdict.md 存在性 | **PASS** | 9/9 | 0.00s | I-01, I-02, I-03, I-04, I-05, I-06, I-07, I-08, I-09 均有 verdict.md |
| 26 | `dir.contracts_r0` — synthesis/blueprint/CONTRACTS-R0.md 版本头 | **PASS** | v0.3.2 | 0.00s | v0.3.2（2026-12-18） |
| 27 | `dir.prototype` — prototype/ 原型目录列表 | **PASS** | 19 dirs | 0.00s | ai-bench, artqa-pipeline, content-schema, creature-interaction-lab, economy-bench, ecosystem-bench, lod-catchup-bench, mini-sim-demo, multiscale-pyramid, net-loopback-bench, path-bench, pixelfx-demo, render-demo, save-bench, script-bench, sim-core, time-machine-branch, weather-elem-bench, worldgen-… |
| 28 | `docs.links_spotcheck` — 文档链接抽检（草案/blueprint/qa/ideas/themes/volumes 相对 .md 链接） | **WARN** | checked=123 broken=8 | 0.80s | files=423/423 checked=123 broken=8; synthesis/qa/fix-r2-0026-log.md -> 27-术语表与决策记录索引.md; synthesis/qa/fix-r2-batch-log.md -> ../research/current-architecture.md; synthesis/qa/fix-r2-batch-log.md -> ../industry.md; synthesis/qa/fix-r2-batch-log.md -> ../research/politics-research… |
| 29 | `arch.layering` — check_layering.mjs（game 仓依赖方向/环/unsafe/空壳边/同名类型/度量） | **WARN** | P0=0 WARN=61 | 3.14s | status=WARN P0=0 WARN=61 crates=13 loc=165183 pub=8887 unsafe=0 hollow=15 dupTypes=25 oversized=71 unwrap=2 expect=18 panic=2 todo=72 head=1a8754d18 |
| 30 | `docs.contracts_refs` — 契约引用存在性（草案/专题/分册 C-0x/FAMILY-NN ∈ CONTRACTS-R0.md） | **WARN** | tokens=3093 unresolved=4 | 0.13s | files=92 r0_tokens=267 tokens=3093 unresolved=4; 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.fusion-notes.md:287:C-02/SAVE-04, 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:32:C-02/SAVE-04, synthesis/volumes/07-engineering-pitfalls-project-matrix.md:965:C-02/ENG-06, synthesis/volumes/07-engineering-pitfalls-proje… |
| 31 | `state.ideas_sync` — IDEAS 状态一致（ideas.json ↔ verdict.md ↔ IDEAS_REGISTRY.md） | **WARN** | ideas=9 verdicts=9/9 mismatch=3 | 0.01s | ideas=9 verdicts=9 dirs=9 registry_rows=3 mismatches=3; IDEAS_REGISTRY.md 仅 3 行 < ideas.json 9 条; IDEAS_REGISTRY I-01 仍为 open，ideas.json 为 adopted_B; IDEAS_REGISTRY I-02 仍为 open，ideas.json 为 adopted_B0 |
| 32 | `docs.extra_index_counts` — EXTRA_INDEX 声明字数 vs 实测（themes/volumes，±35% 阈值） | **WARN** | entries=50 mismatches=6 | 0.07s | indexes=2 entries=50 mismatches=6; 2026-12-17-theme-20-engineering-pitfalls-community.md: 中文字 声明≈2400 实测=3537 (偏差 47%); 2026-12-17-theme-16-social-simulation-narrative.md: 中文字 声明≈5900 实测=3147 (偏差 47%); 15-combat-health-items-building.appendix.md: 中文字 声明≈4600 实测=2531 (偏差 45%); 15-combat-health-items… |
| 33 | `cargo.fmt` — game: cargo fmt --all -- --check | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |
| 34 | `cargo.clippy` — game: cargo clippy --workspace --all-targets --locked -- -D warnings | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |
| 35 | `cargo.test` — game: cargo test --workspace --locked | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |
| 36 | `cargo.doc` — game: RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |

## 3. 失败 / 警告项与可安全机械修复建议（未自动修改）

| 检查项 | 结果 | 证据 | 建议修法（未自动改） |
|---|---|---|---|
| `audit.reports` | **WARN** | total=43 ok=37 warn=6; warn: 20-powder-toy, 23-thrive, w01-gleba-itch, w03-keeperrl-wiki, w04-widelands-site, w05-ss14-docs-site | 运行 `node workspace/scripts/audit_reports.mjs` 查看逐项；补齐/修订未达标报告（字数下限/必备章节/SUMMARY） |
| `audit.deep` | **WARN** | rows=43 ok=35 warn=8 | 运行 `node workspace/scripts/audit_deep.mjs` 查看逐项（REPORT 字数/READING_LOG/ESSENCE/APPENDIX/notes 深度产物）；网页类目标为统计口径差异时登记豁免 |
| `dir.r2_deliverables` | **WARN** | 未落盘（9）：R2_ISSUES.csv, R2_ISSUES.jsonl, R2-A-contract-report.md, R2-B-flow-report.md, R2-C-perf-det-report.md, R2-D-content-art-report.md, R2-E-implementation-report.md, R2_ACCEPTANCE.md, R2_SUMMARY.md | R2 审校产出进行中：完成后重跑本脚本；若已归档到其他路径，更新 QA_R2_DELIVERABLES 清单 |
| `docs.links_spotcheck` | **WARN** | files=423/423 checked=123 broken=8; synthesis/qa/fix-r2-0026-log.md -> 27-术语表与决策记录索引.md; synthesis/qa/fix-r2-batch-log.md -> ../research/current-architecture.md; synthesis/qa/fix-r2-batch-log.md -> ../industry.md; synth… | 修复/移除断链（历史日志中的相对链接改绝对仓库路径或纯文本）：synthesis/qa/fix-r2-0026-log.md, synthesis/qa/fix-r2-batch-log.md |
| `arch.layering` | **WARN** | status=WARN P0=0 WARN=61 crates=13 loc=165183 pub=8887 unsafe=0 hollow=15 dupTypes=25 oversized=71 unwrap=2 expect=18 panic=2 todo=72 head=1a8754d18 | 仅 WARN（空壳边/同名类型/超大文件/panic 面等架构债，非阻断）：运行 `node workspace/scripts/check_layering.mjs` 查看逐项与基线对比，按巡检排期整改 |
| `docs.contracts_refs` | **WARN** | files=92 r0_tokens=267 tokens=3093 unresolved=4; 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.fusion-notes.md:287:C-02/SAVE-04, 从零开始的全新worldbox文档大全（也是最初的草案）/00-总纲要.md:32:C-02/SAVE-04, synthesis/volumes/07-engineering-pitfalls-pr… | 在 CONTRACTS-R0.md 补齐/更正被引用的契约 ID，或修正文档错引（未解析：C-02/SAVE-04, C-02/ENG-06）；`--strict-docs` 可将其升级为 FAIL |
| `state.ideas_sync` | **WARN** | ideas=9 verdicts=9 dirs=9 registry_rows=3 mismatches=3; IDEAS_REGISTRY.md 仅 3 行 < ideas.json 9 条; IDEAS_REGISTRY I-01 仍为 open，ideas.json 为 adopted_B; IDEAS_REGISTRY I-02 仍为 open，ideas.json 为 adopted_B0 | 同步 ideas.json / verdict.md / IDEAS_REGISTRY.md：有 verdict 则 status 不为 exploring；登记表行数与状态随裁决更新（--strict-docs 可升级为 FAIL） |
| `docs.extra_index_counts` | **WARN** | indexes=2 entries=50 mismatches=6; 2026-12-17-theme-20-engineering-pitfalls-community.md: 中文字 声明≈2400 实测=3537 (偏差 47%); 2026-12-17-theme-16-social-simulation-narrative.md: 中文字 声明≈5900 实测=3147 (偏差 47%); 15-combat-health-… | 按实测更新 EXTRA_INDEX 声明字数，或在文件头注明「历史快照」；字数口径（中文字/总字符）与实测偏差应 ≤30% |

### SKIP 项说明

- `cargo.fmt`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）
- `cargo.clippy`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）
- `cargo.test`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）
- `cargo.doc`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）

## 4. 与上次运行差异

上次运行：`2026-12-17T14:19:50.484Z`｜无变化 36 项｜状态变化 0 项｜新增 0 项｜移除 0 项。

所有检查项状态与上次一致。

## 5. 日志与复现

- 原始命令输出：`synthesis/qa/verify_all.log`
- 机器可读状态：`synthesis/qa/verify_all_status.json`
- 复现：`node workspace/scripts/verify_all.mjs`（快速：`--fast`；自定义 JSON 路径：`--out <file>`；只读调试：`--no-write`）

