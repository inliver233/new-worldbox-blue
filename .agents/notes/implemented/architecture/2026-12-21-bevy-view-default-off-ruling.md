# Agent Note: wb_app 默认 features 必须为空、bevy_view 仅作可选 feature（bevy 默认关闭裁决，LAY-DEP-03 门禁不变）

Status: implemented

## Problem

- **默认 feature 与 P0 分层门禁冲突**：`game` main（`f67303a`）的 `crates/wb_app/Cargo.toml:48` 把 `bevy_view` 放进默认 features（`default = ["bevy_view"]`；根 `Cargo.toml:28-31` 注释写“默认开：可玩构建双击即主菜单（V0-P01/FHE-T01）”）。而文档仓门禁 `workspace/scripts/check_layering.mjs` 的 P0 规则 LAY-DEP-03 要求 bevy 仅作 `wb_app` 的 optional 依赖 + `bevy_view` feature 且**默认关闭**（`:205` 规则文本；`:621-625` 判定：`default` 含 `bevy`/`dep:bevy`/`bevy_view` 即报 P0“wb_app 的 default feature 启用了 bevy（必须默认关闭）”）。
- **影响面**：这条冲突是 `verify_all --fast` 当时唯一 FAIL（arch.layering）的根因，也是 `docs/V0_T1_SEG_ENCODING_REPORT.md:99`、`docs/ARCH_P0_PASSGRID_MERGE_REPORT.md:86,91,126` 记录的既有基线 P0。game 侧 `scripts/check_deps_gate.sh` 与 `scripts/verify.mjs` 用 `--no-default-features` 规避，所以 game 自检不报，但文档仓门禁保持红；子进程若按“game 自检绿”判断，会误以为门禁已回绿。
- **待裁方案分歧**：patrol-b-r3 / patrol-f-r3 / patrol-e-r3 与 A7 盘点此前推荐“方案 A：追认 `default = ["bevy_view"]`，同步修改 LAY-DEP-03、`arch.gate_config` 与文档”；2026-12-21 恢复会话主进程裁决（D49）选择相反方向：`wb_app` 的 default features 必须为空、`bevy_view` 仅作可选 feature、LAY-DEP-03 门禁保持不变。因此必须把最终裁决、理由与被否方案一并落盘，避免后续子进程按 patrol 报告或根 Cargo.toml 旧注释把 `bevy_view` 加回 default。

## Decision

自 2026-12-21 恢复会话起，下列口径生效：

1. **`wb_app` 默认 features 为空**：`crates/wb_app/Cargo.toml` 的 `[features]` 必须满足 `default = []`；`bevy_view = ["dep:bevy"]` 保留为唯一启用 Bevy 的可选 feature，`bevy` 继续作 optional 依赖。
2. **LAY-DEP-03 门禁保持不变**：`workspace/scripts/check_layering.mjs` 的 LAY-DEP-03 原文与 P0 级别不改——不在门禁中为 `wb_app` 开设 default 例外，不把该条降级为 P1/WARN，也不放宽 `bevy` 只能由 `bevy_view` 门控的语义。按 patrol-e-r3 建议，`arch.gate_config` 增补 default-feature 规则断言并同步 runbook G10（让门禁更可测，不是放宽）。
3. **可玩桌面构建统一显式启用 feature**：构建命令为 `cargo build -p wb_app --release --features bevy_view`；运行、截图、soak 等 Bevy 路径同理使用 `cargo run -p wb_app --release --features bevy_view -- ...`。V1 发布形态（Windows 离线单包，D-V1-08）与启动脚本/快捷方式在打包层带上该参数或直接分发已构建二进制，不改回默认 feature。
4. **轻量闭包保持现状**：`--no-default-features` 继续用于 workspace 级 `cargo test` / `clippy` / `doc` 与 `scripts/check_deps_gate.sh` 的门禁命令；`default = []` 后这些命令即使漏写 `--no-default-features` 也不会把 bevy/wgpu/winit 拉进 normal 闭包。
5. **需同步的落点（由修复任务 `fix/bevy-default-gate` 执行，主进程只确认）**：game 侧 `crates/wb_app/Cargo.toml` 顶部与 `[features]` 注释、根 `Cargo.toml` 的“默认开”注释、`scripts/check_deps_gate.sh:29-32` 的 D44 注记、`scripts/verify.mjs:23,41,90-101,526-528` 的默认开注释、`docs/DECISIONS.md` / `docs/README.md` 等；docs 侧 `ARCHITECTURE_LAYERING_GUIDELINES.md` §1/G1、`GAME_DEV_REQUIREMENTS.md` NFR-27、`TOOLCHAIN_DECISIONS.md`、`V0_PLAYABLE_SLICE.md` 中仍写“默认开”的表述。
6. **与其他裁决的关系**：D44 只批准 `wb_app`（L4）依赖下层 L0–L3 crates 的白名单，不涉及默认 feature；D46 的 UI/字体单一真源（`assets/ui/atlas_ui.*`、`assets/fonts/`）不变，真实资产绑定仍只在 `--features bevy_view` 的 Bevy 构建中消费，`default = []` 与 CPU 光栅路径不依赖 bevy；D49 为本裁决编号（`directives.csv` 由 state steward 回填）。

## Alternatives considered

- **方案 A：追认 `default = ["bevy_view"]`，并同步修改 LAY-DEP-03 / `arch.gate_config` / 文档（patrol r3 与 A7 推荐）** — 最强论据：与 D44 之后“可玩构建双击即主菜单（V0-P01/FHE-T01）”的预期一致，一条追认即可让 `verify_all --fast` 的 arch.layering 唯一 FAIL 回绿；game 侧 `verify.mjs` 与 `check_deps_gate.sh` 本就传 `--no-default-features`，CI 依然轻量。但 P0 门禁的本意是防止引擎依赖泄漏进默认闭包：放宽后任何忘记 `--no-default-features` 的 workspace 级 `cargo test` / `clippy` / `doc` / `cargo tree`（例如 `verify_v0` 阶段 A 的 `cargo test --workspace --locked`、开发者日常的 `cargo test -p wb_app`）都会把 bevy 0.20.1 及其 wgpu/winit 等传递依赖拉入编译，拖慢全仓测试与 clippy，且让门禁的成立依赖每个脚本“记得带旗标”。故否决：门禁不放宽，可玩构建改用显式 `--features bevy_view`。
- **保留 `default = ["bevy_view"]`，只把 LAY-DEP-03 对 `wb_app` 的 default 检查降级为 P1/WARN 或特判豁免** — 最强论据：其余分层检查仍在，冲突以最小改动消失，`verify_all` 只把该条当警告。但引擎泄漏一旦进默认闭包，危害与方案 A 相同；把 P0 降级等于改写分层契约的严重级别，会让“bevy 默认关”不再是机械可守的规则，故否决。
- **保持现状（不改 default、不改门禁），接受 arch.layering 长期 FAIL 或让 verify_all 跳过该项** — 最强论据：不花改动成本、开发照旧。但 `verify_all --fast` 的唯一 FAIL 会长期挂红，违背“门禁不能带红”的质量纪律，后续其他 P0 也会被这条噪声掩盖，故否决。

## Consequences

- **收益**：P0 分层门禁恢复并保持原语义且机械可执行（`check_layering.mjs` 不改）；workspace 默认依赖闭包不含 bevy/wgpu/winit，全仓 `cargo test` / `clippy` / `doc` 即使漏写 `--no-default-features` 也保持轻量；`verify_v0` 阶段 A（`cargo test --workspace --locked`）与 CI 口径一致；修复合入后 `verify_all --fast` 的 arch.layering 唯一 FAIL 回绿。
- **代价与已知上限**：可玩桌面构建不再“零参数 `cargo run -p wb_app` 即主菜单”，每次须显式带 `--features bevy_view`（或 `cargo build -p wb_app --release --features bevy_view` 后直接运行产物）；game 仓多处注释/脚本与 docs 侧规范仍写“默认开”，在同步修复合入前会继续误导读者与子进程；依赖 bevy_view 的测试/截图/soak 入口须显式传 feature。本笔记落盘时（game main `f67303a`）`crates/wb_app/Cargo.toml:48` 仍为 `default = ["bevy_view"]`，修复在 `fix/bevy-default-gate` 分支/worktree（`game-worktrees/fix-bevy-default`）进行中，合并前门禁仍报 P0。
- **触发重访的信号**：M9/M10 试玩或发布流程若证明显式 feature/打包脚本不可行，改为在打包或快捷方式层加参数，而不是回退 default；若 bevy 编译成本实测可忽略且全仓命令都能保证 `--no-default-features`，才可重评方案 A；若 `verify_all --fast` 被其他 P0 挡住，逐项处理，不以放宽本条兜底。

## Verification

- 门禁规则原文：`workspace/scripts/check_layering.mjs:205`（`LAY-DEP-03 optional 第三方/引擎泄漏：bevy 仅 wb_app optional + feature bevy_view（P0）`）与 `:621-625`（default 含 bevy → P0“必须默认关闭”）；本轮未修改该文件。
- 冲突快照：game `crates/wb_app/Cargo.toml:48` `default = ["bevy_view"]`（main `f67303a`）；`docs/V0_T1_SEG_ENCODING_REPORT.md:99`、`docs/ARCH_P0_PASSGRID_MERGE_REPORT.md:86,91,126` 记录为既有基线 P0；只读盘点见 `E:/新worldbox项目调查/tmp/recovery/A5-code-state.md` §5。
- 落地验收（`fix/bevy-default-gate` 合并后应满足）：`game/crates/wb_app/Cargo.toml` 为 `default = []`；`verify_all --fast` / `node workspace/scripts/check_layering.mjs` 的 LAY-DEP-03 P0=0；`cargo build -p wb_app --release --features bevy_view` 成功；`cargo tree --locked -p wb_app`（不带 `--no-default-features`）不含 bevy/wgpu/winit，`--features bevy_view` 时才出现。
- 关联笔记：[V1 范围裁决 D-V1-01…08](2026-12-21-v1-scope-rulings-d-v1-01-08.md)、[R0 跨章四表契约](2026-12-17-r0-contracts-v02-cross-chapter-registry.md)、[V0 恢复推进计划](../process/2026-12-21-v0-recovery-plan.md)、[恢复基线快照](../process/2026-12-21-recovery-baseline-snapshot.md)。
