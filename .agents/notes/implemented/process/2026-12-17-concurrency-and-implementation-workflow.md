# Agent Note: R1/R2 并发编排、资源配比（D23–D28）、worktree 实现审校合并政策、独立游戏仓库与清理授权

Status: implemented

## Problem

2026-12-17 晚起项目同时进入两条并行主线：① 蓝图 R1 逐章融合（28 章改写）与专题 R2 修订、审校；② 实现阶段（I0–I6 里程碑）在用户指定目录开始“慢慢一点点”落地代码。前者需要 32 槽位持续满载、按波次派发与即时吸收章节上报的冲突（M-01…M-06、R0 v0.2 修订）；后者如果让实现子进程直接改共享主仓库，会产生脏工作树、分支互相覆盖、无法机械审 diff 与无法追溯的问题。此外文档仓库与游戏实现仓库的远程、分支与推送脚本需要明确分离；同时用户 D05 明确“不要向用户问任何问题”，子进程对自建临时目录/缓存/空目录的清理也不应再逐项询问，但删除必须有清晰的受限条件以防误删。

2026-12-18 用户连续追加 U23–U28（D23–D28）：资源分配向代码实现倾斜、质量红线不得因配比降低、按阶段动态配比（前期开发约 5:3 示例而非写死）、观感靠大图 + 丝滑缩放而非限制单体占屏（M-10）、多尺度世界与连续放大愿景（M-11）、以及把 IDEAS LAB 定为常设支线；同时 worktree 流程从“政策文本”进入多轮真实执行（I0/I1/I3 合并、审校有条件通过 → owner 修复 → 复核 → 合并 → 推送 → tag），需要把实际命令、实例与 D23–D28 规则一并落盘，避免只存在于会话上下文里。

## Decision

### 1. R1 波次并发编排

- R1 继续沿用 32 槽位滑动工作池（见 [32 并发调度笔记](2026-12-17-concurrency-scheduling.md)）：按波次填满槽位，波 1 首批章节 → 任一子进程完成并吸收后立即从队列补位下一章，并在空档插排专题 R2 修订（02/10/15/13/17/20/07/11 等）、分册、扩展调研与审校。
- 实际波次记录（2026-12-17 晚）：01/04/05/07/08/12/13/17 章完成；03/06/09/10/11 在飞；波 3 派发 14/16/20/25，余 19/21/23 等 `CONTRACTS-R0` v0.2 落盘后派发（见 `iteration-log.md`）。
- 章节冲突/上报走 `INBOX.md` → 主进程裁决（写入 `SHARED_CONTEXT.md` §9 与 `CONFLICT_ADJUDICATION.md`，契约类写入 [CONTRACTS-R0 v0.2](../architecture/2026-12-17-r0-contracts-v02-cross-chapter-registry.md)）→ 章节按 `r1-changes/CH-xx.md` 与 `CHANGES-R1.md` 追加式留痕；主进程只收摘要/回执，不把万字正文读入上下文（见 [蓝图融合工程](2026-12-17-blueprint-fusion-program.md)）。

### 2. 文档仓库与游戏实现仓库隔离

- 文档（调研/蓝图/脚本/原型源码）保留在 `E:\新worldbox项目调查\参考项目`，分支 `main`，远程 `https://github.com/inliver233/new-worldbox-blue.git`。
- 游戏实现代码使用**独立私有仓库** `E:\新worldbox项目调查\game`，远程 `https://github.com/inliver233/new-worldbox-game.git`（与文档仓库完全分开；`origin` 为干净 URL）。主进程用 `workspace/scripts/push_game_github.sh` 推送，token 仅从仓库外 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读取，永不写入仓库/日志/`.git/config`。

### 3. worktree 分支 + 文件所有权 + 独立审校 + 主进程门禁合并（2026-12-18 细化）

- **分支与 worktree 命名**：任务登记在 `workspace/state/impl_tasks.csv`；主进程以 `git -C game worktree add ../game-worktrees/<task-id> -b feat/<task-id>` 创建 worktree（`E:/新worldbox项目调查/game-worktrees/<task-id>`）。功能分支 `feat/i<里程碑>-<模块>`（本轮：`feat/i1-wbapi`、`feat/i1-wbworld`、`feat/i1-wbelem`、`feat/i2-wbdata`、`feat/i3-wbsim`、`feat/i3-wbpath`、`feat/i4-wbsave`），修复分支 `fix/<task-id>`（本轮 `fix/i0-contract`）；首个 I0-scaffold 在首个提交前直接在主仓库完成（`393da1a`）后才启用并行 worktree。堆叠分支以已审/在飞的基线提交为起点（`feat/i1-wbelem` 与 `feat/i4-wbsave` 基于 `feat/i1-wbworld` 9f9c76d），合并顺序必须先生成基线；不合并编号（不改 `impl-i*` tag 与 worktree 分支名）。
- **文件所有权切分**：任务书列明目标 crate/文件与禁止清单；任务按 crate 与文档路径切分，尽量做到无重叠（实例：i1-wbworld 只改 `crates/wb_world/**` 与 `docs/I1_WBWORLD_REPORT.md`，审校确认与 `fix/i0-contract`、`feat/i1-wbapi`、`feat/i2-wbdata`、`feat/i3-wbsim` 无文件路径重叠）。跨任务共享的契约代码（`wb_core` 的 SystemId/derive_seed/ID）只归一个任务（`i1-wbapi`），其余任务不得顺手修改；发现路径重叠或契约漂移时由主进程裁定归属，必要时 rebase 或派冲突解决子进程。实现子进程只写自身 worktree 的代码/测试/基准/报告；不写 `workspace/state/**` 与 `.claude/**`（M-08-8：状态仅主进程改）、不写 `synthesis/qa/**`（审校报告由审校子进程写）；跨领域问题写 `synthesis/blueprint/INBOX.md`。
- **独立审校子进程（只读）**：审校 agent 独立于实现子进程，只读审查 `git diff main...HEAD`（及报告、测试/基准输出），**不改 worktree 代码**；维度：正确性、确定性 L1、性能/分配、`forbid(unsafe_code)`、规范（fmt/clippy/文档注释/热路径无 unwrap）、测试覆盖、与 `CONTRACTS-R0.md`/`DECISIONS-BASELINE.md`/`PERF_BUDGET.md` 对齐；输出 `synthesis/qa/impl-review-<task-id>.md` + `-SUMMARY.md`（P0/P1/P2 清单、结论 通过/有条件通过/需修改、可合并性判断）。审校若发现任务书与契约冲突，以契约（R0/PB）为准并记录（实例：i1-wbworld 任务书写 64×64 块，R0 `C-01/K-01` 与 PB §3.1 冻结 32×32，审校判定 32×32 正确并写入报告 §8）。
- **主进程合并顺序**：审校通过（或条件通过且 P0/P1 已由 owner 修复并复核）后，主进程按依赖顺序逐个合并：`fix/i0-contract` → `feat/i1-wbapi` → `feat/i1-wbworld` → 其堆叠分支（`feat/i1-wbelem`、`feat/i4-wbsave`…）→ 后续 I2/I3 分支。每步 `git -C game merge --no-ff <branch>` → 重跑全量门禁 → 合并后 `git -C game worktree remove ../game-worktrees/<task-id>` → 推送 `game` 的 `main` → 更新 `impl_tasks.csv` 与 `iteration-log.md`。里程碑全部任务合并通过后由主进程打 tag `impl-i0`/`impl-i1`…（tag 只在主进程打，不随单任务分支移动）。合并冲突由主进程指派解决子进程处理并复核，实现/审校子进程不自行合并。
- **合并门禁（每任务与每次合并后必须全部通过）**：`cargo fmt --check`；`cargo clippy --workspace --all-targets -- -D warnings`；`cargo test --workspace --locked`（全绿，含 doctest）；`cargo bench`（3 次可复现，不劣化 `PERF_BUDGET.md`/预算表，结果入任务报告）；`#![forbid(unsafe_code)]`；确定性 L1 回归（同种子同命令哈希一致：`StateHash` 每 tick/阶段、`world_hash` 按 `HashCadence` 低频口径，见 [M-07/M-08 裁决](../architecture/2026-12-18-r1-r2-rulings-content-hash-mod.md)）；热路径零分配门禁；公开 API 文档注释、库代码热路径无 unwrap/expect；数字口径引 `PERF_BUDGET.md`/`evidence-ledger.md` 带状态戳；CI 须 `--locked` 并锁定工具链 1.100.1（I0 审校 P1 修正）；I5 起与原型阶段加 `wb_app --screenshot` 截图与 `wb_headless --scenario` 场景 JSON 指标门禁。
- **失败 / 条件通过处理**：结论三档——“通过”直接进入合并序列；“有条件通过”必须由实现 owner 在原分支（或新 `fix/*` 分支）修复全部 P0/P1、重跑门禁并经审校复核后才合并，P2 可登记为后续任务但须在报告留清单；“需修改/拒绝”退回 owner。本轮实例：I0（`393da1a`）审校有条件通过（P0×3/P1×8/P2×8：`SystemId`/`derive_seed`/`ID`/`OrderKey` 与 R0 不符、CI 缺 `--locked` 等）→ 先派发 `fix/i0-contract`（`430f991`，119 tests）闭合后再启 `feat/i1-wbapi` 与 `feat/i1-wbworld`；`i1-wbworld`（`9f9c76d`）审校有条件通过、总评 8.8/10（P0×0/P1×2/P2×10；P1 为 `set_water(...,0)` 未清/拒既有 `flags.FRESH`、缺属性/随机种子测试）→ 退回 owner 在 `feat/i1-wbworld` 修复后复核、再按顺序合并；`fix/i0-contract` 登记为 `done_pending_review(430f991)`，同样须审校通过后才参与合并。
- **D22 双仓推送**：文档仓库 `参考项目` → `new-worldbox-blue` 的 `main`（`workspace/scripts/push_github.sh`，读环境变量 `GH_TOKEN`）；游戏仓库 `game` → `new-worldbox-game` 的 `main`（`workspace/scripts/push_game_github.sh`，token 从仓库外 `.secrets/gh_token.txt` 读取，`export GH_TOKEN=$(cat ...)` 后传入），与文档仓库完全分开；每波次/里程碑提交推送并打 tag（docs：`milestone-research-v1`、`r1-*`；game：`impl-i0`、`impl-i1`…）；按 D22，worktree 功能分支可由主进程推远端备份（`feat/*`/`fix/*` 同名分支），但合并/审校/CI/tag/清理仍归主进程独占。子进程严禁 push/合并/打 tag/接触 token/改 `.git/config`。注：`COLLAB_WORKFLOW.md` §一旧表仍写 game 推 `new-worldbox-blue` 的 `game` 分支（2026-12-17 早口径），与 CLAUDE.md §九、AGENTS.md U22/D22 及该文 §六冲突，以独立仓库 `new-worldbox-game` 为准。
- 质量门与确定性/性能口径详见 `synthesis/blueprint/COLLAB_WORKFLOW.md`、`CONTRACTS-R0.md` `C-04` 与 `PERF_BUDGET.md`；每个任务回执 ≤350 字（改动文件/测试数/关键指标/commit hash/遗留问题）。

#### 3.1 实际实例与命令要点（截至 2026-12-18 快照）

- **命令序列（主进程独占）**：
  - 建 worktree：`git -C game worktree add ../game-worktrees/<task-id> -b feat/<task-id> [<base-ref>]`（堆叠分支从已审/在飞基线提交起，如 `feat/i1-wbelem`、`feat/i4-wbsave` 基于 `feat/i1-wbworld`；修复分支 `fix/<task-id>`）。
  - 审校只读：审校子进程读 `git diff main...HEAD` 与报告/测试输出，写 `synthesis/qa/impl-review-<task-id>.md` + `-SUMMARY.md`（三档结论 + P0/P1/P2 + 可合并性），不改 worktree。
  - 条件通过回路：审校“有条件通过” → 主进程退回 owner 在原分支修复全部 P0/P1 → 复跑门禁 → 审校复核 → 才进入合并序列。
  - 合并与门禁：`git -C game merge --no-ff <branch>` → `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --locked`、`cargo bench` → `git -C game worktree remove ../game-worktrees/<task-id>` → 推送 `bash workspace/scripts/push_game_github.sh`（脚本自动从仓库外 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读 token，不落盘到仓库；文档仓用 `workspace/scripts/push_github.sh`，读环境变量 `GH_TOKEN`）→ 里程碑 tag（`impl-i0`、`impl-i1`…，只在主进程打）→ 更新 `workspace/state/impl_tasks.csv` 与 `iteration-log.md`。
- **已合并实例（`game` `main` first-parent 快照：`b210788`）**：
  - `393da1a` I0 脚手架（`wb_core`）；审校有条件通过（P0×3/P1×8/P2×8）→ `fix/i0-contract` 修复 `430f991` → 后续 `96c0a52`（SlotMap 压缩代数下界等）→ 合并 `9d94a75`。
  - `feat/i1-wbapi`（`7550a77`/`cefa38b` 对齐 R0 v0.3）→ 合并 `f3ab113`；`feat/i1-wbworld`（`9f9c76d`/`d795002`）→ 合并 `a07f3d9`。
  - `feat/i3-wbsim`（`284505e`；审校有条件通过 8.4/10，P1×2：`INTEGRATE` `enabled=true` 与 `pop_due` 取消过滤范围）→ 修复 `5988ad2`（71 tests）→ 合并 `7fe50bf`。
  - `fix/toolchain-docs`（`1b555aa`，TOOLCHAIN_DECISIONS D-01..D-18，220 tests；审校通过、可快进）→ 合并 `b210788`。
  - 标签：`impl-i0` 已打；`main` 在 `b210788`。
- **审校有条件通过、在修/待合并（同快照）**：`i1-wbelem` 7.8/10（P1×3，`feat/i1-wbelem` 在 `fe5f589` 附近修复中）；`i2-wbdata` 8.0/10（P1×5，修复中）；`i3-wbpath` 7.6/10（P1×5，修复中）；`i4-wbsave` 8.3/10（P1×3：RLE `pos+len` 溢出、`decode_18a` 宽高无上限、缺 `HashCadence`，修复中）；`i4-wbheadless`（`4f05154`，62 tests）与 `i6-worldgen`（`eda7992`，36 new tests）为 `done_pending_review`；`i1-wbedit`/`i1-wbhash`/`i2-wbmod`/`i3-wbai`/`i3-wbnet`/`i3-wbnarrative`/`i4-*`/`i5-wbrender`/`i6-*` 等已在 `game-worktrees/` 建树推进。`git -C game worktree list` 共 27 个 worktree；已合并的 `fix-i0-contract`、`fix-toolchain`、`i1-wbapi`、`i1-wbworld`、`i3-wbsim` worktree 仍在列，清理步骤待主进程补执行（已知遗留）。

### 4. U20/D20 清理授权（受限条件）

- 子进程对自己创建的错位目录、空目录、临时构建产物、原型中间文件、可再生成缓存**直接清理，不再询问用户**。
- 受限条件：只删本工程可再生成路径；使用相对路径或精确全路径；**禁止**把工程根、`repos/`、原始草案目录、`.git`、`.secrets/`、用户个人目录作为删除参数；拿不准就跳过并记录日志（见 `AGENTS.md` §1）。
- 涉及 C 盘的清理不做自动删除，先出计划/干跑报告（`synthesis/ops/c-drive-cleanup-plan.md`、`c-drive-cleanup-dryrun.md`）由主进程确认；同样不向用户提问。C 盘清理执行（移 E 隔离区回收 20.65 GB、manifest 归因 15.25 GB）与指令记录三处同步纪律详见 [清理删除与指令同步纪律笔记](2026-12-18-cleanup-deletion-and-version-discipline.md)。

### 5. D23–D28 资源配比、质量红线、观感/多尺度方向与常设 IDEAS LAB 支线（2026-12-18）

- **D23 资源向代码实现倾斜（U23）**：32 槽位优先供给 `game` 仓库编码/测试/基准/审校/合并（I1–I6 并行 worktree）；文档只保留 R1 收口（00/26/27）、R2 必改、必要审校与台账；不向用户提问，清理/删除按 D20 自行安全解决；保质保量并平衡效率。
- **D25 按阶段动态配比（U25，示例不写死）**：前期开发阶段 代码实现 : 文档/审核/调查/review/讨论 ≈ **5 : 3**（其余留给协调/等待）；质量相关的独立审校/回归/基准/反例测试不能少；随阶段推进逐步降低编码新增占比、提高调查/分析/Review/Bug 修复/打磨占比；主进程每轮补位按当前阶段灵活调配。
- **D26 质量红线（U26）**：任何配比/分工调整都不得降低质量要求；高效 = 高质量 + 高资源利用率 + 好统筹规划分配；美术、性能、生态、逻辑、代码、架构、可扩展性、游戏性各维不可缺少，每维都要有实现/原型/验收 + 独立审校闭环，配比只改比重不取消任何一维。
- **D24 观感与缩放（U24 → M-10）**：不以限制单体占屏面积换观感；靠足够大的地图（1024² 默认 / 2048² 正式 / 评估 4096²）+ 丝滑缩放（连续缩放、锚点保持、像素完美切换规则、近景↔全图覆盖）+ 内容密度；详见 [M-09…M-11 与 IDEAS LAB 第二轮笔记](../architecture/2026-12-18-m09-m11-rulings-and-ideas-lab-round2.md)。
- **D27 多尺度世界愿景（U27 → M-11）**：地图足够大且可不断连续放大（像素动画/地形 → 小地图 → 大地图 → 区域/大陆/星球/宇宙，类 No Man's Sky 尺度思维）；无损丝滑放大、多尺度 LOD/流式、不可见点用宏观积分/事件预约/确定性程序化记账计算；是**可被流程裁决/驳回的思想提案**，不推翻 R0 冻结档（见同一笔记）。
- **D28 常设 IDEAS LAB 支线（U28）**：专用子进程做奇思妙想 + 复杂调查探索 → 正反辩论 → 裁决（采纳/部分/延后/驳回）→ 原型/实验 → 回填；沿用 I-01…I-03 流程模板；与主线并行、可被驳回、不阻塞，且按 U21/U23/U25 不让槽位空闲（见同一笔记）。
- **D29 槽位纪律（U29，同日追加）**：32 槽位常态用满、最多留 2–3 个备用；任务完成 → 读回执/确认结果 → 吸收状态 → 立即补位新任务，不等待拖延。

## Alternatives considered

- **把实现代码放在参考项目的 `game` 分支或子目录，不做独立仓库** — 最强论据是单仓库配置简单、文档与实现同 commit 便于对照、无需维护第二套推送脚本和 token 读取。但实现代码历史、体积、推送节奏与文档不同，混在一个仓库会让 `git` 冲突面与权限边界扩大，且分支历史分叉后合并困难；用户已在 CLAUDE.md §9 明确要求独立仓库 `new-worldbox-game`，故拆分为两仓库。
- **实现子进程直接在 `game` 主仓库 `main` 上开发，不建 worktree、不设独立审校** — 最强论据是少掉分支创建/合并/清理与一轮审校等待，交付更快。但并发子进程会互相踩脏工作树、无法机械 diff 审查、确定性/性能/安全门禁无人把关，缺陷定位只能靠事后追查；故采用每任务 worktree + 独立审校子进程 + 主进程合并。
- **继续对空目录/临时产物逐项向用户确认清理（不授权自动删除）** — 最强论据是零误删风险、最保守。但用户 D05 明确“不要向用户问任何问题”，且调研/原型阶段积累大量可再生成中间产物会阻塞子进程推进；故授权直接清理，同时用“可再生成、精确路径、禁区清单（根/`repos/`/草案/`.git`/`.secrets/`/个人目录）、拿不准跳过并记日志、C 盘走干跑计划”约束风险。
- **让子进程自行推送/合并分支** — 最强论据是减少主进程串行瓶颈。但多子进程并发写 `.git` 会冲突，token 也绝不应分发到子进程；故所有 commit 之外的合并、推送、打 tag 由主进程独占执行。
- **保持调查/文档为主的槽位配比，或把 5:3 写死为固定配额** — 最强论据是文档/蓝图是最终交付主线且固定配额易审计。但用户 U23/U25 明确要求前期适当加大代码实现、按阶段灵活调整，写死配额会在不同阶段违背意图；故采用向代码实现倾斜 + 按阶段动态调配（D23/D25），并用质量红线（D26）保证独立审校/回归/基准不缩水。
- **把观感口径收窄为限制单体占屏，或把 M-11 直接作为硬性需求进主线** — 最强论据是画面整齐、技术路线清晰。但用户 U24 否定占屏限制、U27 补充声明 M-11 只是思想可被流程驳回；故改用大图 + 丝滑缩放 + 内容密度（M-10），M-11 作为方向性提案交扩展调研与流程裁决，不推翻 R0 冻结的 1024²/2048² 档。

## Consequences

- **收益**：R1 多章与实现任务可并行推进而不互相污染；文档与实现仓库隔离避免了历史/远程混用；独立审校把确定性、零分配、`forbid(unsafe_code)` 等质量门变成合并前硬检查；U20/D20 授权让子进程清理自建产物不再阻塞主进程与用户；D23–D28 明确了资源向代码倾斜、按阶段动态配比与质量红线，并把观感/多尺度方向与常设 IDEAS LAB 固化为可追踪条目；worktree → 审校 → 修复 → 合并 → 推送 → tag 已跑通多轮实际实例（5 个分支合入 `game` `main`，`impl-i0` tag 已打）。
- **代价与已知上限**：worktree + 独立审校 + 合并 + 全量测试增加一轮往返与主进程管理成本；两仓库需维护两套推送脚本与 token 读取路径；删除授权存在误删风险，只能靠禁区清单与“拿不准跳过并记录日志”兜底，需要主进程定期审阅 `synthesis/ops/` 清理报告；R1 章节等待 R0 v0.2 会短暂空出槽位，由主题修订/分册/扩展任务补位；审校多份“有条件通过”（7.6–8.4/10）意味着修复—复核回路成为关键路径，且已合并 worktree 仍留在 `git worktree list`（清理待补）；5:3 仅为示例比例，实际执行依赖主进程每轮按阶段调配。
- **触发重访的信号**：审校成为整体瓶颈或 worktree 占用磁盘过多；两仓库同步成本明显上升；出现任何误删/越界删除事故需收紧授权；平台或用户对推送流程提出新约束；阶段切换（实现趋稳）后未按 D25 调低编码占比或质量维度被配比挤压。

## Verification

- `AGENTS.md` §1（读写边界与 U20/D20 清理删除、U22/D22 双仓推送与 worktree 分支可推远端、U23–U26/D23–D26 资源倾斜/配比/质量红线）、`CLAUDE.md` §二（D20–D29）与 §七–§九（实现阶段、worktree 协作、独立 GitHub 仓库）；`workspace/state/directives.csv` D20–D29；`用户全部指令记录.md` U20–U29（已知缺口：`AGENTS.md` §1 当前同步到 U26/D26，U27–U29/D27–D29 待主进程补齐）。
- `synthesis/blueprint/COLLAB_WORKFLOW.md`（仓库/分支/worktree/审校/合并全流程；注意 §一旧表与 §六关于 game 推送口径的旧文字以独立仓库 `new-worldbox-game` 为准）；`synthesis/blueprint/IMPLEMENTATION_PHASE_PLAN.md` 与 `workspace/state/impl_tasks.csv`（里程碑与任务登记）；`workspace/scripts/push_game_github.sh`（从仓库外 `.secrets/gh_token.txt` 读取 token，不落盘）与 `workspace/scripts/push_github.sh`。
- `game` 仓库实测证据：`git -C game log --oneline --first-parent main`（`393da1a`→`f3ab113`→`a07f3d9`→`9d94a75`→`7fe50bf`→`b210788`）、`git -C game tag`（`impl-i0`）、`git -C game worktree list`（27 个 worktree）；审校报告 `synthesis/qa/impl-review-{i0,i1-wbapi,i1-wbworld,i1-wbelem,i2-wbdata,i3-wbsim,i3-wbpath,i4-wbsave,fix-toolchain,fix-i0-contract}.md` 及 `-SUMMARY.md`（i3-wbsim 8.4/10 P1×2 修复 `5988ad2` 后合并；fix-toolchain 通过 220 tests；i1-wbapi 8.8/10；i1-wbworld 8.8/10；i1-wbelem 7.8/10；i2-wbdata 8.0/10；i3-wbpath 7.6/10；i4-wbsave 8.3/10；i4-wbheadless/i6-worldgen 尚无审校报告，为 `done_pending_review`）。
- 裁决与指示依据：[M-09…M-11 与 IDEAS LAB 第二轮笔记](../architecture/2026-12-18-m09-m11-rulings-and-ideas-lab-round2.md)、[清理删除与指令同步纪律笔记](2026-12-18-cleanup-deletion-and-version-discipline.md)、`synthesis/blueprint/SHARED_CONTEXT.md` §12–§14；`synthesis/blueprint/iteration-log.md` 记录 2026-12-17 晚 R1 波次与 M-01…M-06；文档仓 `git log` 21de173、aa1c6ad、6522e95、94bd921。
- 关联笔记：[R0 四表契约](../architecture/2026-12-17-r0-contracts-v02-cross-chapter-registry.md)、[IDEAS LAB 裁决](../architecture/2026-12-17-ideas-lab-verdicts-i01-i02-i03.md)、[R1 主进程裁决 M-01…M-06](../architecture/2026-12-17-r1-master-rulings-content-biome-art-script.md)、[M-07/M-08 裁决](../architecture/2026-12-18-r1-r2-rulings-content-hash-mod.md)、[GitHub 备份策略](2026-12-17-github-backup-policy.md)；`npm run verify-notes` 全绿。
