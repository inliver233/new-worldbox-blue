# 合并报告 · `fix/soak-perf-fix`（soak 性能修复：增量 `EventLog::iter_since` + 块粒度 COW 地形快照 16 KiB）

- 日期：2026-12-22 合并（train-driver-wave5 中断遗留，原 merge 提交时间 2026-12-22 01:59:24 +0800）；2026-12-24 wave5-finalize 补跑全量门禁、补 tag、补推送与清理
- 分支：`fix/soak-perf-fix` @ `c878c8b1cb501b944185f047801a7f31130046fd`（`8b2c98a` perf(sim) iter_since → `ed3ec9b` perf(sim) chunk-granular COW terrain snapshot → `c878c8b` 合 main（main 侧 `7da4d06`））；与 main 差异 5 文件 +103 −17）
- 合并提交：**`13002b9ac6f65537c321d0e57d910d8fa5d1f703`**（`--no-ff`，父 `d9c08d6` + `c878c8b`；原 wave5 子进程已合并但被中断，未做门禁/tag/报告/推送）
- 前一个 main：`d9c08d6`（`impl-shots-rebaseline-v1`）
- tag：`impl-soak-perf-fix-v1`（annotated，`1fa9f9e` → `13002b9`；2026-12-24 补打）

## 1. 内容

- `crates/wb_sim/src/story/event.rs`（+26）：`EventLog::iter_since(after: EventId)` —— 按 `event_id` 升序只走严格晚于 `after` 的新增号段（`segments.partition_point` 定位起始段 + 段内偏移），O(新增数 + log 段数)，不扫描旧事件；`after == EventId::NONE` 等价 `iter()`，越界返回空。
- `crates/wb_sim/src/session/tick.rs`（+12/–4）：每 tick 的 `SessionEvent::Chronicle` 投影由 `story.log.iter().filter(id > prev)`（每 tick 全量扫描、soak 下 O(n²)）改为 `story.log.iter_since(EventId::from_raw(prev_story_event))`，输出事件/顺序逐字节一致；脏块地形写回改为 `snap.chunk_mut(cx, cy)` 仅写本脏块（32×32=1024 格，16 KiB），不再整幅 `width × height` 拷贝。
- `crates/wb_sim/src/session/view_source.rs`（+67/–5）：`TerrainSnap`（每 32×32 块一个 `Arc<Vec<TerrainBase>>`，`chunks_x × chunks_y` 二维索引）+ `build_terrain_snap(&WorldMap)`；`SimView::terrain` 改 `Arc<TerrainSnap>`，`SimView::tile` 按 `(cx, cy)` + 块内行主序 `local = (y & 31) << 5 | (x & 31)` 读取，值/快照语义（A-P1-7）/哈希不变。旧 `SimView` 持旧块 → `Arc::make_mut` 只复制脏块（1024² 地图旧实现为 16 MiB/tick）。
- `crates/wb_sim/src/session/host.rs`（+4/–4）、`crates/wb_sim/src/session/v0_save.rs`（+2/–1）：构造/读档时 `terrain_snap` 改用 `build_terrain_snap(&world)`。
- 明确不含：无 `wb_app` 改动；无 API/存档格式变更（`world_hash` 在同 seed/size 下不变：`3006741540…f8ea4`）。

## 2. 合并前/作者实测参考（`tmp/recovery/soak-fix-*.json`）

| 运行（1024²，seed 3271，release） | ticks | step_ms p50 / p95 / p99 / max | fps p95 | peak RSS | verdict |
|---|---|---|---|---|---|
| before（`soak-fix-before.json`，2026-12-21 07:37，60 s） | 1331/600 | 0.316 / 4.741 / 5.303 / 26.41 | 141.40 | 100.8 MiB | **FAIL**（p95 4.741 > 4.0 ms） |
| after 60 s（`soak-fix-after-60.json`，2026-12-22 01:19） | 1101/600 | 0.300 / **2.498** / 3.240 / 33.18 | 132.65 | 99.9 MiB | **PASS** |
| after 600 s（`soak-fix-after-600.json`，2026-12-22 01:30） | 5526/6000 | 2.995 / 11.332 / 15.451 / 90.28 | 83.93 | 144.9 MiB | FAIL（ticks 5526 < 6000；p95 11.33 > 4.0 ms；over_budget_ticks 2200） |

- 60 s 对比：step_ms p95 4.741 → 2.498 ms（−47%），over_budget_ticks 103 → 2；`world_hash` 前后一致；`panic_count=0 errors=0`。
- 600 s 长跑仍 FAIL（见遗留 §6），非本合并引入的回归，属剩余性能缺口。

## 3. 门禁（`13002b9`，main；2026-12-24 `E:/rust/target-merge-runner`，`-j 2`）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0**（`tmp/recovery/w5-finalize-logs/fmt.log`） |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`w5-finalize-logs/clippy.log`） |
| G3 | `cargo test -j 2 --workspace --locked --no-fail-fast` | **exit 0**：**2648 passed / 0 failed / 17 ignored**（98 suites；`w5-finalize-logs/test.log`，186 s；与 `d9c08d6` 同数：本合并无新增测试，纯性能改写；`soak::tests::t0_sample_rss_bytes_plausible`、`t0_soak_short_run_report_json_valid_and_consistent`、`t2_cli_soak_writes_valid_metrics_json_and_exits_zero` 均 ok） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（13 active + wb_script 保留未创建；`w5-finalize-logs/deps.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`w5-finalize-logs/unsafe.log`） |

- 首次尝试说明：原 wave5 子进程在 2026-12-22 02:00–02:15 的未完成运行（`tmp/recovery/train-w5-*-soak.log`）中 fmt/clippy/deps/unsafe 均通过，test 仅 3 条 RSS 相关用例失败：`wb_app` 单测 `t0_sample_rss_bytes_plausible`、`t0_soak_short_run_report_json_valid_and_consistent` 与集成 `soak_cli.rs::t2_cli_soak_writes_valid_metrics_json_and_exits_zero`，报错均为 `tasklist (exit Some(1); pid …)`（Windows `tasklist /FI "PID eq <pid>"` 在多小时 Windows 下失败，非代码断言）。本次 2026-12-24 在相同 `13002b9` 树、`-j 2` 全量复跑**全部通过、0 失败**，确认是宿主机 tasklist/环境瞬态问题而非 `13002b9` 引入；未改任何代码、未追加 commit。
- `check_deps_gate.sh` / `check_unsafe_scan.sh` 需在 PATH 里带 `cargo`（`export PATH="/e/rust/cargo/bin:$PATH"`）运行。

## 4. 推送与 tag

- `workspace/scripts/push_game_github.sh`（2026-12-24，代理 127.0.0.1:7892，token 仅环境变量）：`d9c08d6..13002b9  HEAD -> main`，exit 0（`w5-finalize-logs/push-main.log`，已脱敏无 token）。
- 单独推 tag：`git -C game push … --tags`：`* [new tag] impl-soak-perf-fix-v1 -> impl-soak-perf-fix-v1`，exit 0（`w5-finalize-logs/push-tags.log`）。
- `ls-remote` 核对：
  - `refs/heads/main` = `13002b9ac6f65537c321d0e57d910d8fa5d1f703` = 本地 HEAD → **MATCH**
  - `refs/tags/impl-soak-perf-fix-v1^{}` = `13002b9ac6f65537c321d0e57d910d8fa5d1f703` → **MATCH**

## 5. 清理

- 已 `worktree remove --force` + `branch -d`（均先 `git merge-base --is-ancestor <b> main` 确认已合）：
  - `feat/onboarding-port-2 @d9c08d6`（worktree `game-worktrees/onboarding-port-2`）
  - `fix/soak-perf-fix @c878c8b`（worktree `game-worktrees/soak-perf-fix`）
  - `feat/shots-rebaseline @6ce60fb`（worktree 有 1 个未提交改动 `crates/wb_app/src/ui/mod.rs`，与 `shots-ui-clock.patch` 逐字节一致已备份到 `w5-finalize-logs/shots-rebaseline-worktree-uncommitted.diff`，其内容已由 `d9c08d6` 合入 main）
  - `feat/v0flow-port @a76fa45`（旧 WIP，被 `feat/v0flow-port-2`/`7da4d06` 取代，已合）
  - `feat/onboarding-port @5ca96e5`（旧 WIP，被 `feat/onboarding-port-2`/`7fad606` 取代，已合）
- 不存在：`feat/shots-rebaseline-2`、`feat/v0flow-port-2`（前序 wave 已删）。
- **未删（未合并 / 在用）**：
  - `fix/app-power-id @c45d9fe`（未合；其功效已被 `7da4d06` 的 `power_id_for` 单空间映射覆盖，待主进程批废弃）
  - `feat/onboarding-v0-min @0feed98`（未合，被 onboarding-port-2 取代，待批）
  - `feat/v0-flow-script @6dd51cc`（未合，被 v0flow-port-2 取代，待批）
  - `fix/soak-600 @13002b9`（= main tip，worktree 2026-12-24 11:43 新建/在用）
  - `feat/shots-rebaseline-4 @e76943c`（未合，2026-12-24 11:43 新建、11:48 提交「re-record v0 canonical 10 baselines at main 13002b9」——正在进行的截图重录）

## 6. 遗留（追踪）

- **600 s 长 soak 仍 FAIL**：`soak-fix-after-600.json` 显示 600 s/1024² 下 step_ms p95 11.33 ms > 4.0 ms 预算、ticks 5526/6000、peak RSS 144.9 MiB（增长 53.6 MiB）；60 s 已 PASS。需后续 perf 任务继续（`EventLog`/story 账本随 tick 增长、或 weather/terrain 之外的系统热点）。
- 10 张 v0 截图基线重录由活跃分支 `feat/shots-rebaseline-4 @e76943c` 推进（未合）。
- 既有 `verify_v0` 的 E.capture_compare / F.app_soak 仍依赖上述两项收口。
- `E:\rust\target-merge-runner` 保留未删。

## 7. 回滚

- `git -C game revert -m 1 13002b9`；本地/远端前锚点 `d9c08d6`。
- `git -C game tag -d impl-soak-perf-fix-v1`（如需删除远端 tag：`git push <remote> :refs/tags/impl-soak-perf-fix-v1`）。
