# 29-phos 详实附录（APPENDIX）

> 配套文件：`REPORT.md`（深访报告）、`ESSENCE.md`（精华卡）、`READING_LOG.md`（精读台账）、`SUMMARY.md`（导航摘要）、`notes/`（Agent Notes）。
> 项目：Phos（OpenPaxHistoria）｜commit `f0aaa4b746b38f3ee187171d57934e832340fbcb`｜来源 https://github.com/Ant3iros/Phos
> 说明：所有锚点来自对 `repos/29-phos` 的只读精读，未运行仓库代码、未调用 LLM。行号为当前 commit 下实测。

---

## A. 核心数据结构字段表（字段 / 类型 / 语义 / 布局 / 容器）

### A.1 `Country`（静态档案，`backend/app/models/country.py:34-54`）

| 字段 | 类型 | 默认/约束 | 语义 | 布局/容器 |
|---|---|---|---|---|
| `id` | `str` | 必需 | ISO3 或自定义阵营 ID（星战用 `EMPIRE` 等） | `Scenario.countries` 的 dict key |
| `name` | `str` | 必需 | 国名 | 字符串 |
| `flag` | `str` | "" | emoji 旗帜 | 字符串 |
| `capital` | `str` | "" | 首都名（独立国家复用区名） | 字符串 |
| `continent` | `str` | "" | 大洲/星域名 | 自由字符串 |
| `population` | `int` | 0 | 人口（独立继承 15%） | 整数，无动态变化 |
| `government_type` | `str` | "republic" | 政体（自由文本，如 `federal_republic`、`Autocratie Impériale`） | 字符串 |
| `ideology` | `str` | "neutral" | 意识形态（自由文本） | 字符串 |
| `leader` | `str` | "" | 领导人 | 字符串 |
| `alliances` | `List[str]` | [] | 所属同盟 id 列表 | 列表；与 `Scenario.alliances` 对应 |
| `economy` | `Optional[CountryEconomy]` | None | 经济档案 | 嵌套对象 |
| `economy.gdp` | `float` | 必需 | GDP（十亿美元） | 运行期复制到 state 后可变 |
| `economy.gdp_per_capita` | `float` | 必需 | 人均 GDP（美元） | 同上 |
| `economy.gdp_growth` | `float` | 0.0 | 年化增长率 % | 季度复利与动作均修改 |
| `economy.inflation` | `float` | 2.0 | 通胀 % | 仅展示 |
| `economy.unemployment` | `float` | 5.0 | 失业 % | 仅展示 |
| `economy.debt_pct_gdp` | `float` | 50.0 | 债务/GDP % | 仅展示 |
| `economy.budget_balance_pct_gdp` | `float` | -2.0 | 财政平衡 %（正=盈余） | 仅展示 |
| `economy.currency` | `str` | "USD" | 货币代码/名称 | 字符串 |
| `economy.main_sectors` | `List[str]` | [] | 主要产业描述 | 列表 |
| `economy.sectors` | `Dict[str,float]` | {} | 三部门占比（`agriculture/industrie/services`） | 字典，法语键 |
| `military` | `Optional[CountryMilitary]` | None | 军事档案 | 嵌套对象 |
| `military.strength` | `int` | 必需 | 军力 1–10 | 战争 `_get_military_power` 的基数 |
| `military.active_personnel` | `int` | 0 | 现役人数 | 仅展示/独立继承 |
| `military.nuclear_weapons` | `bool` | False | 核武 | 仅展示 |
| `military.defense_budget_pct` | `float` | 2.0 | 国防预算占 GDP% | 离线推导装备用 |
| `military.equipment` | `Dict[str,int]` | {} | 装备数量（7 类标准键或题材自定义键） | 字典，任意键 |
| `national_stats` | `Optional[CountryNationalStats]` | None | 五项战略指数 | 嵌套对象 |
| `national_stats.sovereignty/food_autonomy/energy_autonomy/economic_independence/security` | `float` | 各 50.0 | 0–100（运行期上限 120） | 仅展示/提示词 |
| `relations` | `Dict[str,int]` | {} | 对其他国家关系分 -100..100 | 有向字典 |
| `personality_traits` | `List[str]` | [] | 外交特质标签 | 列表 |
| `personality` | `str` | "" | 自由文本外交风格 | 默认 2016 场景 160 国全空 |
| `description` | `str` | "" | 一段简介 | 字符串 |
| `nation_brief` | `str` | "" | 史实要点（离线注入，147/160 国） | 多行字符串 |
| `color` | `Optional[str]` | None | 地图颜色 hex | 字符串 |
| `initial_stability` | `int` | 50 | 开局稳定度 | 复制到 `state.stability` |

### A.2 `CountryState`（运行态，实际为裸 dict，`models/country.py:57-66` + `game_engine.py:73-84`）

| 字段 | 类型 | 默认/范围 | 写入者 | 读取者 | 布局说明 |
|---|---|---|---|---|---|
| `stability` | `int` | 50，0–100 | 动作、内生事件、世界事件（仅玩家）、延迟后果、危机、战争、独立 | 危机、提示词、UI、战争 | 每个国家在 `country_states[cid]` 一个 dict |
| `economy_modifier` | `float` | 1.0 | 条约（月度）、独立（母国） | UI 展示、独立继承基数 | 不影响经济 tick |
| `military_modifier` | `float` | 1.0 | 动作 `military_delta` | `_get_military_power`、UI | 战争用 |
| `relations` | `Dict[str,int]` | 场景复制，-100..100 | 世界事件、动作、外交裁判、条约、同盟防御 | 提示词、UI、地图 | 运行期优先于 `Country.relations` |
| `at_war_with` | `List[str]` | [] | 仅 `_trigger_alliance_defense` 与 `_end_war` 移除 | 战争循环、UI、提示词、顾问 | 无宣战入口 |
| `sanctions_by` | `List[str]` | [] | 无写入 | 仅合并/读取 | 真空字段 |
| `active_events` | `List[str]` | [] | 无写入 | 仅合并/读取 | 真空字段 |
| `dynamic_brief` | `str` | "" | 每 3 回合 LLM 摘要（仅玩家） | `_build_nation_context` | 字符串 |
| `gdp` / `gdp_per_capita` | `float`/`int` | 场景值 | `_apply_economy_delta`、季度复利 | UI、独立继承 | 惰性初始化 |
| `gdp_growth` | `float` | 场景值 | `_apply_economy_delta`、季度复利 | 季度复利 | 同上 |
| `last_gdp_update_turn` | `int` | 无 | `_simulate_economic_tick` | 同函数（幂等） | 仅在季度写入 |
| `national_stats` | `dict` | 无 | 动作 `stat_deltas` | `merge_country` | 5 键 |
| `equipment` | `dict` | 无 | 动作 `equipment_changes` | `merge_country` | 任意键 |
| `sectors` | `dict` | 无 | 无写入（仅读取覆盖） | `merge_country` | 预留 |

### A.3 `GameSession` 聚合根与子结构（`backend/app/models/game.py:7-126`）

| 字段 | 类型 | 语义 | 容器/布局 |
|---|---|---|---|
| `id` | `str` (uuid4) | 会话主键 | 内存 `_sessions` 字典 + `sessions/<id>.json` |
| `scenario_id` | `str` | 关联场景 | 字符串，重新 `load_scenario` |
| `custom_groups` | `List[CustomGroup]` | 自定义群聊组 `{id,name,members}` | 列表 |
| `player_country_id` | `str` | 玩家国家 | 字符串 |
| `year/month/day` | `int` | 日历，day 1–30 | 整数 |
| `turn` | `int` | 回合计数（初始 1，每单元 +1） | 整数 |
| `country_states` | `Dict[str,dict]` | 各国运行态 | 哈希字典（键为 ISO3/自定义 3 字母） |
| `dynamic_countries` | `Dict[str,dict]` | 独立地区生成的新国家完整数据 | 哈希字典 |
| `region_state` | `dict` | `occupied / independent / wars` 三个稀疏字典 | 嵌套字典；war key `"A|B"` 排序拼接 |
| `diplomatic_history` | `List[DiplomaticMessage]` | 单国与群聊消息（`from_country/to_country/content/response/timestamp`） | 追加列表，读时 `[-20:]` |
| `action_history` | `List[ActionResult]` | 旧 `/action` 结果 | 列表（simulate 不写） |
| `world_events` | `List[WorldEvent]` | 世界事件全量 | 列表，读时 `[-10:]` |
| `domestic_events` | `List[DomesticEvent]` | 玩家国内事件 | 列表，读时 `[-20:]` |
| `map_pois` | `List[MapPOI]` | 地图兴趣点 | 列表，全量返回 |
| `pending_actions` | `List[PendingAction]` | 待处理行动队列 | FIFO 列表 |
| `pending_consequences` | `List[PendingConsequence]` | 延迟后果 | 列表，线性扫描 |
| `treaties` | `List[Treaty]` | 已签条约 | 列表（同 type+国家对去重） |
| `created_at/updated_at` | `datetime` | 时间戳 | ISO 序列化 |

子结构：
- `WorldEvent{id, title, description, affected_countries: List[str], relation_changes: Dict[str, Dict[str,int]], stability_impact: int, economy_impact: float, year, month, day=1, type="general", triggered_by_player=False}`（`models/game.py:16-28`）。
- `DomesticEvent{id, title, description, type="internal", severity=1(1–3), stability_impact=0, year, month}`（`51-59`）。
- `PendingConsequence{id, trigger_year, trigger_month, source_action, title, description, event_type="consequence", stability_impact, economy_impact}`（`85-94`）。
- `Treaty{id, type, country_a, country_b, summary, year, month, economy_bonus, relation_bonus}`（`73-82`）。
- `MapPOI{id, name, type, country_id, coordinates: List[float], icon="📍", year, month}`（`62-70`）。
- `DiplomaticMessage{id, from_country, to_country, content, response=None, timestamp}`（`7-13`）。
- `Scenario{id, name, description, start_year, start_month=1, map_style="modern", custom_map_id, custom_map_feature_id_property="id", initial_territories: Dict[str,str], countries: Dict[str,Country], alliances: Dict[str,Alliance], initial_events: List[ScenarioEvent], custom=False}`（`models/scenario.py:23-36`）。
- `AiConfig{api_key, base_url, model, provider="socle", language="English"}`（`dependencies.py:7-14`）。

---

## B. 关键常量与参数表（阈值 / 周期 / 上限 / 迭代次数）

| 类别 | 参数 | 值 | 锚点 |
|---|---|---|---|
| 时间 | 每月天数 | 30（硬编码） | `game_engine.py:333` |
| 时间 | 模拟单元天数 | 月 30 / 周 7 | `models/game.py:150-152` |
| 时间 | 单元数 | `weeks` 或 `max(1, months)` | `models/game.py:146-148` |
| 时间 | `scale` | `unit_days / 30.0` | `routers/game.py:135` |
| 调度 | 世界事件频率 | 月模式每单元；周模式 `unit_i % 4 == 0` | `routers/game.py:149` |
| 调度 | 动态摘要频率 | `turn % 3 == 0` | `routers/game.py:231` |
| 调度 | 群聊回复人数 | `min(2, len(members_to_respond))` 随机 | `routers/diplomacy.py:64` |
| 存档 | 快照保留 | `MAX_SNAPSHOTS = 10` | `game_engine.py:12, 50-52` |
| 存档 | 快照文件名 | `turn_{turn:05d}.json` | `game_engine.py:46` |
| 动作解析 | `stability_delta` | `[-30, 30]` | `ai_service.py:684` |
| 动作解析 | `economy_delta` / `military_delta` | `[-0.1, 0.1]` | `ai_service.py:685-686` |
| 动作解析 | `stat_deltas`（5 项） | `[-10, 10]` | `ai_service.py:654` |
| 动作解析 | `domestic_events` | 最多 2 条；`severity∈[1,3]`；`stability_impact∈[-15,10]` | `ai_service.py:643-651` |
| 动作解析 | `future_events` | 最多 2 条；`months_ahead∈[1,4]`；`stability∈[-20,15]`；`economy∈[-0.05,0.05]` | `ai_service.py:669-679` |
| 事件解析 | 事件条数（提示词） | 2–4 条 | `ai_service.py:728` |
| 事件解析 | `stability_impact` | `[-30, 10]` | `ai_service.py:785` |
| 事件解析 | `economy_impact` | `[-0.08, 0.05]` | `ai_service.py:786` |
| 裁判解析 | `relation_delta` | `[-10, 20]` | `ai_service.py:912` |
| 裁判解析 | `economy_delta` | `[-0.02, 0.03]` | `ai_service.py:913` |
| 状态钳制 | 稳定度 | `[0, 100]` | `game_engine.py:227, 362, 765, 894, 1020` |
| 状态钳制 | 关系分 | `[-100, 100]` | `game_engine.py:708, 576, 596` |
| 状态钳制 | 战略指数 | `[0, 120]` | `game_engine.py:265` |
| 经济 | 季度月份 | 3、6、9、12 | `game_engine.py:717` |
| 经济 | 季度增长 | `gdp_growth / 4 / 100 * scale` | `game_engine.py:739-741` |
| 经济 | 动作经济 delta | 乘法 `×(1 + delta*scale)` 同时作用于 gdp/人均/增长率 | `game_engine.py:550-557` |
| 条约 | 商业经济奖励 | `economy_bonus = 0.005`（但枚举 `commercial` 不匹配提示词） | `game_engine.py:624` |
| 条约 | 关系奖励 | `relation_bonus = 1` / 月（`diplomatique`/`militaire` 才触发） | `game_engine.py:625` |
| 条约 | 月度经济修正 | `economy_modifier *= (1 + bonus/12)` | `game_engine.py:568` |
| 危机 | 稳定度阈值 | `< 10` | `game_engine.py:778` |
| 危机 | 触发概率 | `random.random() <= 0.6`（60%） | `game_engine.py:780-781` |
| 危机 | 惩罚 | 再 -10 稳定度，severity 3 | `game_engine.py:783-796` |
| 战争 | 损耗稳定度 | `-1`（<6 月）/ `-2`（≥6 月） | `game_engine.py:893-894` |
| 战争 | 损耗经济 | `-(0.003 + 0.001 * min(6, months // 3))` | `game_engine.py:896` |
| 战争 | 进攻概率 | `min(0.40, 0.12 + 0.10*ratio)` | `game_engine.py:971` |
| 战争 | 疲劳 | `0.9 ** (months // 6)` | `game_engine.py:972` |
| 战争 | ADM1 占领 | 每次 1 区；defender 稳定 -3、经济 -2% | `game_engine.py:1013-1022` |
| 战争 | 非 ADM1 控制度 | `uniform(8, 18)`/次，上限 100 | `game_engine.py:1043-1044` |
| 战争 | 投降 | 败者稳定 -15、关系 -80 | `game_engine.py:907-909` |
| 同盟防御 | 同盟成员对攻击者关系 | `-15` | `game_engine.py:846` |
| 同盟防御 | 自动参战阈值 | 对防守方关系 `>= 60` | `game_engine.py:851` |
| 独立 | 继承比例 | `ratio = 0.15` | `game_engine.py:1136` |
| 独立 | 关系继承 | `v - 20`，下限 -30；对母国 -40 | `game_engine.py:1144-1145` |
| 独立 | 母国惩罚 | `economy_modifier *= (1 - 0.15*0.8)`；稳定 -10 | `game_engine.py:1207-1208` |
| 独立 | 新国初始 | 稳定 40；增长 -1.5%；通胀 8%；失业 12%；债务 45；军力 `max(1,int(parent*0.15))` | `game_engine.py:1155-1203` |
| POI | 坐标抖动 | 经度 ±4、纬度 ±3；未知国家基准 `[0,0]` | `ai_service.py:67-72` |
| 前端地图 | 缩放范围 | 0.8–12；初始 1.8/2.5/3.5 | `WorldMap.tsx:369-375, 679-693` |
| 前端关系色阶 | 国家色 | ≥60 绿 / ≥20 浅绿 / ≥-20 灰 / ≥-60 橙 / 其余红 | `WorldMap.tsx:321-327` |
| 后端关系标签 | LLM 标签 | ≥70 allied / ≥30 friendly / ≥-10 neutral / ≥-50 hostile / 其余 enemy | `ai_service.py:960-972` |
| 上传 | 地图大小上限 | 50 MB | `routers/maps.py:38` |
| 模型 | 默认 socle 模型 | `qwen3-235b-a22b-instruct-2507` | `ai_service.py:14` |
| 上下文 | 外交历史窗口 | 单国 6 轮 / 群聊 10 条 | `ai_service.py:329, 381` |
| 上下文 | 行动裁定外交摘录 | 6 条 × 120 字符 | `ai_service.py:467-473` |
| 上下文 | 事件引擎玩家行动 | 最近 3 条 | `ai_service.py:715` |
| 上下文 | 顾问内生事件 | 最近 4 条 | `ai_service.py:414` |
| 上下文 | 总结行动/事件 | 5 条 / 6 条 | `ai_service.py:806-811` |
| 离线 | 部门占比分档 | 7 档（人均 GDP >35000 → >25000 → >15000 → >8000 → >4000 → >2000 → 其余） | `gen_country_data.py:70-77` |
| 离线 | 装备缩放 | 基础量 × `sqrt(max(0.1, gdp*budget_pct/100/50))` | `gen_country_data.py:120-131` |
| 离线 | 地图种子 | 40000（战锤）/ 1977（星战） | `gen_galaxy_maps.py:23, 117` |

---

## C. 核心算法伪代码 / 公式（6 段）

### C.1 一个时间单元（`game_engine.apply_simulation_unit`，`game_engine.py:321-376`）

```text
function apply_simulation_unit(session, action_result, events, days, scale):
    # 1 时间
    day = session.day + days
    while day > 30: day -= 30; month += 1; if month > 12: month = 1; year += 1
    session.day = day; session.turn += 1
    # 2 世界事件
    for e in events:
        ev = WorldEvent(title=e.title, desc=e.desc, affected=e.affected,
                        relation_changes=e.relation_changes,
                        stability=max(-30, min(10, e.stability)),
                        economy=max(-0.08, min(0.05, e.economy)),
                        type=e.type or "general", year, month, day)
        world_events.append(ev)
        apply_relation_changes(ev.relation_changes)
        if player in ev.affected:
            player.stability = clamp(0, 100, player.stability + ev.stability)
            apply_economy_delta(player, ev.economy, scale)
    # 3 动作
    if action_result: apply_action_result_to_session(session, action_result, save=False, scale)
    # 4-8
    fire_pending_consequences(session)
    check_stability_crisis(session)
    progress_war_invasions(session)
    apply_treaty_effects(session)
    simulate_economic_tick(session, scale)
    save_session(session)
```

### C.2 动作结果写入（`apply_action_result_to_session`，`game_engine.py:212-318`）

```text
function apply_action_result_to_session(session, r, scale):
    apply_relation_changes(r.relation_changes)                 # 钳 -100..100
    player.stability = clamp(0, 100, round(player.stability + r.stability_delta * scale))
    player.military_modifier = round(player.military_modifier * (1 + r.military_delta * scale), 4)
    if r.economy_delta != 0:
        for k in (gdp, gdp_per_capita, gdp_growth):
            state[k] = state[k] * (1 + r.economy_delta * scale)   # 增长率也被乘
    for de in r.domestic_events[:2]:
        d = DomesticEvent(severity=clamp(1,3,de.severity), stability_impact=clamp(-15,10,de.stability_impact))
        domestic_events.append(d)
        player.stability = clamp(0, 100, player.stability + de.stability_impact)   # 注意：未乘 scale
    for key, delta in r.stat_deltas[5 项]:
        national_stats[key] = clamp(0, 120, round(current + clamp(-10,10,delta), 1))
    for key, delta in r.equipment_changes:
        equipment[key] = max(0, equipment.get(key, 0) + delta)
    if r.map_poi and applicable:
        map_pois.append(MapPOI(..., coordinates=_poi_coordinates(player_id)))   # 坐标随机
    for fe in r.future_events[:2]:
        trigger = add_months(year, month, clamp(1, 4, fe.months_ahead))
        pending_consequences.append(PendingConsequence(trigger, title=fe.title, ...,
            stability_impact=clamp(-20,15), economy_impact=clamp(-0.05,0.05)))
```

### C.3 季度经济复利（`_simulate_economic_tick`，`game_engine.py:712-742`）

```text
function simulate_economic_tick(session, scale=1.0):
    is_quarter = session.month in {3, 6, 9, 12}
    for cid, state in session.country_states:
        country = scenario.countries.get(cid) ?? dynamic_countries.get(cid)
        if not country or not country.economy: continue
        state.setdefault("gdp", country.economy.gdp)
        state.setdefault("gdp_growth", country.economy.gdp_growth)
        state.setdefault("gdp_per_capita", country.economy.gdp_per_capita)
        if is_quarter and state.get("last_gdp_update_turn") != session.turn:
            q = (state["gdp_growth"] / 4) / 100
            state["gdp"] = round(state["gdp"] * (1 + q * scale), 2)
            state["gdp_per_capita"] = int(state["gdp_per_capita"] * (1 + q * scale))
            state["last_gdp_update_turn"] = session.turn
    # 注意：economy_modifier 不参与以上计算
```

### C.4 渐进战争（`_progress_war_invasions`，`game_engine.py:929-1067`）

```text
function progress_war_invasions(session):
    rs = ensure_region_state(session)
    pairs = unique sorted pairs from at_war_with
    rs["wars"] = {k: v for k in rs["wars"] if k in pairs}        # 清理已结束战争
    for (a, b) in pairs:
        w = rs["wars"].setdefault("a|b", {months: 0, control_loss: {a: 0, b: 0}})
        w.months += 1
        attrition(a, w.months); attrition(b, w.months)             # 稳定 -1/-2，经济 -0.003-0.001*min(6, m//3)
        pa = max(0.1, strength(a)*mil_mod(a)); pb = max(0.1, strength(b)*mil_mod(b))
        attacker, defender = (a, b) if rand() < pa/(pa+pb) else (b, a)
        ratio = p_atk / p_def
        chance = min(0.40, 0.12 + 0.10*ratio) * (0.9 ** (w.months // 6))
        if rand() > chance: continue
        if attacker_has_occupied_own_region(rs):                   # 先反攻
            retake random one; emit event; continue
        if defender in SUPPORTED_COUNTRIES:
            free = [r in regions(defender) if not occupied and not independent]
            if not free: end_war(attacker, defender); continue
            occupy random free; defender.stab -= 3; economy_delta(defender, -0.02)
            trigger_alliance_defense(attacker, defender)
            if len(free) <= 1: end_war(attacker, defender)
        else:
            w.control_loss[defender] = min(100, w.control_loss[defender] + uniform(8, 18))
            defender.stab -= 3; economy_delta(defender, -0.02)
            trigger_alliance_defense(attacker, defender)
            if w.control_loss[defender] >= 100: end_war(attacker, defender)

function trigger_alliance_defense(attacker, defender):
    for alliance where defender in members and attacker not in members:
        for ally in members - {defender, attacker}:
            ally.relations[attacker] -= 15
            if ally.relations[defender] >= 60 and attacker not in ally.at_war_with:
                ally.at_war_with += attacker; attacker.at_war_with += ally
                emit "Défense collective ({alliance})"
```

### C.5 LLM 输出解析（`_parse_action_json`，`ai_service.py:622-701`）

```text
function parse_action_json(raw, player_id):
    m = regex(r'\{.*\}', DOTALL).search(raw)         # 贪婪，可能截进多余文本
    if m:
        try:
            d = json.loads(m.group()); d = normalize_action_data(d, raw)
            rc = {src: {dst: int(v) for numeric v}}   # 不校验国家存在
            de = [{title, desc, type, severity=clamp(1,3), stability_impact=clamp(-15,10)}][:2]
            sd = {k: clamp(-10,10, int(d.stat_deltas.get(k,0))) for k in 5 keys}
            eq = {k: int(v) for numeric v}
            fe = [{title, desc, type, months_ahead=clamp(1,4,int), stab=clamp(-20,15), eco=clamp(-0.05,0.05)}][:2 if int months_ahead]
            poi = {name, type, icon, coordinates=_poi_coordinates(player_id)} if map_poi.name else None
            return {narrative, applicable=bool, relation_changes=rc,
                    stability_delta=clamp(-30,30,int), economy_delta=clamp(-0.1,0.1),
                    military_delta=clamp(-0.1,0.1), domestic_events=de, map_poi=poi,
                    stat_deltas=sd, equipment_changes=eq, future_events=fe}
        except: warn(...)
    return {narrative=raw, applicable=True, 其余全 0/空}     # 静默降级
```

### C.6 外交效果（`apply_diplomatic_effects`，`game_engine.py:580-639`）

```text
function apply_diplomatic_effects(session, player, target, effect):
    if effect.relation_delta:
        for (x, y) in [(player, target), (target, player)]:
            rel[x][y] = clamp(-100, 100, rel[x].get(y, 0) + effect.relation_delta)
    if effect.economy_delta:
        apply_economy_delta(player, effect.economy_delta)          # 仅玩家
    for de in effect.domestic_events[:1]:
        domestic_events.append(de); player.stability += de.stability_impact
    if effect.agreement_reached and effect.agreement_type:
        economy_bonus = 0.005 if type == "commercial" else 0.0     # 与 prompt 的 "trade" 不匹配
        relation_bonus = 1 if type in ("diplomatique", "militaire") else 0
        add_treaty( Treaty(type, player, target, summary=effect.summary, ...) )   # 同 type 同国家对去重
    save_session(session)
```

### C.7 银河多边形（`gen_galaxy_maps.py:36-75`）

```text
function wedge(theta0, theta1, r0, r1, rng):
    a1,p1,a2,p2 = rng.uniform(0.03,0.07), rng.uniform(0,2π), rng.uniform(0.015,0.035), rng.uniform(0,2π)
    pts = []
    for t from theta1 down to theta0 step -3°:
        rr = r1 * (1 + a1*sin(3t+p1) + a2*sin(7t+p2))
        pts.append([rr*cos(t)*0.90, rr*sin(t)*0.62])
    for t from theta0 to theta1 step +3°: pts.append([r0*cos(t)*0.90, r0*sin(t)*0.62])
    pts.append(pts[0]); return pts
```

---

## D. 端到端调用链（带锚点）

**链 1：一次月度模拟（玩家入队 1 条行动 → 1 month）**

1. `Game.tsx:729-751` 输入回车 → `queueAction()`（`130-135`）→ `client.ts:66-67` `POST /api/game/{sid}/queue` → `routers/game.py:74-81` → `game_engine.py:190-198` 追加 `PendingAction` 并 `_save_session`（`37-39`）。
2. `Game.tsx:753-766` 点击 "1 month" → `startSimulation()`（`155-212`）记录 `preSimSnapshot` → `client.ts:130-167` `POST /api/game/{sid}/simulate` + `getReader()` 行解析。
3. `routers/game.py:111-135`：校验 → 取 `pending` 并清空（`130-131`）→ `total_units=1, unit_days=30, scale=1.0`（`133-135`）。
4. `game.py:140-149`：分配动作；`generate_events=True`；`game.py:157-168` 调 `ai_service.generate_turn_events`（`ai_service.py:704-758`）→ `chat()`（`268-275`）→ 非 socle 走 `_chat_completions`（`225-231`）→ `_parse_events_json`（`761-791`）。
5. `game.py:184-198`：对动作调 `ai_service.process_player_action`（`ai_service.py:446-600`）→ `chat()` → `_parse_action_json`（`622-701`）。
6. `game.py:219-220` → `game_engine.apply_simulation_unit`（`321-376`）：时间（`332-340`）→ 世界事件（`343-365`）→ `apply_action_result_to_session`（`212-318`）→ `_fire_pending_consequences`（`745-771`）→ `_check_stability_crisis`（`774-797`）→ `_progress_war_invasions`（`929-1067`）→ `_apply_treaty_effects`（`561-577`）→ `_simulate_economic_tick`（`712-742`）→ `_save_session`（`375-376`）。
7. `game.py:231-249`：若 `turn % 3 == 0` → `ai_service.update_dynamic_brief`（`924-957`）→ 写回 `country_states[player]["dynamic_brief"]` → `_save_session`。
8. `game.py:254-269`：SSE 推 `month_start` / `world_event` / `action_result` / `domestic_event` / `poi_added`；前端 `Game.tsx:184-197, 560-709` 累积并渲染。
9. `game.py:271-273`：`_save_snapshot`（`game_engine.py:42-52`）+ `done`；前端 `Game.tsx:200-205` `refreshState()` → `client.ts:44-45` `GET /api/game/{sid}` → `game_engine.get_game_state`（`120-175`）→ `merge_country`（`675-699`）→ 更新地图（`WorldMap.tsx:379-430`）、Dashboard（`CountryDashboard.tsx`）、回合 diff（`Game.tsx:431-558`）。

**链 2：单国外交一轮**

`DiplomacyPanel.tsx:89-160` `sendMessage()` → `streamDiplomacy`（`client.ts:204-246`）→ `POST /api/diplomacy/{sid}/message`（`routers/diplomacy.py:14-212`）→ 取 `history = get_diplomatic_history_with`（`game_engine.py:480-492`）→ `get_country_response`（`ai_service.py:291-339`）流式 chunk（SSE `{chunk, sender_id}`）→ 存 `DiplomaticMessage`（`game_engine.py:384-390`）→ `analyze_diplomatic_exchange`（`ai_service.py:847-883`）→ `_parse_diplomatic_effect`（`886-921`）→ `apply_diplomatic_effects`（`game_engine.py:580-639`，写关系/经济/事件/条约并保存）→ SSE `done` 附 `game_effect` → 前端 `DiplomaticEffectBadge`（`DiplomacyPanel.tsx:23-42, 148-158`）与 `refreshState()`。

**链 3：快照恢复**

`Game.tsx:96-114` `restoreSnapshot(turn)` → `client.ts:60-61` `POST /api/game/{sid}/restore/{turn}` → `routers/game.py:295-301` → `game_engine.restore_snapshot`（`433-443`）读 `sessions/<sid>/turn_{turn:05d}.json` → `GameSession(**data)` → 覆盖 `_sessions[sid]` → `_save_session` 回写主档 → 前端 `loadGame` 重拉全量状态。

---

## E. 证据锚点索引（符号 + `路径:行号`，50 条）

| # | 锚点 | 符号/要点 |
|---|---|---|
| 1 | `backend/app/services/game_engine.py:11` | `SESSIONS_DIR`（硬编码路径，忽略 `config.sessions_dir`） |
| 2 | `backend/app/services/game_engine.py:12` | `MAX_SNAPSHOTS = 10` |
| 3 | `backend/app/services/game_engine.py:27-34` | `_atomic_write`（临时文件 + `os.replace`） |
| 4 | `backend/app/services/game_engine.py:42-52` | `_save_snapshot`（命名、清理旧快照） |
| 5 | `backend/app/services/game_engine.py:66-108` | `create_session`（`country_states` 初始化、初始事件、首快照） |
| 6 | `backend/app/services/game_engine.py:120-175` | `get_game_state`（合并、动态国家 overlay、读窗口） |
| 7 | `backend/app/services/game_engine.py:212-318` | `apply_action_result_to_session`（动作增量与钳制、POI、future_events） |
| 8 | `backend/app/services/game_engine.py:321-376` | `apply_simulation_unit`（9 阶段） |
| 9 | `backend/app/services/game_engine.py:332-340` | 30 天月历推进 |
| 10 | `backend/app/services/game_engine.py:433-443` | `restore_snapshot` |
| 11 | `backend/app/services/game_engine.py:495-506` | `add_treaty` 去重 |
| 12 | `backend/app/services/game_engine.py:528-558` | `_apply_economy_delta`（乘法作用于 gdp/人均/增长率） |
| 13 | `backend/app/services/game_engine.py:561-577` | `_apply_treaty_effects` |
| 14 | `backend/app/services/game_engine.py:580-639` | `apply_diplomatic_effects`（双向关系、裁判效果、条约枚举 624-625） |
| 15 | `backend/app/services/game_engine.py:675-699` | `merge_country` |
| 16 | `backend/app/services/game_engine.py:702-709` | `_apply_relation_changes`（只校验源国） |
| 17 | `backend/app/services/game_engine.py:712-742` | `_simulate_economic_tick`（季度复利与 `last_gdp_update_turn`） |
| 18 | `backend/app/services/game_engine.py:745-771` | `_fire_pending_consequences` |
| 19 | `backend/app/services/game_engine.py:774-797` | `_check_stability_crisis`（60% 触发） |
| 20 | `backend/app/services/game_engine.py:811-822` | `_get_military_power` |
| 21 | `backend/app/services/game_engine.py:825-868` | `_trigger_alliance_defense` |
| 22 | `backend/app/services/game_engine.py:881-885` | `_war_state`（`"A|B"` key） |
| 23 | `backend/app/services/game_engine.py:888-896` | `_apply_war_attrition` |
| 24 | `backend/app/services/game_engine.py:899-926` | `_end_war` |
| 25 | `backend/app/services/game_engine.py:929-1067` | `_progress_war_invasions` |
| 26 | `backend/app/services/game_engine.py:1077-1095` | `occupy_region`（"MJ manually occupies"） |
| 27 | `backend/app/services/game_engine.py:1110-1247` | `declare_region_independent` |
| 28 | `backend/app/services/game_engine.py:1250-1263` | `reunify_region` |
| 29 | `backend/app/services/ai_service.py:11` | `_memory`（进程内响应链记忆） |
| 30 | `backend/app/services/ai_service.py:14` | `DEFAULT_SOCLE_MODEL = "qwen3-235b-a22b-instruct-2507"` |
| 31 | `backend/app/services/ai_service.py:48-64` | `_build_nation_context` |
| 32 | `backend/app/services/ai_service.py:67-72` | `_poi_coordinates`（随机抖动） |
| 33 | `backend/app/services/ai_service.py:148-170` | `_build_responses_kwargs`（`[CONTEXTE]/[MESSAGE]`） |
| 34 | `backend/app/services/ai_service.py:173-185` | `_chat_responses`（`previous_response_id`） |
| 35 | `backend/app/services/ai_service.py:225-231` | `_chat_completions` |
| 36 | `backend/app/services/ai_service.py:272-274` | 注释：Socle Chat Completions 服务端 `tools` bug |
| 37 | `backend/app/services/ai_service.py:291-339` | `get_country_response` |
| 38 | `backend/app/services/ai_service.py:327-329` | 外交历史 `[-6:]` |
| 39 | `backend/app/services/ai_service.py:446-600` | `process_player_action`（规则说明书 prompt） |
| 40 | `backend/app/services/ai_service.py:459-462` | 仅取前 12 国稳定度 |
| 41 | `backend/app/services/ai_service.py:603-619` | `_normalize_action_data` |
| 42 | `backend/app/services/ai_service.py:622-701` | `_parse_action_json` |
| 43 | `backend/app/services/ai_service.py:704-758` | `generate_turn_events`（`world_state` 未用） |
| 44 | `backend/app/services/ai_service.py:761-791` | `_parse_events_json` |
| 45 | `backend/app/services/ai_service.py:847-883` | `analyze_diplomatic_exchange`（`agreement_type` 枚举 868） |
| 46 | `backend/app/services/ai_service.py:924-957` | `update_dynamic_brief` |
| 47 | `backend/app/services/ai_service.py:960-972` | `_relation_label`（70/30/-10/-50） |
| 48 | `backend/app/routers/game.py:34-71` | `submit_action`（旧路径，dict 传 str） |
| 49 | `backend/app/routers/game.py:111-275` | `simulate` SSE 主循环（`140-149, 231-249, 271-273`） |
| 50 | `backend/app/routers/game.py:278-284` | `end_turn` 兼容壳 |
| 51 | `backend/app/routers/diplomacy.py:37-152` | 群聊分支（`random.sample` 64） |
| 52 | `backend/app/routers/diplomacy.py:167-210` | 单国分支（回复→裁判→效果） |
| 53 | `backend/app/routers/advisor.py:53-65` | 固定法语简报问题 |
| 54 | `backend/app/routers/maps.py:17-21, 24-60` | UUID 守卫、上传校验与属性探测 |
| 55 | `backend/app/routers/regions.py:39-70` | 占领/解放/独立/统一端点 |
| 56 | `backend/app/models/game.py:16-28, 37-43, 85-94, 103-126, 138-152` | `WorldEvent/ActionResult/PendingConsequence/GameSession/SimulateRequest` |
| 57 | `backend/app/models/country.py:5-10, 34-54, 57-66` | `CountryNationalStats/Country/CountryState` |
| 58 | `backend/app/models/scenario.py:23-36` | `Scenario` |
| 59 | `backend/app/data/regions.py:12, 43-59` | `SUPPORTED_COUNTRIES`、`generate_country_id` |
| 60 | `backend/app/services/scenario_loader.py:17-30, 60-79` | `load_scenario` 缓存、保存/删除自定义场景 |
| 61 | `backend/app/dependencies.py:7-29` | `AiConfig` 与 header 读取 |
| 62 | `backend/app/config.py:5-27` | `Settings`（`PAX_` 前缀，默认 socle） |
| 63 | `backend/app/main.py:6-35` | FastAPI 路由挂载与 `/api/health` |
| 64 | `scripts/gen_country_data.py:70-77, 107-131` | 部门分档、装备公式 |
| 65 | `scripts/gen_galaxy_maps.py:23, 36-75, 97-134` | 固定种子、wedge、场景多边形列表 |
| 66 | `frontend/src/pages/Game.tsx:122-128, 130-135, 155-212, 214-220, 431-558, 560-709` | 时长、入队、模拟、暂停、回合 diff、日志 |
| 67 | `frontend/src/components/Map/WorldMap.tsx:14-15, 321-333, 379-430, 446-452, 465-524, 569-600, 654-671` | CDN 底图、色阶、着色、投影、自定义地图、ADM1、POI |
| 68 | `frontend/src/components/Dashboard/CountryDashboard.tsx:54-60, 250, 316, 328-354` | 关系徽章、GDP 展示乘 modifier、军力展示、装备列表 |
| 69 | `frontend/src/components/Diplomacy/DiplomacyPanel.tsx:23-42, 64-160, 288-344` | 效果徽章、SSE 消息、虚拟群组 Country |
| 70 | `frontend/src/components/Regions/RegionPanel.tsx:8, 38-88, 107-112` | `SUPPORTED_IDS`、操作、战争提示 |
| 71 | `frontend/src/components/UI/SettingsModal.tsx:5-23, 66-82, 214-223` | 预设/语言、保存、本地无记忆提示 |
| 72 | `frontend/src/pages/ScenarioEditor.tsx:117-145, 236-271, 450-565` | ID 探测、上传、slugify、保存载荷 |
| 73 | `frontend/src/api/client.ts:7-26, 130-202, 204-246` | 请求头、SSE 行解析、外交流 |
| 74 | `frontend/src/store/settingsStore.ts:27-42` | persist `pax-api-settings` |
| 75 | `README.md:14-26, 75`；`.env.example:3`；`.gitignore:26` | 文档漂移与卫生问题 |

---

## F. 术语 / 枚举速查

| 术语/枚举 | 取值/含义 | 出处 |
|---|---|---|
| `provider` | `socle`（Responses API + agent + 记忆） / `ollama` / `deepseek` / `textgen`；仅 `socle` 特殊 | `dependencies.py:12`、`ai_service.py:79-80` |
| `WorldEvent.type` | `diplomatic / economic / military / humanitarian / political / natural / reaction / consequence / general` | `models/game.py:27`、`ai_service.py:769` |
| `DomesticEvent.type` | `protest / rally / scandal / economic / military / infrastructure / social / cultural`（模型注释还有 `internal`） | `ai_service.py:497, 562-569`、`models/game.py:55` |
| `MapPOI.type` | `university / military_base / factory / hospital / parliament / port / dam / research_center / monument / embassy / airport / nuclear_plant / cultural_center / stadium` | `models/game.py:65`、`ai_service.py:574` |
| `Treaty.type` | 提示词：`trade / military / diplomatic / cultural / humanitarian`；引擎判断：`commercial / diplomatique / militaire`；模型注释法语五类 | `ai_service.py:868`、`game_engine.py:624-625`、`models/game.py:75` |
| 装备键（地球） | `chars_combat / avions_chasse / navires_guerre / sous_marins / helicopteres / artillerie / drones` | `ai_service.py:510-518`、`CountryDashboard.tsx:151-159` |
| 装备键（题材） | 星战：`destroyers_stellaires / chasseurs_TIE / stormtroopers / marcheurs_AT_AT`；战锤：`titan_engines / star_ships / astartes_chapters / guard_regiments` | `starwars.json`、`warhammer40k.json` |
| 战略指数 | `sovereignty`（主权）/ `food_autonomy`（粮食自给）/ `energy_autonomy`（能源自给）/ `economic_independence`（经济独立）/ `security`（国内安全） | `models/country.py:5-10` |
| 经济部门键 | `agriculture / industrie / services`（法语拼写） | `models/country.py:23`、`gen_country_data.py:166-170` |
| `region_state` 子键 | `occupied{adm1_code: {occupied_by, country_id, region_name}}`；`independent{adm1_code: {country_id, parent_id, region_name, since_year}}`；`wars{"A|B": {months, control_loss}}` | `game_engine.py:802-808, 881-885, 1013-1017, 1226-1231` |
| `map_style` | `modern` / `custom` | `models/scenario.py:29` |
| 自定义地图属性探测顺序 | `id, ID, code, CODE, key, KEY, ref, REF, name, NAME, label, LABEL`；特殊 `_feature_id` | `ScenarioEditor.tsx:117, 123-131` |
| 群组伪 ID | `group:<alliance_id>` 或 `group:<custom_group_id>` | `routers/diplomacy.py:35`、`DiplomacyPanel.tsx:289, 330` |
| 关系文字标签（后端） | ≥70 allied / ≥30 friendly / ≥-10 neutral / ≥-50 hostile / 其余 enemy（法语同阈值） | `ai_service.py:960-972` |
| 关系色阶（前端） | ≥60 绿 / ≥20 浅绿 / ≥-20 灰 / ≥-60 橙 / 其余红 | `WorldMap.tsx:321-327` |
| 稳定度色阶（前端） | ≥70 `#1d4ed8` / ≥40 `#2563eb` / 其余 `#1e40af` | `WorldMap.tsx:329-333` |
| `SimulateRequest` | `months`（≥1 默认）或 `weeks`（>0 时周模式优先） | `models/game.py:138-152` |
| `MAX_SNAPSHOTS` | 10 | `game_engine.py:12` |
| `DEFAULT_SOCLE_MODEL` | `qwen3-235b-a22b-instruct-2507` | `ai_service.py:14` |
| `AGENT_NAME` | `MJ Phos`；socle agent 名 `{session_id}-MJPhos` | `ai_service.py:13, 99-100` |

---

## G. 未验证项与待核验清单

| 编号 | 待核验项 | 当前依据 | 验证方法（若可运行） |
|---|---|---|---|
| G1 | `POST /api/game/{sid}/action` 在 pydantic v2 下是否必然 422/500 | `routers/game.py:64-70` 把 dict 传给 `ActionResult.consequences: str`；`requirements.txt` 为 `pydantic>=2.5.0` | 构造调用或单测 `ActionResult(action="x", consequences={...})` |
| G2 | 正常游玩下战争是否完全不可达 | `at_war_with` 唯一写入 `game_engine.py:852-856`，需既有战争对 | 检查所有入口/前端是否有隐藏入口（已 grep 无） |
| G3 | 周模式 STOP 后主档与快照是否不一致 | 主档每单元保存 `game_engine.py:376`；快照仅在结束 `routers/game.py:271` | 发起 1 年周模式模拟，第 5 单元断开后比较两文件 |
| G4 | SSE 帧跨 `reader.read()` 分片是否丢事件 | `client.ts:147-161` 无行缓冲 | 用节流代理/大 payload 复现 |
| G5 | 默认世界地图在离线环境是否空白 | `WorldMap.tsx:14` 指向 jsdelivr CDN | 断网打开页面观察国家层 |
| G6 | `economy_modifier` 是否真的对 GDP 无影响 | 仅 `CountryDashboard.tsx:250` 展示与 `game_engine.py:1138` 继承读取；tick 不读 | 签商业条约（需先修枚举）前后对比 `country_states[cid].gdp` 增速 |
| G7 | 枚举错配（`trade` vs `commercial`）在实际模型输出中的命中率 | 提示词 `ai_service.py:868` 与引擎 `game_engine.py:624-625` 不一致 | 跑真实模型记录 `agreement_type` 分布 |
| G8 | `_check_stability_crisis` 触发概率是否 60% | `if random.random() > 0.6: return` | 统计 10k 次调用 |
| G9 | 月度周模式日期漂移的确切序列 | `turn_00001..00004.json` 日期为 1/1、1/8、2/8、2/15，与简单 +7/30 规则存在 2 天出入（可能旧版本代码不同） | 用当前代码从 2016-01-01 连跑 8 个周单元打印日期 |
| G10 | 独立国家 `national_stats` 缺 `security` 是否导致读取异常 | `game_engine.py:1184-1189` 缺键；`CountryNationalStats` 默认 50 | 触发 declare_independence 后查看 merge 输出与 UI |
| G11 | 群聊 `group:` 伪国家在外交历史/状态刷新后的渲染 | `DiplomacyPanel.tsx:64-87` 从 `diplomatic_history` 重建 | 实际多成员对话后切页重进 |
| G12 | `scenario_loader` 读取 `scenario_id` 是否存在路径穿越 | `scenario_loader.py:22` 直接拼接 | 传 `../../x` 测试（本地单人工具风险低） |
| G13 | `gen_galaxy_maps.py` 多边形是否存在自交/重叠导致填充异常 | wedge/ring/disc/blob 叠加绘制（`103-112` 注释） | 用 d3-geo 渲染检查或几何库 |
| G14 | `merge_country` 对动态国家的 `sectors/equipment` 覆盖路径 | 动态国家走 `get_game_state` 单独 overlay（`game_engine.py:136-152`），不完全等同 `merge_country` | 新建独立国家后检查装备/国家面板 |
| G15 | `generate_turn_events` 的 `recent_actions` 在 simulate 中的取值 | `routers/game.py:150-154` 取 `session.pending_actions`（已清空）+ 上一条 `action_history`（simulate 不写 action_history，可能恒空） | 打印日志或跑 2 轮模拟检查 `latest_actions` 是否进入 prompt |
| G16 | 本地模型（Ollama/TextGen）实际输出与 7B 建议 | README/Docs 仅声明；未接真实模型 | 接 `llama3.2` 等跑 5 个行动与 5 次外交，统计 JSON 合法率 |
| G17 | 前端 `Game.tsx:442-444` 条约计数公式 | 把 `t.year` 与 `preSimSnapshot.turn` 比较 | 观察回合 diff 卡片 |
| G18 | `.gitignore:26` `apikeyforclaude` 的来历 | 仅见该行文本 | 与作者确认/检查仓库历史（仅 1 提交） |
| G19 | 数据对称化/悬空键修正对玩法的影响 | 实测 714 不对称、38 悬空 | 写脚本对称化后对比 AI 外交行为 |
| G20 | `run` 全流程所需环境 | `requirements.txt`、`package.json`、`docker-compose.yml` | 按 README `make up` 启动（本调研按纪律未执行） |

---

> 本附录约 4,600 中文字（下限 ≥4,000）；所有锚点均为 `repos/29-phos` 当前 commit 实测行号；代码片段均为转述/精简伪代码，非原文逐字复制 >30 行。

---

## H. 白话解读与施工提示（便于快速消化）

**这个项目到底在做什么。** Phos 把"国家"当成一张可以加减的数值表：稳定度、与每个国家的关系分、国内生产总值、军力等级、五项战略指数和一批装备数量。玩家写一句自然语言决策，比如"与中国签署贸易协定"或"把军费提高到国内生产总值的百分之四"，后端把它交给大模型，让模型填一张固定格式的表格：叙事文本、对哪些国家的关系加多少分、稳定度变化多少、经济损失百分之几、会冒出哪些国内事件、要不要在地图上新增一个设施、几个月后还会发生什么。填完之后，Python 引擎逐项检查数值是否超范围，超过就截断，然后把变化写进会话状态，推进日历，跑一遍战争、条约、经济复利等固定规则，最后把整份状态存成一份中等大小的 JSON 文件，同时保留最近十份按回合命名的快照。前端用一张世界地图、一个国家面板、一个新闻列表和一个聊天框把这些数值和文本展示出来。

**它做得好的地方。** 第一，边界清楚：大模型永远只输出"增量"和"文本"，真正改状态的是 Python 函数，而且解析层和结算层各做一次范围截断，这保证了即便模型胡说，系统也不会崩坏。第二，记忆有层次：每个国家有一份离线写好的史实要点，另外玩家自己的国家每三个回合由模型把最近发生的事压缩成几条摘要，之后所有提示词都会把这两段话拼在最前面，既省上下文又让角色显得"记得最近发生了什么"。第三，外交做成了两步：先让角色模型按人设流利地回应，再让另一个"裁判"模型冷静判断有没有达成协议、关系该加几分、经济该变多少，避免让演员兼任记分员。第四，世界可以换皮：只要提供一个场景 JSON，再上传一张地理数据文件并把多边形指派给阵营，同一套代码就能跑二零一六年现实世界、星球大战或者战锤四十 K，不需要改程序。第五，战争模型写得很细：不是一次性比大小，而是每月双方都掉稳定度和经济，按军力加权决定谁进攻，按比例概率决定是否成功，拖得越久越疲劳，每次只占一个行政区或者推进一段控制百分比，还带同盟防御条款。第六，存档采用先写临时文件再原子替换的做法，不容易写坏，还保留最近十份回合快照供玩家后悔。

**它做得不够的地方。** 最严重的是"半成品入口"：战争规则虽然完整，但整个程序没有任何地方把两个国家真正设为交战状态，大模型输出的表格里也没有宣战这一栏，所以正常游玩时战争系统永远不会启动；类似的还有制裁名单和活跃事件列表，只有字段没有写入。其次是提示词和规则各自维护：裁判提示词让模型填"贸易、军事、外交"这样的英文类型，引擎却按"商业、法语军事、法语外交"来判断奖励，结果条约虽然签了，每月奖励永远是零。第三是上下文太吝啬：每月生成世界事件的函数虽然后端把整个世界状态传了进去，提示词里却完全没用，行动裁定也只把前十二个国家的稳定度塞给模型，模型看不到当前谁在打仗、谁和谁关系紧张，生成的事件容易和现状矛盾。第四是数据本身有毛病：一千五百多条关系记录里有将近一半只有单向，三十八条指向根本不存在的国家代码，十三个小岛国没有史实要点，所有国家都没有外交性格描述。第五是数值系统里很多字段只用来展示：装备数量不参与战力计算，通货膨胀、失业率、债务、部门占比从不变化，所谓"经济修正"只在界面上乘一下，并不影响真正的经济季度增长。第六是接口层的小问题：旧的行动接口把字典塞进字符串字段，在当前的模型校验库版本下必然报错；前端读取流式数据时不处理被拆到两次网络读取里的半行，极端情况下会悄悄丢事件。第七是日历把每个月都当成三十天，选周模式时日期会慢慢漂移，而且有些规则忘了按周缩放，导致战争损耗被放大。最后是工程卫生：仓库里带着作者的本地演示存档和一条疑似密钥文件名的忽略规则，文档里写的国家数也落后于数据。

**如果要迁移到自研的上帝模拟或世界模拟项目。** 建议原样保留"增量表格加双层截断"的约定、"延迟后果队列"、"静态要点加动态摘要"的记忆办法、"表演与裁判分开"的外交流程、"场景加地理文件加领地映射"的数据驱动方案，以及"原子写加有限快照"的存档做法；同时一定要补齐四件事：让每个宣称存在的状态都有明确的写入入口和端到端测试；让提示词里的枚举和范围从代码常量生成，而不是手写两份；把与当前局势相关的国家、战争、关系、待发生后果按相关性塞进模型上下文并设预算；给离线世界数据加外键、对称性、覆盖率和范围检查。这样既保留了该项目"写一句话就能推动历史"的轻量魅力，又不会掉进它已经踩过的坑。

**阅读顺序建议。** 先读 `REPORT.md` 的第十五章十个自测题，建立整体心智模型；再读 `ESSENCE.md` 的十四条精华，挑出可以直接复用的模式；动手设计时对照本附录 A 至 F 节填写自己的字段表、常量表与伪代码；最后把 `notes/` 下四篇决策笔记当作评审清单，尤其是那篇被否路线，逐条问自己的方案是否也会犯同样的错。
