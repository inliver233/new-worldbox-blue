# Agent Note: LLM 只输出受钳制的结构化增量，状态修改交给确定性引擎

Status: implemented

## Problem

把大模型放进地缘/历史模拟器时，最直接的写法是让模型读写"国家状态"本身（例如让模型返回一份修改后的 JSON 或自行调用改状态工具）。这种写法在演示时很快，但一旦模型输出越界数值、漏字段、把关系分写成不存在的国家、或把稳定度写成负数，状态就会损坏且难以定位；更糟的是模型对同一状态给出互相矛盾的修改（一边把关系加分一边删掉国家），系统没有唯一的"合并点"。Phos 需要一种约定，使得：模型只负责"提出变化"，数值不变量永远由代码保证，失败时流程还能继续。

## Decision

项目把 LLM 与游戏状态的契约固定为"单块 JSON 增量 + 解析层与结算层两次钳制"，并且 LLM 永不直接写 `GameSession`：

1. **提示词规定输出形状**：`process_player_action`（`backend/app/services/ai_service.py:446-600`）要求模型只返回一个 JSON 块，字段为 `narrative`、`applicable`、`relation_changes`、`stability_delta`、`economy_delta`、`military_delta`、`domestic_events`（0–2）、`map_poi`（null 或 1 个）、`stat_deltas`（5 项）、`equipment_changes`、`future_events`（0–2）；提示词用范围说明、枚举列表、正例与两句禁令（"Do NOT leave ... at 0" / "NEVER default all military equipment changes to 0"）提高字段填充率（`ai_service.py:482-593`）。事件引擎 `generate_turn_events`（`ai_service.py:704-758`）用同类契约返回事件数组。
2. **解析层归一化并钳制**：`_normalize_action_data`（`ai_service.py:603-619`）把类型错误归零；`_parse_action_json`（`ai_service.py:622-701`）用正则取出 JSON、逐字段 cast 并 clamp：`stability_delta ∈ [-30,30]`、`economy_delta/military_delta ∈ [-0.1,0.1]`、`stat_deltas ∈ [-10,10]`、`domestic_events` 最多 2 条且 `severity∈[1,3]`、`stability_impact∈[-15,10]`、`future_events` 最多 2 条且 `months_ahead∈[1,4]`、`stability_impact∈[-20,15]`、`economy_impact∈[-0.05,0.05]`；`map_poi` 的坐标不采用模型值，由后端 `_poi_coordinates` 生成（`ai_service.py:67-72, 632-641`）。任何异常都回退为"仅叙事、其余全零"（`ai_service.py:693-701`）。
3. **结算层再次钳制并作为唯一写入口**：`apply_action_result_to_session`（`backend/app/services/game_engine.py:212-318`）把稳定度夹到 `[0,100]`、战略指数夹到 `[0,120]`、装备下限 0、关系夹到 `[-100,100]`（`_apply_relation_changes`，`game_engine.py:702-709`），并把 `future_events` 转为 `PendingConsequence` 入队（`game_engine.py:298-314`）。只有 `game_engine` 内的函数修改 `country_states`、`world_events`、`treaties` 等状态；`ai_service` 的函数只接收 dict 并返回文本或结构化 dict。
4. **流式与一次性调用分层**：角色扮演类（外交、顾问、总结）走 `stream_chat` 返回文本流，不参与状态；需要 JSON 的裁定类走 `chat` 一次性返回再解析（`ai_service.py:268-286`）。
5. **失败即降级**：`process_player_action` 解析失败时返回 `{narrative: raw, applicable: true, 其余零值}`，`simulate` 对单条动作异常也构造同形状的全零回退（`backend/app/routers/game.py:199-212`），整轮模拟不会因一条动作失败而中断。

## Alternatives considered

- **让 LLM 返回完整的状态补丁（JSON Patch / 整份国家对象）** — 最强论据是可以表达任意变化，模型想改什么就改什么，无需事先枚举字段；但被否掉的原因是它把"不变量"交给了模型：范围、外键、拓扑一致性都没人保证，而且恶意或幻觉输出可以直接破坏存档。Phos 选择枚举字段 + 双层 clamp，代价是表达能力受限（例如没有"宣战"字段就无法宣战），但保住了状态可解析、可回滚。
- **让 LLM 通过工具调用（function calling）逐个执行改状态操作** — 最强论据是天然结构化、可审计每一步；但 Phos 是针对多后端（含本地 Ollama 与 textgen）设计的，工具调用并非所有兼容端点都稳定，且提示词已要兼容小模型；因此选择"单块 JSON + 正则解析"这一最通用协议，用 clamp 与回退兜底，而不是依赖工具调用能力。
- **只做一层钳制（仅在解析层或仅在结算层）** — 最强论据是少写代码、少一次转换；被否掉的原因是解析层只认识模型输出，不知道当前状态（例如 `stability=95` 再加 `+30` 应截到 100 而不是 125），结算层才是真正的不变量守卫；反过来只靠结算层则模型类型错误（字符串/嵌套对象）会在写入时炸掉。两层各司其职，代价是范围常量在两处重复维护。

## Consequences

- **收益**：模型输出的任意文本最多导致"被截断到边界的数值变化 + 一段叙事"，不会破坏会话 JSON 的结构；一次失败的 LLM 调用不会让整轮模拟崩溃；`ai_service` 可独立替换模型/提示词/语言而不触碰规则；解析与结算的边界清晰，使 `simulate` 能把同一套处理复用于月/周两种粒度（`scale` 参数）。
- **代价与已知上限**：字段清单硬编码在提示词与解析器两处，新增能力必须同步改提示词模板、`_parse_action_json`、`apply_action_result_to_session` 与前端日志渲染，漏改就会形成"提示词写了但引擎不认"或"引擎支持但模型不知道"——仓库中已出现实例：`agreement_type` 在裁判提示词里是 `trade|military|diplomatic|...`（`ai_service.py:868`），引擎却按 `commercial/diplomatique/militaire` 判断奖励（`game_engine.py:624-625`）；提示词写 delta 范围 ±0.05 而解析放宽到 ±0.1（`ai_service.py:535-536` vs `685-686`）。此外解析器用贪婪正则 `\{.*\}` 且无重试，小模型输出非法 JSON 时静默归零，玩家无感知（`README.md:75` 也自认小模型可能产出非法 JSON）。**重访信号**：当需要让模型表达结构性动作（宣战、结盟、割地、迁都）时，当前"扁平 delta 枚举"不再够用，应升级为带枚举动作列表与校验器的 schema（或用 JSON Schema/结构化输出强制 + 重试 + 显式错误），否则会重演"规则写了但无入口"的断层。
