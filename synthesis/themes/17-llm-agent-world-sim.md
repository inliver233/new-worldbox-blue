# 专题 17：LLM Agent 驱动世界模拟

> 专题定位：回答“LLM 在世界模拟里能做什么、绝不能做什么、如何把不可信的生成结果安全接入确定性世界”的工程问题 | 核心相关项目：28-cultivation-world-sim（含 `DEEP_DIVE_llm_worldsim_patterns.md`）、29-phos、30-worldbox-llm、33-zhulu-rebuild、27-neighborly、03-worlds、37-procgen-links、32-worldbox-mcp（对照：16-veloren、12-mindustry、13-widelands、17-project-alice、19-citybound、14-space-station-14、34-worldbox-multiplayer、06-rim-rs、01-ashfolk） | 置信度：高（28/29/30/33 均有 REPORT + 源码级锚点复核；运行时行为与成本未实测，推断处已标注）

## 一句话结论

**LLM 只做可选叙事、外交表演与低频提案，规则层独享写权；结果经“提案→裁决→事件日志”落地，默认关闭、模板兜底、录制回放、预算熔断，永不当状态转移函数。**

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
- **与 CONTRACTS-R0 对齐核验（2026-12-17 回读）**：本专题裁决与 `synthesis/blueprint/CONTRACTS-R0.md` 的 LLM 条款一致——`C-02/SYS-0084`（`NARRATIVE`：LLM 提案只经 `Command`/裁决、输出进段 21、不进 `world_hash`、无 LLM 时模板 fallback）、`C-03/CRATE-12`（`wb_narrative` 依赖 `wb_core/wb_api/wb_save`，不依赖 `wb_sim` 内部、不持世界锁、默认 feature 关闭）、`C-03/TYPE-15`（`Issuer::Narrative(NarrativeId)` 与 `Command` 为唯一世界写入口）、`C-03/SAVE-14`（`Fact` 进哈希、`Narrative` 文本不在此）、`C-03/SAVE-21`（`narrative_log` 字段与本专题 `NarrativeRecord` 完全一致；不进 `world_hash` 但进整档校验）、`C-03/SAVE-22`（`external_inputs {seq,tick,kind:Llm/Manual/Patch,prompt_hash,body}`，本专题 `ExternalInput` 的 `task` 可并入 `body` 或作为元数据）、`C-04/GATE-15`（D9：同 seed+rule_hash+data_hash+命令日志+外部输入 → `world_hash` 与 `NarrativeLog` 哈希一致）。**不一致/待更新点（非 LLM 条款）**：R0 仍列 `C-03/CRATE-06 wb_script`（“VM 仅 P3 可选”）与 `C-04/GATE-13`“待激活（script-bench 不存在）”、`R0-OPEN-05` 仍称脚本实测依赖 `script-bench`；而 I-01 已裁决方案 B（数据 DSL，不建 `wb_script`，C-lite deferred，`synthesis/ideas/I-01-scriptable-creature-api/verdict.md`），且 `prototype/script-bench` 已出数（`synthesis/blueprint/prototype-results.md:80-171`）。建议 R0 owner 同步更新 CRATE-06/GATE-13/R0-OPEN-05；本专题不依赖脚本层，结论不受影响。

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
- **补充实测（I-01 `script-bench`，2026-12-17）**：同一“生物决策”逻辑的实测——单次 `think`：Rhai 1.27 16.17 µs、wasmi 2.0.6 0.418 µs、wasmtime 51 0.149 µs；N=4,000 次/tick：73.50 / 1.474 / 0.573 ms（4 ms 预算的 1837% / 36.9% / 14.3%）；wasm 每实体实例常驻 69.6–79.2 KiB，按每实体实例不可行（`synthesis/blueprint/prototype-results.md:80-171` §script-bench；`synthesis/ideas/I-01-scriptable-creature-api/verdict.md` 已裁决方案 B：数据 DSL，不建 `wb_script`）。这从实测侧印证：连“决策边界脚本”都必须错峰、预算与共享实例，LLM 更不应进入每 tick 热路径；截至本次核对，`evidence-ledger.md:392` 仍记 script-bench“尚未分配 EV-P 号”（`PERF_BUDGET.md:115` 预留 EV-P25…P28，`PERF_BUDGET.md:78` 仍写“不存在”），引用时以 `prototype-results.md` 为准并保留原型口径。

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

## 选型决策树 / 决策矩阵

### 1. 场景决策树

```text
Q0 目标是“世界观/叙事体验”还是“可长期运行、可存档、可回放的模拟”？
├─ 纯文字玩具、无规则引擎、无存档要求
│   └─ 选 30 式：两层/受控数值态 + 三级降级 + 双 system 隔离 + {state,raw,warnings}
│      （仍须补：超时、max_tokens、鉴权限流、schemaVersion、tick/日期注入）
└─ 可长期运行的世界
    ├─ Q1 模拟里是否已有确定性规则/实体/事件？ 否 -> 先把规则内核建起来，LLM 不参与
    └─ 是 -> 继续
        ├─ Q2 只做“叙事/评语/编年史”增强，不改任何数值？
        │   ├─ 是 -> 选 33 式“叙事外挂”：后台队列 + 主线程落库 + 快照持久化 + 候选集 + 模板兜底
        │   └─ 否 -> Q3
        ├─ Q3 需要“每角色/每单位”自主决策？
        │   ├─ 规模 ≤ 10¹、节奏 ≤ 月级、可接受高成本 -> 可选 28 式“闭集提案 + 规则裁决”
        │   └─ 规模 ≥ 10² -> 规则 + 考虑式事件 + 模板事件层；LLM 只做宏观领袖/外交/史官
        └─ Q4 玩家能写自由文本（外交/政策/神谕）并影响世界？
            ├─ 只影响“关系/稳定/经济”等低风险字段 -> 29 式增量 + 双层 clamp + 白名单
            └─ 影响条约/领土/战争/实体生死 -> 必须走 28 式合法动作 + 裁决器；
               外交用“表演 + 独立裁判”，裁判看世界状态；结果落 Fact/EventLog
```

### 2. 项目路线对照矩阵

| 维度 | 28 | 29 | 30 | 33 | 27（对照） | 自研建议（专 17） |
|---|---|---|---|---|---|---|
| 规则裁决权在代码 | ✓ | ✓（弱，仅 clamp） | ✗ | ✓ | ✓ | ✓ 必须 |
| 状态契约 | 注册表 + 动态候选 + 二次校验 | 固定字段增量 + 双 clamp | 开放两层数值 | 候选集 + 固定 JSON | 数据定义 + 考虑式事件 | 受控 schema + 候选 + 双层钳制 |
| 记忆/上下文 | 事实/故事 + 观察者投影 | 静态 brief + 动态摘要 + 延迟后果 | 无 | 断代史/评语 | 全局/个人事件史 | FactLog + 观察者投影 + 摘要 + 延迟后果 |
| 成本治理 | 强（网关 + 六层阀门） | 中（分频 + 截断） | 无 | 中（100/局 + 熔断） | 无 LLM | 网关 + 六层阀门 + 硬预算熔断 |
| 离线可复现 | `test_mode` 整局 | 无 | 无 | 快照防翻变（无回放） | 无读档 | 录制回放 + `test_mode` + ExternalInput |
| 存档/持久化 | SQLite + section | JSON + 10 快照 | 无 | 快照 v5 + LLM 分区 | 只导出不读档 | 快照 + narrative/external 段 |
| 错误可见/诊断 | 日志 warning，无 UI | 日志 warning，静默 | `{raw,warnings}` 双通道（仅类型） | 四态 + RejectReason | 无 | 差分 warnings + 审计 + last_rejected |
| 测试 | 164 文件 + test_mode | 无 | 52 纯函数单测 | 41 套件（含 LLM） | 1020 行 tests | 契约/回放/向量集三件套 |
| 适用规模 | 10¹ LLM 角色 | 单玩家/单国 | 单浏览器 | 单人游戏 | 数百—数千角色（无 LLM） | 世界规则无上限；LLM 限 10¹ 对象 |

### 3. 任务类型 → 推荐形态（“何时用什么、何时不要用”）

| 任务 | 推荐形态 | 参照 | 不推荐的代价 |
|---|---|---|---|
| 个体日常行为/寻路/战斗/经济/生死 | 确定性规则、状态机/效用/考虑式事件；**不用 LLM** | `28` 动作/战斗规则；`27` 人生事件；`16` rtsim | 每 tick 调 LLM：成本线性爆炸、不可回放、不可测 |
| 宏观领袖/王朝/宗教每 N 年策略 | 低频选择型提案：合法动作清单 + 动态参数候选 + 二次校验 | `28` `can_possibly_start`/`commit_next_plan` | 开放式目标直写状态：不守恒、无候选、难审计 |
| 玩家自由文本政策/行动 | 单次增量 JSON + 解析层/引擎层双 clamp + 白名单字段 + 延迟后果 | `29` `_parse_action_json`、`PendingConsequence` | 自由文本直改状态：不守恒、目标国可能不存在 |
| 外交/谈判/结盟 | 表演流式回复 + 独立裁判 JSON（看世界状态、枚举单源） | `29` 双调用 | 单调用既演又判：数值随表演漂移；裁判不看世界易奖励恒 0 |
| 重大事件扩写/编年史/墓志铭 | Fact 触发（种子化判定）+ LLM 扩写 + `cited_fact_ids` 校验；叙事不进事实记忆 | `28` `is_story`；`33` 史官 | 故事进记忆：幻觉污染；每件事都调：预算被噪声吃掉 |
| 开局世界观/地名/传说重写 | 分块（≤10 项/job）+ 数量/ID/长度/禁用机制词强校验 + 逐块 fallback + 总预算 | `28` `world_lore_rewrite` | 整篇一次生成：超时/失败粒度粗；原地改全局表：多局污染 |
| 命名/谥号/庙号/绰号 | 候选集选择 + 确定性风格哈希 + 重名检测 | `33` `LlmPromptBuilder`/`LlmResponseValidator` | 自由生成：重名/怪名/超长 |
| 高频路人/市井氛围 | 零 LLM 模板事件层（CSV + 概率 + 月上限） | `28` 背景板 NPC | 给路人调 LLM：预算被噪声吃掉 |
| 只有数值字典的“文字推演 toy” | 30 式受控开放 schema + 三级 sanitize + `{state,raw,warnings}`；显式声明无规则/无存档 | `30` | 当成正式模拟：键漂移、失忆、时间感缺失 |
| 外部 AI 玩家/导演/调试代理 | 权限位 + 回合门 + 消息总线 + 只读视图 + Intent，经裁决器入队 | `32` 会话层；`34` 权威主机 | 直接反射写世界：绕过规则、可作弊、不可审计 |

## 避坑清单

1. **LLM 直接写状态 / 全量替换** — 现象：键膨胀、语义重复、失忆（改一个键就丢旧数据）、无法守恒。证据：`30-worldbox-llm:server.js:228-272`、few-shot 同义键混用（`:52,55`）；`29` 把大量状态交由 LLM 增量。规避：规则独享写权；受控 schema（核心层封闭 + 扩展层别名/并集回填/键数上限/变化率）；叙事只进 `NarrativeLog`。
2. **每 tick / 每 NPC 调 LLM** — 现象：成本随人口线性爆炸、延迟不可控、无法回放。证据：`28` REPORT §12.8（9 NPC 才成立）；`37` Generative Agents 成本与限流警示（`external/_extracted/35.md:105`）。规避：仅在决策边界/事件触发；背景板模板层；每世界硬预算与熔断。
3. **无超时 / 无取消 / 无 `max_tokens` / 孤儿异步任务** — 现象：挂起请求锁死循环、读档后旧结果写回、任务泄漏。证据：`30` 全仓无 `AbortController/timeout/max_tokens`（`public/index.html:773-790`）；`28` `MutualAction` `create_task` 不取消（`mutual_action.py:358-388`）。规避：任务表 + 超时中止 + `generation` 令牌 + 读档/重置统一 cancel；仅在 `Phase::Command` 收割。
4. **在模拟线程持锁等 LLM** — 现象：整个世界停摆、输入冻结。证据：`28` 扮演模式明确 prepare→LLM（锁外）→commit（`roleplay_service.py:416-440`）；`33` 后台只做 HTTP、写库只在主线程 `Pump()`（`LlmEmperorService.cs:68-96`）。规避：IO 后台线程 + mpsc channel + 主线程收割；模拟线程永不 await 网络。
5. **静默归零 / `except: pass` / 被拒原因不回灌** — 现象：坏 JSON 长期存在无人知；角色反复提被拒动作“发呆”。证据：`29` `ai_service.py:686-701`、`routers/game.py:231-249`；`28` `action_mixin.py:74-124`；`30` warnings 文案与实际不符（`server.js:392-412`）。规避：raw↔sanitized 差分 warnings；`last_rejected` ≤3 回灌；审计 JSONL；失败保留旧摘要。
6. **提示词与引擎各写一份枚举/范围** — 现象：条纹不生效（奖励恒 0）、前后端阈值不一致。证据：`29` `ai_service.py:868` vs `game_engine.py:624-625`（trade|military|diplomatic vs commercial/diplomatique/militaire）。规避：枚举/范围从代码常量渲染进 prompt 与 schema；逐字段契约测试。
7. **写了规则但没有写入入口 / 只展示不生效** — 现象：整套系统不可达（战争、制裁）、UI 数字不驱动规则。证据：`29` `at_war_with` 仅 `game_engine.py:851-856` 在同盟防御时写；`economy_modifier` 不参与 tick（REPORT）。规避：每个字段列“写者/读者/触发/测试”四列清单；端到端测试；UI 标注。
8. **死配置 / 死 mock / 空壳相位** — 现象：改配置无效果，误以为仍在运行。证据：`28` `RelationResolver` 零调用（`relation_resolver.py:23,68,177`）、`history_influence` 死档位、`phase_handle_interactions` 空函数（`social.py:7-15`）。规避：注册表↔调用点 CI 双向检查；无调用链即删除。
9. **参数用显示名当主键 + 候选硬截断前 20** — 现象：重名/改名破坏计划；头部偏置，后面的角色永不可选。证据：`28` `param_options.py:11,220-247`。规避：稳定 ID + 显示名分离；按相关度排序/分页；截断需记录 warning。
10. **发明不存在的实体 / 坐标交给模型** — 现象：悬空关系、POI 坐标乱飞。证据：`29` `relation_changes` 不校验目标国（`ai_service.py:663-668`）、POI 坐标改为规则抖动（`:67-72,632-641`）。规避：候选 `⊆` 校验；坐标/拓扑/实体存在性由规则生成。
11. **故事正文进入事实记忆/规则输入** — 现象：幻觉自我强化、历史被文本改写。证据：`28` `is_story` 不进长期记忆（`event.py:14-40`）；`33` 候选+事实约束（`LlmPromptBuilder.cs:95-124`）。规避：`Fact` 与 `NarrativeRecord` 分层；摘要带 `source_event_ids`；故事不写回状态。
12. **读档后重算 / 重写历史叙事** — 现象：同一帝王评语、同一事件文本读档后翻变。证据：`33` `LlmCommentStore.cs:24-46`（“这比没有评语更糟”）、`ZhuluSaveCore.cs:294-306`。规避：叙事与 LLM 结果必须进快照；读档不重调 LLM。
13. **把 LLM 当随机数源 / 靠 temperature 复现** — 现象：同局不可复现、CI 无法断言。证据：`30` 仅 temperature；`29` 无种子；`12` 种子同步不保证一致（`NetClient.java:630-633`）。规避：世界 RNG 独立；LLM 输出录为 `ExternalInput`；触发概率种子化；回放重放录制。
14. **无 `schemaVersion` 的软兼容** — 现象：旧档/旧录制/旧响应无法迁移；字段悄悄失效。证据：`30` 三处无版本软兼容（`public/index.html:500-530`）；`29` Treaty 枚举注释为法文。规避：所有提案/事件/存档/录制带 `schemaVersion` + `migrate(vN→vN+1)` 纯函数 + golden 夹具。
15. **双份契约/双份 sanitize 漂移** — 现象：前后端对同一响应归一结果不同、warnings 与实际不符。证据：`30` `server.js:202-272` vs `public/index.html:560-583`；`fallbackKeys` 死分支（`server.js:202-219`）。规避：单一实现（Rust 侧）+ 测试向量驱动两端；死分支删除或接线。
16. **公共部署共享 Key / CORS 全开 / 无鉴权限流** — 现象：任意调用者消耗服务端额度、Key 明文进 localStorage。证据：`30` `server.js:286-300`、`public/index.html:493-494`。规避：每用户认证 + 限流 + 每世界预算；Key 只存环境变量/钥匙串；日志截断 raw（≤2 KiB）。
17. **LLM 输出含玩家/Mod 文本直接拼进格式消息** — 现象：提示注入可改变输出结构或越权。证据：`30` 双 system 隔离（`server.js:326-348`、`test/server.test.js:370-378`）。规避：内容与格式分消息；用户文本不携带格式契约；输出始终按 schema 校验。
18. **全局静态表被 LLM 结果原地改写 / 配置 import 时绑定** — 现象：多局互相污染、切语言后仍用旧模板。证据：`28` `world_lore_rewrite/apply.py:15-60`、`relation_delta_service.py:25`。规避：每世界一份数据副本；模板/配置调用时读取。
19. **同月事件 finalize 才入库** — 现象：同月因果链断档（第 6 相位动作第 10 相位读不到）。证据：`28` `finalizer.py:16-56`（REPORT §12.5）。规避：本 tick `FactSlice` 供叙事/规则查询；叙事输出下一 tick 生效即可。
20. **把“故事扩写”当 Story Sifting** — 现象：以为已有“模式筛选/重要性排序”，实际只是概率触发生成。证据：`27` 无筛选模块；`37` 检索命中 0；`28` `StoryEventService` 是扩写不是 sifting。规避：自建确定性故事筛选（事件模式 DSL + 重要性评分），把筛选结果（带事件 ID）交 LLM 扩写。
21. **开放字段无限膨胀 / 缺键静默消失** — 现象：prompt 越来越长、成本单调上升、重要指标丢失。证据：`30` 状态无键数上限、只遍历新输出键。规避：核心层白名单 + 扩展层每类键数上限、缺失键回填、变化率上限。
22. **对模型输出做“看起来对”的二次推断** — 现象：从 `narrative` 文本猜测数值、或把 LLM 摘要当事实用在规则里。证据：`29` 摘要无来源、`is_story` 原则；`33` “只给事实不给结论”。规避：一切数值来自结构化字段，一切事实来自 Fact；文本只用于展示。

## 对自研 WorldBox-like 的行动项（Must / Should / Nice）

> 路线总纲：新增可选 crate `wb_narrative`（feature = `narrative`，默认关闭），只经 `wb_api` 与模拟内核交互；`wb_sim` 不依赖它。数据流：`Phase::Command` 收割 `ProposalEnvelope` → `Adjudicator` → `NarrativeLog`/`NarrativeCmd`；`Phase::Event` 产 `Fact` → 种子化触发 → 入队 `NarrativeRequest`；后台线程 IO，不持 `World`。

### Must（P0–P1 必须落地；不做就会在一致性/成本/可复现上翻车）

- **M1 定位与边界：可选、默认关闭、模板兜底** — 技术方案：`narrative.enabled=false` 默认；`feature=narrative` + 配置双闸；无 Key/关开关时全部任务走 `Template`/`test_mode`；本地模板事件层（市井/商贩/巡逻/庆典）与 LLM 扩写并存；UI 显式标注“AI 生成文本”。参考：`33-zhulu-rebuild:Scripts/Interop/LlmClient.cs:100-160`（允许空 Key 接本地端点）、`LlmEmperorService.cs:68-96`；`28-cultivation-world-sim:static/config.yml:94-101`；`30-worldbox-llm:server.js:326-348`（双 system 隔离）。工作量：1–2 人日；风险：低。
- **M2 冻结契约与数据结构** — 技术方案：`Fact{id,tick,kind,subjects,place,source,caused_by,is_major}`、`NarrativeRecord{id,task,tick,locale,text,cited_fact_ids,prompt_hash,model,source}`、`ProposalEnvelope{schema_version,task,world_id,tick,model,prompt_hash,raw,body,warnings,source}`、`Adjudication{accepted,rejected,warnings,facts,feedback}`、`TaskSpec`；全部带 `schema_version` 与迁移函数。参考：蓝图 §4.4（`synthesis/blueprint/research-multiplayer-mod-llm.md:1039-1134`）；`28` 的 `Event`/`SingleChoiceDecision`；`30` 的 `{state,raw,warnings}`。工作量：2–3 人日；风险：中（契约一旦定稿再改成本高）。
- **M3 任务注册表 + 动态候选 + 单一数据源枚举** — 技术方案：`TaskSpec` 注册表为唯一来源（模型档位、模板、schema、解析器、fallback、预算）；prompt 中的枚举/范围由代码常量渲染；选择型任务由引擎生成“合法动作清单 + 动态参数候选”（稳定 ID，≤40 分页）；提交时 `can_start`/候选 `⊆` 二次校验；`rejected` 回灌 `last_rejected`。参考：`28-cultivation-world-sim:src/classes/actions.py:39-58`、`action/param_options.py:11,15-40`、`core/avatar/action_mixin.py:74-124`；`33` 候选集与 validator；`29` 枚举错配反例。工作量：4–6 人日；风险：中。
- **M4 记忆与上下文：FactLog + 观察者投影 + 摘要 + 延迟后果** — 技术方案：append-only `FactLog`（按 tick/ID 有序）；观察者投影按“参与/传播/同地（可配）”裁剪；`ChronicleBrief{bullets:[{text, source_event_ids}]}` 增量合并（每次 ≤5 bullet × ≤60 字）；`PendingConsequence{id, due, title, caused_by_event_id, scale_aware, fired}` 由规则触发，不由 LLM 二次生成；上下文固定槽位 `static brief + dynamic brief + recent facts K + pending M + time(tick/date/dt) + candidates + last_rejected`，`truncate_to_budget`。参考：`28-cultivation-world-sim:src/classes/event.py:14-40`、`src/classes/event_storage.py:91-150`、`src/classes/event_renderer.py:10-42`；`29-phos:backend/app/services/ai_service.py:48-64,924-960`、`game_engine.py:296-318,743-773`。工作量：6–8 人日；风险：中（观察者投影与传播的性能/正确性）。
- **M5 统一网关 + 超时/取消/重试/失败分类** — 技术方案：`LLMGateway.call_task` 单入口；全局信号量 4（1–16）；每任务 `timeout_ms`/`max_tokens`/`max_retries≤2`；HTTP 失败分类：401/403 熔断、429/5xx 指数退避 ≤2、400/解析失败不重试、超时中止；`test_mode` 未知任务失败封闭；`ContextVar`/作用域而非全局开关；禁止 provider 直调（类型系统 + CI 检索）。参考：`28-cultivation-world-sim:src/utils/llm/client.py:281-293,325,380,444,473-496`、`src/utils/llm/test_mode_fallbacks.py:41-77`；`33-zhulu-rebuild:Scripts/Interop/LlmClient.cs:56-70,100-160`。工作量：4–6 人日；风险：中。
- **M6 硬预算与熔断** — 技术方案：每世界每日 `max_calls=400` / `max_tokens=300k` / 可选 `max_cost`；任务优先级队列；超限熔断（禁用 Normal、Fast 降模板、记 `Fact::LlmBudgetExhausted` 一次、通知玩家）；按事实类型概率触发（战斗 0.4、关系 0.6、社交 0.08 等可配）；背景板零 LLM 层。参考：`28` 六层阀门（`static/config.yml:59-122`）；`33` 每局 100 次 + 熔断不耗额度（`LlmEmperorService.cs:220-262`）；蓝图 §4.6。工作量：3–4 人日；风险：低中。
- **M7 离线可复现：录制/回放 + ExternalInput + 快照持久化** — 技术方案：`recordings/<world_id>/llm.jsonl`（key=blake3(规范化上下文)，不含时间戳/主机名）；`ReplayPolicy::{Strict,RecordIfMiss,Record,Template}`；LLM 最终 `ProposalEnvelope` 裁决后写入 `ExternalInput::Narrative{seq,tick,task,prompt_hash,body_canonical}`；存档段 21 `narrative_log`、段 22 `external_inputs`；读档不重调 LLM；CI 跑 `--llm-replay strict`；D9 不变量。参考：`33` 快照分区（`ZhuluSaveCore.cs:294-306`、`LlmCommentStore.cs:24-46`）；`13-widelands:src/logic/replay.cc:53-268`；`17-project-alice:tests/determinism_tests.cpp:95-119`；蓝图 §4.5/§5.1。工作量：5–7 人日；风险：中（规范化与录制体积）。
- **M8 IO 隔离与生命周期** — 技术方案：`wb_narrative` 后台线程只做 HTTP/解析/录制；`NarrativeRequest` 经 mpsc 发出、`ProposalEnvelope` 经 mpsc 收回，只在 `Phase::Command` 收割；每请求带 `generation=(world_id,epoch)`；读档/换世界/撤销时 `generation+=1` 并 `cancel_all()`；同任务两次调用（回复+裁判）在调度器内串行。参考：`28` `roleplay_service.py:416-440`、`session.py:56,252-275`；`33` `LlmEmperorService.cs:68-96`；蓝图 §4.3/§5.2.2。工作量：4–5 人日；风险：中。
- **M9 安全与内容治理** — 技术方案：双 system 隔离 + 注入测试；所有 ID 来自候选集并做 `⊆`；Key 只存环境/钥匙串、不写存档/日志；日志 raw 截断 ≤2 KiB；公共部署禁共享服务端 Key；生成文本标注“AI 生成”；叙事可隐藏/重生成但不改历史事实。参考：`30-worldbox-llm:server.js:326-348`、`test/server.test.js:370-378`、`server.js:286-300`（反例）；蓝图 §4.7。工作量：2–3 人日；风险：低中。
- **M10 叙事触发种子化 + 类型隔离** — 技术方案：`trigger(task, fact) = hash01(world_seed, SystemId::Narrative, fact.id, tick) < p[fact.kind]`；`Fact`（规则、进事件史/哈希）与 `NarrativeRecord`（模板/LLM、进叙事日志、不进 `world_hash`）分层；`Fact.source=Narrative` 不进规则记忆索引；`story.extend.cited_fact_ids ⊆ 输入 fact_ids`。参考：`28-cultivation-world-sim:src/classes/event.py:14-40`、`src/classes/story_event_service.py:16-60`；`33` 快照；蓝图 §4.4/§4.5。工作量：2–3 人日；风险：低。

### Should（P1–P2 显著提升质量）

- **S1 外交双调用（表演 + 独立裁判）** — 技术方案：`diplomacy.reply.v1`（Normal、流式、≤400 字）+ `diplomacy.judge.v1`（Fast、15s、200 tokens）；裁判输入带当前关系/条约/战争/稳定度/GDP；枚举从代码常量生成；裁判结果经 `Adjudicator` 世界校验 + 引擎层 clamp + 白名单效果；条约奖励按同一枚举查表。参考：`29-phos:backend/app/services/ai_service.py:847-890`、`game_engine.py:580-640`、`routers/diplomacy.py:167-212`。工作量：4–6 人日；风险：中。
- **S2 宏观策略提案（低频、可选）** — 技术方案：王朝/宗教/公会每 3 年（可配）一次 `policy.propose.v1`，从“合法动作清单 + 动态参数候选（≤40，分页）”中选；`can_start` 二次校验；每政权冷却与配额；失败静默丢并回灌原因。参考：`28` `actions.py:39-58`、`action_mixin.py:74-124`；`29` 增量思路（但只允许白名单字段）。工作量：5–7 人日；风险：中高（玩法平衡与成本）。
- **S3 开局世界观/地名/传说重写** — 技术方案：分块（≤10 项/job）+ 强校验（列表长度=输入、ID 精确、name≤40、desc≤260、禁机制词表）+ 逐块 fallback（保留原名/模板）+ 总预算 240s/60s/20s + 并发窗口；结果写“本局数据副本”而非全局静态表；支持多语言。参考：`28-cultivation-world-sim:src/systems/world_lore_rewrite/runner.py:31-50,103-127`、`validation.py:73-115`。工作量：4–5 人日；风险：中。
- **S4 诊断与可观测面板** — 技术方案：审计 JSONL（task/model/prompt_hash/tokens/latency/retry/parse_failed/warnings/fallback_used/fallback_reason/rejected_plans）；UI 提供 raw↔sanitized 对照与差分 warnings；`source∈{Llm,TestFallback,Replay,Template}`；四态状态（未生成/排队/完成/失败）+ `LastRejectReason`。参考：`30-worldbox-llm:public/index.html:643-681`；`28` `single_choice/models.py:12-59`；`33` `LlmEmperorService.cs:22-34`。工作量：3–4 人日；风险：低。
- **S5 命名/谥号/绰号/传奇生成** — 技术方案：候选集（姓氏桶/年号池/谥字/庙号池）+ 确定性风格哈希（`StableHash32(emperor_key) % styles`）+ 重名检测 + 禁用词；LLM 只选候选、写短评；本地模板兜底。参考：`33-zhulu-rebuild:Scripts/Interop/LlmPromptBuilder.cs:6-24,95-124`、`LlmResponseValidator.cs:60-92`。工作量：3–4 人日；风险：低。
- **S6 外部 AI 控制面（可选）** — 技术方案：若做 AI 导演/多 AI 玩家：4 角色权限位、回合门、有界消息总线（单调 seq 游标、drop-oldest）、只读 `WorldView`、Intent 经 `Adjudicator`；多人时由权威主机统一调 LLM 并广播 `NarrativeRecord`。参考：`32-worldbox-mcp:mod/src/WorldBoxBridge/Session/Permission.cs:3-60`、`MessageBus.cs:18-60`；`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702`。工作量：与 23 章协同，8–12 人日；风险：中高。
- **S7 确定性故事筛选模块（自建）** — 技术方案：事件模式 DSL（角色约束/时间窗/事件序列/因果链 `caused_by`）+ 重要性评分（稀有度/中心度/后果/波及数）+ 防重复冷却；只把筛选出的 `candidate_stories`（带事件 ID）交 LLM 扩写；绝不把 LLM 叙事当作筛选输入。参考：`27-neighborly` 无筛选（REPORT §11/§12）；`37` 检索 0；`28` 事件表可作数据底座。工作量：6–8 人日；风险：中（属自研新模块）。
- **S8 一游戏年调用量估算与基准** — 技术方案：按概率表与玩家行为模拟 1 游戏年，统计各任务调用数/tokens/成本；写入 24 章验收；上线前跑 dry-run；压测 LLM 故障注入（超时/401/429/坏 JSON）。参考：`29` REPORT §8.3 的调用预算推算方法；蓝图 §4.6/§4.8 的 LLM-T01…T16。工作量：2–3 人日；风险：低。

### Nice（增强与长期）

- **N1 本地端点/多后端适配**：`provider ∈ {none, openai_compatible, anthropic, local}`，空密钥允许本地 vLLM/Ollama；协议/传输可注入以便单测退避与熔断。参考：`29-phos:backend/app/services/ai_service.py:148-286`；`33-zhulu-rebuild:Scripts/Interop/LlmClient.cs:56-70`。工作量：3 人日；风险：低。
- **N2 回放分叉与反事实**：基于录制文件与种子做“同一历史、不同外部输入”的分叉；用于平衡测试与“如果当时”演示。参考：`37` Generative Agents fork 存档与 replay 思路（`external/20-generative-agents.md`）；`33` 不翻变原则。工作量：4–5 人日；风险：中。
- **N3 多语言叙事与本地化**：`NarrativeRecord.locale`；模板与 LLM 均按 locale；摘要/候选文字统一；缺键告警。参考：`29` 的 `x-api-language` 与 `config.language`；`28` `.po`/模板 6 语言。工作量：3 人日；风险：低。
- **N4 “重新生成/隐藏”叙事仅展示层**：玩家可对单条叙事重生成或隐藏，不改历史事实与 `Fact`；新文本作为同一 `NarrativeRecord` 的替代版本进展示层，带 `source` 与 `prompt_hash`。参考：`30` 的日志/原始对照；蓝图 §4.7。工作量：2–3 人日；风险：低。
- **N5 传奇/碑文/传说书内容生成**：从重大 `Fact` + `LifeArchive` 生成墓志铭、家族传说、地方志；输出 `cited_fact_ids`；只入叙事日志，不进规则。参考：`28` `is_story` 与 `world_lore_rewrite`；`33` 断代史；蓝图 §4.1。工作量：4–6 人日；风险：中（质量与成本）。
- **N6 叙事质量与幻觉评测集**：固定事实集 + 提示词/模型版本矩阵 + 断言（不出现输入外专名/数字、引用 `⊆`、长度、禁用词、JSON 合法率、成本/延迟）；每次模型升级跑一遍。参考：`30` 的 52 项纯函数测试思想；蓝图 LLM-T01…T16。工作量：3–4 人日；风险：低。

## 证据锚点汇总

> 说明：标 ★ 者为 2026-12-17 本次直接在 `repos/<id>/` 对应行段回读核验；未标 ★ 者来自已回查的 `REPORT.md`/专题深挖 `DEEP_DIVE` 的源码锚点（其行号以报告为准，本次未逐行重读源码）；两者均为真实存在的路径/符号。共 95 条。

**28-cultivation-world-sim（28 条）**
1. ★ `28-cultivation-world-sim:src/classes/ai.py:50-120` — `LLMAI._decide`：每空闲角色一次 JSON，解析容错、情绪回退、无有效动作则跳过
2. ★ `28-cultivation-world-sim:src/classes/actions.py:39-58` — `get_action_infos` 用 `can_possibly_start()` 动态过滤动作
3. ★ `28-cultivation-world-sim:src/classes/action/param_options.py:11,15-40` — `MAX_PARAM_OPTIONS=20`、13 种 `ParamOptionSource`、`build_param_options`
4. ★ `28-cultivation-world-sim:src/classes/action/param_options.py:220-247` — `_avatar_options` 用显示名作 `value`（带 `id`）并 `_limit_options`
5. ★ `28-cultivation-world-sim:src/classes/core/avatar/action_mixin.py:74-124` — `commit_next_plan` 二次 `can_start`；失败只 warning
6. ★ `28-cultivation-world-sim:src/sim/simulator_engine/phase_registry.py:135-165` — `SIMULATION_PHASES` 29 相位有序元组
7. ★ `28-cultivation-world-sim:src/sim/simulator_engine/context.py:12-40` — `SimulationStepContext.create` 抓在世角色快照
8. ★ `28-cultivation-world-sim:src/sim/simulator_engine/finalizer.py:16-56` — 去重、1 跳观察传播、`add_event`、`month_stamp += 1`
9. ★ `28-cultivation-world-sim:src/sim/simulator_engine/phases/actions.py:11-35,79-102` — 决策对象筛选、补跑上限 `max_action_rounds_per_turn`
10. ★ `28-cultivation-world-sim:src/classes/event.py:14-40` — `Event` 字段：`is_major`/`is_story`/`event_type`/`render_params`/`observations`
11. ★ `28-cultivation-world-sim:src/classes/event_storage.py:91-150` — SQLite 四表 `events/event_avatars/event_sects/event_observations` 与索引
12. ★ `28-cultivation-world-sim:src/classes/close_relation_event_service.py:16-22` — 亲密传播权重 90/70
13. ★ `28-cultivation-world-sim:src/classes/event_renderer.py:10-42` — `render_observed_event` 按观察者视角改写文本
14. ★ `28-cultivation-world-sim:src/sim/simulator_engine/phases/social.py:7-15` — `phase_handle_interactions` 空壳相位
15. ★ `28-cultivation-world-sim:src/utils/llm/test_mode_fallbacks.py:41-77` — 16 个任务的确定性 fallback、`TestModeLLMUnavailable`、未知任务失败封闭
16. ★ `28-cultivation-world-sim:src/utils/llm/client.py:281-293,325,380,444,473-496` — 信号量重建、`urlopen(timeout=120)`、`max_parse_retries`、`call_llm_with_task_name`
17. ★ `28-cultivation-world-sim:src/classes/mutual_action/mutual_action.py:358-388` — `loop.create_task` 发起 LLM 响应并跨月轮询；无 cancel
18. ★ `28-cultivation-world-sim:src/classes/relation/relation_resolver.py:23,68,177` — `RelationResolver` 定义与调用点（`src/` 内无外部调用方）
19. ★ `28-cultivation-world-sim:src/classes/relation/relation_delta_service.py:25,49-81` — `TEMPLATE_PATH` 类定义时绑定；LLM delta 双向钳制
20. ★ `28-cultivation-world-sim:src/systems/world_lore_rewrite/runner.py:31-50,103-127` — 总 deadline、分批窗口、按剩余预算决定重试
21. ★ `28-cultivation-world-sim:src/systems/world_lore_rewrite/validation.py:73-115` — 数量/ID 精确匹配、`name≤40`、`desc≤260`、禁用机制词
22. ★ `28-cultivation-world-sim:src/systems/background_npc/service.py:30-60` — 背景板 NPC `action_echo_prob=0.15` 与月上限
23. ★ `28-cultivation-world-sim:src/classes/story_event_service.py:16-60` — `StoryEventKind` 与按类型概率（含 gathering=1.0）
24. ★ `28-cultivation-world-sim:src/systems/single_choice/models.py:12-59` — `ChoiceSource{LLM,PLAYER_ROLEPLAY,FALLBACK}`、`FallbackPolicy`、`SingleChoiceDecision`
25. ★ `28-cultivation-world-sim:src/server/services/roleplay_service.py:416-440` — prepare（持锁）→LLM（锁外）→commit/rollback（持锁）
26. ★ `28-cultivation-world-sim:src/server/runtime/session.py:56,252-275` — `_mutation_lock` 与 `run_mutation`
27. ★ `28-cultivation-world-sim:static/config.yml:8-35,37-56,94-122,145-180` — 任务档位、重试、世界重写预算、背景 NPC 概率/月上限、故事概率、关系参数
28. `28-cultivation-world-sim:src/classes/core/avatar/prompt_context.py:9-40` — 决策 prompt 注入大事 4 + 小事 4 + 同区可观察角色 8（REPORT/SUMMARY 锚点）

**29-phos（13 条）**
29. ★ `29-phos:backend/app/services/ai_service.py:48-64` — `_build_nation_context`：`nation_brief` + `dynamic_brief`，都空退 `description`
30. ★ `29-phos:backend/app/services/ai_service.py:622-640,686-701` — 贪婪正则取 JSON、归一化、钳制、异常静默全零
31. ★ `29-phos:backend/app/services/ai_service.py:847-890` — 外交裁判提示词与 `_parse_diplomatic_effect`；`:868` 枚举 `trade|military|diplomatic`
32. ★ `29-phos:backend/app/services/ai_service.py:924-960` — `update_dynamic_brief`：取 `recent_events[-6:]`、3–5 条英文 bullet
33. `29-phos:backend/app/services/ai_service.py:704-758` — `generate_turn_events` 忽略 `world_state` 参数（REPORT §4.2/§6.2）
34. `29-phos:backend/app/services/ai_service.py:459-462` — 行动裁定只看 `list(world_state.items())[:12]` 稳定度（REPORT/DEEP_DIVE）
35. `29-phos:backend/app/services/game_engine.py:212-318` — `apply_action_result_to_session` 引擎层再 clamp 与写入
36. ★ `29-phos:backend/app/services/game_engine.py:296-318` — `future_events[:2]` → `PendingConsequence`（`months_ahead 1–4`）
37. ★ `29-phos:backend/app/services/game_engine.py:580-640` — `apply_diplomatic_effects`；`:624-625` 条约奖励按 `commercial/diplomatique/militaire`
38. ★ `29-phos:backend/app/services/game_engine.py:743-773` — `_fire_pending_consequences` 到期生成 `WorldEvent(triggered_by_player=True)`
39. ★ `29-phos:backend/app/services/game_engine.py:851-856` — 全仓 `at_war_with` 唯一写入处（同盟防御）
40. ★ `29-phos:backend/app/routers/game.py:231-249` — `turn % 3 == 0` 刷新 `dynamic_brief`；失败 `except: pass`
41. ★ `29-phos:backend/app/routers/diplomacy.py:167-212` — SSE：流式回复 → 存消息 → 裁判 → 应用效果 → done
42. ★ `29-phos:backend/app/models/game.py:85-94` — `PendingConsequence` 字段表

**30-worldbox-llm（14 条）**
43. ★ `30-worldbox-llm:server.js:12-26` — `SHARED_CONSTRAINTS` 输出格式契约（两层、禁数组/null/布尔/字符串、0–1,000,000）
44. ★ `30-worldbox-llm:server.js:167-196` — `extractJSON`（围栏→贪婪花括号→直解析）、`coerceNumber`
45. ★ `30-worldbox-llm:server.js:202-219` — `safeNumber`：钳制→继承旧值→`fallbackKeys`（生产未传）→0
46. ★ `30-worldbox-llm:server.js:228-272` — `sanitizeState`：根校验、flat 包装、标量大类包 `{"数值":n}`、全量替换
47. ★ `30-worldbox-llm:server.js:286-300` — `/evolve` 使用 `DEFAULT_API_URL/DEFAULT_API_KEY/DEFAULT_MODEL` 环境回退
48. ★ `30-worldbox-llm:server.js:304-322` — custom 温度钳 0–2；preset 模式显式 temperature 未钳制
49. ★ `30-worldbox-llm:server.js:326-348` — userMessage 仅神谕+状态；双 system 消息；`response_format:json_object`
50. ★ `30-worldbox-llm:server.js:370-390` — 解析失败 502+raw；成功返回 `{state, raw, warnings}`
51. ★ `30-worldbox-llm:server.js:392-412` — `summarizeWarnings` 只查类型；文案与实际行为不符
52. ★ `30-worldbox-llm:public/index.html:560-583` — 客户端镜像 sanitizer（标量大类不包对象→双端漂移）
53. ★ `30-worldbox-llm:public/index.html:643-681` — “规范化/原始输出”双标签页与 warnings 告警条
54. ★ `30-worldbox-llm:public/index.html:773-790` — `startCountdown` 1 秒倒计时 + `paused/requesting` 门控
55. ★ `30-worldbox-llm:public/index.html:500-530` — 配置加载的三处无版本号软兼容
56. ★ `30-worldbox-llm:test/server.test.js:370-378` — “自定义提示词不含格式规则”的契约测试

**33-zhulu-rebuild（10 条）**
57. ★ `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:16-34` — `TimeoutSeconds=30`、`MaxChars=200`、`MaxRequestsPerGame=100`、`LlmAiStatus` 四态
58. ★ `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96` — 线程模型注释、串行单在途、幂等与主线程 `Pump`
59. ★ `33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:220-262` — 熔断拒绝不耗额度、每局上限、幂等去重、后台 worker
60. ★ `33-zhulu-rebuild:Scripts/Interop/LlmClient.cs:56-70` — 401/403 立即熔断、解析失败不重试、绝不向调用方抛异常
61. ★ `33-zhulu-rebuild:Scripts/Interop/LlmClient.cs:100-160` — 允许空 Key；失败分类（Timeout/ParseFailed/额度耗尽 finish_reason）
62. ★ `33-zhulu-rebuild:Scripts/Interop/LlmPromptBuilder.cs:6-24,95-124` — 两条原则、候选集只能选、铁律“只用给定事实”
63. ★ `33-zhulu-rebuild:Scripts/Interop/LlmResponseValidator.cs:38-92` — 候选集为空回退本地、谥字/庙号 `⊆` 候选、`shift∈{-1,0,1}`
64. ★ `33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46` — “非确定性必须落快照”、`SectionName="llm_comments"`
65. ★ `33-zhulu-rebuild:Scripts/Interop/LlmChronicleStore.cs:37` — 断代史分区 `llm_chronicles`
66. ★ `33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:294-306` — 把 `LlmCommentStore`/`LlmChronicleStore` 注册进快照 v5

**27-neighborly（3 条）**
67. ★ `27-neighborly:src/neighborly/systems.py:782-835` — `LifeEventSystem`：阈值 0.5、加权抽 1、`dispatch()`
68. ★ `27-neighborly:src/neighborly/life_event.py:288-318` — `get_probability`：正分累加、0 否决、负分忽略、算术平均
69. ★ `27-neighborly:src/neighborly/life_event.py:320-331,351-372` — `dispatch` 先写个人/全局事件史再 `execute()`；`PersonalEventHistory`

**32-worldbox-mcp（3 条）**
70. ★ `32-worldbox-mcp:mod/src/WorldBoxBridge/Session/Permission.cs:3-60` — 4 角色 10 权限位（God/FactionPlayer/Observer/Narrator）
71. ★ `32-worldbox-mcp:mod/src/WorldBoxBridge/Session/MessageBus.cs:18-60` — 有界收件箱、全局 `_seq`、广播扇出
72. ★ `32-worldbox-mcp:mod/src/WorldBoxBridge/Commands/Meta/ObjectiveStatusCommand.cs:40-70` — 只暴露原始目标/王国指标，不在服务端评分

**其他对照项目（23 条）**
73. ★ `16-veloren:rtsim/src/data/actor.rs:285` — `Actor` 携带 `Sentiments`（带容量/过期的情感）
74. ★ `16-veloren:rtsim/src/data/architect.rs:145` — `ActivatedArchitect` 的 `wanted_population`（启动时按世界大小/站点计算）
75. ★ `16-veloren:rtsim/src/rule/npc_ai/mod.rs:97-125` — `SIMULATED_TICK_SKIP=10`、累计 dt、错峰执行 NPC AI
76. ★ `03-worlds:Assets/Scripts/WorldEngine/World.cs:290` — `BinaryTree<long, WorldEvent>` 事件排程
77. ★ `03-worlds:Assets/Scripts/WorldEngine/World.cs:2272-2285` — `AddEventMessage` 入队瞬时通知（无持久编年史）
78. ★ `03-worlds:Assets/Scripts/WorldEngine/Decisions/Decision Generation/ModDecision.cs:191` — `AutoEvaluate()` 数据化加权决策
79. `13-widelands:src/logic/replay.cc:53-268` — 回放文件头/内嵌存档/RNG 状态/命令日志/同步报告包（REPORT 精读）
80. `13-widelands:src/logic/game.h:67-107` — `SyncWrapper` 写入即喂 MD5、32 段环形缓存
81. ★ `13-widelands:src/commands/cmd_replay_sync_write.h:26` — `kReplaySyncInterval(200)`（200 ms 同步报告）
82. ★ `17-project-alice:src/gamestate/system_state.cpp:5617` — `state::get_mp_state_checksum()`
83. `17-project-alice:tests/determinism_tests.cpp:95-119` — 双实例逐 tick checksum 与存档往返等价测试
84. `12-mindustry:core/src/mindustry/core/NetClient.java:630-633` — 作者注释承认“同步随机种子不能保证一致”
85. `12-mindustry:core/src/mindustry/core/NetServer.java:754-903` — 服务端校验移动/建造并广播 ≤800B `entitySnapshot`
86. `19-citybound:cb_browser_ui/src/lib.rs:66-160` — 模拟只发 `Lot+BuildingStyle` 等语义，客户端程序化生成建筑几何
87. `19-citybound:cb_planning/src/lib.rs:146-228` — `KnownState` 增量同步
88. `14-space-station-14:Content.Server/Atmos/EntitySystems/AtmosphereSystem.Processing.cs:620-700` — 15 TPS + 3ms/帧预算 + 跨帧游标续跑
89. `34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702` — Follower 抑制 `updateAI`/`updateStats`/`die`/`getHit` 等写入口
90. `34-worldbox-multiplayer:src/Server/Net/GameServer.cs:327-349` — 中继服务器只路由、不做真实模拟（报告锚点）
91. `06-rim-rs:crates/rimworld_sim/src/think.rs:222-226` — `think()` 数据化选择树入口
92. `06-rim-rs:crates/rimworld_sim/src/sim.rs:654` — `Sim::apply(Command)` 命令入口
93. `01-ashfolk:src/game/game-session.ts:111-130` — UI 命令带时间戳进入命令队列
94. `01-ashfolk:src/simulation/commands.ts:49-95` — `readCommand`/zod 校验与未知/越界参数丢弃
95. ★ `37-procgen-links:external/20-generative-agents.md:1-27`、`external/_extracted/35.md:85,105` — Generative Agents：10 秒/步、fork/replay、API 限流挂起、成本警示（证据卡 + README 抽取）

## 覆盖缺口与置信度

- **总体置信度：高（设计模式）/ 中（成本与规模化）/ 低中（多人权威与外部智能体）**。28/29/30/33 四项目的 LLM 接入代码均有 REPORT 深读与本次源码锚点回读；`27` 的人生事件公式、`32` 的会话层、`16` 的离屏规则也经源码核验。所有运行时行为（并发、超时、解析失败、真实 token 消耗、模型质量）均未运行任何项目代码或调用 LLM，相关判断为静态阅读或 `[推断]`。
- **未充分覆盖/仅弱证据**：
  1. **Generative Agents 仅到 README 级**：`37-procgen-links` 明确证据卡“未读代码、不涉及论文中的记忆检索/反思机制”（`37-procgen-links:external/20-generative-agents.md:27`）；本专题对“记忆流/反思”只作外部背景，不作为设计依据。
  2. **没有“大规模 LLM NPC”生产样本**：`28` 默认 9 NPC/3 宗门、`37` 的 Generative Agents 25 人、`29` 单玩家单国、`30` 单世界无实体、`33` 只给帝王；10²–10⁴ 规模的结论是从成本与架构推断，无实测基准。
  3. **成本/延迟无实测**：所有调用次数（如 29 的月模式 16 次/年 vs 周模式约 30 次/年）由代码推算（REPORT §8.3），价格、`max_tokens` 实际消耗、失败重试放大均未测；`28` 的 `120s` 超时、`33` 的 30s 超时是配置值，不是实测 P95。
  4. **多人/多租户的 LLM 权威未验证**：`34` 是单权威主机镜像但不含 LLM；`32` 是外部 MCP 桥，不是游戏内 NPC LLM；“排序者统一调用并广播 `NarrativeRecord`”“每用户配额”为 `[推断]`（蓝图 O-07 仍开放）。
  5. **Q15/Q16/Q17 的运行时部分未验证**：`28` 死路径、`29` `at_war_with`/枚举错配、`30` 双端 sanitize/共享 Key 已静态核验，但 `29` 旧 `/action` 是否在 Pydantic v2 真报错、`30` 在线部署是否允许借用默认 Key、`28` 测试套件是否全绿均未运行（与预扫描 Q15–Q17 建议一致）。
  6. **`29` 的数据质量数字**（1544 条关系 714 不对称、38 悬空、13 国缺 brief）转引自 REPORT §3.6，本次未重新统计；`30` 的 4 张截图未看；`33` 未编译/未跑测试。
  7. **其他空白/已消解项**：I-01 已产出并裁决（`synthesis/ideas/I-01-scriptable-creature-api/{exploration.md,debate.md,verdict.md}`；方案 B：数据 DSL + Mod 数据 overlay + 类型/文档级端口预留，**不建 `wb_script`、不公开 ABI**；C-lite deferred、D deferred；见 `synthesis/CONFLICT_ADJUDICATION.md` §E/C-04 与 `verdict.md`）。本专题早期认为 I-01 尚无材料的判断已过时，脚本 API 边界以该 verdict 与专题 06 S6 为准；`prototype/script-bench` 已产出（`synthesis/blueprint/prototype-results.md:80-171`），但截至本次核对 `PERF_BUDGET.md:78` 仍写其“不存在”、`evidence-ledger.md:392` 仍记“尚未分配 EV-P 号”（EV-P25…P28 预留）；`CONTRACTS-R0.md` 仍列 `wb_script` CRATE-06、GATE-13“待激活（script-bench 不存在）”与 `R0-OPEN-05`，需 R0/PERF/ledger owner 同步。Prompt 缓存/批处理 API/token 计费口径、本地小模型质量、中文以外 locale 的叙事质量均无材料；`27-neighborly` 的“Story Sifting 缺失、事件史只导出不读档”采用 REPORT 结论，未在本轮重跑 `DEEP_DIVE_code_review.md`。
  8. **锚点行号口径**：28/29/30/33/27/32/16/03/13(部分)/17 的锚点已本次回读；标未 ★ 的 29 `ai_service.py:459-462,704-758`、`game_engine.py:212-318`、`13` 的 `replay.cc`/`game.h`、`12`/`14`/`19`/`34`/`06`/`01` 等来自 REPORT 精读，行号以报告为准，若上游提交变动需以仓库当前版本复核。
- **需后续核验的点**：① 用 `wb_headless` 做 LLM 录制/回放与故障注入的基准（调用数、P50/P95 延迟、失败率、成本）；② 观察者投影在大规模事件表上的查询性能与索引设计；③ `28` 的 `world_lore_rewrite` 校验在真实输入下的 fallback 比例；④ `33` 的候选集/笔法在中文古风下的实际效果；⑤ 本地小模型（Ollama/vLLM）在 JSON 契约与长上下文下的稳定率；⑥ 多人下“房主统一调用 + 广播”与“各端本地生成”的取舍与合规。

## 详实附录索引

- **本专题正文内可直接转代码的小节**：`## 算法与数据结构速查` §1（参数与范围总表）、P1（提案→裁决→事件日志）、P2（任务注册表与统一网关）、P3（纵深解析与差分告警）、P4（双层钳制与候选校验）、P5（观察者投影与上下文装配）、P6（录制键与重放等式）、P7（预算账本与熔断）、P8（外交表演/裁判）、P9（确定性人生事件基线）、P10（叙事触发种子化）；`## 选型决策树 / 决策矩阵`；`## 对自研 WorldBox-like 的行动项`（M1–M10 / S1–S8 / N1–N6）；`## 证据锚点汇总`（95 条）。
- **核心项目报告与深挖（已直接回查片段）**：
  - `reports/28-cultivation-world-sim/REPORT.md`（§4.3–4.6、§8.1–8.3、§12）、`reports/28-cultivation-world-sim/DEEP_DIVE_llm_worldsim_patterns.md`（§0–§12 全文）、`reports/28-cultivation-world-sim/DEEP_DIVE_llm_worldsim_patterns_SUMMARY.md`、`reports/28-cultivation-world-sim/SUMMARY.md`
  - `reports/29-phos/REPORT.md`（§2.1、§4.2–4.6、§5、§8.3）、`reports/29-phos/SUMMARY.md`
  - `reports/30-worldbox-llm/REPORT.md`（§2、§12、§16）、`reports/30-worldbox-llm/DEEP_DIVE_lineage_28_29_30.md`（全文）、`reports/30-worldbox-llm/SUMMARY.md`
  - `reports/33-zhulu-rebuild/REPORT.md`（§8.3、§9、§10.4、§14）、`reports/33-zhulu-rebuild/SUMMARY.md`
  - `reports/27-neighborly/REPORT.md`（§4.2、§11、§12）、`reports/27-neighborly/SUMMARY.md`
  - `reports/37-procgen-links/REPORT.md`（§16 摘要与外部卡）、`reports/37-procgen-links/SUMMARY.md`、`reports/37-procgen-links/external/20-generative-agents.md`、`reports/37-procgen-links/external/_extracted/35.md`
  - `reports/32-worldbox-mcp/REPORT.md`（§1–§10 检索片段）、`reports/32-worldbox-mcp/SUMMARY.md`
  - `reports/03-worlds/REPORT.md`（§5.5、§6）、`reports/03-worlds/SUMMARY.md`
  - 对照项目：`reports/16-veloren/SUMMARY.md`、`reports/12-mindustry/SUMMARY.md`、`reports/13-widelands/REPORT.md`（§9 回放片段）、`reports/17-project-alice/REPORT.md`（确定性片段）、`reports/19-citybound/REPORT.md`、`reports/14-space-station-14/REPORT.md`、`reports/06-rim-rs/REPORT.md`、`reports/01-ashfolk/REPORT.md`、`reports/34-worldbox-multiplayer/REPORT.md`
- **蓝图与跨专题材料**：
  - `synthesis/blueprint/research-multiplayer-mod-llm.md`（§4 LLM 叙述层 931–1286 行；§5 接口衔接 1289–1451 行）
  - `synthesis/blueprint/SHARED_CONTEXT.md`（Q5、禁止事项、A-01–A-03）、`synthesis/blueprint/INBOX.md`（本专题追加条目）
  - `synthesis/CONFLICT_PRESCAN.md`（G11、Top-30 #22/#27/#23、Q15–Q17）、`synthesis/TERMINOLOGY_GLOSSARY.md`（T147–T158、J 节 LLM 专有词）
  - `synthesis/themes/06-agent-ai-jobs.md`（K7、S6、N4、LLM 边界）、`synthesis/themes/03-cellular-automata-grid-physics.md`（可选消费的确定性范式示例）
  - `synthesis/blueprint/prototype-results.md`（§sim-core、§script-bench 实测）、`synthesis/blueprint/PERF_BUDGET.md`（EV-P01…P16；EV-P25…P28 预留）、`synthesis/blueprint/evidence-ledger.md`（v1.1；§8 EV-P 登记规则）、`synthesis/blueprint/CONTRACTS-R0.md`（C-02/SYS-0084、C-03/CRATE-12、TYPE-15、SAVE-14/21/22、C-04/GATE-15）
  - `synthesis/ideas/IDEAS_REGISTRY.md`、`synthesis/ideas/I-01-scriptable-creature-api/{exploration.md,debate.md,verdict.md}`（方案 B：数据 DSL、不建 `wb_script`；见 `synthesis/CONFLICT_ADJUDICATION.md` §E/C-04）、`synthesis/ideas/I-02-tiny-decision-models/verdict.md`（另一项，不在本专题范围）
- **配套台账/精华/附录文件（本专题证据链的原始台账；本次通过 REPORT/SUMMARY/DEEP_DIVE 交叉引用，未逐篇全文重读）**：
  - `reports/28-cultivation-world-sim/{ESSENCE.md, APPENDIX.md, READING_LOG.md, EXTRA_INDEX.md}`
  - `reports/29-phos/{ESSENCE.md, APPENDIX.md, READING_LOG.md, EXTRA_INDEX.md}`
  - `reports/30-worldbox-llm/{ESSENCE.md, APPENDIX.md, READING_LOG.md, EXTRA_INDEX.md}`
  - `reports/33-zhulu-rebuild/{ESSENCE.md, APPENDIX.md, READING_LOG.md, EXTRA_INDEX.md}`
  - `reports/27-neighborly/{ESSENCE.md, APPENDIX.md, READING_LOG.md, DEEP_DIVE_social_events_story.md, DEEP_DIVE_code_review.md}`
  - `reports/37-procgen-links/{ESSENCE.md, APPENDIX.md, READING_LOG.md, external/_status.md}`
  - `reports/32-worldbox-mcp/{ESSENCE.md, APPENDIX.md, READING_LOG.md, DEEP_DIVE_worldbox_internals_handbook.md}`
  - `reports/03-worlds/{ESSENCE.md, APPENDIX.md, READING_LOG.md, DEEP_DIVE_macro_civ_events.md}`
  - `reports/16-veloren/{ESSENCE.md, APPENDIX.md, READING_LOG.md, DEEP_DIVE_rtsim_worldsim_economy.md}`
  - `reports/13-widelands/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`、`reports/17-project-alice/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`、`reports/12-mindustry/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`、`reports/19-citybound/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`、`reports/14-space-station-14/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`、`reports/06-rim-rs/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`、`reports/01-ashfolk/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`、`reports/34-worldbox-multiplayer/{ESSENCE.md, APPENDIX.md, READING_LOG.md}`
- **本专题 Agent Note**：`synthesis/themes/notes/implemented/architecture/2026-12-17-theme-17-llm-agent-world-sim.md`（Problem / Decision / Alternatives considered / Consequences；verify=ok）；并在 `synthesis/themes/EXTRA_INDEX.md` 追加登记。

