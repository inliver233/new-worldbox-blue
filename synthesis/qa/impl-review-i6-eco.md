# 实现审校报告：`i6-eco` — `wb_world::ecol` 三层生态最小实现

> 审校对象：`feat/i6-eco` @ `db24436`（worktree `E:/新worldbox项目调查/game-worktrees/i6-eco`，基于 `9d94a75`；审校时 `main` = `e557e4f`，`9d94a75` 为 main 祖先）
> 审校方式：**只读**静态审读 + 独立复核（`CARGO_TARGET_DIR=E:\rust\target-review-eco`；合并副本 `E:/rust/review-eco-merge`，为 main e557e4f 导出 + 本分支新增文件 + 单 hunk 解冲突的 `lib.rs`），未改 worktree、未做 git 写、未访问 `repos/`；复核后 worktree `git status --short` 为空。
> 依据：`CONTRACTS-R0.md` v0.3.1（`C-01/W-01`、`C-02/SYS-0060/0061/0062/0076/0077`、`C-04/STG-7`/`BUD-CYC`、`D-07/D-07r`）、蓝图 R1 `04-气候与生态.md`（§1.1/§1.2/§1.3/§5.1–5.4/§7.2/§8.5）、`13-性能工程与基准.md`、`docs/DEV_STANDARDS.md`、`docs/TESTING.md`、`docs/I6_ECO_REPORT.md`。

---

## 0. 结论

**有条件通过（Conditional Pass）；评分 8.1 / 10；P0×0、P1×3、P2×14。**

交付面与报告一致：11 文件 / +5382 −2（`ecol/{mod,species,npp,fauna,evo,tests}.rs`、`examples/bench_ecol.rs`、`results/eco_run{1,2,3}.txt`、`docs/I6_ECO_REPORT.md`，以及 `eco.rs +31`、`lib.rs +9/−2`）。代码质量、确定性、测试与报告的总体诚实度良好；三个 P1 分别是：

1. **P1-1（合同语义越界，需主进程裁决）**：`EcoDynamic.recover` 被复用为“目标/有效立地植被量 0–255”，与 R0 v0.3.1 `C-01/W-01` 冻结语义“恢复剩余季度 0–255（最大 5 年 = 20 季，100 tick/季）”直接冲突（报告 open-1 已如实披露并请求裁决）。
2. **P1-2（合并门禁）**：基准/`results` 在旧 profile（无 `overflow-checks`）下测得；`main` 已按 D-10 为 `wb_world` release 开 `overflow-checks=true`。同机 A/B 交错复测显示合并 profile 下 512² `full_pft`/`full_evo` 约 +40–65%（72.8–80.6 µs），**1024² 实测 232.6–239.8 µs/tick（min-of-3）已超过 STG-7 1024² 常规 0.20 ms**（约为峰值 0.30 ms 的 80%）——报告自身“0.18 ms 外推已接近 0.20 ms、超出合理占比”的诚实判断在合并 profile 下进一步恶化。
3. **P1-3（单 tick 尖峰 / 非固定工作量）**：`slow_refresh` 在 tick≡0 mod 400 单 tick 全图处理（独立探针实测 **5.3 ms @512²**，1024² 约 4× ≈ 20 ms），`monthly_npp` 全局单 tick 0.17–0.26 ms @512²；`EcoBudget` 只约束灭绝/草食/捕食/植被四步，不约束慢层/月结/迁入/演化，即 `EcoBudget::limited` 下 tick 400 仍全额 5 ms 级尖峰。报告 open-3 已披露并给出 `slow_cursor` 分摊建议，但尚未实现。

---

## 1. 检查项逐项结论

| # | 检查项 | 结论 | 关键证据（文件:行号） | 级别 |
|---|---|---|---|---|
| 1 | `SpeciesProto`/TraitSet 与 04 §8.5、D-07 | **PARTIAL** | `species.rs:293-315,410-474,638-1170,1197-1258`；24 条 const=11/7/6 行会 ✓；8 位点 `TraitSet`（04 要求 8–12 连续 + 16 位离散特性）为简化；样例 24 条非首批 40/`wb_data`；本地 `SpeciesId(u16)` 与既有 `wb_api::content::SpeciesId`（字符串稳定 ID，`crates/wb_api/src/content.rs:49-52`）**同名冲突** | P2-8 |
| 2 | PFT/NPP 慢层（40 tick 月结、400 弛豫） | **PARTIAL** | `npp.rs:29,37,44-82,125-198,202-217,294-311,317-352,369-405`；40/400 周期与 Q12 边界、和恒 255、单调收敛均实现且有测试。但 `pft_mix(biome, tree)` 分量/顺序为 `[草,灌,林,湿]`，04 §5.1 为 `[灌木,草,针叶,阔叶]` 且签名含 `veg`；`RELAX_Q10=192`（18.75%/年）远快于 04 §5.1 参考的 0.005/月（≈6%/年）；月结 40 tick vs `ClimateGrid` 季结 100 tick、粗格仅中心格采样、无 8 类觅食产出/`RegionSnapshot`（open-2/5 部分披露） | P2-2 |
| 3 | 承载力 / 放牧 | **PARTIAL** | `species.rs:1303-1318,1384-1421`、`fauna.rs:239-241,244-270,385-418,434-469,657-823,827-952,958-1031`；logistic+食物反馈、Q10 随机取整、Bresenham 行分配、贪心采食、grazed 每 10 tick 精确 −1、Q8 再生累加器、`recover ≤ target` 不变式、灭绝对 0<pop<5、迁入 4 邻均真实实现并测试。承载力用“区域均温/均湿+适生群系占比”近似，非 04 §7.2 逐格 4 因子求和；无 `global_cap`/`CapacityCache`/`env_version`；`carrying_capacity` 文档（`species.rs:1415-1417`）写求和式而代码是区域均值近似（open-5 披露） | P2-3 |
| 4 | `EcoDynamic`（`recover` 被复用为目标植被量——语义是否越界/需裁决） | **FAIL（语义越界；需裁决）** | `fauna.rs:399-414,575-604,988-1024`、`eco.rs:359-384`；R0 v0.3.1 `C-01/W-01` 冻结 `recover` = 恢复剩余季度（≤20 季，100 tick/季，火后/退化链用 `recover>0` 阻挡群系相变、每季 −1）；实现把 0–255 立地/目标植被量写入 `recover`（测试 `tests.rs:655-689` 断言 recover==target 可为 255）。报告 open-1（`I6_ECO_REPORT.md:187`）**如实披露并请求裁决**，但它仍是合同冲突，且连带热层 `veg` 永不更新、暖层块因全图写 target 而失去稀疏性 | **P1-1** |
| 5 | `Disturb` | **FAIL（未实现、未点名）** | `ecol/**` 无任何 `Disturb`/外部扰动接口；报告 open-7（`:193`）只泛称“未实现天气/火对生态的接口”。`i6-wx`（`wb_sim::wx`，`a8074d7`，在飞）把灾害/天气写入经 `WeatherSink`/Hazard 层，未与 `ecol` 约定 `grazed/recover/veg` 单写者边界 | P2-9 |
| 6 | Auto-Evo-lite 默认关零开销 | **PASS**（开启路径有偏差，已披露） | `evo.rs:94-98`、`mod.rs:178-185`、`tests.rs:911-953`：默认 `evo_enabled=false` 时一次布尔判断、不消费随机、状态哈希逐位不变，且 `DEFAULT_FREQ_SPECS` 中 `EVO.enabled==false` ✓。开启后每 4000 tick（任务书口径，对齐报告）而非 R0 `SYS-0076` 的 400 tick/Background 分区/per-species 子流/`data_hash`/100 代金样（open-4 披露）；且金样实为 **5 代**（见 P2-6） | P2-5/P2-6 |
| 7 | `stream(... ECOLOGY/VEGETATION/GRAZE/EVO ...)` | **PARTIAL** | 实际：`ECOLOGY`（草食 pop/捕食配额/捕食者 pop，`fauna.rs:807-813,879-885,937-943`）、`GRAZE`（采食压力初相，`fauna.rs:729-736`，周期 8）、`EVO`（`evo.rs:113-119`）、**额外的 `MIGRATION`**（`fauna.rs:1089-1095`，R0 `SYS-0077` 属 06/08 人类迁徙）；**`VEGETATION` 流未使用**（纯整数 Q8 再生）。R0 `C-02` 角色/周期偏差：GRAZE 合同 10 tick=衰减 `grazed−=1`，实现作 8 tick 草食采食+种群更新；VEGETATION 承担再生+衰减；ECOLOGY 4 仅灭绝、捕食走 40；报告披露了 VEGETATION 未用/MIGRATION 借用/EVO 4000，未显式列入 GRAZE 8 与角色偏差 | P2-1 |
| 8 | `eco.rs` 仅新增 `block_slices/block_slices_mut` 最小侵入 | **PASS**（附 P2） | `eco.rs:359-384` 仅 +31 行，不改既有字段/语义/`set_*`/回收；测试 `tests.rs:1231-1262` 对拍单元 API 与懒分配。P2：`block_slices_mut` 无条件 `dirty = true`（`eco.rs:375-376`），`slow_refresh`（`fauna.rs:576`）与 `step_vegetation`（`fauna.rs:988`）即使无字节变化也调用它 → dirty 退化为“已分配”；建议改 `pub(crate)` 或提供“仅在变更时置脏”的批量写 API（open-6 已提示冻结/改名问题） | P2-4 |
| 9 | 确定性（双实例 10k tick） | **PASS**（附 P2） | `tests.rs:1042-1063` 通过（128² 默认、10,000 tick 双实例哈希/stats/pop/EcoLayer 全等，alive≥10）；`tests.rs:1065-1086` 异种子分叉 ✓；独立探针在合并 profile（overflow-checks）release 下复现金样 `0xd35e_c600_edb9_945d` ✓；全库无浮点/HashMap/墙钟/`rand`（`Instant`/`f64` 仅 `examples/bench_ecol.rs`）。P2：`state_hash`（`fauna.rs:1166-1246`）漏 `cfg`/`parent`/`suit_sum`/`summaries`/`slow.climate_*` 与部分物种字段（探针：改 cfg/parent/suit_sum 哈希不变）；默认（非 evo）路径无跨进程金样常量 | P2-7 |
| 10 | 39 测试质量 | **PASS**（附 P2） | 实跑 39 passed（38+1，0.15 s）；断言具体（范围拟合逐字校验、Q10 边界、单调收敛、承载量对拍、放牧反馈/精确衰减、捕食-猎物 25 年有界、无猎物饿死、区域灭绝、迁入、evo 关/开/上限淘汰、零/全水/全满边界、预算延后、热层只读、周期表、状态哈希敏感性、块切片对拍、流可复现、金样）。P2：慢层/植被/放牧单测几乎全用 64×64 单区域（多区域循环仅靠混合世界间接覆盖）；无 `remove_evolved_species` 父下标用例；无属性/随机种子测试 | P2-12 |
| 11 | 基准（数字核对）与 1024² 外推诚实性 | **PASS（诚实）；附 P1-2/P1-3** | 报告 §4.1 中位/范围与 `results/eco_run{1,2,3}.txt` 逐项吻合（256²：6.89/8.86/10.84/10.31；512²：31.84/29.14/44.09/49.27；月结 0.013/0.179 ms；evo 0.001–0.002 ms；bootstrap 2.75–3.85/9.95–10.24 ms）；§4.2 明确“外推 1024²≈0.18 ms 已接近 STG-7 0.20 ms 总量、超出合理占比”并给 4 条优化建议——**诚实**。但基准为旧 profile（无 overflow-checks）且 `EcoBudget` 不约束慢层/月结（P1-2/P1-3）；另报告 `:143`/`:122`/`:190` 有 2 处数据不实（P2-6） | **P1-2 / P1-3 / P2-6** |
| 12 | 稳定性（24→15 种共存 50 年；deer+wolf 25 年有界） | **PASS** | 独立探针精确复现报告 §5：128² 默认 20,000 tick → y1 19、y2 17、y5 16、y10 15、y25 15、y50 15；pop 43,394→87,526；`rec=1,945,962`、`graz=699`、`extG=9/extL=44`；长期 15 种与早期灭绝 9 种名单**完全一致**。deer+wolf 25 年有界共存由 `tests.rs:804-845` 通过（min deer/wolf > 0，wolf 随猎物响应，deer≤1.25K、wolf≤1.25K）。P2：50 年快照仅是报告/探针结论，未落为单测（10k 测试只断言 alive≥10） | P2-12 |
| 13 | `#![forbid(unsafe_code)]`、零外部依赖、无 panic | **PASS**（附 P2） | `lib.rs:68` `#![forbid(unsafe_code)]`；`crates/wb_world/Cargo.toml` 仅 `wb_core`（零第三方）；`ecol/**` 无 `unsafe`/`unwrap`/`expect`/`panic!`/`f64`/`HashMap`；测试+基准+18k tick 探针在 overflow-checks release 下无 panic。P2：公开 `PftSlowLayer::new(0, 0).init(&map)` 在 `npp.rs:288` 减法溢出 panic（实测）；`monthly_npp`/`coarse_index` 对“层尺寸≠地图尺寸”的公开误用无保护；公开 `normalize_255`/`prey_share_q10` 对越界输入可溢出 | P2-10 |
| 14 | 报告 open 诚实 | **PASS**（附 P2） | open-1..7 覆盖 recover 语义、慢层周期、性能、Auto-Evo、生态简化、访问器、缺接口，总体诚实；但有 2 处事实错误（P2-6）与若干未列 open 的偏差（SpeciesId 冲突、state_hash 遗漏、dirty 语义、remove 父下标、内存未盘点、GRAZE 角色/周期） | P2-6/P2-8/P2-11 |
| 15 | 可合并性（基于 9d94a75 vs main e557e4f） | **PASS** | `merge-base(db24436, main)=9d94a75`（main 祖先）；3-way 文本合并模拟：**仅 `crates/wb_world/src/lib.rs` 1 处冲突**（模块一览文档表 `[eco]/[ecol]` vs main 的 `[elem]` 行，`lib.rs:20-22`）；`eco.rs`、`crates/wb_world/Cargo.toml`、根 `Cargo.toml`、`Cargo.lock` **0 冲突**；合并副本 fmt/clippy/test 全绿（`wb_world` lib 173 = 既有 51+worldgen/elem/… + ecol 39）。合并顺序与 D-10 重测见 §4 | P1-2 |

---

## 2. 问题清单

### P0（阻断）
无。

### P1（合并前必须裁决/处理）

**P1-1 `EcoDynamic.recover` 语义越界（R0 v0.3.1 `C-01/W-01`；裁决项）**
- 合同：`recover` = “恢复剩余季度 0–255（最大 5 年＝20 季，按 100 tick/季换算）”；蓝图 04 §1.2/§4.5/§5.3 以 `recover>0` 表示焦土/留种恢复期并阻挡退化和群系相变，每季 `SEASON`(100 tick) −1；`grazed` 另义（采食压力，10 tick −1，实现符合）。
- 实现：bootstrap/慢层把 `target_veg_cell`（0–255 立地目标植被量）镜像写入 `EcoLayer.recover`（`fauna.rs:399-414, 575-604`），采食扣减 `recover`、抬 `grazed`（`fauna.rs:739-786`），植被步 `recover` 向 target 恢复（`fauna.rs:988-1024`）；测试 `tests.rs:655-689, 695-772` 断言该语义。冲突点：① 值域越界（可达 255 vs 合同 ≤20）；② 语义相反（合同 0 为恢复完成、>0 为恢复中/阻挡相变；实现 0 为无植被、>0 为有植被）；③ 未来火/退化/群系迟滞代码（04 §4.5、§5.3）会误判全图陆地处于恢复期；④ 热层 `veg/tree` 永不更新，依赖 `veg` 的系统（渲染、06/08 `food_yield`/`RegionSnapshot`、21 蝗灾）读到陈旧生成值；⑤ bootstrap 全图写 target 使 64×64 暖层失去稀疏性（1024² 全陆 ≈2 MiB、2048² ≈8 MiB，仍在 2 B/格最坏预算内但“懒分配”实效消失）。
- 报告 open-1（`I6_ECO_REPORT.md:187`）已如实披露。**需主进程裁决**，两案：
  - 案 A（改合同，不推荐默认）：R0 v0.4 修订 `C-01/W-01` 把 `recover` 定义为立地植被量 0–255；恢复季度倒计时移入 `aux`（须先解决 R0-OPEN-03：新子编号 +1 B/格 + 存档/哈希）或 `state[7:4] stage`+冷层侧表；同步 04 §1.2/§4.5/§5.3/§7/§8、13 章哈希、存档 18B、测试与 `state_hash`。
  - 案 B（改实现，推荐）：`recover` 恢复“恢复剩余季度（≤20，100 tick/季）”；目标/现存植被量放 `EcoState` 冷层侧表并在接入 `wb_world::climate`/`WorldMap::edit` 后回写热层 `veg/tree`（需主进程明确 ecol 是否允许写 16 B 热层；当前任务口径“只写 EcoLayer”与此冲突，必须裁决）；`slow_refresh` 只在有植被目标时分配块可保留，但不得把植被量写 `recover`。
- 该裁决同时决定 `state_hash` 覆盖项与存档段归属（R0 `SAVE-16 ecology_state` / `SAVE-18`）。

**P1-2 基准/结果基于旧 profile，合并 profile（D-10 overflow-checks）下显著变慢且 1024² 实测已超 STG-7 常规预算（合并门禁）**
- 分支基于 `9d94a75`，其根 `Cargo.toml` 无 `[profile.release.package.wb_world] overflow-checks = true`；main 已加（D-10：基准须在 overflow-checks 下复测）。`results/eco_run{1,2,3}.txt` 与报告 §4 均为旧 profile 数字。
- 复核（`E:/rust/review-eco-merge` 合并副本，main profile，同机交错 A/B，共享机高噪声但趋势一致）：
  - 分支旧 profile（512²）：`full_pft` 43.5–53.6 µs、`full_evo` 46.2–52.3 µs、`full_web` 35.7–38.5 µs、`herb_only` 29.7–33.6 µs（与报告 44.09/49.27/29.14/31.84 同量级，复现）；
  - 合并 profile（512²）：`full_pft` 72.8–76.0 µs（**+40–65%**）、`full_evo` 76.0–80.6 µs（**+55–65%**）、`full_web` 44.1–65.0 µs、`herb_only` 40.5–61.2 µs；
  - **1024² 实测**（合并 profile，安静窗口，min-of-3）：`full_web` **232.6 µs/tick**、`full_pft` **239.8 µs/tick**（负载窗口中复测 291.9 µs）——不是外推，是实测；已**超过** STG-7 1024² 常规 0.20 ms（约 1.2×）并占峰值 0.30 ms 的 80%，且这是“全图活跃最坏情形”、未含其他 Cycle 系统（家庭/聚落/政权/经济/文化/宗教/战争）与 `EVO` 背景任务。
- 合并后动作：按 main profile 重跑 `bench_ecol -- 1|2|3` 并更新 `results/eco_run*.txt`、报告 §4/§7/§8；在 R0 v0.4 / 13 章为生态登记子预算（报告建议 1024² ≤0.10/0.15 ms 偏乐观，需先做 P1-3 的分摊与优化，或明确 `full_pft` 的 LOD/Periphery 闭式积分路径）；`full_evo` 中 24→30 物种再外推 ~0.25 ms 也需登记。

**P1-3 单 tick 尖峰与 `EcoBudget` 不覆盖慢层/月结（固定工作量纪律）**
- `mod.rs:154-185`：月结/慢层/迁入/Auto-Evo 用 `tick.is_multiple_of(period)` 全局一次性触发；`fauna.rs:484-608` `slow_refresh` 单次遍历所有区域（64/256 个）做 `relax_pft`（全粗格）+ 每格 target/regen 重算 + `block_slices_mut` 回写 + `refresh_suit_from_summaries`；独立探针实测 tick 400 单 tick **5.29–5.42 ms @512²**（报告记 3.7 ms，量级一致），1024² 约 4× ≈ **15–20 ms/次、每 400 tick 一次**；`monthly_npp` 单次 0.173–0.256 ms @512²（1024² 约 0.7–1.0 ms/40 tick）。
- `EcoBudget`（`mod.rs:66-95`）只作用于 `step_extinction`/`step_herbivores`/`step_predators`/`step_vegetation`：tick 400 即使 `EcoBudget::limited(1, 1)` 慢层仍全额执行；`max_regions` 是“每步”上限而非每调用总量（三步合计最多 3×）；`deferred_regions` 仅计数、无跨 tick 重试队列（`fauna.rs:630-634, 676-680, 846-850, 979-983`，open-7 部分披露）。
- 该尖峰 512² 已超 STG-7 峰值 0.30 ms 十余倍、超 1024² 峰值 0.30 ms 数十倍；若在主线程帧内同步执行（16.6 ms 帧预算），1024² 一年一卡顿。报告 open-3 已披露并给方案（`slow_cursor` 按 400 tick 窗口分摊 + 脏区域重算、`monthly_npp` 增量/脏粗格、LOD/Periphery 闭式积分）。**建议**：合并前至少把慢层改为跨 400 tick 的固定工作量游标（`EcoBudget` 计入），或在合并说明中登记 P1 后续任务并暂缓将本模块接入主循环；同时修正 `mod.rs:23`“周期到期用 due + IdMod 错峰”与实情的差异。

### P2（建议修复/登记）

1. **P2-1 系统/周期/流映射与 R0 `C-02` 偏差**（`fauna.rs:66-129, 223-235, 657-823, 827-952`、`mod.rs:154-185`）：`SYS-0062 GRAZE` 合同周期 10 且职责=衰减 `grazed`，实现为 8 tick 草食采食+草食 pop（`fauna.rs:673`）；`SYS-0061 VEGETATION` 同时做 regen 与 grazed 衰减（`fauna.rs:969, 1010`）；`SYS-0060 ECOLOGY` 4 tick 仅灭绝、捕食走 40 tick（`fauna.rs:843`）；`SYS-0077 MIGRATION`（06/08 人类迁徙）被借用为动物迁入；`VEGETATION` 流未用。报告 §2 表头“due + IdMod 区域错峰”只对四步成立；`step_extinction` 恒置 `report.ecology_ran = true`（`fauna.rs:647`），单区域世界 tick 7 并未处理仍报 true（`tests.rs:1184-1185`）。建议：R0 v0.4 登记生态子分频/流用途，或融合期把采食归 `ECOLOGY 4`、衰减归 `GRAZE 10`、再生归 `VEGETATION 10`（当前 8/40/100/4000 均来自任务书，需主进程确认口径）。
2. **P2-2 PFT/NPP 与 04 §5.1/§5.4 差异未完全入 open**（`npp.rs:44-198, 317-352`）：`pft_mix` 返回 `[草,灌,林,湿]` 且只取 `(biome, tree)`，04 §5.1 为 `[灌木,草,针叶,阔叶]`；`RELAX_Q10=192`（≈18.75%/年）比 04 参考 0.005/月（≈6%/年，e 折 16.7 年）快约 3 倍且无依据说明；NPP 公式为线性 PFT 乘子简化、粗格 4×4 且忽略 `veg`/树高逐格差异（仅中心格）、无 8 类觅食产出/`RegionSnapshot`/`foragers_limit`/`C-01/D-*` 缓存与 `env_version`。
3. **P2-3 承载力近似与文档不一致**（`species.rs:1303-1318, 1415-1421`、`fauna.rs:239-241, 421-431`）：实现 `K=(region_suit(均温/均湿×适生占比)×land×max_density+2^17)>>18`；`carrying_capacity` 文档写“Σ_cells habitat_score_q10 × per_cell_q10 >> 10”（04 §7.2 逐格求和、ceil、`global_cap`），代码与文档不符；`habitat_score_q10` 仅 3 因子（无 `veg`/`depth`，`species.rs:1300-1302` 有注明）；无限温/湿均值未按陆地格正确加权问题（`mean_temp` 用整数截断非四舍五入，`species.rs:1349-1355` 注释写“四舍五入”）。
4. **P2-4 `block_slices_mut` 无条件置脏**（`eco.rs:372-384`、`fauna.rs:576, 988`）：每 10 tick 所有已分配块、每 400 tick 慢层都会 `dirty=true`，即使字节未变；dirty 无法再作“自上次存档后变更”筛选。建议由调用方按需调用 `mark_dirty` 或访问器返回是否变更；`reclaim_zero_blocks` 未在 ecol 调用（合同归阶段 8 ✓，但需在融合时接入）。
5. **P2-5 Auto-Evo 与 R0 `SYS-0076`/D-07r 偏差**（`evo.rs:94-175`、`mod.rs:178-185`，open-4 披露）：周期 4000（R0 400）、`tick.is_multiple_of` 非 `due`/`Hash(0x45564F00)`、单区域单一 RNG 顺序消费（R0：(speciesId,variantId) 稳定排序归约 + 每物种子种子）、无 `data_hash`/规则版本入档、无存档段、无 100 代金样、无 `Background/Periphery` 分区限制、无 7 压力生态位树/`ExternalEffect`；`remove_evolved_species` 只修正 `parent > idx`，被淘汰者子代的 `parent == idx` 会指向被左移顶上的另一物种（`fauna.rs:1157-1161`）；`fitness_q10`/`evo_step` 忽略 `_map`（未读 LOD/分区）。
6. **P2-6 报告/测试注释两处事实错误**（`I6_ECO_REPORT.md:122, 143, 190`、`tests.rs:1306`）：① “固定种子 6 代金样”实为 **5 代**：`run_ticks(0, 400*6)` 跑 tick 0..2399，EVO 仅在 tick 400/800/1200/1600/2000 触发（探针实测 `evo_generations=5, new=5, culled=1, hash=0xd35ec600edb9945d`；`tests.rs:1288-1307` 未断言代数）；② `:143` “full_evo alive=21/24（6 个演化物种入列，1 个被淘汰）”与 `results` 文件 `evo_culled=0` 及探针矛盾：探针显示 6 个演化种全部存活，21 = 15 基础 + 6 演化（“1 个被淘汰”疑与 `bench_evo_step` 的 `last_culled=1` 混淆）；`:190` 也写“仅 6 代金样”。
7. **P2-7 `state_hash` 覆盖不全 / 默认路径无跨进程金样**（`fauna.rs:1166-1246`、`tests.rs:1042-1063`）：未覆盖 `cfg`、`parent`、`suit_sum`、`summaries`、`slow.climate_temp/moist/biome`、部分物种字段（`key/name/guild/niche/tags/lifespan/intake/mobility/habitat_mask/prey/drought_tol`）；探针确认改 `cfg`/`parent`/`suit_sum` 哈希不变；`determinism_two_instances_10000_ticks` 为同进程双实例，非 evo 路径没有像 `EVO_GOLDEN_HASH` 那样的跨进程/跨 profile 金值常量（我实测金样跨 profile 稳定）。
8. **P2-8 `SpeciesId` 与 `wb_api` 契约类型同名冲突 + 内容来源为 const 样例**（`species.rs:293-315, 638-1170`、`crates/wb_api/src/content.rs:49-52`）：`wb_api::content::SpeciesId` 是字符串稳定内容 ID（`CreatureDef.id`），本模块 `SpeciesId(u16)` 是表下标；04 §8.5 用 `CreatureId`+`SpeciesIdx`。24 条 const 样例（11/7/6）与 04 §9 首批 40（deer/hare/wolf…含水生 `croc/fish/shark`）不同，无 `evolve_from` 加权 DAG、无 16 位离散特性位、`TraitSet` 位点与 `GenomeLite` 命名不一致，PFT/VEG/REGEN 表未进 `biomes.ron`；`wb_world` 已允许依赖 `wb_api`（R0 `CRATE-05`）但未接入。建议重命名 `SpeciesId`→`SpeciesIdx` 并登记 `wb_data` 迁移任务。
9. **P2-9 `Disturb`/外部扰动接口缺失且未入 open**（全模块；`I6_ECO_REPORT.md:193`）：蓝图 21/WX-15 统一扰动 `disturb(cell, DisturbCause)`（Fire/Flood/Lava/Crater/Landslide/Snow/Blight/Harvest/Locust/人砍伐/农耕）要写 `veg/grazed/recover/stage`；当前 `ecol` 无任何 sink/trait/接口，`i6-wx`（`wb_sim::wx`）也无 eco 对接；热层 `veg/tree` 不更新。需在 R2 定接口与单写者（建议 `wb_world` 提供扰动入口，`ecol` 提供 `apply_disturb` 回调或 `EcoState::disturb`），并与 P1-1 一并裁决。
10. **P2-10 公开 API 边界**：`PftSlowLayer::new(0, 0).init(&map)` 在 `npp.rs:288` `self.width - 1` 减法溢出 panic（overflow-checks 实测）；`PftSlowLayer` 与 `WorldMap` 尺寸不一致时 `monthly_npp` 下标映射悄悄越行/越界；`normalize_255` 对 i32 大值 `c[i]*255`/`total` 溢出、`SpeciesProto::prey_share_q10` 对 `plant_share_q10>1024` 下溢、`EcoConfig` 公开字段 `thr*2`/`spp_cap` 无上界校验。正常地图/默认配置不受影响。
11. **P2-11 内存未盘点**（`fauna.rs:290-328`）：冷侧表 `target_veg` 1 B + `regen_rate` 2 B + `regen_accum` 1 B/格（1024² 4 MiB、2048² 16 MiB）+ slow 4×4 粗格 ≈0.56 B/格 + 因写 target 全图分配 `EcoLayer` ≈2 B/格（1024² 2 MiB）；报告无内存章节，未对照 R0 `MEM-*`/PB §3.1 登记（R0 只登记 NPP 冷层，未登记这 4 B/格新冷层）。
12. **P2-12 测试缺口**：慢层/植被/草食/捕食单测均为 64×64 单区域（`tests.rs:697, 732, 776, 806, 884`），无多区域（>1 region、32×32 块跨区、96×96 边缘区）慢层/月度 NPP 正确性用例；无 `remove_evolved_species` 父下标用例；50 年稳定性快照未固化为单测（仅 10k tick alive≥10）；无属性/随机操作不变量测试（`recover≤target`、`pop==0 || ≥thr` 等）；无 overflow-checks 下极端公开输入测试。
13. **P2-13 文档/规范小事**：`mod.rs:23` 与 `:28-31` 不变式“`recover ≤ target_veg`”仅在写 target 后的新语义下成立、与合同无关；`EcoState` 全部字段 `pub`（外部可直接绕过不变式改 `pop`/`target_veg`，沿用其他模块风格但值得标注）；`step_ecology` 尺寸不匹配时静默返回空 `StepReport`（`mod.rs:140-142`）；`species.rs` 1460 行 / `tests.rs` 1307 行 / `fauna.rs` 1252 行超出 DEV_STANDARDS §3.4 建议 ≤800 行（非硬门禁）；`eco.rs` 的 `ensure_block` 既有 `unreachable!` 被新访问器复用（非本分支新增，不在默认路径触发）。
14. **P2-14 架构归属**：蓝图 04 前言与 §1.3 把“物种账本、承载量、栖息地、Auto-Evo-lite”归 `wb_sim::ecology`，气候/NPP 归 `wb_world::climate`；本模块整体放 `wb_world::ecol`（任务书指定路径，且 `wb_world` 不可依赖 `wb_sim`）。作为最小实现可接受，但融合时需明确 `wb_sim::ecology`（行为/账本/死亡 `kill`）与 `wb_world::ecol`（世界侧慢层/暖层读写）的分工，以及是否把 `ecol` 整体迁往 `wb_sim`。

---

## 3. 独立复核记录

### 3.1 门禁（分支 worktree，`CARGO_TARGET_DIR=E:\rust\target-review-eco`）
| 命令 | 结果 |
|---|---|
| `cargo fmt --check` | ✅ 通过（exit 0） |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ 0 warning（exit 0） |
| `cargo test -p wb_world --lib ecol` | ✅ **39 passed**, 0 failed, 0.15 s |
| `cargo test --workspace` | ✅ 全绿（wb_core 120、wb_world lib 90（含 ecol 39）、property 5、terrain_contract 10、doctest 2 等；无回归） |

### 3.2 合并副本（main e557e4f + 分支新增 + `lib.rs` 1 hunk 解冲突）
- `cargo fmt --check` ✅；`cargo clippy --workspace --all-targets -- -D warnings` ✅；`cargo test -p wb_world` ✅（lib 173 passed，含 ecol 39；property 5；terrain_contract 10；doctest 2）。
- 3-way 文本合并模拟（`git merge-file`，非 git 写）：`lib.rs` 冲突 1 处（模块一览文档表），`eco.rs` / `crates/wb_world/Cargo.toml` / 根 `Cargo.toml` / `Cargo.lock` 冲突 0 处；分支未改 Cargo 清单与锁文件。
- 合并副本 release 实测（含 main 的 `overflow-checks=true`）：
  - bench 交错 A/B（512²，µs/tick）：旧 profile `herb 29.7–33.6 / web 35.7–38.5 / pft 43.5–53.6 / evo 46.2–52.3`；合并 profile `herb 40.5–61.2 / web 44.1–65.0 / pft 72.8–76.0 / evo 76.0–80.6`（共享机高噪声，趋势 +40–65%）；
  - 独立探针（min-of-3，安静窗口）：**1024² `full_web` 232.6 µs/tick、`full_pft` 239.8 µs/tick**；月结 NPP 512² 0.173–0.256 ms；evo_step 0.001–0.002 ms；bootstrap 512² 10.5–18.4 ms；
  - tick 400 慢层单 tick：**5.29–5.42 ms @512²**（`slow_ran` 仅 tick 400；`slow_relax_cells` +16284/16384 粗格，relax 确为 1 次/年）；
  - 金样：`0xd35e_c600_edb9_945d` 在合并 profile release 下复现，`evo_generations=5, new=5, culled=1`；
  - 50 年 128² 默认：逐项复现报告 §5（见 §1 第 12 行）；`full_evo` 512²：`species=30, evo_new=6, evo_culled=0, final_alive=21`，6 个 `auto_evo#24..29` 全部存活，基础 15 存活；
  - 边界：32×32、96×96（2×2 区域、边缘 32 宽区）均无 panic；`EcoConfig` 周期全 0 无 panic；`PftSlowLayer::new(0,0).init()` 在 `npp.rs:288` 溢出 panic；`state_hash` 对 `cfg`/`parent`/`suit_sum` 不敏感（三者均 false）。
- 探针与合并副本位于 `E:/rust/review-eco-merge`（仓外临时件，未写 game/worktree/参考项目代码）；分支 worktree 复核前后 `git status --short` 为空。

---

## 4. 建议与合并顺序

1. **主进程先裁决 P1-1**（`recover` 语义）：推荐案 B（`recover` 回归“恢复剩余季度 ≤20”，植被量入冷侧表/经裁决后回写热层 `veg`），并同步修订 R0 v0.3.1 `C-01/W-01` 交叉引用、04 §1.2/§4.5/§5.3/§5.4 与存档 18B/`SAVE-16` 归属；若选案 A，则升 R0 v0.4 并登记 `aux` 语义（R0-OPEN-03）与 +1 B/格内存。裁决前不宜把 `ecol` 接入火/天气/群系迟滞/06-08 食物接口。
2. **裁决 P1-3**（慢层/月结单 tick 尖峰与 `EcoBudget`）：最低限度把 `slow_refresh` 改为跨 400 tick 的固定工作量游标（每 tick 只处理若干区域/粗格；`EcoBudget` 计入），`monthly_npp` 改脏粗格/游标；并在 R0 v0.4 / 13 章为生态登记子预算（1024² 常规/峰值单列；`EVO` 只计 Background 分区）。
3. **合并流程（建议顺序）**：
   - 先让 main（当前 `e557e4f`）→ `feat/i6-eco` 合并并解 `crates/wb_world/src/lib.rs` 唯一冲突：保留 main 的模块文档（`elem`/`gen`/`worldgen` 行与新导出）+ 追加 `ecol` 文档行、`pub mod ecol;`（`eco` 后）、`pub use ecol::{...}`（`eco` 导出后）；`eco.rs`/清单/锁文件可自动合并。
   - 重跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`。
   - 按 main profile（`overflow-checks=true`）重跑 `bench_ecol -- 1|2|3`，更新 `crates/wb_world/results/eco_run*.txt` 与报告 §4/§7/§8（含 1024² 实测或标注外推口径变化）；报告修正 P2-6 两处数字并补 P2-1/2/8/9/11 open。
   - 再合入 main（`feat/i6-eco` 只改 `wb_world`；与在飞 `i6-wx`（`wb_sim::wx`）、`i6-econ`/`i6-life`（已入 main）无文件级冲突，但 P2-9 的扰动/生态 sink 接口需与 `i6-wx` 对齐；`i6-perf-regress` 若后续改根 profile/基线，需以合并后数字为基线）。
4. 合并前/紧随修 P1-1 裁决、P2-6、P2-10（`PftSlowLayer` 零尺寸守卫）较易；其余 P2 可登记任务后置（但 P2-1/P2-5/P2-8/P2-9 必须进 R0 v0.4 / 后续任务的 open 清单）。

---

## 5. 审校声明

- 只读审校：未修改 `E:/新worldbox项目调查/game-worktrees/i6-eco` 任何文件；未执行 git 写操作（`git log/diff/show/merge-base/archive/worktree list` 均为只读；3-way 合并模拟用 `git merge-file` 在仓外副本进行）；未访问 `repos/`。
- 复核构建产物仅写入 `E:\rust\target-review-eco`、`E:\rust\target-review-eco-base` 与 `E:\rust\review-eco-merge`（均在 E 盘、仓外）；分支 worktree 复核后 `git status --short` 为空。
- 本报告写入 `synthesis/qa/impl-review-i6-eco.md`，摘要写入 `synthesis/qa/impl-review-i6-eco-SUMMARY.md`（参考项目设计库文档，不涉及 game 仓库）。

---

## 6. 修复复验（`i6-eco-fix`，2026-12-17）

> 修复分支：`feat/i6-eco`（worktree `E:/新worldbox项目调查/game-worktrees/i6-eco`）；已 `git merge main`（合并提交 `6936fdf`，解 `crates/wb_world/src/lib.rs` 模块文档表 1 处冲突：保留 main 的 `elem` 文档行 + 追加 `ecol` 行）；修复提交见分支 HEAD。仅改 `i6-eco` worktree/分支；未 push/merge 到 main。

### 6.1 P1 逐项复验

| 项 | 结论 | 复验要点 |
|---|---|---|
| **P1-1 `recover` 语义越界** | **已闭合（按主进程裁决，审校建议案 B 最保守可测语义）** | ① `EcoLayer.recover` 回归 `C-01/W-01`：恢复剩余季度 `0..=20`（`RECOVER_MAX_QUARTERS=20`，100 tick/季＝`SEASON_TICKS`，每季 −1）；目标/现存植被量迁入冷层侧表 `EcoState.target_veg`/`veg`，bootstrap/慢层/植被步不再写 `recover`（暖层恢复稀疏：bootstrap `allocated_blocks()==0`，仅采食/恢复分配）。② 新增唯一恢复入口 `EcoState::recover(map, region, species, quarters) -> Result<RecoverReport, EcoRecoverError>`：越界区域/物种（含幻影演化槽：`id`/世代/亲代自洽校验）→ `RegionOutOfRange`/`SpeciesOutOfRange`；`alive==false` → `ExtinctSpecies`（不复活已灭绝物种）；非合法生态位（`K < 2×thr` 或 `region_target_stock==0`）→ `IllegalNiche`；`quarters ∉ 1..=20` → `QuartersOutOfRange`；重复恢复 → `AlreadyRecovering`（同区域任意物种在恢复中）/`AlreadyPresent`（已有种群）；失败时状态逐位不变；成功仅写合法植被生态位格（`target_veg>0`）的 `recover=quarters`、`recover_init`、清 `veg/regen_accum`、保守播种 `clamp(K/8, thr, 4×thr).min(K)`；不消耗随机流、不改热层、全量入 `state_hash`。③ 恢复季度步 `step_recovery`（`SEASON` 100 tick，`recover_pending` 全 0 时零开销跳过；受 `EcoBudget` 切片、`recover_cursor` 续做）；恢复期植被按 `progress=(init−recover)/init` 曲线封顶目标；`1→0` 清 `recover_init` 并计 `recoveries_completed`。④ 裁决理由/接口语义已写入 `docs/I6_ECO_REPORT.md` §3.6。⑤ 边界测试：`recover_rejects_illegal_species_extinct_out_of_range_and_duplicate`、`recover_countdown_is_quarterly_bounded_and_veg_regrows_along_curve`、`recover_is_deterministic_hash_covered_and_rejects_phantom_evolved_species`、`recovery_countdown_respects_budget_slices`。残留 open：热层 `veg/tree` 回写、`state.stage`/群系迟滞相变（`recover>0` 阻挡）待 R2 接 `wb_world::climate`/FIRE（报告 §8 open-1）。 |
| **P1-2 基准与预算** | **已重跑 3 次（合并后 profile，`wb_world` release `overflow-checks=true`）；gap 如实登记** | 合并 `main` 后按 D-10 重跑 `bench_ecol -- 1|2|3` → `results/eco_run{1,2,3}.txt`（新增 1024² 实测、`worst_tick_us`、`full_pft_sliced`）。**1024² `full_pft` 中位 @@PFT1024@@ µs/tick（3 次范围 @@PFT1024_RANGE@@；安静窗口探针 247–266 µs）**：> `STG-7` 1024² 常规 0.20 ms（约 @@GAP_PFT1024@@×、峰值 0.30 ms 的 @@GAPPEAK_PFT1024@@×）——**超预算 gap 保留**（未改预算口径/未删对比）；另按主进程 R-3 独立子预算（1024²/32 种合计 0.9–1.0 ms：ECOLOGY ≤0.35 / VEG(+GRAZE) ≤0.25 / CLIMATE/NPP ≤0.30）在范围内（摊薄子项均达标，§4.4）。512² `full_pft` 中位 @@PFT512@@ µs（×4 外推 @@EST1024@@ µs ≈ 1024² 实测）。低风险优化已做并记录前后（LUT、u64→u32 慢层目标、`normalize_255` 倒数乘、植被步稳态短路/zip、bootstrap/slow 不再写暖层；§4.5）；后续优化计划见报告 §4.6。 |
| **P1-3 慢层/长任务未受 `EcoBudget` 约束** | **已闭合** | 月结 NPP（40 tick）、PFT 慢弛豫+区域摘要/目标刷新（400 tick）、恢复季度扫描（100 tick）均按 4×4 粗格工作单元切片；`EcoBudget` 新增 `max_coarse`/`max_slow_regions` 与 `EcoBudget::slow_slice(coarse, regions)`（`limited(mr, mc)` 同步启用切片）；未完成分片由 `month_cursor`/`relax_cursor`/`slow_region_cursor`/`recover_cursor` 续做（不丢工作；`slow_slices_deferred` 计数）；`max_regions` 改为每次调用共享（灭绝+草食+捕食合计 ≤ `max_regions`）。最坏 tick：512² `full_pft` **@@W512@@ µs → @@SW512@@ µs**（约 @@IMP512@@× 改善）；1024² **@@W1024@@ µs → @@SW1024@@ µs**（约 @@IMP1024@@×；切片场景 `worst_tick_us` 中位 @@SW1024@@ µs，安静窗口约 0.8–1.1 ms）。测试：`slow_layer_is_sliced_by_budget_and_matches_unlimited`、`monthly_npp_is_sliced_by_budget_and_matches_unlimited`、`sliced_budget_keeps_up_without_backlog_and_bounds_work`、`slow_slice_budget_keeps_up_at_512_with_bench_budget`、`recovery_countdown_respects_budget_slices`（切片与 unlimited 冷层产物逐位一致、每 tick 粗格 ≤ 预算、无积压）。 |
| **P1-4 报告“6 代”不一致** | **已闭合** | `run_ticks(0, 400*6)` 触发 tick 400/800/1200/1600/2000 = **5 代**；报告 §3.5/§4/§6 已勘误；金样测试断言 `evo_generations == 5`；新金样 `0x327e_6157_29dd_ebe8`（状态哈希覆盖扩展后重算）；`full_evo` 说明修正为 `alive=21 = 15 基础 + 6 演化，evo_culled=0`（`last_culled=1` 为 `bench_evo_step` 9 次独立调用计数）。 |

### 6.2 P2 处理

- 修复 10 项：P2-1（`report.ecology_ran` 仅到期处理时为真；周期/流口径偏差登记 §8）、P2-3（`carrying_capacity` 文档、`mean_temp` 四舍五入）、P2-4（`block_slices_mut_untracked` + `mark_block_dirty`，ecol 仅在实际变更/新分配时置脏；植被步稳态不置脏）、P2-5（`remove_evolved_species` 子代父下标改指亲代、`parent>idx` 递减、`id` 重编、`recover_pending` 列压缩）、P2-6（报告数字）、P2-7（`state_hash` 覆盖 cfg/物种全字段/parent/suit_sum/summaries/slow.climate_*/新冷层表/游标）、P2-10（`PftSlowLayer` 零尺寸/尺寸不一致守卫、`normalize_255` u64 倒数乘不溢出、`prey_share_q10` 饱和、`thr.saturating_mul(2)`）、P2-12（+15 项测试：恢复边界/切片/多区域/remove/hash/溢出/脏位）、P2-13（文档/不变量）。
- 登记 4 项（报告 §8）：P2-2（PFT 顺序/`RELAX_Q10`/粗格采样）、P2-8（`SpeciesId`→`SpeciesIdx` 重命名/`wb_data` 接入）、P2-9（`Disturb` 统一扰动接口待 R2，与 `i6-wx` 单写者边界）、P2-11（内存盘点：冷层 6 B/格）、P2-14（`wb_world::ecol` vs `wb_sim::ecology` 归属）。

### 6.3 门禁复跑（`CARGO_TARGET_DIR=E:\rust\target-eco`）

| 命令 | 结果 |
|---|---|
| `cargo fmt --check` | ✅ 通过 |
| `cargo clippy --workspace --all-targets -- -D warnings` | ✅ 0 warning |
| `cargo test --workspace --locked` | ✅ 全绿（无回归） |
| `cargo test -p wb_world --lib ecol --locked` | ✅ **54 passed**（`tests.rs` 53 + `species.rs` 1），0 failed |
| `bench_ecol -- 1|2|3`（合并后 profile） | ✅ 3 次完成、守卫全过；结果写入 `crates/wb_world/results/eco_run{1,2,3}.txt` |

### 6.4 结论

P0×0；P1×3 全部处理（P1-1 按裁决落地并记录、P1-2 已按最新 profile 重测并如实登记 STG-7 gap / R-3 口径、P1-3 切片修复并有测试与最坏 tick 数字、P1-4 已勘误）；P2 修复 10 项、登记 4 项；fmt/clippy/test 全绿。**建议可合并入 main**（合并后注意：`docs/I6_ECO_REPORT.md` 的基准数字为共享机 3 次中位，噪声范围大，建议在空闲机复测 1024² 复核；后续优化项见报告 §4.6）。
