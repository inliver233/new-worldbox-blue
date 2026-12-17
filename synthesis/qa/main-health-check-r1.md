# main 健康巡检 r1（轻量巡检 / 可玩 build 检查）

- 任务：`main-health-check-r1`（U39 每次合并后轻量巡检 + U42 每轮可玩 build 检查）
- 时间：2026-12-17 晚（本地 22:4x）
- 游戏仓：`E:/新worldbox项目调查/game`（只读；`CARGO_TARGET_DIR=E:/rust/target-health`；临时输出目录 `game-worktrees/main-health-out*` 已清理）
- 文档仓：`E:/新worldbox项目调查/参考项目`
- **快照说明（重要）**：巡检开始时 main HEAD = `096e54143d2baecda30bb7ded2664072faa8634e`（merge feat/i6-wx）；巡检中途 main 被并发推进到 **`46f4fda84368a19813523b12174926c3b2d66095`**（2026-12-17 22:45:54 +0800，merge feat/content-batch2）。**两轮门禁/冒烟均已记录**；以下“当前”以 `46f4fda` 为准。

## 0. 快照与近期合并

初始 `git log --oneline -15`（`096e541`）：

```
096e541 merge(I6): wb_sim::wx weather state/cells/advection + hazard FSM (14 kinds) + review fixes (feat/i6-wx)
bef6e66 merge(I6): full-stack pipeline roundtrip (gen→world→sim→save/load→replay→hash) integration tests + world/save fixes + review fixes (feat/i6-pipeline-roundtrip)
1a8754d merge(I6): SeedShare v2 complete param card (closed-set validation, wb2/json parse, roundtrip, fuzz) + review fixes (feat/i6-seedshare-v2)
b8528cd fix(I6): wb_wx P1 (semi-active 400t phase, weather probs per ch21) + merge main
c5e5230 fix(I6): pipeline roundtrip P1×3 + P2 quick fixes + merge main
01bcad4 fix(stability): patrol-D P0 (headless parser depth limit, wb_data pair_cache race/panic) + P1 quick fixes + tests
4d22782 fix(I6): SeedShare v2 P0 (from_wb2 UTF-8 panic) + P1 (report bench truth) + P2 fuzz/validation fixes + merge main
9820324 fix(stability): patrol-D P0 (headless parser depth limit, wb_data pair_cache race/panic) + P1 quick fixes + tests
f888a23 merge(I6): wb_save::timeline KeyframeIndex, TimelineScrubber, event bookmarks/causal chain, BranchNamespace + review fixes (feat/i6-timeline)
87557f6 fix(I6): wb_timeline P1×2 + P2 quick fixes + merge main
d7f7d78 merge(I1): wb_world::hash canonical world_layer_hash, LightStateHash incremental StateHash, HashSchedule + WBH2 unified world_hash + review fixes (feat/i1-wbhash)
2e9a049 Merge branch 'main' into feat/i6-seedshare-v2
6164961 merge(I6): wb_sim::poli settlement/territory/realm/diplomacy/war/migration + review fixes (feat/i6-poli)
03d6a00 Merge branch 'main' into feat/i6-pipeline-roundtrip
899a1f5 merge(I2): wb_mod manifest/deps plan, 5-stage overlay, 8 PatchOps, transactional enable, mod_data codec + review fixes (feat/i2-wbmod)
```

巡检结束时 main HEAD = `46f4fda`（+ 合并 `feat/content-batch2`：101 creatures / 163 concrete / 12 recipes / manifest，`content/` 150 文件）。`git status --short` 在两次快照均为空（干净）。worktree 列表 = 40 行（main + 39 个 linked worktree，动态变化中）；`git branch --merged main` 含 17 个分支，`git branch --no-merged main` = 21 个分支。

## 1. 门禁（真实输出）

环境：`PATH=/e/rust/cargo/bin:$PATH`、`CARGO_HOME=E:\rust\cargo`、`RUSTUP_HOME=E:\rust\rustup`、`CARGO_TARGET_DIR=E:\rust\target-health`、rustc 1.100.1。

### 1.1 快照 `096e541`（冷构建）

| 门禁 | 退出码 | 耗时 | 结果 |
|---|---:|---:|---|
| `cargo fmt --check` | 0 | 10s | 通过，无输出 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 80s | 通过，无 warning（`Finished dev profile ... in 1m 18s`） |
| `cargo test --workspace --locked --no-fail-fast` | 0 | 229s | **1471 passed / 0 failed / 10 ignored**（48 个 `test result:` 行） |

无失败测试，无需归因到某次合并。

### 1.2 快照 `46f4fda`（增量，含 content-batch2 新测试）

| 门禁 | 退出码 | 耗时 | 结果 |
|---|---:|---:|---|
| `cargo fmt --check` | 0 | 6s | 通过 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 0 | 6s | 通过，无 warning |
| `cargo test --workspace --locked --no-fail-fast` | 0 | 92s | **1478 passed / 0 failed / 10 ignored**（50 个 `test result:` 行） |

- 增量 vs `096e541`：+7 passed（`wb_data/tests/content_pack.rs` 3 + `wb_data/tests/registry_auras.rs` 4），+2 test 二进制，0 failed，ignored 不变（10；均为 `#[ignore]` 的性能/重活/GPU 用例）。
- 无失败测试、无编译错误。

## 2. 能力冒烟

| # | 项 | 结果 | 证据 |
|---|---|---|---|
| ① | `wb_headless --help` / `list` / `version` | exit 0 | `list` 输出：`subcommands: scenario, bench, list, version, help`；`drivers: toy (placeholder; real wb_sim adapter pending)`；`scenario_names: free-form; suggested: toy_smoke, toy_10k, v1_first_power`；`version`: `wb_headless 0.1.0 (schema_version=1, driver=toy)` |
| ① | `scenario toy_smoke --seed 3271 --ticks 100 --size 512 --out <tmp> --json` | exit 0，1s | 生成 `metrics.json/trace.jsonl/events.jsonl/events.log/summary.txt/asserts.txt/manifest.json` 共 7 件；`schema_version=1`, `map=512:Continent`, `ticks=100`, `content_tier=C1`；`data_hash=e5fc11f5c30d5cd9fee4a6d7e3df576f`, `content_hash=adb5a19eccd305fcedb9b8c0b4639d18`, `rule_hash=89241edf201243104794e7b6562704e2`；`ticks_per_sec≈2.54e6`（**toy 占位驱动**，非真实 sim 性能口径） |
| ① | `bench --profile default --seed 3271 --json` | exit 0，1s | `profile=default`, `size=1024`, `rule_count=5000`, `species_count=150`, `content_tier=C1`, `data_hash=e5fc11f5...`, `build.profile=debug`, `rustc 1.100.1`；同样标注 `fixture_path=<inline:toy>` |
| ② | `--driver real` / `--driver sim` 512² 100 tick | **不适用** | main 上 `wb_headless` 仅有 `toy` 驱动（`crates/wb_headless/src/cli.rs` 写死 `ToyDriver`；`driver.rs` 注释「合并后新增 SimDriver 适配器」）；`feat/i6-realdriver` 仍未合并。真实内核全栈能力目前只能通过 `wb_headless/tests/full_stack.rs`（`PipelineSim`，内核管线级）覆盖 |
| ③ | `wb_app --smoke` | exit 0 | `wb_app smoke: seed=3271 world=128x128 cells visible_chunks=4 instances=991 draw_calls=2 entity_batches=1 ground_batches=1 overdraw_x=1.051 tile_mesh_vertices=1089 zoom=1 px_per_cell=16`；未启动 GUI |
| ③ | `cargo test -p wb_app --locked` | exit 0 | lib 6 passed / 0 failed / 0 ignored；`tests/screenshot_regression.rs` 在默认 feature 下有 0 个测试（`#[ignore]` + 需 `bevy_view`/GPU/窗口）；未运行 bevy_view GUI/截图（避免挂起） |
| ④ | `wb_data` 测试（`46f4fda`） | exit 0 | lib 19 + `content_pack` 3 + `hash_and_dsl` 9 + `index_match` 12 + `patch_and_content` 8 + `pipeline` 20 + `registry_auras` 4 + doctest 1 = **76 passed / 0 failed**；`content_pack` 用例：`t6_content_pack_loads_101_creatures_with_zero_errors`、`..._social_fields_are_raw_q12_integers`、`..._prey_of_matches_reverse_diet_and_is_acyclic` 均 ok；`registry_auras_rejects_duplicate_and_empty_entries` ok |
| ④ | `content/` 目录 | 已存在于 `46f4fda`（`096e541` 时不存在） | `game/content/` 共 150 个文件：`README.md`, `manifest.ron`, `biomes.ron`, `buildings.ron`, `goods.ron`, `hazards.ron`, `jobs.ron`, `onboarding.ron`, `creatures/batch1`+`batch2`, `lore/` 等；另 `crates/wb_data/data/` 75 个 RON（内置旧数据/夹具） |
| ⑤ | `cargo test -p wb_render --locked` | exit 0 | lib 133 passed / 0 failed / 1 ignored；doctest 1 passed（`096e541` 快照；`46f4fda` 全量中同结果） |
| ⑤ | `cargo test -p wb_save --locked` | exit 0 | lib 115 passed / 0 failed / 1 ignored；`save_contract` 10 passed；doctest 3 passed |
| ⑤ | `cargo test -p wb_sim --locked` | exit 0 | lib 371 passed / 0 failed / 4 ignored；`pipeline_smoke` 1 passed；doctest 0 |
| ⑤ | `cargo test -p wb_headless --locked` | exit 0 | lib 54 + `cli` 33 passed + `full_stack` 16 passed / 2 ignored + doctest 1 |
| ⑥ | `node workspace/scripts/verify_all.mjs --fast --no-write --json`（`46f4fda`） | exit 0，30s | **total 36 / PASS 25 / FAIL 0 / WARN 1 / SKIP 10**，gate `PASS` |

- verify_all 唯一 WARN：`arch.layering`（`check_layering.mjs`，head=`46f4fda`）：P0=0 WARN=65；crates=13, files=229, loc=175062, prod_loc=141058, pub_lines=9292, unsafe=0, hollow_edges=14, duplicate_type_names=26, oversized_files=76 (hard 32), unwrap=2, expect=18, panic=2, todo_comments=72, allow_attr=36, glob_reexports=11, fs_hits=15, clock_hits=6, measured tests=1207/ignored=12（静态扫描口径，与 cargo test 运行口径不同）。均为架构债非阻断，与台账 H-11/H-32/H-33 对应。
- 较早一轮（`096e541`）verify_all: PASS 24 / WARN 2 / SKIP 10；额外 WARN 为 `docs.contracts_refs`（tokens=3096, unresolved=4：`C-02/SAVE-04`、`C-02/ENG-06`）。在 `46f4fda` 复跑时该项已 PASS（tokens=3094, unresolved=0），说明期间文档侧已并发修正。
- SKIP 10 项：3 个 notes archived、`audit.reports`、`audit.deep`、`docs.links_spotcheck`、4 个 cargo 门禁（已由第 1 节手工覆盖 fmt/clippy/test；`cargo doc` 未跑）。

## 3. 合并健康度

| 检查 | 结果 |
|---|---|
| 冲突标记（`^(<<<<<<<|>>>>>>>|=======$)` in `crates/ docs/ tests/`） | 0 命中 |
| `.orig` / `.rej` / `.bak` / `*~` 临时文件 | 0 命中 |
| `Cargo.lock` 一致性 | `--locked` 下 clippy/test 均 exit 0，lock 与 Cargo.toml 一致 |
| `git status --short` | 两次快照均为空（构建产物全部写入 `E:/rust/target-health`，未污染 main） |
| 合并报告/标签 | `096e541` 有 tag `impl-i6-wx-v1`；`bef6e66` 有 `impl-i6-pipeline-roundtrip-v1`；`1a8754d` 有 `impl-i6-seedshare-v2-v1`；`46f4fda` 有 `impl-content-batch2-v1` |
| 未合并分支 / worktree | `git branch --no-merged main` = 21（含 `feat/i6-eco`、`feat/i3-wbnet`、`feat/i5-atlas`、`feat/i6-realdriver`、`feat/i6-perf-regress`、`fix/patrol-e-ci`、`fix/arch-passgrid-cell-fix`、`feat/arch-sim-composition-root`、`feat/v0-*` 等）；`git worktree list` = 40 行（遗留/在飞并存，部分已 merge 的分支 worktree 仍挂着，如 `feat/i6-wx`） |
| 重复补丁提交 | `9820324` 与 `01bcad4` 标题/改动集相同（patrol-D P0 fix），两者均在 main 历史中（经不同分支合入的重复 patch）；功能无害，属历史整洁度问题（P2） |

## 4. 已知 open 跟踪核对

- **已标 merged 分支抽样（15 个）**：在 `git log --oneline main` 中全部可定位（命中数）：`i6-timeline` 2、`i1-wbhash` 6、`i6-poli` 3、`i2-wbmod` 2、`i1-wbedit` 2、`i6-story` 2、`i3-wbai` 3、`i6-audio` 4、`i3-wbnarrative` 2、`i5-wbrender` 2、`i1-wbblake3` 1、`i2-wbdata` 3、`i6-wx` 2、`i6-pipeline-roundtrip` 2、`i6-seedshare-v2` 2（以及 `content-batch2` 在 `46f4fda`）。合并链与实际一致。
- **测试数口径核对**：
  - `synthesis/ops/merge-i6-seedshare-v2-2026-12-17.md`：1414 passed / 0 failed / 7 ignored（47 binaries）
  - `synthesis/ops/merge-i6-pipeline-roundtrip-2026-12-17.md`：1433 passed / 0 failed / 9 ignored（48 binaries）= 1414 + 19
  - `synthesis/ops/merge-i6-wx-2026-12-17.md`：1471 passed / 0 failed / 10 ignored（48 binaries）= 1433 + 38 —— 与本次 `096e541` 实测**完全一致**
  - 本次 `46f4fda` 实测：1478 passed / 0 failed / 10 ignored（50 binaries）= 1471 + 7（content_pack 3 + registry_auras 4）—— 链条自洽
  - `game/docs/` 内各报告（`I6_POLI_REPORT` 997、`I6_SEEDSHARE_V2_REPORT` 1304、`I6_WX_REPORT` 1193、`PATROL_D_FIX_REPORT` 1169、`TOOLCHAIN_COMPLIANCE_REPORT` 220）均为各自分支时刻快照，低于 main 最新，非错误但不可当 main 当前口径引用。
- **文档台账滞后（P1 管理项）**：
  - `synthesis/ops/game_merge_status.md` 仍停在 `f888a23`：未记录 `1a8754d`/`bef6e66`/`096e541`/`46f4fda` 四次合并；§2 仍把已合并的 `feat/i6-wx`、`feat/i6-pipeline-roundtrip`、`feat/i6-seedshare-v2`、`feat/content-batch2` 列为“未合并”。
  - `synthesis/ops/ARCH_HEALTH_PATROL_LEDGER.md` 最新观测仍写 `1a8754d`（落后 3 次合并）。
  - `46f4fda`（content-batch2）合并后 `synthesis/ops/` 尚无对应 `merge-content-batch2-*.md` 报告（截至巡检落盘时）；其余 3 次合并报告齐全。
  - 台账开放项：H-11（生产库 `unwrap/expect` 违纪）仍 OPEN，layering 当前仍报 unwrap=2/expect=18；H-10（`i5-atlas` 合并冲突）仍 OPEN/未合；H-14（CI 依赖门禁红）对应 `fix/patrol-e-ci` 仍未合并。

## 5. 结论

- **整体健康度：绿（核心）/ 黄（跟踪台账）** —— main 门禁全绿（fmt 0 / clippy 0 / 1478 passed / 0 failed / 10 ignored，50 binaries），冒烟全过，git 干净无冲突残留；主要风险在合并台账/报告滞后与若干已知 open 的 P0/P1 未闭环，非“合并引入回归”。
- **必须立即修的问题**：
  - P0：无（未发现失败测试、编译/lint 错误、冲突残留、脏工作区）。
  - P1：
    1. 合并台账滞后：`synthesis/ops/game_merge_status.md` 停在 `f888a23`（遗漏 4 次合并、4 个分支仍标未合并）；`ARCH_HEALTH_PATROL_LEDGER.md` 停在 `1a8754d`。
    2. `46f4fda`（feat/content-batch2）缺 `merge-content-batch2-*.md` 合并报告（或报告尚在并发落盘中，需确认）。
    3. 可玩链路仍缺真实驱动：`wb_headless` 仅 `ToyDriver`（`feat/i6-realdriver` 未合），`wb_app` 仅 `--smoke`/无 bevy_view 默认构建，U42 可玩 build 的“真实内核无头 512² 跑”尚无法通过 CLI 验证。
    4. 台账 open 阻塞项仍未闭合：H-10（`i5-atlas` 冲突）、H-11（生产 unwrap/expect）、H-14（CI 绿）、H-01/H-05/H-06 等。
  - P2：
    1. `01bcad4` 与 `9820324` 重复 patch 提交并存于 main 历史。
    2. `game/docs/` 各分支报告的测试数是历史快照，建议在报告头部标注“分支时刻快照”或由台账统一引用最新口径。
    3. 已合并分支 worktree（如 `feat/i6-wx`、`feat/content-batch2` 等）仍挂在 `game-worktrees/`，建议合并后清理（当前 worktree 列表 40 行）。

## 6. 建议下一步（结合 U42）

1. 立即派/由 merge runner 补齐 `synthesis/ops/game_merge_status.md` 与 `ARCH_HEALTH_PATROL_LEDGER.md` 到 `46f4fda`，并补写 `merge-content-batch2-2026-12-17.md`（若尚未落盘），核对 1478/0/10 口径。
2. 优先推进 `feat/i6-realdriver` 合并，让 `wb_headless` 提供真实 `wb_sim` 驱动（`--driver real`）并跑 512²×100 tick 冒烟，作为 U42 每次合并后的固定健康项；当前 toy 数字不可用于性能验收。
3. 对 `wb_app` 增加无头可验证项（如 `--smoke` 已可；可在 CI 用 `--features bevy_view --screenshot` 到自托管 runner）或至少把 `screenshot_regression` 的跳过原因在门禁报告显式列出。
4. 下一轮巡检复核 H-10/H-11/H-14 是否闭环；`fix/i5-atlas` 类冲突与 CI 红属于进入可玩里程碑前的硬前置。
5. 清理已合并分支的 worktree/分支并合并重复 patch 历史（可延后，非阻断）。

## 7. 清理与只读声明

- 未修改 `E:/新worldbox项目调查/game` 任何文件（`git status --short` 为空，最终 HEAD `46f4fda`）。
- 临时输出目录 `E:/新worldbox项目调查/game-worktrees/main-health-out`、`main-health-out2` 已删除；构建产物仅写入 `E:/rust/target-health`。
- 本报告仅写入文档仓 `synthesis/qa/`。
