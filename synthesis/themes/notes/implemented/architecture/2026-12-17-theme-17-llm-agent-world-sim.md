# Agent Note: 专题 17 推荐技术路线：LLM 只作可选叙事/提案层——规则独享写权、录制回放与预算熔断

Status: implemented

## Problem

《新世界盒》已锁定“Rust 确定性模拟内核 + 规则可回放 + 数据驱动内容 + 每个生物/人可追溯”的方向，并在共享上下文中留下开放问题 Q5（LLM 叙述层是否作为可选模块、离线可复现）。项目群给出三条互斥路线：`28-cultivation-world-sim` 让每个空闲角色每月用 LLM 从动态合法动作/参数里选，规则裁决一切；`29-phos` 让 LLM 输出结构化增量并经解析层/引擎层双层钳制（外交再拆“表演 + 独立裁判”双调用）；`30-worldbox-llm` 直接用 LLM 当状态转移函数（仅 sanitize 值域与结构）；`33-zhulu-rebuild` 则把 LLM 当异步、可熔断、结果落快照的“AI 史官”外挂。若不先定边界，蓝图第 24 章会面临四类风险：① 把 LLM 放进规则裁决/每逻辑刻循环，导致不可复现、成本随人口爆炸；② 用开放状态字典全量替换造成键膨胀与失忆；③ 无超时/取消/预算/持久化，挂起请求与历史翻变；④ 叙事文本进入事实记忆，造成幻觉自我强化。预扫描 G11 与 Top-30 #22 要求专题 17 明确裁决，并把三项目共同的录制回放、预算熔断、单源契约与 schemaVersion 空白补上。

## Decision

**首选路线：把 LLM 定位为“可选、默认关闭的叙事与低频提案外挂”（`wb_narrative` crate，feature=`narrative`），规则层独享世界写权；默认走零 LLM 模板事件层与规则/考虑式事件；启用后所有输出经 `Proposal → Adjudication → Fact/NarrativeLog` 三段落地，并强制录制回放、硬预算熔断与锁外 IO。** 具体决策如下：

1. **边界与合法岗位**：LLM 只做四类低频、可等待、失败可降级任务——① 重大 `Fact` 的叙事扩写、编年史摘要、墓志铭/传说；② 玩家发起的外交“表演 + 独立裁判”；③ 低频策略提案（王朝/宗教/公会每 N 年一次，从引擎给出的合法动作清单 + 动态参数候选中选，28 模式）；④ 开局世界观/地名/传说分块重写与命名/谥号/绰号候选选择（28/33 模式）。**禁止岗位**：战斗胜负/伤害、经济守恒、人口资源、合法性/冷却/距离/坐标/拓扑/实体存在性、生老病死、随机数、存档结构；LLM 不直接写 `World`、不进每逻辑刻个体循环。依据：`28-cultivation-world-sim:src/classes/ai.py:50-120`、`src/classes/actions.py:39-58`、`src/classes/core/avatar/action_mixin.py:74-124`；`33-zhulu-rebuild:Scripts/Interop/LlmPromptBuilder.cs:6-24,95-124`；反例 `30-worldbox-llm:server.js:228-272,326-348`。

2. **数据分层与唯一写入点**：`Fact`（规则产生，进事件史/规则记忆/`world_hash`）、`NarrativeRecord`（模板/LLM 生成，进叙事日志/存档段 21，不进 `world_hash`）、`ProposalEnvelope`（原始返回/解析/告警，进录制与外部输入日志段 22）三层分离；`NarrativeRecord` 只由 `Adjudicator` 接受分支追加；`Fact.source=Narrative` 只用于展示性事实，不进规则记忆索引；`story` 的 `cited_fact_ids ⊆ 输入 fact_ids`。依据：`28-cultivation-world-sim:src/classes/event.py:14-40`、`src/classes/event_storage.py:91-150`、`src/classes/event_renderer.py:10-42`；`33-zhulu-rebuild:Scripts/Interop/LlmCommentStore.cs:24-46`；蓝图 §4.4（`synthesis/blueprint/research-multiplayer-mod-llm.md:1039-1134`）。

3. **决策边界与上下文记忆**：只在事件触发（种子化概率）、玩家行动、外交消息、低频定时边界调用；上下文固定槽位——时间（`tick/date/dt`）、静态 `brief`、结构化动态摘要（3–5 条 bullet，每条带 `source_event_ids`）、最近 K 条观察者可见 `Fact`、至多 M 条未触发 `PendingConsequence`、候选集、`last_rejected`（≤3 条）；观察者投影按“参与 + 传播 + 同地（可配）”裁剪。延迟后果由规则到期触发并写 `caused_by_event_id`，不由 LLM 二次生成。依据：`28-cultivation-world-sim:src/classes/close_relation_event_service.py:16-22`、`src/classes/event_renderer.py:10-42`；`29-phos:backend/app/services/ai_service.py:48-64,924-960`、`backend/app/services/game_engine.py:296-318,743-773`。

4. **外交表演与独立裁判**：采纳 29 的双调用（`diplomacy.reply.v1` Normal 流式、`diplomacy.judge.v1` Fast 小 JSON），但修复其缺陷——裁判输入必须含当前关系/条约/战争/稳定度/GDP；枚举与范围从代码常量单一来源渲染进 prompt 与 schema；裁判输出经 `Adjudicator` 世界校验 + 引擎层再钳制 + 白名单效果；条约奖励按同一枚举查表。纯对话可只走回复。依据：`29-phos:backend/app/services/ai_service.py:847-890`（枚举在 `:868`）、`backend/app/services/game_engine.py:580-640`（枚举在 `:624-625`）、`backend/app/routers/diplomacy.py:167-212`。

5. **统一网关与测试模式**：`TaskSpec` 注册表是唯一来源（模式/模板/schema/解析器/重试/超时/`max_tokens`/并发/频率/fallback）；全局信号量默认 4（1–16）；每任务超时（默认 20s；长任务另设）、解析重试 ≤2；HTTP 失败分类：401/403 立即熔断不重试、429/5xx 退避 ≤2、400/解析失败不重试、超时中止并 fallback；`test_mode` 未知任务失败封闭、已注册任务给确定性 fallback。依据：`28-cultivation-world-sim:src/utils/llm/client.py:281-293,325,380,444,473-496`、`src/utils/llm/test_mode_fallbacks.py:41-77`；`33-zhulu-rebuild:Scripts/Interop/LlmClient.cs:56-70,100-160`。

6. **预算、熔断与零 LLM 基线**：默认 `narrative.enabled=false`；零 LLM 模板事件层（背景板 NPC/市井/巡逻/庆典，CSV + 概率 + 月上限）常开；启用后每世界每日 `max_calls=400`、`max_tokens=300k`（可选 `max_cost`），超限熔断（禁用 Normal、Fast 降模板、记 `Fact::LlmBudgetExhausted` 一次、通知玩家）；按事实类型概率触发（战斗 0.4、关系大事 0.6、日常社交 0.08 等可配）；任务优先级 `DiplomacyReply > Story(major) > ChronicleSummary > NameSuggest > PolicyPropose > Story(minor)`。依据：`28-cultivation-world-sim:static/config.yml:59-122,94-101`、`src/systems/background_npc/service.py:30-60`；`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:16-34,220-262`；蓝图 §4.6（`research-multiplayer-mod-llm.md:1175-1235`）。

7. **离线可复现**：录制键 `blake3(task_name ‖ schema_version ‖ template_hash ‖ canonical_json(context_view) ‖ model_id ‖ params)`；上下文规范化（排序键、整数/定点文本、固定 locale，排除时间戳/主机名/渲染帧/UUID）；`ReplayPolicy::{Strict, RecordIfMiss, Record, Template}`；LLM 最终 `ProposalEnvelope` 裁决后写入 `ExternalInput::Narrative{seq,tick,task,prompt_hash,body_canonical}`（与 `Command` 同 `seq` 命名空间）；`Replay = seed + rule_hash + data_hash + Command 日志 + ExternalInput 日志`；`NarrativeLog` 不进 `world_hash` 但进存档段 21，`ExternalInput` 进段 22；读档不重调 LLM；世界 RNG 永不取自 LLM。依据：`33-zhulu-rebuild:Scripts/Persistence/ZhuluSaveCore.cs:294-306`、`Scripts/Interop/LlmCommentStore.cs:24-46`；`13-widelands:src/logic/replay.cc:53-268`；`17-project-alice:tests/determinism_tests.cpp:95-119`；蓝图 §4.5/§5.1（`research-multiplayer-mod-llm.md:1136-1174,1305-1332`）。

8. **IO 隔离与生命周期**：`wb_narrative` 后台线程只做 HTTP/解析/录制，不持 `World`；请求经 mpsc 发出、提案经 mpsc 收回，只在 `Phase::Command` 收割；每请求带 `generation=(world_id, epoch)`，读档/换世界/撤销时 `generation+=1` 并 `cancel_all()`；同一外交的回复+裁判在调度器内串行；模拟线程永不 await 网络。依据：`28-cultivation-world-sim:src/server/services/roleplay_service.py:416-440`、`src/server/runtime/session.py:56,252-275`；`33-zhulu-rebuild:Scripts/Interop/LlmEmperorService.cs:68-96`；蓝图 §4.3/§5.2.2。

9. **安全与诊断**：内容/格式双 system 消息隔离（玩家/Mod 文本永不携带格式契约，单测断言）；所有 ID 来自候选集并做 `⊆` 校验；Key 只存环境/钥匙串、不写存档或日志；`raw + warnings + source`、差分式 warnings（越界/取整/继承/新增键/删除键）、四态状态与 `LastRejectReason`、审计 JSONL；UI 标注“AI 生成文本”。依据：`30-worldbox-llm:server.js:326-348`、`test/server.test.js:370-378`、`public/index.html:643-681`；`28-cultivation-world-sim:src/systems/single_choice/models.py:12-59`。

10. **适用边界**：默认单机；多人时由排序者/房主统一调用并广播 `NarrativeRecord`（避免各端词汇不一致与重复计费，`[推断]`）；LLM 仅服务 ≤10¹ 高价值对象（领袖/使节/史官/传奇），节奏 ≤ 每对象每月/每季一次；数百到数万人口一律走规则 + 数据化权重/考虑式事件 + 模板层。可选“小剧场模式”（9–25 角色、步进存档/分叉/回放）作为实验分支，不进入主线默认配置。依据：`27-neighborly:src/neighborly/systems.py:782-835`、`src/neighborly/life_event.py:288-318`；`37-procgen-links:external/20-generative-agents.md:1-27`；`34-worldbox-multiplayer:src/Client/Mirror/GameHooks.cs:680-702`。

## Alternatives considered

**备选 1：`30-worldbox-llm` 路线——LLM 即状态转移函数，直接输出下一状态（受控/开放两层数值字典），仅做 sanitize。**
最强论据：用 1,661 行手写代码（3 个文件）就能跑通一个“不会崩的文字世界”，任何脏输出都可渲染、主题零代码可换（换 persona 即可从写实切奇幻/赛博）、前端有 raw/规范化对照与告警，52 个纯函数单测覆盖解析/规范化/预设/强度（`30-worldbox-llm:server.js:12-26,202-272,370-412`、`test/server.test.js:370-378`）；若产品只是“无规则、无存档、单机一次性”的文字推演玩具，这是成本最低且体验完整的解。否定理由：没有规则裁决、没有时间感（不传 tick/日期）、没有历史/记忆、没有存档与回放、开放 schema 键漂移与全量替换失忆、无超时/`max_tokens`/鉴权限流且公共部署共享 Key（`server.js:286-300,326-348`；REPORT §12）；这与《新世界盒》“可长期运行、可追溯、可回放、可 Mod” 的核心定位直接冲突。故仅吸收其“纵深 sanitize + `{state, raw, warnings}` + 双 system 隔离 + 差分反馈”的容错/诊断形式，不采用其状态转移路线。

**备选 2：`28-cultivation-world-sim` 路线——每个角色每月都是 LLM Agent，从动态合法动作/参数候选中选，规则裁决。**
最强论据：最贴合“每个生物/人都有自己的理由”——角色有 `thinking/emotion/short_term_objective`，由模型在真实世界的封闭候选集中选择；规则（战斗/修炼/关系/宗门/经济/生死）全部确定性，且整局有 `test_mode` 确定性 fallback；29 相位 + 单步快照 + finalize 集中入库的管线干净（`28-cultivation-world-sim:src/classes/ai.py:50-120`、`src/sim/simulator_engine/phase_registry.py:135-165`、`src/utils/llm/test_mode_fallbacks.py:41-77`）。否定理由：成本随人口线性增长（REPORT §12.8：默认 9 NPC/3 宗门才成立），数百居民不可承受；存在持久化/孤儿任务/全局表原地改写/参数显示名/候选截断/绕过网关等实锤工程债；每个体每月一次的频率对 WorldBox-like 的数千人口不现实。故只采纳其“闭集动态候选 + 二次校验 + 事实/故事分离 + 观察者投影 + 统一网关/test_mode”的模式，用于宏观低频策略提案与上下文构造；默认不把 LLM 作为个体行为主循环。

**备选 3：`29-phos` 路线——LLM 直接输出结构化增量（含关系/稳定度/经济/延迟后果），解析层和引擎层各 clamp 一次，外交双调用。**
最强论据：实现轻（后端约 3.6k 行 Python）、单玩家单国视角下体验完整：行动裁定一次拿全叙述与数值、外交“流式表演 + 独立裁判”闭环、`PendingConsequence` + `nation_brief/dynamic_brief` 以极低成本获得长线历史感（`29-phos:backend/app/services/ai_service.py:48-64,622-701,847-890,924-960`、`game_engine.py:296-318,743-773`）。否定理由：双层 clamp 只守边界不守守恒与因果；无目标国存在性校验；`at_war_with` 无写入入口使战争不可达；枚举漂移导致条约奖励恒 0；解析失败静默归零、动态摘要 `except: pass`；数据质量 714 条不对称关系/38 悬空/13 国缺 brief；无测试/无锁/无超时/无 schemaVersion。故只采纳“增量契约 + 双层钳制 + 表演/裁判分离 + 延迟后果 + 两级 brief”的局部模式，并在裁判世界状态、枚举单源、目标存在性、显式告警、测试上补齐；不让 LLM 直接裁定战争/领土/实体生死。

**备选 4（默认保留）：完全不用 LLM——规则 + 数据化考虑式人生事件 + 模板文本（`27-neighborly`、`16-veloren`、`03-worlds`）。**
最强论据：零成本、完全确定性、可回放、无幻觉；`27` 用“带否决算术平均 + 阈值 0.5 + 加权抽签”每月每角色至多一事即可生成数代人事件史，`16` 用离屏规则 + 报告/情绪演化世界，无需任何模型；对于“每个生物都有自己的理由”，规则事实 + 数据化权重/考虑项已经能给出可解释原因（`27-neighborly:src/neighborly/life_event.py:288-318`、`systems.py:782-835`）。否定理由：长尾叙事（墓志铭、编年史笔法、外交辞令、传说命名）缺乏变化与“人味”，且玩家自由文本外交需要语言理解；这些恰是 LLM 的低频高价值区间。故把它作为默认基线与所有 LLM 任务的模板 fallback，而不是否掉可选增强。

## Consequences

**收益**
- 确定性、可回放、可测试不受影响：LLM 被隔离在规则哈希之外，`world_hash` 只由 seed + 规则/内容哈希 + 命令日志 + 外部输入日志决定；叙事日志虽不进 `world_hash` 但进存档，读档不重算，避免 `33` 所警示的“历史评语翻变”。
- 成本可控且有硬上限：默认关闭、零 LLM 模板层、六层阀门、每世界日 400 次/300k tokens 熔断；无 Key/断网/限流时世界仍完整可玩（模板/`test_mode`）。
- 防幻觉与防污染：候选集 `⊆`、双层钳制、`cited_fact_ids ⊆`、事实/故事隔离、观察者投影，叙事无法进入规则结算或事实记忆；`last_rejected` 回灌减少“发呆”。
- 诊断与运维可达：raw↔sanitized 差分 warnings、`source/fallback_reason`、四态状态、审计 JSONL、录制回放让 bug 可复现；CI 可用 `ReplayPolicy::Strict` 断言无网络。
- 为蓝图 24 章提供可直接落笔的接口：`TaskSpec`、`ProposalEnvelope`、`Adjudication`、`Fact`、`NarrativeRecord`、`ExternalInput`、存档段 21/22、D9 不变量，与 12 章命令/重放、02 章线程模型、14 章测试矩阵无缝衔接。

**代价与已知上限**
- 需要维护任务注册表、schema、候选构造、模板库与契约测试，工作量集中在 M2–M7；规则动作/政策要提供“合法动作 + 参数候选”接口（28 模式）才能启用策略提案。
- 30 式“主题零代码可换”的灵活性被牺牲：受控 schema 下新增可被规则消费的字段需要改代码与迁移；扩展层风味指标需要别名表/键数上限/变化率上限。
- LLM 对象规模上限约 10¹（默认仅领袖/使节/史官），且叙事质量依赖模型；本地小模型在长上下文/严格 JSON 下的稳定率未测。
- 成本与延迟仍随调用频率线性增长；录制文件与叙事日志增加存档体积（可压缩/外置，`[待验证]`）；每次模型升级需重跑回放与评测集。
- 多人下“排序者统一调用并广播”需要协议与配额字段，且未在 34 的镜像层验证；外部 AI 玩家的权限/回合/消息总线只在 32 的 MCP 桥验证过，移植到游戏内需自研。
- 已知未修复候选：`28` 同月事件 finalize 才入库的因果延迟在自研中改为 `FactSlice` 提供，但叙事输出仍下一逻辑刻生效；`29` 的“裁判不看世界状态”需在裁判输入中显式传入并测试。

**触发重访的信号**
- 若 `wb_headless` 基准显示启用 LLM 后单日调用/成本超过预算 50%，或外交 P95 延迟影响体验 → 降低概率表/改为批处理/本地小模型/减少外交双调用为单调用（仅纯对话）。
- 若玩家/Mod 强烈要求“每个小人可对话/有个性” → 启动可选“小剧场模式”（9–25 角色，步进存档/分叉/回放），但不改主线个体规则。
- 若本地模型在严格 JSON/中文古风下的合法率 <99% → 增加模板兜底比例、强化解析修复、或把该任务降级为非结构化文本 + 后置抽取。
- 若开放扩展字段导致 prompt 膨胀/键漂移 → 收紧核心层、扩展层每类键上限与别名表，必要时关闭扩展层。
- 若出现 LLM 叙事进入规则结算/`world_hash` 的证据 → 视为红线回归，立即阻断并补类型系统与 CI 断言。
- 若多人上线且房主调用成本争议显著 → 评估“各端本地模板 + 仅房主生成共享叙事记录/按端本地化重渲染”的折中（`[推断]`）。
