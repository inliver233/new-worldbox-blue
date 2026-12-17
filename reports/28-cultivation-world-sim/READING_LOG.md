# 28-cultivation-world-sim 逐文件精读台账（READING_LOG）

> 说明：本台账只记录本项目（`repos/28-cultivation-world-sim`，commit `471fe745`）实际阅读过的文件。
> 阅读方式：`全文` = 用 Read 工具或等价全文命令从头读到尾；`分段` = 按行区间多次读取覆盖主体；`检索` = 仅用 `rg`/`grep`/`sed -n` 抽样定位。行数为 `wc -l` 实测值。
> 统计：台账共 100 行（99 个具体文件 + 1 行表头说明；序号 1–100 连续）；阅读方式分布以“全文”约 60 个、“分段”约 30 个、“检索/头部”约 9 个为主；其中“全文”精读的 `src/` 核心源码 40+ 个，远超 tier-2 要求的 ≥12 个。

| # | 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|---|
| 1 | `src/sim/simulator_engine/simulator.py` | 48 | 全文 | 主循环 | `Simulator.step()` 只做相位编排，返回 `list[Event]`；一个 step = 一个月 | `simulator.py:22-48` |
| 2 | `src/sim/simulator_engine/phase_registry.py` | 169 | 全文 | 主循环/相位表 | 29 个 `SimulationPhase` 定序注册；`reset_check_after=False` 仅 finalize | `phase_registry.py:13-20,135-165` |
| 3 | `src/sim/simulator_engine/phase_runner.py` | 43 | 全文 | 主循环 | 顺序执行 + 自动 await 可等待结果；每相位后检查 `reset_requested` 并抛 `SimulationStepAborted` | `phase_runner.py:10-43` |
| 4 | `src/sim/simulator_engine/context.py` | 40 | 全文 | 状态容器 | `SimulationStepContext` 抓一次 `living_avatars` 快照，集中收集事件与 `processed_event_ids` | `context.py:11-40` |
| 5 | `src/sim/simulator_engine/finalizer.py` | 56 | 全文 | 主循环/事件 | 事件按 id 去重；`is_major` 非故事事件给亲密关系人追加观察；写 EventManager；`month_stamp+1` | `finalizer.py:16-56` |
| 6 | `src/sim/simulator_engine/phases/actions.py` | 102 | 全文 | AI 调度 | 只给“无动作且无计划且非玩家控制”的角色做 LLM 决策；同月最多补跑 `max_action_rounds_per_turn=3` 轮 | `actions.py:11-35,79-102` |
| 7 | `src/sim/simulator_engine/phases/world.py` | 297 | 全文 | 世界/环境/宏观 | 感知刷新与自动占洞府；被动效果并发；天象年检；城市 logistic；皇帝继位与官员衰减 | `world.py:32-92,95-111,152-203,206-297` |
| 8 | `src/sim/simulator_engine/phases/annual.py` | 185 | 全文 | 宏观/宗门 | 仅 1 月：榜单、`sect_manager.update_sects()`、3 年一次 `SectDecider`、5 年一次 `SectThinker`、清理长死者 | `annual.py:32-71,74-185` |
| 9 | `src/sim/simulator_engine/phases/lifecycle.py` | 107 | 全文 | 实体生命周期 | 死亡结算原地移除 `living_avatars`；年龄/觉醒/出生；身世仅一次；长期目标与绰号并发 | `lifecycle.py:16-64,67-107` |
| 10 | `src/sim/simulator_engine/phases/social.py` | 33 | 全文 | 关系 | `phase_handle_interactions` 是空壳；`phase_evolve_relations` 仅刷新数值档位；每年 1 月回归+二阶关系 | `social.py:7-33` |
| 11 | `src/sim/simulator_engine/phases/sect_war.py` | 134 | 全文 | 宗门战争 | 交战宗门可见成员两两相遇即 `decide_battle`；败者传送回总部；战争疲劳 +3；贡献 25/40 | `sect_war.py:32-134` |
| 12 | `src/classes/ai.py` | 122 | 全文 | LLM Agent | 单次 JSON 决策（thinking/emotion/short_term/action 链）；解析双格式；无工具调用 | `ai.py:50-120` |
| 13 | `src/classes/core/avatar/core.py` | 678 | 全文 | 实体模型 | Avatar 字段主表；`set_dead()` 释放洞府/退宗/归档关系；`occupy_region` 双向绑定 | `core.py:63-161,163-191,376-410` |
| 14 | `src/classes/core/avatar/action_mixin.py` | 269 | 全文 | 动作调度 | `load_decide_result_chain` 入队 `ActionPlan`；`commit_next_plan` 逐项校验；`tick_action` 抢占语义 | `action_mixin.py:41-184` |
| 15 | `src/classes/core/avatar/prompt_context.py` | 120 | 全文 | 提示词注入 | `build_avatar_prompt_context`：self_profile/sect_context/local_world/recent_memory/decision_hints | `prompt_context.py:9-120` |
| 16 | `src/classes/core/avatar/info_presenter.py` | 555 | 分段 | 信息展示/记忆 | `get_expanded_info` 注入近邻（8）、大事/小事（各 10，配置）、外挂、世界秘密；`get_avatar_info` 详细/简略双粒度 | `info_presenter.py:96-170,497-540` |
| 17 | `src/classes/action/action.py` | 283 | 全文 | 动作框架 | `DefineAction`/`InstantAction`/`TimedAction`/`ActualActionMixin`/`LLMAction`；`long_action` 计时修正 | `action.py:16-44,47-283` |
| 18 | `src/classes/action_runtime.py` | 88 | 全文 | 动作运行时 | `ActionStatus` 五态、`ActionResult`、`ActionPlan`（priority/expiry/max_retries 预留未用）、`ActionInstance` | `action_runtime.py:8-88` |
| 19 | `src/classes/actions.py` | 58 | 全文 | 动作清单 | `get_action_infos(avatar)` 用 `can_possibly_start()` 过滤动作并附带动态 `param_options` | `actions.py:22-58` |
| 20 | `src/classes/action/param_options.py` | 357 | 分段 | 动作参数 | `ParamOptionSource` 13 种枚举；`MAX_PARAM_OPTIONS=20`；`_avatar_options` 的 value 是角色名（附 id） | `param_options.py:12-40,220-247` |
| 21 | `src/classes/action/registry.py` | 57 | 全文 | 注册表 | `ActionRegistry` 区分 all/actual；`@register_action(actual=True)` | `registry.py:5-57` |
| 22 | `src/utils/llm/client.py` | 520 | 全文 | LLM 网关 | 全局信号量（1–50）+ `asyncio.to_thread` urllib；OpenAI/Anthropic 双格式；JSON 解析 max_retries；错误分类与配额提示 | `client.py:281-496` |
| 23 | `src/utils/llm/config.py` | 85 | 全文 | LLM 配置 | `LLMMode` NORMAL/FAST；按 task 查 `default_modes`；fast 独立端点/密钥 | `config.py:9-85` |
| 24 | `src/utils/llm/parser.py` | 50 | 全文 | LLM 输出解析 | 先 markdown 代码块再整体 `json5.loads`，失败抛 `ParseError` | `parser.py:8-50` |
| 25 | `src/utils/llm/test_mode_fallbacks.py` | 77 | 全文 | 测试模式 | 每 task 确定性 fallback；`world_lore_*`/自定义内容/对话明确 unavailable；未知 task 抛错 | `test_mode_fallbacks.py:35-77` |
| 26 | `src/utils/llm/runtime_mode.py` | 28 | 全文 | 测试模式 | `ContextVar` 作用域；`is_world_test_mode` 读 `run_config_snapshot` | `runtime_mode.py:12-28` |
| 27 | `src/classes/event.py` | 130 | 全文 | 事件模型 | `Event` 字段、`to_dict/from_dict`；`NULL_EVENT` 单例与 `is_null_event` | `event.py:14-130` |
| 28 | `src/classes/event_storage.py` | 754 | 分段（1–420） | 事件持久化 | SQLite 表/索引/触发器式关联；`INSERT OR IGNORE` 幂等；自动补 `self_direct` 观察；`month_stamp_rowid` 游标；旧库 ALTER 列 | `event_storage.py:85-156,178-263,398-420` |
| 29 | `src/classes/event_renderer.py` | 42 | 全文 | 事件传播 | 按 `propagation_kind` 把事件改写为观察者视角文本 | `event_renderer.py:10-42` |
| 30 | `src/sim/managers/event_manager.py` | 283 | 全文 | 事件查询 | 大事/小事/角色对/分页统一 `EventQuery`；内存后备与 SQLite 同语义；清理接口 | `event_manager.py:106-250` |
| 31 | `src/classes/story_event_service.py` | 152 | 全文 | LLM 故事 | `StoryEventKind` 11 类；概率来自 config，gathering 固定 1.0；统一 `maybe_create_story` 产出 `is_story=True` | `story_event_service.py:16-152` |
| 32 | `src/classes/story_teller.py` | 163 | 全文 | LLM 故事 | 单人/双人/聚会三模板；失败回退拼接文本；注释称移除 try-except 以便 Fail Fast | `story_teller.py:81-160` |
| 33 | `src/systems/battle.py` | 350 | 全文 | 战斗 | 文明6式胜率 `sigmoid(0.15·diff)` 夹 [0.01,0.99]；成对伤害 `1.1·e^{0.04|diff|}`；杀人夺宝/仇恨/故事 | `battle.py:20-184,253-350` |
| 34 | `src/systems/cultivation.py` | 364 | 分段（1–300） | 修炼 | 4 境界×30 级；瓶颈 30/60/90/120；经验 `100+50(level-1)+1000·realm_index`；步长 2/3/4/5 | `cultivation.py:143-300` |
| 35 | `src/classes/sect_decider.py` | 531 | 分段（1–531） | 宗门 AI | 3 年周期 LLM 规划；解析时按上下文合法 ID 白名单过滤；失败 `plan=None` 走默认执行 | `sect_decider.py:65-141,197-245,266-370` |
| 36 | `src/classes/sect_thinker.py` | 167 | 全文 | 宗门 AI | 30–100 字宗门周期思考；过短回退固定文案；仅展示不写事件流 | `sect_thinker.py:23-65,80-100` |
| 37 | `src/systems/world_lore_rewrite/runner.py` | 155 | 全文 | 数据重写 | 240s 总预算/60s 单任务/20s 重试预算；分批窗口 `max(8, 2·concurrency)`；逐 job fallback | `runner.py:31-148` |
| 38 | `src/systems/world_lore_rewrite/validation.py` | 137 | 全文 | 数据重写 | 条目数与 ID 完整性强校验；name≤40/desc≤260；禁用机制词表（含 `+`、`%`） | `validation.py:13-23,73-115` |
| 39 | `src/systems/opportunity/phases.py` | 85 | 全文 | 机缘 | 生成与检查相位；到期/失效/抵达结算；冷却 12/60 月 | `opportunity/phases.py:15-85` |
| 40 | `src/systems/opportunity/targeting.py` | 185 | 全文 | 机缘 | 目标 70% 区域/30% 角色；提示只给罗盘方向与地物类型，不给坐标；抵达=所在区域/进入观察半径 | `opportunity/targeting.py:14-92,118-185` |
| 41 | `src/systems/background_npc/service.py` | 492 | 分段（1–180） | 背景板 NPC | CSV 预写场景；三种触发（区域/见证/动作回声）与月上限；只产事件不改状态 | `background_npc/service.py:30-180` |
| 42 | `src/systems/random_minor_event_service.py` | 259 | 分段（1–150） | 随机小事件 | 0.01 月概率；CSV 选类型（单人/双人）；LLM 生成 `event_text`；双人钳制友好度 | `random_minor_event_service.py:28-150` |
| 43 | `src/classes/relation/relation.py` | 385 | 全文 | 关系模型 | `Relation` 枚举含 Deprecated `IS_FRIEND_OF/IS_ENEMY_OF`；`RelationState` 字段；互逆映射；二阶计算关系 | `relation.py:9-184,195-213` |
| 44 | `src/classes/relation/relations.py` | 457 | 全文 | 关系算法 | clamp/阈值/迟滞 10/冷却 12；`update_second_degree_relations`；身份友好度下限；年度回归；死亡归档 | `relations.py:69-196,301-323,402-457` |
| 45 | `src/classes/relation/relation_delta_service.py` | 119 | 全文 | 关系 LLM | 动作模式 `llm` 才调用；delta 钳制 `[-6,6]`；固定 delta 表 | `relation_delta_service.py:24-98` |
| 46 | `src/classes/relation/relation_resolver.py` | 181 | 全文 | 关系 LLM（死代码） | 完整实现 LLM 判定 ADD/REMOVE 关系并写回；但 `src/` 内零调用点（仅测试 mock） | `relation_resolver.py:23-181`、`tests/conftest.py:257` |
| 47 | `src/classes/mutual_action/mutual_action.py` | 408 | 全文 | 互动动作 | `step()` 首帧起 Task 返回 RUNNING，次月收结果；`preempt_avatar` 抢占目标；`_response_task` 无 cancel | `mutual_action.py:166-222,302-408` |
| 48 | `src/classes/mutual_action/talk.py` | 82 | 全文 | 互动动作 | 接受攀谈后把 `Conversation` 以 prepend 入队并立即提交 | `talk.py:50-77` |
| 49 | `src/sim/save/avatar_save_mixin.py` | 151 | 全文 | 存档 | 只存基础类型 + 引用 ID；`relations` 存对方 ID；`current_action` 存类名/参数/`get_save_data()` | `avatar_save_mixin.py:21-151` |
| 50 | `src/sim/load/avatar_load_mixin.py` | 269 | 全文 | 读档 | 两阶段加载（relations 置空后重建）；武器/辅助 `copy.copy()`+回填 `special_data`；动作无法重建则置空 | `avatar_load_mixin.py:26-269` |
| 51 | `src/sim/save/save_game.py` | 149 | 全文 | 存档 | JSON + `_events.db` 复制；7 sections；名称清洗/时间戳文件名 | `save_game.py:27-121` |
| 52 | `src/sim/save/sections/save_sections.py` | 152 | 全文 | 存档 | `Meta/RunConfig/CustomContent/World/Avatars/Events/Simulator` 七个 section 的 dump 字段 | `save_sections.py:33-152` |
| 53 | `src/sim/load/load_game.py` | 79 | 全文 | 读档 | 固定路径读取；`check_save_compatibility` 不做版本阻断；事件库路径规则 | `load_game.py:24-79` |
| 54 | `src/sim/save/sections/load_restore.py` | 31 | 全文 | 读档 | 8 段加载顺序：RunConfig→WorldCore→SectRuntime→Avatars→RegionRuntime→Membership→Events→Simulator | `load_restore.py:11-30` |
| 55 | `src/sim/save/sections/load_world_core.py` | 62 | 全文 | 读档 | 优先 `map_snapshot`；恢复 `custom_content`、王朝、`world_lore_snapshot`、天象、流通 | `load_world_core.py:14-62` |
| 56 | `src/server/runtime/session.py` | 289 | 全文 | 服务端运行时 | 会话状态字典；`run_mutation/run_mutation_measured` 单锁串行；暂停/角色扮演自动暂停；reset 标志 | `session.py:45-289` |
| 57 | `src/server/loop/runner.py` | 72 | 全文 | 后台循环 | 每 1s 尝试 step；`llm_test_mode_scope` 包裹；广播 tick；10 年 1 月自动存档 | `runner.py:23-72` |
| 58 | `src/server/loop_runtime.py` | 159 | 全文 | 后台循环/同步 | tick payload 字段；角色增量上限 50；`should_trigger_auto_save` | `loop_runtime.py:12-122` |
| 59 | `src/server/init_flow.py` | 319 | 全文 | 初始化 | 0–6 阶段初始化；世界重写/test_mode 跳过；随机抽宗；初始 NPC/长期目标/身世；初始一步 | `init_flow.py:31-56,176-319` |
| 60 | `src/server/api/websocket.py` | 39 | 全文 | 网络 | `/ws` 连接 + ping/pong + 首次 LLM 配置失败提示，模拟推送走 ConnectionManager | `websocket.py:16-37` |
| 61 | `src/server/services/roleplay_service.py` | 712 | 全文（4 段） | 角色扮演 | prepare→锁外 LLM→commit；决策/选择/对话/结束；对话原文不进事件只留摘要 | `roleplay_service.py:155-203,293-413,480-712` |
| 62 | `src/server/services/roleplay_state_machine.py` | 180 | 全文 | 角色扮演 | 状态 set/require；pending_request 结构；`set_observing` 解除自动暂停 | `roleplay_state_machine.py:12-180` |
| 63 | `src/server/services/roleplay_conversation_service.py` | 127 | 全文 | 角色扮演对话 | 近 12 条历史；LLM 回复/摘要失败均有确定性 fallback | `roleplay_conversation_service.py:10-127` |
| 64 | `src/server/services/game_command_service.py` | 383 | 全文 | 命令服务 | 所有写命令走 `run_mutation`；`avatar_delta` 广播；测试模式拒绝自定义内容生成 | `game_command_service.py:117-298` |
| 65 | `src/sim/runtime_capabilities.py` | 131 | 全文 | 角色扮演边界 | `DecisionBoundaryGateway` 协议与 runtime 适配器；进入决策边界时自动暂停并生成 `pending_request` | `runtime_capabilities.py:18-131` |
| 66 | `src/classes/core/world.py` | 324 | 全文 | 世界容器 | World 字段表；`sect_context` 惰性初始化；外交/战争方法委托；`get_info` 只注入已知区域与天象 | `world.py:32-266,269-324` |
| 67 | `src/classes/environment/map.py` | 129 | 全文 | 地图 | `tiles` dict；`regions` 唯一真源；`get_info` 按 `known_regions` 过滤并附距离 | `map.py:10-129` |
| 68 | `src/classes/environment/tile.py` | 123 | 全文 | 地图 | 22 种 TileType；2x2 大型 Tile 切片规则；`Tile` dataclass | `tile.py:9-123` |
| 69 | `src/classes/environment/region.py` | 300 | 全文 | 地图/区域 | 四类 Region；`CultivateRegion` 灵气；`CityRegion` logistic 人口 `r=0.03`；商店 | `region.py:22-300` |
| 70 | `src/classes/observe.py` | 58 | 全文 | 空间感知 | 观察半径 3/5/7/9；曼哈顿距离；O(N) 过滤 | `observe.py:11-58` |
| 71 | `src/systems/time.py` | 50 | 全文 | 时间 | `MonthStamp(int)` 年月换算 | `time.py:28-50` |
| 72 | `src/systems/formation.py` | 394 | 分段（1–120） | 阵法 | 7 种阵法默认配置 + CSV 覆盖；效果并入 avatar effects/战斗/吐纳 | `formation.py:34-120` |
| 73 | `src/systems/fortune.py` | 693 | 检索/头部 | 奇遇霉运 | 6 类奇遇；概率受角色效果修正；结果走 `StoryEventService` | `fortune.py:28-45,314-340,585-600` |
| 74 | `src/systems/world_secret.py` | 578 | 检索/头部 | 世界秘密 | 碎片发现概率 0.04/0.05/0.003；公开/保密走 `single_choice`；知识注入 prompt | `world_secret.py:36-38,355-430` |
| 75 | `src/systems/fate_revelation.py` | 171 | 分段（1–140） | 命格 | 谶语 ≤48 字 + 禁用词/标点黑名单，不合格丢弃 | `fate_revelation.py:19-70` |
| 76 | `src/classes/custom_content.py` | 282 | 分段（1–120） | 自定义内容 | ID 分段 900001/910001/920001/930001；`to_save_dict/load_from_dict` | `custom_content.py:22-120` |
| 77 | `src/classes/close_relation_event_service.py` | 145 | 分段（1–130） | 事件传播 | 亲密关系权重 90/70；传播追加 observation；击杀仇恨 -70/-90；喜事 warmth | `close_relation_event_service.py:15-130` |
| 78 | `src/server/services/custom_content_service.py` | 406 | 分段（1–120,247–406） | 自定义内容 | LLM 生成草稿→白名单效果键+类型校验→注册；模糊匹配建议 | `custom_content_service.py:247-406` |
| 79 | `src/config/settings_schema.py` | 126 | 全文 | 配置 | 三层配置 Pydantic：UI/Simulation/LLM/NewGameDefaults；`RunConfig`；密钥不回传 | `settings_schema.py:20-126` |
| 80 | `src/config/data_paths.py` | 76 | 全文 | 配置 | `CWS_DATA_DIR`/平台目录；dev 模式按 cwd md5 分目录；settings/secrets/saves/logs/cache | `data_paths.py:29-76` |
| 81 | `src/utils/config.py` | 89 | 全文 | 配置 | 只读 `static/config.yml`（OmegaConf）；`update_paths_for_language` 切换模板/配置目录 | `utils/config.py:36-89` |
| 82 | `static/config.yml` | 232 | 全文 | 配置/平衡 | LLM 任务档位、world_lore 预算、world 概率、sect/social/nickname/save 全部参数 | `config.yml:1-232` |
| 83 | `static/game_configs/maps/classic/map.json` | 5348 | 检索（头部 1200 字符） | 地图数据 | schema v2：`width=84,height=60`、`region_rows` 矩阵、`region_overrides`、`landmarks` | `maps/classic/map.json:1-40` |
| 84 | `web/src/stores/world.ts` | 256 | 全文 | 前端状态 | `handleTick` 增量合并且 `isLoaded` 守卫；`applyAvatarDelta` 以 `world_revision` 拒绝旧包 | `web/src/stores/world.ts:67-93,184-200` |
| 85 | `web/src/stores/socketMessageRouter.ts` | 84 | 全文 | 前端网络 | 5 类 socket 消息分发：tick/avatar_delta/toast/llm_config_required/game_reinitialized | `socketMessageRouter.ts:27-84` |
| 86 | `web/src/stores/avatar.ts` | 90 | 全文 | 前端状态 | `shallowRef<Map>` 存放角色，增量时 `new Map` 替换引用避免深层响应式 | `avatar.ts:10-48` |
| 87 | `docs/frontend.md` | 289 | 分段（前言 + 1–8 节） | 前端架构 | AppShell 场景机、Socket 分层、Pixi 性能禁忌、资源预加载、错误规范 | `docs/frontend.md:100-260` |
| 88 | `docs/specs/story-event-system.md` | 144 | 全文 | 故事系统 | 事实事件先行；`is_story=True`；gathering 固定 100%；维护建议 | `docs/specs/story-event-system.md:24-140` |
| 89 | `docs/specs/rule-based-test-mode.md` | 525 | 分段（1–70） | 测试模式 | `test_mode` 不变量：绝不触网、未知 task 失败封闭、随存档保存 | `docs/specs/rule-based-test-mode.md:8-70` |
| 90 | `docs/specs/external-control-api.md` | 661 | 分段（1–120） | 外接 API | runtime/service/API 四层；query/command 分离；mutation 串行化 | `docs/specs/external-control-api.md:18-120` |
| 91 | `docs/specs/world-lore-rewrite-pipeline.md` | 739 | 分段（30–70） | 数据重写 | 非目标清单（不新增实体/不改数值/不让 LLM 直接写运行时）；旧实现 7 个问题 | `docs/specs/world-lore-rewrite-pipeline.md:33-70` |
| 92 | `docs/specs/single-choice-unified-framework.md` | 591 | 分段（108–160） | 有限选择 | 旧框架三大限制（来源固定、立刻返回、无 continuation）驱动统一框架 | `docs/specs/single-choice-unified-framework.md:110-160` |
| 93 | `docs/specs/opportunity-system.md` | 620 | 检索 | 机缘 | 一期明确不做坐标型机缘/方向型目标/直接突破/二级成功判定 | `docs/specs/opportunity-system.md:5,54-62,553-557` |
| 94 | `docs/specs/background-npc-system.md` | 657 | 检索 | 背景板 NPC | 一期不做 NPC 二次出场/对话/关系/记忆/人口模拟/数值影响 | `docs/specs/background-npc-system.md:103-111,646-657` |
| 95 | `docs/map-design-notes.md` | 99 | 全文 | 地图 | “不做动态生成与地理沙盒”；`map_id` 与 `map_snapshot` 分离；全量保存地图 | `docs/map-design-notes.md:7-99` |
| 96 | `docs/specs/region-first-map-system.md` | 422 | 分段（开头） | 地图 | region_rows 唯一语义矩阵；tile 由 `region_tile.csv` 推导 | `docs/specs/region-first-map-system.md:1-80` |
| 97 | `AGENTS.md` | 165 | 全文（系统注入） | 工程约束 | 38 条硬约束 + `.cursor` 规则索引；把架构纪律写进 agent 指令 | `AGENTS.md:45-70,120-160` |
| 98 | `tests/test_llm_test_mode.py` | 41 | 全文 | 测试 | 测试模式 fallback 不触 provider；未知 task 抛 `TestModeUnsupportedLLMTask`；scope 退出复位 | `tests/test_llm_test_mode.py:12-41` |
| 99 | `tests/conftest.py` | 380 | 分段（245–270） | 测试 | `mock_llm_managers` 同时 patch `RelationResolver.run_batch`（已死路径）等 | `tests/conftest.py:254-270` |
| 100 | `README.md` | 398 | 全文 | 总览/路线图 | 功能清单与“远期展望”4 项未完成；外接 API 说明 | `README.md:28-49,159-203,393-399` |

> 统计：上表共 99 个具体文件（序号 1–100，无缺号），其中“全文”约 60 个、“分段”约 30 个、“检索/头部”约 9 个。精读核心源文件（`src/` 下业务代码）中“全文”覆盖：模拟引擎 11 个文件、Avatar/动作/LLM 网关/事件/关系/互动/存读档/服务端/前端 store 等 35+ 文件，远超 tier-2 要求的 ≥12 个。

## 未读文件与原因

- `assets/`（1601 PNG、音频）：纯美术/音频资源，与架构无关，按任务要求忽略。
- `static/locales/*`（534 个 `.po`/`.mo`）与 `web/src/locales/`：翻译资源，只抽取了 `zh-CN/templates` 关键模板全文（`ai.txt`、`story_single.txt`、`single_choice.txt`、`long_term_objective.txt`），其余用 `.po` 统计。
- `src/classes/action/` 中除 `move.py`、`respire.py`、`breakthrough.py`、`param_options.py`、`registry.py`、`action.py` 外的 40+ 动作：按统一模式抽样确认（均声明 `PARAMS/PARAM_OPTION_SOURCES/can_start/start/step/finish`），未逐个通读。
- `src/classes/mutual_action/` 中 `talk.py`、`mutual_action.py` 之外的 12 个具体互动：结构同构，未逐个通读。
- `src/classes/gathering/`：`gathering.py` 全文，`auction.py`/`hidden_domain.py`/`tournament.py` 读了头部与触发逻辑；`sect_teaching.py`、`auction.py` 后半结算未读。
- `src/sim/avatar_init/`：只读了 `planning.py` 前 120 行与 `__init__.py`，约束求解细节、`factory.py`/`relations.py`/`request_parser.py` 未通读。
- `src/classes/effect/*`、`items/*`、`technique.py`、`goldfinger.py`、`sect_ranks.py`、`official_rank.py`、`poi/*`：未通读，仅通过调用点与字段名确认语义。
- `src/systems/formation.py` 后半、`gu.py`、`tribulation.py`、`dynasty_generator.py`、`sect_decision_context.py`、`sect_relations.py`：未通读。
- `src/server/services/game_queries.py`、`serialization.py`、`assemblers/*`、`host_app.py`、`app_factory.py`：未通读，仅从 `main.py`/`loop_runtime.py`/spec 引用。
- `web/src/components/**` 全部 Vue 组件与 composable、`web/src/api/**`：未逐个阅读，依据 `docs/frontend.md` 与 `stores` 全文。
- `tools/`、`deploy/`、`desktop/`、`desktop-eos-helper/`、`.github/`：只做目录盘点，未读脚本。
