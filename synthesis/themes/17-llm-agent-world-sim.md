# 专题 17：LLM Agent 驱动世界模拟

> 专题定位：回答“LLM 在世界模拟里能做什么、绝不能做什么、如何把不可信的生成结果安全接入确定性世界”的工程问题 | 核心相关项目：28-cultivation-world-sim（含 `DEEP_DIVE_llm_worldsim_patterns.md`）、29-phos、30-worldbox-llm、33-zhulu-rebuild、27-neighborly、03-worlds、37-procgen-links、32-worldbox-mcp（对照：16-veloren、12-mindustry、13-widelands、17-project-alice、19-citybound、14-space-station-14、34-worldbox-multiplayer、06-rim-rs、01-ashfolk） | 置信度：高（28/29/30/33 均有 REPORT + 源码级锚点复核；运行时行为与成本未实测，推断处已标注）

## 一句话结论

**LLM 只做“可选的叙事扩写、外交表演与独立裁判、低频策略提案”，规则层独享写权；所有生成结果经“提案→裁决→事件日志”三段落地，默认关闭、模板兜底、录制回放、预算熔断——绝不让 LLM 当状态转移函数，也不进每逻辑刻的个体循环。**

## 执行摘要（≤600 字）

**共识**：三个 LLM 世界模拟项目给出同一问题的三种答案——`28` 是单次 JSON 提案 + 规则裁决（LLM 从动态合法动作/参数候选中选），`29` 是增量提案 + 解析层/引擎层双层钳制 + 外交表演/裁判双调用，`30` 是 LLM 即状态转移函数（仅结构/值域 sanitize）。共同底线是“LLM 输出永远不可信，解析失败绝不崩主循环”，但只有 `28` 做到了规则独享写权，`33-zhulu-rebuild` 则证明“非确定性 LLM 输出必须落快照，否则读档翻变”。**最佳实践**：注册表 + 动态候选 + 二次校验；事实/故事分离 + 观察者传播；统一 LLM 网关（任务分档、信号量、超时、解析重试、`test_mode` 失败封闭）；内容/格式双 system 隔离；`{state, raw, warnings}` 诊断；后台串行 + 主线程落库 + 快照持久化。

**最大分歧**：预扫描 G11 / Top-30 #22——LLM 是直接写状态还是只提案、是否每角色一个 LLM Agent、外交单调用还是表演/裁判双调用、失败静默还是显式告警。

**裁决**：规则层必须确定性、可测试、可回放；LLM 仅作可选外部输入，走 `Proposal → Adjudication → Fact/NarrativeLog`；决策边界暂停、IO 不持世界锁；录制回放 + 硬预算熔断是三个项目共同空白，必须自补。

**首要行动**：先冻结 `Fact / NarrativeRecord / ProposalEnvelope / TaskSpec` 契约，建立零 LLM 模板叙事基线，再把 LLM 做成默认关闭的可选 crate，并用 `ReplayPolicy::Strict` 进 CI。

## 证据地图

| 项目 | 相关机制/模块 | 证据强度 | 关键锚点 `project_id:path:line` | 一句话要点 |
|---|---|---|---|---|
| 28-cultivation-world-sim | 29 相位月度管线；单角色单次 JSON 决策；动作/参数注册表；`commit_next_plan` 二次校验；SQLite 四表 + 观察者视角；统一网关 + `test_mode`；背景板 NPC；世界观分块重写 | 强 | `28-cultivation-world-sim:src/classes/ai.py:50-120`；`28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135-165`；`28-cultivation-world-sim:src/utils/llm/client.py:281-293,473-496`；`28-cultivation-world-sim:src/classes/event_storage.py:91-150` | 规则独享写权，LLM 从“动态封闭候选集”中选；事实/故事/观察者三层记忆；整局可离线 `test_mode` |
| 29-phos | 增量 JSON 契约 + 解析层/引擎层双 clamp；`nation_brief + dynamic_brief`；`PendingConsequence` 延迟后果；外交“表演/裁判”双调用；九阶段模拟单元 + SSE | 强 | `29-phos:backend/app/services/ai_service.py:48-64,622-701,847-921,924-960`；`29-phos:backend/app/services/game_engine.py:296-318,580-640,743-773`；`29-phos:backend/app/models/game.py:85-94` | LLM 只给增量、规则守不变量；记忆两级前缀 + 延迟后果是成本最低的长线因果；表演与裁定分离 |
| 30-worldbox-llm | 两层嵌套数值态；双 system 内容/格式隔离；`extractJSON → sanitizeState → summarizeWarnings` 三级降级；`{state, raw, warnings}`；客户端 tick 循环 | 强 | `30-worldbox-llm:server.js:12-26,202-272,326-348,370-412`；`30-worldbox-llm:public/index.html:560-583,643-681,773-790`；`30-worldbox-llm:test/server.test.js:370-378` | LLM 即状态转移函数的最小样本；容错链与诊断最完整；无规则、无历史、无存档、无成本上限 |
| 33-zhulu-rebuild | 可选 AI 史官：主线程入队/后台串行/主线程 `Pump()` 落库；快照持久化评语与断代史；三协议；401/403 熔断；候选集 + 确定性笔法 | 强 | `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:16-34,68-96,220-262`；`33-zhulu-rebuild:Scripts/Interop/LlmClient.cs:56-70`；`33-zhulu-rebuild:Scripts/Interop/LlmPromptBuilder.cs:6-24,95-124`；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46`；`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:294-306` | 唯一把“非确定性 LLM 输出纳入确定性存档”做对的样板；不接 LLM 也能完整游玩 |
| 27-neighborly | 月度步进；概率考虑式人生事件（`LifeEvent` 三件套 + 带否决算术平均 + 阈值加权抽签）；历史优先事件流；无 Story Sifting | 中强（对照） | `27-neighborly:src/neighborly/systems.py:782-835`；`27-neighborly:src/neighborly/life_event.py:288-331`；`27-neighborly:src/neighborly/life_event.py:351-372` | 零 LLM 的“事件即行为”范式；确定性抽签公式可作 LLM 缺省/降级基线；只有导出不读档、无模式筛选 |
| 03-worlds | 事件驱动 + 日期跳跃；格级聚合；JSON 表达式决策 DSL；历史只有瞬态 toast、不入档 | 中（对照） | `03-worlds:Assets/Scripts/WorldEngine/World.cs:290,2272-2285`；`03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191` | 没有持久编年史，证明“事实必须先落盘，叙事层才不需要 DFHack 式轮询推导” |
| 37-procgen-links | 资料索引；Generative Agents 证据卡（25 智能体、10 秒/步、fork 存档 + 回放、限流挂起与成本警示） | 弱中（仅 README） | `37-procgen-links:external/20-generative-agents.md:1-27`；`37-procgen-links:external/_extracted/35.md:85,105` | 25 个 LLM 智能体即“数分钟跑数天”、API 限流会挂起、成本高：只给高价值角色并做步进存档/分叉/回放 |
| 32-worldbox-mcp | 多智能体会话层：4 角色 10 权限位、回合门、有界消息总线（单调 seq 游标）、原子指标不评分；给 LLM 的渲染降采样 | 中 | `32-worldbox-mcp:mod/src/WorldBoxBridge/Session/Permission.cs:3-60`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Session/MessageBus.cs:18-60`；`32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Meta/ObjectiveStatusCommand.cs:40-70` | “外部 AI 玩家/导演”的权限、回合、消息协议样板；桥不替上层评分（事实与判断分离） |
| 16-veloren | 离屏 rtsim 表 + 事件/规则；`Reports/Sentiments` 带容量与过期；`Architect` 补员；`(seed+tick)%10` 错峰 + 累计 dt | 中（对照） | `16-veloren:rtsim/src/data/actor.rs:285`；`16-veloren:rtsim/src/data/architect.rs:145`；`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125` | 离屏世界演化可完全规则化、无 LLM；负面情绪/传闻带过期是 LLM 记忆之外的低成本替代 |
| 12-mindustry | 服务端权威 + 字段级快照；作者注释承认“同步随机种子不保证一致” | 中（对照） | `12-mindustry:core/src/mindustry/core/NetClient.java:630-633`；`12-mindustry:core/src/mindustry/core/NetServer.java:754-903` | 不要把确定性押在种子一致上；LLM 更不可能靠温度复现 |
| 13-widelands | 回放 = 内嵌存档 + RNG 状态 + 命令日志 + 每 200ms MD5 同步报告；统一时间轮命令队列 | 中强（对照） | `13-widelands:src/logic/replay.cc:53-268`；`13-widelands:src/logic/game.h:67-107`；`13-widelands:src/commands/cmd_replay_sync_write.h:26` | 回放三前提（固定步长、命令入日志、RNG 可存取）在 LLM 场景扩展为“再录外部输入” |
| 17-project-alice | 固定阶段表；`hash(seed,key)` 无状态随机；双实例逐 tick 校验和；headless 回放 | 中（对照） | `17-project-alice:src/gamestate/system_state.cpp:5617`；`17-project-alice:tests/determinism_tests.cpp:95-119` | 确定性测试与回放纪律的黄金标准；LLM 必须被隔离在规则哈希之外 |
| 19-citybound | 模拟只发语义（`Lot+BuildingStyle`）、客户端本地程序化生成表现；`KnownState` 增量 | 中（对照） | `19-citybound:cb_browser_ui/src/lib.rs:66-160`；`19-citybound:cb_planning/src/lib.rs:146-228` | 叙事层同理：权威端发结构化 `NarrativeRecord`（事实 ID + 语义），表现/文本可本地化渲染 |
| 14-space-station-14 | 重系统“预算 + 跨帧可续状态机 + 活跃集”；HTN 异步规划；脏组件 | 中（对照） | `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-700`；`14-space-station-14:Content.Server/NPC/HTN/HTNSystem.cs:178-352`（报告锚点） | 重计算必须分帧预算；LLM IO 同理不能阻塞模拟线程 |
| 34-worldbox-multiplayer | 单权威主机（King）+ 镜像端（Follower）；三层同步；写入口逐项拦截 | 中（对照） | `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702`；`34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-349`（报告锚点） | 多人下 LLM 应由排序者/房主统一调用并广播结果，各端不自作主张生成 |
| 06-rim-rs | 数据化思考树 + 稳定内容 ID；`Sim::apply(Command)`；视野内外 LOD | 中（对照） | `06-rim-rs:crates/rimworld_sim/src/think.rs:222-226`；`06-rim-rs:crates/rimworld_sim/src/sim.rs:654`（报告锚点） | 个体行为可完全数据化/确定性；LLM 不应替代该层 |
| 01-ashfolk | Worker 模拟线程 + 带时间戳命令批（zod 判别联合）；活跃集 + 增量帧 | 中（对照） | `01-ashfolk:src/game/game-session.ts:111-130`；`01-ashfolk:src/simulation/commands.ts:49-95`（报告锚点） | 外部输入必须走命令对象与校验；LLM 提案应作为 `Command` 的一种 `Issuer` |

## 共识与最佳实践

### 0. 三项目 LLM 分工对照（确定性规则 vs LLM 提案/裁决/叙述/外交表演）

| 职责 | 28-cultivation-world-sim | 29-phos | 30-worldbox-llm | 33-zhulu-rebuild（补充样本） |
|---|---|---|---|---|
| 状态写权 | 规则独享：动作 `start()/step()/finish()` 改状态，提交时 `can_start` 二次校验（`28-cultivation-world-sim:src/classes/core/avatar/action_mixin.py:74-124`） | 规则独享：`_parse_action_json` 归一 + `apply_action_result_to_session` 再钳制（`29-phos:backend/app/services/ai_service.py:622-701`、`game_engine.py:212-318`） | 无规则层：LLM 新输出直接作为下一状态，仅 `sanitizeState` 钳值域（`30-worldbox-llm:server.js:228-272`） | 规则独享：LLM 只写评语/断代史存储，再由规则读取候选字回写（`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96`） |
| 合法性判定 | `can_possibly_start()` 过滤动作 + `can_start()` 二次校验（`28-cultivation-world-sim:src/classes/actions.py:39-58`） | 增量字段范围 clamp；不校验目标国存在性（缺口） | 无 | 候选集 `⊆` 校验 + `shift∈{-1,0,1}`（`33-zhulu-rebuild:Scripts/Interop/LlmResponseValidator.cs:60-92`） |
| 数值结算 | 战斗/修炼/经济/关系全规则公式 | 复利/条约/战争/稳定度规则 + 双 clamp | 无，仅 `[0,1,000,000]` 整数 | 规则骰 + 模板史评为主，LLM 只增色 |
| 参数候选 | `param_options` 按状态动态生成，上限 20（`28-cultivation-world-sim:src/classes/action/param_options.py:11,15-40`） | 无候选，模型可给任意国家 ID/装备键 | 无候选，键自由命名 | 谥字/庙号候选池 + 十种笔法按稳定哈希选取（`33-zhulu-rebuild:Scripts/Interop/LlmPromptBuilder.cs:6-24,95-124`） |
| 提案/决策 | 每空闲角色每月一次 JSON，一次可返回多条动作链 | 每玩家行动一次增量 JSON；每模拟单元 1 次世界事件；每 3 回合 1 次摘要 | 每次演化一次全量状态 JSON | 帝王驾崩/断代史按需入队，每局 ≤100 次 |
| 叙述/故事 | `StoryEventService` 按类型概率 0.08–1.0 调 `StoryTeller`，`is_story=True` 不进长期记忆（`28-cultivation-world-sim:src/classes/story_event_service.py:16-60`） | `narrative` 字段 + 世界事件标题/描述 + `dynamic_brief` | 无文本叙述，只有数值字典 | 评语/野史/断代史；本地模板兜底 |
| 外交 | 宗门级行政白名单 + 思考文本 | 表演流式回复 + 独立裁判 JSON 双调用（`29-phos:backend/app/services/ai_service.py:847-890`） | 无 | 无外交；史官评语有“实录/野史”双声部 |
| 玩家接管 | 扮演模式决策边界暂停，复用同一动作空间 | 玩家写自由文本政府行动 | 玩家写“神谕” + 强度档位 | 无玩家接管（读档/新世界重置队列） |
| 记忆 | SQLite 四表 + 1 跳观察者传播 + 视角改写 | 静态 brief + 动态摘要 + `PendingConsequence` | 无记忆（状态即全部） | 断代史/评语随快照持久化，读档不重算 |
| 成本治理 | 六层阀门：任务分档、信号量、概率分层、背景 NPC、低频、候选裁剪 | 分频 + 窗口截断，无硬上限 | 无历史 + 单次调用，无超时/`max_tokens` | 每局 100 次、串行 1 在途、熔断不耗额度、401/403 不重试 |
| 离线/确定性 | `test_mode` 整局确定性 fallback、未知任务失败封闭 | 无种子/回放 | 仅 temperature | 结果进快照；无回放但不会重算翻变 |

### 1. 写权归规则：LLM 只提案/叙述，裁决与结算在确定性代码

- **机制**：`28` 把一次角色决策拆成“筛选对象→动态动作清单→单次 JSON→解析容错→提交 `can_start` 二次校验→执行”；非法动作/参数只记 warning 并继续下一个计划，合法才 `action.start()`（`28-cultivation-world-sim:src/classes/ai.py:50-120`、`src/classes/core/avatar/action_mixin.py:74-124`、`src/sim/simulator_engine/phases/actions.py:11-102`）。`29` 让 LLM 只输出 `narrative/applicable/relation_changes/stability_delta/economy_delta/military_delta/domestic_events/future_events` 等字段，解析层与引擎层各钳一次（`29-phos:backend/app/services/ai_service.py:622-701`、`game_engine.py:212-318`）。`33` 把 LLM 放在“后台队列→主线程落库→规则读取候选字→写回帝王记录”的旁路，不接 LLM 时本地模板完整可用（`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96,220-262`、`Scripts/Interop/LlmPromptBuilder.cs:6-24`）。
- **为什么**：守恒、可达性、冷却、坐标、实体存在性、随机数属于规则层；把其中任何一项交给 LLM，就得到一个“能跑但不守恒、不可单测、不可回放”的世界。`30` 以约 1.7k 行换来“任何输出可渲染 + 主题零代码可换”，但代价是没有时间、历史、规则、存档与成本上限（`30-worldbox-llm:server.js:326-348` 连 tick/日期都不传）。
- **代价**：需要维护动作注册表、参数候选、候选 schema 与校验文案；`28` 的代价是每加一个动作都要写类 + 注册 + 文案 + 测试；表达不了开放式目标；`30` 的代价是失去语义、守恒与可追溯性。
- **适用条件**：所有需要长期运行、可存档、可回放、可测试的模拟；纯文字聊天玩具可走 `30` 路线，但必须自觉标注“无规则、无持久化”。

### 2. 闭集候选：动态裁剪合法动作与参数，用稳定 ID，避免截断偏置

- **机制**：`28` 的 `get_action_infos(avatar)` 遍历注册动作，实例化后跳过 `can_possibly_start()` 为假者，再把 `PARAMS` 与 `build_param_options()` 序列化进 prompt（`28-cultivation-world-sim:src/classes/actions.py:39-58`、`src/classes/action/param_options.py:15-40`）。`ParamOptionSource` 列了 13 种世界状态来源（当前城市库存物品名、可观察角色名、已知区域名、已知 POI/墓地/宝物 ID 等），统一由 `build_param_options` 计算，再 `_limit_options` 截到 `MAX_PARAM_OPTIONS=20`（`param_options.py:11,15-40,220-247`）。`33` 的谥号/庙号必须从 `shi_candidates/temple_candidates` 选，候选为空时回退本地而不是放行任意字（`33-zhulu-rebuild:Scripts/Interop/LlmResponseValidator.cs:60-92`、`LlmPromptBuilder.cs:95-124`）。
- **为什么**：模型无法造出不在世界里的实体/动作；候选值与世界状态同源，结算可推理。`29` 的反例是从不校验目标国是否存在（`29-phos:backend/app/services/ai_service.py:663-668` 只保留数值 delta），可能产生悬空关系。
- **代价**：候选构造与测试成本高；`28` 用角色**显示名**作选项 `value`（`28-cultivation-world-sim:src/classes/action/param_options.py:220-247`），重名/改名会让旧计划失效；截断前 20 条带来头部偏置。自研必须改为稳定 ID + 显示名分离，并按相关度排序/分页而非硬截断。
- **适用条件**：任何带离散选择（动作、目标、地点、政策、命名）的 LLM 任务；开放式创意任务（设定重写、传说）用“分块 + 强校验 + 逐块 fallback”而非候选集（见共识 6、行动项 S3）。

### 3. 纵深状态契约：结构化 JSON + 解析归一 + 双层钳制 + 三级降级

- **机制**：`28` 用 `json5` 容忍注释/尾逗号/代码块，解析失败按 `max_parse_retries=3` 整次重试（`28-cultivation-world-sim:src/utils/llm/client.py:444`、`static/config.yml:34-35`）；`29` 以贪婪正则取 `{...}`，`_parse_action_json` 逐字段归一化并 clamp，解析失败返回全零默认，再由 `apply_action_result_to_session` 做引擎层再 clamp（`29-phos:backend/app/services/ai_service.py:622-640,686-701`、`game_engine.py:212-318`）；`30` 的 `extractJSON → coerceNumber → safeNumber → sanitizeState → summarizeWarnings` 保证“任何脏输出都可渲染”：有效数值四舍五入并钳到 `[0,1,000,000]`，无效值继承同键旧值，否则 0（`30-worldbox-llm:server.js:167-272`）。`33` 的 `LlmResponseValidator` 在落库前校验候选集与 `shift` 范围（`33-zhulu-rebuild:Scripts/Interop/LlmResponseValidator.cs:38-92`）。
- **为什么**：LLM 必然出现代码块、尾逗号、类型错误、越界、缺字段、幻觉键；纵深降级保证主循环不崩、数据可渲染、裁决仍可推理。`30` 的经验是“结构上永不失败 + 诊断显式可见”应同时成立。
- **代价**：只钳值域不等于守恒——`29` 的稳定度/关系/装备可以被模型推动到边界，规则只能保证不越界；`30` 的开放 schema 全量替换会键膨胀与失忆（few-shot 自己混用“食物/粮食产量”，`30-worldbox-llm:server.js:52,55`）；`29` 解析失败静默归零且无重试，坏输出时玩家无感知。
- **适用条件**：所有接受 LLM 输出的入口；开放扩展键必须配别名表、上一版键并集回填、每类键数上限与变化率上限（`[设计建议]`，见 §算法 P3/P8）。

### 4. 记忆三层：事实/故事分离、观察者投影、静态 brief + 动态摘要 + 延迟后果

- **机制**：`28` 的 `Event` 用 `is_major`（进长期记忆）与 `is_story`（仅展示，不进记忆索引）分开（`28-cultivation-world-sim:src/classes/event.py:14-40`）；SQLite 四表 `events/event_avatars/event_sects/event_observations` 带 `UNIQUE(event_id, observer_avatar_id, propagation_kind)` 与月份/重大/外键索引（`28-cultivation-world-sim:src/classes/event_storage.py:91-150`）；重大且非故事事件在 `finalize_step` 向亲密关系人追加 1 跳观察（父母/子女/道侣 90、义兄弟/师徒 70，`src/classes/close_relation_event_service.py:16-22`），读取时按观察者视角改写为“你得知 X 被 Y 所杀/经历大事”（`src/classes/event_renderer.py:10-42`）。`29` 用 `nation_brief`（离线史实）+ `dynamic_brief`（每 3 回合由近 6 条事件标题压成 3–5 条 bullet，固定英文）作为所有 prompt 的国家上下文前缀（`29-phos:backend/app/services/ai_service.py:48-64,924-960`、`routers/game.py:231-249`），并把模型给的 `future_events`（`months_ahead∈[1,4]`）转成 `PendingConsequence`，到期触发世界事件（`29-phos:backend/app/services/game_engine.py:296-318,743-773`、`models/game.py:85-94`）。
- **为什么**：不必给每个实体复制记忆数组，只需全局 append-only 事件表 + 传播规则，按观察者投影即可得到“角色所知而非上帝全知”；摘要前缀把上下文控制在固定预算；延迟后果让 LLM 叙事自然产生跨月回响，比预写剧情树便宜得多。
- **代价**：`28` 仅 1 跳传播、无同地/视野传播、无摘要检索，事件文本线性增长；`29` 摘要不可追溯、固定英文、不校验内容，且 `generate_turn_events` 忽略传入的 `world_state`（`ai_service.py:704-758`）、行动裁定只看前 12 国稳定度（`:459-462`）。自研应把摘要升级为带 `source_event_ids` 的结构化 bullet，并让摘要/延迟后果都从 Fact 派生、可点回原文。
- **适用条件**：有持续多回合记忆与角色视角的世界；无历史的小玩具可省，但必须接受“无法表达长期因果”。

### 5. 相位管线与 IO 隔离：单步快照、唯一入库点、LLM 不持世界锁

- **机制**：`28` 的 `SIMULATION_PHASES` 是有序 29 相位元组（感知→长期目标→聚会→决策 4→提交 5→执行 6→……→finalize 29，`28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135-165`）；`SimulationStepContext.create` 每步抓一次在世角色快照（`src/sim/simulator_engine/context.py:12-40`）；`finalize_step` 统一去重、补传播、`add_event`、`month_stamp += 1`（`src/sim/simulator_engine/finalizer.py:16-56`）。写世界统一走 `SessionRuntime._mutation_lock`/`run_mutation`（`src/server/runtime/session.py:56,252-275`），扮演模式严格拆成 prepare（持锁）→ LLM（锁外）→ commit/rollback（持锁）（`src/server/services/roleplay_service.py:416-440`）。`33` 的线程模型更直白：“Enqueue 在主线程；后台线程只做 HTTP 与解析；写 Store 只在 Pump（主线程）”，单在途串行（`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96,220-262`）。
- **为什么**：LLM 调用延迟长且结果不可预测，相位化把并发点限制在相位内部，相位间天然串行、顺序可推理；LLM IO 持世界锁会把整个模拟停摆。
- **代价**：`28` 的同月事件在 finalize 才入库，后续相位读不到当月新事件，因果延迟一个月；空壳相位 `phase_handle_interactions` 占相位 9/26（`28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-15`）；`MutualAction.step()` 用 `loop.create_task` 发起对方 LLM 响应并跨月轮询，抢占时只清 `current_action`、不取消任务（`src/classes/mutual_action/mutual_action.py:358-388`），留下孤儿任务。
- **适用条件**：所有带异步 LLM 的模拟；自研应在现有八阶段中把叙事输入放在 `Phase::Command` 收割、叙事输出在 `Phase::Event` 之后异步产生、下一逻辑刻生效，不新增相位；每份请求带 `generation=(world_id, epoch)`，读档/换世界/撤销时取消在途任务并丢弃旧结果。

### 6. 统一 LLM 网关：任务分档、信号量、超时、解析重试、`test_mode` 失败封闭

- **机制**：`28` 的 `call_llm_with_task_name(task, template, infos)` 是唯一入口：按 `config.yml` 的 `default_modes` 选 normal/fast；全局 `asyncio.Semaphore(max_concurrent_requests)` 默认 10、范围 1–50、变化时重建（`28-cultivation-world-sim:src/utils/llm/client.py:281-293`）；同步 `urllib` 用 `asyncio.to_thread` 包装、`urlopen(timeout=120)`（`:325,380`）；解析重试 `max_parse_retries=3`（`:444`）；`world_lore` 另有三层时间预算总 240s / 单 job 60s / 重试预算 20s（`static/config.yml:37-43`、`src/systems/world_lore_rewrite/runner.py:31-50,103-127`）。`RunConfig.test_mode` 由 `ContextVar` 作用域控制；`resolve_test_mode_task` 为 16 个任务返回确定性、可解析的 fallback，`world_lore_*/roleplay_*/custom_content_generation` 显式抛不可用，未知任务抛 `TestModeUnsupportedLLMTask`（失败封闭，绝不触网）（`src/utils/llm/test_mode_fallbacks.py:41-77`、`src/utils/llm/client.py:473-496`）。
- **为什么**：把任务注册、模型档位、并发、超时、重试、fallback 集中在一个漏斗，才能统计成本、做离线测试、防止“某处偷偷直连 provider”。
- **代价**：`28` 有两处绕过网关直接 `call_llm_with_template` 不传 task（`gathering/auction.py:102`、`sect_random_event.py:126`，见 REPORT §12.2），成本分档与测试模式失效；默认信号量 10 只适合 9 NPC 小尺度；`29`/`30` 无超时/重试/信号量，`30` 全仓无 `AbortController/max_tokens/timeout`（源码检索零命中），挂起请求会让客户端 `requesting` 永真、循环停摆（`30-worldbox-llm:public/index.html:773-790`）。
- **适用条件**：任何生产化 LLM 模块；自研采用 `TaskSpec{name, mode, template, schema, parser, max_retries, timeout_ms, max_tokens, concurrency, frequency, test_fallback}` 并把 provider 调用设为类型上不可直达。

### 7. 外交表演与独立裁判分离；裁判必须看世界状态；枚举与提示词同源

- **机制**：`29` 单国外交流水线是“`get_country_response` 流式表演（带 `nation_brief+dynamic_brief`、政体/关系/GDP/近 6 轮历史）→ 存消息 → `analyze_diplomatic_exchange` 独立裁判只看玩家消息+对方回复，输出 `{agreement_reached, agreement_type, summary, relation_delta[-10,20], economy_delta[-0.02,0.03], domestic_events≤1}` → `apply_diplomatic_effects` 对称改关系、只作用于玩家经济、写内生事件并生成 `Treaty`”（`29-phos:backend/app/services/ai_service.py:847-890`、`backend/app/services/game_engine.py:580-640`、`backend/app/routers/diplomacy.py:167-212`）。`33` 的提示词工程两条原则是“只给事实，不给结论”“候选集由我们给，模型只能在其中选”，并在系统提示写死“只用给定事实，不得新增任何事实性事件或数字”（`33-zhulu-rebuild:Scripts/Interop/LlmPromptBuilder.cs:6-24,95-124`）。
- **为什么**：角色模型负责沉浸表演（长文本、高温度），裁判模型只需小 JSON、低温度、范围严格；拆开后表演的自由度不污染数值结算；`33` 的事实/候选约束把“创作”限制在文风与选字层。
- **代价**：`29` 每次外交固定 2 次调用（群聊最多 4 次，REPORT §8.3）；裁判提示词不含当前关系值/条约/战争状态，易与关系分脱节；枚举契约漂移——裁判提示词输出 `trade|military|diplomatic`（`29-phos:backend/app/services/ai_service.py:868`），引擎却按 `commercial/diplomatique/militaire` 发条约奖励（`game_engine.py:624-625`），导致奖励恒 0；`Treaty.type` 注释还是法文枚举。
- **适用条件**：外交、谈判、条约、政策协商等“自由文本表达 + 结构化后果”的任务；采纳双调用，但裁判输入必须补“当前关系值/条约/战争状态/玩家国力”，枚举与范围从同一份代码常量生成 prompt 文本，并用测试逐字段比对（修 29 缺陷）。

### 8. 内容/格式隔离：人格与玩家文本永不携带输出契约；提示注入防护

- **机制**：`30` 把 `personaContent`（预设或 `buildCustomPrompt`）与 `SHARED_CONSTRAINTS` 分属两条独立 system 消息，用户消息只放“神谕 + 强度 + 当前状态”，并 `response_format:{type:"json_object"}`（`30-worldbox-llm:server.js:326-348`）。回归测试断言自定义提示词包含“输出规范”提示语但不含具体格式规则子串（“禁止在任何位置使用数组”“顶层必须是一个 JSON 对象”）（`30-worldbox-llm:test/server.test.js:370-378`）；注意 `buildCustomPrompt` 本身只提醒“遵守紧随其后的【输出规范】”，规则细则只在 `SHARED_CONSTRAINTS`。
- **为什么**：玩家自定义世界、Mod 名称/描述、外交消息中的玩家文本都是不可信内容；一旦与格式契约同消息，模型可被说服放松 schema 或输出越权指令。
- **代价**：`response_format:json_object` 只是 JSON 模式，不是 JSON Schema/工具调用；README 宣称“严格 JSON Schema 约束”与实现不符（REPORT §12.14）；输出仍需 Adjudicator 的世界校验与候选 `⊆` 校验。
- **适用条件**：所有把玩家/Mod 文本送入 LLM 的场景；自研消息结构固定为：消息 1 风格/人格（可含用户文本）→ 消息 2 格式契约 + 范围 + 枚举（引擎生成，绝不覆盖）→ 消息 3 事实与候选集；并加注入用例 `LLM-T12`。

### 9. 诊断可见性：`raw + warnings + source`、四态状态、被拒原因回灌

- **机制**：`30` 返回 `{state, raw, warnings}`，前端提供“规范化/原始输出”双标签页 + 黄色告警条 + 数值差分卡片（`30-worldbox-llm:server.js:380-390`、`public/index.html:643-681`）；`28` 的 `SingleChoiceDecision{selected_key, thinking, source(LLM|PLAYER_ROLEPLAY|FALLBACK), raw_response, used_fallback, fallback_reason}` 把“谁决定、是否兜底、为何兜底”放进返回值（`28-cultivation-world-sim:src/systems/single_choice/models.py:12-59`）；`33` 用 `LlmAiStatus{None,Queued,Done,Failed}` 四态，并用 `LastRejectReason/LastError` 让“点了没反应”变成可见原因（`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:22-34,220-262`）。
- **为什么**：不观察就无法改进 prompt 与契约；静默失败让坏 JSON 长期存在而无人知晓（`29` 解析失败只 `logger.warning` 返回全零；动态摘要 `except: pass`，`29-phos:backend/app/routers/game.py:231-249`）。
- **代价**：`30` 的 warnings 只查类型，不查数值越界/取整/继承旧值/缺键/新键，且文案称“已重置为 0”实际继承旧值（`30-worldbox-llm:server.js:392-412` 对照 `:202-219`）；`28` 非法动作只写日志、不回灌给角色，模型可能连月“发呆”（REPORT §12.1）；`29` 无 UI 通道。
- **适用条件**：所有 LLM 任务；自研 warnings 改为 raw↔sanitized 差分（越界钳制/取整/继承旧值/新增键/删除键/类型塌缩各一条），被拒原因写入 `last_rejected`（≤3 条）注入下一轮上下文；审计日志记 `task/model/prompt_hash/tokens/latency/retry/parse_failed/warnings/fallback_used/fallback_reason`。

### 10. 成本六层阀门：概率分层、零 LLM 背景板、分频、窗口截断、串行、硬预算熔断

- **机制**：`28` 的六层阀门是：(1) 任务分档 normal/fast（`static/config.yml:8-32`）；(2) 全局信号量；(3) 概率分层——自创 0.001、奇遇/霉运/命格/财宝 0.005、机缘/随机小事 0.01、随机事件 0.03、故事 0.08–1.0（`config.yml:59-122`）；(4) 零 LLM 背景板 NPC：CSV 预写凡人场景按 `region_tick_prob 0.25`、`avatar_witness_prob 0.03`、`action_echo_prob 0.15` 且受月上限约束，只产 `Event` 不改状态（`static/config.yml:94-101`、`src/systems/background_npc/service.py:30-60`）；(5) 宗门决策 3 年一次、思考 5 年一次；(6) 动作清单剔除不可能项、参数候选截断、记忆各 10 条、大事/小事上下文各 4 条以缩短 prompt（REPORT §8.1）。`29` 的阀门是事件周模式每 4 周一次、摘要每 3 回合、历史窗口 `[-6:]/[-10:]/[-4:]/[-5:]`（REPORT §8.3；但周模式反比月模式贵）。`33` 每局 ≤100 次、单在途串行（`LlmEmperorService.cs:16-24,68-96`）。
- **为什么**：LLM 成本随调用次数与 prompt 长度近似线性，且长尾噪声（路人、日常社交）性价比极低；模板事件层让氛围零成本，LLM 只留给高价值节点。
- **代价**：三者都缺“每世界/每用户硬预算与熔断”——`28` 只有信号量与概率，`29` 无上限，`30` 共享服务端 Key。`28` 每角色每月一次独立请求，成本随人口线性增长，默认 9 NPC/3 宗门才成立；`37` 引 Generative Agents 警示“25 个智能体即运行数分钟、成本不低、API 限流会挂起需重启并频繁保存”（`37-procgen-links:external/_extracted/35.md:85,105`）。
- **适用条件**：所有非无限预算部署。自研默认 `narrative.enabled=false`；启用后单世界每日 `max_calls=400` / `max_tokens=300k`，超限熔断：禁用 Normal 档、Fast 降至模板、记 `Fact::LlmBudgetExhausted` 并通知玩家；全局信号量默认 4（1–16）；按“外交回复 > 重大事件故事 > 编年史摘要 > 命名 > 政策提案 > 小事故事”优先级排队。

### 11. 离线可复现：录制/回放 LLM 响应，把 LLM 输出作为外部输入而非规则随机源

- **机制**：`33` 明文注释“模型输出非确定性，必须落快照，否则读档重请求会让历史评语翻变——这比没有评语更糟”，评语与断代史分别进 `llm_comments/llm_chronicles` 快照分区（`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46`、`Scripts/Interop/LlmChronicleStore.cs:37`、`Scripts/Persistence/ZhuluSaveCore.cs:294-306`）。`28` 只有 `test_mode` 确定性 fallback（整局可跑但不是回放）；`29/30` 无种子/回放（`30` 只有 temperature）。`13-widelands` 的回放 = 内嵌初始存档 + RNG 状态 + 玩家命令日志 + 每 200ms MD5 校验（`13-widelands:src/logic/replay.cc:53-268`、`src/commands/cmd_replay_sync_write.h:26`）；`17` 用固定步长 + 键控随机 + 双实例逐 tick 校验和（`17-project-alice:src/gamestate/system_state.cpp:5617`、`tests/determinism_tests.cpp:95-119`）。
- **为什么**：没有回放，“同种子 + 同命令 = 同世界”在启用 LLM 后立即失效；玩家报 bug 无法复现；读档后重算文本会导致历史翻变。
- **代价**：录制体积、上下文规范化（键顺序、浮点表示、locale、时间戳/主机名不得入键）、模型/供应商漂移；`30` 的三处无版本软兼容（`public/index.html:500-530`）是反例。
- **适用条件**：任何启用 LLM 的可存档游戏，尤其要 CI、多人或回放。自研设计：`key = blake3(task_name ‖ schema_version ‖ template_hash ‖ canonical_json(context_view) ‖ model_id ‖ params)`；`ReplayPolicy ∈ {Strict, RecordIfMiss, Record, Template}`；`Replay = seed + rule_hash + data_hash + Command 日志 + ExternalInput 日志`；`story.extend` 的“是否生成叙事任务”由种子化概率决定（`derive_seed(world_seed, SystemId::Narrative, tick, fact_id)`），内容才来自 LLM；世界 RNG 永不取自 LLM。

### 12. 可选、默认关闭、模板兜底：LLM 是增强而不是依赖

- **机制**：`33` README 明言“AI 史官为可选功能，不接入亦可完整游玩”，内置本地模板 `PosthumousNameGenerator`/`BuildFallbackDigest`，无 Key 走模板，开关不开不入队（`33-zhulu-rebuild` REPORT §10.4；`Scripts/Interop/LlmClient.cs:100-160` 允许空密钥以接本地 vLLM/Ollama）；`28` 的 `test_mode` 是整局语义（开局→tick→存档读档）而非单测 mock，`sect_decider` 计划为 `None` 时走默认规则；`29` 外交失败降级但解析归零静默；`30` 没有 LLM 就没有世界。
- **为什么**：离线玩家、CI、无 Key 用户、模型故障时世界仍要可玩；可选模块才能让 LLM 失败不阻塞主线。
- **代价**：需要维护模板库与规则默认行为，且要保证模板文本不“抢戏”；模板事件层需要数据化（CSV/内容文件）与本地化。
- **适用条件**：默认关闭 + feature gate + 配置双闸；启用后也先跑模板层（背景板 NPC/市井闲聊/商贩叫卖/巡逻队），按事件类型概率触发 LLM 扩写；UI 显式标注“AI 生成文本”，与规则事实可区分。

## 分歧、冲突与裁决建议

### K17-1（回应预扫描 G11、Top-30 #22）LLM 直接写状态/纯提示驱动 vs 规则裁决、LLM 只提案

- **正方（LLM 直接写状态/深度参与裁定）**：`30-worldbox-llm` 用 1,661 行手写代码（3 个文件）做出“LLM 即转移函数”的完整产品：两层数值态、任意脏输出可渲染、主题零代码可换（换 persona 即可从写实切赛博/废土），并有 52 个纯函数单测（`30-worldbox-llm:server.js:12-26,228-272,392-412`；REPORT §16）；`37` 的 Generative Agents 证明 LLM 智能体在 25 人小场景能产生可信行为；`29-phos` 也把关系、稳定度、经济等大量数值交给 LLM 增量裁定（靠双 clamp 兜底）——既然模型能出 JSON，为何还要动作注册表与两套校验？
- **反方（规则裁决、LLM 只提案）**：`28` 的规则独享写权是 51k 行 Python + 32k 行测试换来的可推理世界：战斗、修炼、宗门、生死、关系、价格全部确定性，LLM 仅从动态合法候选中选（`28-cultivation-world-sim:src/classes/ai.py:50-120`、`actions.py:39-58`、`action_mixin.py:74-124`）；`33` 只把 LLM 放在“评语/断代史”旁路，并且必须进快照，否则读档翻变（`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46`）；`30` 自身就是反例：没有时间（不传 tick/日期）、没有历史、没有规则守恒、键漂移与失忆（“食物”vs“粮食产量”，`server.js:52,55`）、刷新即归零、无超时/无 `max_tokens`、公共部署共享 Key（`server.js:286-300`；REPORT §12）。`29` 的“双 clamp”只能保证不越界，不能保证守恒与因果：`at_war_with` 全仓无写入入口（仅 `game_engine.py:851-856` 在同盟防御时 append），整套渐进战争正常游玩不可达；大量“只显示不生效”的字段（`economy_modifier` 等）。
- **适用边界**：`30` 路线只适用于“无规则引擎、无长期存档、单机一次性文字推演”的小玩具或演示；只要目标包含长期文明/生态/实体/存档/回放/多人，就必须规则裁决。`29` 的半开放增量适合“只有国家层、玩家单国视角、能接受数值被模型推动”的实验原型，不适合作为可验证内核。
- **裁决建议**：对《新世界盒》采用 **“规则层确定性 + LLM 仅作可选外部输入”**：LLM 永不直接写 `World`，只产出 `ProposalEnvelope`，由纯函数 `Adjudicator` 做 schema/世界校验与双层钳制；接受后只允许写叙事日志或转成白名单 `NarrativeCmd` 进入 `Command` 队列；`Fact.source = Narrative` 仅用于展示性事实，不进规则结算与规则记忆索引。置信度：高。
- **核验状态**：预扫描 Q15（`28` 死路径）已核验——`RelationResolver` 在 `src/` 中零调用（仅 `src/classes/relation/relation_resolver.py:23,68,177` 自身定义与 `tests/conftest.py` mock），`phase_handle_interactions` 空函数（`src/sim/simulator_engine/phases/social.py:7-15`），`MutualAction` 不取消任务（`mutual_action.py:358-388`）；Q16（`29`）已核验 `at_war_with` 无写入入口与枚举错配（`ai_service.py:868` vs `game_engine.py:624-625`），未运行；Q17（`30`）已核验服务端/客户端 sanitize 漂移、warnings 文案与实际不符、`DEFAULT_API_KEY` 回退与 `cors()` 全开（`server.js:288-295,392-412`、`public/index.html:560-583`），是否“允许借用”仍需在线部署实测（仍为静态推断）。

### K17-2 每个角色/单位都是 LLM Agent vs 只有宏观边界/高价值角色用 LLM

- **正方（每角色 LLM Agent）**：`28` 的卖点就是“每个修士是独立 LLM Agent”，每空闲角色每月一次 prompt 返回 `thinking/emotion/short_term_objective/action_name_params_pairs`，角色有真实目标、情绪与行动链；`37` 的 Generative Agents 25 个智能体每 10 秒一步产生可信社交行为；若只给国王/领袖用 LLM，个体就没“自己的理由”，与“每个生物/人都有自己的理由”的产品目标冲突。
- **反方（规则 + 仅宏观边界/高价值角色）**：`28` 成本随人口线性增长，REPORT §12.8 明言“默认 9 个初始 NPC 尚可，若按 WorldBox 式数百居民，成本不可接受”；其缓解正是把高频凡人交给零 LLM 背景板 NPC（`28-cultivation-world-sim:static/config.yml:94-101`、`src/systems/background_npc/service.py:30-60`），`sect_decider` 3 年一次、`sect_thinker` 5 年一次；`27-neighborly` 用确定性“考虑式人生事件”每月每角色至多一事即可生成数代人事件史（`27-neighborly:src/neighborly/systems.py:782-835`）；`33` 只给帝王写评语；`16-veloren` 离屏 NPC 全规则演化（`16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125`）；`37` 的 Generative Agents 也提醒“成本高、限流挂起、要频繁保存”。
- **适用边界**：LLM 角色数 ≤ 10¹、节奏 ≤ 每角色每月/每季一次、且要求“人格化”;或做成可选“小剧场模式”（9–25 个角色、步进存档/分叉/回放，参照 37 所述 Generative Agents 模式）。数百到数万人口时，LLM 只能是“君王/使节/史官/传奇”层。
- **裁决建议**：自研默认“规则 + 数据化权重/考虑式事件 + 模板事件层”；LLM 仅在四类低频高价值对象上启用：① 王朝/宗教/公会每 N 年一次的策略提案；② 玩家发起的外交回复与裁判；③ 重大 Fact 的叙事扩写、墓志铭/编年史摘要、传说/命名；④ 可选“扮演模式”下玩家接管的单角色与少量高价值 NPC。每实体/每政权设冷却与配额，绝不在每逻辑刻调用。置信度：高。

### K17-3 外交“一次调用到底” vs “表演 + 独立裁判”双调用

- **正方（单调用更省更连贯）**：`29` 的行动路径就是一次 `process_player_action` 同时产出 `narrative` 与数值 delta（`29-phos:backend/app/services/ai_service.py:446-600`），上下文一次给全、省一半成本、回复与效果天然一致；`33` 的史官也是单次调用产出 `{shi,temple,shift,comment,wild}`；多次调用还会让角色前后矛盾、延迟翻倍。
- **反方（表演/裁判分离）**：`29` 外交路径特意拆成两次：`get_country_response`（流式、带人格与历史）与 `analyze_diplomatic_exchange`（小 JSON、只读两条消息、范围限定）（`29-phos:backend/app/services/ai_service.py:847-890`、`backend/app/routers/diplomacy.py:167-212`）。理由：表演模型被要求“像那个国家”，容易夸大让步或编造协议；裁判模型任务单一、输出可控，效果经 `apply_diplomatic_effects` 对称写入。`33` 也把“表演性文本（评语）”与“候选字选择”放在同一次但用 validator 严格区分：字只能选候选、`shift∈{-1,0,1}`。
- **代价与缺陷**：`29` 裁判不看世界状态（关系/条约/战争），且枚举与引擎不一致导致奖励恒 0；群聊最多 4 次调用；`29` 无并发/超时。
- **适用边界**：纯聊天/情报交流/无状态后果 → 单调用足够；任何“达成协议→改关系/经济/条约/领土”的外交 → 双调用，且裁判必须带世界状态摘要、候选/枚举单一数据源、产出后由引擎再 clamp 与业务校验（双方存在、未亡国、条约不冲突）。
- **裁决建议**：采纳双调用但合并触发：玩家一次外交消息 = `diplomacy.reply.v1`（流式，可先展示）+ `diplomacy.judge.v1`（Fast 档、15s、200 tokens），二者串行编排在同一调度任务内；裁判提示词由代码常量生成枚举；若玩家在生成中途取消则整体取消、不落库。置信度：中高（29 证据直接，但无运行数据）。

### K17-4 失败兜底：静默降级/静默丢弃 vs 显式告警 + 被拒原因回灌

- **正方（静默最稳）**：`29` 解析失败返回全零结果并保留 raw 在 `narrative`，流程继续（`29-phos:backend/app/services/ai_service.py:686-701`）；`28` 非法计划只打 warning 并跳过（`action_mixin.py:74-124`）；`30` 结构上永不失败，任何脏输出都能渲染成状态（`server.js:370-390`）——只要主循环不崩、玩家能玩，细节不必打扰。
- **反方（必须可见、可回灌）**：`29` 的静默归零让模型持续输出坏 JSON 时玩家无感知，动态摘要失败 `except: pass`（`routers/game.py:231-249`）；`30` 的 warnings 只查类型不查数值，文案与实际不符（`server.js:392-412`），且 `raw` 只在 502 或标签页里可见；`28` 被拒计划不回灌，角色可能反复提出被拒动作、连续“发呆”（REPORT §12.1）；`33` 专门做 `LlmAiStatus` 四态与 `LastRejectReason/LastError`，并注释“让点了没反应变成可见原因”（`LlmEmperorService.cs:22-34,220-262`）；`28` 的 `SingleChoiceDecision` 把 `source/used_fallback/fallback_reason` 写入返回值（`src/systems/single_choice/models.py:12-59`）。
- **适用边界**：玩家可见层可“安静降级”（显示模板文本或“生成中/失败占位”），但开发者/设计者必须能看到：每次调用的审计 JSONL、raw↔sanitized 差分 warnings、被拒原因、fallback 原因；`test_mode` 必须失败封闭（未知任务直接抛错，防止新任务偷联网）。
- **裁决建议**：**结构上永不崩 + 诊断显式可见 + 被拒原因回灌**三者并用：`Adjudicator.rejected` 写入下一轮上下文 `last_rejected_plans`（≤3 条）；warnings 由 raw↔sanitized 差分生成；每次调用落审计记录；UI 提供原始/规范化对照与“AI 生成文本”标注；`source∈{Llm,TestFallback,Replay,Template}` 进返回值。置信度：高。

### K17-5 故事正文/LLM 摘要能否进入长期记忆与后续 prompt

- **正方（让故事成为记忆）**：`29` 的 `dynamic_brief` 本身就是 LLM 用最近 6 条事件生成的摘要，又被注入所有后续 prompt（`29-phos:backend/app/services/ai_service.py:48-64,924-960`）；若不把 LLM 文本当记忆，长线上下文难以压缩；Generative Agents 一系也以“记忆流 + 反思摘要”为核心（`37-procgen-links:external/20-generative-agents.md:1-27`，其 README 未展开反思机制）。
- **反方（事实与故事严格隔离）**：`28` 的 `is_story=True` 只展示、不进长期记忆索引，`is_major` 事实才进（`28-cultivation-world-sim:src/classes/event.py:14-40`、`src/classes/story_event_service.py:16-60`）；`33` 只喂“事实 + 候选”，系统提示明令“不得新增任何事实性事件或数字”（`LlmPromptBuilder.cs:95-124`）；若故事进记忆并被再次当作事实注入，幻觉会自我强化；`29` 的摘要固定英文、不可追溯、不校验，正是风险样本。
- **适用边界**：规则结算与“角色事实记忆”永不接受故事正文；LLM 摘要可以进入 prompt，但只能作为“**由 Fact 派生的、可追溯到 source_event_ids 的提示性摘要**”，且不得写回世界状态、不得被当作事实证据；背景故事/传说可作为“世界设定文本”单独存放，不混入事件史。
- **裁决建议**：`Fact`（规则产生，进事件史/长期记忆/哈希）与 `NarrativeRecord`（模板/LLM 生成，进叙事日志/存档但不进 `world_hash`）分层；`ChronicleBrief { bullets: [{text, source_event_ids}] }` 只从 Fact 生成、带来源、存快照；`story.extend` 的 `cited_fact_ids ⊆ 输入 fact_ids`，不得引用输入外 ID；摘要失败保留旧 brief 并记 warning，不要 `except: pass`。置信度：高。

### K17-6 LLM 是“系统随机性的一部分” vs “外部输入（回放时重放录制而非重新调用）”

- **正方（LLM 即随机源）**：`30` 只用 temperature 控制世界演化；`28` 正常模式用 LLM 采样替代随机；若把 LLM 当普通随机源，世界规则更简单，所有“意外”都来自模型。
- **反方（LLM 是外部输入）**：`30/29` 无种子/回放，无法复现同局；`12` 作者注释承认“同步随机种子不能保证一致”（`12-mindustry:core/src/mindustry/core/NetClient.java:630-633`）；LLM 温度/模型版本/供应商都在变，靠 temperature 复现不可能；`13` 的回放三前提与 `17` 的确定性测试都把“随机”限定在显式 PRNG；`33` 的注释直言读档重请求会让历史评语翻变（`LlmCommentStore.cs:24-46`）。
- **适用边界**：所有要 CI、回放、多人、可审计的系统；单机纯聊天可接受不可复现，但应告知玩家。
- **裁决建议**：世界 RNG 永不取自 LLM；LLM 的最终 `ProposalEnvelope` 作为 `ExternalInput` 进输入日志（顺序键与 `Command` 同一 `seq` 命名空间）；回放等式 `Replay = seed + rule_hash + data_hash + Command 日志 + ExternalInput 日志`；`ReplayPolicy::Strict` 下 miss 即 CI 失败；`Temperature/seed` 只记入录制，不参与世界哈希；LLM 文本与 `NarrativeLog` 不进 `world_hash` 但进存档（防读档翻变）。置信度：高。

### K17-7 “游戏内 NPC 的 LLM” vs “外部 AI 玩家/导演/解说”

- **正方（都算 Agent）**：`32-worldbox-mcp` 的多智能体会话层用同一套权限/回合/消息总线让外部 AI 扮演 God/FactionPlayer/Observer/Narrator（`32-worldbox-mcp:mod/src/WorldBoxBridge/Session/Permission.cs:3-60`、`Session/MessageBus.cs:18-60`）；`37` 的 Generative Agents 把智能体放在与环境同构的沙盒里；二者都可视为 LLM Agent 驱动世界。
- **反方（边界不同，权限模型不同）**：游戏内 NPC 的 LLM 是“为世界生成内容/决策”，必须受世界规则、候选集、预算、存档约束；外部 AI 玩家是“通过控制面接口观察并操作世界”，走的是 `Command/Intent` + 权限位 + 回合门 + 消息总线，不能直接写世界；`32` 的 `objective_status` 只给原子指标不给分（`Commands/Meta/ObjectiveStatusCommand.cs:40-70`），说明“事实暴露 vs 评分/裁决”要分层。
- **适用边界**：`32` 模式适合“AI 导演/多 AI 玩家/调试代理”；游戏内 NPC 用 28/33 模式；两者共用 `WorldView` 只读快照与 `Command` 入口，但权限与预算独立。
- **裁决建议**：自研若做外部 AI 控制面，复用权限位/回合/消息总线/只读视图设计，但把“外部 AI 的写入”也当作 `Intent` 经 `Adjudicator`；多人时 LLM 由权威主机/排序者统一调用并广播 `NarrativeRecord`（参照 `34` 的单权威镜像，`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702`）。置信度：中（32 为外部桥，无游戏内 NPC LLM；综合推断）。

### 对 28 / 29 / 30 / 33 死路径的裁决评述

| 来源 | 死路径/缺陷（已核验或报告实锤） | 证据 | 对自研的裁决 |
|---|---|---|---|
| 28 | `RelationResolver` 零调用；`history_influence` 死配置；空壳相位 `phase_handle_interactions` | `28-cultivation-world-sim:src/classes/relation/relation_resolver.py:23,68,177`；`src/sim/simulator_engine/phases/social.py:7-15`；`static/config.yml:8-32` | 任务注册表/配置项必须与调用点做 CI 双向检查；无调用链的“表演性模块”直接删除 |
| 28 | 互动动作 `create_task` 不取消；抢占只清 `current_action` | `src/classes/mutual_action/mutual_action.py:358-388`（`:246` 见 REPORT） | 所有异步 LLM 任务登记可取消任务表；读档/重置/实体死亡统一 `cancel()`；结果带 `generation` 丢弃过期 |
| 28 | 全局静态表被 `world_lore_rewrite/apply.py` 原地改写；`TEMPLATE_PATH` import 时绑定 | REPORT §12.3/§12.4；`src/classes/relation/relation_delta_service.py:25` | 每世界一份数据副本；模板/配置在调用时读取 |
| 28 | 参数用显示名作 `value` + 候选截断 20；被拒原因不回灌；两处绕过网关 | `src/classes/action/param_options.py:11,220-247`；`action_mixin.py:74-124`；REPORT §12.2 | 稳定 ID + 显示名分离；排序/分页；`last_rejected`；网关单一入口 + 类型上禁止直调 provider |
| 28 | 同月事件 finalize 才入库，后续相位读不到 | `src/sim/simulator_engine/finalizer.py:16-56`；REPORT §12.5 | 给 `Phase::Event` 提供本 tick `FactSlice`；叙事在下一 tick 收割，但事实当 tick 可见 |
| 29 | `at_war_with` 无写入入口 → 渐进战争不可达 | `29-phos:backend/app/services/game_engine.py:851-856`，全仓仅同盟防御写入 | 每个状态字段列“写者/读者/触发/测试”四列清单；规则写完没入口等于没做 |
| 29 | 裁判枚举 vs 引擎枚举漂移 → 条约奖励恒 0 | `ai_service.py:868` vs `game_engine.py:624-625` | 枚举/范围从同一代码常量渲染进 prompt；逐字段契约测试 |
| 29 | 旧 `/action` 坏；`economy_modifier` 只显示不生效；`generate_turn_events` 忽略 `world_state`；只看前 12 国 | REPORT §12.7；`ai_service.py:704-758,459-462` | 唯一写入入口 + 端到端测试；UI 标注每个数字是否驱动规则；上下文按相关性检索 |
| 29 | 解析失败静默全零；动态摘要 `except: pass`；数据质量 1544 关系中 714 不对称、38 悬空、13 国缺 brief | `ai_service.py:686-701`；`routers/game.py:231-249`；REPORT §3.6 | 失败必记 warnings/fallback_reason；摘要失败保留旧摘要；构建期 lint 外键/对称/覆盖率 |
| 29 | 无测试/无锁/无超时/无 schemaVersion | DEEP_DIVE §6.2 | 并发用单锁串行 + 锁外 IO；超时/取消/重试/预算必配 |
| 30 | 双端 sanitize 漂移；`fallbackKeys` 死分支；注释失实；warnings 文案与实际不符 | `server.js:202-219,392-412` vs `public/index.html:560-583` | 单一 sanitize 实现 + 一套测试向量驱动两端；死分支删除或接线 |
| 30 | 无持久化/无历史/无超时/无 `max_tokens`；公共部署 `cors()` 全开 + `DEFAULT_API_KEY` 回退 | `server.js:286-300`；REPORT §12.7-12.10 | 必须持久化 + 超时 + 预算 + 鉴权限流 + 每请求配置不落服务端明文 Key |
| 30 | 开放 schema 全量替换失忆、键漂移；不传 tick/日期 | `server.js:228-272,326-348,52,55` | 受控 schema：核心层封闭 + 扩展层别名/回填/键数上限/变化率；必给 `tick/date/dt` |
| 30 | 预设模式 temperature 未钳范围；三处无版本软兼容 | `server.js:304-322`；`public/index.html:500-530` | 配置/契约统一 schemaVersion 与迁移函数 |
| 33 | 快照注册 25 分区但兼容自检硬编码期望 23；`Offices.json/UiLayout.json/Traits.json/Locales/zh.json` 零引用 | REPORT §14；`ZhuluSaveCore.cs:294-306`与`ZhuluCompatibilityReport.cs:41-44` | 自检数字/分区清单由注册表渲染，不手写常量；数据文件与代码引用做 lint |
| 三项目共性 | “写了规则但无写入入口”“双份契约必然漂移”“展示丰富但不生效”“静默失败”“孤儿异步与全局状态” | DEEP_DIVE §6.4 | 列为本专题五条红线；每条进 CI/评审清单 |

**评述**：`28` 的死路径是“架构正确但工程卫生失守”——死 resolver、死配置、空相位与未回灌的拒因不会让世界崩，却让维护者与玩家都误判系统在做什么；`29` 的死路径是“规则写了却没有入口”，把整个战争/制裁系统做成摆设，且双份枚举直接吞掉条约奖励；`30` 的死路径是“用极简换掉全部约束”，在 demo 阶段很亮眼，但一进入长期运行就暴露键漂移、失忆、成本与部署安全；`33` 是唯一把非确定性纳入确定性存档的正确样本，但它仍犯“自检常量与注册表漂移”的维护错误。自研应把这四类死路径写进第 24 章“禁止照抄”清单，并以机器门禁（任务注册表↔调用点、枚举单源、写者/读者清单、warnings 差分、快照自检由注册表生成）固化。

## 算法与数据结构速查

### 1. 参数与范围总表（跨项目，均已回查源码或报告）

| 项目 | 参数/机制 | 值与范围 | 锚点 |
|---|---|---|---|
| 28 | 全局并发信号量 | 默认 10，范围 1–50，设置变化时重建 | `28-cultivation-world-sim:src/utils/llm/client.py:281-293`；`static/config.yml` |
| 28 | HTTP 超时 / 解析重试 | `urlopen(timeout=120)`；`max_parse_retries=3` | `28-cultivation-world-sim:src/utils/llm/client.py:325,380,444` |
| 28 | 世界观重写预算 | 总 240s、单 job 60s、最小重试预算 20s；`max_parse_retries=1`、`max_transport_retries=0`；分块 10/6/10/10/10（区域/宗门组/功法/武器/辅助） | `28-cultivation-world-sim:static/config.yml:37-56`；`src/systems/world_lore_rewrite/runner.py:31-50` |
| 28 | 动作参数候选上限 | `MAX_PARAM_OPTIONS=20`；13 种 `ParamOptionSource` | `28-cultivation-world-sim:src/classes/action/param_options.py:11,15-27` |
| 28 | 关系数值 | 范围 `[-100,100]`；阈值 -60/-25/25/60；迟滞 10；冷却 12 月；年度回归 2/1；LLM delta ±6；身份下限 20/20/10 | `28-cultivation-world-sim:static/config.yml:145-180` |
| 28 | 故事触发概率 | 战斗 0.4、关系大事 0.6、修炼大事 0.40、制作 0.10、日常社交 0.08、宗门任务 0.4、世界福运 0.50、霉运 0.35、机缘 0.50、聚会 1.0、自创 0.5 | `28-cultivation-world-sim:src/classes/story_event_service.py:16-60`；`static/config.yml:105-122` |
| 28 | 背景板 NPC | `region_tick_prob 0.25`、`avatar_witness_prob 0.03`、`action_echo_prob 0.15`；月上限 1/2/2 | `28-cultivation-world-sim:static/config.yml:94-101` |
| 28 | 每轮动作补跑 | `max_action_rounds_per_turn=3` | `28-cultivation-world-sim:src/sim/simulator_engine/phases/actions.py:79-102` |
| 29 | 行动增量 clamp | `stability_delta∈[-30,30]`；`economy/military_delta∈[-0.1,0.1]`；`stat_deltas` 5 项各 `[-10,10]`；`domestic_events≤2`（severity 1–3，stability_impact `[-15,10]`）；`future_events≤2`（months_ahead 1–4，stability `[-20,15]`，economy `[-0.05,0.05]`） | `29-phos:backend/app/services/ai_service.py:622-701`；REPORT §4.4 |
| 29 | 外交裁判 clamp | `relation_delta∈[-10,20]`；`economy_delta∈[-0.02,0.03]`；`domestic_events≤1` | `29-phos:backend/app/services/ai_service.py:847-890` |
| 29 | 引擎层状态边界 | 稳定度 `[0,100]`、战略指数 `[0,120]`、装备 `≥0`、关系 `[-100,100]` | `29-phos:backend/app/services/game_engine.py:212-318` |
| 29 | 摘要频率与窗口 | 每 3 回合；近 6 条事件标题；输出 3–5 条英文 bullet；外交历史单国 `[-6:]`、群聊 `[-10:]` | `29-phos:backend/app/services/ai_service.py:924-960`；`backend/app/routers/game.py:231-249` |
| 29 | 延迟后果 | `months_ahead 1–4`；到期生成 `WorldEvent(triggered_by_player=True)` | `29-phos:backend/app/services/game_engine.py:296-318,743-773` |
| 30 | 数值范围/嵌套 | 0–1,000,000 整数；恰两层 `{大类:{属性:数}}` | `30-worldbox-llm:server.js:12-26,202-219` |
| 30 | 预设温度 | 写实 0.7 / 均衡 1.0 / 奇幻 1.3 / 疯狂 1.7；自定义 0–2（预设模式显式 temperature 未校验） | `30-worldbox-llm:server.js:37,60,81,103,304-322` |
| 30 | 神谕强度 | 0–100，step 5，默认 50；四档：微弱 ≤25 / 普通 ≤50 / 强烈 ≤75 / 颠覆 >75 | `30-worldbox-llm:server.js:154-166` |
| 33 | 史官队列 | 每局 `MaxRequestsPerGame=100`；单在途串行；超时 30s；`MaxChars=200` | `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:16-24,68-96` |
| 33 | 候选/位移 | 谥字/庙号必须 `⊆` 候选集；`shift∈{-1,0,1}` | `33-zhulu-rebuild:Scripts/Interop/LlmResponseValidator.cs:60-92` |
| 27 | 人生事件公式 | 基率 + 正分考虑项取算术平均（基率计 1 项）；0 否决；负分忽略；阈值 ≥0.5 后按分值加权抽 1 | `27-neighborly:src/neighborly/life_event.py:288-318`；`systems.py:782-835` |
| 建议（自研默认） | 全局信号量 / 预算 | 并发 4（1–16）；每世界每日 `max_calls=400`、`max_tokens=300k`；解析重试 2；默认超时 20s | 蓝图 §4.6（`synthesis/blueprint/research-multiplayer-mod-llm.md:1175-1235`） |

### P1 提案 → 裁决 → 事件日志（三段式伪代码，`[综合设计]`）

```rust
// 1) LLM 只产出提案：不持有 &mut World，不写任何状态
let proposal: ProposalEnvelope = gateway.call_task(
    TaskName::PolicyPropose,   // 或 StoryExtend / DiplomacyJudge / LoreRewrite / NameSuggest
    build_context_view(&world, actor, &facts_slice, &brief),
    &budget,
).await?;                       // 失败 -> 记 warnings / fallback，不 panic，不写世界

// 2) 纯函数裁决器：可单测、无 IO、无全局状态
let adj: Adjudication = Adjudicator::new(&registry, &enums, &world_view).adjudicate(proposal.body)?;
// 内部顺序：
//   a. schema 校验（JSON Schema，additionalProperties=false）
//   b. 归一化（别名表、数字/枚举、默认值） + 解析层 clamp（每字段范围）
//   c. 世界校验：actor/目标存在、候选 ⊆、冷却、资源、条约不冲突、can_start()
//   d. 引擎层再 clamp + 白名单效果（仅允许写 NarrativeLog 或产出 NarrativeCmd）
//   e. rejected[] 收集 {code, field, hint}，取 ≤3 条写入 actor.last_rejected 供下轮上下文

// 3) 事件日志：唯一写入点，append-only，带 source 与因果
for action in adj.accepted {
    match action {
        NarrativeAction::AppendStory { text, cited_fact_ids } => {
            if cited_fact_ids.iter().all(|id| input_fact_ids.contains(id)) {
                narrative_log.append(NarrativeRecord {
                    id: next_narrative_id(), tick: world.tick, task: proposal.task,
                    locale, text, cited_fact_ids, prompt_hash: proposal.prompt_hash,
                    model: proposal.model, source: FactSource::Llm,
                });
            } // 否则拒绝整条或降级为 warning
        }
        NarrativeAction::NarrativeCmd(cmd) => command_outbox.push(Command {
            seq: next_seq(), commit_tick: world.tick, issuer: Issuer::Narrative,
            kind: CommandKind::Narrative(cmd),          // 白名单且仅展示性/极小效果
        }),
    }
}
audit.record_llm_call(&proposal, &adj);                 // 审计 JSONL
// NarrativeLog 不进 world_hash；Fact.source=Narrative 不进规则记忆索引
```

### P2 任务注册表与统一网关（`TaskSpec` + `call_task`，基于 28 网关 + 蓝图 §4.4）

```rust
pub struct TaskSpec {
    pub name: &'static str,          // "story.extend.v1" | "diplomacy.judge.v1" | ...
    pub mode: ModelMode,             // Fast | Normal
    pub schema: SchemaId,            // JSON Schema（版本化）
    pub parser: Parser,              // StrictJson | Json5 | Text
    pub max_retries: u8,             // 解析重试，默认 2
    pub timeout_ms: u32,             // 默认 20_000；长任务另设
    pub max_tokens: u32,
    pub concurrency: u8,             // 默认 1–4，受全局信号量约束
    pub frequency: Frequency,        // OnFact(kind) | EveryTicks(n) | OnDemand
    pub test_fallback: Option<fn(&Context) -> RawResponse>, // None = 失败封闭
}

async fn call_task(spec: &TaskSpec, ctx: &Context, gw: &Gateway) -> Result<ProposalEnvelope> {
    if gw.test_mode {
        return match spec.test_fallback {
            Some(f) => Ok(ProposalEnvelope::fallback(spec, f(ctx))),
            None => Err(LlmError::TestModeUnsupported(spec.name)),   // 失败封闭：绝不触网
        };
    }
    let prompt = gw.render(spec, ctx)?;
    let key = blake3_key(spec, &prompt, &gw.model(spec.mode), &gw.params(spec));
    if let Some(rec) = gw.replay.lookup(&key) { return Ok(rec.into_envelope()); }
    if gw.replay.policy == ReplayPolicy::Strict && gw.replay.active {
        return Err(LlmError::ReplayMiss(key));
    }
    gw.budget.charge(spec, &prompt)?;                // 超限 -> BudgetExhausted -> 熔断到模板
    let _permit = gw.semaphore.acquire(spec.concurrency).await;
    let raw = gw.provider.post(&prompt, spec.timeout_ms, spec.max_tokens).await?;
    gw.recorder.write(&key, &raw, spec, gw.model(spec.mode));   // 命中写入 JSONL
    let parsed = parse_with_retry(&raw, spec)?;                 // 解析重试 ≤ spec.max_retries
    Ok(ProposalEnvelope::new(spec, raw, parsed, key))
}
```

### P3 纵深解析与 raw↔sanitized 差分告警（吸收 30 的三级链 + 改进）

```python
def parse_with_repair(raw: str, schema: Schema) -> tuple[Any, list[Warning]]:
    warnings = []
    obj = extract_json(raw)                      # 围栏 -> 最外层平衡括号扫描（非贪婪捕获多块）
    if obj is None: raise ParseError("no JSON object")
    obj = normalize_aliases(obj, ALIAS_TABLE)    # "食物"/"粮食产量" -> food；未知键保留并 warn
    obj, w = coerce_types(obj, schema)           # 数字字符串/布尔/数组/None 按 schema 归一
    warnings += w
    obj, w = clamp_ranges(obj, schema)           # 越界 -> 钳制；小数 -> 取整（各记一条差分）
    warnings += w
    obj, w = fill_missing(obj, prev_state, schema)  # 缺键：核心层用默认/旧值回填，扩展层继承 prev
    warnings += w
    extra = unknown_keys(obj, schema)            # 未知键：核心层拒绝，扩展层受每类 ≤12 键上限
    warnings += [Warning::UnknownKey(k) for k in extra]
    return obj, warnings

# 30 的教训：warnings 文案必须与实际 fallback 顺序一致（钳制 / 继承旧值 / 0），
# 只查类型不够，必须做 raw 与 sanitized 的结构差分（新增/删除/改名/越界/取整/继承）
```

### P4 双层钳制与候选集校验（29 解析层/引擎层 + 28 二次 `can_start`）

```python
# 解析层（只信字段，不信语义）
def parse_action(raw, player_id):
    data = load_first_json_object(raw)                         # 失败 -> None -> 全零默认
    d = {
        "stability_delta": clamp_int(data.get("stability_delta", 0), -30, 30),
        "economy_delta":   clamp_float(data.get("economy_delta", 0.0), -0.1, 0.1),
        "military_delta":  clamp_float(data.get("military_delta", 0.0), -0.1, 0.1),
        "relation_changes": only_int_map(data.get("relation_changes", {})),  # 不校验目标存在
        "future_events":   [normalize_future(e) for e in (data.get("future_events") or [])][:2],
    }
    d["map_poi"] = None if not data.get("map_poi") else {
        "name": data["map_poi"]["name"],
        "coordinates": rule_random_jitter(player_id),          # 坐标不用模型给的
    }
    return d

# 引擎层（只写世界，不信任解析层）
def apply_deltas(session, d, scale):
    ps["stability"] = clamp(ps.get("stability", 50) + d["stability_delta"] * scale, 0, 100)
    for src, dst_map in d["relation_changes"].items():
        if src not in session.country_states: continue
        for dst, delta in dst_map.items():
            if dst not in session.country_states: continue      # 修剪 29 的“目标不存在”缺陷
            rel = session.country_states[src]["relations"]
            rel[dst] = clamp(rel.get(dst, 0) + delta, -100, 100)
    for fe in d["future_events"]:
        session.pending.append(PendingConsequence(trigger=add_months(session.date, fe.months_ahead), ...))

# 选择型（28）：候选在 prompt 生成时冻结为集合 C；提交时再次校验
ok, reason = action.can_start(**filter_kwargs(action.can_start, params))
if not ok or params["target_id"] not in allowed_ids_for(action, actor):
    audit.reject(actor, action, reason or "param_out_of_options"); continue
```

### P5 观察者投影 + 记忆上下文装配（28 事件表 + 29 brief/pending + 预算截断）

```python
def build_context(world, observer, budget_tokens):
    # 1) 事实：只取观察者可见（本人相关 + 观察者行 + 同地可选）
    rows = event_store.query_observed(observer.id, scope="MAJOR", limit=K_MAJOR, chronological=True)
    rendered = [render_observed_event(ev, obs) for ev, obs in rows]   # 视角改写
    # 2) 静态 brief + 结构化动态摘要（每条带 source_event_ids）
    brief = world.brief[observer.faction]
    dynamic = world.dynamic_brief.get(observer.faction, [])
    # 3) 待触发后果（29 PendingConsequence 的升级：带 id/caused_by/scale_aware）
    pending = [p for p in world.pending if p.owner == observer.faction and not p.fired][:M_PENDING]
    # 4) 时间与预算槽：必给 tick/date/dt（修复 30 无时间感）
    ctx = {
        "time": {"tick": world.tick, "date": world.date_str(), "dt_days": world.dt_days},
        "static_brief": brief,
        "dynamic_brief": dynamic,
        "recent_major_events": rendered,
        "pending_consequences": [{"title": p.title, "due": p.due_str, "caused_by": p.caused_by} for p in pending],
        "candidates": world.legal_actions(observer) if task_is_choice else None,  # 仅选择型任务
        "last_rejected": observer.last_rejected[-3:],                              # 回灌
    }
    return truncate_to_budget(ctx, budget_tokens, drop_order=["oldest_events", "oldest_bullets"])
    # 复杂度：O(K_MAJOR + M_PENDING + 候选数)；每项固定上限，不随世界回合数线性增长
```

### P6 录制键与重放等式（离线可复现）

```text
# 键：对上下文做规范化（BTreeMap/排序键、整数或定点、text 统一换行、locale 固定；
#     不含时间戳、主机名、随机 UUID、渲染帧、绝对文件名）
key = blake3(task_name ‖ schema_version ‖ template_hash ‖ canonical_json(context_view) ‖ model_id ‖ params_json)

# 录制 JSONL 行
{"key":"blake3:9f2c…","schema_version":1,"task":"story.extend.v1","world_id":"…","tick":1234,
 "model":"…","params":{"temperature":0.7,"max_tokens":300,"seed":null},
 "prompt_hash":"blake3:…","raw":"…","parsed":{…},"provider":"openai-compatible",
 "latency_ms":812,"created_at":"2026-12-17T10:00:00Z"}

# 重放等式（在 13/17 的“存档 + 命令日志 + RNG”上增加外部输入日志）
Replay = seed + rule_hash + data_hash + CommandLog + ExternalInputLog
D9: 同 seed + 同命令 + 同录制 + 同内容包 → world_hash 与 NarrativeLog 哈希逐字节相同
D10: content_hash/rule_hash 不一致 → 拒绝加入/加载
```

### P7 预算账本与熔断（三项目共同空白，自研必补）

```text
Budget:
  global_semaphore = 4                  (1..16)
  per_world_daily = { max_calls: 400, max_tokens: 300_000, max_cost: optional }
  per_task = { frequency, context_budget, max_tokens, timeout_ms, concurrency, daily_cap }
  priority  = DiplomacyReply > Story(major) > ChronicleSummary > NameSuggest > PolicyPropose > Story(minor)

charge(task, prompt_tokens_est, completion_tokens_est):
  if world.today.calls + 1 > max_calls or world.today.tokens + est > max_tokens or cost > max_cost:
      world.breaker_tripped = true
      disable Normal tasks; downgrade Fast to Template
      emit Fact::LlmBudgetExhausted (once)
      return Err(BudgetExhausted)
  world.today.calls += 1; world.today.tokens += est

# HTTP 失败分类（33 LlmClient）
401/403 -> circuit breaker OPEN immediately (no retry)
429/5xx -> exponential backoff, retries <= 2, then Template fallback
400/parse failure -> no retry (except parse-repair retries <= 2)
timeout -> abort task, charge failure, fallback
# 熔断期间拒绝新任务且不消耗额度；读档/换世界时 generation += 1，丢弃旧结果
```

### P8 外交表演 + 独立裁判（29 双调用，带修复）

```text
Stage 1  reply  = LLM(task="diplomacy.reply.v1", mode=Normal, stream=true,
                      messages=[system(style/persona), system(format_contract),
                                user(brief + relation + treaty + war + last6turns + player_msg)])
Stage 2  judge  = LLM(task="diplomacy.judge.v1", mode=Fast, timeout=15s, max_tokens=200,
                      inputs=[player_msg, reply, world_state{relation, treaties, at_war, stability, gdp}],
                      schema={agreement_reached:bool, agreement_type:enum(CODE_CONST),
                              summary:str<=200, relation_delta:[-10,20], economy_delta:[-0.02,0.03],
                              domestic_events:<=1})
Stage 3  engine: validate(双方存在/未亡国/条约不冲突/枚举 ∈ 代码常量) -> double clamp -> apply
                -> 写 Fact(DiplomacyAgreement) with caused_by；条约奖励按同一枚举查表
```

### P9 确定性替代方案：概率考虑式人生事件（27，用于零 LLM 基线与降级）

```python
# 每个考虑函数返回：>0 加分并计入项数；0 一票否决；<0 表示“不适用”忽略
def get_probability(event):
    score = event.base_probability; n = 1
    for c in event.considerations + external_considerations[type(event)]:
        s = c(event)
        if s > 0: score += s; n += 1
        elif s == 0: return 0.0
    return score / n

# 系统：每月每角色枚举事件类型 -> instantiate 硬资格/找对象 -> 保留 p>=0.5 -> 按 p 加权抽 1
# 例：StartDating 基率 0.5 + crush 0.7/0.2 + 双向 romance² + 已有伴侣 0.05
# 教训：GetDivorced/BreakUp 的 (0.5 + (1-romance))/2 恒 >=0.5 -> 每月必进候选，必须补冷却/互斥/多阶段
```

### P10 叙事触发的种子化判定（“是否生成”确定，“生成什么”由 LLM）

```text
trigger(task, fact):
  if fact.is_major == false and task == StoryExtend: return false      # 只对大事/概率事件
  p = story_prob[fact.kind]                                           # 例：combat 0.4, relationship 0.6, social 0.08
  h = hash01(world_seed, SystemId::Narrative, fact.id, fact.tick)     # 纯函数，与遍历顺序/存档无关
  return h < p
# LLM 内容写入 NarrativeLog（不进 world_hash），但其生成由种子化判定触发；
# 这样同种子 + 同命令 + 同录制才可复现；回放时不再掷骰决定是否生成。
```

**复杂度与稳定性说明**：`build_context` 与 `Adjudicator` 都是 O(候选数 + K_MAJOR + M_PENDING)，候选与记忆有固定上限；`sanitize`/`parse_with_repair` 与 JSON 大小线性（状态字典需限制键数，每类 ≤12–32）；录制查找 O(1) 哈希；网关并发由信号量限制。数值稳定性注意：所有世界字段用整数或定点文本序列化后再哈希（避免 `0.30000000000000004` 导致录制 miss）；概率触发用整数 `num/den` 或 `hash01 < p` 而非浮点相等；clamp 一律先做类型归一（拒绝 NaN/Infinity）再边界收敛。

<!-- PART8 -->
