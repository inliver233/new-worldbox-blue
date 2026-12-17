# Agent Note: LLM 直写状态与双源契约漂移（被否路线）

Status: rejected — 写权不归 LLM；契约必须单一数据源

## Problem

三个项目里反复出现“展示很丰富、实际不生效”与“规则写完但不可达”的假系统：状态字段被 LLM 直写或根本没有写入入口，prompt 与引擎各写一份枚举/阈值/预设，前后端各自维护一份 sanitizer。需要记录这些被否路线及证据，避免自研重蹈。

## Proposal

1. 让 LLM 直接输出并替换世界状态或用自由文本决策直接改状态（30-worldbox-llm 现有形态）。
2. 在 prompt 文本与引擎代码里各写一份枚举/阈值，靠开发者人工同步（29-phos 外交裁判形态）。
3. 前后端各维护一份 sanitize/预设/档位表（30-worldbox-llm 前端镜像）。
4. 写完规则代码即认为功能存在，不验证状态写入入口（29-phos 战争/制裁）。

## Alternatives considered

- **“单一数据源生成”替代双写**：从任务/枚举/阈值常量表生成 prompt 文本与前端选项，并用测试锁定（30 的 `buildCustomPrompt` 已用单测锁定“自定义提示词不携带格式规则”，`repos/30-worldbox-llm/test/server.test.js:370-378`）；这是本文推荐的替代方案。
- **保留双写并加集成测试**：最强论据是改动小、能容忍历史包袱；被否原因是 29 的枚举错配（`ai_service.py:868` vs `game_engine.py:624-625`）、30 的 `{"数值": n}` 包装与前端不包装漂移（`server.js:257` vs `public/index.html:576`）均未被现有测试捕获。

## Consequences

被否路线的实际代价（均为源码证据）：
- 29：`at_war_with` 仅同盟防御写入（`game_engine.py:852-856`），渐进战争（`:929-1067`）常规游玩不可达；`economy_modifier` 不参与经济 tick（`:712-742`）；旧 `/action` 路径把 dict 传入 `ActionResult.consequences: str`（`routers/game.py:54-71`、`models/game.py:37-43`）；解析失败静默全零（`ai_service.py:693-701`）。
- 28：`RelationResolver` 零调用却有配置与 fallback（`relation_resolver.py:23, 68`、`config.yml:14`、`test_mode_fallbacks.py:53`）；空壳 `phase_handle_interactions` 仍占相位 9/26（`phases/social.py:9-15`、`phase_registry.py:144, 161`）；`create_task` 不取消（`mutual_action.py:246, 373`）；全局静态表原地改写（`world_lore_rewrite/apply.py:15-30`）。
- 30：双端 sanitize 漂移、无持久化/超时（全仓无 `AbortController`/`max_tokens`）、公共部署共享 `DEFAULT_API_KEY`（`server.js:8, 288-295`）。

重访信号：任何新的 LLM 字段/枚举/预设落地前，先建立“写者/读者/触发/测试”四列清单；任何前后端共有逻辑只保留一份实现或被同一组用例驱动。
