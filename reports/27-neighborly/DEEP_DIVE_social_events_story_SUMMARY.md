# DEEP_DIVE_social_events_story_SUMMARY

**范围**：Neighborly 2.5.0 的 LifeEvent、角色/关系状态、社会规则与地点聚落、定义编译、叙事与 Story Sifting 评估。正文约 1.77 万中文字，锚点均核对源码，详见 `DEEP_DIVE_social_events_story.md`。

## 摘要

项目不存在 `LifeEventManager`/`LifeEventResolution`/`thought`/`intention`/`goal`/TOML 内容定义。"AI"即 `LifeEventSystem`：每月对每个活跃角色遍历 17 个 `LifeEvent`，`P=(base+Σ正考虑项)/(1+正项数)`（0 否决、负项忽略，base 默认 0.5），`P≥0.5` 的候选按 P 加权抽签、必执行恰好一个；无候选则无事发生。角色只有 9 个 stat、traits、Occupation/Unemployed、Pregnant、常去地点，无需求/情绪/目标/日程。关系=每条有向边一个 GameObject（5 stat+关系 trait+SocialRules），只失活不销毁。定义=JSON/YAML→Pydantic v2。故事=事件史+`str(event)`，无 Story Sifting，但有事件总线/空系统组/SQL 导出三个挂点。

## 10 条核心发现

1. 概率公式 `P=(base+Σ正项)/(1+#正项)`，`==0` 否决、`<0` 忽略（`life_event.py:288-318`）；阈值是硬门，过线按权重抽签后必执行（`systems.py:795-835`）。
2. `interaction_boost=max(1.0, score/10)` 恒 1.0 → 被动漂移恒 0.10，`interaction_score` 对行为零影响（`systems.py:633-666`），主报告/ESSENCE 有误。
3. `UpdateFrequentedLocationSystem` 绕过双向 helper，`FrequentedBy` 只有雇员/店主 → 初见只能遇员工；常去地点满 4 个后永久冻结（`systems.py:538-569`）。
4. `JobRole.check_requirements` 写成 `all([req(o)]…)` 恒 True，且 `requirements=[]` 硬编码 → 职位资格全放行（`business.py:308-310`、`defaults.py:760`）。
5. `LifeEventMeta` 读 `"considerations"`（少下划线）继承失效；`AddSocialRule.apply` 丢 `is_outgoing`；`remove_social_rule` 误调 `add_rule`（`life_event.py:208`、`effects.py:216-222`、`helpers/relationship.py:206`）。
6. `Death` 的 `DepartSettlement(...,"death in family")` 漏 `.dispatch()`；`DepartDueToUnemployment` 无 life_stage/失业守卫 → 儿童可因"失业"离村；`StartDating` 对已婚者仅 0.05 惩罚 + `GetMarried` 不查对方配偶 → 重婚路径。
7. fertility=`round(uniform(0,1))` 只有 0/1 且年龄只创建时缩放；`GetDivorced/BreakUp` 概率=0.75−0.5r（仅 r≤0.5 过线，主报告"恒成立"算错）。
8. `PromotedToBusinessOwner` 的 boss/employee 方向与 `StartANewJob` 相反；`LeaveJob` 店主分支不关店 → 僵尸企业；`Death` 不触发 `BusinessClosedEvent`。
9. 定义层：`extends/variants` 零用例且无环检测；Pydantic 默认 `extra="ignore"`；`character_types.with_tags` 被重复 `elif` 跳过；`with_id` 覆盖字段被忽略；`inheritance_chance_*` 无人读。
10. 叙事层缺 payload/文本/父事件/个人史（搬家、离村、失业、怀孕、被暗恋不入个人史）；`event_id` 构造即分配（稀疏非执行序）。推荐挂点：`on_any_event` 采集 ledger + `LateUpdateSystems` 在线 sifting + `create_sql_db` 事后分析。
