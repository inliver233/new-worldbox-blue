# hardening-backlog-extraction 执行日志

> 任务：`hardening-backlog-extraction`（U39/D39 巡检制度化 + D42 非阻塞项入 hardening backlog）。日期：2026-12-18。性质：只读汇总 + 决策账本。

## 1. 输入（只读）

- A/B/C/D/E/F/G 七线首轮巡检：`synthesis/qa/arch-layering-u38.md`、`patrol-b-api-interfaces-r1.md`、`patrol-c-code-quality-r1.md`、`patrol-d-stability-r1.md`、`patrol-e-tests-gates-r1.md`、`patrol-f-consistency-r1.md`、`patrol-g-requirements-r1.md`（及各自 `-SUMMARY.md`）。
- `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md`（H-01…H-36）、`synthesis/blueprint/MVP_SCOPE_TRIAGE.md` §3/§4/§5、`synthesis/blueprint/V0_PLAYABLE_SLICE.md`（目录/§3–§7）。
- `synthesis/qa/impl-review-*-SUMMARY.md`（逐份摘要 grep P1/P2/open；另抽查 `impl-review-i1-wbhash/wbedit/i2-wbdata/wbmod/i3-wbai/wbnarrative/wbnet/wbpath/wbsim/i4-wbheadless/i4-wbsave/i5-wbrender/i5-atlas/i6-audio/content/eco/econ/life/perf-regress/pipeline-roundtrip/poli/realdriver/seedshare-v2/story/timeline/worldgen/wx`）。
- `synthesis/qa/fix-r2-*-log.md`（SKIPPED/DEFERRED）；`synthesis/qa/R2_ISSUES_REGISTRY.md/.json`（状态统计与 DEFERRED/WONTFIX 列表）。
- `synthesis/qa/content-review-abilities-effects.md` §11（含 §11.5 遗留 4 项）。
- `synthesis/blueprint/prototype-results*.md`（`[原型未迁移]` 与 open 项；EV-P01–P87）。
- `synthesis/blueprint/CONTRACTS-R0.md` v0.3.2 + §8（v0.4 候选 V04-01…10 / CE-01…08 / R-1…R-9 / V04-11…16 / V04-ONB-01）、`r0-v032-changes.md`。
- `synthesis/blueprint/GAME_DEV_REQUIREMENTS.md` §7、§8.6、§8.7；`workspace/state/queue.md`；`synthesis/qa/gate-tooling-arch-log.md`；`workspace/scripts/check_layering.mjs`/`verify_all.mjs` 检查项 ID；`synthesis/qa/fix-patrol-f-r1-log.md`。
- `game` 仓只读快照：`git log --oneline -25`（HEAD `b574f0c`）、`git branch --no-merged main`、`git worktree list`；抽样核对 main 上若干 P1/P2 是否已修（`wb_data/Cargo.toml` blake3、`wb_save/src/blake3.rs` 93 行薄重导出、`wb_world/src/hash/`、`wb_world/edit/hydro.rs` order_dirty、`wb_narrative/hash.rs`、`wb_sim/ai/mod.rs` derive_seed、`wb_save/timeline/scrub.rs` `< kf.tick`、`wb_sim/command.rs with_progress/restore_progress`、examples 目录、allow 计数 38/30 无 reason）。

## 2. 方法

1. 从各巡检报告 §问题清单（P0/P1/P2）与"自动检查项建议"逐条抽取；剔除阻塞可玩并已由任务/分支承接的项（H-01…H-29）与已被后续修复/合并关闭的假债务（对照 git log 与 fix 日志）。
2. 把同源项去重合并（如 Layer/Cell 合并为 HB-001；时间常量/CHUNK 合并为 HB-003；allow reason 合并 C-02/D-14/E-P2-E3；verify_all 策略合并 E-P0-E3/F-P1-16；性能预算超支合并 V04-R1…R9 与对应 impl-review P1）。
3. 按 11 类主类别、4 波次（Iter-1…5 期间 / V0 后 hardening / V1 / V2）、S/M/L 难度、是否与在飞重叠打标；E/F/G 文档项与 R0 v0.4 候选归入「文档」；`[原型未迁移]` 归入「资产/美术」；V1 功能项（小地图/双语/教学/回放/多神力等）与冻结项归入「V1功能」并标 FROZEN。
4. 统计校验：111 条；类别合计 26+16+13+15+10+10+6+3+2+7+3=111；波次 36+41+30+4=111；难度 48+47+16=111；重叠 30 条（架构 6、质量 3、稳定 6、测试门禁 7、文档 1、性能 3、内容 1、音频 1、资产 2）。
5. 防复发门禁去重：合并 A §5.2 / B §6.1 / C §5.2 / D §9.2 / E §7.2 / F §6.2 / G §7.2 的检查项建议为 GR-01…GR-45，对照 `check_layering.mjs`（LAY-* 19 类）与 `verify_all.mjs`（arch.layering、docs.contracts_refs、state.ideas_sync、docs.extra_index_counts、cargo.fmt/clippy/test/doc）标 ✅/🟡/❌。

## 3. 产出

| 文件 | 说明 |
|---|---|
| `synthesis/blueprint/HARDENING_BACKLOG.md` | 主报告（435 行 / ~8.5 万字符）：§0 结论、§1 总表 HB-001…HB-111、§2 统计与假债务/非债务、§3 Top 20 与 8 条可立即派发、§4 防复发门禁 45 条、§5 主进程建议 3 条、§6 来源与局限 |
| `synthesis/blueprint/HARDENING_BACKLOG-SUMMARY.md` | 摘要（统计、Top 20、可立即派发 8 条、门禁、3 建议） |
| `synthesis/qa/hardening-backlog-log.md` | 本日志 |
| `synthesis/blueprint/INBOX.md` | 追加 1 条 deliverable 记录（只追加不覆盖） |

## 4. 关键判断记录

- **非债务/排除**：H-01/H-05/H-06/H-07/H-08/H-14/H-15/H-16/H-22…H-29 等阻塞可玩项由 `ARCH_HEALTH_PATROL_LEDGER` 管，不进 HB；CUT/冻结 24 条为范围外不进 HB；基线事实（依赖方向 0 违规/unsafe 0/HashMap 0/fmt-clippy-test 绿）不列为债务。
- **假债务/待合即关闭（约 38 项）**：D-01…D-09/D-12/部分 D-15/D-16（`01bcad4`）；D-13（`d7f7d78`）；E-P0-E1/E-P1-E1/E-P2-E2/E-P2-E3/E-P2-E5/E-P1-E4 部分（`fix-patrol-e-ci` 分支 4527786 待合）；F-P0-01…04/F-P1-05（`fix-patrol-f-r1`）；各已合分支 P1（i1-wbhash/wbedit、i2-wbdata/wbmod、i3-wbai/wbsim/wbpath 部分/wbnet、i4-wbsave/wbheadless 部分、i6-timeline/wx/poli/story/pipeline/seedshare/content、content-abilities-effects P0/P1/P2）。
- **与在飞重叠 30 条**：约 12 条「分支已做、待合即关闭」，18 条「合并后清尾巴/复核」。
- **不确定性**：`fix-patrol-e-ci`（4527786）与 `fix-m14-hash-patrol-c`（worktree 脏改动）尚未合入 main，故 HB-027/028/049/050/051/057/062/063/065 等标「重叠」，合入后由对账子进程关闭；`i6-life` P1-1/P1-2 是否随 `e557e4f` review fixes 关闭需复核（HB-054）；i6-pipeline P1-3 契约口径冲突部分归 HB-002/HB-024。

## 5. 边界声明

- 只读其他文件；未改任何巡检报告/契约/需求/源码/状态 CSV；未跑 cargo/npm 测试（仅只读 git 与文件读取）；未读 `repos/`。
- 仅新增/改写：`synthesis/blueprint/HARDENING_BACKLOG.md`、`-SUMMARY.md`、`synthesis/qa/hardening-backlog-log.md`，并追加 `synthesis/blueprint/INBOX.md` 1 条。
- 行号/计数引用各线报告快照（`d422a0c`/`f888a23`/`a74f142`/`1a8754d` 等），以复检脚本复跑为准。
