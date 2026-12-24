# 合并报告 · `fix/life-names`（确定性人名 + entity_ext name_key / resolve_name）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`fix/life-names` @ `010f34b`（`739aef1` feat + `010f34b` note）
- 合并提交：**`1627c4d`**（`--no-ff`，5 文件冲突手工并集）
- 前一个 main：`bc0caf3`（`impl-life-births-v1`）
- tag：`impl-life-names-v1` → `1627c4d`
- 依据：`tmp/recovery/REVIEW-fixes-b.md`（8.0/10 有条件通过，P0=0/P1=2/P2=5）；`impl-review-life-names-2026-12-21-SUMMARY.md`

## 1. 冲突与解

| 文件 | 解 |
|---|---|
| `content/manifest.ron` | `node content/tools/author/build_manifest.mjs` 在合并树重生成（142 个 .ron，含 `names/person_names.ron`） |
| `crates/wb_sim/src/session/host.rs` | `build_view` 同时收集 `ext_entities`（main T5/P07）与 `names`（life-names）；`SimView::new` 传 `ext_entities, names`；保留 `person_name(id)` 访问器 + main `population()` 文档（不含 fauna） |
| `crates/wb_sim/src/session/systems.rs` | trait 并集：`snapshot_ext_entities(tick)`（默认空）+ `snapshot_names()`（默认空）；`LifeSystem` 同时实现两者（`human_ext_view` 的 `name_key = person.name_key()` + `snapshot_names()` 去重表） |
| `crates/wb_sim/src/session/view_source.rs` | `SimView` 字段 `ext_entities` + `names` 并存；构造参数并集；排序/dedup 并集；`entity_ext`/`resolve_name` 两条查询并存 |
| `crates/wb_app/src/app_shell.rs` | 观察器取 main：`entity_ext.name_key → sess.view.resolve_name`；测试断言 NAME 被解析（非缺失）、TARGET 缺失、REASON 非缺失 |

## 2. P1-1 落改（合并时）

- `crates/wb_sim/src/life/roster.rs`：`Roster::dec` 置 `name_seed: WorldSeed(0)`；新增 `pub(crate) fn rebind_names(&mut self, seed: WorldSeed)`（重算全部槽位含已死亡槽位姓名，幂等）。
- `crates/wb_sim/src/life/codec.rs`：`Person::dec` 放占位 `derive_name(WorldSeed(0), PersonId::from_raw(0), Sex::Male)`；`LifeState::dec` 解码后 `roster.rebind_names(seed)`。姓名不入存档/哈希（`state_hash` 金值不变）。

## 3. 测试夹具适配（长辈口径，life-births 后）

- `crates/wb_sim/src/life/names.rs` `bootstrap_persons_have_deterministic_names`：人口上界 12..=48 → 12..=96（火种户 2 成人 + 1 长辈）。
- `crates/wb_sim/tests/fauna_save_view.rs`：人类 `ext.name_key != 0` 且 == `Person::name_key()`、`resolve_name(name_key)` 为 `Some`。

## 4. 门禁（1627c4d）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-ln.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2531 passed / 0 failed / 16 ignored**（91 suites；`tmp/recovery/train-w3-test-ln.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-ln.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-ln.log`） |

定向：`wb_sim --lib life::names` 10、`session_root` 47、`behaviors` 38、`bootstrap` 24、`content_bundle` 26、`save_v0_hardening` 11、`save_v0_roundtrip` 15、`fauna_save_view` 17、wb_app 145+6+7+15+1+4 全 passed。

## 5. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`bc0caf3..1627c4d HEAD -> main`、`[new tag] impl-life-names-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `1627c4d8323f3436c199143f20c8f0d516777c92` = tag → MATCH。

## 6. 清理

- worktree `game-worktrees/life-names` 已移除；分支 `fix/life-names` 已 `branch -D`（was `010f34b`）。

## 7. 遗留（追踪）

- P2：`name_book()` 解析失败静默回退 fallback；`Roster::new()` 默认 `WorldSeed(0)`；`snapshot_names()` 每次 `build_view` 克隆全部显示名；`content/names/` 被 `wb_data` 归 `Ignored`（`include_str!` 绕过 bundle）；`feat/p07-entity-ext` 的 REASON/TARGET 等增量是否仍需单独合（main 已含 T5/P07 ext 投影）留下一波核。
- 截图/soak 金值若因 NAME 解析/人名变化需重录（app-stack 报告 §4 同批）。

## 8. 回滚

- `git -C game revert -m 1 1627c4d`；本地锚点 `bc0caf3`。
