# Agent Note: 32 并发滑动工作池与分波次调度

Status: implemented

## Problem

任务总指令要求拉取仓库与源码调研阶段维持 20–32 个并发子进程，且目标数量（37 个仓库 + 1 个 wiki 仓库 + 5 个网页）超过并发上限 32。如果串行或以 3–5 个并发执行，40 余个深度调研任务会拖到不可接受的时长；如果一次性拉起 43 个并发，又会超出平台并发上限并触发限流。与此同时，不同仓库规模差异极大（从 390 KB 的 wiki 到 625 MB 的 `widelands`），固定切片波次会让快任务完成后留下空槽，浪费并发额度。

## Decision

采用“克隆与调研两阶段、各自 32 并发滑动工作池”的调度方案，并以 `workspace/manifest.json` 作为唯一状态源：

1. **克隆阶段**：`workspace/scripts/clone_all.mjs` 以 32 并发（`--concurrency 32`，硬上限 32）运行滑动工作池，对 38 个 git 目标执行 `git clone --depth 1 --single-branch --no-tags`，统一走本机代理 `http://127.0.0.1:7892`（`attempt 1–2` 走代理，`attempt 3` 直连兜底），设置 `GIT_LFS_SKIP_SMUDGE=1`，单仓库超时 25 分钟，完成后立即回写 `manifest.json` 并做文件数/体积/扩展名统计，日志在 `workspace/logs/clone/<id>.log`。实际执行 38/38 成功，总耗时约 2 分钟，`repos/` 体积 5.1 GB。
2. **源码调研阶段**：主进程使用 Agent 工具并发派发 `general-purpose` 子智能体，维持 **32 个在飞（in-flight）** 的滑动窗口：
   - 第一批一次填满 32 个槽位：22 个 tier-1 项目 + tier-2 中优先的 10 个（`05-stella-dei`、`08-dwarfcorp`、`09-goblin-camp`、`10-project-porcupine`、`15-ss14-docs`、`21-sandspiel`、`22-sands-of-rust`、`26-worldengine`、`28-cultivation-world-sim`、`29-phos`）。
   - 任一子智能体完成并通知主进程后，主进程用 `workspace/scripts/mark.mjs <id> researched --agent <agentId>` 回写状态，并立即从待办队列补位下一目标（剩余 11 个：`33-zhulu-rebuild`、`34-worldbox-multiplayer`、`37-procgen-links`、`w06-modloader-wiki`、`11-porcupine-fork`、`30-worldbox-llm`、`w01`–`w05`），使非收尾期在飞数维持 32。
   - 若宿主对并发子智能体数有更低硬上限，主进程记录实际在飞数到 `workspace/logs/state_events.jsonl` 并将该上限作为稳定并发池规模（目标 ≥20；若低于 20 在最终报告显式披露）。
   - 队列耗尽后进入专题阶段，并发派发 20 个专题聚合子智能体；随后并发派发 7–8 个分册子智能体与审校子智能体。
3. **巨型仓库加大深度**：对 tier-1 且源码庞大的仓库（`14-space-station-14` 43k 文件、`18-cataclysm-dda` 10.5k 文件、`13-widelands` 25k 文件、`16-veloren` 11.8k 文件、`17-project-alice` 302 MB、`23-thrive` 8.2k 文件等），任务书要求先按子系统拆分精读，允许在 `reports/<id>/parts/` 下写中间稿后再合并 `REPORT.md`；主进程在队列尚有槽位时追加“二次深挖探针”任务（写 `reports/<id>/DEEP_DIVE_*.md`）。
4. **每个子智能体只回执精炼摘要**：最终消息限定为 ≤300 字回执（`[RECEIPT] project_id=...`、产物路径与字数、5 条亮点、异常），不把子报告正文回流主进程。
5. **状态追踪**：`manifest.json` 记录 `status`（`cloned → researching → researched → reviewed`）与 `research.{agent_id,started_at,finished_at,chars,cjk,summary_chars,anchors,audit_ok,review}`；每波次完成后主进程执行 git 提交。

## Alternatives considered

- **串行或 3–5 并发逐个调研** — 最强论据是资源占用低、日志简单、不会触发平台限流。但总指令将 20–32 并发列为硬性要求，且会显著拉长交付时间，被否决（见 [单进程低并发串行调研提案](../../rejected/process/2026-12-17-serial-single-agent-research.md)）。
- **一次性拉起全部 43+ 个子智能体** — 最强论据是调度最简单、无需补位逻辑。但超过 32 并发上限，易触发平台限流或静默失败，且无法在早期结果出来后调整后续任务口径，被否决。
- **用单个全自动 Workflow 脚本跑完全程（不设主进程分阶段审查）** — 最强论据是执行完全确定、主进程上下文最省、可复现。但本工程的关键质量杠杆在于主进程对早期产出的审查、对后续任务口径的动态纠偏，以及专题划分随发现调整；完全无人值守的脚本无法完成冲突裁决与补位重派，被否决（见 [单一大工作流全自动调研提案](../../rejected/process/2026-12-17-single-workflow-no-stage-gate.md)）。

## Consequences

- **收益**：克隆阶段 2 分钟内完成 38 个仓库（32 并发）；调研阶段每个子智能体拥有独立上下文，可对单仓库做万字级深访，而主进程上下文只增长回执与摘要级别的内容；滑动补位避免慢仓库拖住空槽。
- **代价与已知上限**：32 个并发深访集中消耗大量 API 配额；补位依赖完成通知，若通知丢失需以 `manifest.json` 中停留在 `researching` 的条目与 `workspace/logs/state_events.jsonl` 对账重派；浅克隆不保留历史（见 [全量历史克隆提案](../../rejected/process/2026-12-17-full-history-clones.md)）。
- 触发重访的信号：平台限流导致实际稳定并发低于 20；某类项目（超大型仓库）单智能体产出未达字数或深度要求，需改为多智能体拆分专项。

## Verification

- `workspace/logs/clone_run.log` 末尾为 `[clone] all done: ok=38 failed=0 total=38`，脚本并发参数为 32；`manifest.json` 中 38 个 git 条目 `clone.status == "cloned"` 且 `stats` 非空。
- `workspace/logs/state_events.jsonl` 逐条记录 `researching`/`researched` 事件；`node workspace/scripts/mark.mjs --summary` 输出各状态计数。
- `node workspace/scripts/audit_reports.mjs --reports` 校验每个目标产物存在、字数达标与章节齐全。
