# content registry 增补（`content-registry-addendum`）· 复审摘要（复审 `review-old-1`，2026-12-21）

**结论：通过（Pass）｜总评 8.6/10（旧 7.5）｜P0×0 / P1×0 / P2×1（文档小项）｜合并冲突：无（已合入 main `cd4809f`）。** 详版 `synthesis/qa/impl-review-content-registry-addendum-recheck-2026-12-21.md`。

**对象**：`feat/content-registry-addendum @ 13b9df9`（修复提交，parents `c5ac439` + `ed70654`；净 20 文件 +628/−69）。旧审校被审 tip `c5ac439`（P0×2 / P1×1 / P2×6，7.5/10）。**复审期间该分支已被另一进程合入 main：`cd4809f`（父 `968c43b` + `13b9df9`），分支 ref 已删；`13b9df9` 与当前 main `d2f0531` 的 12 个 B 文件 blob 逐一相同（内容逐字节一致）。** 复审时 main `785dd4d` → `d2f0531`。

**旧 P0/P1 收敛（P0×2 / P1×1 全闭）**
| 旧项 | 状态 | 证据（`13b9df9` / 现 main） | 复验 |
|---|---|---|---|
| P0-1 `content_bundle` t2 硬编码 12/12 | 已修 | `crates/wb_sim/tests/content_bundle.rs:184` → `BuildingDef(` 20；`:188` → `JobDef(` 13 | `content_bundle` **26 passed** |
| P0-2 与 main 3 文件冲突 + manifest 重生成 | 已修 | `check_content.mjs:1392,1516,1571-1573`（20/13 + `regExpect`）；`manifest.ron:28,31-32,36,140,160,175`（20/13、tags 117、141 文件/841,919 B、真 sha256）；`content/README.md:109-110,279,288-292`（D-22..D-25；D-12 增补） | 4 node 门禁全过；独立 Python 校验 manifest 141 条 bytes/sha256 0 不符 |
| P1-1 lang 缺 8 建筑 + healer 9 键×2 | 已修 | `content/lang/zh_cn.ron:53-69,558`、`en.ron:53-69,558`；`lang_pack.rs:224-233`（building 20 / job 13） | 每语 **1,407 键**（唯一、zh==en）；9 键×2 全中；`lang_pack` **13 passed** |

**旧 P2×6 全处理**：P2-1 `data_rules.mjs` 同步 `r03/r04`；`data_creatures.mjs:486` `bat`+`vector`；README D-25 声明 RON 权威（`build_pack` 只写 batch1，`locust` 属 batch2 手工改合理）；P2-2 D-23；P2-3 D-12 逐条；P2-4 计数更新；P2-5 D-24；P2-6 报告 §8 合 main 实测。

**独立实测（main 含 B 内容）**
- node：`check_content` **OK**（errors 0 / warnings 37）；`check_ron_balance` **141 files / 841,919 B / 0 failed**；`check_batch2` **OK**；`recompute_prey_of --check` **OK**（101/142/0）。
- cargo（@ `cd4809f`）：`wb_data` `content_pack` **9** / `lang_pack` **13** / `registry_auras` **4**；`wb_sim` `content_bundle` **26** / `content_alignment` **6** / `observatory_content` **2**，全 0 failed。
- Python：registry tags 117（0 重、有序）/ status 94 / intents 29 / states 20 / events 60 / items 59 / auras 10；状态引用 36 unique **miss 0**；`BuildingDef(` 20 / `JobDef(` 13；lang 1407×2 键集相等；manifest sha256 全对。
- main 侧：`crates/wb_headless/tests/validate_content.rs:166,168,219` 已断言 buildings=20 / jobs=13（`1eb7c13`），与 B 内容一致。

**新发现**：P0×0、P1×0；P2-B1（文档小项）：`docs/CONTENT_REGISTRY_ADDENDUM_REPORT.md` §1 表「合入后」列仍为分支基线数（138 文件/642,451 B、content_pack 4），合 main 真实值只在 §8；建议加指引行；D-25 可补 `locust`。P2-B2：别名/替代/悬挂引用维持登记，待 C1/R2。

**结论**：通过，可合——已合入 main（`cd4809f`）。合并前必改项：无。**冲突文件：无。** 证据：`impl-review-content-registry-addendum-recheck-2026-12-21.md` §0–§7；日志 `tmp/recovery/review-old-1-B-*.log`；临时 worktree 与 `E:\rust\target-review-old1` 已清理。
