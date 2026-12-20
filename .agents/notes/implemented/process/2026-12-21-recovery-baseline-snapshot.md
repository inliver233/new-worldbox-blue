# Agent Note: 恢复基线事实快照（2026-12-21）：V0 验收、代码现状、docs 推送与待裁清单

Status: implemented

## Problem

- **中断后的事实真空**：会话在 2026-12-18 04:26 前后中断，主进程上下文丢失。恢复时若凭旧上下文或旧台账（`queue.md`、巡检报告停留在 2026-12-18）派发与裁决，会误判 main 是否已含 T 系列、24 个未合分支状态、V0 验收进度、双组合根/神力/存档/资产/bevy 默认等关键缺陷、docs 是否已推、E 盘余量；且 `verify-v0-live-run` 的实测点（`9933317`）与当前 main（`f67303a`）相差两个提交，口径不能混用。
- **需要统一基线**：2026-12-21 恢复会话的裁决（bevy_view 默认关、V1 范围 D-V1-01…08、V0 恢复推进计划）都以同一组只读盘点事实为前提，需先把盘点结果固化为可引用、可复核的基线快照，并标明口径差异与时效。

## Decision

2026-12-21 恢复会话以只读盘点（`E:/新worldbox项目调查/tmp/recovery/` 下 `A1-v0-acceptance.md`、`A5-code-state.md`、`A6-docs-push.md`、`A7-rulings.md`；快照时未见 A2–A4 独立文件，如后续落盘以实际为准）作为恢复基线。基线事实（截至 2026-12-21 01:30–01:40，只读、未做 git 写操作）：

### 1. 仓库与提交

- `game` 仓：main = **`f67303a`**（2026-12-18 04:16 `merge(chore): hardening S batch 1`，= `9933317` + `ed70654` 修 `state_payload_meta` v2 偏移 + hardening）；**24 条未合分支**（V0 相关 10：`feat/v0-app-three`、`feat/v0-T2/T3/T4/T5/T6a-*`、`feat/v0-08-slice-run`、`feat/v0-10b-assets-bind`、`feat/v0-14-input-script`、`feat/v0-16-verify-scaffold`[废弃]；非 V0 收尾：`feat/i6-perf-regress @036b4bd`、`feat/i6-headless-validate-content @f0ad109`、`feat/i6-audio-kira @3510428` 等）；WIP worktree `game-worktrees/v0-T7-real-scenario`（基于 `4f5525d`、dirty 未提交、`cargo check` 过）。
- 代码规模（A5）：13 crate、418 个 `.rs`、约 **300,496 行**、**2,213 个 `#[test]`**、**0 个 `todo!`/`unimplemented!`**；无 `wb_script` crate、无依赖环；`wb_app` 为唯一 L4，直接依赖全部在允许表内。
- `参考项目`（docs）仓：main = **`c443b4f`**（`docs(state): recovery snapshot — patrol r3, impl reviews, state-hash audit, content balance, verify-v0 live run, INBOX`）；已推 origin 且远端 main == 本地 HEAD（`git ls-remote` 核对 MATCH），此前未推的 `4a9dbcd`、`bfbad59` 一并推送；`git status --short` 空（A6）。

### 2. V0 验收实测（`verify-v0-live-run`，@ `9933317`，`verify_v0 --skip-cargo`）

- 总判定：**exit 1，overall=FAIL，complete=false**；20 检查 PASS 4 / FAIL 2 / PENDING 11 / SKIP 3；阶段 A SKIP、B/C/D/G PENDING、E FAIL（`tests/screenshots/v0/` 规范基线 0 张）、F FAIL（longrun p99 55–59 ms@512²、158.62 ms@1024² > 4/8 ms 预算，p95 仅 0.07 ms，33/2000 tick 超预算，panics 0）。
- **V0-P01…P18 实测口径：已满足 0 / 部分 14 / 未满足 3（P05、P08、P15）/ 未运行 1（P14）**；静态口径差异：r2 清单 0/18/0/0、patrol-g-r3 0/16/1/1；基线采用最保守的实测口径。
- **U40 八步闭环：端到端 0/8**；实现级 3 通（①②④）/ 4 半通（③⑤⑥⑦）/ 1 未通（⑧）。
- 其它实测：`wb_app --headless --screenshot-script hud --size 1024` exit 0（7 张 1280×720 PNG、双跑逐字节一致、pop 16、settlements 4、存档 `saves/slot1.wbsv` 4,829,716 B）；`--screenshot-script screens` exit 0（3 张）；`--screenshot-script v0` exit 2；`wb_headless scenario v0_slice --driver sim` exit 2（20 断言 0 pass/2 fail/18 未求值）；`validate-content` exit 1（main 无该子命令）；fmt/clippy/deps gate/unsafe scan PASS；`cargo test --workspace` 未完成（E 盘被并发构建打满、rustc LLVM IO failure）。

### 3. 关键结构性缺陷（A1/A5）

- **双组合根**：`wb_app` 自造 `wb_app::session::GameSession`（`crates/wb_app/src/session/mod.rs:398`，自造 `step_tick`、`movement_step` 为应用层占位、存档走 `SaveBuilder` 最小 WBSV）与 `wb_api::session::GameSession` trait（`crates/wb_api/src/session.rs:326`，由 `wb_sim::SimSession` 在 `crates/wb_sim/src/session/ports.rs:109` 实现）并存；`wb_app` 不消费 `SimSession`，消费 `SimSession` 的只有 `wb_headless`。
- **神力空转**：`SessionExecutor::run_command_phase` → `apply_world_command` 的 `CommandKind::Power` 分支只做 `world.set_moist(...)` 占位并返回 `PowerEffects::default()`（`crates/wb_sim/src/session/tick.rs:444-462`），不走 `PowerRuntime`/handler；`SimSession::PowerHost::apply_power` 仅暂存 `pending_powers` 返回默认效果（`host.rs:1542-1570`）；`wb_app` 神力点击只弹 `CAST: V0-07 PENDING` toast 不写世界；`PowerRuntime`（`wb_sim/src/powers/runtime.rs:335-361`）持 owned `WorldMap` 副本 + 独立 `EditState`/`StoryState`，与 `SimSession` 不共享；52 条 `POWER_DEFS` / 12 handler / 40 占位。
- **存档回放式**：`SimSession::SessionSaveSource` 只写段 16（`SECTION_WORLD_STATE=16`）+ 18A 地形；段 16 载荷是 WSIM v2 确定性回放型（magic `WSIM`、version 2、`expected_world_hash`、`applied_log_len` + `(apply_tick, Command)*`、`pending`、`pending_powers`；`crates/wb_sim/src/session/save.rs`），载入 = 重建世界 + 重放命令日志到 target_tick + 比对 `world_hash`；未使用 `wb_save` 的 16A–16E 子区结构。
- **wb_app 仍用 `FirstAtlas`**：`crates/wb_app/src/atlas.rs`（26 生境 × 4 变体 + 装饰 + 16 人物精灵，确定性噪声 + 64 色板派生）未读取 `assets/art`/`assets/ui`；`assets/` 共 56 文件 14M（art 6.2M、fonts 7.3M、ui 408K），无 `audio/` 目录；中文字形只探测不绘制（`ui/font.rs` 内建 5×7 ASCII 位图；`assets/fonts` 已含 `fusion-pixel-12px.ttf`、`noto-sans-sc-subset.otf`）；UI 默认英文。
- **bevy 默认冲突**：`crates/wb_app/Cargo.toml:48` `default = ["bevy_view"]`，触发文档仓 `workspace/scripts/check_layering.mjs` LAY-DEP-03 P0（`default` 含 bevy → “必须默认关闭”，`:205`/`:621-625`）；game 侧 `check_deps_gate.sh`/`verify.mjs` 用 `--no-default-features` 规避；已由 2026-12-21 裁决改为 `default = []`（见关联笔记）。
- **内容与 CLI**：`content/` 153 文件（141 `.ron` + 10 `.mjs` + 2 `.md`）1.4M；生物 `batch1` 41 + `batch2` 60 = 101；`content/powers.ron` 52 条 `PowerDef`；`wb_headless` 子命令仅 `Help/Version/List/Scenario/Bench/GenProgress/Longrun`（无 `gen`、`validate-content`）；`scenario` 默认 `driver="toy"`，`--driver sim|real` 才走真实驱动。

### 4. 环境与待裁清单

- 磁盘：E 盘清理后可用 **~293GB**（`df` 观测 291G / 1.9T，85% 已用）；恢复前 `verify-v0-live-run` 期间 E 盘被并发构建打满（仅剩 52 MB）致 `cargo test` 未完成，恢复前已清理。
- 待裁清单（A7）：`INBOX.md` 末 150 行 23 条（R-01…R-23）+ D-V1-01…08（8 条）+ V1 计划建议 S-01…S-05 = **31 条待裁 + 5 条建议**；其中 21 条主项属 V0 内可做、1 条（R-21）主项延后 V1；早期 12 条 `decision-request`（Q-01…Q-12）已闭合留档。
- 口径纪律：**未合分支成果不计为已满足**；静态口径与实测口径并列、不混用；行号与缺陷定位以 `A1`/`A5` 为索引。

## Alternatives considered

- **凭会话记忆或旧 `queue.md`/巡检报告直接推进，不做盘点** — 最强论据：省一轮只读盘点，恢复即开工。但会话已断 3 天，main/分支/docs/磁盘均已变化，旧口径（如“bevy 默认开已追认”、E 盘余量估算）会直接导致错误裁决与派发；故先做只读盘点并把结果写成基线快照。
- **直接重跑完整验收/门禁（含 `cargo test --workspace`）作为基线** — 最强论据：实测比只读盘点更权威、更全面。但恢复时 E 盘刚因并发构建打满出现 ENOSPC/LLVM IO failure，全量构建耗时且会再次占满磁盘；盘点沿用已有 `verify-v0-live-run` 实测并标明其快照点（`9933317`），完整复测放到 T9/验收收口，故不重跑全量。
- **采用静态清单口径（r2 清单 0/18/0/0 或 patrol-g-r3 0/16/1/1）作为基线** — 最强论据：覆盖全 18 项、有文档背书且不依赖实跑。但静态口径偏乐观或与实测不一致，会掩盖 P05/P08/P15 未满足与 P14 未运行；故基线采用实测最保守口径 0/14/3/1，并把其它口径并列在案。
- **把未合分支成果计入“已满足”或把 WIP 当完成** — 最强论据：更接近“实际工作量已完成”，可减少重复劳动。但未合分支可能被 rebase/改写/废弃（如 `feat/v0-16-verify-scaffold` 已废弃、`v0-T7` 为 dirty WIP），未经合并与审校不能算验收证据；故基线只记 main 事实，未合分支单列、不计入满足。

## Consequences

- **收益**：恢复会话的所有裁决与派发引用同一份事实基线（commit、实测状态、缺陷定位、磁盘余量、待裁清单），避免重复盘点与口径混用；明确实测/静态口径差异与快照点（`9933317` vs `f67303a`），并把“未合分支不计已满足”固化为纪律；A1/A5/A6/A7 提供可复核定位（双组合根 `session/mod.rs:398`/`ports.rs:109`、神力占位 `tick.rs:444-462`、WSIM v2 `save.rs`、`atlas.rs`、`wb_app/Cargo.toml:48`、`check_layering.mjs:205/621-625`）。
- **代价与已知上限**：快照有时效性——随 T 系列合并、bevy 默认关修复、`verify_v0` 复测与 E 盘使用变化会过期，只在 2026-12-21 恢复时点成立；V0 实测点 `9933317` 与 main `f67303a` 差两个提交（`ed70654` 修 v2 偏移 + hardening），未重测；A2–A4 未见独立文件；`verify_v0` 完整阶段 A 因磁盘未跑完；验收结论只反映 main 现状，不代表 24 个未合分支的潜在价值。
- **触发重访的信号**：任一 T 波/旁路合并进 main、`verify_v0` 复测、里程碑（V0 关闭/M9）或新一轮 Deep 巡检后，快照即过期，应更新或新开里程碑快照；E 盘余量再次低于告警线需刷新环境事实。

## Verification

- 来源：`E:/新worldbox项目调查/tmp/recovery/A1-v0-acceptance.md`、`A5-code-state.md`、`A6-docs-push.md`、`A7-rulings.md`；`synthesis/qa/verify-v0-live-run.md` 与 `verify-v0-live-run-SUMMARY.md`；`synthesis/blueprint/V0_INTEGRATION_WIRING_PLAN.md`；`synthesis/blueprint/V0_ACCEPTANCE_CHECKLIST.md`。
- 可复核命令：`git -C game log --oneline -1`（`f67303a`）；`git -C game branch --no-merged main | wc -l`（24）；`git log --oneline -1`（`参考项目` 仓，`c443b4f`）；`df -h /e`（~291G 可用）；`grep -n "default" game/crates/wb_app/Cargo.toml`（快照时 `default = ["bevy_view"]`）。
- 关联笔记：[V0 恢复推进计划](2026-12-21-v0-recovery-plan.md)、[bevy_view 默认关闭裁决](../architecture/2026-12-21-bevy-view-default-off-ruling.md)、[V1 范围裁决 D-V1-01…08](../architecture/2026-12-21-v1-scope-rulings-d-v1-01-08.md)。
