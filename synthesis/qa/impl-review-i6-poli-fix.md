# I6 `wb_sim::poli` 修复复验（`i6-poli-fix`，`feat/i6-poli`）

> 对象：`E:/新worldbox项目调查/game-worktrees/i6-poli`，分支 `feat/i6-poli`；修复提交 `841af7f` + 合并 main（`ec15ce0`，经 `5e37b6e`）`5715d69` + 报告/基准刷新提交。
> 依据：`synthesis/qa/impl-review-i6-poli.md`（有条件通过 8.5/10；P0=0，P1×2，P2×14）。
> 环境：rustc/cargo 1.100.1；`CARGO_TARGET_DIR=E:\rust\target-poli`；未写 C 盘；未 push/merge 到 main。

## 结论

**通过（复验）：P1×2 全部闭合，P2×14 全部处置（代码修复 11 项 + 文档/报告 3 项；P2-13/P2-14 为部分修复并保留 open 集成项）；门禁全绿。**

## 1. P1 闭合

| 编号 | 处置 | 证据 |
|---|---|---|
| P1-1 `cycle_war` 复活已结算战争/幻影 `BorderClash` | 已修：`cycle_war` 取到战争后与 `war_mut` 写回前两次复查实时 `phase`；冲突前确认双方 `realms.is_live`，任一已灭→`settle_war_silently`（不输出 `BorderClash`/`TruceSigned`/`WarAnnexed`）；`finish_war_truce`/`finish_war_annex` 同样复核存活与阶段 | 回归 `war_multi_front_annex_settles_sibling_war_without_phantom_clash`：W1(r1 vs r2, 100/5) + W2(r3 vs r2, 100/100) 同 tick `cycle_war`；断言 W1 吞并 r2、W2 `phase=Settled`/`settled_at=Some(0)`/`round=0`、`BorderClash` 仅 1 次（无 WarId(2)）、无 `TruceSigned(2)`/`WarAnnexed(2)`、`RealmCollapsed(r2)` 恰 1 次、再次 `cycle_war` 无新事件。10k 双实例确定性测试仍通过。 |
| P1-2 基准未在 main profile（`overflow-checks=true`）复测 | 已修：合并 main 后在 main profile 下重跑 `POLI_BENCH_RUN=1..3`，刷新 `crates/wb_sim/results/poli_run{1,2,3}.txt` 与 `docs/I6_POLI_REPORT.md` §4/§6，注明 profile；补跨进程金值 `state_hash=0xd2a0f65683986e8c` | 3 次独立 release 进程均 `events_per_run=469`、同哈希（469 为修复 P2-4/P2-5/P2-6 后预期值，原 539）；数字：128² 0.207–0.426 ms、256² 0.787–1.565 ms、512² 3.135–5.624 ms、外交 decay+scan 5.22–7.04 µs、10k 生命周期 0.610–0.686 µs/tick（0.31–0.34% of BUD-CYC）。 |

## 2. P2 处置（14 项）

- **P2-1** 报告数字更正：`lib.rs +14`→`+7`；倍率上限 2.6×；补生命周期基准领土静止口径。
- **P2-2** `Settlement.realm` 字段文档注明与 08 `civil` 为有意别名（open-10）。
- **P2-3** 建国六条件/并入条件简化登记 open-11。
- **P2-4** `cycle_migration`：`Colony` 无候选目的时跳过（不抽人口/不产事件）；`Refugee` 无安全目的地仍记 `homeless_total`；`migration_no_trigger_and_homeless` 更新。
- **P2-5** 对称吞并：`new_def==0 && new_att>=3` 或 `new_att==0 && new_def>=3`；回归 `war_defender_annexes_attacker_when_attacker_collapses`。
- **P2-6** 附庸不能主动宣战（`VassalCannotDeclareWar`）；同盟期宣战返回独立错误 `AllianceActive`（不再复用 `TruceActive`）；`declare_war`/`sign_alliance`/`sign_truce`/`make_vassal` 覆盖关系前静默移除旧条约（`remove_pair_treaties`）；宗主向附庸宣战解除附庸链；回归 `diplomacy_vassal_cannot_declare_war_and_stale_treaties_superseded`。
- **P2-7** `ChronicleKind` 新增 `AllianceSigned`(12)/`Vassalized`(13)，不再误记 `RealmJoin`/`Annexed`；回归 `chronicle_treaty_kinds_alliance_and_vassal_are_distinct`。
- **P2-8** `state_hash` 补 `config` 全字段、各表 `next_id()` 高水位、`territory_dirty`/`territory.stats`、`chronicle`、`life_events`；bench 输出金值哈希；回归 `state_hash_covers_config_and_set_config_validates`。
- **P2-9** `add_population` `saturating_add`；`cycle_war` 战力 `u64` 中间量；`RealmStore::found_with_id` `saturating_add` + `found()` 在 `u64::MAX` 返回 `IdOutOfRange`；`PoliWorld.config` 私有化 + `config()`/`set_config()` 校验 + `step()` `debug_assert!`；`expand_influence` 半径 `saturating_add`；回归 `overflow_prone_inputs_are_saturating_and_idempotent`。
- **P2-10** `convert_faith` 文档注明返回**旧信仰**。
- **P2-11** `found_settlement` 事件人口与存储同夹取 `MAX_POPULATION`；回归 `found_settlement_clamps_event_population`。
- **P2-12** `TerritoryField::new` 上限 `MAX_TERRITORY_CELLS = 16M`（4096² 允许、65535² 拒绝）；`recompute` 文档写明越界/0 种子静默跳过、创建期严格校验；回归 `territory_rejects_oversized_grid`。
- **P2-13**（部分）`arrive_due` 抵达输出 `LifeEvent::MigrationArrived{group,to,count}`；`where_of` 与 i6-life `Where` 映射保留 open-14。
- **P2-14**（部分）`cycle_migration` 每周期惰性重建 in-war 政权集合 `BTreeSet<RealmId>`，`pick_migration_target` 不再逐候选全表扫描关系；压力基准保留 open-16。

## 3. 合并 main

- `git merge main`（`5e37b6e`，随后再合 `ec15ce0`）：唯一冲突 `crates/wb_sim/src/lib.rs`，解决为并集（保留 `econ`/`life`/`poli` 的 `pub mod` 与 `pub use`，`phase` 导出以 main 为准）；未改动其他 crate 语义。
- 合并后 `Cargo.toml` 含 `[profile.release.package.wb_sim] overflow-checks = true`（P1-2 口径）。

## 4. 复验门禁（worktree `E:/新worldbox项目调查/game-worktrees/i6-poli`，`CARGO_TARGET_DIR=E:\rust\target-poli`）

| 门禁 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0（0 warning） |
| `cargo test --workspace --locked` | exit 0：**997 passed / 0 failed / 3 ignored**（`wb_sim` 213 passed / 2 ignored） |
| `cargo test -p wb_sim --lib poli --locked` | **48 passed / 0 failed / 1 ignored**（基准；原 40 + 新回归 8）；`wb_poli` 不是独立 crate，`cargo test -p wb_poli` 无匹配包（已以 `wb_sim` 子模块测试代替） |
| release 基准 `POLI_BENCH_RUN=1..3 cargo test --release -p wb_sim --lib poli::bench -- --ignored --nocapture` | 3 次 exit 0；`events_per_run=469`、`state_hash=0xd2a0f65683986e8c` 逐位一致 |
| 零外部依赖 / `#![forbid(unsafe_code)]` | 保持（未改 `Cargo.toml` 依赖；`wb_sim` 根 forbid unsafe） |

## 5. 剩余风险 / open

- `wb_poli` 不是独立 crate（任务书 `cargo test -p wb_poli` 无此包；测试在 `wb_sim` lib `poli::tests`）。
- P2-13 `where_of` 整镇粒度、P2-14 压力基准未做（已在报告 open-14/16 登记）。
- `T-07`（`TAX` 0x0071 / `Realm.treasury`）仍未实现（open-3）；与 main 的 `econ` 单一写者裁决仍待主进程。
- 合并后的 `lib.rs` 若再与其他在飞 `wb_sim` 分支（ai/story/wx）冲突，仍按并集处理。
