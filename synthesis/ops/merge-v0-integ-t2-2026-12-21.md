# 合并报告 · `feat/v0-integ-t2`（V0-T2 SimSession 真实段存档/恢复 + WBH2 world_hash）

- 日期：2026-12-21（train-driver-wave1 合并 + fix-t2-16e-decode 紧急修复）
- 分支：`feat/v0-integ-t2` @ `29e2389`（单提交 cherry-pick；worktree 与分支已删）
- 合并提交：**`01bda43`**（`--no-ff`，零冲突；合并后原样 12 项测试失败，见 §2）
- 修复提交：**`3932014`**`fix(sim): 16E decode arms for fauna+powers (T2/T5/T6a integration)`（+22/−2，仅 `crates/wb_sim/src/session/v0_save.rs`）；随后 **`d259265`**`docs(notes): agent note for T2 16E decode arms (fauna+powers)`（Agent Note，+41）
- 前一个 main：`e8ee520`（`impl-v0-integ-t56-v1`，T5 fauna + T6a PowerRuntime）
- tag：`impl-v0-integ-t2-v1` → `01bda43`（T2 merge commit）
- 最终 main：`d259265`（已推送 GitHub，远端 == 本地）

## 1. 内容

- T2（`29e2389`，44 files +7910/−54）：`SimSession` 规范段存档 `{5,6,7,8,11,14,16,18}` + 段 16 子区 `16B/16C/16E(WBSS 全系统容器)/16F(WB16 runtime)/16W(TimingWheel)` + `restore_from_loaded(_unverified)` 不重放 + `world_hash` 统一 WBH2 `compose_world_hash`；`wb_sim/src/{state_codec,ai/codec,econ/codec,life/codec,poli/codec,story/codec,wx/codec}.rs`；`wb_api::save::seg::SUB_16E_SIM_SYSTEMS = 9`；测试 `save_v0_roundtrip`（12）等。
- 根因（T2 审校 `impl-review-v0-T2` 的集成必改项 P1-1）：`encode_sim_systems` 写全部已注册系统，`decode_sim_systems` 只硬编码 6 个内置名；合入的 main 默认系统表含 T6a 的 `powers`，T5 的 `fauna` 可经 `register_system` 注册 → `E-SAVE-SIM-SYSTEM-UNKNOWN`。
- 修复（`3932014`）：`decode_sim_systems(bytes, seed, size)` 增参；`"fauna"` → `FaunaSystem::from_encoded(&data)`（WBSF v1，`state_hash` 逐位一致）；`"powers"` → 空载荷校验 + `PowerSystem::new(seed, size, size, PowerRegistry::builtin())`（与 `host.rs` 构造同参）；调用处传 `rt.meta.seed, rt.meta.size`；未知名仍 `E-SAVE-SIM-SYSTEM-UNKNOWN`；`count > remaining` 预分配钳制（D-28）与截断拒绝未动。

## 2. 门禁

### 2.1 T2 合并提交 `01bda43`（修复前，RED）

`cargo test --workspace --locked --no-fail-fast`：**12 failed**（TRAIN-wave1 记录）——`wb_sim --lib v0_save` 1、`save_v0_roundtrip` 8/12、`session_root` 1、`wb_headless session_codec_roundtrip` 2/3；根因均为 `E-SAVE-SIM-SYSTEM-UNKNOWN`。

### 2.2 修复 + Agent Note（`3932014` / main `d259265`）

| # | 门禁 | `3932014` 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（日志 `tmp/recovery/fix-t2-16e-clippy.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2308 passed / 0 failed / 15 ignored**（80 组 `test result: ok`；日志 `tmp/recovery/fix-t2-16e-workspace-test.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（13 active；`fix-t2-16e-deps.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`fix-t2-16e-unsafe.log`） |
| — | Agent Note verify（`AGENT_NOTE_ROOT=game/docs/agent-notes`，node 24 `--experimental-strip-types`） | tree `ok: 3 note(s) tree and relative links verified`；format `ok: 3 note(s) verified`；archived `ok: 0 archived note(s) verified`（exit 0） |

较上一合并 `e8ee520` 2293 → 2308 passed（+15：T2 新增 `save_v0_roundtrip` 12 + `wb_sim --lib` 等）。

定向（修复后）：`wb_sim --lib v0_save` 1 passed；`save_v0_roundtrip` 12 passed；`session_root` 47 passed；`fauna_save_view` 16 passed；`powers_session` 9 passed；`wb_headless session_codec_roundtrip` 3 passed。

`d259265` 仅追加 `docs/agent-notes/implemented/bug-fix/2026-12-21-t2-16e-decode-arms.md`（非 Rust，不影响 G1–G6；git diff `3932014..d259265` = 1 file +41）。

## 3. 推送与 tag

- `reference/workspace/scripts/push_game_github.sh main --tags` 首次 exit 1：脚本把 `HEAD:refs/heads/main "$@"` 与 `--tags` 组合，git 报 `dst ref refs/heads/main receives from more than one src`（`--tags` 不能这样透传）。
- 改为：`bash workspace/scripts/push_game_github.sh`（push main：`e8ee520..3932014 HEAD -> main`，exit 0）→ 再 `git -C game push "$REMOTE" --tags`（`[new tag] impl-v0-integ-t2-v1`，exit 0；`REMOTE` 为带 token 临时变量，仅环境内，未落盘未打印）。
- Agent Note 提交后再次 `push_game_github.sh`：`3932014..d259265 HEAD -> main`，exit 0。
- 核对：
  - `git ls-remote origin refs/heads/main` = `d259265e4de048d44c94dec716ebade5641f2179` == 本地 HEAD ✓
  - `refs/tags/impl-v0-integ-t2-v1` = `01bda43256093e0009526b9ff12236b474331fb0` == 本地 tag ✓
  - 远端 main 历史：`e8ee520 → 01bda43 → 3932014 → d259265`。

## 4. 清理

- `git worktree remove ../game-worktrees/v0-integ-t2 --force` ✓；`git branch -d feat/v0-integ-t2` ✓（was `29e2389`，已合并）。
- `feat/v0-integ-t2-fix` 分支在任务开始前已被 train-driver 删除（`7452b7f` 与 `01bda43` 树相同），无 worktree 残留。
- 临时 scratch 测试 `crates/wb_sim/tests/zz_scratch_16e_check.rs` 用后已删（未提交）。
- `CARGO_TARGET_DIR=E:\rust\target-merge-runner` 为合并列车共用缓存（18G，`MERGE-runner-1.md` 记「保留供后续合并复用」），**未删除**；本任务未新建其他 target 目录。

## 5. 遗留

1. **`PowerSystem::encode_state` 仍为空载荷**（T6a 遗留）：`restore_from_loaded`（不重放路径）恢复出的 `powers` 冷却/充能/信仰为初始态；实测带 1 条已提交神力（`last_used={PowerId(1):Tick(10)}`、`facts=1`、`history=1`）的会话经 `restore_from_loaded` 后 `system_state_hash("powers")` 变化（`snapshot_state_hash().parts` 不含 powers 字段故 `snapshot_state_hash` 仍相等），`command_log` 在 16F 保留但 `restore_from_loaded` 不重放。WBSV `restore_from_bytes` 重放路径不受影响。**待 `feat/v0-T6b-powers @8ec59dd`（WBPW/WBPS 规范编码）合入时把 `"powers"` 臂改为非空载荷 `PowerRuntime::decode_state`**；合入前带冷却的会话走 T2 真段恢复会丢失冷却（T2 审校已列，非本修复引入）。
2. `fauna` 默认仍不由 `from_bootstrapped` 自动注册（T3 接线）；16E `"fauna"` 臂在显式 `register_system` 后生效（`fauna_save_view` 覆盖单系统往返；未单列 16E fauna 集成用例）。
3. T2 审校其余集成必改项（段 6 highwater 全量比对、16W/16B/16C/18 必需、`vec` 预分配钳制、`restore_session` 仅 `Unavailable` 回退）未在本紧急修复范围（本次仅关闭 16E 可扩展性项 P1-1；`decode_sim_systems` 的 `count`/`log_len`/`order_len`/`powers_len` 既有钳制保留）。
4. 16E 子区 tag=9 与 T1 `16E_rules`(tag 5) 命名冲突、`WeatherSection::decode` 16 vs 14 B 预检、`wb_headless::sim_save` 旧回放薄兼容——T2 既有遗留，未改。
5. 第三方分支未合：`feat/v0-T6b-powers @8ec59dd`、`feat/v0-integ-t34`（abort，改派 integ-t34-r2）、`feat/v0-T7-port` 等（见 TRAIN-wave1 §6）。

## 6. 回滚

- 回滚修复：`git -C game revert 3932014`（或 `git revert d259265` 再去 note）。
- 回滚整个 T2 合并：`git -C game revert -m 1 01bda43`；本地/远端锚点 `e8ee520`（远端 main 需 force-push 才回退，不推荐）。
