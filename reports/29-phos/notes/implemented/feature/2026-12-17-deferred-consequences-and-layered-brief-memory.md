# Agent Note: 用延迟后果队列与两级摘要给宏观模拟提供低成本的长期记忆

Status: implemented

## Problem

在"玩家写自由行动、每月由 LLM 生成世界事件"的回合制历史模拟里，有两个体验问题会很快暴露：其一，玩家做的事除了当回合的数值变化外没有任何"后续回响"，历史感很薄；其二，每回合都把全部事件历史塞进提示词既贵又容易超上下文，而不塞进去模型就忘记前几个月发生了什么。需要一个不引入复杂剧情树、也不依赖长上下文的方案，让"后果"能跨月出现，让"记忆"能跨回合保持。

## Decision

项目用两个轻量结构分别解决"未来回响"和"过去记忆"：

1. **延迟后果队列 `PendingConsequence`**：行动裁定的 LLM JSON 可以带 `future_events`（最多 2 条，`months_ahead` 1–4），解析器把每条转成 `PendingConsequence{trigger_year, trigger_month, source_action, title, description, event_type, stability_impact, economy_impact}`（`backend/app/models/game.py:85-94`；转换在 `backend/app/services/game_engine.py:298-314`）。每个时间单元在动作结算之后执行 `_fire_pending_consequences`（`game_engine.py:745-771`）：凡 `(session.year, session.month) >= (trigger_year, trigger_month)` 的条目被转成 `WorldEvent(affected_countries=[player], triggered_by_player=True)` 追加进 `world_events`，对玩家施加稳定度/经济影响后从队列移除。事件类型允许 `consequence`，前端日志与新闻按此类型展示（`frontend/src/components/UI/EventsFeed.tsx:14-38`）。
2. **两级记忆前缀**：每个国家有离线写好的 `nation_brief`（`scripts/inject_nation_briefs.py`，147/160 国非空，平均约 627 字符）；玩家国家的运行态另有 `dynamic_brief`，由 `update_dynamic_brief`（`backend/app/services/ai_service.py:924-957`）根据最近 6 条事件标题（`routers/game.py:233`）生成 3–5 条英文 bullet，格式固定为 `[RECENT DEVELOPMENTS — 国家名]`。`_build_nation_context`（`ai_service.py:48-64`）按"`nation_brief` + `\n\n` + `dynamic_brief`"拼接，两者都空才退到 `description`，返回结果作为前缀注入外交代表、顾问、行动裁定、世界事件与回合总结的所有 system prompt。
3. **刷新节奏**：`dynamic_brief` 只在 `session.turn % 3 == 0` 时更新（`backend/app/routers/game.py:231-249`），生成失败静默忽略；写回 `country_states[player]["dynamic_brief"]` 后随即 `_save_session`，因此它会随存档与快照一起持久化。仓库模板 `445a2da1-.../turn_00003.json` 中可见实际生成的 `[RECENT DEVELOPMENTS — People's Republic of China]` 文本与最新稳定度数值。

## Alternatives considered

- **每回合把全部历史事件拼进提示词** — 最强论据是信息无损、模型能看到完整因果；但状态与事件随回合线性增长（12 个月就是 12 次事件生成 + 数十条行动结果），既费 token 又会挤占本地小模型的上下文窗口，且 `get_game_state` 本身只回传最近 10 条世界事件（`game_engine.py:164`），说明作者本就不打算把全量历史喂给模型；因此选择"最近 N 条切片 + 定期摘要"。
- **建立显式的剧情脚本/事件树（每个行动挂可枚举的后续节点）** — 最强论据是可控、可测试、能保证前后一致；但实现与内容工作量都大，且会限制 LLM 的开放叙事；Phos 用 LLM 自行提出 `future_events` 的方式把"编排"外包给模型，代价是后果可能离谱或不发生（`months_ahead` 为空或非 int 时该条被丢弃，`ai_service.py:671`）。
- **把 `dynamic_brief` 写进场景数据而非会话状态** — 最强论据是场景可复用；但摘要依赖本局发生的事件，跨局共享会污染新档，因此放在 `country_states[player]`、随会话保存。

## Consequences

- **收益**：玩家行动可以在 1–4 个月后产生可见的"回响事件"，且不需要任何额外规则代码——只要模型愿意填 `future_events`；每 3 回合一次的摘要把"近期记忆"压缩到几十个词，后续提示词成本可控；`PendingConsequence` 是纯数据，能随会话 JSON 直接存档与回滚。
- **代价与已知上限**：`dynamic_brief` 只对玩家维护（他国仍用静态 `nation_brief`），其他国家之间在游戏内没有"记忆"；摘要固定用英文生成（提示词要求 "Write in English"，`ai_service.py:951`），与用户设置的中文等语言可能混语，且摘要内容未经事实校验，幻觉一旦写进摘要会在之后每回合反复注入；`_fire_pending_consequences` 以 `(year, month)` 比较，日粒度无效，周模式下后果的数值影响不乘 `scale`（`game_engine.py:763-768`），会显得过强；`source_action` 只存文本不存结构化 ID，无法做因果追溯。**重访信号**：当需要真正的"历史因果链"（A 事件导致 B 事件再导致 C）、需要为非玩家国家维护记忆、或发现摘要幻觉在长局中累积时，应改为带 `source_event_id` 的事件 DAG + 随语言生成的摘要 + 摘要与源事件的双向引用，并在快照中保存摘要版本。
