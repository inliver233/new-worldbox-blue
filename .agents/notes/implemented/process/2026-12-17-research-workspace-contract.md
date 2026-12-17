# Agent Note: 调研工程隔离目录契约与主进程边界

Status: implemented

## Problem

本工程要对 37 个源码仓库与 6 个网页/Wiki 目标做深度调研并融合成统一知识体系。任务规模远超单次上下文容量：单个大型仓库（如 `space-station-14`、`Cataclysm-DDA`、`widelands`）的源码本身就是数十万行，子报告动辄数万字。若主进程直接阅读源码或全文报告，上下文会在第一波次内被撑爆，后续调度与审查全部失效；若多个子进程共享可写目录，又会互相覆盖产物、越界读取彼此资料，导致结论不可追溯。因此必须在动工前固定一套目录契约与读写权限边界。

## Decision

项目根目录（`E:\新worldbox项目调查\参考项目`）采用如下固定隔离结构，任何进程不得越界：

```text
.
├── 所有需调查的目标.txt              # [只读输入] 原始需求，不修改
├── .agents/
│   ├── notes/                        # [仅主进程可读写] write-notes-like-deepseek 决策库
│   └── skills/write-notes-like-deepseek/  # 项目内固定版本的 Skill 副本
├── workspace/
│   ├── manifest.json                 # [仅主进程可读写] 全量目标、状态、产物路径、统计与审查字段
│   ├── scripts/                      # [仅主进程可写] 克隆/统计/mark/审查脚本
│   ├── templates/                    # [只读] 报告模板与各类子智能体任务书
│   ├── state/                        # [主进程维护] 专题登记等元数据
│   └── logs/                         # [主进程写] 克隆日志、状态事件日志
├── repos/<project_id>/               # [对应子进程只读] 浅克隆源码仓库
├── web_refs/<project_id>/            # [对应子进程只读/独占写] 网页快照
├── reports/<project_id>/             # [对应子进程独占可写] REPORT.md + SUMMARY.md（+ parts/）
└── synthesis/
    ├── themes/                       # [专题子进程独占写] NN-<theme>.md
    ├── volumes/                      # [分册子进程独占写] NN-<volume>.md
    ├── CONFLICT_ADJUDICATION.md      # [主进程] 冲突裁决记录
    └── MASTER_ARCHITECTURE_BIBLE.md  # [主进程] 最终《架构与经验大全》总纲与索引
```

读写纪律是硬约束：

- 主进程**绝不阅读** `repos/` 下源码；主进程只写 `workspace/manifest.json`、`.agents/notes/`、`synthesis/MASTER_ARCHITECTURE_BIBLE.md`、`synthesis/CONFLICT_ADJUDICATION.md`、根 `README.md`，并审查子进程产出的 `SUMMARY.md`、专题报告的执行摘要与冲突清单。
- 每个项目调研子进程只读自己的 `repos/<project_id>/`（或 `web_refs/<project_id>/`），只写自己的 `reports/<project_id>/`；不访问其他项目目录，不修改源码仓库（不 `git checkout`、不安装依赖、不运行构建与仓库脚本）。
- 专题子进程只读 `reports/*/SUMMARY.md` 与按需片段化读取 `reports/*/REPORT.md`，只写 `synthesis/themes/<自己的文件>`。
- 分册子进程只读专题报告、裁决记录与必要片段，只写 `synthesis/volumes/<自己的文件>`。
- 根 git 仓库追踪 `.agents/`、`workspace/`（含模板、脚本、manifest 与日志）、`reports/`、`synthesis/`；`repos/`、`web_refs/` 由 `.gitignore` 排除，其来源 URL、commit、体积与文件数记录在 `manifest.json`，保证可复现。

所有 `<project_id>` 使用 `manifest.json` 中固定的两位序号-短名（如 `01-ashfolk`、`14-space-station-14`、`w06-modloader-wiki`），目录、报告、引用与聚合脚本的 ID 完全一致。

## Alternatives considered

- **所有产物平铺在同一目录** — 最强论据是路径最短、脚本无需 ID 映射。但 43 个项目的同名 `README.md`、`REPORT.md`、`SUMMARY.md` 会冲突，且无法用目录边界表达“子进程只读自己的仓库”，被否决。
- **给每个子进程建 git worktree 或独立沙盒副本** — 最强论据是物理隔离最彻底、可审计每次写入。但 43 个项目 × 浅克隆副本会使本已紧张的磁盘（约 57 GB 可用）翻倍，且合并成本高；本工程只需“互不写入”而非“并行改同一代码库”，被否决。
- **把子报告全文回流到主进程再统一阅读** — 最强论据是主进程能直接掌握所有细节、无需中间层。但这正是上下文爆炸的根源，也与“子进程只回执精炼摘要”的要求冲突，被否决。

## Consequences

- **收益**：主进程上下文只承载 manifest、精炼摘要与执行摘要，可长期调度；43 个目标的产物路径彼此正交、可机械审查；`repos/` 不入 git 使根仓库保持轻量，同时 manifest 保留可追溯元数据。
- **代价与已知上限**：浅克隆缺少完整 git 历史，无法做提交时间线考古，以 README/CHANGELOG/docs 与源码现状补足并标注证据路径；磁盘在 38 个仓库克隆后剩余约 57 GB（`repos/` 占 5.1 GB），若后续追加大型仓库需重估空间；子进程“只读”靠任务书纪律约束而非操作系统强制隔离，需在审查阶段抽检产物锚点真实性。
- 触发重访的信号：需要分析仓库演化史、或某子进程被发现读取/写入越界目录。

## Verification

- `workspace/manifest.json` 的 `paths` 与 `items[].local_path / research.report / research.summary` 字段和实际目录一致；`node workspace/scripts/mark.mjs --summary` 可打印状态计数。
- `.gitignore` 排除 `/repos/` 与 `/web_refs/`；`git ls-files | grep -c '^repos/'` 为 0。
- 子进程任务书模板 `workspace/templates/AGENT_BRIEF_PROJECT.md`、`AGENT_BRIEF_WEB.md`、`AGENT_BRIEF_THEME.md`、`AGENT_BRIEF_VOLUME.md` 均写明可读/可写路径与越界禁令。
