# Agent Note: 月度滚动发布、三分支与分级评审

Status: implemented

## Problem

Space Station 14 是开源多人游戏，下游有大量 fork 与服务器；上游既要持续吸收社区 PR，又要保证 `stable` 可玩、可复现、不因开发中的半成品或回滚内容影响开服。同时，评审资源有限：轻量清理/小 bugfix 若都要求多人评审会拖慢合并，而触及热路径（Atmospherics、Reagents、Physics、Movement、HTN）或预测化的改动若只一人批准又风险过高（`src/en/general-development/codebase-info/releases.md:3-11`；`src/en/wizden-staff/maintainer/content-review-procedure.md:64-81`）。

## Decision

WizDen 上游采用“月度滚动发布 + master/stable/staging 三分支 + 按风险分级的评审批准数”。

- **分支模型**（`releases.md:21-23`）：`master` 是开发分支，内容未定稿、可被回滚；`stable` 是 WizDen 服务器运行与 fork 应使用的上游分支，仅 bugfix PR 直接合入，内容 PR 先入 `master`；`staging` 只在发布准备期从 `master` 切出，用于发布前修改/回滚，发布日并入 `stable` 与 `master`。
- **发布节奏**（`releases.md:3-19`）：每月一次（通常第四个周六的周末）部署；前 2 天切 `staging` 并由维护者审查；发布日与维护者例会重合，半小时用于审阅发布内容，由会议决定发布/修改/延期；发布后 2 天内允许按热修流程上线平衡与小修复；紧急热修可夜间或立即推送，**非紧急热修需 3 名维护者签字**。
- **评审分级**（`content-review-procedure.md:64-81`）：1 个批准适用于轻量清理、不触及主要热路径或关键代码路径（Atmospherics/Reagents/Physics/Movement/HTN 等）的小 bugfix、小影响玩家向改动（指南书、重命名、本地化、库存填充、容器尺寸、装载项）；2 个批准适用于大清理/重构、公开方法废弃、**系统预测化**、触及热路径的关键 bugfix，以及未列出的默认情形。维护者自己的 PR 默认已有 1 个批准，但不能自批只需 1 个批准的 PR；有专长的维护者可单独处理预测类 PR（需给出理由）（`content-review-procedure.md:46-60`）。
- **PR 前置条件**（`content-review-procedure.md:18-31`）：必须遵循 `conventions.md`、填写模板全部内容、经 triage；评审语气建设性、解释给不熟悉系统的人，并指向开发者 wiki/Discord `#howdoicode`。

## Alternatives considered

- **持续发布（每个合并 PR 直接上线）** — 最强理由：玩家能立即获得新内容与修复，反馈闭环最快。被否原因：开发分支内容可能被回滚、可能不稳定；上游又是众多 fork 的来源，需要一个“已承诺、可复现”的发布分支（`releases.md:3-9,21-23`）。
- **全量 PR 统一要求 2 名维护者批准** — 最强理由：规则简单、风险最低、避免“单人把关”。被否原因：轻量清理与本地化/小内容改动量大且风险低，统一 2 人会造成评审瓶颈；改为按“是否触及热路径/预测化/公共 API 变更”分级，并把未列出情况默认归为 2 人以防漏判（`content-review-procedure.md:64-81`）。
- **允许维护者自批 1 人批准 PR** — 最强理由：维护者本就熟悉代码，可加快合并。被否原因：即使是小 bugfix 也需至少另一人把关，制度上禁止自批只需 1 个批准的 PR（`content-review-procedure.md:50-60`）。

## Consequences

- **收益**：`stable` 有明确承诺，fork 可二选一（稳定或跟随最新 `master`）；发布前有集中审查窗口和例会决策；评审成本与风险匹配，预测化等高风险改动有更高门槛；紧急修复仍有快通道（3 人签字）。
- **代价与已知上限**：发布周期长（月更），新内容要等一个月；`staging` 仅发布前存在，发布前 2 天的审查窗口可能不足以覆盖全部积压；评审分级依赖维护者判断“是否热路径/关键路径”，文档明言未列出时默认 2 批准；热修 3 人签字在维护者时区分散时可能延迟；流程可由 Lead Maintainer/Project Manager/Wizard 书面豁免（`content-review-procedure.md:8-16`）。
- **重访信号**：PR 积压与等待时间显著上升、或出现绕过评审导致 `stable` 回归时，应调整批准分级或发布节奏。

## Verification

- 发布模型与分支：`releases.md:3-23`。
- 评审分级与例外：`content-review-procedure.md:18-81`。
- 规范约束：`conventions.md:1-13`（新代码应遵循规范，旧代码为债务）；PR 模板与 triage 见同文件引用。
