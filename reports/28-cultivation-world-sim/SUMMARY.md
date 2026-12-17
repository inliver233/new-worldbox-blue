# 28-cultivation-world-sim 精炼摘要

- 项目：Cultivation World Simulator（修仙世界模拟器） | 来源：https://github.com/4thfever/cultivation-world-simulator | commit：`471fe745`（v4.2.1，2026-08-16） | 许可证：CC BY-NC-SA 4.0（非商用，代码/素材不可直接照抄）
- 技术栈：Python 3.10+（FastAPI + uvicorn + asyncio + 原生 urllib + SQLite）后端；Vue 3 + TypeScript + Pinia + PixiJS(vue3-pixi) + Naive UI 前端；数据用 `static/config.yml` + 30 余张 CSV + 6 语言 `.po`/模板；Electron 桌面与 Docker 部署 | 规模：3618 文件（`.py` 602、`.png` 1601、`.po` 534、`.vue` 85、`.ts` 194）；`src/` 376 个 py 共 51,293 行，`tests/` 164 个 py 共 32,126 行
- 架构范式：数据驱动 OOP + Mixin + 注册表 + 固定顺序的月度相位管线（非 ECS/Actor）；LLM 负责提案与叙事，规则负责裁决与数值
- 一句话定位：天道（上帝）视角的修仙世界模拟器——每个修士是独立 LLM Agent，每月按结构化 JSON 选择动作/参数，所有合法性、战斗、修炼、宗门、经济、生死与事件记忆由确定性代码结算；LLM 只做“从合法选项中选”和“事后写故事”
- 成熟度：活跃（README 功能清单几乎全勾选；有完整测试、Docker、Epic/Steam/GitHub 打包、6 语 i18n；仅“飞升/开宗立派/历史小说化/Skill agent 化”列为远期未做，`README.md:393-398`）

## 五大精华
1. **LLM 只提案、规则做裁决**：每个空闲角色每轮一次 prompt（`ai.txt`）返回 `thinking/emotion/short_term_objective/action_name_params_pairs`；动作清单先用 `can_possibly_start()` 剔除不可能项，参数由 `param_options` 按当前状态给合法候选（≤20），提交时 `commit_next_plan` 再以 `can_start` 校验，失败只丢计划不崩世界（`src/classes/ai.py:50-120`、`actions.py:22-58`、`action/param_options.py:12-40`、`core/avatar/action_mixin.py:74-124`）。
2. **29 相位月度管线 + 单步快照 + 可中断**：`SimulationPhaseRunner` 顺序执行 29 个相位并自动 await，每相位后检查 reset；`SimulationStepContext` 每步抓一次 `living_avatars` 快照并收集事件；`finalize_step` 去重、补观察者、入库、月份 +1（`simulator_engine/phase_registry.py:135-165`、`phase_runner.py:29-43`、`context.py:11-40`、`finalizer.py:16-56`）。
3. **事实事件 / 小故事分离的双层记忆**：`Event(is_major, is_story)`；`StoryEventService` 按 `StoryEventKind` 概率（0.08–1.0，聚会固定 1.0）调用 `StoryTeller` 扩写，故事 `is_story=True` 不进长期记忆（`story_event_service.py:16-152`、`config.yml:110-122`、`docs/specs/story-event-system.md`）。
4. **SQLite 事件表 + 观察者传播**：`events/event_avatars/event_sects/event_observations` 四表 + 复合游标分页；重大事件只向 1 跳亲密关系（父母/子女/道侣 90、义兄弟/师徒 70）追加观察，读取时按观察者视角重写文本（如“你得知 X 被 Y 所杀”）；击杀让亲友对凶手 -70/-90（`classes/event_storage.py:91-150,178-263`、`close_relation_event_service.py:15-105`、`event_renderer.py:10-42`）。
5. **统一 LLM 网关 + 规则测试模式**：`call_llm_with_task_name` 统一任务分档（normal/fast）、全局信号量（默认 10，1–50）、`asyncio.to_thread(urllib)`、`json5` 解析重试 3 次；`RunConfig.test_mode` 下每任务返回确定性 fallback、未知任务失败封闭、绝不触网（`utils/llm/client.py:281-496`、`test_mode_fallbacks.py:35-77`、`docs/specs/rule-based-test-mode.md`）。

## 可复用设计 Top 5（Must/Should）
- [Must] **动作注册表 + 声明式元数据**：动作类声明 `PARAMS/PARAM_OPTION_SOURCES/IS_MAJOR/COOLDOWN` 并用 `@register_action(actual=True)` 注册，新增玩法不改主循环（`src/classes/action/action.py:47-283`、`action/registry.py:5-57`）。
- [Must] **有限选择统一框架**：`SingleChoiceRequest/Response` 把“LLM/fallback/玩家接管”三种来源从业务场景抽离（`src/systems/single_choice/engine.py:14-147`）。
- [Must] **关系双轨 + LLM 增量钳制**：friendliness（阈值 + 10 迟滞 + 12 月冷却 + 年度回归）与身份关系分离；LLM delta 强制 [-6,6]，身份由动作写入（`relation_delta_service.py:49-81`、`relations.py:69-141`、`config.yml:147-216`）。
- [Must] **背景板 NPC 零 LLM 事件层**：CSV 预写凡人场景，按区域/见证/动作回声触发并受月上限约束，只产事件不改状态（`background_npc/service.py:30-99`、`config.yml:94-101`）。
- [Should] **角色扮演决策边界暂停**：`DecisionBoundaryGateway` 只在空闲待决策/有限选择/对话三个边界自动暂停世界；prepare（持锁）→LLM（不持锁）→commit（持锁）；runtime 状态不入存档，对话只留摘要（`sim/runtime_capabilities.py:50-79`、`server/services/roleplay_service.py:293-413,644-712`）。

## 避坑与不要照抄 Top 3
- **死代码/死配置与空壳相位**：`RelationResolver`（`relation_resolver.py`）在 `src/` 零调用但测试 `tests/conftest.py:257` 仍 mock 它，`config.yml:14` 仍配档位，`config.yml:18` 的 `history_influence` 无调用点，`phase_handle_interactions` 是空函数（`phases/social.py:7-14`）却仍占相位 9/26——配置/模板/mock 造成“仍在运行”假象。
- **互动动作 Task 不取消**：`MutualAction.step()` 用 `loop.create_task` 发起响应 LLM 并跨月轮询（`mutual_action.py:358-388`），抢占/死亡/读档时 `preempt_avatar` 只清 `current_action` 无 `cancel()`，留下孤儿任务；参数以显示名传递（`_avatar_options` 的 value 是角色名，候选截断 20 条）。
- **全局静态对象被原地改写**：`world_lore_rewrite/apply.py:15-60` 直接改 `sects_by_id/techniques_by_id/...` 全局表，靠单进程单局 + `world_lore_snapshot` 兜底；多局并存会互相污染。另 `RelationDeltaService.TEMPLATE_PATH` 在 import 时绑定（`relation_delta_service.py:25`），切语言后可能失效。

## 独特亮点（其他项目没有的）
- 把“修仙境界/灵根/功法品阶/宗门道统/绰号/命格/外挂/天劫/阵法/蛊/世界秘密”做成完整数据驱动领域模型，且默认规模极小（9 NPC、3 宗门、84×60 网格）却打通了从出生、修炼、结缘、宗门战争到死亡墓碑 POI 的全生命周期。
- 开局“世界观文本 → 分块重写全部地名/宗门/功法/装备描述”的管线：带 240s 总预算、60s 单任务、数量/ID 完整性强校验、禁用机制词表、逐块 fallback（`world_lore_rewrite/`），把 LLM 叙事自由度限制在展示层。
- 事件“观察者视角”传播：同一件大事不同亲友看到不同措辞，NPC 记忆是“角色所知”而非上帝全知。
- `RunConfig.test_mode` 是完整可运行的整局语义（从开局到 tick 到存档读档），不是单测 mock。

## 对自研 WorldBox-like 的关键启示（≤5 条）
1. **把 AI 决策做成“低频提案 + 规则裁决”**：单位日常行为由规则状态机驱动，每 N 回合（或关键节点）才用 LLM 从“动态合法动作清单 + 动态参数候选”里选；提交前一定二次校验并安全降级。
2. **世界事件用 append-only 表 + 传播规则**：区分事实与叙事、按关系/视野投影出每个角色的“所知记忆”，而不是给每个实体复制一份记忆数组。
3. **时间推进用显式相位表 + 单步快照 + 单锁串行**：LLM 并发放在相位内部，世界写入统一在 finalize 落库；所有外部命令与 step 共用一把 mutation 锁。
4. **成本治理内建于网关**：统一 `call_task(task, template, ...)` 管任务档位、并发信号量、解析重试、超时与确定性 fallback；对高频路人不调 LLM，改用“背景板 NPC”模板事件层。
5. **扮演/上帝干预走“有限决策 + 决策边界暂停”**：玩家接管单角色时复用同一个动作空间与校验，runtime 会话不入存档；LLM IO 期间不持世界锁。

## 局限与未验证项
- 不是元胞自动机/地理沙盒：无程序化地形、天气、流体、生态循环；地图是 3 张固定预设 + 全量快照（`docs/map-design-notes.md`）。战斗为一击摘要式公式，无走位/技能。
- 无工具调用、无反思闭环、无确定性种子/回放；同月事件在 finalize 才入库，因果延迟一个月；传播仅 1 跳。
- 规模上限由 LLM 预算决定：每角色每轮独立请求；默认 9 NPC/3 宗门的小尺度假设下才成立。
- 未运行仓库代码与测试；未通读 `src/classes/action/` 多数动作、`gathering/` 结算、`avatar_init/` 约束规划、`effect/`、前端 Vue 组件、Docker/桌面打包；LLM 实际输出质量与成本未实测。详见 `READING_LOG.md` 与 `APPENDIX.md §G`。

## 关键源码路径
- `src/sim/simulator_engine/phase_registry.py:135-165` — 29 相位顺序表
- `src/sim/simulator_engine/phases/actions.py:11-102` — 决策对象筛选、提交、补跑
- `src/classes/ai.py:50-120` — 单次 JSON 决策与解析容错
- `src/classes/core/avatar/prompt_context.py:9-120` — 结构化状态注入
- `src/classes/action/action.py:47-283` + `action/param_options.py:12-40` — 动作框架与动态参数
- `src/utils/llm/client.py:281-496` — LLM 网关（信号量/重试/测试模式）
- `src/classes/event_storage.py:91-150,178-263` — 事件/观察者 SQLite schema 与写入
- `src/classes/close_relation_event_service.py:15-105` + `event_renderer.py:10-42` — 传播与视角改写
- `src/classes/sect_decider.py:65-245` — 宗门 LLM 决策 + ID 白名单
- `src/systems/battle.py:20-184` — 战斗公式
- `src/systems/world_lore_rewrite/runner.py:31-148` + `validation.py:73-115` — 设定分块重写/校验/回退
- `src/server/services/roleplay_service.py:293-413,644-712` — 扮演决策与对话
- `src/sim/save/sections/save_sections.py:33-152` + `load_restore.py:11-30` — 存档 section 与读档顺序

## 置信度与推荐精读指数
- 置信度：高（核心 40+ 源文件全文精读、100 行逐文件台账、所有关键结论带 `路径:行号`，并对死代码/死配置做了 `rg` 验证；仅未运行代码与未读前端组件，推断已标注） | 精读指数：★★★★☆ | 原文报告：`reports/28-cultivation-world-sim/REPORT.md`（约 14,700 中文字）；配套 `ESSENCE.md`（12 条）、`APPENDIX.md`、`READING_LOG.md`、`notes/`（5 篇 Agent Note）。
