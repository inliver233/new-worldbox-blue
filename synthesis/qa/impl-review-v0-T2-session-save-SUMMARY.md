# V0-T2 `SimSession` 真实段存档/恢复 + WBH2 `world_hash` · 独立审校摘要（任务 `review-t2`）

**结论**：**有条件通过（Conditional Pass）｜P0 = 0**；详版 `synthesis/qa/impl-review-v0-T2-session-save.md`。

| 分支 | 结论 | 可合并 | 评分 | P0/P1/P2 | 合并前/集成必改 |
|---|---|---|---:|---|---|
| `feat/v0-T2-session-save @ 202fa68`（基线 T1 `f47f063`+main@`4f86b59`；ahead 3 / behind 16 vs main@`f67303a`） | 有条件通过 | **可合并**（试合 main 0 冲突、可编译、关键测试绿） | **8.0/10** | 0 / 4 / 13 | ① 16E 解码可扩展化（`fauna`/`powers`/自定义系统；否则 T5/T6 接入后存档必拒载）；② 补齐 restore 校验（`highwater==highwater13()` 全量比对、16W/16B/16C 必需、段 18 缺失拒绝）；③ 预分配钳制（`Vec/BTreeMap`/`decode_runtime` 用 `min(remaining/MIN_BYTES)`；保留 main 的 `save.rs` 硬化）；④ `restore_session` 仅 `Unavailable` 回退 unverified + T4 `ChronicleBridge::reseed_from_state` + T3/T5 `bootstrap_*` 语义 |

**复核（独立 target `E:\rust\target-review-t2`，临时 detached worktree `game-worktrees/review-t2`，用后已清理）**
- 分支 `202fa68`：`cargo check -p wb_sim --tests --locked` exit 0；`cargo test -p wb_sim --test save_v0_roundtrip --locked` **12 passed / 0 failed**（2.65 s，含 1024² ≤ 8 MiB 与不重放证明）。
- 试合 main@`f67303a`（`git merge --no-commit --no-ff main`）：**0 冲突**（`seg.rs` 仅差 `SUB_16E_SIM_SYSTEMS=9` 与 1 处文档链接；`save.rs`/`host.rs`/`ai/*`/`econ/state.rs` 自动并集）；试合后 `cargo check -p wb_sim --tests --locked` exit 0；`cargo test -p wb_sim --test save_v0_roundtrip --test session_root --locked` exit 0（`session_root` **47 passed**）；`cargo test -p wb_headless --test session_codec_roundtrip --locked` **3 passed**（5.67 s）。未复跑全 workspace。
- 红线：`#![forbid(unsafe_code)]`；新增库代码无 `unsafe`/`unwrap`/`expect`/`panic!`（唯一 `debug_assert!(false)` 在 `state_codec.rs:456`）；零新依赖；`wb_sim` 仍不依赖 `wb_save`；`wb_api` 仅依赖 `wb_core`；无硬编码金值污染（`session_root` 两处适配有注释）。

**核心实现核查（通过项）**
- 真实段 `{5,6,7,8,11,14,16,18}` 规范写出（`v0_save.rs:154-191`）；段 7 `WBR2`/段 8 `WBK2`（父母/子女/配偶 kind 0/1/2 与 `seg.rs` 约定一致）/段 11 `WBJ2`/段 14 `facts` 44 B/16B `WBE2`/16C `WBW2`/16E `WBSS`(tag 9)/16F `WB16`/16W `WHEEL`(tag 10)/18A 平面 RLE+18B 暖层+18D `"GM"`+`seg::GenMeta`（内层 `"gm"`）均与 `wb_api::save::seg`/`wb_save` 单源格式逐字节对齐。
- `world_hash`/`compute_world_hash`/`StateHash.world_hash` 统一为 `compose_world_hash(world, b"sim", clock, roster_bytes, facts_bytes)`（`v0_save.rs:133-151`、`host.rs:1132-1159`），`roster_bytes/facts_bytes` 与段 7/14 共用 `wb_api::save::seg`；移除 `WB-SIM-WORLD-v1`；`seq = CommandQueue::applied_through()` 与 `wb_save::WorldMeta.seq` 一致（报告 §4 偏离 W2 文本 `next_auto_seq` 有据，需裁决落档）。
- `restore_from_loaded(&loaded,&bundle)` 校验 `content_hash/rule_hash`（否则 `E-SAVE-META-MISMATCH`），不重放命令日志直接重建；6 内置系统全字段 `encode_state/decode_state`（Roster/RelGraph/JobBoard/RuleCooldowns/MacroLife Fenwick/EventLog `from_events` 链哈希/ObservationIndex+sift 重算/PoliWorld 全字段/Weather+HazardTable/BudgetGuard/CommandQueue/TimingWheel）；交叉校验段 7/8/11/14/16B/16C + 16E/16F/16W/18 规范再编码 + WBH2 终态 `world_hash_at_save` + 18D。
- 测试覆盖：段存在性/格式、不重放、save@60→续 80 tick 含命令一致、save@430→跨 @500 检查点一致、WBH2 同参对照、6 系统往返 `state_hash`、截断/翻转/缺段拒载、highwater/18D/ContentBundle 篡改拒载、无内置系统、1024² ≤ 8 MiB、18A/18B 恢复、重复恢复确定性、headless WBSV 容器 1 字节翻转/截断拒载。

**P1×4（带 文件:行号）**
- **P1-1 16E 解码硬编码 6 系统名、恢复路径不调用 `SimSystem::decode_state`**（`v0_save.rs:498-508, 524-599`，未知名 `:590`）：任何自定义系统（`register_system`）或 T5 `fauna`/T6 `powers` 会被写入 16E 但恢复返回 `E-SAVE-SIM-SYSTEM-UNKNOWN`（可存不可读）；报告 `:121,161`「16E 自动覆盖新增系统」不成立。修：加 `fauna`/`powers` 解码臂或 decoder 注册表并走 trait `decode_state`。
- **P1-2 restore 校验缺口**：段 6 仅比 `hw[0]/[5]`（`v0_save.rs:1056-1083`），`hw[6]/[7]/[9]/[10]/[12]` 的 1 字节翻转/篡改被接受（测试翻转列表 `save_v0_roundtrip.rs:427` 恰好跳过段 6）；16B/16C/16W 缺失静默接受，缺 16W 时时间轮 ops（`AUTO_SAVE` 等）无声丢失（`:999-1007, 1183-1194`）；段 18 为空跳过 18D/再编码校验（`:1224-1227`）。
- **P1-3 预分配放大（D-28 同类）**：`state_codec.rs:199-214` `len > r.remaining()` 后 `Vec::with_capacity(len)`（`Person/Slot/HistoryEvent` 等按 `sizeof(T)` 放大，256 MiB 段可达 GB 级）；`v0_save.rs:840-866`（`log_len/order_len/powers_len`）、`:536-542`；`story/codec.rs:190-199`。另本分支旧 `session/save.rs:442-463` 仍留 4M/1M 预分配与无 tick 上界（main 已修，合入勿回退）。
- **P1-4 `SimSessionDriver::restore_session` 吞内容错误**（`ports.rs:346-359`）：`build_bundle_from_source` 任意 `Err` 都回退 `restore_from_loaded_unverified`，跳过 `content_hash/rule_hash` 校验；应仅对 `ContentError::Unavailable` 回退。

**P2×13 要点**：DA-06 续跑仅 80 tick（未 400 tick/边界 N=0,1,49,50,51,399,400,401/1024² 续跑/bundle 正路径/from_bootstrapped）；16E/16F 语义篡改仅靠“再编码等同”+容器 checksum 兜底（WBH2 不含系统 state_hash；16F `stats/revision/view_seq/command_log/cadence`、16W op payload 可过 restore）；18A/18B 在 `wb_sim` 双份实现无跨 crate 字节 parity 测试；`PartsHash.terrain` 用私有 `terrain_digest`（仅热层）而非 `world_layer_hash`（W2 建议同源）；`seq` 语义需裁决；`Command` 编码失败吞错（`state_codec.rs:451-462` `debug_assert!(false)`）待 T6 CommandKind 扩展；`loaded.meta↔rt` 缺 `world_id/session_config.*/population/terrain==meta.size` 比对；`bootstrap_fauna/bootstrap_report` 读档后 `None`；T4 `ChronicleBridge` 游标未持久化（集成须 `reseed_from_state`）；commit 标题「16G fauna」失实、`ports.rs:8,11`/`session/mod.rs:20` 注释仍称「段 16 回放载荷」、报告「配偶双向」与实现（每人单向）不符；本地 `read_varint` 不拒非规范编码；16C 为有损摘要（clamp/dedup/scheduled 空）需注明；测试小项。

**证据**：`synthesis/qa/impl-review-v0-T2-session-save.md` §0–§7；分支 `202fa68`、main `f67303a`、T3 `1cc7f9f`/T4 `86c62de`/T5 `f602f94`/T6a `d6e7bc6` 分支报告与源码；`V0_INTEGRATION_WIRING_PLAN.md` §3 W2/§4.2 T2/§5.3 R1/R2/R10、`state-hash-coverage-audit*.md`；临时 worktree `game-worktrees/review-t2` 与 `E:\rust\target-review-t2` 已清理；Agent Note：`synthesis/qa/agent-notes/review-t2/implemented/testing/2026-12-21-v0-T2-review.md`（verify-agent-note-tree/format 均 ok）。
