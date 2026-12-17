# Agent Note: GitHub 远程备份与分支协作策略（new-worldbox-blue）

Status: implemented

## Problem

工程包含 43 项目调研报告、20 个专题、蓝图草案与原型代码等大量 Markdown/代码产物，仅靠本地 `.git` 无法防磁盘故障，也不便于跨会话或未来协作者接手。用户提供了 GitHub 仓库 `https://github.com/inliver233/new-worldbox-blue.git` 与操作 token，希望把远程仓库纳入备份、分支与并发协作管理。token 是敏感凭据，绝不能写入提交内容、`.git/config`、日志或笔记。

## Decision

1. **远程**：文档仓库（调研报告、专题、蓝图、脚本、原型源码）本地 `origin` 设为 `https://github.com/inliver233/new-worldbox-blue.git`（不含 token 的干净 URL），主分支为 `main` 并跟踪 `origin/main`，首次推送已完成（空仓库 → 推送全部本地历史）。游戏实现代码使用独立私有仓库 `https://github.com/inliver233/new-worldbox-game.git`（本地 `E:/新worldbox项目调查/game`，`origin` 为干净 URL），与文档仓库完全分开；实现流程见 [并发编排与实现工作流](2026-12-17-concurrency-and-implementation-workflow.md)。
2. **推送方式**：主进程通过 `workspace/scripts/push_github.sh` 推送文档仓库，脚本从环境变量 `GH_TOKEN` 读取 token，用一次性 URL `https://x-access-token:${GH_TOKEN}@github.com/...` 推送（不落盘），代理默认 `http://127.0.0.1:7892`。游戏仓库由 `workspace/scripts/push_game_github.sh` 推送，token 自动从仓库外 `E:/新worldbox项目调查/.secrets/gh_token.txt` 读取。token 不写入任何文件、仓库、日志或 `.git/config`；子进程不接触 token。
3. **备份节奏**：每波次子进程完成后（提交报告/专题/蓝图/原型）提交一次并推送 `main`；里程碑（全部专题完成、7 分册完成、蓝图每轮 R1–R5）打附注 tag（如 `milestone-themes-v1`、`blueprint-r1`）便于回溯。
4. **排除内容**：`/repos/`、`/web_refs/` 仍在 `.gitignore`（第三方源码与网页快照体积大，由 `workspace/manifest.json` 记录来源 URL/commit 可复现）；`workspace/state/*.json`、`reports/`、`synthesis/`、`prototype/`、`从零开始的全新worldbox文档大全（也是最初的草案）/`、`.agents/` 全部纳入版本管理。
5. **分支策略**：`main` 保持随时可用；需要并行实验时不直接开子进程改同一分支，而由主进程在本地建 `exp/<topic>` 分支做试验、验证后合并回 `main` 再推送；游戏仓库的实现任务在 `game-worktrees/<task-id>` 的 `feat/<task-id>` 分支隔离完成，经独立审校后由主进程 `merge --no-ff` 合并到 `main` 并打里程碑 tag；禁止 force-push 到 `main`。子进程不直接操作 git（由主进程统一提交与推送），避免并发写 `.git` 冲突。
6. **安全提示**：token 曾在对话中明文出现，建议用户在适当时机于 GitHub 重新生成并吊销旧 token；脚本仅通过环境变量接收新 token。

## Alternatives considered

- **把 token 写入 remote URL 或 `.git-credentials`** — 最强论据是之后 push 无需每次传 token、操作最简单。但 token 会明文留在磁盘文件与可能的日志中，且本仓库会经由笔记/提交历史扩散泄露风险，故否决，改为环境变量 + 一次性 URL。
- **只用本地 git、不推远程** — 最强论据是无网络依赖、无凭据风险。但用户明确要求把 GitHub 纳入备份/分支协作，且本地单副本无异地容灾，故否决。
- **把 `repos/` 第三方源码也推上 GitHub** — 最强论据是远程即完整快照。但体积 5 GB+、且属第三方代码，推送慢且无必要；manifest 已记录 URL/commit 可复现，故仍排除。

## Consequences

- **收益**：所有调研/专题/蓝图/原型产物有异地备份与版本历史；里程碑 tag 可回溯；每条记录可经 GitHub 查看。
- **代价与已知上限**：需要主进程在每次推送时提供 `GH_TOKEN` 环境变量；仓库未包含第三方源码（网络受限时需重新 clone）；推送依赖代理可用。
- 触发重访的信号：仓库接近平台大小限制（当前报告+原型为纯文本，规模小）；或需要多人协作时改为 PR 流程与细粒度分支。

## Verification

- `git remote -v` 显示干净 URL；`grep -c "github_pat" .git/config`（或 `x-access-token`）为 0。
- `bash workspace/scripts/push_github.sh` 输出 `[push] main updated: <hash>`；GitHub 上 `main` 最新提交与本地 `git rev-parse --short HEAD` 一致。
