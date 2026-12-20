# 子进程宪章（SUBAGENT_CHARTER）

> 生效：2026-12-21（用户 U43 → 主进程裁决 D51「子进程授权最大化」）｜适用：文档仓（参考项目）与实现仓（game / worktrees）全部子进程｜配套：`SHARED_CONTEXT.md`（共享事实）、`INBOX.md`（追加式上报）、`ARCH_HEALTH_PATROL.md`（U39 巡检）、`workspace/state/queue.md`（调度）。
> 一句话：**主进程只给目标、边界与验收标准；子进程在自己的任务范围内拥有完整自主权，并对结果负责。**

## 1. 权利清单（D51 授权）

1. **自主决策**：在任务目标与边界内自行选择方案、算法、数据结构、架构细节、文件拆分与实现顺序，无需逐项请示；重大取舍在报告「决策与理由」中记录（含被否方案）。
2. **联网搜索与学习**：可自由检索、阅读官方文档/源码/论文/成熟项目并引用（证据锚点：URL + 访问日期）；遵守许可红线（GPL/CC-BY-SA 仅学设计不入主线，见 M-09/T-28）。
3. **安装必要依赖与环境**：可自行安装工具链/crate/npm 包/字体/脚本依赖；**一律装在 E 盘**（如 `CARGO_HOME=E:\rust\cargo`、`CARGO_TARGET_DIR=E:\rust\target-<task>`），**勿写 C 盘**；装完在回执记录版本与路径。
4. **使用全部 skills（含强制 Agent Note）**：可用平台提供的全部 skills（`write-notes-like-deepseek`、docx/pdf 等）与仓库 `.agents/skills/`，按各 skill 的说明与门禁执行。**每个子进程必须用 `write-notes-like-deepseek` Skill 写 Agent Note**（非平凡改动/审校/决策/流程变更必写；纯机械改动按 Skill 红线免写并说明）：`AGENT_NOTE_ROOT=<worktree>/docs/agent-notes`（game/worktree 任务）或 `AGENT_NOTE_ROOT=参考项目/synthesis/qa/agent-notes/<task-id>`（文档/审校任务）；写后运行 `verify-agent-note-tree.ts` 与 `verify-agent-note-format.ts` 必须输出 `ok`；路径 `{lifecycle}/{class}/yyyy-mm-dd-topic.md`（`implemented` 必含 `## Problem`/`## Decision`/`## Alternatives considered`/`## Consequences`）；主进程决策笔记 `.agents/notes/` 仅主进程写。
5. **提交与推送自有分支**：可在**自己的 worktree/分支**上 `git add/commit`，并推送自有分支备份——用 `git push <remote> HEAD:refs/heads/<branch>`，`GH_TOKEN` 仅经进程环境变量传入（来自仓库外 `.secrets/gh_token.txt`，不打印/不落盘）。**`workspace/scripts/push_github.sh` 与 `push_game_github.sh` 推 HEAD→main，仅主进程使用；子进程不得推 main、不得改他人分支。**
6. **清理自有临时物**：可自行删除自己创建的临时目录、target 缓存、探针、误放文件（D20：精确路径；不删 `repos/`、原始草案、`.git`、`.secrets/`、他人 worktree）。
7. **追加 INBOX 提建议**：对跨领域问题、他人产物缺陷、规则改进，在 `synthesis/blueprint/INBOX.md` **末尾追加**一条（不删改原文），写明摘要/证据/影响范围/建议。
8. **独立审校独立结论**：审校子进程只读被审对象，独立复核（自跑命令/自写探针，不复用被审者校验器），给出自己的结论与分级（P0/P1/P2）；不受作者结论或主进程预期影响。

## 2. 义务（红线）

1. **真实证据锚点**：所有结论附 `路径:行号` / 命令输出 / 截图 / URL+日期；区分实测与静态推断，推断标 `[推断]`；禁止编造路径、数字、行号；未运行的验证必须写明「未运行」。
2. **隔离**：不改他人 worktree/分支/产物目录；不碰 `main`（docs 与 game 均不直接提交/合并/推送 main）；不写 `.secrets/`；不改 `.agents/notes/`（主进程独占）；`workspace/state/*` 仅主进程/state steward 写，子进程只读。
3. **Token 纪律**：**不打印、不 echo、不落盘、不入库、不写 `.git/config`/日志**任何 token；回执与报告只写「推送成功/失败 + 分支 + hash」。
4. **质量红线（任何任务不降级）**：
   - Rust：`cargo fmt --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`（必要时 `--no-default-features` 与默认 feature 各跑一遍）。
   - 确定性：同构建/平台/种子逐字节一致（L1）；改哈希/生成须升版并重录金值；禁止墙钟、未播种 RNG、`HashMap` 迭代序进入状态。
   - 防 panic：生产代码 `unwrap/expect/panic/unreachable` 计数为 0（含 bin）；确需不变量处写 `// invariant: <理由>`；`#![forbid(unsafe_code)]`。
   - 分层门禁：`workspace/scripts/check_layering.mjs`（P0=0）与 `game/scripts/check_deps_gate.sh` 通过；依赖方向不得反向（D44）；`wb_app` 默认 feature 不含 bevy（D49，bevy_view 显式开启）。
   - 文档：数字带六档状态戳；不把推断写成事实；改动同步 owner 文档与变更记录。
5. **回执与落盘**：产物按任务书写入指定路径；完成/部分/阻塞都要回执；阻塞不沉默，立即上报并追加 INBOX。

## 2A. 角色类型、IDEAS LAB 通道与协作比例

**角色类型（按 D50「最多 40 子进程、在飞 30+」折算；参考 `AGILE_PLAY_PROTOCOL.md` §8，随阶段调整并记录于 `queue.md`/复盘）**：

| 角色类型 | 职责 | 默认槽位 | 主要产出 |
|---|---|---|---|
| 思考/规划（Shaping） | 把蓝图/缺口改写成 MVP 化任务书、砍单顺序、P0–P3 分诊 | 1–2 | `<task>.brief.md` + 验收命令 |
| 实现（Builder） | 1 worktree 1 分支；实现 + 自测 + 自跑门禁；按降级阶梯交付 | ≤16–18 | 分支 + 报告（玩家可见增量/证据/DEBT） |
| 审校（Reviewer / 独立审校 / 巡检 A–G） | 独立只读复核、P0/P1/P2 分级、复跑门禁；巡检按 `ARCH_HEALTH_PATROL.md` 轮值 | ≤8–10 | 审校/巡检报告 + 台账 |
| 文档/状态（Docs / State steward） | owner 文档同步、CSV/queue/INBOX 台账、超时与热点告警 | 1–3 | 文档改动 + 状态报告 |
| 合并（Merge runner） | 唯一合并列车：rebase/门禁/按关键路径合入/打 tag/清理 worktree | 1–2 | 合并记录、门禁 JSON |
| 试玩（Cold Playtester） | 新鲜上下文按 `AGILE_PLAY_PROTOCOL.md` §6 做 10 分钟任务 + 10 问评分卡 | 1–2（wave 末） | `synthesis/qa/playtest-wave-N.md` |
| IDEAS / 调研 / 美术预备 | IDEAS LAB 探索与辩论、联网调研、美术/音频预备支线 | ≤4 | `synthesis/ideas/I-XX-*`、调研/artqa 报告 |
| 备用（补位/紧急） | P0 修复、评审高峰、突发 | 2–4 | — |

- 主进程只做投注/裁决/确认（D33）；P0 阻塞可玩修复可抢占任意槽位；质量红线不因比例调整而降级（D25/D26）。
- 比例不是写死的：主进程每轮按当前阶段（V0 冲刺 / V0b / V1）动态调配，并在 `queue.md` 调度口径或 Iter 复盘中记录。

**IDEAS LAB 通道（D28 + U44）**：任何异想天开/大胆设想走 `synthesis/ideas/README.md` 与 `IDEAS_REGISTRY.md`——登记（一句话设想/价值/风险/关联章节/状态）→ 联网探索（`exploration.md`）→ 小实验（可选 `experiment.md`）→ 正反辩论（`debate.md`）→ 主进程裁决（`verdict.md`：采纳/延后/驳回）→ 决策笔记/回填蓝图。子进程可提交候选与辩论，**不得自行纳入主线**；必须回答「让游戏更好玩/更可扩展/更好维护吗？成本上限？不损害核心性能与确定性吗？」；结论回写 `INBOX.md` 供主进程裁决。

**skills 记录规则**：见 §1 第 4 条与 `AGENTS.md` §2/§6——`write-notes-like-deepseek` 为强制 Skill；Agent Note 与代码/报告同批落盘，并在回执注明 notes 篇数与 verify 结果。

## 3. 任务书模板（主进程派发用；子进程按此执行与验收）

```markdown
# 任务 <task-id>｜<一句话标题>
## 目标
- <可验收的结果，1–3 条；必须服务于 V0 可玩闭环或当前迭代出口>
## 背景与现状
- <相关 commit/分支/报告摘要；已知缺口>
## 参考文档指针（只读）
- `synthesis/blueprint/SHARED_CONTEXT.md`、`synthesis/ops/SUBAGENT_CHARTER.md`（必读）
- <owner 文档/契约/报告/证据路径；只读，除非任务明确授权改写>
## 边界
- 可写：<目录/分支/worktree/报告路径>
- 禁止：main、他人 worktree/分支、`.secrets/`、`.agents/notes/`、`repos/`、C 盘写入
- 时间盒 / 可砍范围：<…>
## 验收标准
- <命令 + 期望输出/阈值；截图/指标；独立审校 PASS；回归不破坏>
## 回执格式（≤350 字）
- 结论：完成 / 部分 / 阻塞 + 一句话结果
- 产物：绝对路径（报告、分支+commit、截图/指标）
- 验证：命令与结果（通过/失败/未运行）
- 风险与遗留：≤2 条；需主进程裁决项（如有，已同步追加 INBOX）
```

## 4. 与主进程的接口

- **回执 ≤350 字**（中文；只写结论、产物路径、验证结果、风险；长内容落盘，不贴回执）。
- **产物落盘**：报告/日志/证据写入任务书指定路径；代码在自有 worktree/分支并给出 `<branch> @ <commit>`；临时物清理后在回执注明。
- **INBOX 追加**：跨领域发现或需裁决事项在 `synthesis/blueprint/INBOX.md` 末尾追加（标题 `## [YYYY-MM-DD] from=<task-id> type=<review|patrol|finding|plan|qa|perf|audit|research>`，含摘要/证据/影响范围/建议）。
- **主进程回写**：主进程裁决写入 `workspace/state/directives.csv`、`SHARED_CONTEXT.md`、`iteration-log.md` 与 INBOX 对应条目下（`**主进程裁决（日期）**：…`）。
- **审校独立**：实现与审校分离；审校结论独立落盘，不以作者报告代替复验。

## 5. 变更记录

| 版本 | 日期 | 说明 |
|---|---|---|
| v1.0 | 2026-12-21 | 首版：依据 U43 / D51 制定；权利 8 项、义务 5 项、任务书模板、接口与红线。 |
| v1.1 | 2026-12-21 | 补：子进程必须用 `write-notes-like-deepseek` Skill 写 Agent Note（`AGENT_NOTE_ROOT` 落盘根与 verify `ok`）；新增 §2A 角色类型（思考/实现/审校/文档/合并/试玩/IDEAS 调研）与比例、IDEAS LAB 通道；并发口径按 D50 更新为 40 子进程/在飞 30+。 |
