# R1 波 5 收口 SUMMARY

- **范围**：28 章 R1 稿（00–27；19/20 为嵌套路径）、`CHANGES-R1.md`（19 行）、`r1-changes/CH-00…27.md`（28/28 存在，CH-27 已落盘）、`CONTRACTS-R0.md` v0.3.1、`R1_CHAPTER_BRIEFS` 下限表。
- **产出**：
  1. `synthesis/qa/R1_CHANGES_CONSOLIDATED.md`：28 章总表（初融字数/下限、R2 修订、主要改动、C/GAP、修订次数、CHANGES-R1 登记）+ 异常与缺口 + 审计现状 + CH 修订节明细。
  2. `synthesis/qa/R1-interface-diff.md`：类型名/`SystemId`/存档段/预算/哈希节奏/V0–V4 与里程碑/测试 ID 族对照 R0 v0.3.1，DIF-01…18（偏离 11、待 R2 核对 7）。
  3. `synthesis/qa/R2_REVIEW_PLAN.md`：范围、A–E 五组各 ≥12 项检查清单、只读脚本/命令、问题 ID 与输出 schema、产出文件、R2.0–R2.4 轮次与验收门槛、§现状。
- **关键发现**：
  - 字数 0 章低于下限；缺 CH 0；**15 章（01–13、15、17）未在 CHANGES-R1 登记**；14 份 CH 缺统一基本信息/版本行；8 章章头未同步 R2 早期修订。
  - audit `--strict`：exit=1，28/28 存在，3 error（18:317 误报 `not_found_as_fact`；21:902 两处 `invalid_anchor`）/246 warning（term_review 185、not_found_mention 33、unstamped_numbers 28）。
  - 主要接口偏离：`Wake` owner（R0:574 未更新为 07）、`DetL1–3` 命名（12/01/02/13/17/27 仍写 L1/L2/L3）、LOD `L0–L3`、旧里程碑 M10–M14（24 章 150 处）、12:617 每 50 tick 比 `world_hash`、02 的 `Event/EventKind` 与 `Item` 副本过时、20 `art` vs 25 `ArtDef`、04 存档子区 16E/18B 过时、`M25-*`/`MUST-<NN>-xx`/`T-MILE-*` 未统一、21 灾害类数口径不一致。
- **未改章节**；audit 工具按默认行为刷新了 `synthesis/qa/blueprint-audit-r1.{md,json}`。
