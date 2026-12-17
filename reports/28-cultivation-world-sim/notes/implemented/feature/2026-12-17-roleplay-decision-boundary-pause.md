# Agent Note: 角色扮演的“决策边界暂停”与 runtime 状态不入存档

Status: implemented

## Problem

玩家在“天道”视角下观察世界时，有时想临时接管某个修士做几次决定，甚至亲自与另一个角色对话。最直接的实现是新增一套“个人模式”模拟器，让玩家扮演的角色走另一条执行链；但这会带来两套动作调度、两套存档、两套 UI 状态，长期必然分叉。另一个难点是：模拟循环是持续运行的异步后台任务，玩家输入却来自零散的 HTTP 请求——如何在不打断正在执行的动作链、不与其他写命令竞态的前提下，把决定权交给玩家，并在玩家离开后平滑交还 AI？

## Decision

项目把扮演定义为“**上帝视角下的单角色接管，只在决策边界暂停**”，接管状态完全属于 runtime 会话，不属于世界存档。

- **端口-适配器：领域层通过 `DecisionBoundaryGateway` 询问服务器。** `src/sim/runtime_capabilities.py:18-27` 定义协议（`get_controlled_avatar_id / controls_avatar / before_ai_decision / begin_conversation`），`RuntimeDecisionBoundaryGateway` 仅依赖 session 字典形状，不感知 HTTP/LLM/DTO（`runtime_capabilities.py:28-124`）。相位 4 开头调用 `gateway.before_ai_decision(world)`，并从批量 LLM 决策列表中排除被控角色（`src/sim/simulator_engine/phases/actions.py:11-27`）。
- **只在“需要新动作/有限选择/对话”三个边界暂停。** 被控角色若有 `current_action` 或 `plans` 则继续运行（`CONTINUE`）；一旦空闲，`before_ai_decision` 把 session 置为 `awaiting_decision`、写入 `pending_request`、`runtime.set_roleplay_auto_paused(True)` 并返回 `WAITING_FOR_PLAYER`，后台循环因 `is_effectively_paused()` 而在后续 tick 跳过 step（`runtime_capabilities.py:50-79`、`src/server/runtime/session.py:195-217`）。有限选择场景（被表白、被邀请、宗门招人等）在 `resolve_single_choice()` 里检查目标是否被玩家控制，是则创建 `asyncio.Future` 挂起等待玩家提交选项（`src/systems/single_choice/engine.py:92-139`）。
- **自然语言指令经 LLM 翻译为合法动作链，prepare/commit 两段式不持锁做 IO。** `submit_roleplay_decision()` 先 `run_mutation(_prepare_roleplay_decision)` 校验状态、写入 `player_command` 到 prompt 上下文并置 `submitting`，释放世界锁后 `await call_llm_with_task_name("action_decision", ai.txt, prepared["info"])`，再 `run_mutation(_commit_roleplay_decision)` 解析动作链写入 `planned_actions` 并恢复 `observing`；LLM 异常时回滚到 `awaiting_decision`（`src/server/services/roleplay_service.py:293-413,416-440`）。`action_decision` 模板本就保留 `player_command` 字段，扮演只是把它填成玩家输入（`static/locales/zh-CN/templates/ai.txt:18-19,31`、`src/classes/ai.py:73`）。
- **对话依附 `Conversation` 动作，原文只进 runtime，结束时落摘要。** 接受攀谈后目标入队 `Conversation` 动作；玩家一侧输入消息、目标角色由 `roleplay_conversation_turn` 模板生成回复，历史仅取最近 12 条（`src/server/services/roleplay_conversation_service.py:10-62`）；消息保存在 `session["conversation_session"]["messages"]` 与 `pending_request.messages`，结束对话时调用 `roleplay_conversation_summary` 生成 `{summary, relation_hint, story_hint}` 并存入 session，解除自动暂停（`src/server/services/roleplay_service.py:521-574,644-712`）。同一套状态机也服务于 `Conversation` 动作的 AI 对话（`src/classes/mutual_action/conversation.py:134-187`）。
- **runtime 状态显式排除在存档之外。** `pending_request`、`conversation_session`、`interaction_history`（上限 24 条）全部在 `game_instance["roleplay_session"]`；`clear_roleplay_session()` 会取消未完成的 choice Future 并重置状态，`reset_to_idle / mark_pending_initialization / clear_roleplay_session` 在开局、读档、重置、初始化时调用（`src/server/runtime/session.py:123-202,240-250`、`src/server/services/roleplay_service.py:110-112`）。`AGENTS.md` 硬约束 34 规定这些状态不得写入存档且必须在 load/reinit/reset/start 后清空。
- **状态机与校验集中。** `roleplay_state_machine.py` 统一 `ensure_no_pending_request / require_controlled_avatar / require_status / require_pending_request` 与 `set_observing / set_waiting_decision / set_awaiting_choice / set_conversing / set_submitting`，同一时刻只允许一个 pending request、一个被控角色（`roleplay_state_machine.py:12-180`、`roleplay_service.py:261-281`）。

## Alternatives considered

- **独立“个人模式”模拟器（玩家角色走另一条执行链）。** 直觉上最清晰：玩家控制角色不入 AI 调度，自己读输入、自己生成事件。其最强论点是隔离彻底、无需在相位里加判断。被否的原因：会产生双套动作/存档/事件/UI 逻辑，与“扮演只是上帝视角下的一次接管”冲突；`AGENTS.md` 硬约束 33 明确要求不要再把“个人模式”和“上帝模式”分成两套系统。最终选择在同一个相位 4 的决策边界做分流，被控角色只是跳过批量 LLM、等待玩家指令。
- **在任意时刻打断当前动作链、由玩家随时接管操作。** 更像动作游戏，玩家随时可改主意、即时控制角色移动与战斗。被否的原因：动作在 `step()` 内推进且带有跨步状态（如 `MutualAction` 的异步响应 Task、`Breakthrough` 的结果缓存），中途打断会让 action 内部状态与事件链不一致；只在“需要下一个动作/有限选择/对话”的边界暂停，世界状态与动作实例都处于稳定点。代价是玩家需等当前动作结束才能下新指令（`runtime_capabilities.py:65-66`）。
- **把对话原文直接写进事件流/长期记忆。** 简单直接，对话内容可被后续 prompt 引用。其最强论点是连贯性强、无需摘要与提示字段。被否的原因：长聊天记录会迅速撑爆 prompt 与事件表，且玩家可自由输入任何内容，直接入事实记忆会污染世界事实（spec 规定原始聊天记录不进存档、只以 summary 落地）。改为“LLM 结束对话时摘要 + `relation_hint/story_hint` 供故事与关系后续使用”（`roleplay_conversation_service.py:88-127`）。
- **在 LLM 请求期间持有世界 mutation 锁。** 实现更简单，状态不会被其他命令改动。被否的原因：一次 LLM 调用可达数十秒，持锁会让暂停/存档/其他命令全部阻塞；采用 prepare（持锁改状态）→ LLM（不持锁）→ commit（持锁提交）三段式，异常路径显式回滚（`roleplay_service.py:416-440,589-617,686-712`）。

## Consequences

- **收益**：玩家可以随时“附身”任一角色做几次决策或对话，不必切换模式或重开；AI 与其他玩家命令共享同一相位管线与校验，动作合法性仍由 `can_start` 把关；对话原文不污染事件库，摘要与提示保留叙事钩子；runtime/存档边界清晰，读档不会把上一次扮演的挂起状态复活。
- **代价与已知上限**：只在三个边界暂停，玩家无法中途取消正在进行的动作；同时只能控制一个角色、一个 pending request；`conversation_session` 只在 runtime 保留 24 条互动历史，进程重启或读档即丢失；prepare 之后若进程崩溃，会话可能停在 `submitting`，需要依赖重启/读档恢复（内存状态无持久化）；`roleplay_conversation_turn/summary` 未在 `llm.default_modes` 中配置，默认走 NORMAL 档模型；多处处理函数（`_prepare_* / _commit_*`）共享 session 字典结构，字段约定散落在字符串 key 上。
- **重访信号**：若需要“多人各控一个角色”“随时打断动作”“跨读档保留对话进度”，需要把会话状态从内存字典升级为显式状态对象与可恢复日志，并重新评估“只在决策边界暂停”的约定；若玩家对话量很大，应给摘要加长度上限与增量摘要（当前每次结束才摘要一次）。

## Verification

- `docs/specs/avatar-roleplay-mode.md`（1308 行）记录三期设计与不变量；`docs/specs/single-choice-unified-framework.md:110-160` 记录角色扮演引入的“来源固定/立刻返回/无 continuation”三大限制如何驱动 `single_choice` 重构。
- `src/server/services/roleplay_state_machine.py:164-180` 的 `set_submitting / require_status / require_controlled_avatar / require_pending_request` 构成状态迁移门禁。
- `src/server/api/public_v1/command.py:86-115` 定义扮演命令 DTO（`RoleplayStart/Stop/SubmitDecision/SubmitChoice/ConversationSend/ConversationEnd`），`command.py:300-369` 路由到 `roleplay_command_service`。
- 2026-12-17 阅读 `src/server/services/roleplay_service.py:1-712` 全文确认：决策、选择、对话三条路径均为“prepare 持锁 → LLM 锁外 → commit 持锁”，异常走 `_restore_*` 回滚；结束对话只写 session 与返回摘要，不写事件库。
