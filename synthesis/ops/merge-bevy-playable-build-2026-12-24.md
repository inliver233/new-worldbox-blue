# 合并报告 · `fix/bevy-playable-build`（可玩 Bevy 构建恢复：`build_playable.sh` 固定 1.100.1 / `--locked` / jobs=6 + Agent Note）

- 日期：2026-12-24（train-driver-wave6；Wave-6 合并列车）
- 分支：`fix/bevy-playable-build` @ `a63e06379e844208fecdb0f208a70aed3aa02b79`（单提交，基于 `13002b9`；与 main 差异 2 文件 +52 −1）
- 合并提交：**`9839f4f84eec6fd8b012742e6b7d8968d6a8f071`**（`--no-ff`，零冲突，父 `13002b9` + `a63e063`）
- 前一个 main：`13002b9`（`impl-soak-perf-fix-v1`）
- tag：`impl-bevy-playable-build-v1`（annotated，`ccd8bf0` → `9839f4f`）

## 1. 内容

- `scripts/build_playable.sh`（+17/–1）：导出 `RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.100.1}"`、`CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-6}"`，默认追加 `--locked`（`--unlocked` 关闭）；注释记录 2026-12-22 playtest-wave4 构建失败根因（rustc OOM / 混用 stable 工具链目录 / 未限并发）。
- `docs/agent-notes/implemented/bug-fix/2026-12-24-bevy-playable-build-oom-toolchain-pin.md`（+35）：Agent Note（D01/U03）。
- 明确不含：无 Rust 代码、无 `Cargo.toml`/`Cargo.lock` 变更、无依赖版本变化。

## 2. 合并前/作者验证参考（`tmp/recovery/BEVY-playable-build.md` / `.log`）

- 根因：2026-12-22 失败是 rustc 内存分配失败（`memory allocation of 1048576 bytes failed` / `STATUS_STACK_BUFFER_OVERRUN`）叠加用了 `rustup\toolchains\stable-...` 而非 `rust-toolchain.toml` 的 1.100.1、无并发限制；不是代码/依赖/sysroot 损坏。
- `RUSTUP_TOOLCHAIN=1.100.1 cargo build -p wb_app --release --features bevy_view --locked -j 6`（target `E:\rust\target-bevy-playable`）：exit 0，6m29s，284 crate，无 warning；产物 `wb_app.exe` 45,588,480 bytes（sha256 `eaa9831b…b49c3`）。
- Bevy 窗口截图 `--screenshot … --frames 20 --size 512`：exit 0，2.65s，Vulkan/RTX 3060，1280x720 PNG，`frames=37 fps=63.61`；交互窗口 `--size 512 --width 960 --height 540` 12s 超时仍存活（exit 124 预期）。
- `bash scripts/build_playable.sh`（已有 target）及从 `/tmp` cwd 调用：exit 0，均解析 1.100.1；Agent Note 树/格式校验 ok（33 notes）。

## 3. 门禁（`9839f4f`，main；2026-12-24 `E:/rust/target-merge-runner`，`-j 2`）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0**（`tmp/recovery/w6-logs/bevy-fmt.log`） |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`w6-logs/bevy-clippy.log`） |
| G3 | `cargo test -j 2 --workspace --locked --no-fail-fast` | **exit 0**：**2648 passed / 0 failed / 17 ignored**（98 suites；`w6-logs/bevy-test.log`，92 s；与 `13002b9` 同数：纯脚本+文档） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（13 active + wb_script 保留未创建；`w6-logs/bevy-deps.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`w6-logs/bevy-unsafe.log`） |

## 4. 推送与 tag

- `workspace/scripts/push_game_github.sh`（代理 127.0.0.1:7892，token 仅环境变量）：`13002b9..9839f4f HEAD -> main`，exit 0（`w6-logs/bevy-push-main.log`，已脱敏）。
- `git -C game push … --tags`：`* [new tag] impl-bevy-playable-build-v1`，exit 0（`w6-logs/bevy-push-tags.log`）。
- `ls-remote` 核对（`w6-logs/bevy-lsremote.log`）：
  - `refs/heads/main` = `9839f4f84eec6fd8b012742e6b7d8968d6a8f071` = 本地 HEAD → **MATCH**
  - `refs/tags/impl-bevy-playable-build-v1^{}` = `9839f4f84eec6fd8b012742e6b7d8968d6a8f071` → **MATCH**

## 5. 清理

- `git worktree remove --force game-worktrees/bevy-playable`（worktree 干净）；`git branch -d fix/bevy-playable-build`（已合，was `a63e063`）。

## 6. 遗留

- `E:\rust\target-bevy-playable`（2.1 GB 增量 target）与 `tmp/recovery/playable/wb_app_bevy.exe` 保留（作者）；`E:\rust\target-merge-runner` 保留未删。
- 未跑 `scripts/build_playable.sh` 真构建（6m29s release bevy 重编译，本轮以作者实测+脚本 diff 审阅替代；门禁 fmt/clippy/test 已覆盖脚本所在工作树）。

## 7. 回滚

- `git -C game revert -m 1 9839f4f`；本地锚点 `13002b9`。
