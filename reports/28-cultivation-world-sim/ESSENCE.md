# 28-cultivation-world-sim 精华提炼卡（ESSENCE）

> 每条格式：机制（带源码锚点）→ 为什么有效/设计洞察 → 可迁移模式（数据结构/接口/伪代码）→ 适用边界与代价 → 对自研 WorldBox-like 的落点。
> 共 12 条，均来自 `repos/28-cultivation-world-sim`（commit `471fe745`）实读源码；推断已标 [推断]。

---

### 精华 1：LLM 只提案、规则做裁决的“结构化单次决策”

**机制**：每个空闲且无计划的角色每轮只发一次 LLM 请求，prompt 由 `ai.txt` 模板 + `world_info/world_lore/general_action_infos/avatar_info/avatar_ai_context` 组成，要求返回 `{avatar_name: {avatar_thinking, current_emotion, short_term_objective, action_name_params_pairs}}`；动作必须是当前动作清单中的类名，参数由 `build_param_options()` 按角色状态动态给出合法候选（上限 20），并在提交时再次执行 `can_start` 校验（`src/classes/ai.py:50-120`、`src/classes/actions.py:22-58`、`src/classes/action/param_options.py:12-40,220-247`、`src/classes/core/avatar/action_mixin.py:74-124`、`static/locales/zh-CN/templates/ai.txt:1-41`）。

**设计洞察**：把“策略选择”交给 LLM，把“合法性/参数空间/数值结算”留给代码。`can_possibly_start()` 在拼 prompt 前就剔除不可能动作（如未到瓶颈的 Breakthrough），既缩短 prompt 又减少幻觉；`param_options` 让模型只能从真实存在的角色/区域/物品里选，避免编造 ID；`commit_next_plan` 对非法计划静默丢弃并继续下一个，保证世界一定不会因 LLM 输出而崩溃。

**可迁移模式**：
```python
class ActionMeta:
    name: str; params: dict[str, type]; option_sources: dict[str, OptionSource]
async def decide(avatar) -> list[ActionPlan]:
    actions = [a for a in registry.actual() if a(avatar).can_possibly_start()]
    prompt = render("ai.txt", world=known_world(avatar), actions=describe(actions, avatar), self=avatar.ai_context())
    data = parse_json5(await llm(prompt))[avatar.name]
    return [ActionPlan(n, p or {}) for n, p in data["action_name_params_pairs"]]
def commit(avatar):
    while avatar.plans and avatar.action is None:
        plan = avatar.plans.pop(0)
        if can_start(plan): avatar.start(plan)
```

**适用边界与代价**：没有工具调用/多轮反思，模型看不到“上次动作被拒”的原因；动作被子类型（三角色对话等）需要更多上下文时要扩 prompt。代价是 prompt 随动作数与角色数增长，且一次决策无法表达条件分支（只能排固定动作链）。

**对自研 WorldBox-like 的落点**：把“单位 AI”做成“每 N 回合一次 LLM 提案 + 规则校验”，其间的行为由规则状态机（寻路、攻击动画、作息）驱动；动作/建筑/法术全部注册为带 `params + option_sources` 的声明式条目，LLM 只填参数。

---

### 精华 2：29 相位月度管线 + 单步快照上下文 + 可中断执行

**机制**：`Simulator.step()` 委托 `SimulationPhaseRunner(SIMULATION_PHASES).run()`，29 个相位按索引顺序执行，自动 `await` 异步相位；每步创建 `SimulationStepContext` 抓取一次 `living_avatars` 快照、事件列表与已处理事件集合；每个相位后检查 `runtime.is_reset_requested()`，为真则抛 `SimulationStepAborted` 提前结束；最后 `finalize_step` 去重事件、补观察者、入库、`month_stamp += 1`（`src/sim/simulator_engine/simulator.py:22-48`、`phase_registry.py:135-165`、`phase_runner.py:29-43`、`context.py:11-40`、`finalizer.py:16-56`）。

**设计洞察**：LLM 调用延迟长且结果不可预测，若把世界写成“边算边改”的事件驱动，很容易并发竞态或半途状态。相位化把“并发点”限制在相位内部（`asyncio.gather`），相位之间天然串行且顺序可推理；每月推进一次“感知→目标→决策→执行→结算→事件”闭环，重计算的 LLM 相位全部异步化（`actions.py:28`、`lifecycle.py:93`、`world.py:103-132`）。`finalize_step` 统一入库确保事件只有一个写入点。

**可迁移模式**：
```python
class StepContext: world; living_avatars; events=[]; processed_ids=set(); month_stamp
async def run_step(sim):
    ctx = StepContext.create(sim.world)
    for phase in PHASES:              # ordered, stable indices
        res = phase.handler(sim, ctx)
        if inspect.isawaitable(res): res = await res
        ctx.add_events(res)
        if sim.reset_requested: raise Abort      # safe preemption
    return finalize(ctx)              # dedupe -> persist -> advance clock
```

**适用边界与代价**：相位表是全局有序数组，新相位要手插索引（`AGENTS.md` simulator-logic）；每月事件在 finalize 才入库，同月后续相位读不到当月事件；没有事件队列/延迟任务。

**对自研 WorldBox-like 的落点**：把 tick 拆成“固定顺序的 phase 表”（生成/人口/经济/外交/战斗/AI 决策/行动推进/死亡/统计），把重活放相位内并行；单步内统一快照 `living_entities` 与事件收集器，统一在 finalize 落库与广播。

---

### 精华 3：事实事件与 LLM 故事分离的“双层事件记忆”

**机制**：所有状态变化产生 `Event(month_stamp, content, related_avatars, related_sects, is_major, is_story, event_type, render_key, render_params, subject_snapshots)`；`is_major=True` 进长期记忆、`is_story=True` 只作正文展示；小故事由唯一入口 `StoryEventService.maybe_create_story(kind, ...)` 按 `config.yml:110-122` 的概率触发（gathering 固定 1.0），模板为 `story_single/dual/gathering.txt`（`src/classes/event.py:14-59`、`src/classes/story_event_service.py:16-152`、`src/classes/story_teller.py:81-160`、`docs/specs/story-event-system.md`）。

**设计洞察**：LLM 写的“文学正文”与“事实记录”混在一起会污染记忆索引、放大幻觉与重复。把两者拆成两层：事实事件永远由规则生成且稳定；故事是事后附加、按概率出现、不可被再次当事实引用（`is_story` 不进长期记忆索引）。这同时是成本阀门——每类事件 0.08–1.0 的可调触发率。

**可迁移模式**：
```python
def settle_combat(a, b):
    winner, loser, dmg_l, dmg_w = decide_battle(a, b)     # deterministic
    ev = Event(now, f"{winner.name} defeated {loser.name}", related=[a.id,b.id], is_major=True, event_type="battle_kill")
    events = [ev]
    if StoryEventService.should_trigger(StoryEventKind.COMBAT):
        events.append(Event(now, await StoryTeller.tell_story(ev.content, ...), related=[a.id,b.id], is_story=True))
    return events
```

**适用边界与代价**：故事生成失败需上层捕获（`StoryTeller.tell_story` 注释称已移除 try/except 以 Fail Fast，`story_teller.py:108`）；记忆只按条数截断，无摘要/向量检索。

**对自研 WorldBox-like 的落点**：世界日志分为 `fact` 与 `narrative` 两类行；单位 AI 的“记忆输入”只喂 fact（含大事/小事）；给玩家的编年史可把 narrative 叠加；所有 LLM 叙事按事件类型设概率预算。

---

### 精华 4：SQLite 事件表 + 观察者传播（不同角色看到不同版本的事）

**机制**：`EventStorage` 在单 SQLite 文件中建 `events`、`event_avatars`、`event_sects`、`event_observations(observer_avatar_id, subject_avatar_id, propagation_kind, relation_type)`；`add_event` 用 `INSERT OR IGNORE` 幂等，并为每个 `related_avatars` 自动补 `self_direct` 观察行；重大事件由 `finalize_step` 调 `append_close_relation_major_observations` 只给亲密关系人（父母/子女/道侣 权重 90、义兄弟/师徒 70）追加观察；读取时 `get_major_events_by_avatar(..., audience=OBSERVED)` 按观察者过滤并用 `render_observed_event()` 改写为“你得知 X 被 Y 所杀”的视角；查询用 `(month_stamp, rowid)` 复合游标分页（`src/classes/event_storage.py:91-150,178-263,406-430`、`src/classes/close_relation_event_service.py:15-105`、`src/classes/event_renderer.py:10-42`、`src/sim/managers/event_manager.py:106-213`）。

**设计洞察**：这是“小而完整”的社会记忆实现：不需要给每个 Agent 维护独立数组，全局一张事件表 + 索引表即可；只要按“事件类型→传播规则”生成 observation，就能得到 1 跳的亲属/师徒/仇敌信息差；击杀还会对亲友产生 -70/-90 的仇恨（`close_relation_event_service.py:92-103`），“知道”与“态度”联动。

**可迁移模式**：
```sql
CREATE TABLE events(id TEXT PRIMARY KEY, month_stamp INT, content TEXT, is_major BOOL, is_story BOOL, ...);
CREATE TABLE event_observers(event_id TEXT, observer_id TEXT, subject_id TEXT, kind TEXT, UNIQUE(event_id, observer_id, kind));
-- 写：insert event + observers(self_direct + close_relation rules)
-- 读：SELECT ... JOIN event_observers WHERE observer_id=? AND is_major=1 ORDER BY month_stamp DESC LIMIT 10
```
```python
def propagate_major(event, subject):
    for link in close_links(subject):          # parent/child/lover 90, sworn/master 70
        if link.observer.id not in event.related_avatars:
            event.observations.append(Observation(observer=link.observer.id, subject=subject.id,
                                                  kind="close_relation_major", relation=link.relation))
```

**适用边界与代价**：只传播 1 跳、不递归；没有“目击范围”传播（同一区域的其他角色不会看到，除了通过 `related_avatars`）；事件量增长后依赖清理接口 `cleanup()` 与索引导出。SQLite 单连接 + `RLock` 限制了多进程写入。

**对自研 WorldBox-like 的落点**：世界事件流做成 append-only 表 + 传播规则表；居民“知道什么”= 自己参与 + 关系传播 + 视野/同地传播；NPC 的 LLM 上下文按“观察者视角”投影，避免全知全能的穿帮。

---

### 精华 5：动作注册表 + 声明式元数据 + 动态参数候选

**机制**：可执行动作继承 `ActualActionMixin`（`can_start/start/step/finish`）或 `InstantAction/TimedAction/MutualAction`，用 `@register_action(actual=True)` 注册进 `ActionRegistry`；类级声明 `ACTION_NAME_ID/DESC_ID/REQUIREMENTS_ID/EMOJI/PARAMS/PARAM_OPTION_SOURCES/ACTION_CD_MONTHS/IS_MAJOR`；`get_action_infos(avatar)` 生成动作清单时过滤 `can_possibly_start()` 并把 `PARAMS` 与按当前状态算出的 `param_options` 一起序列化给 LLM（`src/classes/action/action.py:47-283`、`action/registry.py:5-57`、`src/classes/actions.py:22-58`、`param_options.py:12-110,220-247`）。当前 48 个动作文件 + 14 个互动动作。

**设计洞察**：动作即“带类型的 API  schema”。新增玩法=新增一个类 + 一行注册 + 文案 key，不必改 ai.py/主循环；LLM 始终看到与当前角色状态一致的动作子集与合法参数；`IS_MAJOR`/`ALLOW_GATHERING`/`ALLOW_WORLD_EVENTS` 让动作自己声明“能否被事件打断/是否进长期记忆”。

**可迁移模式**：
```python
@register_action(actual=True)
class Breakthrough(TimedAction):
    ACTION_NAME_ID = "breakthrough_action_name"; REQUIREMENTS_ID = "breakthrough_requirements"
    PARAMS = {}; IS_MAJOR = True; ACTION_CD_MONTHS = 3; duration_months = 1
    def can_possibly_start(self): return self.avatar.cultivation.can_break_through()
    def can_start(self): return self.avatar.cultivation.can_break_through(), ""
    def start(self) -> Event: ...
    def _execute(self): ...          # monthly step
    def step(self, **p) -> ActionResult: ...  # RUNNING / COMPLETED
    async def finish(self) -> list[Event]: ... # story, aftermath
```

**适用边界与代价**：动作越多，维护 `*_ID` 文案、`param_options` 与测试的成本越高；参数以“显示名”而非稳定 ID 传递（`_avatar_options` 的 `value` 是角色名，另附 `id` 字段），存在重名/截断风险（`param_options.py:220-247`）；`ActionPlan.priority/expiry_month/max_retries` 未真正参与调度（`action_runtime.py:43-77`、`action_mixin.py:80-81`）。

**对自研 WorldBox-like 的落点**：把“单位可做的行为”（采集、建造、战斗、社交、修炼）全部做成 `ActionSpec` 注册表，属性驱动其是否可见/可用；参数用稳定 ID + 名称显示；将 LLM 输出限制在“动作名 + 参数 ID”。

---

### 精华 6：统一有限决策框架 `single_choice`（含玩家接管）

**机制**：任何“从有限选项里选一个”的场景构造 `SingleChoiceRequest(task_name, avatar, situation, options[key,title,description], fallback_policy, context)`；`decide_single_choice()` 调 LLM 返回 `choice` 并用 `normalize_choice_key()` 校验，非法/异常返回 `ChoiceSource.FALLBACK` + 按 `FallbackPolicy` 兜底；`_maybe_wait_for_roleplay_choice()` 检查目标角色是否被玩家接管，是则创建 `asyncio.Future` 挂起等待 API 提交（`src/systems/single_choice/engine.py:14-147`、`models.py`、`parser.py`）。使用方：互动动作对方响应（`mutual_action.py:166-222`）、宗门招募（`sect_decider.py:317-336`）、机缘换装（`opportunity/outcomes.py:71-97`）、世界秘密公开（`world_secret.py:355-430`）。

**设计洞察**：把“谁来决策”（LLM/规则/玩家）从业务场景里抽出来，业务只声明选项与结果映射；fallback 策略显式化（如 `FIRST_OPTION`），LLM 失败不会阻塞世界；同一套挂起机制支撑角色扮演的“决策边界暂停”，不需要为每个场景散落 `if roleplay`。

**可迁移模式**：
```python
async def resolve_single_choice(scenario):
    req = scenario.build_request()
    decision = await wait_player_if_controlled(req) or await ask_llm_with_fallback(req)
    return await scenario.apply_decision(decision)
# fallback_policy: FIRST_OPTION / LAST_OPTION / DEFAULT_KEY ...
```

**适用边界与代价**：只支持单步选择，不支持多步树状分支剧情（`docs/specs/single-choice-unified-framework.md:75`）；玩家接管时世界需暂停，多个并发 choice 会冲突（`ensure_no_pending_request` 409，`roleplay_state_machine.py:12-14`）。旧尴尬：`_call_llm_response` 旧路径仍在（`mutual_action.py:161-164`），仅在没有 `RESPONSE_ACTIONS` 时用。

**对自研 WorldBox-like 的落点**：事件弹窗、外交通牒、任务奖励、国王决策全部走 `ChoiceRequest` 服务；LLM 不可用时自动回退默认；玩家可随时接管某个角色的某个选择。

---

### 精华 7：规则确定的战斗、修炼与关系数值（LLM 不碰数字）

**机制**：战斗用文明6式公式：胜率 `sigmoid(0.15 × 战力差)` 夹在 [0.01,0.99]；伤害 `randint(24,36) × sqrt(hp_scale_w × hp_scale_l) × ratio`，`ratio = 1.1·e^{0.04|diff|}` 且 ≥1.05，败者受伤严格大于胜者；战力 = 境界基础 10/20/30/40 + 小阶段 0/2.5/5 + 效果 + 阵法 + 属性克制 3（`src/systems/battle.py:20-184`）。修炼 4 境界×30 级，经验 `100 + 50(level-1) + 1000·realm_index`，瓶颈 30/60/90/120（`src/systems/cultivation.py:143-300`）。关系：`friendliness` -100..100 + 阈值（-60/-25/25/60）+ 10 迟滞 + 12 月冷却 + 年度回归 2/1；LLM 只允许给 `[-6,6]` 的 delta；固定动作另有配置表（`config.yml:147-216`、`relation_delta_service.py:49-81`、`relations.py:69-141`）。

**设计洞察**：LLM 在数值上极不稳定，作者用两层防线：① 结算公式完全规则化、可复现；② 当必须让 LLM 影响数值（关系微调）时给出明确上下界与固定增量表。战斗公式“成对对称”保证结果方向与伤害一致，避免“赢了却掉更多血”的观感 bug（注释明言，`battle.py:136-143`）。

**可迁移模式**：
```python
p = 1 / (1 + exp(-beta * (strength(a) - strength(b))))   # clamp [0.01, 0.99]
winner, loser = (a, b) if rng.random() < p else (b, a)
ratio = max(1.05, 1.1 * exp(0.04 * abs(diff)))
loser_dmg = base * mid_scale * ratio * (1 - reduction)
winner_dmg = base * mid_scale / ratio * (1 - reduction)
```

**适用边界与代价**：战斗是“一击摘要式”，没有逐回合走位/技能；数值维度少（4 境界），扩展境界需改多处映射（`_REALM_BASE_STRENGTH`、`REALM_TO_MOVE_STEP`、`HP_MAX_BY_REALM`）；随机未固定种子。

**对自研 WorldBox-like 的落点**：把“谁赢”的判定与“怎么打”的演出分开——判定用可解释的确定性公式，演出交给事件/LLM 描述；LLM 修改任何数值必须经过 clamp 与白名单表。

---

### 精华 8：默认规则、LLM 增量调味的“宗门意志”与“世界随机事件”

**机制**：`SectDecider` 每 3 年 1 月为每个宗门构造结构化 `SectDecisionContext`（身份/实力/领土/经济/门规/外交目标/战争/可招募/成员候选/关系/历史摘要），让 LLM 返回计划（宣战/求和/招募/逐出/奖励功法/支援灵石），解析时用上下文中的合法 ID 集合过滤；LLM 不可用或异常时 `plan=None`，各处理函数按默认规则执行（自动支援最穷成员、按门规逐出、随机奖励功法等）；`SectThinker` 每 5 年生成 30–100 字宗门“思考”仅展示（`src/classes/sect_decider.py:65-141,197-245,266-370`、`src/classes/sect_thinker.py:23-100`、`annual.py:74-185`）。`sect_random_event` 用 CSV 决定类型/数值/持续月数，LLM 只写“原因片段”（`src/systems/sect_random_event.py:22-150`）。

**设计洞察**：这是“宏观 AI”的轻量做法——LLM 只做几项有限行政选择，且必须从候选白名单里选，数值增减仍由配置与代码决定；思考文本被限定长度、失败可回退，防止输出爆长或空转。频率设为 3/5 年而非每月，控制成本。

**可迁移模式**：
```python
plan = await llm_plan(sect, serialize(context))           # may fail -> None
valid_sects = {t["other_sect_id"] for t in context.diplomacy_targets}
declare = [int(x) for x in plan.get("declare_war_target_ids", []) if int(x) in valid_sects]
apply_diplomacy(declare or default_rule(sect))            # fallback when None
```

**适用边界与代价**：白名单只保证 ID 合法，不保证策略明智；`_process_recruitment` 仍逐人 `await` 招募 LLM 响应，宗门大时耗时线性增长；跨年状态靠 `last_decision_summary/periodic_thinking` 字符串传递，无结构化记忆。

**对自研 WorldBox-like 的落点**：国家/王国/公会级 AI 用“低频 LLM 规划 + 白名单解析 + 规则默认执行”三段式；把外交/内政的首要指标喂给 LLM，具体数值与合法性由代码裁剪。

---

### 精华 9：开局“世界观 → 数据包”的分块重写 + 严格校验 + 逐块回退

**机制**：玩家输入 `RunConfig.world_lore` 后，`WorldLoreManager.apply_world_lore()` 调 `WorldLoreRewriteRunner`：先生成短 `style_guide`（失败用关键词 fallback）→ 按当前 `world.map.regions`（排除宗门区）、宗门组、功法/兵器/辅助分块成 `RewriteJob`（chunk 10/6/10/10/10）→ 按并发窗口 `max(8, 2×max_concurrent_requests)` 分批 `asyncio.gather`，总预算 240s、单 job 60s、重试预算 20s、解析重试 1 次 → 每个 job 结果 `validate_job_result()` 强校验（列表数量必须等于输入、ID 必须精确匹配且不重复、名称≤40、描述≤260、不得含“玩家/系统/游戏/机制/攻击力/防御力/加成/+/%”等机制词）→ 失败回退 `fallback_job`（保留原名或模板化）→ `apply_world_lore_rewrite()` 原地改全局对象并同步 `by_name` 索引，同时写入 `world_lore_snapshot` 供存档还原（`src/systems/world_lore_rewrite/planner.py:27-46,94-140`、`runner.py:31-148`、`validation.py:13-23,73-115`、`apply.py:15-60`、`src/classes/world_lore.py:21-45`、`docs/specs/world-lore-rewrite-pipeline.md:33-70`）。

**设计洞察**：把“自由文本设定”转成“主题化数据包”时，最怕 LLM 少写/多写/写进机制词/超长。这里用“数量与 ID 完整性强校验 + 禁用词表 + 硬长度上限 + 超时预算 + 逐块 fallback”把 LLM 的不确定性隔离在展示文本层，绝不碰玩法数值（spec 非目标明确列出 7 条不做）。

**可迁移模式**：
```python
jobs = chunk(entities, size=10)
for batch in windows(jobs, size=max(8, 2*concurrency)):
    if time.monotonic() >= deadline: break
    results = await gather(*[run_job(j, deadline) for j in batch], return_exceptions=False)
for j in jobs - completed: merge(fallback_job(j))      # always complete
# validate: len(items)==len(expected); ids exact; name<=40; desc<=260; banned tokens
```

**适用边界与代价**：`apply.py` 原地改写模块级全局 `sects_by_id/techniques_by_id/...`，多局并存在同一进程会互相污染（依赖单进程单局 + snapshot 还原）；取消旧方案的原因正是“大而全 prompt 失败粒度粗、超时过长”（spec 记录了旧实现 7 个问题）；`RelationDeltaService/RelationResolver` 的模板路径在 import 时绑定，切语言不生效（报告 §12）。

**对自研 WorldBox-like 的落点**：若做“自定义世界主题”，用“分块 + 列表长度/ID 校验 + 禁用机制词 + 超时 fallback”，并把改写结果作为本局数据副本而非改全局表；快照随存档保存以还原。

---

### 精华 10：零 LLM 成本的“背景板 NPC”与低频 LLM 事件预算

**机制**：`background_npc_event.csv` 预写凡人市井事件（画像 `profile_key`、触发类型 `region_tick/avatar_witness/action_echo`、区域类型、标签、权重、CD、月上限、i18n 文本 key），`BackgroundNpcService` 按 `region_tick_prob=0.25`、`avatar_witness_prob=0.03`、`action_echo_prob=0.15` 触发并遵守 `max_*_per_month` 上限，只产出 `Event` 不修改任何世界状态（`src/systems/background_npc/service.py:30-180`、`static/game_configs/background_npc_event.csv`、`config.yml:94-101`、`docs/specs/background-npc-system.md:103-111`）。同时全项目把 LLM 事件按概率分层：小事件 0.01、奇遇/霉运/命格 0.005、机缘 0.01、宗门随机事件 0.03、自创内容 0.001、故事按类型 0.08–1.0（`config.yml:59-138`）。

**设计洞察**：LLM 世界的“烟火气”和“成本”天然冲突。作者把路人场景做成**无状态、一次性、预写、零 token**的事件层，让玩家在主角周围感到世界在运转；主角（Avatar）才享受 LLM。背景板 NPC 明确不做二次出场/关系/记忆（spec 非目标），避免半吊子 NPC 挤压主线。

**可迁移模式**：
```python
if rng.random() < cfg.region_tick_prob:
    evs += pick_events(region_types=region.tags, trigger="region_tick", max=cfg.max_region_tick_per_month)
# templates pre-written + i18n keys; never mutates world; respects cooldown & monthly caps
```

**适用边界与代价**：无状态意味着不能追踪同一路人的重复出现，玩家无法与背景 NPC 交互；模板重复感需要靠 CSV 文本量与 i18n 维护来缓解；需要防止与主角动作撞车（如 `action_echo` 必须匹配 `action_keys`）。

**对自研 WorldBox-like 的落点**：把“市民闲聊、商贩叫卖、巡逻队”等做成模板事件层，用区域类型与标签驱动、月上限约束；将 LLM 预算按事件类型分层，只在“主角/重要角色/大事件”上花钱。

---

### 精华 11：规则模拟测试模式 + 统一 LLM 网关（可测性与成本治理）

**机制**：`call_llm_with_task_name(task_name, template, infos)` 是唯一任务入口：`is_test_mode_enabled()` 为真时直接返回 `resolve_test_mode_task(task_name, infos)`（按任务给出确定性、可解析的 fallback；`world_lore_*`/自定义内容/对话显式抛 `TestModeLLMUnavailable`，未知任务抛 `TestModeUnsupportedLLMTask`，绝不触网）；否则按 `get_task_mode(task)` 选 NORMAL/FAST 配置，`call_llm_json` 负责 `json5` 解析与 `ai.max_parse_retries=3` 重试，`call_llm` 用全局信号量控制并发、用 `asyncio.to_thread` 包裹同步 `urllib` 请求（`src/utils/llm/client.py:281-496`、`test_mode_fallbacks.py:35-77`、`runtime_mode.py:12-28`、`src/config/settings_schema.py:42-58`）。`test_mode` 是 `RunConfig` 单局字段，随存档保存；`runtime_mode` 用 `ContextVar` 作用域而非全局开关（`config.yml`、`tests/test_llm_test_mode.py:12-41`、`docs/specs/rule-based-test-mode.md:8-70`）。

**设计洞察**：把“所有 LLM 调用”收敛到一个入口之后，成本（任务分档、信号量）、可靠性（重试、异常分类、配额提示）、可测性（测试模式 fallback）都能在一个点治理；测试模式不是 mock 库，而是**单局运行语义**，初始化到 tick 全流程可跑、可回放、不花钱；未知任务失败封闭防止新任务偷偷联网。

**可迁移模式**：
```python
async def call_task(task, template, infos, mode=None):
    if test_scope.get(): return TEST_FALLBACKS[task](infos)      # unknown -> raise
    mode = mode or TASK_MODES.get(task, "normal")
    async with semaphore:
        raw = await to_thread(http_post, LLMConfig.from_mode(mode), render(template, infos))
    for attempt in range(max_parse_retries + 1):
        try: return json5_parse(extract_block(raw))
        except ParseError: raw = await call_raw(...)
```

**适用边界与代价**：`urllib` 无流式、无工具调用、超时 120s；`call_llm_with_template` 直调不留 task 名（`gathering/auction.py:102`、`sect_random_event.py:126` 绕过档位）；`config.yml` 存在无调用点任务（`history_influence`、`relation_resolver`）；测试模式 fallback 只覆盖已注册 16 个任务。

**对自研 WorldBox-like 的落点**：第一时间做统一 `LLMClient.call_task(task, ...)`：任务注册表 = 模型档位 + prompt 模板 + 解析器 + 测试 fallback + 最大并发；CI 检查“配置任务 ↔ 调用点”一致；提供 `dry_run/test_mode` 让整局游戏零成本跑通。

---

### 精华 12：角色扮演的“决策边界暂停”与 runtime/存档分离

**机制**：扮演模式只接管单个角色：`RuntimeDecisionBoundaryGateway.before_ai_decision(world)` 在相位 4 开头检查被控角色，若无当前动作且无计划则把 session 置为 `awaiting_decision`、`roleplay_auto_paused=True` 并返回 `WAITING_FOR_PLAYER`，从而暂停后台循环；玩家提交自然语言指令后，`_prepare_roleplay_decision()`（拿锁）组装 prompt（`player_command` 字段）→ 锁外 `await call_llm_with_task_name("action_decision", ...)` → `_commit_roleplay_decision()`（拿锁）解析为动作链并恢复观测；有限选择通过 `Future` 挂起等待玩家选项；对话依附 `Conversation` 动作，原始消息只存 runtime session（上限 24 条），结束时只落 LLM 摘要；`pending_request`/`conversation_session`/串行历史全在 runtime 字典中，读档/重置/重开时清空（`src/sim/runtime_capabilities.py:50-131`、`src/sim/simulator_engine/phases/actions.py:11-27`、`src/server/services/roleplay_service.py:293-413,644-712`、`src/server/services/roleplay_state_machine.py:12-180`、`src/server/runtime/session.py:201-217`、`src/systems/single_choice/engine.py:92-139`）。

**设计洞察**：扮演不是另一套模拟器，而是“在 AI 需要为新动作做决策的那个边界，把决定权交给玩家”；这与“重计算/长 IO 不得持世界锁”的约束配合，用 prepare/commit 两段式避免 LLM 请求阻塞其他命令；对话原文不写事件、只留 summary，避免 prompt 被长聊天记录撑爆，也避免玩家“口嗨”直接污染事实记忆。

**可迁移模式**：
```python
async def submit(self, cmd):
    prepared = await runtime.run_mutation(self._prepare, ...)   # lock: validate, status=submitting
    try: resp = await llm("action_decision", prepared.prompt)    # no lock
    except: await runtime.run_mutation(self._rollback, ...); raise
    return await runtime.run_mutation(self._commit, prepared, resp)  # lock: plans, status=observing
```

**适用边界与代价**：只在三个边界暂停（新指令、有限选择、对话），不能中途打断正在执行的动作链；同时只允许一个 pending request 且只能控制一个角色；`roleplay_conversation_turn/summary` 不在 `llm.default_modes` 中，走默认 NORMAL 档；会话状态易在异常路径丢失（prepare 后进程崩溃则停在 submitting，需要读档/重置恢复）。

**对自研 WorldBox-like 的落点**：给玩家“附身”某角色时复用同一套“决策边界”，而不是自建玩家角色系统；所有接管状态放内存 session 不入存档；LLM 交互期间释放世界锁。

---

## 附：本项目的“反精华”（值得警惕，详见 REPORT §12）

- LLM 路径死代码与空壳相位（`RelationResolver` 零调用、`phase_handle_interactions` 空函数、`history_influence` 无调用点）。
- 互动动作 `loop.create_task` 不取消，抢占/读档后留下孤儿任务。
- 全局静态对象被开局重写原地修改，多局并存会污染。
- 参数以“显示名”传递 + 候选截断 20 条，角色多时产生头部偏置。
- 配置/模板静态绑定路径在运行时切语言后失效（`RelationDeltaService.TEMPLATE_PATH`）。
- LLM 变更未回灌失败原因，角色可能连续“发呆”。
