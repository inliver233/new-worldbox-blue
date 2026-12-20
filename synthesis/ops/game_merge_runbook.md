# game 仓库合并 Runbook（merge runner 标准作业程序）

> 角色：ops 合并执行子进程（merge runner）。主进程只裁决「可以合并哪个分支」；本 runbook 规范实际 `git merge`、门禁、推送、打 tag、清理 worktree 与回滚。
> 仓库：`E:/新worldbox项目调查/game`（独立 git 仓库，分支 `main`，remote `origin` = `https://github.com/inliver233/new-worldbox-game.git`）。
> 文档仓库：`E:/新worldbox项目调查/参考项目`（本 runbook 与合并报告所在）。
> 建立：2026-12-17。依据：`synthesis/blueprint/COLLAB_WORKFLOW.md`、`workspace/state/impl_tasks.csv`、`synthesis/qa/impl-review-*.md`。

## 0. 铁律

1. **无主进程「可合并」指令不合并、不推送、不打 tag**（仅做只读盘点与报告）。
2. 所有合并动作都在 `game/` 主仓库的 `main` 上进行；worktree 只读检查，除非主进程另有指令。
3. **不碰 token**：推送只通过 `bash workspace/scripts/push_game_github.sh`（脚本自行从 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读取）；token 永不写入任何文件、日志、提交信息、`.git/config`。
4. 不改写他人分支；已推送历史不回退（回滚规则见 §8）。
5. 合并后必须重跑 §5.1 硬阻断门禁矩阵（fmt / clippy / test / heavy / deps / unsafe / verify 配置 / rustdoc / 合并后编译检查）并留记录；任何一步失败即停、不推送、按 §8 处理。
6. 合并报告落盘 `synthesis/ops/merge-<branch>-<YYYY-MM-DD>.md`，并同步更新 `synthesis/ops/game_merge_status.md`。
7. **仓库 URL 口径（2026-12-17 主进程裁决）**：`game/Cargo.toml` 的 `[workspace.package] repository` 正确值为 **`https://github.com/inliver233/new-worldbox-game.git`**（game 仓独立于 new-worldbox-blue）。若子进程/并行任务再次在主仓库工作区写入其他 `repository` 值（如 `new-worldbox-blue` 或去掉 `.git` 的变体），一律以 `new-worldbox-game.git` 为准覆盖，单独 `chore:` 提交并推送、在报告中记录；合并非本任务产生的脏文件前先暂存（stash）并记录，不混入合并提交；已废弃的 stash 及时 drop。

## 1. 触发输入（主进程 SendMessage）

一条可执行指令至少包含：分支名 `feat/<task-id>`、期望 commit hash（可为短 hash）、审校结论（通过/有条件通过 + P1 是否已修）、批准人=主进程、是否要求打里程碑 tag。

收到后先在 `workspace/state/impl_tasks.csv` 与 `synthesis/qa/impl-review-<task-id>*.md` 交叉核对分支/commit/审校状态；不一致则停下回报，不自行猜测。

## 2. 合并前检查（pre-flight，全部为只读）

在 `E:/新worldbox项目调查/game` 执行：

```bash
git rev-parse --abbrev-ref HEAD                 # 必须 main
git status --short                              # 必须为空（主仓库干净）
git rev-parse main                              # 记录 prev（合并前 main hash）
git rev-parse feat/<branch>                     # 与指令中 commit 一致
git -C ../game-worktrees/<task-id> status --short   # 必须为空（分支已提交干净；允许主进程批准的例外，如仅 results/ 未跟踪产物）
git log --oneline -5 feat/<branch>              # 确认含审校修复提交
git merge-base --is-ancestor main feat/<branch> ; echo $?   # 若 0 表示分支已含 main 最新（无需再 sync）
git log --oneline main..feat/<branch>           # 待合入提交清单
```

检查清单（任一不满足即停）：

| # | 条件 | 依据 |
|---|---|---|
| C1 | 分支 worktree 无未提交改动（`git status --short` 为空） | 任务要求 |
| C2 | 审校结论 = 通过 / 有条件通过（或复验通过） | `synthesis/qa/impl-review-<task-id>.md` 及 `-SUMMARY.md` |
| C3 | 审校 P0 = 0；P1 已修且有提交/复验记录，或已在报告/INBOX 登记为「合并后紧随补丁」并获主进程批准 | 审校报告 + 主进程指令 |
| C4 | 主进程已明确「批准合并 feat/<branch>」 | SendMessage 原文 |
| C5 | 分支最新 commit 与审校/指令所述一致（若分支在审校后又有新提交，需确认新提交即审校修复提交） | `impl_tasks.csv` / 审校报告 |
| C6 | 若分支落后 main：先做合并预演 `git merge-tree --write-tree main feat/<branch>`（只读）看冲突面；必要时按主进程意见先 `git merge main` 入分支或直接在 main 上解冲突 | COLLAB_WORKFLOW §二.4 |

## 3. 合并执行

```bash
cd "E:/新worldbox项目调查/game"
git rev-parse HEAD > /tmp/wb_merge_prev_main.txt    # 或记录到报告
git merge --no-ff feat/<branch> -m "merge(<milestone>): <摘要> (feat/<task-id>)"
```

- 提交信息沿用现有风格：`merge(I1|I2|I3|I4|I5|I6): <模块/内容> + review fixes (feat/<task-id>)`。
- 必须 `--no-ff`，保留分支拓扑便于回滚（`git revert -m 1 <merge>`）。
- 无冲突：直接进入 §5 门禁。
- 有冲突：不要 `--abort` 除非确认失败；按 §4 解决后 `git add <files> && git commit`（沿用 git 预填的 MERGE_MSG 或按上面格式写）。**解决冲突时禁止顺手改无关代码**；若冲突复杂度超出 §4 规则，`git merge --abort` 并回报主进程。

## 4. 冲突解决规则

| 文件 | 规则 |
|---|---|
| `crates/*/src/lib.rs`（模块声明与 re-export） | **保留全部模块**：main 已有的 `pub mod` / `pub use` 与分支新增的 `pub mod` / `pub use` 取并集（按字母序排列）；模块文档注释取并集（main 的文档为准，追加分支的新模块说明）。禁止删除任一侧的导出。 |
| `Cargo.toml`（根 workspace） | `workspace members` 取**并集**；`[profile.release.package.*]` 取并集（保留 `overflow-checks = true` 条目）；`[workspace.dependencies]` 两边都有的条目逐项比对版本，取 TOOLCHAIN 授予表精确版本，无法判断则停并回报。 |
| `crates/*/Cargo.toml` | 依赖取并集；版本须与授予表一致；不得引入未授予的第三方依赖。 |
| `Cargo.lock` | 不手工合并：解决其余冲突后执行 `cargo generate-lockfile`（或 `cargo check --workspace` / `cargo metadata --offline`）重建，再用 `cargo test --workspace --locked` 验证 lock 与清单一致。重建后检查 `git diff main -- Cargo.lock` 仅含预期条目变化（不得出现意外版本升级/降级）。 |
| 文档/报告（`docs/*.md`） | 两侧都新增则都保留；同段落修改取 main 版本并人工合并分支新增要点；不删内容。 |
| 同名源码文件（如 `crates/wb_world/src/elem.rs`） | 取分支超集并保留 main 新增的文档（`# Panics` 等）；无法判定则停并回报。 |
| 其他 | `git merge-tree` 预演后若冲突超出上表，`--abort` 并回报主进程，不擅自裁决。 |

## 5. 门禁（合并后、推送前）与合并门禁矩阵

> 2026-12-18 `fix/patrol-e-r2` 补齐（patrol-E r2 C1/C2/P1-R2-6）：合并后、推送前**必须**跑完 §5.1 的硬阻断矩阵，并确认 §5.2 可选/观察项状态并记录；`96a9a4a` 编译红进入 main 的反例不得重演。

固定环境变量（独立 target 目录，避免污染其他任务）：

```bash
export PATH="/e/rust/cargo/bin:$PATH"
export CARGO_HOME='E:\rust\cargo'
export RUSTUP_HOME='E:\rust\rustup'
export CARGO_TARGET_DIR='E:\rust\target-merge'
```

### 5.1 硬阻断门禁（全部 exit 0 才能推送；任一无条件回滚/修复后重跑）

| # | 门禁 | 命令（在 `game/` main 合并结果上） | CI 对应 job | 判据 |
|---:|---|---|---|---|
| G1 | 格式 | `cargo fmt --all -- --check` | `fmt` | exit 0 |
| G2 | Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `clippy` | exit 0，0 warning |
| G3 | 单元/集成/文档测试 | `cargo test --workspace --locked --no-fail-fast` | `test`（步骤 1） | exit 0；failed=0；ignored 须逐条有理由并记录计数 |
| G4 | 重活集成测试 | `cargo test -p wb_headless --test full_stack --locked -- --ignored` | `test`（步骤 2） | exit 0（t15/t16；不得省略） |
| G5 | 依赖门禁 GATE-02 | `bash scripts/check_deps_gate.sh` | `deps` | exit 0（D44：`wb_app→下层` 允许；`wb_headless→wb_app` 禁止） |
| G6 | unsafe 文本扫描 | `bash scripts/check_unsafe_scan.sh` | `deps` | exit 0 |
| G7 | verify 配置一致性 | `node scripts/verify.mjs --only deps --json` | `deps` | exit 0（`verify.config.json` ↔ `check_deps_gate.sh` ↔ `check_layering.mjs` 无漂移） |
| G8 | rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | `docs` | exit 0（0 warning） |
| G9 | 语义合并检查（C2） | 冲突解决后先 `cargo check --workspace --all-targets --locked`；涉及 `wb_api` trait/公共签名与实现两侧改动时必跑 | `clippy`/`test` 覆盖 | exit 0（`96a9a4a` 反例：host.rs 实现旧 `PowerHandler` 签名） |
| G10 | 文档仓门禁（如本轮改 docs 仓） | `node workspace/scripts/verify_all.mjs --fast --no-write --json`（参考项目仓） | 无（docs 仓） | gate PASS；`arch.gate_config` PASS（D44 三套配置一致 + D49 default-feature 规则断言：wb_app `default = []`、`bevy_view = ["dep:bevy"]`、check_layering LAY-DEP-03 default P0 规则在位；不再假绿） |

判定与回滚：

- G1–G10 任一失败：**不推送**；判断是否冲突解决/语义合并引入。若合并提交错误 → `git reset --hard <prev>`（仅本地 main，未推送时合法）或修小问题后重跑全矩阵；复杂问题保留现场并回报主进程。
- 若因本机共享负载超时，可重跑一次，不缩短门禁命令；超时不得当作通过。
- 合并报告必须列出上述每项的 exit code / 测试计数 / 耗时；并记录 **CI 最新 run 状态**（可联网查则逐 job success/failure；离线则显式写「离线未验」与本地等价复跑结论）。

### 5.2 可选 / 观察项（不阻断本次合并，但必须在报告记录状态或跳过原因）

| 项 | 命令 / CI | 语义 | 备注 |
|---|---|---|---|
| nextest | `cargo nextest run --workspace --locked --no-fail-fast` + `cargo test --workspace --doc`（CI `nextest-optional`） | 观察（`continue-on-error`） | 全绿后再转阻塞 |
| 性能回归 | `cargo test -p wb_headless --release --test perf_regression --locked -- --ignored --nocapture`（CI `perf-regression`，schedule/dispatch，`continue-on-error`） | 观察 | harness 在 `feat/i6-perf-regress` 未合入 main 时跳过；阈值来自共享开发机（噪声大），本地可设 `PERF_REGRESS_NOISE_TOLERANT=1`；**1T vs 8T 基准缺口**未闭（patrol-E r2 P1-R2-4） |
| nightly 慢测 | `cargo test -p wb_world --locked -- --ignored --nocapture`（CI `nightly-ignored`） | 夜间通报 | 2048² t22b / gen_golden 2048 / edit::bench |
| `bevy_view` 编译/截图 | `cargo check -p wb_app --features bevy_view --locked`；截图需 GPU/窗口 | 手动/后续 job | 默认 feature 关；截图门禁当前未进 CI |
| 治理 | `cargo deny/audit/machete` | 未启用 | 缺 `deny.toml`（Q-TC-18） |
| 验收基准复测 | 按 main profile 复测分支 `docs/*_REPORT.md` 所述 bench 并更新结果 | 主进程要求时 | 审校 P1 为「合并后复测基准」时在报告注明合并后待办 |

### 5.3 合并后、推送前强制顺序（C1）

1. 合并完成后（含冲突解决）立即执行 G9 `cargo check --workspace --all-targets --locked` + G1–G8。
2. 全绿 → §6 推送并核对远端 hash；任一红 → §8 回滚（`reset --hard <prev>`），不推送、不打 tag。
3. 报告回填门禁矩阵表与 CI 状态；更新 `game_merge_status.md` / `impl_tasks.csv`。

## 6. 推送与里程碑 tag（U35/D35：合并门禁通过后**必须**推送）

**强制规则（U35/D35，2026-12-17 主进程追加）**：每次合并并门禁通过后，**必须**立即用 `bash workspace/scripts/push_game_github.sh` 推送游戏仓；不允许只合并不推送。文档仓（`参考项目` → `new-worldbox-blue`）由 state-steward 负责推送，merge runner 不推文档仓。

推送（在参考项目目录或任意目录均可，脚本使用绝对路径推导）：

```bash
cd "E:/新worldbox项目调查/参考项目"
bash workspace/scripts/push_game_github.sh
```

- 脚本把 `game` 的 `HEAD` 推到 `https://github.com/inliver233/new-worldbox-game.git` 的 `main`，输出 `[push-game] <hash> -> inliver233/new-worldbox-game main`。
- token 来源：`E:/新worldbox项目调查/.secrets/gh_token.txt`（由脚本内部读取；绝不写入任何文件/日志/提交信息/`.git/config`，不得 `echo`/`cat` 到终端）。
- 若需推送 tag：`bash workspace/scripts/push_game_github.sh --tags`（或 `git -C game tag <tag> && bash workspace/scripts/push_game_github.sh --tags`）；标签必须是轻量 tag，不打到未推送的提交上。
- **推送后必须核对远端 main hash 与本地一致**（在报告记录 `remote main = <hash>`）：

```bash
GH_TOKEN="$(cat "E:/新worldbox项目调查/.secrets/gh_token.txt")"
export https_proxy="${HTTPS_PROXY:-http://127.0.0.1:7892}" http_proxy="${HTTP_PROXY:-http://127.0.0.1:7892}"
git ls-remote "https://x-access-token:${GH_TOKEN}@github.com/inliver233/new-worldbox-game.git" refs/heads/main | awk '{print $1}'
git -C "E:/新worldbox项目调查/game" rev-parse HEAD
# 两者必须相等；若不等，排查后重推，报告中如实记录
```

- 失败排查：代理 `http://127.0.0.1:7892` 是否可用、token 文件是否存在（`E:/新worldbox项目调查/.secrets/gh_token.txt`）；**不得**把 token 打印到终端或日志。

里程碑 tag 规则（game repo，单一维护者顺序推进）：

| tag | 含义 / 应包含 |
|---|---|
| `impl-i0` | I0 脚手架：workspace + `wb_core` + docs/CI/toolchain 基线（已打，在 `impl-i0` 对应提交） |
| `impl-i1` | I1 完整：`wb_api`、`wb_world`（地形热层/Chunk/活跃集/基准）、`wb_world::elem`、`wb_world::edit`、`wb_world::hash`、wb_core v0.3 对齐；即 `feat/i1-*` 全部合入后 |
| `impl-i2` | I2 完整：`wb_data`（schema/RON/校验/索引/哈希） + `wb_mod`（manifest/overlay/PatchOp/mod_data） |
| `impl-i3` | I3 完整：`wb_sim`（8 阶段调度/时间轮/命令队列/预算） + `wb_path` + `wb_sim::ai` + `wb_narrative` + `wb_net`（视主进程范围） |
| `impl-i4` | I4 完整：`wb_save`（TOC/快照/NWRP 回放） + `wb_headless`（CLI/场景/基准报告） |
| `impl-i5` | I5 完整：`wb_render`（相机/瓦片/精灵/光照）+ `wb_app` 最小可见闭环 + 截图基线 |
| `impl-i6` | I6 完整：世界生成/生态/生命/经济/政治/天气/叙事/音频/内容包 与玩法闭环 |

- tag 格式：轻量 tag 指向当次合并后的 main `HEAD`；命名严格用 `impl-iN`。
- 每次合并的检查点 tag（自 2026-12-17 起主进程指示）：`impl-<task>-v1`（如 `impl-i2-wbdata-v1`、`impl-i5-wbrender-v1`、`impl-i3-wbnarrative-v1`），指向该次合并提交，随 `--tags` 推送，并在报告中记录 `tag -> commit` 与远端 tags 核对。
- 打合并 tag 时必须在合并报告记录 `tag -> commit`，并在推送命令中带 `--tags`。
- 仅在「该里程碑全部计划分支均已合入且门禁通过」或主进程明确指示时打里程碑 `impl-iN` tag；中间合并只打 `impl-<task>-v1` 检查点 tag（主进程指示例外除外）。

## 7. 合并后清理与 worktree 保留规则

**默认清理（合并并推送成功后）：**

1. 在 `game/` 执行 `git worktree remove ../game-worktrees/<task-id>`（若报 "contains modified or untracked files" 且确认是构建产物/临时结果：先人工核对 `git -C <worktree> status --short`，只对明确无价值的未跟踪产物使用 `--force`；有源码改动则保留并回报）。
2. 删除已合并分支：`git branch -d feat/<task-id>`（仅当已合并进 main；`-d` 拒绝时不要 `-D`，回报主进程）。
3. `git worktree prune` 清理悬空项。

**保留 worktree 的例外（不自动删）：**

- `synthesis/qa/impl-review-*.md` 或主进程指令要求保留作证据/复验的 worktree。
- 分支有未提交改动（脏 worktree）：一律保留并回报（现状见 `game_merge_status.md`，例如 `i2-wbdata`、`i3-wbnet`、`i5-wbrender`、`i6-story`、`i6-timeline`、`i6-wx`、`i1-wbblake3`、`i6-baseline` 等由其他任务继续使用）。
- 全部 worktree 均为 `game` 仓库的工作区；清理只删目录与分支引用，不动 `参考项目` 侧任何文档/报告。

## 8. 回滚方法

| 场景 | 方法 |
|---|---|
| 合并/门禁失败，尚未推送（本地 main 可改写） | `git -C game reset --hard <prev>`（`prev` = 合并前 main hash，记录在报告/临时文件）；worktree 与分支不受影响，可修复后重新合并。 |
| 已推送后发现合并提交有问题，保留历史 | 在 `main` 上 `git revert -m 1 <merge-commit>`（`-m 1` 保留 main 旧线），门禁通过后推送；报告中注明 revert 原因。 |
| 已打 tag 需撤销 | 本地 `git tag -d <tag>`；远端 `git push --force-with-lease` 删除 tag 须主进程批准（不自行 force 推送）。 |
| 单分支弃用 | 不删除历史，仅 `git branch -D feat/<task-id>`（需主进程确认）并 `git worktree remove --force`，报告中登记弃用原因。 |

## 9. 合并报告与状态更新（每次合并必做）

报告路径：`synthesis/ops/merge-<branch>-<YYYY-MM-DD>.md`，至少包含：

- 指令来源（主进程批准）与时间；分支名、branch commit、合并前 main hash、合并提交 hash、合并后 main hash。
- 预检结果（C1–C6）、冲突文件与解决方式（若有）。
- 门禁矩阵结果（§5.1 G1–G10 逐项）：每项 exit code / passed-ignored-failed 计数 / 关键套件计数 / 耗时；G4 heavy（t15/t16）与 G8 rustdoc 不得省略；G9 语义合并检查；G10 文档仓 verify_all（如适用）。
- CI 最新 run 状态（在线：各 job success/failure；离线：写明「离线未验」+ 本地等价复跑结论）。
- 可选/观察项（§5.2）：perf-regression / nextest / nightly-ignored 状态或跳过原因。
- 推送结果（`[push-game] <hash> -> ... main`，含是否带 `--tags`）；**远端 main hash 核对（`git ls-remote` 结果须等于本地 merge commit）**；里程碑 tag（如打：tag 名 → commit，并注明已推送）。
- 清理动作（worktree remove / branch -d）与保留项。
- 合并后待办（如审校遗留的「合并后复测基准并更新报告」、P2 登记）。
- 回滚锚点：`prev main = <hash>`。

同时更新 `synthesis/ops/game_merge_status.md`（把该分支标为已合并、记录合并提交与日期）以及 `workspace/state/impl_tasks.csv` 对应行（追加 `merged(<merge-commit>)` 到 notes/status，若主进程未另行更新）。

## 10. 禁止事项

- 未获主进程明确「可合并」前执行 merge / push / tag。
- 私自 push 其他分支、force-push 已推送 main、删除他人 worktree 或脏 worktree。
- 在提交信息/报告/日志中写入 token 或带 token 的 URL。
- 跳过 §5.1 任一硬阻断门禁（含 G4 heavy / G8 rustdoc / G9 合并后编译检查）或把 ignored 当成 failed 掩盖、隐瞒门禁失败推送。
- 向 C 盘写大体积构建产物（CARGO_TARGET_DIR 必须指向 E 盘，合并用 `E:\rust\target-merge`）。
