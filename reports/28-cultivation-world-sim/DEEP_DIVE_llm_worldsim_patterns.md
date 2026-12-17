# LLM × 世界模拟工程模式手册（28 / 29 / 30 横向深挖）

> 专项文档：不改动任何主报告，仅综合 `reports/28-cultivation-world-sim/`、`reports/29-phos/`、`reports/30-worldbox-llm/` 既有材料并回读 `repos/28-cultivation-world-sim/`、`repos/29-phos/`、`repos/30-worldbox-llm/` 关键源码核验。
> 锚点约定：凡写 `路径:行号` 的均已在对应仓库实测（28 的路径相对 `repos/28-cultivation-world-sim/`，29 相对 `repos/29-phos/`，30 相对 `repos/30-worldbox-llm/`）；凡标 `[推断]`/`[归纳]` 的为基于源码与报告材料的推论，未运行任何项目代码。
> 目标读者：自研 WorldBox-like 世界模拟器的设计与实现团队。

---

## 0. 导读：同一条问题，三种回答

三个项目都在回答同一个工程问题：**“让 LLM 驱动一个持续演变的世界，同时不让它把系统弄崩”**。它们的回答构成一条清晰的谱系：

- **28-cultivation-world-sim（最重）**：每个修士/宗门是独立的 LLM 决策者，但 LLM 只做“从动态合法动作清单 + 动态合法参数里选”和“事后写故事”；所有合法性、战斗、修炼、宗门、生死、事件记忆都由确定性代码结算。
- **29-phos（中）**：LLM 是“增量提案者 + 外交演员 + 外交裁判”——玩家行动产出结构化增量（`narrative/relation_changes/stability_delta/.../future_events`），外交是“角色流式回复 + 独立裁判 JSON”双调用；确定性引擎负责数值钳制、日历、经济复利、条约与（未接线的）战争。
- **30-worldbox-llm（最轻）**：LLM **就是状态转移函数本身**——一次调用直接输出完整的新世界状态（两层嵌套数值字典），后端只做解析、结构归一、值域钳制与告警；没有任何规则结算、实体、历史或持久化。

三者共享一个不变量：**LLM 输出永远不可信，从不把“解析失败/结构漂移”直接变成主循环崩溃**；差异只在于“兜底动作”的激进程度与“谁拥有状态写权”。

| 维度 | 28-cultivation-world-sim | 29-phos | 30-worldbox-llm |
|---|---|---|---|
| LLM 角色 | 提案/选择/叙事/命名/宗门行政 | 增量提案 + 外交表演 + 外交裁判 + 摘要/事件 | 状态转移函数本身 |
| 状态写权 | 规则代码独享（`can_start` 二次校验） | 规则代码独享（解析层 + 引擎层双 clamp） | 无规则层，仅 `sanitizeState` 钳制 |
| 状态表示 | 强类型实体 + SQLite 事件表 + 存档 section | 会话 dict + `CountryState` 裸 dict + 事件/地区列表 | `{大类:{属性:整数}}` 两层开放 schema |
| 历史/记忆 | 事实/故事分离事件表 + 1 跳观察者传播 + 视角改写 | `nation_brief` 静态史实 + 每 3 回合 `dynamic_brief` + `PendingConsequence` | 无历史；当前数值即全部记忆 |
| 时间 | 29 相位月度管线 + `month_stamp` | 月/周模拟单元 + 30 天月历 + `turn` | 客户端 `setInterval` 倒计时，不传 tick 号 |
| 确定性 | `test_mode` 整局规则 fallback（单局语义） | 无种子/回放 | 仅 temperature |
| 成本治理 | 统一网关（任务分档、信号量 10、重试 3、超时 120s）+ 背景 NPC 零 LLM | 分频 + 窗口截断（事件每 4 周、摘要每 3 回合、历史 `[-6:]`） | 无历史 + 单次调用（结构性自律），无 max_tokens/超时 |
| 测试 | 164 个测试文件 + test_mode 整局语义 | 无测试 | 52 个 `node:test` 纯函数用例、零 mock |
| 规模 | 3,618 文件，py 51k 行 + 测试 32k 行 | 79 文件约 12.1k 行 + 15.6k 行 JSON | 13 文件，手写 1,661 行（3 文件） |

---

## 1. 三项目的 LLM 分工对比

### 1.1 确定性规则 vs LLM 的边界总表

| 职责 | 28 | 29 | 30 |
|---|---|---|---|
| 合法性判定 | 规则：`can_possibly_start()` 过滤动作 + `can_start()` 二次校验（`src/classes/actions.py:39-58`、`src/classes/core/avatar/action_mixin.py:74-124`） | 规则：`applicable` 标志 + 增量字段 clamp（`backend/app/services/ai_service.py:622-701`） | 无（LLM 自定） |
| 数值结算 | 规则：战斗/修炼/关系/宗门/经济公式（`src/systems/battle.py:20-184`） | 规则：`apply_action_result_to_session` + 季度复利 + 条约 + 战争（`backend/app/services/game_engine.py:212-318, 321-376, 712-742`） | 无规则，只有 `[0,1_000_000]` 钳制与旧值继承（`server.js:202-272`） |
| 参数候选 | 规则：`param_options` 按角色状态动态生成，上限 20（`src/classes/action/param_options.py:11, 108, 220-247`） | 无候选，LLM 输出任意国家 ID / 装备键（`ai_service.py:663-668`） | 无候选，键由模型自由命名 |
| 提案/选择 | LLM：每空闲角色每月一次 JSON（`src/classes/ai.py:50-120`） | LLM：每玩家行动一次增量 JSON（`ai_service.py:446-600`） | LLM：每次演化一次全量状态 JSON（`server.js:286-390`） |
| 裁决 | 规则：`commit_next_plan` 逐条 `can_start`，失败静默丢计划（`action_mixin.py:74-124`） | 规则：`_parse_action_json` 解析钳制 → `apply_action_result_to_session` 写入前再钳制（`ai_service.py:622-701`、`game_engine.py:212-318`） | 规则：`extractJSON → sanitizeState → summarizeWarnings`（`server.js:370-386`） |
| 叙述/故事 | LLM：`StoryEventService` 按概率（0.08–1.0）调 `story_teller`，故事 `is_story=True` 不进长期记忆（`src/classes/story_event_service.py:16-86`、`static/config.yml:110-122`） | LLM：`narrative` 字段（内嵌于增量）+ 事件 `title/description` + `dynamic_brief` | LLM：全部内容就是数值字典，无文本叙述字段 |
| 外交 | LLM 只做宗门级行政规划（白名单 ID）+ 宗门“思考”文本（`src/classes/sect_decider.py:197-245`） | LLM 双调用：`get_country_response` 流式表演 + `analyze_diplomatic_exchange` 裁判 JSON（`ai_service.py:291-339, 847-921`） | 无外交（无实体） |
| 玩家接管 | 扮演模式“决策边界暂停”，复用同一 action 空间（`src/sim/runtime_capabilities.py:50-79`、`src/server/services/roleplay_service.py:293-330, 416-440`） | 玩家写自由文本政府行动 → LLM 提案增量（`backend/app/routers/game.py:111-275`） | 玩家写“神谕”自由文本 + 强度档位（`server.js:326-331`） |
| 内容生成 | 开局世界观分块重写（强校验 + 逐块 fallback，`src/systems/world_lore_rewrite/runner.py:31-70`、`validation.py:73-115`） | 无（场景由离线脚本编译） | persona 预设/自定义世界提示词（`server.js:35-150`） |

### 1.2 模式 A：单次 JSON 提案 + 规则裁决（28）

一次角色决策的完整链条（逐锚点核实）：

1. **筛选对象**：相位 4 `phase_decide_actions` 只给“既没在执行动作、也没有待执行计划、且非被玩家控制的角色”补决策（`src/sim/simulator_engine/phases/actions.py:11-35`）。
2. **构造动态动作清单**：`get_action_infos(avatar)` 遍历全部注册动作，实例化后跳过 `can_possibly_start()` 为假的动作，再把 `PARAMS` 与 `build_param_options()` 一起序列化进 prompt（`src/classes/actions.py:39-58`、`src/classes/action/param_options.py:12-40`）。
3. **单次请求**：每个角色一次 `call_llm_with_task_name("action_decision", ai.txt, info)`，并发 `asyncio.gather`；模板要求返回 `{avatar_name: {avatar_thinking, current_emotion, short_term_objective, action_name_params_pairs}}`（`src/classes/ai.py:50-81`、`static/locales/zh-CN/templates/ai.txt:1-41`）。
4. **解析容错**：兼容 `[name, params]` 列表与 `{action_name, action_params}` 字典两种形状，`params=null` 归一为 `{}`，无可解析动作则跳过该角色；情绪词非法时回退 `EmotionType.CALM`（`src/classes/ai.py:83-118`）。
5. **提交**：相位 5 `phase_commit_next_plans` → `commit_next_plan` 逐条 `create_action`，非 dict 参数、`can_start` 抛异常或返回假都只记 warning 并继续下一条；合法才 `action.start()` 并置 `_new_action_set_this_step=True`（`src/classes/core/avatar/action_mixin.py:74-124`）。
6. **执行**：相位 6 `phase_execute_actions` 首轮 tick 全部角色，因动作衔接而“本轮新设动作”的角色进入补跑轮，最多 `max_action_rounds_per_turn=3` 轮防死循环（`phases/actions.py:79-102`）。
7. **滚动执行**：未完结的动作跨月继续；排队计划在后续相位 5 自动提交。

关键设计洞察：**LLM 看到的是一个“人机工程学上的闭集”**——可见动作集合与每个参数的候选值都由当前世界状态实时裁剪（例如可观察角色列表、已知区域名），模型只能在真实存在的世界里选。代价与盲点也来自这里：`param_options.py:220-247` 的 `_avatar_options` 用角色**显示名**作为 `value`（另带 `id`），且 `_limit_options` 截断到前 20 个（`param_options.py:11, 108`），角色多时产生头部偏置与重名风险（`[归纳]`）；非法计划被丢弃的原因只写日志、不回灌给 LLM，角色可能连续“发呆”。

### 1.3 模式 B：双调用表演/裁判（29 外交）与单次增量提案（29 行动）

- **行动增量**：`process_player_action` 的系统提示词是一份 100+ 行的“规则说明书”，逐字段给出范围与示例，并用 `CRITICAL: Do NOT leave all stat_deltas... at 0`、`NEVER default all military equipment changes to 0` 等正面禁令对抗模型的保守倾向（`backend/app/services/ai_service.py:483-559`）。输出为单块 JSON，经 `_parse_action_json` 归一化与钳制后返回（`ai_service.py:622-701`）。
- **外交双调用**：`get_country_response` 以角色 system prompt 流式生成回复（`ai_service.py:291-339`）；随后 `analyze_diplomatic_exchange` 作为独立“裁判”只看玩家消息 + 目标国回复，输出 `{agreement_reached, agreement_type, summary, relation_delta[-10,20], economy_delta[-0.02,0.03], domestic_events[≤1]}`（`ai_service.py:847-883`）；`apply_diplomatic_effects` 对称改关系、只作用于玩家经济、写内生事件并生成 `Treaty`（`game_engine.py:580-639`）。路由侧在 SSE 流中编排“角色流→存消息→裁判→应用效果→done 事件”（`backend/app/routers/diplomacy.py:150-212`）。
- **为何拆两次**：角色模型负责“沉浸表演”，裁判模型只需看两条消息、输出小 JSON、可严格限定范围；代价是每次外交固定 2 次调用（群聊最多 4 次，见 `reports/29-phos/ESSENCE.md` 精华 4），且裁判不看世界状态，容易与关系分/条约脱节（`[归纳]`，`[推断]` 见 §6.2 枚举漂移）。

### 1.4 模式 C：单次状态增量 = 状态转移函数（30）

`POST /evolve` 全流程（`server.js:286-390`）：读请求体并做 env 回退 → `normalizeApiUrl` → 选 persona（预设或 `buildCustomPrompt`）→ 算 temperature → 把“神谕 + 强度描述 + 当前世界状态 pretty JSON”拼进 user 消息 → 三条 messages（`system(persona)`、`system(SHARED_CONSTRAINTS)`、`user`）+ `response_format: json_object` → `extractJSON` → `sanitizeState(newState, current_state)` → 返回 `{state, raw, warnings}`。没有规则结算、没有实体、没有历史——模型就是 `S_t → S_{t+1}` 的转移函数。

**三个项目对“LLM 写权”的三种处理**，可以排成一条谱系（`[归纳]`）：
- 30：LLM 输出直接成为下一状态（仅钳制值域/结构）；
- 29：LLM 只输出 delta，状态由引擎按字段语义、钳制与倍率写入；
- 28：LLM 只输出“动作名 + 从合法候选里选的参数”，状态由动作类的 `start()`/`step()`/`finish()` 规则代码改写。

**谁不该用 LLM（三项目的反例共同指向）**：物理/地形/经济守恒/战斗胜负/合法性判定/随机种子/存档结构——这些在 28 全部由规则承担；29 一旦外包给 LLM（关系变化、稳定度变化）就必须补双层 clamp；30 因全部外包，得到一个“能跑但不守恒”的世界。

---

## 2. 状态表示与契约

### 2.1 三种状态模型

| 项目 | 状态容器 | 契约方式 | 不变量 | 失败兜底 |
|---|---|---|---|---|
| 28 | 强类型实体（`Avatar`/`Sect`/`World`）+ SQLite 事件表 + 存档 section | 动作注册表 + 类级 `PARAMS/PARAM_OPTION_SOURCES` + `can_start` | 动作只能从注册表选、参数只能是候选值；`friendliness∈[-100,100]`；LLM delta ∈[-6,6] | 丢计划、跳过角色、测试模式 fallback、世界继续 |
| 29 | `GameSession`（Pydantic）+ `country_states[cid]` 裸 dict + 列表字段 | 增量 JSON 字段表（提示词 + 解析器逐字段归一） | 稳定度 `[0,100]`、关系 `[-100,100]`、战略指数 `[0,120]`、装备 `≥0`、`months_ahead∈[1,4]` | 解析失败返回全零结果，静默降级 |
| 30 | `{大类:{属性:整数}}` 恰好两层 | `SHARED_CONSTRAINTS` 自然语言 + `response_format` + `sanitizeState` | 根为对象、恰两层、有限整数且 `[0,1_000_000]` | 无效值继承旧值→0；根非法用旧态或默认态；flat 自动包 `"世界状态"` |

### 2.2 28：注册表 + 动态候选 + 二次校验的三重契约

- **声明式元数据**：动作类声明 `ACTION_NAME_ID/DESC_ID/REQUIREMENTS_ID/EMOJI/PARAMS/PARAM_OPTION_SOURCES/ACTION_CD_MONTHS/IS_MAJOR`，以 `@register_action(actual=True)` 注册（`src/classes/action/action.py:47-105` 可见基类字段与 `ALLOW_GATHERING`/`ALLOW_WORLD_EVENTS` 默认策略）。新增玩法=新增类 + 一行注册 + 文案 key，不改 `ai.py` 与主循环。
- **候选来源枚举**：`ParamOptionSource` 列出 13 种世界状态来源（`CURRENT_CITY_STORE_ITEM_NAME`、`OBSERVABLE_AVATAR_NAME`、`KNOWN_REGION_NAME`、`KNOWN_POI_ID`、`KNOWN_GRAVE_POI_ID` 等，`src/classes/action/param_options.py:15-27`），由 `build_param_options()` 统一计算，再 `_limit_options` 截到 20（`param_options.py:31-40, 107-108`）。
- **二次校验**：提交时 `commit_next_plan` 用 `inspect` 过滤参数后调用 `action.can_start(**filter_kwargs(...))`，异常或假值都被吞掉并 warning（`action_mixin.py:74-124`）。即使模型乱填参数，最坏后果只是该计划被丢弃。
- **数值侧的 LLM 边界**：关系 `friendliness` 由规则维护：阈值 -60/-25/25/60、10 点迟滞、12 月冷却、年度回归 2/1、身份下限（道侣/义兄弟 20、师徒 10）；LLM 仅能通过 `relation_delta` 任务给 `[-6,6]` 的 delta，且 `action_modes` 为 `llm` 的动作才走 LLM（`static/config.yml:150-175`、`src/classes/relation/relation_delta_service.py:49-81`）。`relation_delta_service.py:78` 用 `max(min_delta, min(max_delta, a_to_b))` 双向钳制。
- **设定改写契约**：开局 `WorldLoreRewriteRunner` 对每个 job 的产物做硬校验：列表长度必须等于输入 ID 数、ID 必须精确匹配且不重复、`name≤40`、`desc≤260`、描述不得含“玩家/系统/游戏/机制/攻击力/防御力/加成/+/%”等机制词（`src/systems/world_lore_rewrite/validation.py:73-115`）；spec 明确列出 7 条非目标，包括“不修改功法属性/品阶”“不让 LLM 直接写入存档或运行时对象”（`docs/specs/world-lore-rewrite-pipeline.md:33-44`）。

### 2.3 29：增量契约 + 解析层/引擎层双 clamp

- **解析层**：`_parse_action_json` 对每个字段做类型归一与钳制：`stability_delta∈[-30,30]`、`economy_delta/military_delta∈[-0.1,0.1]`、`stat_deltas` 5 项各 `[-10,10]`、`domestic_events≤2`（`severity∈[1,3]`、`stability_impact∈[-15,10]`）、`future_events≤2`（`months_ahead∈[1,4]`、`stability∈[-20,15]`、`economy∈[-0.05,0.05]`）、`equipment_changes` 仅收数值、`relation_changes` 仅收 `{str:{str:int}}`（`ai_service.py:642-692`）。`map_poi` 的坐标不用模型给的，而是按国家重心随机抖动（`ai_service.py:67-72, 632-641`）。
- **引擎层**：`apply_action_result_to_session` 再钳一次：稳定度 `clamp(0,100)`、战略指数 `clamp(0,120)`、装备 `max(0, …)`、关系 `[-100,100]`（`game_engine.py:212-318, 702-709`）。`future_events` 在这里转成 `PendingConsequence` 并入队（`game_engine.py:298-314`）。
- **解析失败**：catch 一切异常后 `logger.warning` 并返回全零默认（保留原始文本进 `narrative`，`ai_service.py:693-701`）。这保证流程可继续，但失败无声无息，没有重试。
- **外交裁判**：`_parse_diplomatic_effect` 同样钳制 `relation_delta[-10,20]`、`economy_delta[-0.02,0.03]`、`domestic_events≤1`（`ai_service.py:886-921`）。

### 2.4 30：两层嵌套数值态 + 纵深 sanitize

- **不变量文本**：`SHARED_CONSTRAINTS` 要求“顶层对象 → 大类对象 → 属性 number，恰两层，禁数组/null/布尔/字符串，值域 0–1,000,000 整数”（`server.js:12-26`）。
- **结构归一** `sanitizeState(state, prevState)`（`server.js:228-272`）：根非法 → 用旧态重建或默认 `{"世界状态":{"稳定性":100}}`；检测到 flat → 包到 `"世界状态"`；大类值是标量/数组 → 包成 `{"数值": n}`（服务端版本，`server.js:257`）；叶子对象/数组 → `safeNumber` 塌缩为数值。
- **值兜底顺序** `safeNumber`（`server.js:202-219`）：`coerceNumber` 成功 → 四舍五入并钳到 `[0,1_000_000]`；否则继承同键旧值；否则继承同辈数值（`fallbackKeys` 分支，但生产调用从未传此参 → 死分支）；否则 `0`。`coerceNumber` 把数字字符串去逗号后 `Number()`，布尔转 0/1，对象/数组/null 返回 undefined（`server.js:182-196`）。
- **开放 schema 的代价**：键集合完全由 LLM 决定，`sanitizeState` 只遍历新输出键（全量替换语义），不合并旧键、不归一别名；预设 few-shot 自己就混用同义键——第一段输出用“食物”、第二段输出用“粮食产量”（`server.js:52, 55`）。长期推演易键膨胀、语义重复（`[归纳]`）。

### 2.5 契约设计对比（`[归纳]`）

| 契约取向 | 代表 | 优点 | 代价 |
|---|---|---|---|
| 闭集白名单（动作 + 参数候选） | 28 | 模型几乎不可能造出不存在的实体/参数；结算 100% 可推理 | 维护成本高（每动作文案、候选、测试）；表达不了开放式目标 |
| 半开增量（固定字段 + 值域 + ID 自由） | 29 | 实现轻；叙述与数值一次拿全；字段少易测 | ID/枚举易漂移（关系目标、装备键、条约类型）；模型可编造不存在国家 |
| 完全开放（数值字典） | 30 | 主题零代码可换（换个 persona 就从写实到赛博） | 无语义、无守恒、无变化率约束；键漂移无法在服务端发现 |

### 2.6 降级链对比

- **28 的降级链最深**：网关层 `test_mode` → 任务注册 fallback（`action_decision` 返回空动作列表、`single_choice` 返回空 key 由领域层按 fallback_policy 兜底、`world_lore_*` 与对话显式抛 `TestModeLLMUnavailable`、未知任务抛 `TestModeUnsupportedLLMTask`，`src/utils/llm/test_mode_fallbacks.py:41-77`）→ 正常模式解析重试 → 领域层丢计划/跳过 → `single_choice` 的 `ChoiceSource.FALLBACK`（`src/systems/single_choice/engine.py:14-26, 48-80`）→ 宗门 LLM 计划为 `None` 时走默认规则。
- **29 的降级链最平**：解析失败即全零；动态摘要失败 `except: pass`（`routers/game.py:248-249`）；SSE 事件生成异常降级为空列表并 yield error 事件（`routers/game.py:171-173`）。
- **30 的降级链最“可见”**：结构上永不失败（总有可渲染 state），但把失败痕迹通过 `warnings` + `raw` 暴露给 UI（`server.js:380-386`、`public/index.html:647-681`）；只有 `extractJSON` 失败时返回 502 + raw（`server.js:371-375`）。

### 2.7 警告诊断

- **30**：`summarizeWarnings(raw, sanitized)` 扫描非对象根、非数值字符串、布尔值、数组并生成中文告警（`server.js:392-421`）；前端黄色告警条 + “规范化/原始输出”双标签页对照。其缺口是只查“类型”不查“数值越界/取整/继承/缺失键/新键”，且文案写“已重置为 0”而实际是“继承旧值”（`server.js:406-407` vs `209-210`）。
- **28**：诊断走日志 warning（非法动作/非法参数/校验异常/启动异常原因），不暴露到前端；没有结构化 warnings。
- **29**：诊断只有 `logger.warning`（解析失败截取 raw 前 200 字符），无任何 UI 通道。

工程启示（`[归纳]`）：**“结构上永不失败 + 诊断显式可见”应同时成立**——30 的 `{state, raw, warnings}` 响应契约是最轻量可迁移的形态，但 warnings 应升级为“raw 与 sanitized 的差分”：越界钳制、取整、继承旧值、新增/删除键、类型塌缩各成一条，便于离线回归。

---

## 3. 记忆与上下文

### 3.1 28：事实 / 故事 / 观察者投影的三层记忆

- **Event 统一字段**：`month_stamp/content/related_avatars/related_sects/is_major/is_story/event_type/render_key/render_params/subject_snapshots/id/observations`（`src/classes/event.py:15-39`）。
- **双层语义**：`is_major=True` 进长期记忆，`is_story=True` 只是事后 LLM 扩写的文学正文、不进入长期记忆索引；`StoryEventService.should_trigger(kind)` 按 `config.yml` 概率（combat 0.4、relationship_major 0.6、daily_social 0.08、gathering 固定 1.0 等，`static/config.yml:110-122`、`src/classes/story_event_service.py:16-86`）。`StoryTeller.tell_story` 已移除 try/except 让异常向上冒泡 Fail Fast（`src/classes/story_teller.py:108-110`），失败由上层处理；无 story 时 `_make_fallback_story` 兜底。
- **SQLite 四表**：`events` + `event_avatars` + `event_sects` + `event_observations(id, event_id, observer_avatar_id, subject_avatar_id, propagation_kind, relation_type, UNIQUE(event_id, observer_avatar_id, propagation_kind))`，索引覆盖 `month_stamp DESC`、`is_major`、各外键（`src/classes/event_storage.py:91-150`）。写入 `INSERT OR IGNORE` 幂等，并为每个 `related_avatars` 自动补 `self_direct` 观察行（`event_storage.py:174-275`）。
- **1 跳传播**：`finalize_step` 对 `is_major 且非 is_story` 且非 `battle_kill/bond_*` 特殊类型的事件，给相关角色的亲密关系人追加观察（`src/sim/simulator_engine/finalizer.py:27-47`）；亲密关系权重为父母/子女/道侣 90、义兄弟/师徒 70（`src/classes/close_relation_event_service.py:16-22`）。
- **观察者视角改写**：读取时命中 observation 的行会由 `render_observed_event` 改写为“你得知 X 被 Y 所杀”“你得知 X 经历了大事：…”（`src/classes/event_renderer.py:10-42`）。
- **注入形式**：`get_avatar_ai_context` 从全局 `event_manager` 按角色查 `major_limit=10` / `minor_limit=10` 条（`config.yml:148-150`、`src/classes/core/avatar/info_presenter.py:488-545`）；`prompt_context.py` 另给决策 prompt 注入 `major_events limit=4`、`minor_events limit=4`、同区 8 名可观察角色（`src/classes/core/avatar/prompt_context.py:9-40`）。
- **设计洞察**：不需要为每个实体维护记忆数组，只需“全局 append-only 事件表 + 传播规则表”，按观察者视角投影即可得到“角色所知”而非上帝全知。代价：只传播 1 跳、无视野/同地传播、无摘要与检索、事件量增长依赖清理。

### 3.2 29：静态 brief + 动态摘要 + 延迟后果队列

- **两级记忆前缀** `_build_nation_context(country_data, country_state)`：`nation_brief`（离线注入的 147 国英文史实要点）在前，`dynamic_brief` 在后，两者都空退到 `description`（`backend/app/services/ai_service.py:48-64`）。该前缀注入外交/顾问/行动裁定/事件/总结所有角色。
- **动态摘要**：`/simulate` 每单元 `turn % 3 == 0` 时调用 `update_dynamic_brief`，把最近 6 条事件标题（`events_text` 取 `recent_events[-6:]`）压成 3–5 条 `[RECENT DEVELOPMENTS — Name]` bullet，写回 `country_states[player]["dynamic_brief"]` 并保存（`backend/app/routers/game.py:231-249`、`ai_service.py:924-957`）。只对玩家维护，他国仍是静态档案。
- **PendingConsequence 延迟后果**：`PendingConsequence{trigger_year, trigger_month, source_action, title, description, event_type, stability_impact, economy_impact}`（`backend/app/models/game.py:85-94`）；由动作 JSON 的 `future_events[0..2]`（`months_ahead 1–4`）生成（`game_engine.py:298-314`）；每单元 `_fire_pending_consequences` 对 `(year,month) >= (trigger_year,trigger_month)` 的条目生成 `WorldEvent(triggered_by_player=True)`、施加稳定度/经济并移除（`game_engine.py:745-771`）。
- **窗口截断**：外交历史单国 `[-6:]`、群聊 `[-10:]`、行动裁定外交摘录 `[-6:]` 每条截 120 字符、顾问事件 `[-4:]`、总结行动 `[-5:]`/事件 `[-6:]`（`ai_service.py:329, 381, 464-473` 及报告 APPENDIX B）。`generate_turn_events` 只看玩家最近 3 条行动。
- **缺陷线索**：摘要固定英文（`ai_service.py:951`），不校验内容；`generate_turn_events` 的参数 `world_state` 在函数体内未被使用（`ai_service.py:704-758`，报告已核实）；行动裁定只看 `list(world_state.items())[:12]` 前 12 国稳定度（`ai_service.py:459-462`）。

### 3.3 30：无记忆，状态即记忆

`/evolve` 的 `userMessage` 只有可选的“神谕 + 强度”块与 `当前世界状态：\n${JSON.stringify(current_state, null, 2)}`（`server.js:326-331`）；没有历史、没有上次响应、没有事件日志、没有 tick/日期。单次输入 token ≈ 两条 system + 状态字典，与轮数无关（O(状态键数)）。代价是模型不知道“第几步/过了多久”，也无法表达跨回合因果；优点是成本可预测、无需任何记忆基础设施（`[归纳]`，见 30 报告 ESSENCE 精华 9）。

### 3.4 上下文预算对比（`[归纳]`）

| 上下文槽位 | 28 | 29 | 30 | 自研建议 |
|---|---|---|---|---|
| 静态世界知识 | `world_lore.text` 全量 | `nation_brief` | persona + 自定义世界提示词 | 全量放独立 system 消息，内容/格式隔离 |
| 当前快照 | `world_info(avatar, detailed)` 仅已知区域 | `list(world_state)[:12]` 稳定度 | 全量两层数值字典 | 按相关性裁剪的“关键指标表”，固定预算 |
| 近期事件 | 大事 10 + 小事 10（另决策 4+4） | 最近 6 条标题 → 摘要 | 无 | 最近 K 条 fact 事件（固定 K） |
| 长期摘要 | 无 | `dynamic_brief` 每 3 回合 | 无 | 每 M 回合增量压缩，带来源事件 ID |
| 延迟后果 | 无 | `PendingConsequence` 队列 | 无 | 显式“待触发队列”槽位 |
| 关系/社交 | 可观察 8 人 + 关系值 | 外交历史 6/10 轮 | 无 | 按距离/关系取 Top-N |
| 时间 | `month_stamp` + 天象 | `year/month/day` + 格式化日期 | 无 | 必给 `tick` 与日期/步长 |

---

## 4. 管线与相位

### 4.1 28：29 相位月度管线 + StepContext + finalize 集中入库

- **相位表**：`SIMULATION_PHASES` 是有序元组，29 个 `SimulationPhase`（`src/sim/simulator_engine/phase_registry.py:135-165`）：感知→长期目标→聚会→**决策(4)**→**提交(5)**→**执行(6)**→机缘→世界秘密→互动→关系演化→死亡→宝物→POI→年龄与出生→身世→被动→自创内容→随机小事→背景 NPC→宗门随机事件→宗门战争→绰号→天象→城市人口→王朝→互动(二)→计算关系→年度维护→**finalize(29)**。
- **执行器**：`SimulationPhaseRunner.run()` 每步 `SimulationStepContext.create(world)` 抓一次 `living_avatars` 快照、事件列表与去重集合（`src/sim/simulator_engine/context.py:12-40`）；顺序调用 phase，`inspect.isawaitable` 自动 await；每个相位后（`reset_check_after` 为真）检查 runtime 的 reset 请求，为真抛 `SimulationStepAborted` 提前结束并返回空（`src/sim/simulator_engine/phase_runner.py:24-43`）。`Simulator.step()` 只做编排（`src/sim/simulator_engine/simulator.py:22-48`）。
- **finalize**：记录 metrics → 按 `event.id` 去重 → 为重大非故事事件追加亲密关系观察 → 逐条 `event_manager.add_event` → 打日志 → `month_stamp += 1`（`src/sim/simulator_engine/finalizer.py:16-56`）。`finalize_step` 是唯一入库点。
- **为什么这样有效**：LLM 调用延迟长且结果不可预测，相位化把并发点限制在相位内部（决策相位 `asyncio.gather` 每个角色一次），相位之间天然串行、顺序可推理；单一上下文对象避免临时状态散落。
- **代价**：同月事件在 finalize 才入库，后续相位读不到当月新事件（因果延迟一个月）；新相位要手插索引；空壳相位 `phase_handle_interactions`（`src/sim/simulator_engine/phases/social.py:9-15`）仍占相位 9/26 两个位置。

### 4.2 29：九阶段 `apply_simulation_unit` + SSE 流

`apply_simulation_unit(session, action_result, events, days, scale)`（`backend/app/services/game_engine.py:321-376`）顺序：
1. 推进 `day/month/year`（30 天月历）并 `turn += 1`；
2. 对每个世界事件 `WorldEvent`：再钳 `stability∈[-30,10]`、`economy∈[-0.08,0.05]`，写 `world_events`、应用关系变化、仅对玩家施加稳定/经济；
3. 若存在 `action_result` → `apply_action_result_to_session(..., save=False, scale)`；
4. `_fire_pending_consequences` → `_check_stability_crisis` → `_progress_war_invasions` → `_apply_treaty_effects` → `_simulate_economic_tick` → 保存。

`/simulate`（`backend/app/routers/game.py:111-275`）在 `StreamingResponse` 的 async generator 里循环 `total_units` 个单元：把 pending actions 用 `i % total_units` 均匀分配到单元；月模式每单元生成世界事件，周模式仅 `unit_i % 4 == 0` 生成（`routers/game.py:147-149`）；每单元 `scale = unit_days / 30.0`（`:135`）；首条 action 交给 `apply_simulation_unit` 推进时间，其余 action 走 `apply_action_result_to_session(save=False)` 不推进时间（`:218-226`）；`turn % 3 == 0` 刷新 `dynamic_brief`（`:231-249`）；逐条 yield SSE（week/month_start、world_event、action_result、domestic_event、poi_added），最后 `_save_snapshot` 与 done。`ai_service.chat()` 按 provider 分两条路径：socle 走 Responses API raw，其他走标准 `chat.completions`（`ai_service.py:268-274`），无超时/重试/并发控制。

### 4.3 30：客户端拥有的 tick 循环

- 世界状态、计时器、轮数全在浏览器 IIFE 闭包：`INITIAL_STATE`、`currentState`、`previousState`、`paused`、`countdown`、`tickTimer`、`requesting`、`tickCount`（`public/index.html:391-404`）。
- `startCountdown()` 每秒 `if (paused || requesting) return; countdown--; if <=0 { stop; callEvolve("").then(startCountdown) }`（`public/index.html:773-790`）；暂停、立即演变、发送神谕三入口都是“停表→await 请求→重启表”，`requesting` 布尔锁防重入（`public/index.html:801-817`）；`callEvolve` 的 `finally` 复位 `requesting=false`（`public/index.html:767-769`）。服务端无状态、无锁、无并发写冲突，但刷新即回初始态（`public/index.html:830` 初始化只调 `loadConfig/renderState/startCountdown`）。

### 4.4 并发 / 网关 / 信号量 / 重试 / test_mode fallback 对比

| 机制 | 28 | 29 | 30 |
|---|---|---|---|
| 统一入口 | `call_llm_with_task_name(task, template, infos)`（`src/utils/llm/client.py:473-496`） | `chat()` / `stream_chat()`（`ai_service.py:268-285`） | `/evolve` 单端点内 `fetch`（`server.js:347-356`） |
| 任务分档 | `config.yml:8-32` `default_modes`（normal/fast）→ `LLMConfig.from_mode` | 无 | 无（温度随预设） |
| 并发控制 | 全局 `asyncio.Semaphore(limit)`，`max_concurrent_requests` 默认 10、范围 1–50，limit 变化时重建（`client.py:281-293`、`src/config/settings_schema.py:42-54`）；同步 `urllib` 用 `asyncio.to_thread` 包装（`client.py:413-434`） | `AsyncOpenAI` 默认并发，无信号量 | 单请求、客户端互斥 |
| 超时 | `urlopen(timeout=120)`（`client.py:325, 380`）；world_lore 另有总 240s / 单 job 60s / 重试预算 20s（`static/config.yml:37-43`、`runner.py:31-46`） | 无显式 timeout | 无（全仓无 AbortController/timeout） |
| 重试 | `call_llm_json` 解析重试 `max_parse_retries=3`（`client.py:437-458`、`config.yml:35`）；world_lore `max_parse_retries=1`、`max_transport_retries=0` | 无 | 无 |
| 解析 | `json5`（允许注释/尾逗号/代码块） | `re.search(r'\{.*\}', raw, re.DOTALL)` + `json.loads`（贪婪，`ai_service.py:625`） | `extractJSON`：```json 围栏 → 贪婪 `\{[\s\S]*\}` → 直接 `JSON.parse`（`server.js:167-176`） |
| 崩溃隔离 | 决策相位 `gather`、异常降级为丢计划；执行相位每角色 try/except（`phases/actions.py:60-76`） | SSE 生成器内 try/except；单元级 action 异常降级为全零结果（`routers/game.py:199-212`） | `extractJSON` 失败→502；其余异常→500 |
| test_mode fallback | `RunConfig.test_mode` 单局字段 + `ContextVar` 作用域 `llm_test_mode_scope`（`src/utils/llm/runtime_mode.py:10-28`）；`resolve_test_mode_task` 16 个任务确定性结果，未知任务失败封闭（`test_mode_fallbacks.py:41-77`）；spec 把“不变量”写成硬约束（`docs/specs/rule-based-test-mode.md:42-51`） | 无 | 无 |
| 锁与串行 | 外部命令与 step 共用统一 mutation 锁；扮演模式 prepare（持锁）→LLM（不持锁）→commit/rollback（持锁）（`roleplay_service.py:416-440`） | 无线程/进程锁；`_sessions` 全局 dict [推断：并发请求可能丢更新] | 单请求无锁 |

---

## 5. 一致性与成本

### 5.1 防幻觉手段清单（跨项目）

| 手段 | 28 实例 | 29 实例 | 30 实例 |
|---|---|---|---|
| 动态候选/白名单 | `can_possibly_start` 过滤动作；`param_options` 候选；宗门 ID 白名单（`sect_decider.py:197-245`）；`single_choice` key 校验 | 装备键 7 类提示、关系目标无白名单 [缺陷] | 无 |
| 二次校验 | `commit_next_plan` → `can_start` | 引擎层再 clamp | 无 |
| 值域钳制 | LLM 只给关系 `[-6,6]` delta | 提示词范围 + 解析 clamp + 引擎 clamp | `[0,1_000_000]` |
| 硬长度/禁用词 | lore `name≤40`、`desc≤260`、机制词禁用（`validation.py:104-115`） | 无 | 自然语言约束 |
| 列表数量/ID 完整 | lore 列表长度 == 输入 ID 集合并精确匹配（`validation.py:82-84`） | 无 | 无 |
| 故事与事实隔离 | `is_story=True` 不进长期记忆；故事按概率生成 | narrative 只作文本，不参与规则 | 无叙述层 |
| 提供反面示例/禁令 | 模板“执行动作只能从给定的全部动作中选，且需满足 requirements”（`ai.txt:33`） | `Do NOT leave ... at 0`、`NEVER default ... to 0`（`ai_service.py:483, 559`） | `【错误提醒】`（`server.js:25`） |
| 规则说明书式 Prompt | 动作说明来自 `REQUIREMENTS_ID` 文案 | 100+ 行模板与枚举、emoji 对照、装备示例 | 预设自然语言 + few-shot |
| 输出格式强制 | 模板 JSON + `json5` 容忍 | 文本指令“ONLY single valid JSON block” | 双 system 消息隔离 + `response_format`（`server.js:333-344`） |

### 5.2 JSON 提取与解析

- 28 用 `json5`，能容注释/尾逗号/代码块，解析重试 3 次，失败抛 `LLMError`（`client.py:437-458`）。
- 29 用 `re.search(r'\{.*\}', raw, re.DOTALL)`，若正文含两个花括号块会贪婪匹配失败并静默归零（`ai_service.py:625, 693-701`）。
- 30 的 `extractJSON` 三层：`json` 围栏（大小写敏感）→ 贪婪花括号 → 直接 parse；注释声称处理 `&#44;` 但代码未实现（`server.js:168-176`）。
- [归纳] 三者都把“提取失败”当作可恢复事件而非致命错误，但只有 28 有解析重试，29/30 都是单次。

### 5.3 重试与超时

- 28：解析重试 3 次（从头重新调用 LLM）；HTTP 超时 120s；`world_lore` 有独立预算：总 240s、单 job 60s、最小重试预算 20s、style guide 超时 `min(20, remaining, task_timeout)`（`runner.py:72-90`）；world_lore 按 `max(8, 2×concurrency)` 窗口分批 `gather`（`runner.py:41-52`）。
- 29：无任何重试/超时；OpenAI SDK 默认会内部重试（`[推断]`，代码未配置）。
- 30：`fetch` 无超时、无 `max_tokens`、无重试；挂起请求会经 `requesting` 锁死循环（`public/index.html:702, 767, 782`）。

### 5.4 成本控制

- **28 的六层阀门**：(1) 统一网关按任务选 normal/fast 模型；(2) 全局信号量限并发；(3) 概率分层：自创 0.001、奇遇/霉运 0.005、机缘 0.01、小型随机事件 0.01、宗门随机事件 0.03、故事 0.08–1.0（`static/config.yml:59-122` 及报告 APPENDIX B.3）；(4) 零 LLM 背景板 NPC：预写 CSV 事件按 `region_tick_prob=0.25`、`avatar_witness_prob=0.03`、`action_echo_prob=0.15` 且月上限约束，只产 `Event` 不改状态（`src/systems/background_npc/service.py:30-75`）；(5) 宗门决策 3 年一次、思考 5 年一次；(6) 动作清单提前剔除不可能项以缩短 prompt。
- **29 的阀门**：事件生成周模式每 4 周一次（`routers/game.py:149`）、摘要每 3 回合（`:231`）、历史窗口截断（6/10/4/5/6）。[归纳] 周模式（52 周=13 事件+17 brief）反而比月模式（12+4）更贵，说明分频策略未统一预算。
- **30 的阀门**：无历史 → 单次输入与轮数无关；但键无上限时状态本身膨胀，成本仍可能单调上升。

### 5.5 规模上限

- 28：每角色每月一次独立请求（空闲才发），默认 9 NPC/3 宗门的小尺度假设；互动动作的对方响应另起 LLM 协程（`mutual_action.py:373`）。
- 29：玩家单国视角，每单元最多 1 次事件 + 每行动 1 次裁定 + 每 3 回合 1 次摘要 + 外交每次 2 次；周模式约 2 倍调用。
- 30：每次 tick 1 次调用；无多用户配额，公共部署下 `DEFAULT_API_KEY` 可被任意调用者借用（`server.js:288-295`），等于共享 Key 消耗器。

---

## 6. 已知缺陷与死路径

### 6.1 28 的缺陷

| # | 缺陷 | 证据 | 触发条件/后果 |
|---|---|---|---|
| 1 | `RelationResolver` 死路径 | `src/classes/relation/relation_resolver.py:23, 68, 177`；`src/` 内无调用方；`test_mode_fallbacks.py:53, 74` 仍为它注册；`static/config.yml:14` 仍配 `relation_resolver: fast` | 配置/模板/mock 造成“仍在运行”的假象，改它不产生任何行为 |
| 2 | `history_influence` 死配置 | `static/config.yml:18` 有档位，全仓无调用点 | 同上 |
| 3 | 空壳相位 | `src/sim/simulator_engine/phases/social.py:9-15` `phase_handle_interactions` 只把事件 id 加入 processed 就 return；相位 9/26 仍注册（`phase_registry.py:144, 161`） | 相位表有噪声，读代码误以为有互动处理 |
| 4 | 互动动作孤儿任务 | `mutual_action.py:358-388` 用 `loop.create_task` 发起对方响应并跨月轮询；抢占 `preempt_avatar`（`:246`）只清 `current_action`，无 `cancel()` | 抢占/死亡/读档后任务仍运行，结果可能写回过期对象 |
| 5 | 全局静态表原地改写 | `src/systems/world_lore_rewrite/apply.py:15-30` 直接改 `sects_by_id/techniques_by_id/weapons_by_id/...` 模块级 dict | 单进程多局并存互相污染；依赖 `world_lore_snapshot` 还原 |
| 6 | 模板路径 import 时绑定 | `src/classes/relation/relation_delta_service.py:25` `TEMPLATE_PATH = CONFIG.paths.templates / ...` | 运行时切语言后可能仍加载旧语言模板 |
| 7 | 参数以显示名传递 + 候选截断 | `src/classes/action/param_options.py:220-247` `value=name`；`:11, 108` 截断 20 | 重名/头部偏置，角色多时后面的人永远不可选 |
| 8 | 失败原因不回灌 | `action_mixin.py:105-123` 非法计划只写 warning | 角色可能反复提出被拒的动作（`[推断]`） |
| 9 | 绕过分档的调用 | `gathering/auction.py:102`、`sect_random_event.py:126` 用 `call_llm_with_template` 未传 task（报告 APPENDIX B.2） | 成本分档失效，测试模式也无法覆盖 |

### 6.2 29 的缺陷

| # | 缺陷 | 证据 | 后果 |
|---|---|---|---|
| 1 | `at_war_with` 无写入入口 | `game_engine.py:852, 856` 仅在同盟防御时 append；`:80, 1200, 1218` 初始化 `[]` | 整套渐进战争（`game_engine.py:929-1067`）正常游玩不可达 |
| 2 | 枚举契约漂移 | 裁判提示词 `trade|military|diplomatic`（`ai_service.py:868`），引擎按 `commercial` / `diplomatique` / `militaire` 给奖励（`game_engine.py:624-625`） | 条约奖励恒 0；`Treaty.type` 注释写的是法文枚举（`models/game.py:74`） |
| 3 | 旧 `/action` 路径坏 | `routers/game.py:54-71` 把 dict 塞进 `ActionResult.consequences: str`（`models/game.py:37-43`） | pydantic v2 校验失败；`apply_action_result` 不结算数值（`game_engine.py:178-187`） |
| 4 | 装饰性状态 | `economy_modifier` 不参与 `_simulate_economic_tick`（`game_engine.py:712-742`，只有 `:568` 条约与 `:1207` 独立改它）；`sanctions_by`/`active_events` 无写入 | “只显示不生效” |
| 5 | 上下文与输入脱节 | `generate_turn_events` 忽略 `world_state` 参数（`ai_service.py:704-758`）；行动裁定只看前 12 国稳定度（`:459-462`） | 事件生成与当前世界无关，他国状态被截断 |
| 6 | 惰性失败 | 解析失败静默全零（`ai_service.py:693-701`）；动态摘要失败 `except: pass`（`routers/game.py:248-249`） | 模型持续输出坏 JSON 时玩家无感知 |
| 7 | 数据质量 | 关系 714 不对称、38 悬空目标、13 国缺 brief（报告实测） | 提示词与 UI 被脏数据带偏 |
| 8 | 无测试 / 无锁 | 全仓无测试；`_sessions` 无锁 | 回归靠手测；并发请求可能丢更新（`[推断]`） |

### 6.3 30 的缺陷

| # | 缺陷 | 证据 | 后果 |
|---|---|---|---|
| 1 | 双端 sanitize 漂移 | 服务端标量大类包 `{"数值": n}`（`server.js:257`）；客户端 `out[cat] = safeNumber(val, prev[cat])` 不包对象（`public/index.html:575-577`） | 同一响应两端归一结果不同，前端二次清洗可改坏结构 |
| 2 | `fallbackKeys` 死分支 | `server.js:212-217` 定义的三参分支，生产调用从未传第三参 | 死代码，测试也未覆盖 |
| 3 | 注释失实 | `server.js:168` 声称处理 `&#44;` 但未实现；`server.js:406-407` 告警称“重置为 0”实际继承旧值（`:209-210`） | 误导排障 |
| 4 | 无持久化/无历史/无超时 | 刷新回 `INITIAL_STATE`（`public/index.html:395, 830`）；日志只存最后一条（`:647-664`）；全仓无 `AbortController/max_tokens/timeout` | 挂起锁死循环，无法回放 |
| 5 | 公共部署共享 Key | `cors()` 全开（`server.js:8`）、`/evolve` 无鉴权限流、`DEFAULT_API_KEY` 回退（`:288-295`） | 任意调用者消耗服务端 Key |
| 6 | 开放 schema 键漂移 | 全量替换（`server.js:253-270`）；few-shot 混用“食物/粮食产量”（`:52, 55`） | 键膨胀、失忆 |
| 7 | 预设模式温度未钳制 | `server.js:316-321` 仅 custom 钳到 `[0,2]`；预设 mode 显式 temperature 直接 `Number(temperature)` | 与 README“0–2”不一致 |

### 6.4 跨项目共性缺陷与检查表（`[归纳]`）

1. **“写了规则但没有写入入口”**：29 的战争/制裁（`at_war_with` 只被同盟防御写），28 的空壳相位与死 resolver——每个状态字段都应列“写者/读者/触发/测试”四列清单。
2. **“双份契约”必然漂移**：29 提示词枚举 vs 引擎枚举；28 `RelationDeltaService.TEMPLATE_PATH`；30 前后端 sanitize、预设表、档位表。应单一数据源生成或共享模块。
3. **“展示丰富、实际不生效”**：29 `economy_modifier`、`sanctions_by`；28 `ActionPlan.priority/expiry_month/max_retries` 未参与调度（报告 §ESSENCE 5）。UI 上每个数字都应标注是否驱动规则。
4. **“静默失败”**：29 解析归零、28 丢计划不回灌、30 `warnings` 与实际行为不一致。失败必须可观测，最好能被下一轮 prompt 感知。
5. **“孤儿异步与全局状态”**：28 `create_task` 不取消、全局 dict 原地改；29 无锁 `_sessions`；30 无超时。LLM IO 必须可取消、带超时，写入必须串行。

---

## 7. 对自研 WorldBox-like 的建议

### 7.1 定位原则

- **LLM 应定位为“叙述 / 外交角色 / 内容生成层”，而不是核心物理 / 规则层**：地形、气候、生态、寻路、战斗判定、经济守恒、人口、合法性、随机种子全部由确定性规则完成（28 的战斗公式、修炼公式是范本：胜率 `clamp(sigmoid(0.15·diff), 0.01, 0.99)`、伤害 `randint(24,36)·sqrt(hp_scale)·ratio`，`src/systems/battle.py:20-184`）。
- **LLM 的四类合法岗位**：(1) 低频策略提案（每实体每 N 回合，从合法动作 + 动态参数候选中选）；(2) 增量提案（叙述 + 有界 delta，经 schema 与双 clamp）；(3) 外交/角色表演与独立裁判（表演与裁定分离）；(4) 内容生成（开局世界观、事件扩写、编年史摘要、命名/绰号/身世）。
- **LLM 的三类禁止岗位**：直接写状态、决定实体拓扑/坐标、决定生死与守恒量。

### 7.2 接口设计：提案 → 裁决 → 事件日志

推荐的三段式接口（吸收 28 的合法性与 29 的 delta 契约、30 的诊断）：

```
LLMProposal (JSON, 每任务一份 schema)
  ├─ action: enum[注册表 action key] + params{候选值}   # 28 风格：选择型
  ├─ deltas: {field: number} 或 narrative + effects      # 29 风格：增量型
  └─ narrative: str | events: [{title, desc}] | future: [{months_ahead, ...}]
Adjudicator（确定性代码）
  ├─ validate_schema(proposal) → 归一化 + 值域 clamp
  ├─ validate_world(proposal)  → can_start / 目标存在性 / 候选白名单 / 冷却 / 资源
  ├─ apply(deltas)             → 引擎层再 clamp + 公式结算
  └─ emit(fact_events[])       → append-only 事件日志（带 source: llm|rule|player）
ProposalEnvelope → 审计日志（task, model, prompt_hash, raw, parsed, warnings, source）
```

关键要求：
- **一次只提议、不落地**：提案与写入分离，写入只发生在裁决器；失败时降级为“无提案”或默认规则，而不是猜测模型意图。
- **裁决结果要回灌**：记录被拒原因，下一轮摘要中给模型一条“你上次的 X 因 Y 被拒”，修复 28 的“发呆”问题（`[推断]`，28 报告已指出其缺失）。
- **事件日志分层**：`fact`（规则生成的稳定事实，进记忆）与 `narrative`（LLM 故事，仅展示）分开字段（28 的 `is_major/is_story`）；事件带 `source`、`targets`、`payload`、`caused_by`。
- **统一 `ChoiceRequest` 框架**：任何“有限选项”场景（外交通牒、事件弹窗、任务奖励、招募）都构造 `{task_name, situation, options[{key,title,desc}], fallback_policy}`，由 LLM/规则/玩家三来源解析（28 `src/systems/single_choice/engine.py:48-80`）。
- **配置注入**：模型地址/Key/档位按请求头或会话注入，不落服务端全局（29 `backend/app/dependencies.py:16-29` 的 `get_ai_config` 五头；28 的 `LLMConfig.from_mode` + `RunConfig` 随存档）。
- **玩家/Mod 内容隔离**：玩家自定义世界提示词与输出格式契约分属不同消息，并用单测锁定“自定义提示词不携带格式规则”（30 `server.js:333-344`、`test/server.test.js:370-378`）。

### 7.3 可选模型适配与网关

`LLMGateway.call_task(task, template, infos, mode=None)` 一个入口管六件事（28 `src/utils/llm/client.py:413-496` 范式）：
1. 任务注册表：`{task: {mode, template, parser, fallback, max_retries, max_concurrency, budget}}`；
2. 档位（normal/fast）与可选后端（OpenAI 兼容 / Anthropic 原生；28 `_call_openai`/`_call_anthropic`）；
3. 全局信号量 + 超时（建议 per-task timeout 与总 deadline，学 28 world_lore 的 240/60/20 三层预算，`src/systems/world_lore_rewrite/runner.py:31-46`）；
4. 解析重试（`json5` 或更严格的提取 + 重试 2–3 次）；
5. 结构化异常（`LLMError`/`ParseError`/`ProviderCallError` 分类，含“需要配置”通知）；
6. 离线/录制回放钩子（§7.4）。

### 7.4 离线可复现（录制 / 回放 LLM 响应）

三项目共同的空白：**没有录制回放、没有 LLM 响应快照、没有确定性种子**（28 只有 test_mode 的规则 fallback；29 无种子；30 只有 temperature）。自研建议：

- **录制**：`LLMRecorder` 以 `key = hash(task + canonical_template + canonical_infos + model)` 把 `{raw, parsed, timestamp, provider}` 落盘（JSONL）。对同一世界同一提示词可重放。
- **回放**：测试/CI 模式下 `LLMGateway` 查录制文件；命中返回原响应，未命中按策略：严格失败（CI）或走规则 fallback（演示）。
- **测试模式**（学 28 `test_mode`）：单局字段随存档保存；已注册任务给确定性、可解析的 fallback；未注册任务**失败封闭**；`ContextVar` 作用域而非全局开关（`src/utils/llm/runtime_mode.py:10-28`、`docs/specs/rule-based-test-mode.md:42-51`）。
- **确定性随机**：给世界一个 `run_seed`，所有规则随机用派生 RNG；LLM 的 temperature 与种子写入快照，使“同种子 + 同录制 = 同世界”。
- **schema 版本**：提案/事件/存档都带 `schemaVersion` 与 `migrate(vN→vN+1)`；不要走 30 的“三处无版本号软兼容”（`public/index.html:505-530`、`server.js:124-128`）。

### 7.5 成本预算

- **分层预算表**：对每类调用定义 `{frequency, context_window, max_tokens, trigger, cache_key, per_world_budget}`（学 29 的分频窗口 + 28 的任务档位）。
- **任务分级**：玩家可见/影响状态 = 付费；纯装饰 = 零 LLM（28 背景板 NPC 模板事件层，`src/systems/background_npc/service.py:30-75`）；摘要类 = 低频压缩。
- **硬预算与熔断**：每世界/每用户 token 与调用次数上限，超限降级为规则 fallback 并提示；这是三项目共同缺口。
- **并发上限**：全局信号量默认 10（范围 1–50，`settings_schema.py:42-54`）足够小尺度；大世界按相位批处理（`asyncio.gather` + 信号量）。
- **窗口截断**：历史/外交 `[-K:]`，事件进记忆前先压缩；给模型固定预算槽位而非随轮数增长的对话历史（30 的 O(状态键) 思路 + 29 的 brief）。

### 7.6 何时不要用 LLM

1. 需要守恒/精确数值的结算（战斗、经济、人口、资源）——28/29 证明必须规则化。
2. 合法性与可达性（寻路、距离、冷却、资源、境界条件）——28 的 `can_possibly_start`/`can_start`。
3. 坐标系/拓扑/实体存在性——29 的 POI 坐标交给随机抖动而非模型。
4. 高频、每 tick、每单位都要算的东西——用规则状态机或预写模板（28 背景 NPC）。
5. 有标准答案、可单元测试的纯函数——用代码。
6. 需要离线复现/确定性回放的场景——升级为录制回放或规则 fallback。
7. 成本敏感或模型不可靠（本地小模型易截断长 prompt、格式崩坏）时，降级为“规则默认执行 + 可选 LLM 调味”（28 宗门 `plan=None` 时默认规则）。

### 7.7 分阶段落地路线（`[归纳]`）

| 阶段 | 借用来源 | 交付物 |
|---|---|---|
| P0 骨架 | 30 | 两层/受控数值态契约 + 三级解析 + 双消息隔离 + `{state, raw, warnings}` + 差分 UI |
| P1 加固 | 30 + 29 | 超时/取消、`max_tokens`、鉴权/限流、`schemaVersion`；tick/日期注入；`PendingConsequence` 延迟后果；`nation_brief + dynamic_brief`；delta clamp；键白名单/别名/缺键回填；录制回放 |
| P2 世界化 | 28 | 实体 + 动作注册表 + 参数候选 + 二次校验；规则结算公式；事件表 + 观察者投影；存档 section + 读档顺序；test_mode 整局语义；预算熔断 |

---

## 8. 关键数据结构字段表、伪代码与避坑清单

### 8.1 字段表

**A. `ActionProposal`（28 风格 动作提案 + 自研扩展）**

| 字段 | 类型 | 语义 | 约束/来源 |
|---|---|---|---|
| `avatar_name` | str | 提案主体（28 用角色名作键） | 必须在决策对象集合中（`ai.py:85`） |
| `avatar_thinking` | str | 第一人称想法 | 仅展示/日志 |
| `current_emotion` | enum | 情绪 | 10 枚举之一，非法回退 `CALM`（`ai.py:111-116`） |
| `short_term_objective` | str | 短期目标 | 写入 `planned_actions` 元数据 |
| `action_name_params_pairs` | list[[str, dict]] | 动作名 + 参数 | 动作名来自 `ALL_ACTUAL_ACTION_CLASSES`，仅 `can_possibly_start` 通过者；参数值来自 `param_options`（≤20） |
| `params` 值 | str/int | 目标角色名/区域名/物品 ID/方向等 | 显示名风险（`param_options.py:220-247`），自研改为稳定 ID + 显示名分离 |

**B. `DeltaProposal`（29 风格增量，裁剪版）**

| 字段 | 类型 | 范围/约束 | 语义 |
|---|---|---|---|
| `narrative` | str | 非空，否则回退 raw | 叙述 |
| `applicable` | bool | 默认 true | 行动是否可行 |
| `relation_changes` | `{src:{dst:int}}` | `dst` 需存在；每对差 `[-100,100]` | 关系变化 |
| `stability_delta` | int | `[-30,30]` | 稳定度 |
| `economy_delta` / `military_delta` | float | `[-0.1,0.1]` | 乘法倍率 delta（作用于 gdp/gdp_per_capita/gdp_growth） |
| `domestic_events` | list[≤2] | `severity∈[1,3]`、`stability_impact∈[-15,10]` | 国内事件 |
| `stat_deltas` | 5 键 dict | 各 `[-10,10]`，状态上限 120 | 战略指数 |
| `equipment_changes` | dict | 键白名单 7 类；值 `≥0` | 装备 |
| `future_events` | list[≤2] | `months_ahead∈[1,4]`、`stability∈[-20,15]`、`economy∈[-0.05,0.05]` | 延迟后果 |
| `map_poi` | object\|null | 坐标由规则生成 | 兴趣点 |

**C. `Event` / `EventObservation` / `PendingConsequence`（记忆主结构）**

| 结构 | 关键字段 | 来源/约束 |
|---|---|---|
| `Event` | `id, month_stamp, content, related_avatars, related_sects, is_major, is_story, event_type, render_key, render_params, subject_snapshots, observations, created_at` | `src/classes/event.py:15-39`；`is_major` 进长期记忆、`is_story` 不进 |
| `EventObservation`（SQLite） | `id, event_id, observer_avatar_id, subject_avatar_id, propagation_kind, relation_type` + `UNIQUE(event_id, observer_avatar_id, propagation_kind)` | `event_storage.py:133-145`；`self_direct` 自动生成；`close_relation_major` 1 跳传播 |
| 传播权重 | 父母/子女/道侣 90；义兄弟/师徒 70 | `close_relation_event_service.py:16-22` |
| `PendingConsequence` | `id, trigger_year, trigger_month, source_action, title, description, event_type, stability_impact, economy_impact` | `models/game.py:85-94`；到期转 `WorldEvent(triggered_by_player=True)` |

**D. 上下文预算配置（自研建议 schema）**

| 字段 | 类型 | 示例 | 作用 |
|---|---|---|---|
| `static_brief` | str | 世界观/国家史实要点 | system 消息静态段 |
| `dynamic_brief` | str | 3–5 条 bullet | 每 M 回合增量压缩，带来源事件 ID |
| `recent_facts` | list[Event] | 最近 K 条 related | 固定 K，不随轮数增长 |
| `pending` | list[PendingConsequence] | 未到期后果 | 显式“待触发后果”槽位 |
| `time` | `{tick, year, month, day, dt}` | 注入 prompt | 修复 30 无时间感 |
| `token_budget` | int | 例如 2k | 超预算截断最旧摘要 |

### 8.2 伪代码

**C.1 提案 schema（JSON Schema 摘要）**

```json
{
  "type": "object",
  "required": ["narrative", "applicable"],
  "properties": {
    "narrative": {"type": "string", "minLength": 1},
    "applicable": {"type": "boolean"},
    "action": {
      "type": "object",
      "properties": {
        "name": {"enum": ["MoveToAvatar", "Breakthrough", "Talk", "..."]},
        "params": {"type": "object"}
      }
    },
    "deltas": {
      "type": "object",
      "properties": {
        "stability": {"type": "integer", "minimum": -30, "maximum": 30},
        "economy": {"type": "number", "minimum": -0.1, "maximum": 0.1},
        "relations": {"type": "object"}
      }
    },
    "future_events": {"type": "array", "maxItems": 2, "items": {"$ref": "#/$defs/FutureEvent"}}
  },
  "additionalProperties": false
}
```

**C.2 裁决循环（提案 → 校验 → 写入 → 事件）**

```python
async def decide_phase(world, step_ctx):
    targets = [a for a in step_ctx.living if a.needs_decision() and not a.is_player_controlled]
    if not targets: return []
    results = await asyncio.gather(*[gateway.call_task(
        "action_decision", "ai.txt", build_info(a, world)) for a in targets])
    for a, raw in zip(targets, results):
        proposal = parse_proposal(raw)                      # 失败 -> None，记 warning
        if proposal is None: continue
        for name, params in proposal.actions:               # 28: 逐条提交
            action = registry.make(name, a, world)
            if action is None: audit_reject(a, name, "unknown_action"); continue
            ok, reason = action.can_start(**filter_kwargs(action.can_start, params))
            if not ok: audit_reject(a, name, reason); continue
            ev = action.start(**filter_kwargs(action.start, params))
            step_ctx.add_events([ev])
            a.current_action = ActionInstance(action, params)
    return step_ctx.events

def apply_deltas(world, proposal, scale):
    for src, dst_map in clamp_relation(proposal.relations):   # 解析层
        for dst, d in dst_map.items():
            if not world.has_country(dst): continue           # 目标存在性
            world.relation[src][dst] = clamp(-100, 100, world.relation[src][dst] + d)
    world.stability = clamp(0, 100, world.stability + clamp(-30, 30, proposal.stability) * scale)
    for fe in proposal.future_events[:2]:
        world.pending.append(PendingConsequence(trigger=add_months(world.date, fe.months_ahead), ...))
    for ev in proposal.events:                                # fact 事件
        world.event_log.append(Event(..., source="llm", is_story=False))
```

**C.3 记忆注入（观察者投影 + 摘要 + 预算）**

```python
def build_context(world, observer):
    facts = event_store.query(observer_id=observer.id, audience="OBSERVED",
                               scope="MAJOR", limit=K_MAJOR, chronological=True)
    rendered = [render_observed_event(e, obs) for e, obs in facts]   # 视角改写
    brief = world.brief[observer.faction]                             # 静态 nation_brief
    dynamic = world.dynamic_brief.get(observer.faction, "")           # 每 M 回合摘要
    pending = [p for p in world.pending if p.faction == observer.faction]
    ctx = {
        "static_brief": brief,
        "recent_development": dynamic,
        "recent_major_events": rendered,
        "pending_consequences": [p.title for p in pending],
        "time": {"turn": world.turn, "date": world.date_str()},
    }
    return truncate_to_budget(ctx, max_tokens=TOKEN_BUDGET)           # 超预算丢最旧
```

**C.4 录制/回放（确定性）**

```python
async def call_task(self, task, template, infos):
    prompt = render(template, infos)
    key = sha256(task + prompt + self.model + str(self.temperature))
    if self.mode == "replay":
        rec = self.recordings.get(key)
        if rec is None and self.strict: raise ReplayMiss(key)
        return parse(rec["raw"]) if rec else self.rule_fallback(task, infos)
    raw = await self._request(prompt, timeout=self.timeout(task))
    if self.mode == "record":
        self.recordings.append({"key": key, "raw": raw, "task": task, "model": self.model})
    return parse_with_retry(raw)                                     # 失败重试 2–3 次
```

### 8.3 避坑清单（编号，均带证据或来源）

1. **每个状态字段必须有唯一写入入口与端到端测试**（29 战争无入口，`game_engine.py:852-856`）。
2. **别在 prompt 和引擎各写一份枚举**（29 `ai_service.py:868` vs `game_engine.py:624-625`）。
3. **别让 UI 展示不驱动规则的数字**（29 `economy_modifier`；28 未用的 Plan 字段）。
4. **别用双份 sanitize/预设/档位表**（30 `server.js:257` vs `public/index.html:576`）。
5. **别忽略解析失败的可见性**（29 静默归零）；warnings 要基于 raw↔sanitized 差分。
6. **别在无超时/无取消下 await LLM**（30 全仓无 timeout/AbortController；28 `create_task` 不取消）。
7. **别把 LLM 输出直接当下一状态**（30 的开放 schema 失忆/键膨胀）。
8. **别把“开放字段”全量替换**：至少 prev 键并集回填 + 别名表。
9. **别把闭集候选截到任意前 20 条**（28 `param_options.py:11, 108`），要排序/分层/分页。
10. **别在候选值里用显示名当主键**（28 `_avatar_options`），用稳定 ID。
11. **别让 LLM 决定坐标/拓扑/实体存在性**（29 POI 坐标改随机抖动）。
12. **别把“玩家提示词”并入格式契约**（30 用两条 system 消息隔离并测试锁定）。
13. **别忽略 `test_mode` 的失败封闭**（28 未知任务抛错，防新任务偷联网）。
14. **别在工作线程里改全局静态表**（28 `world_lore_rewrite/apply.py:15-30`）。
15. **别在模块 import 时绑定依赖路径/配置**（28 `TEMPLATE_PATH`、`RelationDeltaService:25`）。
16. **别把 `Pass`/空壳相位留在相位表里**（28 `phases/social.py:9-15`）。
17. **别让死配置/死 mock 制造“仍在运行”的假象**（28 `RelationResolver`、`history_influence`）。
18. **别忽略上下文截断（前 12 国）与未用参数**（29 `ai_service.py:459-462, 704-758`）。
19. **别用 `except: pass` 吞掉摘要/事件生成失败**（29 `routers/game.py:248-249`）。
20. **别用无版本号的软兼容替代 `schemaVersion`**（30 `index.html:505-530`、`server.js:124-128`）。
21. **别让公共部署共享服务端 Key（CORS 全开 + 无鉴权限流）**（30 `server.js:8, 288-295`）。
22. **别把“故事正文”当事实写进记忆**（28 `is_story=True` 不进长期记忆）。
23. **别做“一次调用同时表演与结算”**（29 外交表演/裁判分离；裁判需带世界状态）。
24. **别让延迟后果只存在文本里**（29 `source_action` 仅存文本；自研用 `caused_by` 事件 ID）。
25. **别把 LLM 当随机数源**：种子进规则 RNG，录制/回放保证复现。

### 8.4 证据锚点索引（关键 30 条）

| # | 项目 | 锚点 | 断言 |
|---|---|---|---|
| 1 | 28 | `src/sim/simulator_engine/phase_registry.py:135-165` | 29 相位顺序表 |
| 2 | 28 | `src/sim/simulator_engine/phase_runner.py:29-43` | 顺序执行/自动 await/reset 中止 |
| 3 | 28 | `src/sim/simulator_engine/context.py:12-40` | StepContext 快照/事件收集 |
| 4 | 28 | `src/sim/simulator_engine/finalizer.py:16-56` | 去重/传播/入库/月份+1 |
| 5 | 28 | `src/classes/ai.py:50-120` | 单角色一次 JSON 决策与容错 |
| 6 | 28 | `src/sim/simulator_engine/phases/actions.py:11-35, 79-102` | 决策对象筛选、补跑上限 |
| 7 | 28 | `src/classes/core/avatar/action_mixin.py:74-124` | `commit_next_plan` 二次校验 |
| 8 | 28 | `src/classes/actions.py:39-58` | `get_action_infos` 动态过滤 |
| 9 | 28 | `src/classes/action/param_options.py:11, 108, 220-247` | 候选上限 20、显示名 value |
| 10 | 28 | `src/utils/llm/client.py:281-293, 413-496` | 信号量、to_thread、重试、test_mode 分支 |
| 11 | 28 | `src/utils/llm/test_mode_fallbacks.py:41-77` | 确定性 fallback 与失败封闭 |
| 12 | 28 | `src/classes/event_storage.py:91-150, 174-275` | 四表 schema 与幂等写入 |
| 13 | 28 | `src/classes/close_relation_event_service.py:16-22` | 亲密权重 90/70 |
| 14 | 28 | `src/classes/event_renderer.py:10-42` | 观察者视角改写 |
| 15 | 28 | `src/classes/relation/relation_delta_service.py:25, 49-81` | LLM delta ±6 + 导入时绑定路径 |
| 16 | 28 | `src/classes/relation/relation_resolver.py:23, 68` | 无调用方死路径 |
| 17 | 28 | `src/systems/world_lore_rewrite/runner.py:31-90` + `validation.py:73-115` | 超时预算、强校验 |
| 18 | 28 | `src/systems/world_lore_rewrite/apply.py:15-30` | 全局表原地改写 |
| 19 | 28 | `src/sim/simulator_engine/phases/social.py:9-15` | 空壳互动相位 |
| 20 | 28 | `src/classes/mutual_action/mutual_action.py:246, 373` | 抢占不取消 create_task |
| 21 | 29 | `backend/app/services/ai_service.py:622-701` | 解析归一 + 钳制 + 静默全零 |
| 22 | 29 | `backend/app/services/game_engine.py:212-318, 321-376` | 双层 clamp 与九阶段单元 |
| 23 | 29 | `backend/app/services/ai_service.py:847-921` | 外交裁判与解析 |
| 24 | 29 | `backend/app/services/game_engine.py:580-639` | 外交效果回写 + 枚举错配 |
| 25 | 29 | `backend/app/services/game_engine.py:745-771` | PendingConsequence 触发 |
| 26 | 29 | `backend/app/routers/game.py:147-149, 231-249` | 分频事件与 dynamic_brief |
| 27 | 29 | `backend/app/services/game_engine.py:825-868, 929-985` | 同盟防御写 at_war_with、渐进战争 |
| 28 | 29 | `backend/app/services/ai_service.py:48-64` | nation_brief + dynamic_brief 前缀 |
| 29 | 30 | `server.js:12-26, 137-150, 333-344` | 格式契约、自定义提示词、双 system 隔离 |
| 30 | 30 | `server.js:167-272, 286-421` + `public/index.html:560-583, 773-790` | 三级解析、sanitize、/evolve、客户端循环与漂移 |

### 8.5 与其他文档的关系

- 本手册是横向综合，单个项目的完整源码细节见 `reports/28-cultivation-world-sim/REPORT.md`、`reports/29-phos/REPORT.md`、`reports/30-worldbox-llm/REPORT.md` 及其 `APPENDIX.md`、`ESSENCE.md`、`notes/`。
- 谱系对照（30 ↔ 28 ↔ 29 的三端点与 P0–P2 路线）另见 `reports/30-worldbox-llm/DEEP_DIVE_lineage_28_29_30.md`；本文在其基础上补全了 28/29 的源码级回读与新锚点（如 §6 缺陷清单、§7.4 录制回放、§8 字段表）。
- 本文所有数字、阈值与公式均来自源码核验或三份已核实报告；未运行任何项目代码，运行时行为判断已标 `[推断]`/`[归纳]`。

---

## 9. 补充专题：长期演化、受控 schema、上下文压缩与可观测性

> 本节是对 §2–§5 的加厚：三个项目的共同短板恰好集中在“长线”上，单独展开便于自研立项时排期。

### 9.1 长线因果：三项目里最便宜的回响机制

29 的 `PendingConsequence` 是全谱系里成本最低的“长线历史感”来源：模型在一次裁定 JSON 里顺手写 0–2 条 `future_events`（`months_ahead 1–4`、`stability∈[-20,15]`、`economy∈[-0.05,0.05]`），引擎把它们入队并在到期单元触发 `WorldEvent(triggered_by_player=True)` 并施加稳定度/经济（`backend/app/services/ai_service.py:669-679`、`game_engine.py:298-314, 745-771`）。其局限同样清楚：只有月粒度比较、`source_action` 只存文本、没有“待发生后果”预览、周模式下不乘 `scale` 会放大影响（`reports/29-phos/ESSENCE.md` 精华 2）。

自研若要把它升级为“事件 DAG”，最小改动是三件事（`[归纳]`）：
1. `PendingConsequence` 增加 `id`、`caused_by_event_id`、`source_country`、`scale_aware: bool`；
2. 触发时写入 `WorldEvent.caused_by`，让前端能把“三月前签的条约到期”画成因果链；
3. 每次 tick 扫描到期项时按 `trigger_date <= now` 且 `fired == false` 幂等处理，防止回放/重放重复触发。

### 9.2 受控开放 schema：给 30 的开放字典加“护栏”而不失主题自由度

30 的开放数值态证明了“主题零代码可换”（`server.js:35-150` 四个 persona + 自定义提示词），但它的代价是键漂移与全量替换失忆。自研若要保留“玩家可自定义世界”的灵活性，建议采用**两段式 schema**（`[归纳]`）：

1. **核心层（封闭）**：每类世界有固定字段白名单与值域（类似 28 的领域模型、29 的 `CountryState`，例如 `population, food, stability, military, tech`），由规则引擎消费，LLM 只能给这些字段的 delta。
2. **扩展层（开放）**：允许 LLM 生成“风味指标”（`magic_density, dragon_fear` 等），但必须遵守：键数上限（如每类 ≤12）、别名归一表（`食物→food`、`粮食产量→food`）、缺失键回填（prev 并集）、变化率上限（`|new-old| ≤ max(5% · old, 10)`，`[推断]` 具体阈值可按题材配置）。

30 已有的两处可复用零件：`describeOracleStrength` 的“连续数值→语义档位+描述文本”（`server.js:156-165`）可直接作为“变化率/影响强度”的提示词编码；`{state, raw, warnings}` 响应契约（`server.js:380-386`）可直接作为扩展层诊断格式。

### 9.3 上下文压缩与摘要质量

三项目对“历史如何进 prompt”给出三种做法，质量与成本依次为：
- **28**：事件表查询 → 按观察者过滤 → 原样注入最近 10 重大 + 10 小事（`info_presenter.py:524-545`）——精确、可追溯，但长度随事件文本线性增长，无摘要。
- **29**：`nation_brief`（离线写死）+ `dynamic_brief`（每 3 回合 LLM 压 3–5 条 bullet，`ai_service.py:924-957`）——长度可控，但摘要本身会累积幻觉且固定英文；`recent_events[-6:]` 只取标题。
- **30**：无历史——成本恒定为 O(状态键数)，但失忆。

自研建议（`[归纳]`）：
- 摘要器输出**带来源事件 ID 的结构化 bullet**（`[{text, source_event_ids:[...]}]`），显示时保留“可点回原文”，避免 29 式不可追溯摘要；
- `dynamic_brief` 采用**增量合并**而非全量重写：旧摘要 + 最近事件 → 新摘要，限制 bullet 数（3–5）与每条字数（≤60 字），并让摘要器接收确定性输入（事件标题 + 关键数值变化），不喂 narrative 故事；
- 预算槽位固定：`static_brief`（常量）+ `dynamic_brief`（≤N 字）+ `recent_facts`（≤K 条）+ `pending`（≤M 条）+ `time`，整体 `truncate_to_budget`；
- 摘要失败时保留旧摘要并记录 warning，不要像 29 那样 `except: pass`（`routers/game.py:248-249`）。

### 9.4 可观测性：把“模型故障”变成一等公民

三个项目里只有 30 把诊断搬到了 UI（`warnings` 告警条 + 原始输出对照，`public/index.html:647-681`），但 30 的 warnings 只查类型不查数值；28 与 29 的诊断只进日志（28 `action_mixin.py:105-123`，29 `ai_service.py:693-701`）。自研应做的“LLM 调用可观测性最小集”（`[归纳]`）：

| 观测项 | 采集点 | 用途 |
|---|---|---|
| `task_name / model / mode` | 网关入口 | 成本分账、档位核对 |
| `prompt_tokens / completion_tokens`（如上游返回） | 网关出口 | 预算熔断、prompt 膨胀预警 |
| `latency_ms / retry_count / parse_failed` | 网关出口 | 稳定性看板 |
| `raw_response`（截断）+ `parsed` 摘要 | 解析后 | 回放与排障 |
| `warnings[]`（差分式） | 裁决层 | 上一轮是否出现越界/继承/缺键 |
| `rejected_plans[]`（动作名 + 原因） | 提交层 | 回灌给下一轮 prompt，修复 28 “发呆” |
| `fallback_used / fallback_reason` | 领域层（28 `single_choice` 的 `ChoiceSource.FALLBACK`） | 统计 LLM 可用率 |

一个可直接抄的样板是 28 的 `SingleChoiceDecision`：`selected_key/thinking/source(LLM|PLAYER_ROLEPLAY|FALLBACK)/raw_response/used_fallback/fallback_reason`（`src/systems/single_choice/models.py:11-16, 44-52`），它把“谁做了这个决定、是否兜底、为何兜底”做进了返回值，而不是只留一行日志。

### 9.5 存档与迁移

- **28**：SQLite 事件库 + 7 个存档 section（`meta/run_config/custom_content/world/avatars/...`），`meta` 里写版本、事件数、存活/死亡数、`map_id`、`run_config_snapshot`（`src/sim/save/sections/save_sections.py:33-66`）；读档按 8 段顺序恢复（报告 APPENDIX D.7）。`test_mode` 随 `run_config_snapshot` 保存并在读档后恢复（`docs/specs/rule-based-test-mode.md:42-51`）。
- **29**：整份会话 JSON 原子写（临时文件 + `os.replace`）+ 最近 10 份快照（`backend/app/services/game_engine.py:12, 27-52`），但快照不含 RNG 状态与 LLM 记忆、无 `schema_version`（报告已指出）。
- **30**：无世界存档；仅 localStorage 配置 + 三处无版本号软兼容（`public/index.html:505-530`、`server.js:124-128, 231-249`）。
- **自研最小存档清单**（`[归纳]`）：`schemaVersion`、`run_seed`、`rng_state`、`run_config`（含模型档位、test_mode、内容语言）、世界实体与索引、事件表（append-only）、`pending_consequences`、`dynamic_brief` 与其来源事件 ID、`llm_recordings` 的 key 索引（或指向外部录制文件）。恢复顺序：meta → run_config → 世界/实体 → 关系/索引重建 → 事件表 → 延迟队列与摘要 → 重放游标。

### 9.6 并发模型对比

| 项目 | 世界锁/串行化 | LLM IO 是否持锁 | 异步任务生命周期 |
|---|---|---|---|
| 28 | 统一 mutation 锁 `SessionRuntime._mutation_lock = asyncio.Lock()`（`src/server/runtime/session.py:56`），所有改世界操作走 `run_mutation`（`:252-280`）；`AGENTS.md:86` 定为硬规则“所有会修改世界状态的 API 必须通过统一 mutation 入口串行化” | 不持锁：扮演提交拆成 `prepare`（持锁）→ `await LLM`（锁外）→ `commit/rollback`（持锁）（`src/server/services/roleplay_service.py:416-440`、`_restore_roleplay_decision_wait:404-414`） | 相位内 `asyncio.gather`；互动动作 `loop.create_task` **不取消**（`mutual_action.py:373`），抢占只清 `current_action`（`:246`） |
| 29 | 无锁；`_sessions` 全局 dict + 每单元同步 `_save_session` | SSE generator 内 await LLM，HTTP 层无并发保护 | 无后台任务；0 超时/取消 |
| 30 | 单请求无锁；客户端 `requesting` 布尔锁 | 无超时、无取消 | `setInterval` 计时器；无清理 |

对自研的直接结论（`[归纳]`）：抄 28 的“单锁串行 + LLM 锁外 IO + prepare/commit 两段式”；把“所有异步 LLM 任务登记到可取消的任务表”，在世界 reset/读档/角色死亡时统一 `cancel()`；为每次调用设 deadline，超时按 fallback 处理。

### 9.7 多实例/多人化的迁移注意点

三个项目都是单世界、单玩家视角（29 是单国视角，30 是单浏览器），但自研若做多人/多局并存，有三个已被它们踩过的坑（`[归纳]`）：
1. **全局可变静态对象**：28 的 `world_lore_rewrite/apply.py:15-30` 直接改模块级 `sects_by_id` 等；多局并存必须改成“每世界一份数据副本”。
2. **每请求配置注入而非全局**：29 用五个请求头注入 `AiConfig`（`backend/app/dependencies.py:16-29`），28 用 `RunConfig` 随存档保存；多租户下 Key/模型/语言应走会话级配置，且服务端不落明文 Key（30 把 Key 存 localStorage 每请求上送，公共部署等于共享 Key，`server.js:288-295`）。
3. **CORS/鉴权/限流**：30 `cors()` 全开且 `/evolve` 无鉴权（`server.js:8, 286`）；自研网关层就要有用户认证、每用户速率与预算上限。

### 9.8 决策速查：何时选哪种 LLM 形态

| 场景 | 推荐形态 | 参照 | 不推荐的代价 |
|---|---|---|---|
| 单位/角色日常行为 | 低频“选择型”提案 + 规则状态机 | 28 `can_possibly_start`/`can_start` | 每 tick 全量 LLM → 成本线性爆炸、无法推理 |
| 玩家/国家政策行动 | 单次“增量型”JSON + 双层 clamp | 29 `_parse_action_json` + `apply_action_result_to_session` | 自由文本直改状态 → 不守恒、不可测 |
| 外交/谈判/对话 | 表演 + 独立裁判双调用 | 29 `get_country_response` + `analyze_diplomatic_exchange` | 单调用既演又判 → 数值随表演漂移 |
| 事件扩写/编年史 | 事实事件 + 概率触发故事（`is_story`） | 28 `StoryEventService` | 故事进记忆 → 幻觉污染 |
| 世界主题/开局设定 | 分块重写 + 强校验 + 逐块 fallback | 28 `world_lore_rewrite` | 整篇一次生成 → 超时/失败粒度粗 |
| 快照面板/数值演化 | 两层数值态 + sanitize（仅当无规则引擎） | 30 `sanitizeState` | 无规则引擎时强求守恒 → 做不出来 |
| 高频路人场景 | 零 LLM 预写模板事件 | 28 背景板 NPC | 给路人调 LLM → 预算被噪声吃掉 |

---

## 10. 自研接口草案（落地可直接开写的最小集）

> 以下是综合三项目后的一份“可直接开工”的接口草图，标 `[推断]` 的部分为基于前文模式的设计建议，而非任何项目现有代码。

```python
# ── 任务注册表（单一数据源，生成 prompt 枚举与测试 fallback）──
@dataclass(frozen=True)
class TaskSpec:
    name: str
    mode: str                 # "normal" | "fast"
    template: str             # 模板路径
    parser: str               # "json" | "json5" | "text"
    max_retries: int = 2
    timeout_s: float = 60.0
    max_tokens: int | None = None
    concurrency: int = 8
    test_fallback: Callable[[dict], dict] | None = None   # None -> 失败封闭

TASKS: dict[str, TaskSpec] = {
    "action_decision": TaskSpec("action_decision", "normal", "ai.txt", "json5", test_fallback=fallback_empty_actions),
    "story_teller":    TaskSpec("story_teller", "fast", "story.txt", "json", test_fallback=fallback_empty_story),
    "diplomacy_judge": TaskSpec("diplomacy_judge", "fast", "judge.txt", "json", test_fallback=fallback_zero_effect),
    "dynamic_brief":   TaskSpec("dynamic_brief", "fast", "brief.txt", "text", test_fallback=fallback_noop_brief),
}

class LLMGateway:
    async def call_task(self, task: str, infos: dict, *, world_ctx) -> dict:
        spec = TASKS[task]                                  # ValueError if unknown -> fail closed
        if world_ctx.test_mode:
            if spec.test_fallback is None: raise TestModeUnavailable(task)
            return spec.test_fallback(infos)
        prompt = render(spec.template, infos)
        self.budget.charge(task, prompt)                    # raises BudgetExceeded -> caller fallback
        key = sha256(task + prompt + self.model + str(self.temperature))
        if self.replay.has(key): return self.replay.get(key)
        async with self.semaphore(spec.concurrency):
            raw = await asyncio.wait_for(self._post(prompt, spec), timeout=spec.timeout_s)
        self.recorder.write(key, raw, task, self.model)
        return parse_with_retry(raw, spec)                  # raises LLMError after retries
```

对应到世界侧的三段式裁决：

```python
# 1) 提案层（LLM 只产出这里）
proposal = await gateway.call_task("action_decision", build_info(avatar, world), world_ctx=ctx)

# 2) 裁决层（纯规则、可单测）
decision = Adjudicator(world, registry).adjudicate(avatar, proposal)
#    - 未知动作 -> reject("unknown_action")
#    - can_start 假 -> reject(reason)
#    - 参数不在候选中 -> reject("param_out_of_options")
#    - delta 越界 -> clamp + warning
#    - 返回 {accepted: [ActionPlan], rejected: [(name, reason)], warnings: [...]}

# 3) 事件层（append-only + 观察者投影）
for ev in decision.events:
    event_log.append(ev)                                # fact，带 source="llm"
ctx.audit.record(avatar.id, proposal, decision, raw=raw, model=model)
```

`Adjudicator` 的 `rejected` 会被写进该角色下一轮上下文的一个短字段（如 `last_rejected_plans: ["Breakthrough: 未到瓶颈", ...]`），这既是最低成本的“反馈学习”，也不要求模型跨轮记忆（`[推断]`）。

---

## 11. 术语与速查表

| 术语 | 含义 | 项目/锚点 |
|---|---|---|
| 相位（phase） | 单步模拟内固定顺序的一个阶段，共 29 个 | 28 `phase_registry.py:135-165` |
| StepContext | 单步共享的运行时容器：在世角色快照 + 事件列表 + 去重集合 | 28 `context.py:12-40` |
| `is_major / is_story` | 事实事件进长期记忆 / 故事仅作展示不进长期记忆 | 28 `event.py:23-27` |
| 观察者传播（observation） | 同一事件按观察者生成不同措辞，如“你得知 X 被 Y 所杀” | 28 `event_storage.py:133-145`、`event_renderer.py:10-42` |
| 单一有限决策（single choice） | 从有限选项里选一个，来源可为 LLM/玩家/fallback | 28 `single_choice/models.py:11-52` |
| `test_mode` | 单局语义的规则模拟模式，绝不触网，未知任务失败封闭 | 28 `runtime_mode.py:10-28`、`docs/specs/rule-based-test-mode.md:42-51` |
| `dynamic_brief` | 每 3 回合由最近事件压出的 3–5 条 bullet，注入所有角色 | 29 `ai_service.py:924-957`、`routers/game.py:231-249` |
| `PendingConsequence` | 延迟后果队列，到期转世界事件并施加影响 | 29 `game_engine.py:745-771` |
| 表演 / 裁判 | 外交中“角色流式回复”与“独立裁判 JSON”分离两次调用 | 29 `ai_service.py:291-339, 847-921` |
| `sanitizeState` | 把任意 LLM 输出归一为两层嵌套有限整数状态 | 30 `server.js:228-272` |
| `safeNumber` | 值兜底顺序：有效→钳制、无效→继承旧值→0 | 30 `server.js:202-219` |
| 双 system 隔离 | persona/自定义世界提示词与输出格式契约分属两条 system 消息 | 30 `server.js:333-344` |

**参数速查（跨项目）**：28 信号量默认 10（1–50）、重试 3、urllib 超时 120s、`world_lore` 240/60/20s、关系 delta ±6、故事概率 0.08–1.0、背景 NPC 0.25/0.03/0.15；29 动作稳定性 ±30、经济/军事 ±0.1、未来事件 `months_ahead 1–4`、裁判关系 `[-10,20]`、经济 `[-0.02,0.03]`、摘要每 3 回合、快照 10 份、月 30 天；30 数值范围 0–1,000,000、嵌套 2 层、预设温度 0.7/1.0/1.3/1.7、自定义 0–2、神谕强度 0–100 步长 5、默认 tick 10 秒、默认态 `{"世界状态":{"稳定性":100}}`。

---

## 12. 结语：一句话给自研团队

**把 LLM 当“被严格约束的提案者、演员和写手”，而不是“世界的物理引擎”**：用 28 的“注册表 + 动态候选 + 二次校验 + 相位管线 + 事件表/观察者投影 + test_mode”做骨架，用 29 的“增量契约 + 双层 clamp + 延迟后果 + 静态/动态 brief + 表演/裁判分离”做外交与长线记忆，用 30 的“两层/受控状态契约 + 三级解析 + 双消息隔离 + `{state, raw, warnings}` 诊断 + 差分反馈”做轻量起点；同时补齐三者共同的四块空白——**录制回放/确定性种子、超时与取消、硬预算熔断、单源契约与 schemaVersion**。

（全文完）
