# R2_ISSUES_REGISTRY 只读校对（state steward，2026-12-18）

> 对象：`synthesis/qa/R2_ISSUES_REGISTRY.json`（259 条）、`R2_ISSUES_REGISTRY.md`、`R2_ISSUES_REGISTRY-SUMMARY.md`。
> 方式：**只读校验，不改写任何条目**（登记状态仍由 registry owner / 主进程裁决更新）。快照时点：registry `updated_at=2026-12-18 (M-13 apply-master-rulings-r2)`，盘上 mtime 21:17:48 +08。

## 1. 内部一致性（PASS）
- `issues.length = 259` = `stats.total`；`by_level`（P0 22 / P1 105 / P2 132）与 `by_status`（FIXED 170 / OPEN 60 / NEEDS-MASTER 20 / WONTFIX 3 / DEFERRED 6）与逐条统计一致。
- 无重复 id；`FIXED` 条目 170/170 均有 `fix_ref`。
- `open_p0_p1_count = 26` 与逐条统计一致（P1 OPEN 24 + P1 NEEDS-MASTER 2；P0 全 FIXED）。
- `fixed_needing_verify = 64` 与 `stats.fixed_verify_count` 一致。
- `master_rulings_m13.resolved` 11 条（R2I-0059/0060/0094/0112/0141/0143/0158/0171/0172/0175/0189）均已是 `FIXED`。

## 2. 与后续 fix 日志/落盘报告的偏差（未回写 registry，需 owner 重跑归一）
1. **分册 F-01…F-08 已关闭但 registry 仍 OPEN**：`synthesis/qa/fix-volumes-final-log.md`（20:58）与 `volumes-freeze-readiness.md` 记录「P1 8 条全部关闭、残留 P1=0、七册可冻结」；registry 中对应 `R2I-0076…0084`（9 条，含 R2-04 伞条目）仍为 `OPEN`（LEVEL P1，owner vol-01…07）。
2. **专题 TH-01…TH-04 已关闭**：`fix-themes-final-log.md`（21:22）与 `themes-freeze-readiness.md` 关闭 TH-01…TH-04（专题 01/03/14/19）；registry 仅在少量条目中提及 TH-01，无 TH-02/03/04 独立条目。
3. **`inputs_missing` 已过时**：registry 仍列 `r2-group-a/b/c/d/e/f-*.md`、`themes-final-signoff*`、`triage-closure-verification*` 缺失；这些报告在 21:2x–21:3x 已落盘（`r2-group-a-contracts`、`b-flow`、`c-perf`、`d-content-art-audio`、`e-impl-readiness`、`f-links-index`、`themes-final-signoff`、`triage-closure-verification`）。
4. **`fix-r2-0026-log.md`（21:08）与 `fix-themes-final-log.md`（21:22）**：修订了 00/26/27 与 01/03/14/19 章；registry 快照早于/未合并这些修复（`fix_ref` 未回填）。
5. `closure_gate.blockers` 列 8 条（R2I-0038/0039/0053/0056/0061/0063/0064/0065），均确为 `OPEN`；`closure_gate.currently_met=false` 仍然成立（registry 口径下未关闭 P0/P1=26）。
6. `docs.links_spotcheck` WARN 的 8 条断链中，至少 1 条在 `fix-r2-0026-log.md` 内（指向 `27-术语表与决策记录索引.md`，相对路径问题），可转 owner 处理。

## 3. 结论
- registry 自身结构/统计自洽，可直接作为台账基线；**但相对 20:58–21:33 的 fix 日志与落盘报告已滞后**。
- 建议：由 registry owner 子进程以本快照 + `fix-volumes-final-log`/`fix-themes-final-log`/`fix-r2-0026-log`/`r2-group-*` 为依据重跑一次归一（把 F-01…F-08 等对应条目置 FIXED 并填 `fix_ref`，刷新 `inputs_missing` 与 `closure_gate`）；本 state steward 未逐条改写。
