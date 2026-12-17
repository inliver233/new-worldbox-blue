# Agent Note: R1 波次并发编排、worktree 实现工作流、独立游戏仓库与 U20/D20 清理授权

Status: implemented

## Problem

2026-12-17 晚起项目同时进入两条并行主线：① 蓝图 R1 逐章融合（28 章改写）与专题 R2 修订、审校；② 实现阶段（I0–I6 里程碑）在用户指定目录开始“慢慢一点点”落地代码。前者需要 32 槽位持续满载、按波次派发与即时吸收章节上报的冲突（M-01…M-06、R0 v0.2 修订）；后者如果让实现子进程直接改共享主仓库，会产生脏工作树、分支互相覆盖、无法机械审 diff 与无法追溯的问题。此外文档仓库与游戏实现仓库的远程、分支与推送脚本需要明确分离；同时用户 D05 明确“不要向用户问任何问题”，子进程对自建临时目录/缓存/空目录的清理也不应再逐项询问，但删除必须有清晰的受限条件以防误删。

## Decision

### 1. R1 波次并发编排

- R1 继续沿用 32 槽位滑动工作池（见 [32 并发调度笔记](2026-12-17-concurrency-scheduling.md)）：按波次填满槽位，波 1 首批章节 → 任一子进程完成并吸收后立即从队列补位下一章，并在空档插排专题 R2 修订（02/10/15/13/17/20/07/11 等）、分册、扩展调研与审校。
- 实际波次记录（2026-12-17 晚）：01/04/05/07/08/12/13/17 章完成；03/06/09/10/11 在飞；波 3 派发 14/16/20/25，余 19/21/23 等 `CONTRACTS-R0` v0.2 落盘后派发（见 `iteration-log.md`）。
- 章节冲突/上报走 `INBOX.md` → 主进程裁决（写入 `SHARED_CONTEXT.md` §9 与 `CONFLICT_ADJUDICATION.md`，契约类写入 [CONTRACTS-R0 v0.2](../architecture/2026-12-17-r0-contracts-v02-cross-chapter-registry.md)）→ 章节按 `r1-changes/CH-xx.md` 与 `CHANGES-R1.md` 追加式留痕；主进程只收摘要/回执，不把万字正文读入上下文（见 [蓝图融合工程](2026-12-17-blueprint-fusion-program.md)）。

### 2. 文档仓库与游戏实现仓库隔离

- 文档（调研/蓝图/脚本/原型源码）保留在 `E:\新worldbox项目调查\参考项目`，分支 `main`，远程 `https://github.com/inliver233/new-worldbox-blue.git`。
- 游戏实现代码使用**独立私有仓库** `E:\新worldbox项目调查\game`，远程 `https://github.com/inliver233/new-worldbox-game.git`（与文档仓库完全分开；`origin` 为干净 URL）。主进程用 `workspace/scripts/push_game_github.sh` 推送，token 仅从仓库外 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读取，永不写入仓库/日志/`.git/config`。

### 3. worktree + 分支 + 独立审校 + 主进程合并

- 每个实现任务：主进程在 `workspace/state/impl_tasks.csv` 登记，并在 `E:/新worldbox项目调查/game-worktrees/<task-id>` 用 `feat/<task-id>` 分支创建 worktree；任务书给出目标 crate/文件、参考契约（`CONTRACTS-R0.md` / `DECISIONS-BASELINE.md` / `PERF_BUDGET.md` / `evidence-ledger.md`）、验收测试与基准、禁止清单。
- 实现子进程只在自身 worktree 内读写，完成代码 + 单测 + `cargo fmt --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo test --workspace`（+ 必要基准）后本地提交 `feat(<task-id>): ...`，不 push、不合并、不改主仓库。
- 审校子进程为独立 agent，只读审查 `git diff main...HEAD`（正确性/确定性/性能/`forbid(unsafe_code)`/规范/覆盖），将问题清单 P0/P1/P2 与结论写入 `synthesis/qa/impl-review-<task-id>.md`；需修改时主进程退回实现子进程。
- 审校通过后主进程 `git -C game merge --no-ff feat/<task-id>` → 全量 `cargo test --workspace` → `git -C game worktree remove` → 推送 `main` 并打里程碑 tag（`impl-i0`、`impl-i1`…）→ 更新 `impl_tasks.csv` 与 `iteration-log.md`。首个 I0-scaffold 在首个提交前直接在主仓库完成后才启用并行分支。
- 质量门含：确定性 L1 回归（同种子同命令逐字节一致）、热路径零分配、数字口径引 `PERF_BUDGET.md`/`evidence-ledger.md` 带状态戳；I5 起与原型阶段加入 `wb_app --screenshot` 截图与 `wb_headless --scenario` 场景 JSON 指标门禁。详见 `synthesis/blueprint/COLLAB_WORKFLOW.md`。

### 4. U20/D20 清理授权（受限条件）

- 子进程对自己创建的错位目录、空目录、临时构建产物、原型中间文件、可再生成缓存**直接清理，不再询问用户**。
- 受限条件：只删本工程可再生成路径；使用相对路径或精确全路径；**禁止**把工程根、`repos/`、原始草案目录、`.git`、`.secrets/`、用户个人目录作为删除参数；拿不准就跳过并记录日志（见 `AGENTS.md` §1）。
- 涉及 C 盘的清理不做自动删除，先出计划/干跑报告（`synthesis/ops/c-drive-cleanup-plan.md`、`c-drive-cleanup-dryrun.md`）由主进程确认；同样不向用户提问。

## Alternatives considered

- **把实现代码放在参考项目的 `game` 分支或子目录，不做独立仓库** — 最强论据是单仓库配置简单、文档与实现同 commit 便于对照、无需维护第二套推送脚本和 token 读取。但实现代码历史、体积、推送节奏与文档不同，混在一个仓库会让 `git` 冲突面与权限边界扩大，且分支历史分叉后合并困难；用户已在 CLAUDE.md §9 明确要求独立仓库 `new-worldbox-game`，故拆分为两仓库。
- **实现子进程直接在 `game` 主仓库 `main` 上开发，不建 worktree、不设独立审校** — 最强论据是少掉分支创建/合并/清理与一轮审校等待，交付更快。但并发子进程会互相踩脏工作树、无法机械 diff 审查、确定性/性能/安全门禁无人把关，缺陷定位只能靠事后追查；故采用每任务 worktree + 独立审校子进程 + 主进程合并。
- **继续对空目录/临时产物逐项向用户确认清理（不授权自动删除）** — 最强论据是零误删风险、最保守。但用户 D05 明确“不要向用户问任何问题”，且调研/原型阶段积累大量可再生成中间产物会阻塞子进程推进；故授权直接清理，同时用“可再生成、精确路径、禁区清单（根/`repos/`/草案/`.git`/`.secrets/`/个人目录）、拿不准跳过并记日志、C 盘走干跑计划”约束风险。
- **让子进程自行推送/合并分支** — 最强论据是减少主进程串行瓶颈。但多子进程并发写 `.git` 会冲突，token 也绝不应分发到子进程；故所有 commit 之外的合并、推送、打 tag 由主进程独占执行。

## Consequences

- **收益**：R1 多章与实现任务可并行推进而不互相污染；文档与实现仓库隔离避免了历史/远程混用；独立审校把确定性、零分配、`forbid(unsafe_code)` 等质量门变成合并前硬检查；U20/D20 授权让子进程清理自建产物不再阻塞主进程与用户。
- **代价与已知上限**：worktree + 独立审校 + 合并 + 全量测试增加一轮往返与主进程管理成本；两仓库需维护两套推送脚本与 token 读取路径；删除授权存在误删风险，只能靠禁区清单与“拿不准跳过并记录日志”兜底，需要主进程定期审阅 `synthesis/ops/` 清理报告；R1 章节等待 R0 v0.2 会短暂空出槽位，由主题修订/分册/扩展任务补位。
- **触发重访的信号**：审校成为整体瓶颈或 worktree 占用磁盘过多；两仓库同步成本明显上升；出现任何误删/越界删除事故需收紧授权；平台或用户对推送流程提出新约束。

## Verification

- `AGENTS.md` §1（读写边界与 U20/D20 清理删除）、`CLAUDE.md` §七–§九（实现阶段、worktree 协作、独立 GitHub 仓库）。
- `synthesis/blueprint/COLLAB_WORKFLOW.md`（仓库/分支/worktree/审校/合并在内全流程）；`synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md` 与 `workspace/state/impl_tasks.csv`（里程碑与任务登记）；`workspace/scripts/push_game_github.sh`（从 `.secrets/gh_token.txt` 读取 token）。
- `synthesis/blueprint/iteration-log.md` 记录 2026-12-17 晚 R1 波次进度与 M-01…M-06 裁决；[GitHub 备份策略](2026-12-17-github-backup-policy.md) 已同步独立游戏仓库事实。
- 关联笔记：[R0 四表契约](../architecture/2026-12-17-r0-contracts-v02-cross-chapter-registry.md)、[IDEAS LAB 裁决](../architecture/2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)、[R1 主进程裁决 M-01…M-06](../architecture/2026-12-17-r1-master-rulings-content-biome-art-script.md)；`npm run verify-notes` 全绿。
