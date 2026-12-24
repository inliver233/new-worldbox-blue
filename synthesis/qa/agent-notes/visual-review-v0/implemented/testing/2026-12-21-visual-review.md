# Agent Note: V0 画面目视审校（visual-review-v0 r1）

Status: implemented

## Problem

用户对画面要求「一流像素游戏观感（星之海 / WorldBox ProMax 级）」（D26/D40）。app-stack 合入后真实像素资产、中文 UI、昼夜/雨已能在运行时出图，但缺少独立子进程对**运行时画面**（而非资产包本体，artqa 已评 6.6/10 PASS）的逐张目视审校结论，无法判断 V0 视觉离成品有多远。

## Decision

以独立审校子进程逐张目视 v0-app-stack 10 张、cjk-shot/zh 中文版、v0_daynight 夜景/雨景、onboarding 提示卡、app-menu release Bevy 菜单、shots-baseline-v0 旧基线，按像素密度/色板/生境可读性/人物辨识度/HUD 排版/中文渲染/光照与雨/第一印象打分并给出 Top 8 问题与落点建议。结论：总评 6.3/10，有条件通过、V0-13 未通过；短板集中在 wb_app 光栅化与运行时消费层（水体噪点棋盘格、0.25× LOD 灰蓝空屏、人物单一无朝向、生境硬切、夜景仅乘色、雨几乎不可见、原型残留标记、主菜单钩子弱）。报告落 `synthesis/qa/visual-review-v0-2026-12-21.md`。

## Alternatives considered

- 只依赖 artqa-v0-r2 的资产包校验（validate_assets.mjs 数值门）：只能证明资产规格达标，无法反映「合成到屏幕后好不好看」，故补运行时目视审校。
- 让主进程自己看全部大图：违反 D33/D02（主进程只收精炼结论），耗时且污染上下文，故交子进程并把逐图草稿落盘后再由主进程整理。
- 以自动像素指标（唯一色数/亮度σ）替代目视：verify_v0 E 阶段已有该指标，但指标全绿仍可能是「灰蓝平涂」（06_world_zoom_0_25 即例证），故保留人工目视为主、指标为辅。

## Consequences

- 观感类改进转为 6 条候选任务（art-water-r2 / art-lod-fix / art-entity-variety / polish-no-proto-tokens / art-night-rain-r2 / menu-hook），其中水体与 LOD 为 P0 观感项。
- 与 artqa-v0-r2 口径一致：资产本体可用，问题在 wb_app 运行时消费层；后续美术合入的验收须同时看 artqa 数值门与运行时截图目视。
- 审校过程中上游 API 三次 503 中断，教训是长目视任务必须边做边把逐图评分落盘草稿（`tmp/recovery/VISUAL-review-DRAFT.md`），最终报告由主进程基于完整草稿整理。
