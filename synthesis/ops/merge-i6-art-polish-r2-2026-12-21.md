# 合并报告 · `feat/i6-art-polish-r2`（I6 美术资产打磨 R2）

- 日期：2026-12-21（train-driver-wave2）
- 分支：`feat/i6-art-polish-r2` @ `099a732`（基于 `9933317`；1 提交 / 30 文件 +9384/−6097，零 Rust/Cargo 改动）
- 合并提交：**`c36aebb`**（`--no-ff`，零冲突）
- 前一个 main：`81a9918`（`impl-ci-workflow-v1`）
- tag：`impl-i6-art-polish-r2-v1` → `c36aebb`
- 审校依据：`synthesis/qa/impl-review-i6-art-polish-r2-SUMMARY.md`（**8.4/10，P0×0 / P1×2 / P2×7，有条件通过 — 可合并**；独立复验 `validate_assets.mjs` PASS、`gen_assets.mjs` 0 DIFF、`wb_render` 188 + `real_assets` 5/5、`wb_app` 74+1 全绿；D46 合规、零回归）。

## 1. 内容

- `assets/art/**`（剪影 131/131 唯一、24 原型倒地尸体、水体 ramp、角块缝、16px LOD、CVD/角色编码）、`tools/art/**`（`lib/corpses.mjs`、`lib/roles.mjs`、`validate_assets.mjs` 等）、`docs/I6_ART_POLISH_R2_REPORT.md`。
- 合并顺序依据审校：先合 art-polish → 后续 app 栈（v0-app-stack 重录截图）建立在 R2 资产上。
- 审校 P1（不阻塞合入，随合并记录为跟进项）：P1-1 色盲对比门 `best = Math.max` 只取最佳单像素主体色（deutan 37/180 图标 <50% 主体像素达 3:1，与 main A1x 20/37/38 同水平，报告/README「全部 ≥3:1」口径夸大）；P1-2 剪影门 `SIL-DUP` 仅判完全相等（`dragon↔ice_dragon`、`dwarf↔dwarf_iron` 1px 差，报告 §2.2「10 条龙只靠剪影可区分」不成立）。均登记为 V1 美术迭代债务（`docs/I6_ART_POLISH_R2_REPORT.md` 已在分支；本次不就地改报告，避免与后续 app 栈/artqa 复审交叠）。

## 2. 门禁（c36aebb）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0** |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2308 passed / 0 failed / 15 ignored**（80 suites；日志 `tmp/recovery/train-w2-test-art.log`） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0** |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0** |
| 资产 | `node tools/art/validate_assets.mjs` | **13 组全 PASS（err 0 / warn 0）**，含 R2 组 |

## 3. 推送与 tag

- `bash workspace/scripts/push_game_github.sh --tags`：`81a9918..c36aebb HEAD -> main`、`[new tag] impl-i6-art-polish-r2-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `c36aebb14de462c616a1a63ffdb509215eebc610` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/i6-art-polish-r2` 已移除；分支 `feat/i6-art-polish-r2` 已 `branch -d`（was `099a732`）。

## 5. 回滚

- `git -C game revert -m 1 c36aebb`；本地锚点 `81a9918`。
