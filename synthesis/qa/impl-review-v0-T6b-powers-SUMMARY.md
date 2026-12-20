# V0-T6b 神力端到端接线 · 独立审校摘要（任务 `review-t6b`）

**结论：修后可合（Conditional Pass，不可按现状直接合并 main）｜总评 7.2/10（分支自身 8.1 / 合并就绪 6.2）｜P0×1 / P1×4 / P2×9。** 详版 `synthesis/qa/impl-review-v0-T6b-powers.md`。

**对象**：`feat/v0-T6b-powers`，审校完成时 tip **`1887390`**（`3937d5f` 起，`08c68c6` merge main@`e8ee520`；审校进行中 03:20–03:33 实现子进程又推 `8ec59dd` 主体接线 + `f6c20e2` 测试 + `1887390` note，共 5 commits / 14 文件 +2174 −123，vs merge-base `e8ee520`）；main 审校期间 `01bda43` → `3932014`（16E decode arms）→ `fe52f15` → **`db43093` T3+T4 r2 合入** → `ecfd0ba`。`wb_api` 零改动、零新依赖、`#![forbid(unsafe_code)]`。

**独立复核（临时 detached worktree `game-worktrees/review-t6b` + `E:\rust\target-review-t6b`，用后已清理）**
- tip `1887390`：`powers_session` **18 passed**、`session_root` **47**、`bootstrap` **24**、`content_alignment` **6**、`lib powers` **33**、`powers_world_hash` **2**、`powers_real_driver` **4**；`cargo fmt --check` PASS；`save_v0_roundtrip` 分支上无此 target（分支不含 T2），在 main×T6b 合成树补跑。未独立复核 clippy/全 workspace。
- `git merge-tree --write-tree main feat/v0-T6b-powers`（main@`ecfd0ba`）：**5 文件冲突** `session/save.rs`、`session/host.rs`、`session/tick.rs`、`story/mod.rs`、`wb_headless/src/real_driver.rs`（main@{`d259265`} 时仅 `save.rs`；T3+T4 r2 合入 main 后扩为 5 个）；`ports.rs`/`bootstrap.rs`/`session_root.rs` 自动合并但需语义裁决。`T6b × feat/v0-integ-t34`（旧分支，已被 r2 取代）：4 冲突（real_driver/host/story/bootstrap）+ 自动合并 `host.rs` 重名 `E0592` 编译失败。
- 合成树实跑：main×T6b **patch 前** `save_v0_roundtrip` 4/12、`session_root` 46/47（均 `E-SAVE-SIM-SYSTEMS`）；把 main `v0_save.rs` `"powers"` 臂接 `decode_state` 后 **12/12 ✓、47/47 ✓**。tip×旧 T4 分支（去重后）：`chronicle_session` 9/12、`powers_session` 17/18（WSIM v3 偏移）。

**核心通过项**
- 阶段 1 真效果：`tick.rs:350–398` 走 `PowerSystem::runtime_mut().apply_command(world, edit, &cmd)` 借用同一世界；`apply_world_command`（moist 占位）删除，无 `PowerSystem` 一律 `Refused(NotAllowedInState)`；`Pause/Step/Speed` 在 `submit` 与阶段 1 双拒；`Load/Export/Undo(n)` 拒绝矩阵（ports.rs:169–191）；`MAX_POWER_RADIUS` 32→64（host.rs:75）。
- 探针：fire+volcano 同 tick → `Applied{affected:12}`/`Refused(InvalidParams("power handler not implemented"))`；events `PowerUsed/PowerRefused/Chronicle×2`；fx 仅 Applied；`StoryState.log` `MiracleWitnessed`(70)+`Custom`(25)；chronicle 晋升 1 条。12 示范 handler 全通，40 占位拒绝；`spawn_person` 实体进 `SimView`。
- preview=apply 同源（host.rs:1606–1740；`res.cells.len()==pv.affected_est==阶段1 affected`）。
- `PowerState` WBPS v1（state.rs:167/209）、`PowerRuntime` WBPW v1（runtime.rs:1598/1689，`history` 不入档、校验后提交、失败不改状态）、`PowerSystem::encode_state/decode_state`（system.rs:111–123）；上界 `len(min_entry)` 防放大；无墙钟/HashMap，全部 BTreeMap 升序、`decode→encode` 逐字节幂等。
- 52 条 `POWER_DEFS` 与 `content/powers.ron` id 顺序/数值 52/52 一致；`from_content_bundle`（registry.rs:1632）按 name 覆盖不重排、`enabled` 保守收窄；`runtime_id_for_content/by_name` 钉住内容字母序 id ≠ 运行时 id。
- `save.rs:323/389` tag 0..9 往返 15 种 `CommandKind`（修 T6a P1-1）；WSIM v2 头偏移分支内不变。
- `RealDriver` `builtin_id` 映射、`center/radius/params` 按 `PowerMeta`、`PowerUsed/PowerRefused/Notice` TraceEvent；`v0_slice` trace `PowerUsed=6`、双跑 hash 一致。
- 新增库代码无 `.unwrap()/.expect()/panic!`（唯一 `tick.rs:369 .expect("PowerSystem downcast")` 为 main 既有且前置已判 Some）。

**P0×1**
- **P0-1 提交期越界拒绝写编年史 → 违反 V0-01 契约 + 与 main B-P1-1 裁决 (a) 冲突 + WSIM 存档不可恢复**：`host.rs:1069–1074`、`host.rs:1103–1136 record_power_refused_at`、`ports.rs:158–163` 在提交期写 `StoryState.log` `PowerRefused` 事实 + `SessionEvent::PowerRefused`；实测 `apply_command(oob)`/`submit(oob)` 后 `save_bytes` Ok 而 `restore_from_bytes` → `Decode("restored simulation state hash does not match saved hash")`（被拒命令不入 `command_log`，重放不重建事实，WBH2 覆盖 `StoryState.log`）。main `chronicle_session.rs:363` 断言提交期不写账本/事件；`wb_api/src/session.rs:302–307` 契约原文。测试 `powers_session.rs:838–908, 983–1030` 钉住错误语义。

**P1×4**
- **P1-1 T2 16E `"powers"` 解码臂拒收非空 WBPW**（main `v0_save.rs:596–609` `if !data.is_empty() → E-SAVE-SIM-SYSTEMS`；T6b `system.rs:111–123` 输出 WBPW）→ 合并后 `save_v0_roundtrip` 8/12 FAIL、`session_root` 1 FAIL；patch 后 12/12 + 47/47 ✓。
- **P1-2 T3+T4 r2 合并冲突（双写 + 重名 + WSIM v3）**：T6b `tick.rs:403–429 record_power_chronicle` 与 main `chronicle_bridge.rs:553 sync_power_results` 双写（探针 `POWER_USED facts=2`/`Chronicle=2`）；T6b `host.rs:987–995` 与 main `host.rs:853–861` 重名 `E0592`；`powers_session.rs:1126–1129` 钉 v2 偏移 vs main v3（`save.rs:43`）。
- **P1-3 内容注册表/读档注册表未进生产路径**：`from_content_bundle`/`install_power_registry`/`restore_from_bytes_with_registry` 仅测试调用；main `new_from_bundle_with`/`from_bootstrapped`（`host.rs:552,715`）仍 builtin；`ports.rs:470–490 restore_session` 不用内容注册表。
- **P1-4 T6a P1-5 遗留**：`mark_fire`（`runtime.rs:413`）仍 `pub(crate)` 且只 harness 调；`wx` Wildfire/读档重建不置位 `has_fire` → `spread_fire` 早退（`runtime.rs:579`）。

**P2×9 要点**：RealDriver 提交期 Err 分支 + drain 事件双发 `PowerRefused`（`real_driver.rs:253–258` 与 `:277–300`，实测 trace 3 条 vs 报告写 2）；`record_power_refused_at` 用 `cmd.commit_tick`（未来刻）；WBPW 无 `history` 致 T2 读档后 `powers` 指纹变、Undo 不可用；`from_content_bundle` 不覆盖 `params`、`kind` 4 落回内建；`powers_session.rs:1–20,661` 文档/测试名过期（仍称 legacy moist 占位）；`PowerRuntime::apply_command` 其余控制面仍 `control_applied()` 且 `SwitchWorld` 改 `epoch`；`v0_slice.ron` heal radius=6 < 下限 15（实为 `InvalidParams("radius")`）；`SessionPowerHost` 立即写世界不进 `command_log`（T6a P1-3 遗留）；`spawn_person` 不进 `LifeSystem` 人口 + `compute_state_hash` 无 `powers` 映射（main `host.rs:1289–1303`）。

**合并前必改项（4）**
1. 删提交期 `record_power_refused_at`（P0-1）：`host.rs:1069–1074`、`ports.rs:158–163` 与 `host.rs:1103–1136`；改 `powers_session.rs:838–908, 983–1030`；补「越界提交后 WSIM save→restore 成功」回归。
2. main `v0_save.rs:596–609` `"powers"` 臂接 `PowerSystem::new(...)` + 非空 `decode_state(&data)`（P1-1）。
3. 按 D4/裁决 a 做 T4 合并：删 T6b `record_power_chronicle` + 内联 `push_power_event`；删重复 `drain_session_events/session_events`；`restore_from_bytes_with_registry` 套 main `restore_replay`；WSIM v3 偏移、8 系统计数同步（P1-2）。
4. `new_from_bundle_with`/`restore_session` 接 `from_content_bundle` + `install_power_registry`/`restore_from_bytes_with_registry`；`mark_fire` 提 `pub` 并在 `wx` 火态/读档处调用（或主进程裁决延后入 backlog）（P1-3/P1-4）。

**报告一致性**：`tmp/recovery/T6b-powers-wire.md` tip/测试数字与实跑一致（lib 455/headless 88/clippy 未独立复核）；§6 声明 D4 去重但代码未做；§5 `PowerRefused=2` 与 `t6b-out/trace.jsonl` 实际 3 不符；漏报 P0-1/P1-1/P1-3/P1-4。

**证据**：`synthesis/qa/impl-review-v0-T6b-powers.md` §0–§9；日志 `tmp/recovery/rt6b-{powers_session,suite,tip2,merged,merged-session_root,merge2,merge2b,x34,x34b,main-save_v0_roundtrip,main2-save_v0_roundtrip}.log`；builder 产物 `tmp/recovery/t6b-out/`；Agent Note `synthesis/qa/agent-notes/review-t6b/implemented/testing/2026-12-21-v0-T6b-review.md`（verify tree/format ok）；临时 worktree `review-t6b / -main / -merge / -merge2 / -x34 / -x34b` 与 `E:\rust\target-review-t6b` 已清理。
