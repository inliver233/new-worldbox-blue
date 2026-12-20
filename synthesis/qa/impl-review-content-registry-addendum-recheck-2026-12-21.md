# content registry 增补（`content-registry-addendum`）· 复审报告（复审 `review-old-1`，2026-12-21）

> 复验对象：`feat/content-registry-addendum @ 13b9df9`（修复提交「fix(content): rebase registry addendum on main, regenerate manifest, sync content_bundle counts & lang keys (P0×2/P1×1/P2) + tests」；主父 `ed70654`（main），次父 `c5ac439` = 旧审校被审 tip）。旧审校：`synthesis/qa/impl-review-content-registry-addendum.md`（有条件通过 7.5/10，P0×2 / P1×1 / P2×6，审校时 main `4f5525d`）+ 修复记录 §8（`content-registry-addendum-fix`，2026-12-18）。
> 净改动（`git diff ed70654 13b9df9`）：20 文件 +628/−69（`content/{registry,buildings,jobs,creatures/batch1/28_bat,creatures/batch2/07_locust,creatures/batch2/31_mammoth,rules/10_predation,manifest,README}.ron|md`、`content/lang/{zh_cn,en}.ron`、`content/tools/{check_content.mjs,author/{build_pack,data_creatures,data_rules,data_world}.mjs}`、`crates/wb_data/tests/{content_pack,lang_pack}.rs`、`crates/wb_sim/tests/content_bundle.rs`、`docs/CONTENT_REGISTRY_ADDENDUM_REPORT.md`）。
> 复审时 `main`：`785dd4d` → 期间推进至 `cd4809f` → `d2f0531`。
> 方法：只读分支对象 + 临时 detached worktree（`main@cd4809f` 与 `main@81a9918`，已删）跑 node 四门禁、独立 Python 核对（manifest 141 条 sha256/bytes、registry 计数与引用、lang 键集）+ `cargo test -p wb_data -p wb_sim` 相关套件（`CARGO_TARGET_DIR=E:\rust\target-review-old1\b`，已删）。未改任何源码、未提交、未合并、未 push。

---

## 0. 复验结论

**结论：通过（Pass）｜总评 8.6/10（旧 7.5）｜P0×0 / P1×0 / P2×1（文档小项，不阻塞）。**
**状态更新：复审期间该分支已被另一进程合入 main —— `cd4809f merge(content): registry addendum with regenerated manifest, content_bundle counts & lang keys (feat/content-registry-addendum)`（父 `968c43b` + `13b9df9`），分支 ref 已删，`git merge-base --is-ancestor 13b9df9 main` = YES；`13b9df9` 与当前 main `d2f0531` 的 12 个 B 文件 blob 逐一相同（`rev-parse 13b9df9:<p>` == `main:<p>`）。合入内容与本次被审 tip 逐字节一致。**

- 旧审校 **P0×2**：P0-1（`content_bundle` t2 硬编码 12/12）**已修**（`crates/wb_sim/tests/content_bundle.rs:184` → 20、`:188` → 13，实测 26 passed）；P0-2（与 main 3 文件冲突 + manifest 重生成）**已修**（`check_content.mjs` 取 main 版 + 20/13 + `regExpect`；`manifest.ron` 重生成 141 文件 / 841,919 B；`README.md` 取 main 版 + D-22..D-25）。
- 旧审校 **P1×1**：P1-1（lang 缺 8 建筑 + `healer` 9 键×2 语）**已修**：`content/lang/zh_cn.ron:53-69,558` 与 `content/lang/en.ron:53-69,558`；`lang_pack.rs:224-233` t03 断言 building 20 / job 13；实测每语 **1,407 键**（唯一、zh/en 键集相等），`lang_pack` 13 passed。
- 旧审校 **P2×6**：全部处理（见 §3）。
- 本次未发现新 P0/P1。合并冲突：**无（已合入 main）**。

---

## 1. 修复提交与被审 tip

| 项 | 值 |
|---|---|
| 旧审校被审 tip | `c5ac439`（2026-12-17 23:33，基线 `46f4fda`，审校时 main `4f5525d`） |
| 新 tip（本次复验） | **`13b9df9`**（2026-12-18 04:51，parents `c5ac439` + `ed70654`，即 rebase-merge 到 main `ed70654`） |
| 与 main 的合并 | `cd4809f`（merge 父 `968c43b` + `13b9df9`），已入 main 历史；分支 ref 已删除（`git merge-tree main feat/content-registry-addendum` 报 `not something we can merge`） |
| 当前 main | `d2f0531`（复审收尾）；`d2f0531` 相对 `cd4809f` 的后续提交（`1eb7c13`/`db43093`/`d2f0531` 等）未再改 B 的 12 个内容/测试文件（blob 相同） |

---

## 2. 旧审校 P0/P1 收敛表

| 旧 ID | 问题 | 状态 | 证据（`13b9df9` / 现 main） | 复验 |
|---|---|---|---|---|
| P0-1 | 合并后 main 测试 `wb_sim::tests::content_bundle::t2_real_load_dir_counts_match_content_pack_baseline` 硬编码 `BuildingDef(`=12、`JobDef(`=12 失败（20/13） | **已修** | `crates/wb_sim/tests/content_bundle.rs:184` `ext("buildings.ron", "BuildingDef(", 20)`、`:188` `ext("jobs.ron", "JobDef(", 13)`（断言未削弱） | `cargo test -p wb_sim --test content_bundle --locked` @ `cd4809f`：**26 passed / 0 failed**（t2 通过） |
| P0-2 | 与 main 3 文件冲突（`check_content.mjs` 整文件、`manifest.ron`、`README.md`）；须按 main 现状解并重生成 manifest | **已修** | `content/tools/check_content.mjs:1392`（buildings 20 / jobs 13）、`:1516`（manifest exp 20/13）、`:1571-1573`（`regExpect` tags 117/status 94/events 60/intents 29/states 20/items 59/auras 10 + `expect` 20/13）；`content/manifest.ron:28,31-32,36,140,160,175`（20/13、tags 117、141 文件/841,919 B、真 sha256）；`content/README.md:109-110,279,288-292`（D-22..D-25、D-12 增补、D-21） | 4 个 node 门禁全过（§4）；独立 Python：manifest 141 条 bytes/sha256 **0 不符** |
| P1-1 | `content/lang/{zh_cn,en}.ron` 缺 8 建筑 + `healer` 9 键×2 语；`lang_pack.rs` t03 仍断言 12/12 | **已修** | `content/lang/zh_cn.ron:53-69`（cemetery/deep_pit/dragon_shrine/grove_shrine/rift_stone/stone_ring/sun_altar/tide_shrine 的 `building.<id>.name`：墓地/深坑/龙祠/林祠/裂隙石/石环/日坛/潮祠）、`:558` `job.healer.name` 医者；`content/lang/en.ron:53-69,558`（Cemetery/Deep Pit/Dragon Shrine/Grove Shrine/Rift Stone/Stone Ring/Sun Altar/Tide Shrine/Healer）；`crates/wb_data/tests/lang_pack.rs:224-233`（building 20、job 13） | 独立解析：zh/en 各 **1,407 键**（0 重复、集合相等）；9 键×2 全部命中；`lang_pack` **13 passed**（含 t04 全量 loc 解析） |

---

## 3. 旧 P2×6 处置核对

| 旧 ID | 处置 | 复验 |
|---|---|---|
| P2-1 作者脚本不同步手工改动 | `data_rules.mjs` 同步 `r03`/`r04` 的 `marked`/`surprised`；`data_creatures.mjs:486` `bat` tags 补 `parent`+`vector`；README D-25（`:292`）声明 batch2（含 `mammoth.trampled`）不在 `build_pack` 生成范围、以 RON 为权威 | 已修+已登记。核对 `build_pack.mjs:253` 只写 `creatures/batch1/*` → `locust` 属 batch2，手工改 `vector` 合理无需同步；D-25 只点名 mammoth 未点名 locust（措辞小瑕，不阻塞） |
| P2-2 新建筑替代/近似未登记 | README **D-23**（`:290`）：`priest` 替代、`cemetery` Favor、`deep_pit` 群系近似、`rift_stone` races 空、未建模渔村/不砍树 | 已登记 |
| P2-3 新增悬挂引用未逐条列 | README **D-12**（`:279`）增补「增补新增悬挂项（逐条）」：`organized_shrine`/`oral_tradition`、`marble`/`obsidian`/`volcanic_glass`/`crystal`/`log`、`cathedral`、`infirmary`/`temple` | 已列出 |
| P2-4 README 旧计数残留 | §2 计数表更新（`:109-110` 1407 键×2、141 文件/841,919 B）；D-05 标注历史基线；D-21 `:288` 841,919 | 已更新 |
| P2-5 过渡别名 `trample`/`surprise` 0 引用 | README **D-24**（`:291`）注明 R2 更新样例后移除 | 已登记 |
| P2-6 workspace 未全量复跑/基线脱节 | 报告头部基线更新 `main@ed70654`；§8（`docs/CONTENT_REGISTRY_ADDENDUM_REPORT.md:118-167`）记录合 main 全量实测（75 组 / 2220 passed / 0 failed / 16 ignored） | 已更新；本次未重跑全 workspace（只复跑 B 相关 6 个套件，均绿） |

---

## 4. 独立复核实测（`main` 含 B 内容）

### 4.1 node 门禁（`main@81a9918`/`cd4809f`，含 B 内容）
| 命令 | 结果 |
|---|---|
| `node content/tools/check_content.mjs content` | `check_content: OK`；JSON `errors: 0, warnings: 37`（规则镜像 35 + main faiths 2，与 B 无关） |
| `node content/tools/check_ron_balance.mjs content` | `RON balance: 141 files, 841919 bytes, 0 failed -> OK` |
| `node content/tools/check_batch2.mjs content` | `check_batch2: OK (0 errors, 0 warnings)` |
| `node content/tools/recompute_prey_of.mjs content --check` | `OK (101 species, 142 prey edges, 0 files updated, 0 cycles)` |

### 4.2 cargo 测试（@ `cd4809f`，`CARGO_TARGET_DIR=E:\rust\target-review-old1\b`）
| 套件 | 结果 |
|---|---|
| `cargo test -p wb_data --test content_pack --test lang_pack --test registry_auras --locked` | **9 passed / 13 passed / 4 passed**，0 failed |
| `cargo test -p wb_sim --test content_bundle --test content_alignment --test observatory_content --locked` | **26 passed / 6 passed / 2 passed**，0 failed |

### 4.3 独立 Python 核对（`content/`）
- `manifest.ron`：141 条 `ManifestFile`；bytes 合计 **841,919**（`total_ron_files: 141, total_bytes: 841919` 一致）；逐文件 `sha256` 实算 **0 不符**（仅自条目 `manifest.ron` 按设计 `TBD`）；磁盘 `.ron` 文件数 **141**。
- `registry.ron`：tags **117**（0 重复、字典序）；status_effects **94**（0 重复）；intents **29**；states **20**；events **60**；items **59**；auras **10**；state_tables 23（0 重复）。
- 状态引用：扫描 `content/rules/*.ron` + `content/creatures/**/*.ron` 的 `ApplyEffect/ApplyEffectTo/HasEffect/HasEffectOf/RemoveEffect/RemoveEffectFrom` → 36 unique，**miss 0**。
- `buildings.ron`：`BuildingDef(` 20 条；`jobs.ron`：`JobDef(` 13 条（含 `healer`）。
- `lang`：zh_cn 1,407 键（唯一）/ en 1,407 键（唯一），zh==en 集合差 0；9 个新增键（8 建筑 + `job.healer`）双语均命中。
- main 侧一致性：`crates/wb_headless/tests/validate_content.rs:166,168,219` 断言 `buildings=20, jobs=13`（main `1eb7c13` 跟进提交），与 B 内容一致。

---

## 5. 新发现

- **P0**：无。**P1**：无。
- **P2-B1（文档小项，不阻塞）**：`docs/CONTENT_REGISTRY_ADDENDUM_REPORT.md` §1 表头仍为「合入前（main `46f4fda`）｜合入后」，其「合入后」列仍是分支基线数（`check_ron_balance` 138 files / 642,451 B、`content_pack` 4 passed、`check_content` warnings=35）；合 main 后的真实值（141 / 841,919 B、`content_pack` 9 passed、warnings 37）只在 §8 出现。建议在 §1 表下加一行指引（「合 main 后实测见 §8」），避免读者误读。另 D-25 可补一句「`locust` 的 `vector` 同为 batch2 手工改」。
- **P2-B2（既有，已登记）**：过渡别名 `trample`/`surprise`（D-24）、新建筑替代/近似（D-23）、新增悬挂引用（D-12）保持登记状态，待 C1 全量内容表/R2 样例更新时回填。

---

## 6. 评分与结论

| 维度 | 旧 | 新 | 简评 |
|---|---:|---:|---|
| 内容数据正确性/计数真实 | 8.5 | 8.8 | 独立解析 100% 一致；manifest sha256 实算全对 |
| 引用一致性/本地化 | 8.0 | 8.8 | 36/36 状态命中；9 键×2 补齐；1407 键双语等集 |
| 与 main 兼容/集成 | 6.0 | 8.8 | 冲突已解、manifest 重生成、content_bundle/lang_pack 断言同步；合并后 6 套件 + 4 node 门禁全绿；已合入 main `cd4809f` |
| 测试 | 8.0 | 8.5 | `content_pack` 9（含 t6 增补断言:180）、`lang_pack` 13、`content_bundle` 26 |
| 报告/文档一致性 | 8.0 | 8.0 | §8 实测齐全；§1 表口径小混（P2-B1） |
| **总评** | **7.5** | **8.6** | **通过；可合（已合入 main `cd4809f`）** |

**结论：通过（Pass），可合——实际已合入 main（`cd4809f`，内容与 `13b9df9` 逐字节一致）。** 旧 P0×2 / P1×1 全部闭合，P2×6 全部处理；合并冲突：无（已解并入 main）。合并前必改项：无。

---

## 7. 证据与清理

- 对象：`feat/content-registry-addendum @ 13b9df9`（parents `c5ac439` + `ed70654`）；合入提交 `cd4809f`；main 复审期间 `785dd4d` → `d2f0531`。
- 日志：`E:/新worldbox项目调查/tmp/recovery/review-old-1-B-{check,wbdata-test,wbsim-test}.log`；`tmp/recovery/REVIEW-old-1.md`。
- 清理：临时 worktree（`game-worktrees/review-old-1`、`tmp/review-old-1-b`、`tmp/review-old-1-a2`、`tmp/review-old-1-b2`）已移除并 `git worktree prune`；`E:\rust\target-review-old1` 已删；未改任何被审/主干文件、未 commit/push。
