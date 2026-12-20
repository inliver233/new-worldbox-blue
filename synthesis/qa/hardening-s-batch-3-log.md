# hardening-s-batch-3 日志（docs 仓侧，供 steward 回填 HARDENING_BACKLOG.md）

- 任务：`hardening-s-batch-3`（承接 `hardening-s-batch-1` / `-2` 之后剩余 S 级低风险 HB 条目）
- 日期：2026-12-18
- game 分支：`chore/hardening-s-batch-3`（worktree `E:/新worldbox项目调查/game-worktrees/hardening-s-batch-3`，基线 `main@9933317` = `4f5525d` + `merge(fix): patrol d r2`）
- 报告：`game-worktrees/hardening-s-batch-3/docs/HARDENING_S_BATCH3_REPORT.md`
- 约束：只在 worktree 改 game 仓；docs 仓仅写本日志；未改 `workspace/scripts/verify_all.mjs` / `check_layering.mjs`、`game/scripts/verify.*`；零新外部依赖；未 push / 未 merge。
- game 提交：`49ac7d8`（`chore/hardening-s-batch-3`，基于 `9933317`；未 push / 未 merge；测试 75 suites / 2212 passed / 9 baseline failed / 16 ignored）

## 条目状态（供回填 HARDENING_BACKLOG.md）

| HB | 状态 | 证据 / 备注 |
|---|---|---|
| HB-014b | DONE（补完） | `crates/wb_world/src/ecol/fauna.rs`：`EcoRecoverError` 补 `Display + std::error::Error`；`ecol/tests.rs::t0_eco_recover_error_display_and_error_trait`。全仓 37 个公开 `*Error` 现 100% 有 Display+Error。 |
| HB-023 | DONE | `wb_mod`：`ReloadPolicy` 默认改为 `NewWorldOnly`（`ModManager::reload` 保持显式 `SafeFields`）；`lib.rs` 重导出 `ModsSection`；`DataPack` 增 `deps` 图 + `mods_deps()` + `mods_section_bytes()`（`prepare_overlay` 从清单 `depends` 收集）；`manager_reload.rs` 断言逐字节一致并增默认值断言；`docs/I2_WBMOD_REPORT.md` §14.1 处置表（`CODEC_VERSION` 不 bump 与段 20 64 MiB 口径留档）。 |
| HB-017 | DONE（README 部分） | 13/13 crate 新增 `crates/<crate>/README.md`（职责/依赖边界/验证/参考）。`missing_docs` + `cargo doc -D warnings` 入 CI 未做（大面补齐 + 基线 rustdoc 回归）。 |
| HB-021 | DONE | 新增 `docs/GEOMETRY_TYPES.md`（按层类型清单 + 跨层换算唯一口径 + 测试锚点）；`docs/DECISIONS.md` D-013；`wb_render/src/tiles.rs::t0_geometry_cross_layer_cell_chunk_px_conversion`。 |
| HB-028（回归） | DONE（回归修） | 基线 `9933317` 新增/回归 11 处 `#[allow]` 缺 `reason`（`wb_app` 10 + `wb_sim/src/chronicle/recorder.rs` 1）全部补齐；复扫 57/57 带 reason（0 缺失）。 |
| HB-018 | PARTIAL | `DECISIONS.md` 已有 D-001…D-012（本批补 D-013）；新增 `scripts/check_doc_refs.mjs`（扫描 docs/README 的 `docs/*.md` 引用，3 项已知待合/规划白名单；实跑 files=86 refs=312 missing=0 exit 0）。未接 CI/`verify.mjs`。 |
| HB-036/037/019/022/038 | SKIP | 大面积或需裁决/跨 crate 改名，非本批低风险 S；TODO 67 无新增（`TODO(merge)` 与 HB-004 在飞）。 |
| HB-039 | SKIP | batch-1 已 PARTIAL；76 results 证据引用未迁。 |
| HB-057/059/065/066 | SKIP | 门禁脚本 owner（禁改 verify_all/check_layering）。 |
| HB-072/074/077/080 | SKIP | docs 仓条目，本子进程只写本日志。 |
| HB-040 | SKIP | 许可证待主进程裁决。 |
| HB-060/061/079 残余 | COVERED / SKIP | HB-060 由 e-r2+batch-2 覆盖；HB-061 命名约定已在 TESTING §3.2；TESTING 头 `blake3 =1.8.9` 过期事实因 `v0-T2` 正在改同文件暂缓 1 行修正。 |

## 门禁

- `cargo fmt --all -- --check`：PASS
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`：PASS（0 warning，默认 feature 含 bevy_view）
- `cargo test --workspace --locked --offline --no-fail-fast`：**75 suites / 2212 passed / 9 failed / 16 ignored**；9 失败全为基线 `9933317` 既有回归（`patrol-d-r2` 与 V0-T1 段载荷布局 `target_tick` 偏移错位，位于 `wb_headless` sim_save 2 + sim_driver 4、`wb_sim` session_root 3；本批未触碰，main 工作树正处 session 文件 UU 合并中），72/75 suites 绿；本批新增 3 测试全过。
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --no-default-features --locked --offline`：FAIL（基线 `wb_sim/src/ai/rules.rs:2006` 私有链接 `RuleIndex::empty`，非本批）。
- `node scripts/check_doc_refs.mjs`：exit 0。
- `node workspace/scripts/check_layering.mjs --path <wt> --json --no-baseline`：P0=1（基线 LAY-DEP-03 `wb_app` 默认 bevy，脚本未同步 D44）、WARN=65、allow_attr=57 全带 reason、unsafe=0。

## 合并提示

- 与 batch-1/2、v0-10b、v0-14、tmp-review-aidsl-merge 在 `wb_app/src/{main,app_shell,raster,screens/mod,ui/font,ui/widgets}.rs` 为同文件不同 hunk（仅 `#[allow]` 属性行，冲突保留双方）；`wb_sim/src/chronicle/recorder.rs` 同理。
- `wb_mod/{lib,overlay,reload}.rs` 与 `tests/manager_reload.rs` 未见活跃分支改动。
