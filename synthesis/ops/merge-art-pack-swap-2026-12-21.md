# 合并报告 · `feat/art-pack-swap`（Art Pack overlay：`--art-pack` / `WB_ART_PACK` + 校验器 + 夹具包）

- 日期：2026-12-21（train-driver-wave3）
- 分支：`feat/art-pack-swap` @ `2192325`（`35b25fc` overlay swap + `350bac6` validator/fixture + `2192325` note；14 文件 +2456 −87 vs app-stack 738d719）
- 合并提交：**`7564bc5`**（`--no-ff`，3 文件冲突手工并集）
- 前一个 main：`153c02d`（`impl-v0-T7-port-fix-v1`）
- tag：`impl-art-pack-swap-v1` → `7564bc5`
- 依据：`tmp/recovery/ART-PACK-swap.md`

## 1. 冲突与解

| 文件 | 解 |
|---|---|
| `crates/wb_app/src/lib.rs` | 并集：`USAGE` 加 `--art-pack <dir>`（保留 `--out`/`daynight`/`v0` 预设）；`AppConfig` 加 `art_pack: Option<String>`（保留 `soak`/`soak_dual`/`lang`）；`Default` 并集；参数解析并集（`--art-pack` 校验非空目录路径） |
| `crates/wb_app/src/main.rs` | 并集：先 `if cfg.soak.is_some() { run_soak … return; }`，再 `configure_cli_art_pack(cfg.art_pack.as_deref())`（错误退出 2） |
| `crates/wb_app/src/ui/font.rs` | 取分支：`cjk_font_dir()` 委托 `art_pack::resolve_font_dir()`；**加固**：`resolve_font_dir` 的 `ok` 判据改用 `ui::font::dir_has_cjk_font`（真实非空 CJK 字体文件，P1-3 app-three-r1 口径，`bitmap8.json` 不再单独算真） |

## 2. 门禁（7564bc5）

| # | 门禁 | 结果 |
|---|---|---|
| G1 | `cargo fmt --all -- --check` | **exit 0** |
| G2 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | **exit 0**（`tmp/recovery/train-w3-clippy-artpack.log`） |
| G3 | `cargo test --workspace --locked --no-fail-fast` | **exit 0**：**2515 passed / 0 failed / 16 ignored**（90 suites；`tmp/recovery/train-w3-test-artpack.log`；153c02d 2505 → 2515 = +10：art_pack 测试） |
| G5 | `bash scripts/check_deps_gate.sh` | **exit 0**（`train-w3-deps-artpack.log`） |
| G6 | `bash scripts/check_unsafe_scan.sh` | **exit 0**（`train-w3-unsafe-artpack.log`） |
| 附加 | `node tools/art/validate_artpack.mjs --pack tests/fixtures/artpacks/fixture-palette-swap --local` | **ARTPACK PASS** errors=0 warnings=0 artpack_hash=2c743f48499fb5db… fallback_l2=core:15/pack:2 |

wb_app：lib 145 / art_pack 6 / cjk_font 7 / input_script 15 / save_roundtrip 1 / soak_cli 4 全 passed。

## 3. 推送与 tag

- `workspace/scripts/push_game_github.sh --tags`：`153c02d..7564bc5 HEAD -> main`、`[new tag] impl-art-pack-swap-v1`，exit 0。
- `ls-remote` 核对：`refs/heads/main` = `7564bc5294e718d9606b1e03b92f4ee4b2d084d6` = tag → MATCH。

## 4. 清理

- worktree `game-worktrees/art-pack-swap` 已移除；分支 `feat/art-pack-swap` 已 `branch -D`（was `2192325`）。

## 5. 遗留（追踪）

- 包内 `fonts/` 覆盖仅当含真实 CJK 字体才生效（与 D46 一致）；若仅替换 `art/` 则字体回退默认。
- 截图金值重录仍按 app-stack 报告 §4 执行（art-pack 不改变默认包渲染）。

## 6. 回滚

- `git -C game revert -m 1 7564bc5`；本地锚点 `153c02d`。
