# 实现阶段协作流程：独立 Git 仓库、Worktree、GitHub 分支与团队级开发

> 主进程管理；实现子进程按此流程在隔离的 worktree 中工作。最后更新：2026-12-18（R2/M-13 修订：双仓地址与并发口径）。

## 一、仓库与分支隔离

| 资产 | 位置 | Git 仓库 | GitHub 分支 | 说明 |
|---|---|---|---|---|
| 调研/蓝图文档 | `E:\新worldbox项目调查\参考项目` | 独立 repo（分支 `main`） | `new-worldbox-blue` 的 `main` | 只放文档、报告、脚本、原型源码（prototype/）、状态表 |
| 游戏实现代码 | `E:\新worldbox项目调查\game` | 独立 repo（分支 `main`） | `new-worldbox-game` 的 `main` 分支（独立私有仓，与文档仓分离） | 只放实现代码、文档、测试、资产 |
| 实现 worktree | `E:\新worldbox项目调查\game-worktrees\<task-id>` | game repo 的 `feat/<task-id>` 分支 | 不直接推送；合并后由主进程推 `main`（`new-worldbox-game`） | 每个实现子进程独占一个 worktree |
| 调研 worktree（如需） | `参考项目\..\research-worktrees\<task-id>` | 参考项目 `exp/<topic>` 分支 | 合并后推 `main` | 仅主进程创建/合并 |
| 凭据 | `E:\新worldbox项目调查\.secrets\gh_token.txt` + 用户环境变量 `GH_TOKEN`（setx） | **不在任何 git 仓库内** | — | 主进程推送前 `export GH_TOKEN=$(cat .secrets/gh_token.txt)`；子进程不接触 token；永不写入提交/日志/.git/config |

- 主进程推送命令（game）：`git -C game push https://x-access-token:${GH_TOKEN}@github.com/inliver233/new-worldbox-game.git main --tags`（或 `bash workspace/scripts/push_game_github.sh`；`remote origin` 为干净 URL，不带 token）。
- 里程碑 tag：`impl-i0`, `impl-i1`, …（game repo）；文档里程碑 tag 在参考项目 repo（`milestone-research-v1`、`r1-*` 等）。

## 二、实现任务流水线（每项任务）

1. **主进程派发**：在 `workspace/state/impl_tasks.csv` 登记；`git -C game worktree add ../game-worktrees/<task-id> -b feat/<task-id>`；任务书给出：目标 crate/文件、参考契约（`CONTRACTS-R0.md` / `DECISIONS-BASELINE.md` / `PERF_BUDGET.md` / `evidence-ledger.md` / `research-*`）、验收测试与性能基准、禁止清单、只写本 worktree 的约束。
2. **实现子进程**：在 worktree 中写代码 + 测试 + `cargo fmt --check` + `cargo clippy -D warnings` + `cargo test`（+ 必要时 `cargo bench`），本地提交 `feat(<task-id>): ...`（不 push、不合并）。
3. **审校子进程（独立 reviewer）**：在 worktree 中只读审查 diff（`git diff main...HEAD`）：正确性、确定性、性能（预算/分配）、安全（`forbid(unsafe_code)`）、规范、测试覆盖；写 `synthesis/qa/impl-review-<task-id>.md`（问题清单 P0/P1/P2 + 结论 通过/需修改）。若需修改，主进程用 SendMessage 退回实现子进程。
4. **主进程合并**：审校通过后 `git -C game merge --no-ff feat/<task-id>`（若冲突由主进程指派解决子进程）→ `cargo test --workspace` 全绿 → `git -C game worktree remove ../game-worktrees/<task-id>`（已合并分支即删；未合并分支保留）→ 推送 `main` 分支（`new-worldbox-game`）+ 里程碑 tag → 更新 `impl_tasks.csv` 与 `iteration-log.md`。**worktree 卫生（E2-25）**：合并后即 remove + `branch -d`，已合并 worktree 不保留；未合并 WIP worktree 超 24h 未推进由主进程回收；审校对象锁定 commit（`impl-review-<task-id>.md` 头写 commit hash）。
5. **截图/功能验证（I5 起与原型阶段）**：
   - 离屏渲染截图：`wb_app` 提供 `--screenshot <scene> <out.png>`（使用 Bevy/wgpu 离屏纹理或 headless 渲染；无法创建 GPU 设备时回退 CPU 参考渲染并注明）；截图存入 `game/tests/screenshots/`；审校子进程对比基线（像素差异统计/目视检查要点，必要时人工）。
   - 功能/场景测试：`wb_headless --scenario <name>`（覆盖 DEMO_VALIDATION_PLAN 的 V0–V4 与关键 H/T 用例），输出 JSON 指标 + 退出码；CI/nightly 门禁。
   - 浏览器/Web 原型（若做）用 Playwright 截图。

## 三、子进程协作纪律

- 每个实现子进程只在自己 worktree（`game-worktrees/<task-id>`）内读写；可只读 `参考项目/synthesis/**`、`game` 主仓库、`repos/`（参考资料）。
- 不做 git push、不改他人分支、不改主仓库 `game/`（主进程合并时除外）、不改 `.secrets/`。
- 发现跨领域问题写入 `参考项目/synthesis/blueprint/INBOX.md`（追加）；需要裁决的决策请求写 INBOX 或回执里说明。
- 每个任务回执 ≤350 字：改动文件/测试数量/关键指标/commit hash/遗留问题。
- 审校子进程独立于实现子进程（不同 agent），只读审查并出报告。
- **并发槽位（D34，2026-12-18）**：主进程按 **37 个子进程槽位**（总进程上限 38 含主进程）调度，优先保留编码/审校/合并等关键任务，减少非必要支线；实现/审校/合并的写作用域与 worktree 隔离规则不变。若与旧文「实现期 ≤3 / 调研·融合期 20–32」（00 §6 / D03）冲突，以主进程最新指令（`workspace/state/directives.csv` D34）为准。

## 四、质量门（合并前必须全部通过）

1. `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace` 全绿；
2. 新增/改动模块单测覆盖核心分支；公开 API 有文档注释；无 `unwrap/expect` 于库代码热路径（测试除外）；无未评审 `unsafe`（默认 `#![forbid(unsafe_code)]`）；
3. 性能：热路径基准不劣化超过预算表（`PERF_BUDGET.md`）；零分配门禁（热路径内无堆分配，基准/计数断言）；
4. 确定性：涉及模拟状态的改动必须通过 L1 确定性回归（同种子同命令逐字节 StateHash 一致）；不得引入 HashMap 迭代序/未受控 RNG/墙钟时间；
5. 数字口径：性能/内存数字引用 `PERF_BUDGET.md`/`evidence-ledger.md` 并以状态戳标注；
6. 审校报告结论为“通过”（或问题已全部修复并复核）。

## 五、首批实现任务（见 `workspace/state/impl_tasks.csv`）

- I0-scaffold（worktree 直接在主仓库进行，首个提交前无并行）：workspace + `wb_core`。完成后打 tag `impl-i0` 并推 `main` 分支（`new-worldbox-game`）。
- I0-docs：`game/docs/` 规范与 schema 草案（同样先于分支建立，落盘后并入）。
- I1-*：`wb_api`、`wb_world`（地形热层注册表/Chunk/活跃集/基准）、`wb_data` 等各走 `feat/i1-*` worktree。

## 六、更新（2026-12-17）：实现代码使用独立 GitHub 仓库

- 已创建独立私有 GitHub 仓库 **`https://github.com/inliver233/new-worldbox-game.git`**（与文档仓库 `new-worldbox-blue` 完全分开）。
- 本地 `E:/新worldbox项目调查/game` 的 `origin` 指向 `new-worldbox-game`；主进程用 `workspace/scripts/push_game_github.sh`（自动从 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读取 token，不落盘到仓库）推送到 `main` 分支并推送 tag（`impl-i0` 等）。
- 文档仓库 `参考项目` 仍推送 `new-worldbox-blue` 的 `main`。
