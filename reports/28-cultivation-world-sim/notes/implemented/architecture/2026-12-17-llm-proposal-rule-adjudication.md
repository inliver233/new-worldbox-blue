# Agent Note: LLM 只提案、规则做裁决的 AI 决策边界

Status: implemented

## Problem

修仙世界模拟器要让每个修士 NPC 都显得“鲜活”，必须让语言模型参与其行动选择、对话与叙事。但 LLM 的输出天然不受约束：它会编造不存在的物品、越权修改数值、输出无法解析的格式，甚至返回当前角色根本不能执行的动作。如果直接把模型输出当作世界状态变更指令，模拟器要么频繁崩溃，要么出现大量破坏规则平衡的“幻觉行为”。系统需要在“保留模型创造力”和“保证世界可结算、可复现、不崩溃”之间划出一条明确边界。

## Decision

项目把每个 LLM 交互点都收敛为同一模式：**模型只负责在代码给出的合法选项空间里做选择或填写受限参数，所有状态变更由确定性规则代码执行**。

- **角色决策是单次结构化 JSON，不是工具调用。** `LLMAI._decide()` 为每个“当前无动作且无计划”的角色并发组装一次 prompt，填入 `world_info`（仅已知区域与距离）、`world_lore`、`general_action_infos`、`avatar_info`、`avatar_ai_context`，要求模型返回 `avatar_thinking / current_emotion / short_term_objective / action_name_params_pairs`（`src/classes/ai.py:50-120`，模板 `static/locales/zh-CN/templates/ai.txt:1-41`）。解析层兼容 `[name, params]` 与 `{action_name, action_params}` 两种形态，参数 `null` 归一为 `{}`，非法情绪回退 `CALM`（`ai.py:83-118`）。
- **动作空间由注册表声明并在 prompt 前裁剪。** 可执行动作继承 `ActualActionMixin`（`can_start/start/step/finish`）并用 `@register_action(actual=True)` 注册（`src/classes/action/action.py:206-283`、`src/classes/action/registry.py:5-57`）；每次生成动作清单时实例化动作并调用 `can_possibly_start()`，不可能执行的动作（例如未到瓶颈的突破、道统不允许的吐纳）不进入 prompt（`src/classes/actions.py:22-58`）。
- **参数候选来自实时世界状态。** 动作用 `PARAMS` 与 `PARAM_OPTION_SOURCES` 声明参数类型与候选来源（城市商店物品、可赠物品、可见角色、已知区域/洞府、材料境界、方位、蛊、阵法、已知 POI 等 13 种），`build_param_options()` 每次按当前角色状态生成最多 20 个真实可解析的候选，随动作描述一起序列化给模型（`src/classes/action/param_options.py:12-40,220-247`、`MAX_PARAM_OPTIONS=20`）。
- **提交时二次校验，失败只丢计划不丢世界。** LLM 返回动作链后先转成 `ActionPlan` 入队（`src/classes/core/avatar/action_mixin.py:41-66`）；`commit_next_plan()` 逐个计划执行“类名存在 → 参数是 dict → `can_start` 返回真”，任一失败记录 warning 并继续下一个计划，全部失败则该角色本月无动作（`action_mixin.py:74-124`）。
- **有限选择走统一框架。** 当决策空间是枚举时使用 `SingleChoiceRequest` + `resolve_single_choice()`：模型返回选项 `key`，`normalize_choice_key()` 校验，非法或异常按 `FallbackPolicy` 兜底，并记录决策来源为 `LLM / FALLBACK / PLAYER_ROLEPLAY`（`src/systems/single_choice/engine.py:14-147`）。互动动作对方响应、宗门招募、机缘换装、世界秘密公开都走此框架。
- **宏观 AI 同样受白名单约束。** 宗门每 3 年由 `SectDecider` 让 LLM 产出宣战/求和/招募/逐出/奖励/支援计划，解析时只保留出现在 `SectDecisionContext` 中的合法宗门 ID 与角色 ID；LLM 失败或不可用时 `plan=None`，执行流程退回默认规则（`src/classes/sect_decider.py:65-141,197-245`）。与其配套的 [月度相位管线与事件记忆](2026-12-17-monthly-phase-pipeline-and-event-memory.md) 保证这些决策只在固定时点消费。

## Alternatives considered

- **让 LLM 通过 function calling / 多轮工具循环自主规划与调用动作。** 这是业界 Agent 的主流做法，能表达条件分支、观察结果后再决策，理论上策略更灵活。项目在 README 的“远期展望”中仍把“Skill agent 化，修士自行规划、分析、调用工具、决策”列为未完成项（`README.md:393-398`）。当前被否的原因：一次决策要覆盖每名角色每月，多轮工具循环会把 token 与延迟放大数倍，且工具参数仍需要服务端校验；把“选动作”压成单次 JSON + 渲染好的状态摘要，在本项目小规模（默认 9 名初始 NPC）下成本可控且行为可预测。
- **把动作名称与参数说明写成自由文本，让模型自然语言回复再由代码解析。** 优点是对模型更友好、prompt 更短；但输出格式不稳定，解析需要额外的规则或第二个模型，且难以保证参数落在合法集合内。项目选择“动作清单 JSON + 动态候选 + JSON5 解析重试”换取可机械校验的结构化输出，并用 `ai.max_parse_retries=3` 容忍偶发格式错误（`src/utils/llm/client.py:437-458`、`static/config.yml:34-35`）。
- **让 LLM 直接修改世界数值或生成任意效果。** 项目在多个位置明确拒绝：世界设定重写只改展示文本，spec 的非目标列明“不修改功法属性/品阶/条件、不修改兵器类型/境界/价格/效果、不让 LLM 直接写入存档或运行时对象”（`docs/specs/world-lore-rewrite-pipeline.md:33-70`）；玩家自定义内容也只允许白名单效果键与标量值，禁止 `avatar.` 与 `eval(`（`src/server/services/custom_content_service.py:247-282`）。这牺牲了“模型自由创造规则”的想象力，但换来了数值平衡与可测试性。

## Consequences

- **收益**：世界状态的每一次写入都由可审计的规则代码完成；LLM 的任何输出在结构、参数合法性或选手合法性上失败时都会安全降级（跳过、fallback 或空动作），不会中断模拟。动作注册表使新增玩法只需加类与文案，不改主循环。
- **代价与已知上限**：没有工具调用与反思闭环，计划被 `can_start` 拒绝的原因只写日志、不回灌模型，角色可能在连续回合里反复提出无效动作而“发呆”（`action_mixin.py:99-116`）；一次决策只能排固定动作链，无法表达“如果对方拒绝就改做 X”的条件分支（互动响应靠 `MutualAction` 的异步任务与下月结果补齐）。参数以显示名而非稳定 ID 传递，候选超过 20 条会被截断。
- **重访信号**：当单局 NPC 规模扩大到数百名以上、或需要角色表达复杂条件策略时，单次 JSON 的 token 成本与表达力都会成为瓶颈，应评估引入受限 tool-calling（工具参数仍走现有 `can_start` 校验）或分层规划器；在此之前，保持“提案—裁决”边界不变。

## Verification

- `src/classes/action/param_options.py:15` 的 `MAX_PARAM_OPTIONS=20` 与 `src/classes/actions.py:39-52` 的 `can_possibly_start()` 过滤共同决定发给模型的合法动作空间。
- `tests/test_action_param_options.py`、`tests/test_action_can_possibly_start.py` 等测试（`tests/` 目录共 164 个 Python 测试文件）覆盖动作参数候选与启动条件；`src/systems/single_choice/` 的 fallback 行为由 `tests/` 下相关单测约束。
- 2026-12-17 检索确认 `RelationResolver.resolve_pair` 之外的 AI 入口均经由 `call_llm_with_task_name` 或 `call_llm_with_template`，没有绕过统一网关直接写世界的路径（详见 [被否路线：LLM 自动改写身份关系](../../rejected/architecture/2026-12-17-llm-auto-identity-relation-rewrite.md)）。
