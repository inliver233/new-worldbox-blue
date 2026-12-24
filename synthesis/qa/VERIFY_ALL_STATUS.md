# VERIFY_ALL 统一门禁状态报告

> 生成时间：`2026-12-20T22:50:44.605Z`｜模式：**fast**（fast：跳过 archived notes / audit_reports / audit_deep / 链接抽检，对应项记 SKIP）｜cargo 门禁：关（--with-cargo 启用）｜总耗时：**22.3 s**
> 入口：`node workspace/scripts/verify_all.mjs --fast`｜工作根：`E:\新worldbox项目调查\参考项目`｜Node v24.11.1 / win32-x64
> 只读声明：本脚本不修改 `workspace/state/*`、`reports/`、`synthesis/` 既有内容；仅写本报告、`verify_all_status.json` 与 `verify_all.log`。

## 1. 总览

| 指标 | 值 |
|---|---:|
| 检查项总数 | 37 |
| PASS | 25 |
| FAIL | 0 |
| WARN | 2 |
| SKIP | 10 |
| 门禁结论 | **PASS**（FAIL=0 通过；WARN/SKIP 仅提示） |

## 2. 检查明细

| # | 检查项 | 结果 | 计数 | 耗时 | 证据/备注 |
|---:|---|---|---|---:|---|
| 1 | `notes.agents.tree` — 决策库 .agents/notes — tree 校验 | **PASS** | 27 notes | 3.35s | ok: 27 note(s) tree and relative links verified |
| 2 | `notes.agents.format` — 决策库 .agents/notes — format 校验 | **PASS** | 27 notes | 2.83s | ok: 27 note(s) verified |
| 3 | `notes.agents.archived` — 决策库 .agents/notes — archived 校验 | **SKIP** | — | 0.00s | fast 模式跳过（archived 校验）；完整模式运行 |
| 4 | `notes.themes.tree` — 专题 synthesis/themes/notes — tree 校验 | **PASS** | 20 notes | 2.96s | ok: 20 note(s) tree and relative links verified |
| 5 | `notes.themes.format` — 专题 synthesis/themes/notes — format 校验 | **PASS** | 20 notes | 3.06s | ok: 20 note(s) verified |
| 6 | `notes.themes.archived` — 专题 synthesis/themes/notes — archived 校验 | **SKIP** | — | 0.00s | fast 模式跳过（archived 校验）；完整模式运行 |
| 7 | `notes.volumes.tree` — 分册 synthesis/volumes/notes — tree 校验 | **PASS** | 14 notes | 3.17s | ok: 14 note(s) tree and relative links verified |
| 8 | `notes.volumes.format` — 分册 synthesis/volumes/notes — format 校验 | **PASS** | 14 notes | 3.30s | ok: 14 note(s) verified |
| 9 | `notes.volumes.archived` — 分册 synthesis/volumes/notes — archived 校验 | **SKIP** | — | 0.00s | fast 模式跳过（archived 校验）；完整模式运行 |
| 10 | `audit.blueprint` — audit_blueprint.mjs --strict --json（28 章机械审计） | **PASS** | E0/W255 | 0.98s | exit=0 chapters=28/28 missing=0 words_below_min=0 header_ok=28 sections_ok=28 terms_forbidden=0 anchors_invalid=0/457 links_broken=0 crossrefs_broken=0 cgap=174/174 not_found_as_fact=0 unstamped=7534 |
| 11 | `audit.reports` — audit_reports.mjs（43 目标 REPORT/SUMMARY 机械审查） | **SKIP** | — | 0.00s | fast 模式跳过；完整模式运行 |
| 12 | `audit.deep` — audit_deep.mjs（43 目标深度产物审查） | **SKIP** | — | 0.00s | fast 模式跳过；完整模式运行 |
| 13 | `state.json.themes` — workspace/state/themes.json 可解析 + 顶层结构 | **PASS** | themes=20 | 0.00s | themes=20 |
| 14 | `state.json.volumes` — workspace/state/volumes.json 可解析 + 顶层结构 | **PASS** | volumes=7 | 0.00s | volumes=7 |
| 15 | `state.json.ideas` — workspace/state/ideas.json 可解析 + 顶层结构 | **PASS** | ideas=13 | 0.00s | ideas=13 (I-01,I-02,I-03,I-04,I-05,I-06,I-07,I-08,I-09,I-10,I-11,I-12,I-13) |
| 16 | `state.json.probes` — workspace/state/probes.json 可解析 + 顶层结构 | **PASS** | probes=180 | 0.00s | probes=180 done=155 |
| 17 | `state.json.blueprint` — workspace/state/blueprint.json 可解析 + 顶层结构 | **PASS** | phases=6 | 0.00s | phases=6 planned_new_chapters=9 draft_dir=从零开始的全新worldbox文档大全（也是最初的草案） |
| 18 | `state.json.r1_chapters` — workspace/state/r1_chapters.json 可解析 + 顶层结构 | **PASS** | entries=25 | 0.00s | wave1=6 wave2=9 wave3=4 wave4=6 all_done=true |
| 19 | `state.json.ext_sources` — workspace/state/ext_sources.json 可解析 + 顶层结构 | **PASS** | categories=4 | 0.00s | categories=4 items=1 |
| 20 | `state.csv.directives` — workspace/state/directives.csv 表头/行数/列数 | **PASS** | rows=53 | 0.00s | rows=53 header=6 cols ok |
| 21 | `state.csv.tasks` — workspace/state/tasks.csv 表头/行数/列数 | **PASS** | rows=47 | 0.00s | rows=47 header=8 cols ok |
| 22 | `state.csv.impl_tasks` — workspace/state/impl_tasks.csv 表头/行数/列数 | **PASS** | rows=122 | 0.00s | rows=122 header=9 cols ok |
| 23 | `dir.qa_core` — synthesis/qa 关键报告存在性 | **PASS** | 11/11 | 0.00s | 全部存在（11 份） |
| 24 | `dir.r2_deliverables` — synthesis/qa R2 交付物（R2_ISSUES_REGISTRY/各组报告/signoff/closure） | **PASS** | 12/12 | 0.00s | 全部存在（12 份） |
| 25 | `dir.ideas_verdicts` — synthesis/ideas/I-0*/verdict.md 存在性 | **PASS** | 13/13 | 0.01s | I-01, I-02, I-03, I-04, I-05, I-06, I-07, I-08, I-09, I-10, I-11, I-12, I-13 均有 verdict.md |
| 26 | `dir.contracts_r0` — synthesis/blueprint/CONTRACTS-R0.md 版本头 | **PASS** | v0.3.2 | 0.00s | v0.3.2（2026-12-18） |
| 27 | `dir.prototype` — prototype/ 原型目录列表 | **PASS** | 19 dirs | 0.00s | ai-bench, artqa-pipeline, content-schema, creature-interaction-lab, economy-bench, ecosystem-bench, lod-catchup-bench, mini-sim-demo, multiscale-pyramid, net-loopback-bench, path-bench, pixelfx-demo, render-demo, save-bench, script-bench, sim-core, time-machine-branch, weather-elem-bench, worldgen-… |
| 28 | `docs.links_spotcheck` — 文档链接抽检（草案/blueprint/qa/ideas/themes/volumes 相对 .md 链接） | **SKIP** | — | 0.00s | fast 模式跳过；完整模式运行（30s 预算） |
| 29 | `arch.layering` — check_layering.mjs（game 仓依赖方向/环/unsafe/空壳边/同名类型/度量） | **WARN** | P0=0 WARN=67 | 2.46s | status=WARN P0=0 WARN=67 crates=13 loc=302802 pub=15216 unsafe=0 hollow=3 dupTypes=44 oversized=140 unwrap=0 expect=1 panic=0 todo=87 head=6ce60fb3c |
| 30 | `arch.gate_config` — D44 三套门禁配置一致性（check_deps_gate.sh / check_layering.mjs / verify.config.json） | **PASS** | diffs=0 | 0.00s | 三套配置与 D44 一致（wb_app 允许 9 个下层 + mod/net/narrative；wb_headless→wb_app 仍禁止） ｜ sh: wb_app=[wb_core wb_api wb_world wb_sim wb_save wb_data wb_path wb_render wb_headless wb_mod wb_net wb_narrative] ｜ layering: wb_app=[wb_core wb_api wb_sim wb_save wb_render wb_world wb_data wb_path wb_headless wb_mod wb_… |
| 31 | `docs.contracts_refs` — 契约引用存在性（草案/专题/分册 C-0x/FAMILY-NN ∈ CONTRACTS-R0.md） | **PASS** | tokens=3097 unresolved=0 | 0.13s | files=92 r0_tokens=269 tokens=3097 unresolved=0 |
| 32 | `state.ideas_sync` — IDEAS 状态一致（ideas.json ↔ verdict.md ↔ IDEAS_REGISTRY.md） | **WARN** | ideas=13 verdicts=13/13 mismatch=2 | 0.01s | ideas=13 verdicts=13 dirs=13 registry_rows=13 mismatches=2; I-11: status=exploring 但 verdict.md 已存在; I-13: status=exploring 但 verdict.md 已存在 |
| 33 | `docs.extra_index_counts` — EXTRA_INDEX 声明字数 vs 实测（themes/volumes，±35% 阈值） | **PASS** | entries=50 mismatches=0 | 0.04s | indexes=2 entries=50 mismatches=0 |
| 34 | `cargo.fmt` — game: cargo fmt --all -- --check | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |
| 35 | `cargo.clippy` — game: cargo clippy --workspace --all-targets --locked -- -D warnings | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |
| 36 | `cargo.test` — game: cargo test --workspace --locked | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |
| 37 | `cargo.doc` — game: RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked | **SKIP** | — | 0.00s | 未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁） |

## 3. 失败 / 警告项与可安全机械修复建议（未自动修改）

| 检查项 | 结果 | 证据 | 建议修法（未自动改） |
|---|---|---|---|
| `arch.layering` | **WARN** | status=WARN P0=0 WARN=67 crates=13 loc=302802 pub=15216 unsafe=0 hollow=3 dupTypes=44 oversized=140 unwrap=0 expect=1 panic=0 todo=87 head=6ce60fb3c | 仅 WARN（空壳边/同名类型/超大文件/panic 面等架构债，非阻断）：运行 `node workspace/scripts/check_layering.mjs` 查看逐项与基线对比，按巡检排期整改 |
| `state.ideas_sync` | **WARN** | ideas=13 verdicts=13 dirs=13 registry_rows=13 mismatches=2; I-11: status=exploring 但 verdict.md 已存在; I-13: status=exploring 但 verdict.md 已存在 | 同步 ideas.json / verdict.md / IDEAS_REGISTRY.md：有 verdict 则 status 不为 exploring；登记表行数与状态随裁决更新（--strict-docs 可升级为 FAIL） |

### SKIP 项说明

- `notes.agents.archived`：fast 模式跳过（archived 校验）；完整模式运行
- `notes.themes.archived`：fast 模式跳过（archived 校验）；完整模式运行
- `notes.volumes.archived`：fast 模式跳过（archived 校验）；完整模式运行
- `audit.reports`：fast 模式跳过；完整模式运行
- `audit.deep`：fast 模式跳过；完整模式运行
- `docs.links_spotcheck`：fast 模式跳过；完整模式运行（30s 预算）
- `cargo.fmt`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）
- `cargo.clippy`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）
- `cargo.test`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）
- `cargo.doc`：未启用：加 --with-cargo 运行（耗时 fmt/clippy/test/doc；默认 SKIP 不拖慢门禁）

## 4. 与上次运行差异

上次运行：`2026-12-17T14:50:45.646Z`｜无变化 29 项｜状态变化 7 项｜新增 1 项｜移除 0 项。

| 检查项 | 上次 | 本次 |
|---|---|---|
| `notes.agents.archived` | PASS | SKIP |
| `notes.themes.archived` | PASS | SKIP |
| `notes.volumes.archived` | PASS | SKIP |
| `audit.reports` | WARN | SKIP |
| `audit.deep` | WARN | SKIP |
| `docs.links_spotcheck` | PASS | SKIP |
| `state.ideas_sync` | PASS | WARN |
| `arch.gate_config` | （无） | 新增 |

## 5. 日志与复现

- 原始命令输出：`synthesis/qa/verify_all.log`
- 机器可读状态：`synthesis/qa/verify_all_status.json`
- 复现：`node workspace/scripts/verify_all.mjs`（快速：`--fast`；自定义 JSON 路径：`--out <file>`；只读调试：`--no-write`）

