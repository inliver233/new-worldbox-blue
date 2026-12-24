# 合并报告 · `fix/hardening-r3`（D-36 restore tick bound / D-37 Drag 裁剪 / 生产 expect 清零 / gate 去假绿）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`fix/hardening-r3` @ `d69d02e`（`5973417` 功能 + `d69d02e` agent note；13 文件 +390 −105，零冲突）
- 合并提交：**`7feebc8`**（`--no-ff`，零冲突）
- 前置合并落改：**`2434e6c`**（train-driver-wave3 手修，+39 −4，3 文件）
  - ARCH-23：`crates/wb_sim/src/session/tick.rs:369` 生产 `expect("PowerSystem downcast")` → `let-else` + `debug_assert!` + `continue`（生产 expect 清零；r3 未覆盖的 main 引入项）
  - ARCH-22：`crates/wb_sim/src/observatory/content.rs` `LineageParser::skip_value` 递归加深度上限（`skip_value_depth`，复用 `codec::MAX_PARSE_DEPTH = 128`；超限返回 `ObsError::LineageParse` 而非栈溢出 abort）+ 回归断言 `lineage_parser_and_species_view_adapters` 增补（depth 64 OK / 130 Err）
- 前一个 main：`ecfd0ba`（`impl-i6-perf-regress-port-v1`）
- tag：`impl-hardening-r3-v1` → `2434e6c`
- 依据：`tmp/recovery/REVIEW-fixes-a.md`（可合 8.8/10，P0=0/P1=0/P2=4）；`参考项目/synthesis/qa/patrol-c-d-r4-2026-12-21-SUMMARY.md`（P0-20/21/22/23 对应项）

## 1. 内容

- D-36：`wb_app` `MAX_APP_RESTORE_TICKS=1_000_000`、`MAX_SAVE_FILE_BYTES=300 MiB`；`LoadJob::restore_from_bytes` 拒 `tick>上限` 与 `AppSaveMeta.tick != world.tick`；`finish_restore` 二次防御；`restore_from_file` 走 `metadata().len()` 预检；回归 `t0_restore_rejects_unbounded_tick_and_inconsistent_meta`。
- D-37：`powers::shape::shape_cells` 圆/矩形裁剪到世界边界、`r²` 改 i64、`bresenham_clipped` 越界朝外即停；`resolve_op` 对 `to=(65535,65535)` 不再挂起（合后核 `shape.rs:102-133` 已裁剪）。
- 生产 expect：`wb_app` 5 处改 `let-else`；`SessionState::new` 改 `Result` + `MAX_FIXTURE_PERSONS=65_536`；`observatory` 解析器 `expect`→`expect_byte`；本次再清 `tick.rs:369`（见上）。
- 合并后核对：`crates/wb_app/src/session/mod.rs` 已含 `MAX_APP_RESTORE_TICKS` 检查（`plan.tick > MAX_APP_RESTORE_TICKS` 拒重放 + `tick > MAX_APP_RESTORE_TICKS` 在 `restore_from_bytes` 入口；ARCH-21 对应 r3 已修，留待 patrol 复测）。
- 未在本合并新增：ARCH-24（fauna snapshot 宽高/容量钳制）由 `fix/t56-audit-fixes` 的 `fbd28d4` 覆盖（见该分支合并记录）。

## 2. 门禁（2434e6c）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-hr3.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2368 passed / 0 failed / 16 ignored**（84 suites；`tmp/recovery/train-w3-test-hr3.log`；较 ecfd0ba 2364 → 2368 = +4：r3 回归 + ARCH-22 增补） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-hr3.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-hr3.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`ecfd0ba..2434e6c HEAD -> main`，exit 0。
- 单独 push tag：`[new tag] impl-hardening-r3-v1`。
- `ls-remote` 核对：`refs/heads/main` = `2434e6cccaf93a978954b09a895987ede3b17595` = `refs/tags/impl-hardening-r3-v1` → MATCH。

## 4. 清理

- worktree `game-worktrees/hardening-r3-fix` 已移除；分支 `fix/hardening-r3` 已 `branch -d`（was `d69d02e`）。该 worktree 的 4 个 docs 未提交改动经核对仅为 CRLF 行尾（LF 归一后 sha256 与 main 一致），无内容丢失。

## 5. 遗留（追踪）

- P2：`MAX_APP_RESTORE_TICKS` 与地图尺寸无关（D-38 残余）；`load_from`/`read_save_meta` 无大小预检（D-39）；`bevy_main` 改动未在 `--features bevy_view` 下验证。
- ARCH-22 余项：`observatory` 另一套 RON 解析器仅 `parse_lineage_ron` 加固；其余自研解析器留 patrol 复测。
- ARCH-23 余项：`#[allow(too_many_arguments)]` 缺 reason 14 处、`verify_code_quality.mjs` ratchet 未做（patrol 清单）。

## 6. 回滚

- `git -C game revert -m 1 2434e6c`（若仅回退手修可先 `git revert 2434e6c`）；本地锚点 `ecfd0ba`。
