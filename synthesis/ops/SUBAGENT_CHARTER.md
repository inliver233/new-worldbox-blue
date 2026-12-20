# 子进程宪章（SUBAGENT_CHARTER）

> 生效：2026-12-21（用户 U43 → 主进程裁决 D51「子进程授权最大化」）｜适用：文档仓（参考项目）与实现仓（game / worktrees）全部子进程｜配套：`SHARED_CONTEXT.md`（共享事实）、`INBOX.md`（追加式上报）、`ARCH_HEALTH_PATROL.md`（U39 巡检）、`workspace/state/queue.md`（调度）。
> 一句话：**主进程只给目标、边界与验收标准；子进程在自己的任务范围内拥有完整自主权，并对结果负责。**

## 1. 权利清单（D51 授权）

1. **自主决策**：在任务目标与边界内自行选择方案、算法、数据结构、架构细节、文件拆分与实现顺序，无需逐项请示；重大取舍在报告「决策与理由」中记录（含被否方案）。
2. **联网搜索与学习**：可自由检索、阅读官方文档/源码/论文/成熟项目并引用（证据锚点：URL + 访问日期）；遵守许可红线（GPL/CC-BY-SA 仅学设计不入主线，见 M-09/T-28）。
3. **安装必要依赖与环境**：可自行安装工具链/crate/npm 包/字体/脚本依赖；**一律装在 E 盘**（如 `CARGO_HOME=E:\rust\cargo`、`CARGO_TARGET_DIR=E:\rust\target-<task>`），**勿写 C 盘**；装完在回执记录版本与路径。
4. **使用全部 skills**：可用平台提供的全部 skills（`write-notes-like-deepseek`、docx/pdf 等）与仓库 `.agents/skills/`，按各 skill 的说明与门禁执行。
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
