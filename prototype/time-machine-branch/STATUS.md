# time-machine-branch — 进度快照（完成）

> 状态：**完成（2026-12-17）**。I-06 P1 门控原型：5 个失败测试已修，29/29 测试通过，3 次基准已跑并列中位，结论 **GO（仅稀疏 delta 方案；块级 COW NO-GO）**；README/报告/INBOX 已写。

## 交付物
- 代码：`src/{lib,main,world,snapshot,timeline,branch,bench,blake3,rng}.rs`、`tests/selftest.rs`；`cargo build --release` 零警告。
- 文档：`README.md`（范围/算法/结果/门控结论/复现/修复表）。
- 实测：`results/run1.txt`、`run2.txt`、`run3.txt`（1024²×16 平面 + 10,000 实体 + 10,000 tick，kf/100，22–42 s/次）、`results/summary.txt`（3 次中位，`tools/summarize.py`）、`results/tests.txt`。
- 蓝图：`E:/新worldbox项目调查/参考项目/synthesis/blueprint/prototype-results-timemachine.md`；`prototype-results.md` 末尾链接节；`prototype-results-SUMMARY.md` 末尾节；`INBOX.md` 末尾 1 条 finding。

## 测试（29/29 通过；修复 +1 实现 bug + 4 断言/数据错误）
| 测试 | 根因 | 修复 |
|---|---|---|
| `t10_bookmark_navigation_boundaries` | tick 0 编年史事件生成 tick 0 书签，`prev_bookmark(0)` 应为 Some | 按 `first==0` 分支断言 + `next(last+1)` 边界 |
| `t14_branch_same_cmds_matches_main_content` | `world_hash` 含身份，分支必不同 | 用 `base_state_hash`/`state_hash` 等值 + `world_hash` 不等；恢复后比分支自身 `world_hash` |
| `t16_sparse_delta_equals_full_snapshot` | 全量分支在 tick 300、稀疏分支已演化到 500（时点不同） | 同一终点 `save_snapshot`→`load_snapshot` 校验三哈希；字节比保留 |
| `t18_cow_restore_equals_full` | 实现 bug：`CowBranch::extra_bytes` 用每平面 4096 B（少算 16×）；常量混淆 | 新增 `CHUNK_RAW_BYTES = PLANES * CHUNK_BYTES = 65536`，`extra_bytes` 与断言同步 |
| `t30_clean_script_zero_commands` | base 取自 Main 时间轴、恢复用 Clean 时间轴关键帧 | base 改为 `load_snapshot(&t.keyframe_at(100).blob)` |
- 另清 `snapshot.rs`/`world.rs` 4 个 unused-assignment 警告。

## 关键实测（3 次中位）
- 快照 5,228,530 B（4.99 MiB，RLE 3.21×），写 51.16 ms / 读 19.94 ms；`state_hash` 0.45 µs。
- 回放 10k tick 4,982.7 ms（0.492 ms/tick，0 mismatch）；scrub 平均 30.74 ms / 最坏 56.76 ms；512²/kf=40 平均 5.26 ms。
- 分支（tick 1200，+200 tick 无陨石）：A 全量 55.47 ms / 5,228,676 B（100.003%）/ 恢复 12.68 ms；**B 稀疏 delta 0.0105 ms / 294 B（0.00562%）→ 706,708 B（13.516%）/ 冷恢复 19.42 ms、暖 8.78 ms**；COW 306 B → 17,152,423 B（328.05%）；驳回。
- 10 分支×200t：稀疏 4.31 MiB（8.63%）vs A 49.9 MiB；100 分支×20t：稀疏 35.3 MiB（7.085%）vs A 498.6 MiB。
- diff 40.69 ms；首分歧 tick 1601（同命令 -1）；确定性/隔离/等价/恢复全过。
- 门控（`verdict.md:13`：增量 <50% 全量、恢复 ≤200 ms）：全部 PASS → **GO**（条件：R0 v0.4；长分支 delta >25% 全量须再锚定）。

## 注意
- 3 次 run 计时波动 ≈2×（run1 较快）；中位偏保守。
- 未修改 `CONTRACTS-R0.md`、`SHARED_CONTEXT.md`、`prototype/save-bench/`；未访问 `repos/`。
- 写文件路径全部为 `E:/新worldbox项目调查/参考项目/...`。
