# 28-cultivation-world-sim 附录（APPENDIX）

> 对应主报告：`REPORT.md`；精华卡：`ESSENCE.md`；精读台账：`READING_LOG.md`。
> 所有路径相对 `repos/28-cultivation-world-sim/`；commit `471fe745e7c3d582048d647257c74ae566cd235f`（v4.2.1，2026-08-16）。凡未直接读到的结论均标 [推断]/[归纳]。

---

## A. 核心数据结构字段表

### A.1 World（`src/classes/core/world.py:32-71`）

| 字段 | 类型 | 容器 / 内存布局 | 语义与更新者 |
|---|---|---|---|
| `map` | `Map` | `tiles: dict[(x,y), Tile]`；`regions: dict[int, Region]` 为唯一语义真源，另有 `normal_regions/cultivate_regions/city_regions` 派生索引与 `landmarks/region_overrides/region_formations/region_cors` | 开局由 `load_map.py` 构建；读档由 `map_snapshot` 或 `map_id` 重建 |
| `month_stamp` | `MonthStamp(int)` | 不可变整数子类；`get_year()=//12`、`get_month()=%12+1` | 仅 `finalize_step()` 推进 +1 |
| `avatar_manager` | `AvatarManager` | `avatars: dict[str, Avatar]`（含待清理死者）、`dead_avatars`、`newly_born/newly_dead/removed` 增量队列 | 初始化/出生/死亡/清理；每步 `get_living_avatars()` 快照 |
| `mortal_manager` | `MortalManager` | 凡人（未觉醒者）列表 | 出生、觉醒、清理死者 |
| `deceased_manager` | `DeceasedManager` | 已故档案列表（独立于 AvatarManager） | 死亡记录、`cleanup_expired_records`（年度 1 月） |
| `event_manager` | `EventManager` | 持有 `EventStorage`（SQLite 单连接 + `RLock`）或测试用内存列表 | 唯一写入点 `finalize_step`；查询事件/记忆 |
| `poi_manager` | `POIManager` | 墓碑/宝藏 POI 列表 + 增量队列 | 死亡生成墓碑、宝藏生命周期、`pop_updates()` 推前端 |
| `current_phenomenon` | `Optional[CelestialPhenomenon]` | CSV 静态对象引用 | 天象相位每年 1 月检查 `duration_years` |
| `sect_diplomacy` | `SectDiplomacyState` | 关系修正列表（带 `duration`）、战争列表 | 宗门决策/随机事件写入；`prune_expired_*` |
| `circulation` | `CirculationManager` | 售出物品池（武器/辅助/丹药） | 拍卖会触发计数来源 |
| `gathering_manager` | `GatheringManager` | 由 `GATHERING_REGISTRY` 实例化的聚会对象列表 | 相位 3 `check_and_run_all` |
| `world_lore` / `world_lore_snapshot` | `WorldLore` / `dict` | 文本 + 重写快照（`build_world_lore_snapshot`） | 开局写入；存档携带，读档 `apply_world_lore_snapshot` |
| `world_secret` | `WorldSecretRuntime` | 选中的秘密 + 角色知识（角色侧另存 `avatar.world_secret_knowledge`） | 初始化选定；碎片发现 |
| `start_year` | `int` | 来自 `config.world.start_year=100` | 年份周期判断 |
| `ranking_manager` | `RankingManager` | 天地人榜与武道会信息 | 年度 1 月更新 |
| `playthrough_id` | `str` (uuid4) | 单局标识 | 存档 meta |
| `opportunity_manager` | `OpportunityManager` | `active: dict[avatar_id, OpportunityRecord]` + 冷却 | 机缘相位 |
| `_sect_context` | `SectContext`（惰性） | `active_sect_ids: set[int]` | 过滤本局启用宗门 |

### A.2 Avatar（`src/classes/core/avatar/core.py:63-161`）

| 字段 | 类型 | 容器 / 说明 |
|---|---|---|
| `id` / `name` | `str` | uuid 字符串；`__hash__` 基于 id，可作 dict key |
| `birth_month_stamp` / `age` | `MonthStamp` / `Age` | 年龄每月 `update_age()`，寿元上限随境界变化 |
| `gender` / `race` / `root` | 枚举 / `Race` / `Root` | 灵根决定五行灵气匹配；种族有行为优先级 |
| `cultivation_progress` | `CultivationProgress` | `level`、`exp`、`realm`、`stage` 均由 level 算术推导（`systems/cultivation.py:165-183`） |
| `pos_x`/`pos_y`/`tile` | `int`,`int`,`Tile` | 移动后同步更新 `tile` |
| `known_regions` | `set[int]` | 观察半径内发现的 region id；prompt 世界信息的过滤依据 |
| `owned_regions` | `list[CultivateRegion]` | 不序列化，读档重建 |
| `technique` / `weapon` / `auxiliary` / `spirit_animal` | 引用对象 | 存档存 ID（武器/辅助另存 `special_data`） |
| `hp` / `magic_stone` / `materials` | `HP` / `MagicStone` / `dict[Material,int]` | 材料存档转 `dict[int,int]` |
| `relations` / `archived_relations` / `computed_relations` | `dict[Avatar, RelationState]` / `dict[Avatar, Relation]` | 双向对象引用；死亡归档；二阶关系由 `update_second_degree_relations` 每月/每年重算 |
| `sect` / `sect_rank` / `sect_contribution` / `alignment` | 引用 / 枚举 | 退宗/死亡清空 |
| `personas` | `list[Persona]` | 默认 `avatar.persona_num=3` |
| `goldfinger` / `goldfinger_state` | 引用 / `dict` | 外挂与叙事提示 |
| `long_term_objective` | `LongTermObjective(content, origin, set_year)` | origin ∈ `llm`/`user`；用户目标不再自动覆盖 |
| `short_term_objective` / `thinking` / `emotion` | `str` / `str` / `EmotionType` | 最近一次决策产物 |
| `current_action` / `planned_actions` | `ActionInstance` / `list[ActionPlan]` | 存档保存动作类名+参数+`get_save_data()` 状态 |
| `known_regions`、`world_secret_knowledge`、`fate_revelation`、`nickname`、`backstory`、`official_rank`、`court_reputation` | 混合 | 见字段定义 `core.py:115-151` |
| `elixirs` / `temporary_effects` / `persistent_effects` | list | 每月初 `process_elixir_expiration` 等过期清理后 `recalc_effects()` |
| `metrics_history` | `list[AvatarMetrics]` | 可选追踪，上限 `max_metrics_history=1200`（≈100 年） |
| `children` / `born_region_id` / `relation_start_dates` / `_action_cd_last_months` | 混合 | 生育、籍贯、关系起始、动作冷却 |

### A.3 Event / EventObservation / SQLite（`src/classes/event.py:14-77`、`event_observation.py:9-16`、`event_storage.py:91-150`）

| 字段 | 类型 | 落库/索引 |
|---|---|---|
| `id` | `str` uuid4 | `events.id TEXT PRIMARY KEY` |
| `month_stamp` | `MonthStamp(int)` | `INTEGER NOT NULL` + `idx_events_month_stamp DESC` |
| `content` | `str` | `TEXT NOT NULL` |
| `related_avatars` | `Optional[list[str]]` | 关联表 `event_avatars(event_id,avatar_id)` PK + `idx_event_avatars_avatar_id` |
| `related_sects` | `Optional[list[int]]` | `event_sects(event_id,sect_id)` PK + 索引 |
| `is_major` | `bool` | `BOOLEAN DEFAULT FALSE` + `idx_events_is_major`；进长期记忆 |
| `is_story` | `bool` | `BOOLEAN DEFAULT FALSE`；LLM 故事正文，不进长期记忆索引 |
| `event_type` | `str` | 如 `death`、`battle_kill`、`bond_lovers_formed`、`fate_revelation` |
| `render_key` / `render_params` | `str?` / `dict?` | `render_params` 以 JSON 文本存；前端模板渲染与观察者重写使用 |
| `subject_snapshots` | `dict[str,str]` | JSON 文本；旧库启动时 `ALTER TABLE ADD COLUMN`（`event_storage.py:152-156`） |
| `created_at` | `float` | UTC 字符串 `%Y-%m-%d %H:%M:%S.%f` |
| `observations` | `list[EventObservation]` | 运行时字段；落 `event_observations(id,event_id,observer_avatar_id,subject_avatar_id,propagation_kind,relation_type)`，唯一约束 `(event_id, observer_avatar_id, propagation_kind)` |

`EventObservation` 字段：`id`(uuid)、`event_id`、`observer_avatar_id`、`subject_avatar_id`、`propagation_kind`（`self_direct` / `close_relation_major` / `close_relation_killed` / `close_relation_positive_bond`）、`relation_type`、`created_at`（`src/classes/event_observation.py:9-16`、`event_renderer.py:12-40`）。

### A.4 RelationState 与动作运行时

**RelationState**（`src/classes/relation/relation.py:115-184`）：`blood_relation: Relation|None`、`identity_relations: set[Relation]`、`friendliness: int`（-100..100）、`last_numeric_relation: NumericRelation`、`last_numeric_relation_change_month: int|None`。存档为 `{"blood_relation": value|None, "identity_relations": [values], "friendliness": int, "last_numeric_relation": value, "last_numeric_relation_change_month": int|None}`。

**ActionPlan / ActionResult / ActionInstance**（`src/classes/action_runtime.py:25-88`）：`ActionPlan(action_name: str, params: dict, priority=0, expiry_month=None, max_retries=0, attempted=0)`；`ActionResult(status: ActionStatus, events: list, payload: dict|None, next_action: tuple|None)`；`ActionStatus ∈ {RUNNING, COMPLETED, FAILED, CANCELLED, INTERRUPTED}`；`ActionInstance(action, params, status="running")`。

**Sect**（`src/classes/core/sect.py:45-94`）：`members: dict[str, Avatar]`（init=False）、`magic_stone`、`war_weariness` 0–100、`total_battle_strength`、`influence_radius`、`sect_effects/temporary_sect_effects`、`periodic_thinking`、`last_decision_summary`、`accept_yao`、`rule_id/rule_desc`、`orthodoxy_id`。

---

## B. 关键常量参数表（完整版）

### B.1 时间、调度与规模

| 参数 | 值 | 位置 |
|---|---|---|
| `MonthStamp` 原点 | 0 年 1 月 = 0 | `src/systems/time.py:28-45` |
| `world.start_year` | 100 | `static/config.yml:58` |
| 后台循环间隔 | 1.0 秒 sleep 一次 | `src/server/loop/runner.py:39-41` |
| 初始化轮询 | 0.5 秒 | `src/server/loop/runner.py:25-26` |
| 相位总数 | 29 | `src/sim/simulator_engine/phase_registry.py:135-165` |
| 同月动作补跑上限 | `max_action_rounds_per_turn: 3` | `static/config.yml:104`、`phases/actions.py:81-100` |
| 自动存档条件 | 开启时 `year%10==0 and month==1 and year>start_year` | `src/server/loop_runtime.py:116-122` |
| 默认新局 | `init_npc_num=9`、`sect_num=3`、`npc_awakening_rate_per_month=0.01`、`world_secret_id="none"`、`test_mode=False` | `src/config/settings_schema.py:85-93` |
| 存档事件上限 | `max_events_to_save: 1000` | `static/config.yml:221-222` |
| 长死者清理 | 50 年（`long_dead_cleanup_years`） | `static/config.yml:105`、`annual.py:53-71` |
| 前端角色位置增量上限 | 50 | `src/server/loop_runtime.py:12` |
| 事件上下文条数 | `major_event_context_num=10`、`minor_event_context_num=10`；AI 上下文 4+4 | `static/config.yml:148-150`、`info_presenter.py:524-533`、`prompt_context.py:38-39` |

### B.2 LLM 网关与任务分档

| 任务（`config.yml:8-32`） | 档位 | 调用点 |
|---|---|---|
| `action_decision` | normal | `src/classes/ai.py:76`、`roleplay_service.py:428` |
| `long_term_objective` | normal | `src/classes/long_term_objective.py:98` |
| `nickname` | normal | `src/classes/nickname.py:84` |
| `single_choice` | normal | `src/systems/single_choice/engine.py:53` |
| `relation_resolver` | fast | `src/classes/relation/relation_resolver.py:68`（**无调用方**） |
| `relation_delta` | fast | `src/classes/relation/relation_delta_service.py:78` |
| `story_teller` | fast | `src/classes/story_teller.py:109,154` |
| `interaction_feedback` | fast | `src/classes/mutual_action/mutual_action.py:164`（仅无 RESPONSE_ACTIONS 时） |
| `history_influence` | normal | **无调用点** |
| `backstory` | fast | `src/classes/backstory.py:47` |
| `custom_content_generation` | normal | `custom_content_service.py:345`、`custom_goldfinger_service.py:63` |
| `fate_revelation` | normal | `src/systems/fate_revelation.py:95` |
| `random_minor_event` | fast | `random_minor_event_service.py:120` |
| `sect_random_event` / `sect_random_event_reason` | fast | `sect_random_event.py:102/126`（用 `call_llm_with_template` 未传 task） |
| `sect_decider` / `sect_thinker` | normal / fast | `sect_decider.py:133`、`sect_thinker.py:57` |
| `world_lore_style_guide` | normal | `world_lore_rewrite/runner.py:80` |
| `world_lore_region_rewrite` / `sect_group` / `technique` / `weapon` / `auxiliary` | normal | `world_lore_rewrite/planner.py:118,157,183,198,213` |
| `roleplay_conversation_turn` / `roleplay_conversation_summary`（未配置，走 NORMAL） | — | `roleplay_conversation_service.py:55,114` |
| 未命名（`auction_need`） | 默认 NORMAL | `gathering/auction.py:102` |

| 参数 | 值 | 位置 |
|---|---|---|
| `ai.max_parse_retries` | 3 | `static/config.yml:34-35`、`client.py:443-455` |
| 并发信号量 | `max_concurrent_requests` 默认 10，范围 1–50 | `settings_schema.py:42-50`、`client.py:281-293` |
| urllib 超时 | 120s | `client.py:325,380` |
| Anthropic `max_tokens` | 4096 | `client.py:357` |
| world_lore 预算 | 总 240s，单任务 60s，重试预算 20s，parse 重试 1，transport 重试 0；chunk 10/6/10/10/10 | `config.yml:37-56`、`planner.py:27-46` |
| 描述长度 | region 60–120、sect 80–150、technique 50–110、weapon/aux 45–100（prompt 提示）；硬校验 name≤40、desc≤260 | `config.yml:48-55`、`validation.py:104-107` |
| 测试模式覆盖任务 | 16 个（含世界重写/自定义内容/对话显式不可用） | `test_mode_fallbacks.py:35-77` |

### B.3 世界概率与宏观参数（`static/config.yml`）

| 参数 | 值 |
|---|---|
| 自创内容概率 / 带故事概率 | 0.001 / 0.5（`:59-60`） |
| 奇遇 / 霉运 | 0.005 / 0.005（`:60-61`） |
| 机缘 | 概率 0.01、持续 60 月、消散冷却 12 月、解决冷却 60 月、受伤 HP 比例 0.2–0.8、目标权重区域 70/角色 30、结果权重装备 35/增益 35/空 20/受伤 10（`:63-77`） |
| 命格 | 0.005（`:78`） |
| 小型随机事件 | 0.01（`:79`） |
| 宝物 | 月概率 0.005、最多 3 个、持续 240 月、境界 筑基/金丹/元婴、来源权重 20/20/15/15/15/15、反噬 0.10、HP 比例 0.12（`:80-93`） |
| 背景板 NPC | 区域 0.25（上限 1）、见证 0.03（上限 2）、动作回声 0.15（上限 2）（`:94-101`） |
| 出生率 / 每对子女上限 | 0.005 / 2（`:102-103`） |
| 聚会 | 拍卖触发售出数 5、传道月概率 0.05、顿悟基础 0.02（`:105-109`） |
| 故事概率 | combat 0.4、relationship_major 0.6、cultivation_major 0.40、crafting 0.10、daily_social 0.08、sect_mission 0.4、world_fortune 0.50、world_misfortune 0.35、opportunity 0.50、gathering 1.0（`:110-122`） |
| 宗门 | 收入/格 7、影响半径除数 8、偏置 1、领土权重 距离 100/战力 12/噪声 6、密集边界阈值 8、随机事件 0.03/月、决策周期 3 年、思考周期 5 年、招募 500、支援 300、维护 15/30/60/120（`:124-142`） |
| 种族 | 3 性格、妖族概率 0.1（`:143-146`） |
| 关系 | 范围 -100..100、年回归 2 / 有身份 1、迟滞 10、冷却 12、阈值 -60/-25/25/60、LLM delta [-6,6]、身份下限 道侣 20/义兄弟 20/师徒 10、动作模式 conversation/talk/gift/spar/gathering/random_minor_event = llm、固定增量表（`:147-216`） |
| 绰号 | 大事阈值 3、小事阈值 25（`:217-220`） |
| 玩耍收益概率 | `play.base_benefit_probability: 0.05`（`:232`） |

### B.4 数值系统

| 参数 | 值 | 位置 |
|---|---|---|
| 境界数/级数 | 4 境界 × 30 级 = 120 级；瓶颈 30/60/90/120 | `cultivation.py:143-163,276-300` |
| 升级经验 | `100 + (next_level-1)*50 + realm_index*1000` | `cultivation.py:206-225` |
| 移动步长 | 2/3/4/5 | `cultivation.py:146-151` |
| 观察半径 | 3/5/7/9 | `observe.py:11-17` |
| 吐纳 | 持续 10 月；匹配灵气密度×100，否则 50；时长缩减最多 0.9 | `action/respire.py:26,124-131`、`:36-40` |
| 突破冷却 | 3 月；失败永久折寿 | `action/breakthrough.py:34-37` |
| 战斗 | 基础战力 10/20/30/40；阶段 +0/2.5/5；克制 +3；`K=0.04`、`β=0.15`、胜率 [0.01,0.99]、伤害 24–36、`MIN_RATIO=1.05`、`PAIR_BIAS=1.1`；逃跑基础 0.1；暗杀 0.10±0.05/境界差夹 [0.01,1.0] | `battle.py:20-43,116-128,136-168,187-225` |
| 城市人口 | 月增长率 0.03 logistic | `region.py:235-268` |
| 世界秘密发现 | 区域 0.04、城市 0.05、顿悟 0.003 | `world_secret.py:36-38` |
| 命格校验 | 谶语 ≤48 字，禁用词 17 个 + 标点 `：:（）()` | `fate_revelation.py:19-41,50-57` |
| 宗门决策白名单 | 宣战/求和/招募/逐出/奖励/支援 均来自 `SectDecisionContext` | `sect_decider.py:197-245` |

---

## C. 算法与工作流伪代码

### C.1 单步模拟主流程（29 相位）

```python
# src/sim/simulator_engine/phase_runner.py:29-43 + phase_registry.py:135-165（伪代码，忠实转写）
async def run(self):
    ctx = SimulationStepContext.create(self.world)   # 抓 living_avatars 快照 + 事件列表 + 已处理集合
    try:
        raise_if_reset_requested()
        for phase in self.phases:                     # 29 个固定顺序相位
            result = phase.handler(self.simulator, ctx)
            if inspect.isawaitable(result): result = await result
            if phase.reset_check_after: raise_if_reset_requested()
            if phase.name == "finalize_step": return result or []
        return []
    except SimulationStepAborted:
        return []
# finalize_step: 记录 metrics -> 按 event.id 去重 -> 为 is_major 非故事事件给亲密关系人追加 EventObservation
# -> 逐条 EventManager.add_event -> 日志 -> world.month_stamp += 1
```

### C.2 角色 AI 决策 → 计划提交 → 动作推进（含 LLM prompt 结构）

```python
# 1) 预算与并发：相位 4（src/sim/simulator_engine/phases/actions.py:11-35）
gateway = get_decision_boundary_gateway(world)
if gateway: gateway.before_ai_decision(world)        # 扮演模式：必要时暂停世界
targets = [a for a in living if a.current_action is None and not a.has_plans()
           and a.id != gateway.controlled_id]
results = await llm_ai.decide(world, targets)        # 内部 asyncio.gather 每个角色一次 LLM

# 2) 单个角色的 prompt（src/classes/ai.py:55-77；模板 static/locales/zh-CN/templates/ai.txt）
info = {
  "world_info":  world.get_info(avatar=a, detailed=True),   # 仅 known_regions + 距离/预计月份 + 静态世界观 + 天象
  "world_lore":  world.world_lore.text,
  "general_action_infos": json.dumps({                      # 仅 can_possibly_start() 通过的动作
      A.__name__: {"desc": ..., "require": ..., "params": A.PARAMS,
                   "param_options": build_param_options(A, a), "cd_months": ...} }),
  "avatar_info": a.get_expanded_info(co_region_avatars=observed, detailed=True),  # +近邻8、大事10、小事10
  "avatar_ai_context": {self_profile, sect_context, local_world, recent_memory, decision_hints},
  "player_command": "",                                    # 扮演模式下由 roleplay_service 填入自然语言
}
# 模型输出（JSON5，允许 ```json 代码块）：
# { "<name>": { "avatar_thinking": str, "current_emotion": 10 枚举之一,
#               "short_term_objective": str,
#               "action_name_params_pairs": [[action_name, params_obj], ...] } }

# 3) 解析容错（ai.py:83-118）：兼容 list/dict 动作对；params=null -> {}；无合法动作 -> 跳过该角色
# 4) 入队（action_mixin.py:41-66）：ActionPlan 追加到 planned_actions（不立即触发 start）
# 5) 相位 5 提交（action_mixin.py:74-124）：
while avatar.current_action is None and avatar.planned_actions:
    plan = avatar.planned_actions.pop(0)
    action = make_action(plan.action_name)               # 非法类名 -> warning + 下一个
    if not isinstance(plan.params, dict): continue
    ok, reason = action.can_start(**filter_kwargs(action.can_start, plan.params))
    if not ok: warn(...); continue                       # 拒绝原因只进日志，不回灌 LLM
    ev = action.start(**filter_kwargs(action.start, plan.params))
    avatar.current_action = ActionInstance(action, plan.params)
    avatar._new_action_set_this_step = True
# 6) 相位 6 执行（action_mixin.py:126-184）：result = action.step(params)
#    COMPLETED -> await action.finish(); 非 RUNNING 且有抢占（current_action 变了）则保留新动作
#    同月补跑最多 max_action_rounds_per_turn=3 轮
```

**关键 prompt 结构摘要（全部在 `static/locales/<lang>/templates/`，按内容语言加载）**

| 模板 | 角色 | 输入 | 期望 JSON |
|---|---|---|---|
| `ai.txt` | 角色月度决策 | `world_info/world_lore/general_action_infos/avatar_info/avatar_ai_context/player_command` | `{avatar_name: {avatar_thinking, current_emotion, short_term_objective, action_name_params_pairs}}` |
| `long_term_objective.txt` | 5–10 年目标 | `world_info/world_lore/avatar_info/general_action_infos` | `{thinking, long_term_objective}`（≤15 字，禁止“多久完成”） |
| `backstory.txt` | 身世 | `world_info/world_lore/avatar_info`（妖族附加约束） | `{backstory}` |
| `nickname.txt` | 绰号 | `world_info/world_lore/avatar_info` | `{nickname, thinking, reason}` |
| `single_choice.txt` | 有限选择 | `world_info/avatar_infos/situation/options_json` | `{thinking, choice}`（必须为给定 key） |
| `mutual_action.txt` | 互动动作对方响应 | 双方 info + `action_name/action_info/response_actions` | `{target: {thinking, response}}` |
| `relation_delta.txt` | 关系微调 | 双方性格/关系/事件文本 + `min_delta/max_delta` | `{delta_a_to_b, delta_b_to_a}`（代码 clamp ±6） |
| `story_single/dual/gathering.txt` | 事件扩写为故事 | 世界背景、世界观、角色、`event/res/style/story_prompt` | `{thinking, story}`（200–500 字） |
| `sect_decider.txt` / `sect_thinker.txt` | 宗门行政规划 / 周期思考 | `decision_context_info`（结构化）+ 世界信息 + 世界设定 | 计划 ID 列表 / `{sect_thinking}`（30–100 字） |
| `world_lore_style_guide.txt` / `world_lore_rewrite_entities.txt` | 世界设定分块重写 | 风格指南 + chunk 实体 + 设定文本 + 前次错误（重试时） | 实体 `[{id,name,desc}]`（数量/ID 强校验） |
| `custom_content.txt` / `custom_goldfinger.txt` | 玩家自定义物品草稿 | `allowed_effects` + 参照物品 + `user_prompt` | 物品草稿（效果键白名单校验） |
| `fate_revelation.txt` | 命格谶语 | 角色/位置/当前动作/世界/天象 | `{trigger_text, oracle_text, event_text}` |
| `random_minor_event_solo/pair.txt` | 随机小事件 | 角色/位置/事件类型/搭档 | `{event_text}` |
| `auction_need.txt` | 拍卖需求打分 | 批量角色信息 + 物品列表 | `{avatar_name: {item_id: score}}` |
| `roleplay_conversation_turn/summary.txt` | 扮演对话回复/摘要 | 双方 info + 最近 12 条消息 | `{target: {reply_content, speaker_thinking}}` / `{summary, relation_hint, story_hint}` |

### C.3 战斗结算

```python
# src/systems/battle.py:20-184
REALM_BASE = {"Qi_Refinement":10, "Foundation_Establishment":20, "Core_Formation":30, "Nascent_Soul":40}
STAGE_BONUS = {"Early_Stage":0, "Middle_Stage":2.5, "Late_Stage":5}
def strength_vs(opp, me):                      # 相对战斗力
    base = REALM_BASE[me.realm.name] + STAGE_BONUS[me.stage.name] + me.effects["extra_battle_strength_points"]
    base += formation_bonus_if_same_region(me, opp)
    if suppression(me.technique.attr, opp.technique.attr): base += 3
    return base
def win_rate(a, b):
    diff = (strength_vs(a, b) - strength_vs(b, a))   # 注意：传入顺序使 diff = attr_strength - def_strength
    return clamp(sigmoid(0.15 * diff), 0.01, 0.99)
def damage_pair(winner, loser):
    ratio = max(1.05, 1.1 * exp(0.04 * abs(diff)))
    base = randint(24, 36); mid = sqrt(max(1, winner.hp.max/100) * max(1, loser.hp.max/100))
    loser_dmg = max(1, int(base*mid*ratio*(1 - loser.damage_reduction)))
    winner_dmg = max(1, int(base*mid/ratio*(1 - winner.damage_reduction)))
    return loser_dmg, winner_dmg
# 结果：Event(is_major=True, event_type="battle_kill"|"battle_result")；可追加 StoryEventKind.COMBAT 故事
# 致死：handle_death(DeathType.BATTLE) + 亲友仇恨 -70/-90 + 可选杀人夺宝
```

### C.4 事件记忆查询与传播

```python
# 写（finalize_step + event_storage.py:178-263）
for ev in dedupe(ctx.events):
    if ev.is_major and not ev.is_story and ev.event_type not in special:
        for aid in ev.related_avatars or []:
            append_close_relation_major_observations(ev, subject=get_avatar(aid), propagation_kind="close_relation_major")
    event_manager.add_event(ev)        # INSERT OR IGNORE events + event_avatars + event_observations(self_direct + ev.observations)
# 读（event_manager.py:159-213）
major = query(EventQuery(avatar_ids=(aid,), audience=OBSERVED, memory_scope=MAJOR, limit=10, chronological=True))
# SQL 侧按 event_observations.observer_avatar_id 或 event_avatars 匹配，游标 (month_stamp, rowid) 倒序翻页
# 渲染：命中 observation 时 render_observed_event(ev, obs) 改写为观察者视角（"你得知 X 被 Y 所杀"）
```

### C.5 开局世界观重写（World Lore Rewrite）

```python
# src/classes/world_lore.py:21-45 -> world_lore_rewrite/runner.py:31-148
ctx = build_world_lore_context(world, lore_text)        # map_summary + 默认 style_guide + 配置
style = await with_timeout(20s, llm("world_lore_style_guide", ...)) or fallback_style_guide(lore_text)
jobs = region_jobs + sect_group_jobs + item_jobs       # chunk 10/6/10/10/10；每个 job 期望 ID 集合
deadline = now + 240s
for batch in chunk(jobs, max(8, 2*concurrency)):
    if now >= deadline: break
    results = await gather(*[run_job(j, deadline) for j in batch])   # 单 job 60s，重试 1 次，总时长≤deadline
for j in jobs_not_completed: merge(fallback_job(j))     # 保留原名或模板化描述
apply_world_lore_rewrite(world, draft)                  # 原地改 region/sect/technique/weapon/auxiliary name/desc
world.world_lore_snapshot = build_world_lore_snapshot(world, lore_text, draft, ctx.config)
# validate_job_result: 列表长度==expected_ids；id ∈ expected 且不重复；name≤40；desc≤260；无禁用词(玩家/系统/游戏/机制/攻击力/防御力/加成/+/%)
```

---

## D. 端到端调用链（E2E）

**场景**：月 N，角色 A 在 LLM 决策下对附近角色 B 发起 `Talk`，B 接受并进入 `Conversation`，事件同步到前端并存档。

1. **决策（`phase_decide_actions`，月 N 相位 4）**：`src/sim/simulator_engine/phases/actions.py:19-28` 选出 A → `src/classes/ai.py:55-81` 构造 prompt，`call_llm_with_task_name("action_decision", ai.txt, info)` → `src/utils/llm/client.py:473-496` 查 `get_task_mode`（normal）→ `call_llm_with_template`（`:461-470`）→ `call_llm_json`（`:437-458`，`json5` 重试）→ `call_llm`（`:413-434`，信号量 + `asyncio.to_thread(_call_with_requests)`）→ `_call_openai/_call_anthropic`（`:296-403`）。模型返回 `[["Talk", {"target_avatar": "B"}]]` → `ai.py:83-118` 解析 → `Avatar.load_decide_result_chain` 入 `planned_actions`（`action_mixin.py:41-66`）。
2. **提交（相位 5）**：`commit_next_plan`（`action_mixin.py:74-124`）→ `Talk.start(target)`（`mutual_action.py:334-356`，返回开始事件）→ `current_action = ActionInstance(Talk)`、`_new_action_set_this_step=True`。
3. **执行（相位 6）**：`tick_action`（`action_mixin.py:126-184`）→ `Talk.step()`（`mutual_action.py:358-388`）→ 首次仅 `loop.create_task(_call_response_resolution(B))` 并返回 `RUNNING`；协程内 `resolve_single_choice`（`single_choice/engine.py:142-147`）→ `decide_single_choice`（`:48-79`）→ `single_choice.txt` + `task="single_choice"` → 返回 `{B: {response: "Talk"}}`。
4. **跨月响应（月 N+1 相位 6）**：`tick_action` 发现 `_response_task.done()` → `_handle_response_result`（`mutual_action.py:265-276`）→ `Talk._settle_response`（`talk.py:50-77`）：B 接受 → `B.load_decide_result_chain([("Conversation", {"target_avatar": A})], prepend=True)` → `B.commit_next_plan()` → `B.current_action=Conversation`，`_new_action_set_this_step=True` → 本轮 retry 集合含 B → 同月补跑 Conversation（受 `max_action_rounds_per_turn=3` 限制，`phases/actions.py:91-100`）。
5. **事件汇总与入库（相位 29）**：`finalize_step`（`finalizer.py:16-56`）→ 事件去重 → `is_major` 事件给亲密关系人追加 `EventObservation` → `EventManager.add_event`（`event_manager.py:86-104`）→ `EventStorage.add_event`（`event_storage.py:178-234`）写 `events/event_avatars/event_observations` → `month_stamp += 1`。
6. **广播与前端（`src/server/loop/runner.py:59-62`）**：`TickPayloadBuilder.build()` → `loop_runtime.py:87-113 build_tick_state`（事件序列化、`build_avatar_updates` 上限 50、`removed_avatar_ids`、`world_revision`、POI/天象/秘境）→ `ConnectionManager.broadcast` → `web/src/stores/socketMessageRouter.ts:63-84` → `tick` 分支（`:22-27`）→ `worldStore.handleTick`（`world.ts:69-93`）→ `applyAvatarDelta`（`world.ts:184-200`，`world_revision` 单调性检查）→ `avatarStore.updateAvatars`（`avatar.ts:15-38`，`new Map` 替换 `shallowRef`）→ Vue 触发 `EntityLayer` 动画与 `EventPanel` 追加 → 详情面板 `refreshDetail()`。
7. **存档与读档**：`POST /api/v1/command/save` → `GameCommandService.save_game`（`game_command_service.py:291-298`）→ `save_game`（`save_game.py:82-121`）复制 `_events.db` 并 dump 7 sections（`save_sections.py:33-152`，其中 `avatars` 用 `avatar_save_mixin.py:43-55` 存 `current_action`/`planned_actions`/`relations`）→ 读档 `load_game`（`load_game.py:43-70`）→ `restore_loaded_game` 按 8 段恢复（`load_restore.py:11-30`），Membership 段按 ID 重建关系网络。

---

## E. 证据锚点索引（全部实读核对）

| # | 锚点 | 断言 |
|---|---|---|
| 1 | `src/sim/simulator_engine/simulator.py:22-48` | `step()` 注释与实现：一次推进一个月，委托 `SimulationPhaseRunner` |
| 2 | `src/sim/simulator_engine/phase_registry.py:135-165` | 29 个 `SimulationPhase` 的权威顺序与 `reset_check_after` |
| 3 | `src/sim/simulator_engine/phase_runner.py:24-43` | 顺序执行、自动 await、reset 抛 `SimulationStepAborted` |
| 4 | `src/sim/simulator_engine/context.py:22-30` | 每步抓 `living_avatars` 快照与事件/去重集合 |
| 5 | `src/sim/simulator_engine/finalizer.py:16-56` | 事件去重、观察者追加、入库、`month_stamp + 1` |
| 6 | `src/sim/simulator_engine/phases/actions.py:19-24` | 仅“无 current_action 且无计划且非被控角色”进入 LLM 决策 |
| 7 | `src/sim/simulator_engine/phases/actions.py:79-102` | 动作首轮 + 补跑轮，上限 `max_action_rounds_per_turn` |
| 8 | `src/sim/simulator_engine/phases/world.py:32-92` | 曼哈顿观察半径刷新 `known_regions` 与自动占洞府 |
| 9 | `src/sim/simulator_engine/phases/world.py:152-196` | 天象初始化与每年 1 月到期切换 |
| 10 | `src/sim/simulator_engine/phases/world.py:199-203` | 城市人口月度 logistic 更新 |
| 11 | `src/sim/simulator_engine/phases/annual.py:32-71` | 1 月年度维护顺序：榜单→宗门→决策→思考→清理 |
| 12 | `src/sim/simulator_engine/phases/annual.py:74-185` | `SectDecider`（3 年）/`SectThinker`（5 年）周期执行 |
| 13 | `src/sim/simulator_engine/phases/lifecycle.py:16-64` | 死亡结算原地移除；`handle_death` 统一入口 |
| 14 | `src/sim/simulator_engine/phases/sect_war.py:32-134` | 宗门战争遭遇战：`decide_battle`、回总部、疲劳、贡献 |
| 15 | `src/sim/simulator_engine/phases/social.py:7-33` | 交互相位为空壳；关系档位刷新；每年 1 月回归与二阶关系 |
| 16 | `src/classes/ai.py:50-120` | `LLMAI._decide` 单次 JSON prompt 组装、解析容错、情绪枚举 |
| 17 | `src/classes/actions.py:22-58` | `_build_action_info` + `can_possibly_start` 过滤 + `param_options` |
| 18 | `src/classes/action/action.py:16-44` | `long_action` 计时修正（`>= step_month - 1`） |
| 19 | `src/classes/action/action.py:206-283` | `ActualActionMixin`、`InstantAction`、`TimedAction` |
| 20 | `src/classes/action/param_options.py:12-28,220-247` | 13 种 `ParamOptionSource`；`MAX_PARAM_OPTIONS=20`；角色选项 value=name 且附 id |
| 21 | `src/classes/action/registry.py:5-57` | `ActionRegistry` + `@register_action` |
| 22 | `src/classes/action_runtime.py:25-88` | `ActionStatus/ActionResult/ActionPlan/ActionInstance` |
| 23 | `src/classes/core/avatar/action_mixin.py:74-124` | `commit_next_plan` 逐项校验、失败仅 warning 并继续 |
| 24 | `src/classes/core/avatar/action_mixin.py:126-184` | `tick_action` 抢占语义与新动作标记 |
| 25 | `src/classes/core/avatar/prompt_context.py:9-120` | `build_avatar_prompt_context` 五段结构 |
| 26 | `src/classes/core/avatar/info_presenter.py:497-540` | `get_expanded_info` 近邻 8 + 大事/小事各取配置条数 |
| 27 | `src/classes/core/avatar/core.py:63-161` | Avatar 字段定义与 Mixin 组合 |
| 28 | `src/classes/core/avatar/core.py:376-410` | `set_dead` 释放洞府、退宗、归档关系 |
| 29 | `src/utils/llm/client.py:281-293,413-434` | 信号量上限来自 `max_concurrent_requests`；`asyncio.to_thread` 包裹 HTTP |
| 30 | `src/utils/llm/client.py:437-458` | `call_llm_json` 解析失败按 `max_parse_retries` 重试 |
| 31 | `src/utils/llm/client.py:473-496` | `call_llm_with_task_name` 测试模式短路 + 任务档位路由 |
| 32 | `src/utils/llm/config.py:24-85` | `LLMConfig.from_mode` 独立 fast 配置；`get_task_mode` |
| 33 | `src/utils/llm/test_mode_fallbacks.py:35-77` | 16 个任务确定性 fallback；世界重写/自定义/对话抛不可用；未知任务失败封闭 |
| 34 | `src/classes/event.py:14-59` | Event 字段与 `to_dict` |
| 35 | `src/classes/event_storage.py:91-150` | 四张表 + 索引 + 唯一约束 |
| 36 | `src/classes/event_storage.py:178-263` | `add_event` 幂等写入；自动补 `self_direct` 观察；失败返回 False |
| 37 | `src/classes/event_storage.py:406-430` | 复合游标 `month_stamp_rowid` 编解码 |
| 38 | `src/sim/managers/event_manager.py:72-84,159-213` | 主体名称快照；大事/小事按观察者查询 |
| 39 | `src/classes/close_relation_event_service.py:15-21,39-105` | 亲密关系权重 90/70；传播与击杀仇恨 |
| 40 | `src/classes/event_renderer.py:10-42` | 观察者视角文本重写 |
| 41 | `src/classes/story_event_service.py:16-68,81-121` | 11 类 `StoryEventKind`；概率配置；统一故事入口 |
| 42 | `src/classes/story_teller.py:81-160` | 三模板；失败回退文本；注释称移除 try-except |
| 43 | `src/systems/battle.py:20-43,116-184` | 战斗常量、胜率 sigmoid、成对伤害 |
| 44 | `src/systems/cultivation.py:143-163,206-233,276-300` | 4 境界 30 级、经验公式、瓶颈与突破 |
| 45 | `src/classes/sect_decider.py:65-141,197-245,316-360` | 宗门 LLM 规划、白名单解析、招募逐人响应 |
| 46 | `src/classes/sect_thinker.py:23-65` | 周期思考 30–100 字与回退 |
| 47 | `src/systems/world_lore_rewrite/runner.py:31-70,95-140` | 总预算/批次窗口/fallback |
| 48 | `src/systems/world_lore_rewrite/validation.py:13-23,73-115` | 禁用机制词表；条目数/ID/长度强校验 |
| 49 | `src/systems/world_lore_rewrite/planner.py:27-46,94-140` | 配置读取与分块 jobs |
| 50 | `src/systems/world_lore_rewrite/apply.py:15-60` | 原地改写全局对象并同步 by_name 索引 |
| 51 | `src/classes/world_lore.py:21-45` | `WorldLoreManager.apply_world_lore` 与快照 |
| 52 | `src/systems/opportunity/phases.py:15-85` | 机缘生成概率/冷却/过期/抵达结算 |
| 53 | `src/systems/opportunity/targeting.py:118-151,168-185` | 目标权重 70/30；方向提示；抵达判定 |
| 54 | `src/systems/opportunity/outcomes.py:20-33,71-97` | 结果权重；装备换装走 `resolve_item_exchange` |
| 55 | `src/systems/background_npc/service.py:30-99` | 三种触发与月上限；不改世界状态 |
| 56 | `src/systems/random_minor_event_service.py:28-38,101-121` | 0.01 触发；LLM 生成事件文本 |
| 57 | `src/systems/fate_revelation.py:19-57` | 谶语 48 字上限与禁用词/标点黑名单 |
| 58 | `src/systems/world_secret.py:36-38,355-430` | 碎片发现概率；公开/保密走 `single_choice` |
| 59 | `src/classes/relation/relation.py:23-25,115-184` | `IS_FRIEND_OF/IS_ENEMY_OF` 废弃别名；`RelationState` |
| 60 | `src/classes/relation/relations.py:69-141,151-196,317-323,440-457` | clamp/迟滞/冷却；二阶关系；身份下限；年度回归 |
| 61 | `src/classes/relation/relation_delta_service.py:25,49-81` | 模块加载时绑定模板路径；LLM delta 钳制 |
| 62 | `src/classes/relation/relation_resolver.py:24,62-68,175-181` | 完整实现但 `src/` 无调用点 |
| 63 | `tests/conftest.py:254-270` | `mock_llm_managers` patch `RelationResolver.run_batch` |
| 64 | `src/classes/mutual_action/mutual_action.py:61-64,166-222,358-388` | 互动参数；single_choice 响应；Task 轮询与无 cancel |
| 65 | `src/classes/mutual_action/talk.py:28,50-77` | 接受后 `Conversation` prepend 并立即提交 |
| 66 | `src/systems/single_choice/engine.py:48-79,92-148` | LLM 选择+fallback；扮演 Future 等待；统一 resolve |
| 67 | `src/classes/action/targeting_mixin.py:55-58` | `preempt_avatar` 仅清计划与 current_action |
| 68 | `src/sim/save/avatar_save_mixin.py:27-54,66-151` | 关系/材料/动作序列化与完整字段表 |
| 69 | `src/sim/load/avatar_load_mixin.py:110-130,214-236` | 武器/辅助 `copy.copy()`+`special_data`；动作容错；关系两阶段 |
| 70 | `src/sim/save/save_game.py:82-121` | 事件库复制 + JSON 存档 |
| 71 | `src/sim/save/sections/save_sections.py:33-152` | 7 个 section 的字段构成 |
| 72 | `src/sim/save/sections/registry.py:14-30` | SAVE_SECTIONS 顺序与 `dump_save_data` |
| 73 | `src/sim/save/sections/load_restore.py:11-30` | 8 段读档顺序 |
| 74 | `src/sim/load/load_game.py:24-30,72-79` | 事件库路径；不做版本阻断 |
| 75 | `src/sim/save/sections/load_world_core.py:14-62` | 地图快照优先；快照还原自定义内容/设定/天象/流通 |
| 76 | `src/server/runtime/session.py:195-217,252-289` | 暂停判定；mutation 锁与计时 |
| 77 | `src/server/loop/runner.py:35-72` | 1 秒循环、测试模式作用域、广播、自动存档 |
| 78 | `src/server/loop_runtime.py:12-122` | 增量角色上限 50；tick 负载；自动存档条件 |
| 79 | `src/server/init_flow.py:176-319` | 初始化 7 阶段与 `ready` 收尾 |
| 80 | `src/server/init_flow.py:31-56` | 世界设定应用与测试模式跳过重写 |
| 81 | `src/server/api/websocket.py:16-37` | `/ws` 连接、ping/pong、LLM 配置失败提示 |
| 82 | `src/server/services/roleplay_service.py:293-338,341-413,416-440` | 扮演决策 prepare/commit 与锁外 LLM |
| 83 | `src/server/services/roleplay_service.py:521-574,644-683` | 对话回合写回；结束只存摘要并解除暂停 |
| 84 | `src/server/services/roleplay_state_machine.py:12-14,69-83,164-180` | pending 唯一性；观测/等待状态；状态校验 |
| 85 | `src/sim/runtime_capabilities.py:50-79` | 决策边界暂停与自动 `roleplay_auto_paused` |
| 86 | `src/server/services/roleplay_conversation_service.py:10-127` | 近 12 条历史；回复/摘要 fallback |
| 87 | `src/server/services/game_command_service.py:117-124,201-220,243-260,291-298` | 命令走 runtime；avatar_delta 广播；测试模式拒绝生成；存档入口 |
| 88 | `src/server/services/custom_content_service.py:247-282,326-406` | 效果键白名单/类型校验；LLM 草稿→normalize→注册 |
| 89 | `src/classes/custom_content.py:22-30,105-120` | 自定义 ID 分段；`to_save_dict` |
| 90 | `src/config/settings_schema.py:42-58,85-115` | LLMProfile 限制；NewGameDefaults/RunConfig/AppSettings |
| 91 | `src/config/data_paths.py:40-65` | `CWS_DATA_DIR` 与各子目录 |
| 92 | `src/utils/config.py:54-80` | `update_paths_for_language` 替换模板/配置目录 |
| 93 | `src/classes/core/world.py:32-71,79-98,129-214` | World 字段；`get_info` 仅注入已知区域与天象；外交委托 |
| 94 | `src/classes/environment/map.py:93-129` | `get_info` 过滤 known_regions 并附距离/预计月份 |
| 95 | `src/classes/environment/region.py:173-268` | 洞府/城市 Region 与 logistic 人口 |
| 96 | `src/classes/observe.py:11-30,44-58` | 境界观察半径；O(N) 可观察角色过滤 |
| 97 | `static/config.yml:8-32,37-56,57-122,124-142,147-222` | 任务档位、重写预算、世界概率、宗门、社会关系、存档上限 |
| 98 | `static/locales/zh-CN/templates/ai.txt:1-41` | 角色决策 prompt 全文与返回 JSON 格式 |
| 99 | `static/locales/zh-CN/templates/story_single.txt:1-28` | 200–500 字故事模板与返回 JSON |
| 100 | `static/locales/zh-CN/templates/single_choice.txt:1-20` | 有限选择模板 |
| 101 | `docs/map-design-notes.md:7-99` | 不做动态地图生成；`map_id` 与 `map_snapshot` 分离 |
| 102 | `docs/specs/rule-based-test-mode.md:8-70` | 测试模式不变量：不触网、未知任务失败封闭、随存档保存 |
| 103 | `docs/specs/world-lore-rewrite-pipeline.md:33-70` | 重写非目标 7 条与旧实现 7 个问题 |
| 104 | `docs/specs/single-choice-unified-framework.md:110-160` | 旧框架三大限制驱动统一框架 |
| 105 | `docs/specs/background-npc-system.md:103-111` | 背景板 NPC 一期明确不做 7 项 |
| 106 | `docs/specs/opportunity-system.md:5,54-62` | 机缘一期明确不做 7 项 |
| 107 | `docs/frontend.md:100-260` | 前端场景机、Socket 分层、Pixi 性能禁忌、预加载 |
| 108 | `README.md:393-398` | 远期展望未完成项（飞升/开宗立派/小说化/Skill agent 化） |
| 109 | `web/src/stores/world.ts:69-93,184-200` | tick 合并与 revision 单调保护 |
| 110 | `web/src/stores/socketMessageRouter.ts:22-27,63-84` | 五类消息分发与 tick 处理 |
| 111 | `web/src/stores/avatar.ts:10-38,78-88` | `shallowRef<Map>` 增量合并 |
| 112 | `src/classes/core/world.py:232-266` | `World.create_with_db` 工厂绑定 SQLite 事件库并初始化武道会信息 |

---

## F. 术语速查

| 术语 | 含义（本项目语境） | 锚点 |
|---|---|---|
| 天道 / 上帝视角 | 玩家默认角色：观察与干预世界，而非扮演某修士 | `README.md:28-29`、`AGENTS.md` 扮演模式规则 |
| Avatar（角色/修士） | 世界中的 NPC 实体，`id` 为 uuid，与 `Mortal`（凡人）区分 | `core/avatar/core.py:63-161` |
| Mortal / 觉醒 | 凡人由 `MortalManager` 管理，按概率觉醒为修士加入 `avatars` | `lifecycle.py:67-84`、`sim/avatar_awake.py` |
| Region（区域） | 地图语义单位，四类：Normal/Cultivate/City/Sect；`region_rows` 唯一真源 | `environment/region.py`、`docs/specs/region-first-map-system.md` |
| 洞府（CultivateRegion） | 有五行灵气类型与密度的修炼地，可被占为 `host_avatar` | `region.py:173-228`、`phases/world.py:67-90` |
| 天地灵机（CelestialPhenomenon） | 世界级 buff/debuff 与叙事天象，每年 1 月检查切换 | `phases/world.py:152-196` |
| 动作（Action） | 带元数据与生命周期的可执行行为类；分 Instant/Timed/Mutual/LLM 等 | `action/action.py`、`action/registry.py` |
| 计划（ActionPlan） | LLM 决策产物入队项，待 `commit_next_plan` 校验并启动 | `action_runtime.py:43-77` |
| 互动动作（MutualAction） | 需要对方响应的动作（Talk/Confess/Spar/Gift…），对方响应走 `single_choice` | `mutual_action/mutual_action.py` |
| 有限选择（single_choice） | 选项枚举决策的统一框架，支持 LLM/fallback/玩家三种来源 | `systems/single_choice/engine.py` |
| 事实事件 / 小故事 | `Event(is_major/is_story)`；事实事件稳定进记忆，故事是概率触发的 LLM 附加正文 | `event.py`、`story_event_service.py` |
| 观察者（EventObservation） | 重大事件按亲密关系传播后的“知情人”记录，读取时按观察者视角改写 | `event_observation.py`、`event_renderer.py` |
| 长/短期记忆 | 大事 `is_major=True`、小事 `is_major=False`，各取最近 10 条进 prompt | `event_manager.py:159-167`、`config.yml:148-150` |
| 长期目标（LongTermObjective） | LLM 生成的 5–10 年目标（15 字内），可被玩家指令覆盖 | `long_term_objective.py:22-110` |
| 外挂（Goldfinger） | 角色专属金手指，提供 effects + 故事提示，可玩家自定义 | `goldfinger.py`、`custom_goldfinger_service.py` |
| 机缘（Opportunity） | 限时目标追求状态机：区域 70%/角色 30%，到达/到期/失效结算 | `systems/opportunity/` |
| 奇遇 / 霉运 / 命格 | 每人随机的世界事件；命格为一生一次谶语（≤48 字） | `fortune.py`、`fate_revelation.py` |
| 世界秘密 | CSV 定义的秘密+碎片，角色按区域/城市/顿悟发现，可公开或保密 | `systems/world_secret.py` |
| 背景板 NPC | CSV 预写的凡人场景事件，零 LLM、无状态、不改世界 | `systems/background_npc/` |
| Gathering | 多人大事件（拍卖会/秘境/武道会/宗门传道），一次结算，故事 100% | `classes/gathering/` |
| 宗门决策 / 周期思考 | 每 3 年 LLM 行政规划；每 5 年 30–100 字“宗门意志”展示文本 | `sect_decider.py`、`sect_thinker.py` |
| 世界设定重写（World Lore Rewrite） | 开局按玩家设定分块改写地名/宗门/功法/装备展示文本，不改数值 | `systems/world_lore_rewrite/` |
| 规则模拟测试模式 | `RunConfig.test_mode=True`：不触网、每任务确定性 fallback、随存档保存 | `test_mode_fallbacks.py`、`docs/specs/rule-based-test-mode.md` |
| 扮演模式（Roleplay） | 上帝视角下单角色接管；只在决策边界暂停；runtime 状态不入存档 | `roleplay_service.py`、`runtime_capabilities.py` |
| Mutation 锁 | `GameSessionRuntime._mutation_lock` 串行化所有世界写入与 step | `server/runtime/session.py:252-289` |
| Map snapshot | 存档中全量地图（region_rows 等）快照，读档优先于官方地图 | `run/map_snapshot.py`、`load_world_core.py:24-33` |
| Tier/Phase | 本报告用语：tier-2 调研等级；phase 指 `SimulationPhase` | — |

---

## G. 未验证项与风险清单

1. **未运行仓库代码**：所有结论来自静态阅读；未执行 `pytest`、未启动服务、未调用真实 LLM，因此未观测实际延迟、失败率、token 消耗。
2. **未验证同名风险**：`_avatar_options` 的 value 为角色名；名称生成器是否保证全局唯一未读（`name_generator.py` 仅知存在），若重名则按名查找 `find_avatar_by_name` 结果不确定。
3. **未验证 StoryTeller 异常传播范围**：`story_teller.py:108` 注释称移除 try/except 以 Fail Fast；调用链上部分（动作 finish/互动响应）有异常保护，部分（如聚会 execute、宗门决策）是否全部捕获未逐一验证。
4. **未验证切语言后静态模板路径**：`RelationDeltaService.TEMPLATE_PATH` / `RelationResolver.TEMPLATE_PATH` 在 import 时求值，而 `update_paths_for_language()` 替换 `CONFIG.paths.templates`；实际影响取决于运行期是否允许切语言（[推断] 可能读到旧 locale 路径或报错）。
5. **未验证 `RelationResolver` 是否通过插件/外部脚本调用**：`rg` 在 `src/` 无调用点；仓库外第三方 skill（README 提及）未知。
6. **未验证 `ActionPlan` 的 `priority/expiry_month/max_retries` 是否在其它分支使用**：`commit_next_plan` 未用，其他文件 `rg` 未见消费。
7. **未验证前端组件层**：仅全文读 3 个 Pinia store 与文档，Vue 组件（场景机、Pixi 图层、事件面板）未逐个读，渲染/动画细节以 `docs/frontend.md` 为准。
8. **未验证桌面/Docker/Epic/Steam 打包链路**：`deploy/`、`desktop/`、`desktop-eos-helper/`、`tools/package/` 只做目录盘点。
9. **未验证 `src/sim/avatar_init/` 的约束求解完整语义**：只读 `planning.py` 前 120 行（拓扑排序、上界传播、边冲突剔除）。
10. **未验证事件表清理 SQL 与 `query_page` 的全部 WHERE 语义**：`event_storage.py` 读了 1–420 行，421–754 行未读。
11. **未验证测试套件通过率**：`tests/` 164 个文件、32,126 行仅抽样阅读 2 个；`test_backend_phase2/3/4_architecture.py` 暗示存在分层约束测试，但内容未读。
12. **未验证 LLM 输出质量**：模板中多处要求 JSON5/中文枚举，解析层兼容代码块与 json5，但真实模型在长 prompt（动作清单 + 10 大事 + 10 小事 + 角色详情）下的跟随率未知。
