# Agent Note: LLM 只提案、规则做裁决的跨项目契约

Status: implemented

## Problem

三个 LLM 世界模拟项目反复面对同一个风险：模型输出不可信（字段缺失、枚举漂移、数值越界、编造不存在的实体/参数）。如果让模型直接写世界状态（30-worldbox-llm），系统可以跑起来但无法守恒、无法回归；如果只靠提示词约束（29-phos 早期路径），解析失败会静默归零且枚举与引擎漂移。需要一套能同时约束“形状、合法性、数值”的契约与兜底顺序。

## Decision

把 LLM 放在“提案者”位置，写权归确定性裁决层，并按“闭集选择 → 半开增量 → 完全开放”三档分级采用：

- 28-cultivation-world-sim：动作注册表 + `can_possibly_start()` 过滤 + `param_options` 动态候选 + `commit_next_plan` 二次 `can_start` 校验（`repos/28-cultivation-world-sim/src/classes/actions.py:39-58`、`src/classes/core/avatar/action_mixin.py:74-124`、`src/classes/action/param_options.py:12-40`）。
- 29-phos：单块 JSON 增量，解析层与引擎层双 clamp（`repos/29-phos/backend/app/services/ai_service.py:622-701`、`game_engine.py:212-318`）。
- 30-worldbox-llm：两层嵌套数值态，`extractJSON → sanitizeState → summarizeWarnings` 加旧值继承兜底（`repos/30-worldbox-llm/server.js:167-272, 380-421`）。

统一网关负责成本与可测性：28 的 `call_llm_with_task_name` 管任务分档、全局信号量（默认 10、1–50）、解析重试 3、120s 超时，以及 `test_mode` 的确定性 fallback 与未知任务失败封闭（`src/utils/llm/client.py:413-496`、`src/utils/llm/test_mode_fallbacks.py:41-77`、`src/utils/llm/runtime_mode.py:10-28`）。记忆层面把事实事件（`is_major`）与 LLM 故事（`is_story`）分离，故事不进长期记忆（`src/classes/event.py:15-39`、`src/classes/story_event_service.py:16-86`）。

## Alternatives considered

- **让 LLM 直接输出完整新世界状态（30 的做法）**：最强论据是主题零代码扩展、实现极轻（1,661 行做出可玩闭环）；被否原因是开放 schema 下键漂移/全量替换失忆、无规则结算且无持久化，只适合作为 P0 骨架。
- **只给提示词约束 + 解析失败静默归零（29 的初版路径）**：最强论据是改动最小、叙述与数值一次拿全；被否原因是枚举在 prompt 与引擎各写一份必然漂移（`ai_service.py:868` vs `game_engine.py:624-625` 致条约奖励恒 0），且失败不可观测。
- **为每个 LLM 任务写独立 mock 测试**：最强论据是测试精确；被否原因是 28 选择把 `test_mode` 做成整局运行语义（随 `RunConfig` 存档），比单测 mock 更能覆盖初始化→tick→存档全链路。
- **LLM 可写状态字段的“直写 + 事后校验”**：最强论据是实现最直白；被否原因是 29 的 `at_war_with` 等字段无写入入口导致整套战争不可达（`game_engine.py:852-856, 929-1067`），证明“写者/读者/触发/测试”四列清单必须先于规则实现。

## Consequences

收益：模型乱填的最坏后果只是丢计划或 delta 被 clamp；28 的系统可离线、零成本、可回归地跑完整局；30 的“脏输出也可渲染”保证前端永不崩。代价与上限：闭集候选需维护动作文案/候选/测试且候选截断 20 条（`param_options.py:11, 108`）；28 丢弃计划的原因不回灌导致角色可能连续“发呆”；29/30 缺少重试与超时，30 无 `max_tokens`/取消。重访信号：动作数或实体数增长到候选显著超限、LLM 失败率上升、或需要离线复现时，应引入录制回放与单源枚举生成。
