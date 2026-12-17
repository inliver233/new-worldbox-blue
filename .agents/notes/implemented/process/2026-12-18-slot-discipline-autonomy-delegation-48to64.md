# Agent Note: 槽位纪律（D29）、主进程自主决定（D30）、并发上限 32→48→64（D31/D32）与主进程职能再收紧（D33：杂活交给 ops 子进程）

Status: implemented

## Problem

2026-12-18 前后，用户连续多次纠正主进程的运作方式（U29–U33 / D29–D33），这些纠正若只留在会话上下文里，压缩对话后会退回旧习惯：

- **槽位闲置与拖延补位（D29 / U29）**：子进程完成回执后主进程没有“读回执 → 确认必要结果 → 吸收状态 → 立刻派发新任务”，槽位长时间空着。用户原话要求“用满 32 个子进程的槽位、最多留 2–3 个备用”“完成任务后搞清必要实现结果马上分配新任务”“把资源利用、时间、效率、质量都拉满，而不是一直拖着等待”。
- **反复让用户拍板（D30 / U30）**：主进程仍偶发向用户提问或触发权限弹窗，违背 D05/U13。用户要求“不要再让我决定了，你自己决定所有事情”，并调整 Claude Code 设置。
- **并发上限被 32 卡住（D31/D32 / U31/U32）**：用户先要求把子进程并发上限从 32 提到 48（改 Claude Code `env`），随后确认上限已改为 64，并要求“至少使用 48 个子进程”全面提高效率、大量分配编码/测试/审校等任务，只要不让质量与结果变差就继续分配。
- **主进程亲自干子进程的活（D33 / U33）**：合并（`git merge` / 冲突处理 / worktree 清理）、门禁（fmt/clippy/test/bench/确定性/无头场景脚本）、状态文件维护（`impl_tasks.csv`/`iteration-log.md` 等）、检查审核（审校子进程、复核、verify 门禁）长期由主进程亲自执行，既占主进程上下文又形成串行瓶颈。用户明确“主进程不要干子进程的活”——这些也交给子进程，主进程只确认与裁决。

## Decision

下列口径自 2026-12-18 起**当前生效**（原始记录：`workspace/state/directives.csv` D29–D32、`用户全部指令记录.md` U29–U32；D33/U33 由主进程本轮口头/任务书下达，原话与 CSV 条目待主进程补写，见 Verification 的已知缺口）。

### 1. D29 槽位纪律（U29）

- **常态用满、不拖沓**：任一子进程完成并通知主进程 → 立即读取回执/确认必要结果 → 吸收状态 → **立刻从队列补位新任务**；不得等待、积攒或“回头再派”。
- 原 32 上限时期的写法是“32 槽位常态用满、最多留 2–3 个备用”；D31/D32 之后目标数按新上限执行（见 §3：上限 64、在飞常态 ≥48），保留“不闲置”的本意。
- 每次通知到达先用 `ListAgents` 核对在飞数量，低于目标数（原 29，现 48）立即批量补位；补位时仍按 D23/D25 的动态配比与 D26 质量红线分配任务类型（编码/测试/审校/调查/IDEAS/文档收口/扩展调研/ops 杂活）。
- 补位不为分配而分配：任务必须有明确交付物、验收标准与目录归属；没有可派任务时先做真实收口（审校/复核/门禁/状态同步），不得造假任务充数。

### 2. D30 主进程自主决定与权限设置（U30）

- **不向用户提问/确认**：所有判断由主进程自行决定并记录理由（强化 D05/U13）；只有用户主动提出的方向性输入才进入决策，不由主进程反问。
- **Claude Code 设置**（已落地于 `.claude/settings.local.json`）：`permissions.defaultMode = "bypassPermissions"`；`permissions.allow` 含 `Bash`/`Bash(*)`/`Read`/`Write`/`Edit`/`Glob`/`Grep`/`Agent`/`WebFetch`/`WebSearch`；`permissions.additionalDirectories` 含 `E:/新worldbox项目调查`（含 `参考项目`、`game`、`game-worktrees`）与 `E:/rust`；`skipDangerousModePermissionPrompt: true`；`autoCompactWindow: 800000`。
- **删除命令安全边界（与 D20 清理授权配套）**：禁止在 E 盘根级/关键路径使用通配符 `rm -rf`；改用精确相对路径或精确全路径、`node fs.rmSync`、或移到隔离区（`E:/c-drive-quarantine` / 项目内 `.trash/`）；拿不准就跳过并记录日志（详见 [清理删除与指令同步纪律](2026-12-18-cleanup-deletion-and-version-discipline.md)）。

### 3. D31/D32 并发上限 32→48→64（U31/U32）

- **D31（尝试 32→48）**：在用户级 `C:/Users/inliver/.claude/settings.json` 与项目级 `.claude/settings.local.json` 的 `env` 中设置 `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` 与 `CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS` 为 48；生效可能需要新会话/重启，若平台仍截断则按实际可行为准。
- **D32（上限 64、在飞常态 ≥48）**：用户已把上限改为 64 并要求至少使用 48 个子进程。口径为：**并发上限 64；在飞子进程常态 ≥48**（不足立即批量补位，质量不降）；`ListAgents` 每轮核对；任务类型覆盖编码/测试/审校/调查/IDEAS/文档收口/扩展调研/ops 杂活。
- **设置现状核对（2026-12-18 落盘时）**：用户级 `settings.json` 的 `env` 两个变量均为 `"64"`；项目级 `.claude/settings.local.json` 的 `env` 仍为 `"48"`（U31 时写入的值，未随 U32 同步）。若项目级覆盖用户级导致实际上限为 48，则“≥48 在飞”的目标仍可满足；把项目级同步到 64 属配置维护，由主进程/ops 子进程确认后处理。
- 原 32 并发调度笔记里“平台硬上限 32”的描述属于历史口径（[32 并发调度](2026-12-17-concurrency-scheduling.md)），调度目标数被本节取代；滑动工作池、回执精炼、状态记账等机制不变。

### 4. D33 主进程职能再收紧（U33）：杂活交给 ops 子进程

- **主进程只做四件事**：**统筹规划（派发/优先级/配比）、裁决（跨领域冲突/路线取舍）、确认（读回执/摘要、核对验收结论、里程碑打 tag 决策）、向用户汇报**。
- **以下“子进程的活”全部交给 subtree/子进程（ops 子进程或专用 expert 子进程）执行**：
  - **merge**：`git merge --no-ff`、合并冲突解决、合并后 worktree 清理；按依赖顺序推进合并队列。
  - **gate**：合并前后复跑 `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace --locked`、`cargo bench`、确定性 L1 回归、`#![forbid(unsafe_code)]`、热路径零分配、`wb_app --screenshot` / `wb_headless --scenario`（I5 起）；并以回执报告 PASS/FAIL 与关键指标。
  - **状态维护**：`workspace/state/impl_tasks.csv`、`synthesis/blueprint/iteration-log.md`、`probes.json`/`ideas.json`/`queue.md` 等状态台账的更新与吸收（仍受“状态只由主进程授权的写入者修改”约束，见 M-08-8 的修订口径）。
  - **检查审核**：派发独立只读审校子进程、收集审校报告、退回 owner 修复与复核的流程跑腿、`npm run verify-notes` / audit 脚本复跑等。
- **主进程不再亲自执行**：`git merge`/提交整理、测试与基准脚本、状态文件编辑、审校/verify 复跑等命令；只下发任务书（含验收标准）并在收到 ops 子进程回执后做**确认或裁决**（通过→确认并指示下一步；不通过→裁决重做/降级/回退）。
- **安全边界不变**：token 仍只从仓库外 `.secrets/gh_token.txt` 读取，脚本/ops 子进程不得把 token 写入仓库、日志或 `.git/config`；推送与打 tag 由 ops 子进程调用既有推送脚本执行，主进程只确认里程碑 tag 时点。
- 执行主体变更的流程细节、worktree→审校→修复→合并→推送→tag 的实际实例与 48–64 槽位调度，见原地同步后的 [并发编排与实现工作流笔记](2026-12-17-concurrency-and-implementation-workflow.md) §6。

## Alternatives considered

- **保持主进程亲自 merge / 跑门禁 / 改状态 / 复跑 verify** — 最强论据是主进程独占关键动作、安全边界清晰、状态写入只有单一来源，且合并顺序与契约裁量在主进程手里不容易走样。但用户 U33 明确要求“主进程不要干子进程的活”，主进程上下文与串行时间被脚本输出和逐项状态编辑吞掉，成为 48–64 槽位吞吐的瓶颈；故改为 ops 子进程执行、主进程只确认与裁决，并保留 token 仓库外读取与里程碑确认作为安全阀。
- **只提高并发上限到 64，不设最低在飞数（或反之只定 ≥48 不提高上限）** — 最强论据是“上限”只是平台约束、“在飞数”才是主进程可控项，只定一个更简单。但用户 U31/U32 同时要求“提高上限”与“至少 48 个在飞”，只定上限会回到 32 时代的大量闲置，只定下限会无法批量补位到 40+；故两条一起记：上限 64、在飞常态 ≥48。
- **继续在需要拍板或触发权限时询问用户** — 最强论据是最保守、避免主进程误判。但用户 D05/U13 已明令不提问，U30 再次强调“不要再让我决定了，你自己决定所有事情”，且 bypassPermissions + allow 已配置；故主进程自行决定并记录理由，仅保留删除安全边界（禁通配符 `rm`）作为风险兜底。
- **用一次性大批量派发替代“完成即补位”的滑动补位** — 最强论据是调度简单、无需逐通知补位。但一次性大批量无法按早期回执纠偏任务口径，且完成时间参差会留下空槽；故仍用滑动补位（D29），只是目标窗口改为 ≥48 / 上限 64。

## Consequences

- **收益**：槽位利用率与吞吐从“32 满/可留 3 备用”提升到“上限 64 / 常态 ≥48”；主进程上下文只保留回执、摘要与裁决所需内容，不再被测试日志与状态编辑占满；`bypassPermissions` 与 allow 列表消除了权限弹窗中断；U33 把 merge/gate/状态/审核交给 ops 子进程后，主进程可以持续只做规划与裁决，符合 D21/D23/D25/D26 的资源与质量口径。
- **代价与已知上限**：并发 48–64 会显著提高 API 配额与磁盘/CPU 争用，需靠任务分片与目录隔离（worktree/独立产物目录）避免互相踩写；ops 子进程执行合并与门禁使“谁改了什么”需要依赖回执与 git 历史审计，回执丢失或口径漂移的风险上升；`Project settings.local.json` 的 `env` 仍为 48 与用户级 64 存在不一致，实际生效值待确认；D33/U33 尚未写入 `directives.csv`、`用户全部指令记录.md`、`CLAUDE.md`、`AGENTS.md`（已知缺口，见 Verification）；`AGENTS.md` §1/§5 仍保留“主进程合并/审校/CI/tag 由主进程统一管理”的旧表述与“并发上限目标 48”，需主进程同步。
- **触发重访的信号**：平台实际并发明显低于 48 或大量子进程启动失败/超时 → 下调目标或分批派发；出现 merge 冲突处理事故、门禁被绕过或状态文件被多方写坏 → 收紧 ops 子进程权限或改为只读+主进程确认；主进程重新陷入亲自跑脚本/改状态 → 视为 D33 回退，需检查任务书是否缺少 ops 职责；出现误删事故 → 收紧 D30 删除边界。

## Verification

- 指示与设置：`workspace/state/directives.csv`（D29–D32）；`用户全部指令记录.md`（U29–U32）；`CLAUDE.md` §二 D29–D32 与 §七（D32 写在实现阶段段）；`AGENTS.md` §5（D30/D31 部分同步）；`.claude/settings.local.json`（`bypassPermissions`、allow 列表、additionalDirectories、`skipDangerousModePermissionPrompt`、`env` 为 48）；`C:/Users/inliver/.claude/settings.json`（`env` 两个并发变量为 64，不摘录其他值）。
- 已知缺口（截至本笔记落盘）：U33/D33 未写入 `用户全部指令记录.md`、`directives.csv`、`CLAUDE.md`、`AGENTS.md`；`AGENTS.md` §1 未同步 U27–U33，§5 仍写“并发上限目标 48”；项目级 `settings.local.json` 的 `env` 仍为 48。均由主进程后续补齐（本任务仅改 `.agents/notes/`）。
- 关联笔记：[并发编排与实现工作流（§6 D29–D33 与 48–64 槽位）](2026-12-17-concurrency-and-implementation-workflow.md)、[32 并发滑动工作池（历史口径）](2026-12-17-concurrency-scheduling.md)、[清理删除与指令同步纪律](2026-12-18-cleanup-deletion-and-version-discipline.md)、[IDEAS LAB 第二轮裁决](../architecture/2026-12-18-ideas-lab-round2-verdicts-i04-i05-i06.md)、[M-09…M-11 与 IDEAS LAB 第二轮](../architecture/2026-12-18-m09-m11-rulings-and-ideas-lab-round2.md)；`npm run verify-notes` 全绿。
