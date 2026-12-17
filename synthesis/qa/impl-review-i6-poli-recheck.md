# I6 `wb_sim::poli` 修复复验报告（任务 `review-i6-poli-recheck`）

> 复验对象：`E:/新世界box项目调查/game-worktrees/i6-poli`，分支 `feat/i6-poli`，HEAD `46a0b23`（修复 `841af7f` + 合并 main `ec15ce0`（`5715d69`）+ 基准刷新 `06a6c67` + 报告 `46a0b23`）。
> 依据：`synthesis/qa/impl-review-i6-poli.md`（原审校：有条件通过；P0=0，P1×2，P2×14）；修复记录 `synthesis/qa/impl-review-i6-poli-fix.md`。
> 环境：rustc/cargo 1.100.1；`CARGO_TARGET_DIR=E:\rust\target-recheck-poli`（基准另用 `E:\rust\target-recheck-poli-rel`）；只读复验，未改分支源码/未合并/未 push；结束后 worktree `git status --short` 为空。

## 0. 复验结论

**通过（Pass）；可合并。** P1 闭合 **2/2**；P2 处置 **14/14**（其中 P2-13、P2-14 为部分修复并已登记 open-14/open-16；另原审校流程项「提交信息正文」实际未落实，见 §3 细项）；poli 测试 **48 passed**（40 + 8 回归，另 1 ignored 基准）；workspace **997 passed / 0 failed / 3 ignored**；`fmt` / `clippy -D warnings` / `test --workspace --locked` 全绿；release（main profile `overflow-checks=true`）基准独立复现 `events_per_run=469`、`state_hash=0xd2a0f65683986e8c`；与当前 main 合并树无冲突且 `wb_sim` 测试全过。遗留 3 项 open（`where_of` 映射、压力基准、TAX 写者裁决）均**不阻塞合并**，建议转后续任务。

## 1. P1 闭合核对

### P1-1 `cycle_war` 复活已结算战争 / 幻影 `BorderClash` — **已闭合**

- 代码（`crates/wb_sim/src/poli/mod.rs:1676-1853`）：
  - `war_ids` 快照仍过滤 `Settled`，循环内取到 `war` 后**再次**判断 `phase == Settled → continue`；
  - 战斗前确认 `realms.is_live(attacker) && is_live(defender)`，任一已灭 → `settle_war_silently(wid, tick)`（仅置 `Settled`+`settled_at`，不产出 `BorderClash`/`TruceSigned`/`WarAnnexed`）；
  - `war_mut` 写回前再次复核 `phase == Settled`（不复活）；随后写 `Active`、round、兵力、score，输出 `BorderClash`；
  - `finish_war_truce` / `finish_war_annex` 均重读战争、复核 `Settled`、复核双方存活与「胜/败方确为该战参战方」，否则静默结算；
  - `on_realm_collapsed`（`diplomacy.rs:714-746`）把涉及已灭政权的未结战争置 `Settled`（`settled_at=Some(tick)`），`cycle_war` 后续战争实时跳过。
- 状态机检查：`Declared → Active → Settled` 单向；全仓库 `w.phase = ...` 仅 `Declared`（新建）、`Active`（战斗写回前已判 `Settled`）、`Settled`（三处终止路径 + `on_realm_collapsed`），**无 `Settled` 回退/复活路径，无环**；`settle_war_silently`/`finish_war_*` 幂等。
- 对称性：`new_def == 0 && new_att >= 3`（攻方胜）或 `new_att == 0 && new_def >= 3`（守方胜）→ `finish_war_annex(wid, winner, loser, tick)`，守方胜时 `realms.collapse(attacker, AnnexedBy(defender))`、释放聚落改属胜方、`on_realm_collapsed(loser)`、`WarAnnexed{winner, loser}` 对称正确；双方同时归零/兵力 `<3` 落 `finish_war_truce`（边界合理）。
- 回归测试有效：`war_multi_front_annex_settles_sibling_war_without_phantom_clash`（W1=r1→r2 吞并、W2=r3→r2 同 tick）：断言 W1 `Settled/round=1`、W2 `Settled/settled_at=Some(0)/round=0`、`BorderClash` 仅 1 次、无 `WarId(2)` 的 `BorderClash`/`TruceSigned`/`WarAnnexed`、`RealmCollapsed(r2)` 恰 1、再次 `cycle_war` 无新事件。**变异复验**：在临时导出副本中移除实时复核（还原旧逻辑）后该测试失败（实测 `left: Active, right: Settled`，tests.rs:2147），确认非空转。

### P1-2 基准未在 main profile 复测 — **已闭合**

- 合并 main（含 `[profile.release.package.wb_sim] overflow-checks = true`，根 `Cargo.toml` 已核对）后重跑 `POLI_BENCH_RUN=1..3`，刷新 `crates/wb_sim/results/poli_run{1,2,3}.txt`、报告 §4/§6 并注明 profile 与口径。
- 独立复跑（当前 main + `feat/i6-poli` 合并树快照，release）：`events_per_run=469`、`state_hash=0xd2a0f65683986e8c`（与结果文件/报告逐位一致）；10k 生命周期 **0.606 µs/tick**（报告 0.610–0.686）；128² 0.199–0.244 ms、256² 0.817–0.846 ms、512² 3.080–3.231 ms、外交 decay+scan 5.676 µs，均落在报告区间；512² 每 16 tick 全量重算超 BUD-CYC 已在 open-5 如实披露。
- 原有人口/事件变化（539→469）与 P2-4/P2-5/P2-6 修复一致，报告已说明。

## 2. P2 处置逐项核对（14/14）

| 编号 | 核对结果 | 证据 |
|---|---|---|
| P2-1 报告数字 | 已改（`lib.rs +7`；倍率上限 2.6×；补领土静止口径）。小口吻：新数据中位倍率上限实测 2.34×（lifecycle op）、2.25×（nearest），「约 1.2–2.6×」为近似表述，不阻塞 | 报告 §1/§4；`poli_run{1,2,3}.txt` 对拍 |
| P2-2 `realm` vs `civil` | 已修（`Settlement.realm` rustdoc 注明 08 `civil` 有意别名；open-10） | `settlement.rs:94-100`；报告 open-10 |
| P2-3 建国/并入条件简化 | 已修（open-11 登记） | 报告 open-11 |
| P2-4 Colony 无目的抽人 | 已修（`kind==Colony && dest.is_none() → continue`，不扣人/不发事件；Refugee 无安全目的仍记 `homeless_total`）；`migration_no_trigger_and_homeless` 更新后覆盖两种情形 | `mod.rs:1947-1952`；tests.rs:1811-1845 |
| P2-5 对称吞并 | 已修（攻/守归零对称分支）；回归 `war_defender_annexes_attacker_when_attacker_collapses`；**变异复验**移除守方分支后该测试失败（`assertion failed: !w.realms.is_live(r1)`，tests.rs:2206） | `mod.rs:1751-1758,1802-1853` |
| P2-6 附庸宣战/错误名复用/旧条约残留 | 已修：`VassalCannotDeclareWar(attacker)`；`AllianceActive` 独立变体；`remove_pair_treaties` 用于 `declare_war`/`sign_alliance`/`sign_truce`/`make_vassal`；宗主向附庸宣战解除 `vassal_senior` 链；回归 `diplomacy_vassal_cannot_declare_war_and_stale_treaties_superseded` 与 `diplomacy_alliance_requires_opinion_and_expires` 同步更新 | `diplomacy.rs:302-330,414-426,460-468,509-510,601-609` |
| P2-7 编年史误标 | 已修：` ChronicleKind::AllianceSigned(12)/Vassalized(13)`，`chronicle_for` 映射；回归 `chronicle_treaty_kinds_alliance_and_vassal_are_distinct` | `mod.rs:744-766,858-867` |
| P2-8 `state_hash` 遗漏 | 已修：config 全 31 字段、6 张表 `next_id`/`next_war_id`/`next_treaty_id`、`territory_dirty`+`territory.stats`、`chronicle`、`life_events`（含新变体）、迁移 `next_id`；bench 输出跨进程金值哈希；回归 `state_hash_covers_config_and_set_config_validates` | `mod.rs:2039-2231`；`bench.rs:346-363` |
| P2-9 溢出/校验绕过 | 已修：`add_population` `saturating_add`；`cycle_war` 战力 `u64` 中间量并夹回 `u32`；`RealmStore::found_with_id` `saturating_add` + `found()` 在 `next_id==u64::MAX` 返回 `IdOutOfRange`；`config` 私有化 + `config()`/`set_config()`（`validate`）+ `step()` `debug_assert`；`expand_influence` `saturating_add`；回归 `overflow_prone_inputs_are_saturating_and_idempotent` | `settlement.rs:299-311`；`realm.rs:122-180`；`mod.rs:898-903,968-989,1407-1412,1706-1725` |
| P2-10 `convert_faith` 返回值 | 已修（rustdoc 写明返回旧信仰；no-op 返回当前信仰） | `mod.rs:1262-1264` |
| P2-11 事件人口未夹取 | 已修（`population.min(MAX_POPULATION)` 同用于存储与事件）；回归 `found_settlement_clamps_event_population` | `mod.rs:1105` |
| P2-12 领土粗格上限/静默跳过口径 | 已修：`MAX_TERRITORY_CELLS = 16M`（4096² 允许、4097×4096 与 65535² 拒绝）；`recompute` 文档写明越界/0 种子静默跳过与创建期严格校验；回归 `territory_rejects_oversized_grid` | `territory.rs:30-36,98-104,178-185` |
| P2-13 `arrive_due` 死参数 / `where_of` 映射 | **部分**：`arrive_due` 真正写入 `LifeEvent::MigrationArrived{group,to,count}`（并纳入 state_hash）；`where_of` 整镇粒度、与 06 `Where` 映射仍待集成 → open-14（如实登记） | `migration.rs:170-216,254-261` |
| P2-14 难民目标 O(S²R²) / 压力基准 | **部分**：`cycle_migration` 每周期惰性重建一次 `BTreeSet<RealmId>` 在战政权集合，`pick_migration_target` 不再逐候选全表扫描；64 政权/1024 聚落/持续领土重算压力基准仍缺 → open-16（如实登记） | `mod.rs:1912-1929,1985-2011` |

> 计数口径：修复报告「代码 11 + 文档 3」＝把 2 项 rustdoc 归入文档（P2-2、P2-10）与报告类（P2-1、P2-3）统筹；实质 14 项全部有对应改动/登记。**残留细项**：原审校流程项「提交信息缺正文（DEV_STANDARDS §9）」在修复记录 §9 标为「已修：提交信息含正文」，但 `git show -s --format=%B 841af7f` **只有标题行、正文为空**（亦无 `Co-Authored-By` 行）；修复提交 `5715d69`/`06a6c67`/`46a0b23` 同样无正文。非代码阻塞，但报告陈述与事实不符，建议修正记录或在后续提交补齐规范（不改写历史）。

## 3. 新增 8 条回归测试有效性

- 位置：`crates/wb_sim/src/poli/tests.rs:2117-2433`；`grep -c '#\[test\]' tests.rs = 48`（原 40 + 8）；每条断言数：15 / 8 / 12 / 6 / 7 / 2 / 3 / 6，非空转。
- 逐条是否测到原 bug：
  1. `war_multi_front_annex_settles_sibling_war_without_phantom_clash` — 测 P1-1（含 W2 `Settled`/`round=0`/无幻影事件/幂等）；**变异复验失败**（见上）。
  2. `war_defender_annexes_attacker_when_attacker_collapses` — 测 P2-5 对称吞并；**变异复验失败**（见上）。
  3. `diplomacy_vassal_cannot_declare_war_and_stale_treaties_superseded` — 测 P2-6（附庸不能宣战宗主/第三方、过期停战被宣战覆盖后不再发残余 `TreatyExpired`、`AllianceActive`、`make_vassal` 覆盖旧停战、末态 `treaty_count==2` 自洽）。
  4. `chronicle_treaty_kinds_alliance_and_vassal_are_distinct` — 测 P2-7（新判别码 12/13、不出现 `RealmJoin`/`Annexed`）。
  5. `overflow_prone_inputs_are_saturating_and_idempotent` — 测 P2-9（`i64::MAX/MIN` 人口、`u32::MAX` 兵力一轮战斗、`found_with_id(u64::MAX)` 后自动 `found` 返回 `IdOutOfRange`）。
  6. `found_settlement_clamps_event_population` — 测 P2-11（存储与事件人口一致夹取）。
  7. `territory_rejects_oversized_grid` — 测 P2-12（65535² / 4097×4096 拒绝；4096² 在常量上限内）。
  8. `state_hash_covers_config_and_set_config_validates` — 测 P2-8（不同 config 哈希分叉；非法 config 被拒且不改状态；合法 `set_config` 改变哈希）。
- 未发现假阳性（断言均针对被修行为/公开契约）；`migration_no_trigger_and_homeless` 与 `diplomacy_alliance_requires_opinion_and_expires` 已同步更新以匹配新语义。

## 4. 合并 main（`ec15ce0`）核对

- `git merge-base ec15ce0 46a0b23 == ec15ce0`（ec15ce0 为 46a0b23 祖先）；`git diff ec15ce0..46a0b23 --stat`：**14 文件 / +8044 −0**，全部为 `crates/wb_sim/src/poli/**`、`results/poli_run{1..3}.txt`、`docs/I6_POLI_REPORT.md` 与 `crates/wb_sim/src/lib.rs +7`（仅追加 `pub mod poli;` 与 `pub use poli::{...}`），**无任何 main 侧删除/回退**。
- `5715d69`（merge main）对 main 侧文件无改动（仅并集 `lib.rs` 与根 `Cargo.toml` 取 main 版）；合并树对 `ec15ce0` 零删除行。
- main 后续已前进（当前 main tip `3442e42`，含 `ai`/`story`/`audio` 合并）：用 `git merge-tree --write-tree main feat/i6-poli` 模拟（4d45329 时点）**无冲突**，导出合并树 `cargo fmt --check` 0、`cargo test -p wb_sim --locked` = **332 passed / 0 failed / 3 ignored**（含 poli 48），`lib.rs` 同时保留 ai/econ/life/phase/poli/story 导出。合入前仍需按主进程流程在最新 main 上做一次真实合并+门禁。

## 5. `wb_poli` crate 核对

`wb_poli` **不是独立 crate**：`crates/` 无 `wb_poli`，workspace members 无该包；实现在 `wb_sim::poli` 子模块（`crates/wb_sim/src/poli/{mod,settlement,realm,territory,diplomacy,culture,migration,bench,tests}.rs`，共 7693 行）。`cargo test -p wb_poli` 无匹配包；正确命令为 `cargo test -p wb_sim --lib poli --locked`。修复记录已如实说明。

## 6. 门禁复跑（本复验独立执行）

| 门禁 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0（0 warning；仅 cargo 对 wb_sim/wb_narrative 同名 example `bench` 的 output filename collision 提示，属 main 既有） |
| `cargo test --workspace --locked` | exit 0：**997 passed / 0 failed / 3 ignored**（合计 44 个 test binary/doctest；`wb_sim` lib 212 passed + 2 ignored + `pipeline_smoke` 1 passed = 213 passed） |
| `poli` 子模块测试（日志核对） | **48 passed**（`test poli::tests::*` 48 条全 ok；`poli::bench::run_poli_bench` 1 ignored） |
| release 基准（main profile，overflow-checks=true；合并树快照） | exit 0：`events_per_run=469`、`state_hash=0xd2a0f65683986e8c`、10k 生命周期 0.606 µs/tick；数字与 `results/poli_run1.txt` 区间一致 |
| 零外部依赖 / `#![forbid(unsafe_code)]` | 保持（未改 `wb_sim/Cargo.toml` 依赖；lib.rs 根 forbid） |

> 备注：修复记录/报告写「`wb_sim` 213 passed / 2 ignored」，实测 lib 212 + 集成 1 = 213，口径一致。

## 7. 遗留 open 三项评估（是否阻塞合并）

1. **`where_of` 映射（open-14 / P2-13 余项）**：`MigrationState::where_of` 仍为整镇粒度（「该镇有在途群体 → `InTransit(min id)`，否则 `AtSettlement`」），`MigrantWhere` 与 i6-life/06 `Where`/`Presence` 形状不同；当前仅模块内占位、无跨 crate 调用。**不阻塞合并**；建议后续 06 集成任务统一映射（并在 `LifeEvent`/`From` 接口处定契约）。
2. **压力基准（open-16 / P2-14 余项）**：64 政权 / 1024 聚落 / 持续领土重算稳态压力基准未补；但 O(S²R²) 算法问题已修（in-war 集合缓存），且 512² 全量重算超 BUD-CYC 已在 open-5 披露。**不阻塞合并**；建议转 I6 性能/基准 follow-up（随 08 §10 局部重算一并做）。
3. **TAX 写者裁决（open-3）**：`poli::Realm.treasury` 恒 0 占位、无写者；main 的 `wb_sim::econ`（T3-lite）已有自己的 `market.treasury`/税收集合，两套不相交、取名不冲突（合并树编译/测试通过）。**不阻塞合并**；须由主进程裁决单一写者/接口（建议：econ 写 `treasury`，poli 仅读或移除占位字段），在把 econ 接入主循环前定案。

## 8. 非阻塞小项（建议修正记录，不要求现在改代码）

- `docs/I6_POLI_REPORT.md` §1 交付表行数/测试数为修复前旧值（`mod.rs 2017`→2232、`tests.rs 2100/40 个`→2433/48 个、`bench.rs 416`→418、`diplomacy.rs 702`→747 等），与 §5（48）不一致；建议后续文档收口时刷新。
- 修复提交 `841af7f` message 无正文（无「为什么/怎么做/验证证据」与 `Co-Authored-By`），与报告 §9「提交信息含正文」及 open-18 表述不符；不改写历史，后续提交补齐。
- 报告 §4「run2/run3 约 1.2–2.6×」与实测中位倍率（≤2.34×）略有出入，属近似措辞。
- 附庸不能宣战的新守卫会使 `cycle_diplomacy` 自动宣战在「较强一方为附庸」时静默跳过该对（`let _ = declare_war`）；符合 08 §6 方向，记录备查。

## 9. 复验环境与复核命令

- worktree：`E:/新世界box项目调查/game-worktrees/i6-poli`（只读；`CARGO_TARGET_DIR=E:\rust\target-recheck-poli`）。
- 合并树/变异快照：`git archive <merge-tree>` 导出到 `E:/rust/recheck-poli-merge`（临时，用后清理），release 基准用 `E:\rust\target-recheck-poli-rel`。
- 命令：`cargo fmt --all -- --check`；`cargo clippy --workspace --all-targets --locked -- -D warnings`；`cargo test --workspace --locked`；`POLI_BENCH_RUN=1 cargo test --release -p wb_sim --lib poli::bench -- --ignored --nocapture`；`git diff ec15ce0..46a0b23 --stat`；`git merge-base ec15ce0 46a0b23`；`git merge-tree --write-tree main feat/i6-poli`；变异复验（临时副本中移除 `cycle_war` 实时复核与守方吞并分支后重跑两条回归测试 → 均 FAILED）。
- 清理：临时导出目录与日志在复验后删除；未对 `game` 仓库/worktree 做分支、工作区或提交改动（`git status --short` 均为空）。
