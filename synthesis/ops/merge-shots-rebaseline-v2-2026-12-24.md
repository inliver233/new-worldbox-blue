# 合并报告 · `feat/shots-rebaseline-4`（v0 规范 10 张截图重录 + README + Agent Note）

- 日期：2026-12-24（train-driver-wave6；Wave-6 合并列车）
- 分支：`feat/shots-rebaseline-4` @ `0a0a3d9c80b106dbe22408ae7148b4112d09238c`（`e76943c` 10 张 PNG → `cb8d190` README → `0a0a3d9` Agent Note；基于 `13002b9`；与 main 差异 12 文件 +111 −19，其中 10 张 PNG 二进制）
- 合并提交：**`42a2ca507ebecedb7400f32e97ff43d90c2f41e7`**（`--no-ff`，零冲突，父 `9839f4f` + `0a0a3d9`）
- 前一个 main：`9839f4f`（`impl-bevy-playable-build-v1`）
- tag：`impl-shots-rebaseline-v2`（annotated，`3eae007` → `42a2ca5`；`impl-shots-rebaseline-v1` 已于 12-22 指向 `d9c08d6`，故用 v2）
- 作者报告：`tmp/recovery/SHOTS-rebaseline.md`（2026-12-24 12:03 / 20:31 更新）

## 1. 内容

- `tests/screenshots/v0/01..10_*.png`（10 张，每张 3,687,468 B，1280×720 RGBA8）：`wb_app --screenshot-script v0 --seed 3271 --size 1024`（CPU 离屏，WATERSHED）在 main `13002b9` 重录；`state_hash=076d2a614c0ce75a`，`ticks=230 pop=57 instances=305`。取代 12-21 05:45（`8190d5b`）旧基线（旧基线早于 cjk-font-render / daynight-tint / onboarding / world_clock d9c08d6 / session bridge 变更）。
- `tests/screenshots/v0/README.md`（+72/–19）：记录本次重录的 sha256、渲染条件、已知缺口。
- `docs/agent-notes/implemented/testing/2026-12-24-v0-screenshots-rebaseline.md`（+39）：Agent Note（D01/U03）。
- 明确不含：无 Rust 代码、无脚本/常量/默认语言变更；容差未放宽（`LIMITS.image_diff` 仍 ≤2 / ≤0.5% / ≤2）。

## 2. 合并前/作者验证参考

- 双跑 A/B（`shots-r4-cap-A`/`B`）10/10 sha256 相同；与 `d9c08d6` 构建输出（`shots-r4-cap-C-d9c08d6`）10/10 相同；与 `verify_v0` 自动采集 `shots-r4-verify/screenshots/current` 10/10 相同。
- 与旧基线（`8190d5b`）diff：01 changed 3.21% / MAD 3.78，02 changed 1.86% / MAD 2.45，03..10 changed 93.8–95.2% / MAD 20.7–70.6 → 10/10 超容差，确为旧渲染。
- `verify_v0 --skip-cargo`（HEAD `e76943c`，`shots-r4-verify/v0_acceptance.json`）：**E.baselines_present PASS、E.baseline_validation PASS、E.capture_compare PASS（10/10 exact_equal，max 0 / changed 0 / MAD 0）**；整体 14 PASS / 2 FAIL / 1 PENDING / 3 SKIP（FAIL 仅 F.app_soak 与 G.budget 性能项，PENDING 为 G.perf_regress，非截图项）。
- 作者 worktree 门禁：fmt exit 0；`clippy -p wb_app --all-targets --locked -- -D warnings` exit 0；`cargo test -p wb_app --locked` 158 lib + 6+7+15+6+1+4+2 集成全 ok；deps gate 通过；Agent Note 树/格式校验 ok（33 notes）。
- 目视结论：真实地形/实体/HUD/面板 + 中文编年史条目（CJK 光栅可用）；UI 文案默认英文（`Lang::En`）。

## 3. 门禁（`42a2ca5`，main；2026-12-24 20:31–20:33 `E:/rust/target-merge-runner`，`-j 2`）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0**（`tmp/recovery/w6-logs/shots2-fmt.log`） |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`w6-logs/shots2-clippy.log`） |
| G3 | `cargo test -j 2 --workspace --locked --no-fail-fast` | **exit 0**：**2648 passed / 0 failed / 17 ignored**（98 suites；`w6-logs/shots2-test.log`，105 s；与 `9839f4f` 同数：纯基线 PNG + 文档） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（13 active + wb_script 保留未创建；`w6-logs/shots2-deps.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`w6-logs/shots2-unsafe.log`） |

## 4. 推送与 tag

- `workspace/scripts/push_game_github.sh`（代理 127.0.0.1:7892，token 仅环境变量）：`9839f4f..42a2ca5 HEAD -> main`，exit 0（`w6-logs/shots2-push-main.log`，已脱敏）。
- `git -C game push … --tags`：`* [new tag] impl-shots-rebaseline-v2`，exit 0（`w6-logs/shots2-push-tags.log`）。
- `ls-remote` 核对（`w6-logs/shots2-lsremote.log`）：
  - `refs/heads/main` = `42a2ca507ebecedb7400f32e97ff43d90c2f41e7` = 本地 HEAD → **MATCH**
  - `refs/tags/impl-shots-rebaseline-v2^{}` = `42a2ca507ebecedb7400f32e97ff43d90c2f41e7` → **MATCH**

## 5. 清理

- `git worktree remove --force game-worktrees/shots-rebaseline-4`（worktree 干净）；`git branch -d feat/shots-rebaseline-4`（已合，was `0a0a3d9`）。
- 作者已删 `E:\rust\target-shots-r4`；临时采集目录 `tmp/recovery/shots-r4-*` 保留（未入仓）。

## 6. 遗留（作者报告 §7，待主进程裁决）

1. **03/04 时段与文件名相反**：`display_phase` 偏移 0.30 下 tick=120 → 相位 0.80（夜晚乘色，HUD 19:12）、tick=230 → 相位 0.258（白昼乘色，HUD 06:12）；`V0_DAY_TICK=120`/`V0_NIGHT_TICK_DELTA=110` 未调整，本轮按当前渲染如实重录。需裁决对调 tick / 对调文件名 / 保留。
2. **UI 默认英文**：`v0` 脚本与 `verify_v0` 采集不带 `--lang zh`；CJK 光栅已可用（09 编年史条目为中文），若要中文可读基线需默认语言切换或脚本显式 `Lang::Zh` 后重录。
3. **引导卡片残留**：世界屏截图（03–10）叠着 `1/10`/`3/10` onboarding 卡片（`v0` 脚本未发 `OnboardingSkipAll`）。
4. **07 残留 `WORLD SAVED` toast**（真实状态，未修）。
5. `verify_v0` 的 `F.app_soak`/`G.budget` FAIL 与 `G.perf_regress` PENDING 非本任务范围（性能/报告项）。
6. 注意：合并后 `tests/screenshots/v0/*.png` 基线相对 `9839f4f` 的旧基线已更新；`verify_v0` E.capture_compare 在 main 复跑应按新基线比对（同机 exact）。

## 7. 回滚

- `git -C game revert -m 1 42a2ca5`；本地锚点 `9839f4f`。
