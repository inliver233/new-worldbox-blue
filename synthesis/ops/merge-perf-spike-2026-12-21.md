# 合并报告 · `fix/perf-spike`（light StateHash@50 + 增量 terrain Merkle + MacroLife hash 缓存）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`fix/perf-spike` @ `b8005e5`（`6b1182a` 增量地形摘要 + `2b9dbc0` scratch 复用 + `920df95`/`e05830e` MacroLife 缓存 + `3152c16`/`a287336`/`0ea1362` @50 轻量摘要 + `b8005e5` clippy；4 文件 +784 −56，零冲突）
- 合并提交：**`94a9d82`**（`--no-ff`，零冲突）
- 合并后落改：**`b6582b8`**（REVIEW-fixes-a P2-1/P2-2，+12 −2，2 文件）
  - P2-1：`crates/wb_sim/src/ai/life.rs` `MacroLife::step` 的 `n == 0` 早退路径也刷新 `cached_hash`（`ticks` 入哈希）+ 回归断言（空群体构造后/step 早退后缓存 == `compute_state_hash()` 且 ticks 变化可见）
  - P2-2：`crates/wb_sim/src/session/host.rs` `compute_light_state_hash` rustdoc 更正（只折有 `PartsHash` 槽位的系统，`powers` 不折入）
- 前一个 main：`2434e6c`（`impl-hardening-r3-v1`）
- tag：`impl-perf-spike-v1` → `b6582b8`
- 依据：`tmp/recovery/REVIEW-fixes-a.md`（可合 8.6/10，P0=0/P1=0/P2=5）

## 1. 内容

- `wb_core::blake3` 增量叶/分段树 + `TerrainDigestCache::sync`（按块 `revision` 精确失效，与 `terrain_digest` 参照逐字节一致）。
- `@50` 轻量 `WB-SIM-STATE-v1`（`refresh_cadence` 轻量分支 + `compute_light_state_hash`：只折有 `PartsHash` 槽位的 7 系统，不调 `canon_world_hash`、不覆盖 `last_world_hash`）；`@400` 全量 WBH2。
- `MacroLife::cached_hash`（`new`/`Dec`/`step` 末尾重算）。
- 性能：512² p99 33.01 ms → 1.07–1.32 ms；1024² 137.11 ms → 1.13–1.29 ms（PASS；`tmp/recovery/perf-*.stdout.json`，本次未重跑 longrun）。
- 合并保留核对：`refresh_cadence` 轻量分支 ✓、`compute_light_state_hash` ✓、`TerrainDigestCache::sync` ✓、`MacroLife::cached_hash` ✓。

## 2. 门禁（b6582b8）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-perf.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2373 passed / 0 failed / 16 ignored**（84 suites；`tmp/recovery/train-w3-test-perf.log`；2434e6c 2368 → 2373 = +5：perf-spike 新增测试 + P2-1 回归） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-perf.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-perf.log`） |

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`2434e6c..b6582b8 HEAD -> main`、`[new tag] impl-perf-spike-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `b6582b823db799c2f35a5f091d37db240a9556b2` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/perf-spike-fix` 已移除；分支 `fix/perf-spike` 已 `branch -d`（was `b8005e5`）。（该 worktree 的 4 个 docs CRLF 未提交改动为行尾噪音，无内容差异。）

## 5. 遗留（追踪）

- P2-3（`@50` `state_hash().world_hash` 为轻量摘要语义）/ P2-4（blake3 `assert!` 已文档化 `# Panics`）/ P2-5（文档基线 hash 两套数字需注明 commit）留在分支注记。
- `verify_v0` 的 `G.perf_regress` 仍需空载重测/刷新基线；`F.longrun` 需复跑 longrun 确认 PASS。

## 6. 回滚

- `git -C game revert -m 1 b6582b8`；本地锚点 `2434e6c`。
