# CONTRACTS-R0 v0.4 草案摘要（v0.4-draft，待主进程批准）

> 详版：`synthesis/blueprint/CONTRACTS-R0-v0.4-DRAFT.md`；日志：`synthesis/qa/r0-v04-draft-log.md`；日期：2026-12-18；**现行权威仍为 `CONTRACTS-R0.md` v0.3.2**，本草案未修改 `CONTRACTS-R0.md`。

## 结果
- **原始候选**约 96 条（来源表行/报告条目/裁决子项）→ **去重合并后 65 条**（`V04-01…V04-65`）：保留既有编号 16 条（`V04-01…V04-16`）、续号 49 条（CE→`17…24`、R→`25…33`、ONB→`34`、V0-01→`35…41`、新汇总→`42…65`）；旧编号映射表见草案 §2.7。
- **类别统计**：类型 14、接口 11、段位 11、预算 8、验收 6、术语 4、其他 11。
- **来源裁决/编号**：主进程裁决 5 组（M-08-2/M-09/M-10/M-13/M-14）、R-1…R-9（9）、IDEAS I-06/I-07/I-08/I-09（I-04/I-05 明确无需 v0.4）、CE 10 条、R2 A/B/C/E 组编号、8 份实现审校、F 线巡检 P0-01、3 份 game 分支报告。
- **矛盾/待裁**：冲突检查 C-01…C-24（其中需主进程 v0.4 前裁决 18 条）；未决问题 Q-01…Q-20（核心 17 条）。
- **关键冲突**：`TYPE-36` 三方撞号（ArtDef vs WorldSeedDoc vs OverlayOp/PatchOp）；`content_hash`/`data_hash`/`gen_content_hash` 三义；`HashCadence` 归属（`wb_core` vs `wb_api` 重导出 vs `wb_net` 本地副本）；`Layer` 六层判别值变更；`Phase`×2、`Q12`×2；`PowerHandler` 是否保留 `apply`（v0-01 移除 vs i6-powers-handlers 的 `apply(&mut dyn PowerHost)`）；`CommandKind` 15 变体 vs `wb_net` `TimeCtrl`；`TickClock` 放置/丢弃策略；`gen_meta` 键集合；`Chunk` 156→168 B；`INV-04` 水标志；`EcoDynamic.recover` 语义；I-06 分支字段。

## 建议分组
- **A 核心契约（立即纳入）**：`V04-05/31/35–41/46/48–56/63/64`（V0-01 端口、CommandKind/Power/WorldView、TYPE-36/37、SAVE-21 侧车、Chunk 168 B、水标志、术语）。
- **B 类型与路径（随代码）**：`V04-02/42–45/47/57–62`（`wb_api::path`、Layer 六层/FieldLayer、Cell 方法、`wb_api::sim`、TimeConsts、I-06 分支字段、Faith 权威、IgniteCause、子区名、SiteCandidate；`V04-57` 建议驳回改合同）。
- **C 预算与验收**：`V04-17–21/24–34`（R-1…R-9、ONB/FHE、CE-01/02/03/04/05/08）。
- **D 内容与实验（延后）**：`V04-01/03/04/06–10/22/23/64/65`（I-07/I-08 P1；`V04-03` 建议改 `TYPE-38`；`V04-65` 建议驳回）。
- **E V2 门控（不进 v0.4）**：`V04-11…16`（I-09 竞技场，五道门控未过不启动）。

## 落地快照（只读）
- game `main` = `53b5d43`（快照；含 `arch-sim-composition-root` 合入）；已合：`i6-seedshare-v2`（`1a8754d`）、`i6-timeline`（`f888a23`）、`i1-wbhash`（`d7f7d78`）、`i3-wbnet`（`b574f0c`）、`i5-atlas`（`8b3d26e`）等。
- 仅在分支：`feat/v0-01-wbapi-contracts`（`45353a2`：session/chronicle/content/save/EntityExtView/CommandSink）、`fix/arch-passgrid-cell-fix`（`f9c6a06`：`wb_api::path`/Layer 六层/Cell/FieldLayer）、`feat/i6-powers-handlers`（`b65b427`：CommandKind 15 变体 + PowerHandler/PowerHost）。
- 已合 main：`feat/arch-sim-composition-root`（`050fb27` → merge `53b5d43`：`wb_api::sim` 模块）。
- 已在 main：`wb_core::hash::HashCadence`、`wb_core::time::TimeConsts`、`WBH2`；未在 main：`wb_api` 重导出 `HashCadence`、`StageSlot 16`、`CommandKind` 扩展、`PowerHandler::apply(&mut dyn PowerHost)`。
