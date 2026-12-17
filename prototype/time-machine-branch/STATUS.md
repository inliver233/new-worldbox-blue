# time-machine-branch — 进度快照（主进程要求收尾暂停）

> 状态：**未完成（暂停）**。已落盘可编译代码与测试，基准尚未运行，未写 results/、未写 blueprint 报告/INBOX。

## 已完成（可编译）
- `Cargo.toml`、`src/{lib,main,world,snapshot,timeline,branch,bench,blake3,rng}.rs`、`tests/selftest.rs`（29 项）。
- 功能：1024²/512²/256² 玩具世界（16 平面地形 + 10k 实体 + 事件 + 增量累加器）；WTS1 快照（64×64 块 × 16 平面 RLE + 头 + 尾 BLAKE3）；`world_hash`/`base_state_hash`/每 tick `state_hash`；确定性命令脚本（含 tick 1600 陨石）；`record_run`（10k tick，每 100 tick 关键帧 + 每 tick StateHash + 事件/书签索引）；`scrub`、`replay_all`、书签/事件查询；分支 A（全量快照）/B（稀疏 delta：格/实体/事件/命令/tail）/B-cow（64 KiB 块 COW + 实体事件 delta）；`restore_sparse_cold/warm`、`restore_cow_cold`、`diff_worlds`、`first_divergence_tick`、`BranchMeta` 编解码。
- 构建：`cargo build --release` 成功（仅 4 个 unused-assignment warning）。target: `E:\rust\target-tm`。

## 测试状态
`cargo test --release`：**24 passed / 5 failed**（0.42 s）：
- FAILED: `t10_bookmark_navigation_boundaries`、`t14_branch_same_cmds_matches_main_content`、`t16_sparse_delta_equals_full_snapshot`、`t18_cow_restore_equals_full`、`t30_clean_script_zero_commands`（均未修，需看断言输出定位；t10 疑似 `next_bookmark(0)` 首书签不在 0 或 tick 边界断言；其余 4 项共同点涉及 `restore_sparse_cold`/`restore_cow_cold` 的 world_hash 或 `sb.extra_bytes() < full/2` 断言）。

## 待办（恢复后）
1. 修复 5 个失败测试（先跑 `cargo test --release -- --nocapture` 看断言）。
2. 运行 `cargo run --release` 3 次 → `results/run1..3.txt` + 汇总 `results/summary.txt`（tools/summarize.py 待写）。
3. 写 `README.md`、`synthesis/blueprint/prototype-results-timemachine.md`（并在 `prototype-results.md` 末尾加链接/或追加）、更新 `prototype-results-SUMMARY.md`、`INBOX.md` 追加 1 条发现。
4. 回执：GO/NO-GO 与关键数字（当前尚无实测数字）。

## 注意
- 写文件时曾误建 `E:/新世界box项目调查` 与 `E:/newworldbox项目调查`（拼写错误），均已删除；正确路径为 `E:/新worldbox项目调查/参考项目/...`。
- 未修改 `CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`prototype/save-bench/`。
