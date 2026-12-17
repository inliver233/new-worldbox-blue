# Agent Note: 规则模拟测试模式与统一 LLM 网关 fallback

Status: implemented

## Problem

这个模拟器的初始化与常态循环几乎处处依赖 LLM：角色决策、长期目标、身世、绰号、关系微调、小事件、宗门决策、世界设定重写、自定义内容、扮演对话。开发、集成测试、演示与回归验证时，如果必须配置真实 API Key 并承担网络延迟与费用，测试既脆弱又昂贵；如果简单地在单测里逐个 mock，又无法验证“从开局到持续 tick、存档读档、WebSocket 推送”的完整链路。系统需要一种**整局运行语义**：可以完整启动并持续运行世界，但绝不访问任何 LLM 服务；同时不能把正常模式的调用链、错误处理与配置语义改坏。

## Decision

项目提供 `RunConfig.test_mode` 单局字段与统一 LLM 网关内的“按任务确定性 fallback”，二者配合形成规则模拟测试模式。

- **测试模式是单局语义，不是全局开关。** `NewGameDefaults / RunConfig` 包含 `test_mode: bool = False`（`src/config/settings_schema.py:85-93`），随 `world.run_config_snapshot` 写入存档并在读档后恢复。运行期状态用 `ContextVar`（`llm_test_mode_scope`）传播，`is_world_test_mode(world)` 从 `run_config_snapshot` 读取；后台循环每步都包在 `with llm_test_mode_scope(is_world_test_mode(world)):` 中（`src/utils/llm/runtime_mode.py:12-28`、`src/server/loop/runner.py:55-57`），初始化同样包在 scope 中（`src/server/init_flow.py:218`）。
- **统一入口短路，绝不触网。** `call_llm_with_task_name(task_name, template_path, infos)` 在测试模式开启时直接返回 `resolve_test_mode_task(task_name, infos)`，不读取模板、不查模型配置、不发网络请求；裸调用 `call_llm()` 则直接抛 `TestModeLLMUnavailable("raw_llm_call")`（`src/utils/llm/client.py:413-419,473-496`）。
- **每个任务有结构合法、业务可消费的确定性 fallback。** `test_mode_fallbacks.py` 为 16 个任务注册返回：`action_decision` 返回空动作链与 `emotion_calm`；`backstory`/`long_term_objective`/`nickname`/`story_teller` 返回空字符串；`relation_delta` 返回 0/0；`relation_resolver` 返回 `{"changed": False}`；`sect_thinker` 返回空文本；`sect_decider / interaction_feedback / fate_revelation / random_minor_event` 返回 `{}`；`world_lore_*` 抛 `TestModeLLMUnavailable`；`custom_content_generation / roleplay_conversation_turn / roleplay_conversation_summary` 抛不可用；未注册任务抛 `TestModeUnsupportedLLMTask`，失败封闭（`src/utils/llm/test_mode_fallbacks.py:35-77`）。
- **初始化与业务侧显式配合。** 世界设定重写在测试模式下直接写入快照并跳过 LLM（`src/server/init_flow.py:43-46`）；自定义内容生成命令在测试模式返回 400 `TEST_MODE_LLM_UNAVAILABLE`（`src/server/services/game_command_service.py:243-252`）；初始化收尾时不启动 LLM 连通性检测任务（`init_flow.py:296-309`）；发布接口 `/api/v1/command/roleplay/*` 在测试模式通过统一网关得到 fallback 或明确错误。
- **正常模式行为保持不变。** 非测试模式下 `call_llm_with_task_name` 照常按 `get_task_mode(task)` 选 NORMAL/FAST 配置、按 `ai.max_parse_retries=3` 重试 JSON 解析、按全局信号量控并发并分类错误（`client.py:281-496`、`src/utils/llm/config.py:61-85`）。测试模式不改变这些路径，只在其入口处短路。

## Alternatives considered

- **在 pytest 里逐个 `patch` LLM 调用点（仓库 `tests/conftest.py` 的 `mock_llm_managers` 已做此事）。** 这是最传统、零产品代码侵入的方案，单测层面可行。其最强论点是简单直接、不改生产路径。被否/不足以覆盖的原因：mock 只在测试进程内有效，无法支持“玩家在界面勾选后整局离线试玩/演示”，也无法覆盖初始化、后台循环、WebSocket、存档读档等跨进程/长链路场景；同时新增 LLM 调用点如果忘了 mock 就会偷偷联网，而统一入口的“未知任务失败封闭”能机械阻止这种情况。
- **在 `LLMClient` 里做全局 `dry_run` 开关或让请求失败后静默返回 `{}`。** 实现最短，但 spec 明确把它列为非目标：同一进程内不同世界的语义会互相污染（全局开关），且“失败即 `{}`”会掩盖解析错误、让正常模式下的异常处理变形，业务层拿到的空对象也不一定满足各自的解析契约（`docs/specs/rule-based-test-mode.md:30-70`）。最终选择“单局字段 + 按任务注册的合法 fallback + 未知任务抛错”而非通用空对象。
- **维护第二套“无 LLM 模拟器”或第二套存档格式。** 好处是测试模式绝对隔离、逻辑简单；代价是双倍代码与行为漂移，测试通过不代表真实路径可用。被否：spec 非目标明确“不引入第二套模拟器、第二套存档格式或第二套角色决策系统”（`docs/specs/rule-based-test-mode.md:36-42`），测试模式复用同一套相位、动作、事件、存档与 WebSocket，只替换 LLM 返回。

## Consequences

- **收益**：开发、CI 与演示可以零成本跑通开局→tick→存档→读档全链路；新任务若未注册 fallback 会立刻失败封闭，形成“新增 LLM 任务必须显式考虑测试模式”的强制约束；正常模式路径不被污染。
- **代价与已知上限**：fallback 只保证结构合法，不保证玩法体验（`action_decision` 返回空动作链，测试模式下角色不会自主行动，世界变化主要来自随机事件与宏观相位）；每个新增 task 都要手动在 `test_mode_fallbacks.py` 与 `config.yml` 注册，漏注册会导致测试模式报错（这是有意的）；`call_llm_with_template` 直调（拍卖会 `auction.py:102`、`sect_random_event.py:126`）绕过 `call_llm_with_task_name`，这两处靠调用方自行 `is_test_mode_enabled()` 检查兜底，属于需要盯住的旁路；`test_mode` 不固定 `random` 种子（`src/` 内无 `random.seed`/`Random(` 调用），同一存档重跑仍不确定。
- **重访信号**：当 LLM 调用点从 16 个任务扩展到大量新入口、或出现多次绕过 `call_llm_with_task_name` 的直调时，应把“任务名注册表”做成 CI 校验（配置/调用/fallback 三处双向核对），并禁止 `call_llm_with_template` 不带任务名使用。

## Verification

- `tests/test_llm_test_mode.py:12-41` 断言：任务调用在测试模式下命中 fallback 且 provider 未被 await；未知任务抛 `TestModeUnsupportedLLMTask` 且不触网；裸 `call_llm` 抛 `TestModeLLMUnavailable`；scope 退出后状态复位。
- `docs/specs/rule-based-test-mode.md:8-70` 记录不变量：任何 provider 网络函数不得被调用、未知任务不得回退正常路径、测试模式状态来自当前 world 的 `run_config_snapshot`、读档后保持原模式。
- `AGENTS.md §3.2` 硬约束第 15 条要求新增 LLM task 必须在 `test_mode_fallbacks.py` 注册可解析的规则 fallback，或在领域入口显式受控拒绝；未知 task 必须失败封闭，不得回退真实 provider。
- 2026-12-17 检索确认 16 个注册任务与 `call_llm_with_task_name` 调用点基本对齐，另发现 `config.yml:18` 的 `history_influence` 与 `config.yml:14` 的 `relation_resolver` 属于无调用点/死路径（见 [被否路线](../../rejected/architecture/2026-12-17-llm-auto-identity-relation-rewrite.md)）。
