# I2 wb_data 审校摘要（5c713d1 → 复验 e2a95d6）

初评：有条件通过，8.0/10，P0×0 / P1×5 / P2×12（详版 `synthesis/qa/impl-review-i2-wbdata.md`）。

**复验 e2a95d6：通过，建议合并。** P1×5 全部真正闭合：① 原子 51+51（+HasFlag/HasTrait/InShade/EventArgEq + 11 动作）、事件键规范化 `event:<kind>`、`W-RULE-NO-SUBJECT-TAG`（45E+19W）；② `RecipeDef` 对齐 07/TYPE-29、`Reaction→ElemReaction`、其余占位在报告 §2.4-B 显式登记；③ Patch 移至 resolve 后（继承字段/标签/变体可补丁；账本补 `source_mod/content_hash`；attack 路径严格白名单）；④ 精确锁 `serde=1.0.230/ron=0.12.3/blake3=1.8.9` + `wb_api`、CI 白名单 20 包；⑤ `finish_parsed` 单次哈希、`source_hash` 修正、bench 对账。P2 多数已修或登记。

独立复核：fmt/clippy/`test --workspace --locked`/`test -p wb_data --release --locked` 全绿（64 测试＋1 doctest）；release 基准复跑与 `results/run{1,2,3}.txt` 中位吻合（500/5000 7.50µs、20k 27.3µs、TagNorm 5.90µs；加载 100.3/349.9ms，已如实披露 ron 0.12.3 更慢与 16.8k 告警）。与当前 main `68ad7c2`：`merge-tree` 零冲突，合并树 `--locked` metadata OK、全 workspace 测试全绿（41 ok）、host gate_fail=0（x86_64-linux 目标白名单一致）。剩余非阻塞 P2：`lib.rs` 仍写 47+40、加载/告警性能回归、`libc` 仅 arm64 runner 会触发白名单、`match_event` 的 `salt` 实为 seed、事件 kind 匹配提示。顺序：可直接合 `feat/i2-wbdata`（无需先手工 merge main）→ 再 rebase `feat/i2-wbmod`（适配 TraversalLayer/RecipeDef/QueryCtx/roll_q12 变更）。INBOX 已追加 1 条。
