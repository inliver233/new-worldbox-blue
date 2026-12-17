# 27-neighborly 二次深挖：LifeEvent、关系图、社会规则与叙事筛选

> **定位**：本文是对 `reports/27-neighborly/` 主报告（REPORT.md / APPENDIX.md / ESSENCE.md 等）的子系统级补充，主题为「社会事件 × 角色状态 × 关系/社会规则 × 定义驱动 × 涌现叙事」。所有锚点均相对仓库根 `repos/27-neighborly/`，行号以 2.5.0 快照（`src/neighborly/__version__.py:2`，`VERSION = "2.5.0"`）为准。凡属推断均标 `[推断]`；凡与主报告或官方文档不一致处均标 **复核**。
>
> **术语对齐（任务书符号 → 2.5.0 真实符号）**：任务书提到的 `LifeEventManager`、`LifeEventResolution`、`thought`/`intention`/`goal`/`career` 类组件、以及 TOML 内容定义，在 Neighborly 2.5.0 中**均不存在**（已全量 grep 验证）。对应实存机制为：`LifeEventSystem`（月步执行器，`src/neighborly/systems.py:782-835`）+ `LifeEventLibrary`（事件类型注册表，`src/neighborly/libraries.py:286-302`）+ `EventManager`（通用同步事件总线，`src/neighborly/ecs.py:1102-1180`）+ `LifeEvent` 实例自带的 `instantiate()` / `get_probability()` / `dispatch()` 三段式（`src/neighborly/life_event.py:223-348`）；「角色内部状态」实存为 `Stats` / `Traits` / `Skills` / `Occupation` / `Pregnant` / `FrequentedLocations`；定义加载为 JSON/YAML → Pydantic v2。本文按真实符号展开，不虚构不存在的类。

---

## 0. 结论速览（先读这一节）

1. **Neighborly 的"AI"就是每月一次的全角色事件抽签**：`LifeEventSystem` 对每个 `(Character, Active)` 遍历 `LifeEventLibrary` 中登记的 17 个 `LifeEvent` 类型，各自 `instantiate(subject)` 出候选，算出 `get_probability()`，**只保留 ≥ 0.5 的候选**，再按概率值做加权有放回抽签（`rng.choices(..., weights=..., k=1)`）**必然执行恰好一个**事件。没有任何候选时**什么都不发生**，没有 idle/兜底事件（`systems.py:782-835`）。
2. **概率公式是"基准值 + 正项均值，0 否决，负项忽略"**：`P = (base_probability + Σ max(考虑项, 0)) / (1 + #正考虑项)`，其中 `== 0.0` 的考虑项立刻把整体置 0 并 `break`，`< 0` 视为"不适用"、既不加也不除（`life_event.py:288-318`）。**阈值 0.5 是门控而不是掷骰**：候选过线后 100% 会执行某事，概率值只决定"多个候选时谁被抽中"。
3. **"事件 = 数据定义 + instantiate 构造器 + 若干 consideration 纯函数 + execute 副作用 + `__str__` 文本"**；17 个已注册随机事件中 16 个有文本模板；`__str__` 直接产出英文句子，是项目全部"叙事输出"的来源（无自然语言生成管线）。角色名经 `GameObject.name` setter 强制带 `(uid)` 后缀（`ecs.py:297-300`），所以叙事文本形如 `"John Smith(42) started a new job ..."`。
4. **关系图不是图结构，而是"每对角色一个独立 GameObject"**：`Relationship(owner, target)` 组件 + `Stats`（reputation/romance/compatibility/romantic_compatibility/interaction_score）+ `SocialRules` + `Traits`；有向边由 `Relationship.owner→target` 表达，**成对存在**（A→B 与 B→A 是两个 GameObject）。`Relationships` 组件只存 `dict[GameObject, GameObject]` 的 `_outgoing`/`_incoming` 索引（`components/relationship.py:65-251`、`helpers/relationship.py:18-71`）。
5. **关系只有"被动漂移"没有"自然衰减"**：`PassiveReputationChange`/`PassiveRomanceChange` 每月按 0.10 的固定概率触发，触发时 `reputation.base_value += compatibility.value`（或 `romance.base_value += romantic_compatibility.value`）。**复核主报告**：`interaction_boost = max(1.0, interaction_score.value / 10.0)`，而 `interaction_score` 被 `bounds=(0,10)` 钳制，此式恒等于 1.0，`final_chance` 恒为 0.10 → `interaction_score` 对漂移**没有任何影响**（`systems.py:633-639, 660-666`；`helpers/relationship.py:46-50`）。
6. **发现 4 个主报告未收录的"机制级"缺陷**（详见 §8）：① `LifeEventMeta._detect_considerations` 读错属性名（`"considerations"` vs `"_considerations"`），**consideration 继承不生效**（`life_event.py:208,220`）；② `JobRole.check_requirements` 写成 `all([req(gameobject)] for req in self.requirements)`，把布尔包进单元素列表，**恒为 True**（`components/business.py:308-310`）；③ `UpdateFrequentedLocationSystem` 直接 `frequented_locations.add_location(location)` 绕过了同时写对方 `FrequentedBy` 的 helper，**地点侧 `FrequentedBy` 只有雇员/店主**，`MeetNewPeopleSystem` 的候选池严重失真（`systems.py:561-569` vs `helpers/location.py:9-20`）；④ `DefaultDistrictDef.initialize_character_spawn_table` 第二个 `elif entry.with_id:` 应为 `with_tags`，**带 `with_tags` 的 character_types 被静默跳过**（`defs/defaults.py:241-269`，重复行在 252）。
7. **"故事"= `str(event)` + 个人事件史 + 全局事件史**。每个角色有 `PersonalEventHistory`（仅记录 `EventRole.log_event=True` 的角色），全局 `GlobalEventHistory` 是 `dict[event_id, LifeEvent]`；`event_id` 在**构造候选时**就分配（`ecs.py:170-172`），被丢弃的候选也消耗 ID，因此 ID 稀疏且不等于执行顺序。`LifeEvent.to_dict()`/事件导出**丢弃 `_data` 与文本**（`life_event.py:333-339`、`data_analysis.py:128-178`）。
8. **项目没有任何 Story Sifting / 故事筛选 / 事件查询 DSL**（全仓 grep `sift` 仅命中 `CHANGELOG.md:336` 的旧 0.9.4 描述）。若要加 sifting，作者已经预留了三处"零调用"扩展点：`EventManager.on_any_event` / `on_event`（精确类型匹配，`ecs.py:1127-1174`）、`EventConsiderations` 外部考虑项注册表（`life_event.py:389-441`）、空的 `DataCollectionSystems` / `LateUpdateSystems` 系统组（`simulation.py:151-155`）。最省事的挂载点是**事后 SQL/Polars 层（`create_sql_db`）**，最完整的挂载点是**事件总线监听器 + 结构化 payload**（§5 给出七种挂点对比与推荐架构）。
9. **定义系统是"扁平 JSON + Pydantic v2"，没有 TOML，也没有模板继承的实际用例**：`ContentDefinition` 的 `extends`/`variants`/`tags` 编译逻辑存在于 `defs/definition_compiler.py:26-118`，但 `tests/data/*.json` 与默认内容**零使用**；Pydantic 默认 `extra="ignore"`，拼错字段名被静默丢弃；`variants`、`TraitDef.effects` 的 `default_factory=dict` 类型错误（`base_types.py:40,238`）。
10. **`traits.json` 是真正的"行为数据库"**：51 条定义（50 traits + `human` species），其中 16 条带 `AddSocialRule`、53 条 `StatBuff`、1 条 `AddLocationPreference`；`inheritance_chance_single/both` 字段被 30 条 trait 使用但**代码从不读取**（无遗传）；`simulation._init_traits` 程序化注册 20 个关系 trait 与 JSON 有 11 个 id 重叠，JSON 后加载覆盖同名定义（`simulation.py:263-463`、`plugins/data/traits.json`）。

---

## 1. LifeEvent 机制全解

### 1.1 类层次与注册

```
Event (ABC)                      ecs.py:160-207       event_id 分配、dispatch、__eq__、to_dict
  └─ LifeEvent                   life_event.py:223-348  roles/_data/timestamp/base_probability/execute/instantiate/get_probability/dispatch/__str__
       ├─ 17 个随机事件           plugins/default_events.py（load_plugin 1900-1919 注册）
       └─ 13 个结构性事件         events/defaults.py（不在 LifeEventLibrary 中）
```

- `Event.__slots__ = ("_world", "_event_id")`；构造时 `world.event_manager.get_next_event_id()` 自增分配 `event_id`（`ecs.py:164-172`）。`Event.__eq__` 按 `event_id` 比较，**与非 Event 比较直接 `raise TypeError`**（`ecs.py:193-196`）——把事件塞进 `set`/与其他对象混比会炸。
- `LifeEvent` 的元类 `LifeEventMeta`（`life_event.py:178-220`）在类创建时扫描本类 `__dict__`，把被 `@event_consideration` 包装的 `staticmethod` 收集进类属性 `_considerations`（tuple）。
- 事件类型注册：`register_life_event_type(sim, EventCls)`（`loaders.py:229-233`）→ `LifeEventLibrary`（`libraries.py:286-302`，底层为 `OrderedSet`，保持注册顺序）。`plugins/default_events.py:1900-1919` 依次注册 **17 个**：`StartANewJob, StartBusiness, StartDating, GetMarried, GetDivorced, BreakUp, GetPregnant, Retire, DepartDueToUnemployment, BecomeFriends, DissolveFriendship, BecomeEnemies, DissolveEnmity, FormCrush, TryFindOwnPlace, FiredFromJob, JobPromotion`。第 18 个类 `PromotedToBusinessOwner`（`default_events.py:1586-1682`）**故意不注册**，其 `instantiate` 恒返回 `None`（1636-1638），只在 `Retire.execute` 内部被直接构造并参与继任评分（888-928）。
- **复核主报告**：主报告称"结构性事件 `instantiate` 一律返回 None"。实际 `events/defaults.py` 中 `DepartSettlement.instantiate`（482-484）、`LeaveJob.instantiate`（406-410）、`LaidOffFromJob.instantiate`（~570）、`BusinessClosedEvent.instantiate`（~650）都**会返回实例**（带 Occupation/owner 前置检查），只是它们从未进 `LifeEventLibrary`，所以不会被抽签到。`Death.instantiate`、`BirthEvent`、`HaveChildEvent`、`ChangeResidenceEvent`、`JoinSettlementEvent`、四个 `Become*Event` 才是返回 `None`（`events/defaults.py:37-378`）。若第三方插件把这些类注册进 library，它们会立刻参与抽签（[推断] 可能引发连锁副作用，不建议）。

### 1.2 LifeEvent 实例契约

`LifeEvent.__init__(world, roles, **kwargs)`（`life_event.py:240-249`）：

- `_roles = EventRoleList(roles)`；`_data = kwargs`（任意附加 payload）；`_timestamp = SimDate.copy()`（**事件时间戳取"当前月"月初**，且是构造时候拷贝，候选到执行同一月内不变）。
- `EventRole`（`life_event.py:37-53`）是 `attrs.define` 类：`name: str`、`gameobject: GameObject`、`log_event: bool = False`。`EventRoleList`（56-156）支持同名多角色（`get_all("subject")` 返回 2 个角色，`GetMarried`/`HaveChildEvent`/`GetDivorced` 的第二个角色其实叫 `ex_spouse`，但 `GetPregnant` 的 `partner` 未设 `log_event`）。
- 抽象方法：`execute(self) -> None`（266-269，基类 `raise NotImplementedError`）、`__str__(self) -> str`（347-348，返回 `type(self).__name__`，**事件文本全靠子类覆写**）。
- 类方法 `instantiate(cls, subject, **kwargs) -> LifeEvent | None`（271-286）：基类返回 `None`；子类覆写负责"找对象/选目标角色"，选定后再 `return Cls(subject=..., partner=...)`。**注意**：`instantiate` 在构造候选时就做目标采样（如 `GetMarried` 随机挑一个 dating 对象、`JobPromotion` 随机挑一个更高职级）→ 这意味着候选构造本身消耗 RNG、也消耗 `event_id`（[推断] 同月多个事件抽签的顺序效应与 RNG 流被候选构造扰动）。

### 1.3 consideration 协议：装饰器、收集、外部注入与继承缺陷

定义方式（`plugins/default_events.py:60-69`）：

```python
@staticmethod
@event_consideration
def number_children_consideration(event: StartANewJob) -> float:
    ...
```

- 装饰器 `event_consideration(fn)` 返回 `_EventConsiderationWrapper(fn)`（`life_event.py:162-175`）；wrapper 实现 `__call__` 且保留 `__doc__` 等元数据。**装饰顺序必须是 `@staticmethod` 在外、`@event_consideration` 在内**：因为类创建时 `getattr(cls, name)` 会解开 `staticmethod` 得到 wrapper，wrapper 可调用；反过来写会拿到 `staticmethod` 对象而漏收集[推断，基于 204-217 的 `getattr`/`isinstance(entry, _EventConsiderationWrapper)` 检查]。
- `LifeEventMeta._detect_considerations`（`life_event.py:196-220`）：
  - 204-217 行扫 `cls.__dict__.items()`，收集本类为 `_EventConsiderationWrapper` 的属性；
  - 208 行 `for entry in getattr(base_class, "considerations", [])` —— **属性名少了下划线**（类里存的是 `_considerations`，220 行 `setattr(cls, "_considerations", tuple(considerations))`）。因此从父类/混入类继承 consideration 永远为空，**文档承诺的"考虑项可继承/复用"不成立**。副作用：不少事件把参数注解错写成别的类（如 `StartANewJob.life_stage_consideration(event: GetMarried)`、`BreakUp.romance_to_partner(event: StartDating)`、`DissolveFriendship` 的两个考虑项注解为 `BecomeFriends`），因为没有继承、没有运行时类型检查，完全靠"角色名恰好存在"才能跑，属于隐患。
- **外部挂载**：`EventConsiderations` resource（`life_event.py:389-441`）有 `add_consideration(event_type, fn)`、`get_event_considerations(event_type)`；`get_probability` 会把 `type(self)._considerations` 与外部列表**拼接后一起算**（293-300）。全仓 `add_consideration` **零调用**（死扩展点）；若外部注册，`get_event_considerations` 按事件类型的精确匹配（[推断] 子类注册到父类不会命中，因为键是 `type(self)`）。
- **错误传播**：`get_probability` 对 consideration 调用**无 try/except**，任一考虑项抛异常（如 `roles["partnership"]` 缺失、空集合 `rng.choice`、`normalized` 对无界 stat）会中断 `LifeEventSystem.on_update`，进而中断当月所有后续系统（[推断] 基于 `systems.py:806-818` 的裸循环）。这是运行时最脆弱的地方。

### 1.4 概率公式（均值 / 否决 / 负项忽略）

`LifeEvent.get_probability()` 原文（`life_event.py:288-318`，逻辑等价伪代码）：

```
cumulative = self.base_probability      # 类属性，默认 0.5 (life_event.py:226-228)
count = 1                               # 基准值本身算一项
for c in [*type(self)._considerations, *external]:
    s = c(self)
    if s > 0:   cumulative += s; count += 1
    elif s == 0.0: cumulative = 0.0; break        # 否决
    # s < 0：忽略，既不加也不计入分母
return cumulative / count
```

数学性质：

1. **范围**：`P ∈ [0, 1]` 取决于各考虑项是否在 [0,1] 内；代码**不做 clamp**——若某 consideration 返回 >1（如 `has_trait` 之类返回 2），P 可 >1；若 `base_probability > 1` 也会 >1（当前无此数据）。抽签权重可接受任意正数，但阈值判断会被 >1 的权重放大（[推断] 无实际例子，所有内置 consideration 返回值都 ≤1）。
2. **否决是严格的 `== 0.0`**：`0.0` 之所以特殊，是因为"不适用"用负数表示；作者把"明确不想让事件发生"编码成 0。`0.05` 这类小正数**不是**否决，只是把均值拉低。典型反例：`StartDating.partner_already_dating` 对"对方已有 dating 或 spouse"返回 `0.05`（`default_events.py:408-417`）而不是 0 → 仍可能发起三角关系（见 §1.7 算例与 §8）。
3. **基准值是一个虚拟考虑项**：分母 = 1 + 正项个数。新增一个"不适用返回 -1、适用返回 x"的可选考虑项，在适用时会稀释整体（多一个分母），这正是作者用 `-1` 表达可选的实现原理。
4. **阈值是硬门**：`EVENT_PROBABILITY_THRESHOLD = 0.5`（`systems.py:795`），`>= 0.5` 才进入候选；过线后**不再做一次 `rand() < P` 的二判**（`systems.py:834` 的 `# if rng.random() < chosen_event.get_probability():` 已被注释掉）。因此：
   - 每个活跃角色每月**至多发生 1 个随机事件**，若至少一个候选过线则**必然发生 1 个**；
   - 多个候选过线时，被选中概率 = `P_i / ΣP_j`；例如三个候选 P 分别为 0.5、0.7、1.0 → 选中率 22.7% / 31.8% / 45.5%；
   - 候选事件的 `instantiate` 内部目标采样（如 `GetMarried` 随机选 dating 对象）与 `get_probability` 的 RNG 无直接关系，但 `rng.shuffle`/`rng.choice` 消耗的是同一个 `random.Random` 资源（`simulation.py:122-146` 注册的共享 RNG），因此**候选构造顺序会影响 RNG 流**。
5. **同月多个事件之间的独立性仅由 RNG 流决定**：先构造的事件（library 注册顺序靠前）先消耗 RNG。`LifeEventLibrary` 是 `OrderedSet`，注册顺序 = 抽签遍历顺序（`systems.py:806`），这也是为什么 `StartANewJob`、`StartBusiness`、`StartDating` 等排在前面（`default_events.py:1900-1919`）。

### 1.5 LifeEventSystem 月度筛选与"无候选"

`LifeEventSystem.on_update`（`systems.py:782-835`）：

```python
for _, (character, _) in world.get_components((Character, Active)):
    choices, probs = [], []
    for event_type in life_event_library:              # library 迭代 = 注册顺序
        inst = event_type.instantiate(character.gameobject)
        if inst is not None:
            p = inst.get_probability()
            if p >= 0.5:
                choices.append(inst); probs.append(p)
    if choices:                                        # 200-835
        chosen = rng.choices(population=choices, weights=probs, k=1)[0]
        chosen.dispatch()
```

- **无候选时：什么都不做**。没有默认行动、没有 idle 事件、没有"吃饭/睡觉/工作"等日常行为事件（这些在 CHANGELOG 2.0.0 之前由 Goal 系统/Routine 承担，已被删除，见 §2.1）。`life_event_choices` 为空时循环直接结束，角色这个月"存在但无事发生"。
- 注意 806-812 五行被注释掉的代码 `# if event_type.base_probability == 0.0: continue`：`BecomeFriends`/`DissolveFriendship` 的 `base_probability = 0.0`（`default_events.py:1040,1164`），必须靠 consideration 加分才能过线；若启用该跳过，友谊形成/解散将永不发生。这是"base=0 表示纯靠考虑项驱动"的设计意图最直接的证据。
- **每角色每月只执行一个事件**（一个 `dispatch`），且之后该角色不会再被此系统处理。循环内 `world.get_components((Character, Active))` 返回的是快照列表[推断：按 `ecs.py:1468-1535` 的实现，先取组件集合再 zip 出 `(uid, (...) )`，新生成/新死亡的实体不影响本轮遍历；`dispatch` 里若生成新角色（如 BirthEvent → `ChildBirthSystem` 不在本轮，实际生成发生在 `ChildBirthSystem`，不是这里）不会本月额外处理]。
- 被系统跳过的情况：角色没有 `Active`（死亡/离开后 `deactivate()` 移除了 Active，`ecs.py:302-315` 递归子对象）、没有 `Character` 组件（业务/住宅/地点实体）、以及 `world.system_manager` 中该组被禁用（`InitializeSettlementSystem` 初始化后禁用 InitializationSystems，`simulation.py:501-509`）。

### 1.6 dispatch 的顺序、历史与 ID 语义

`LifeEvent.dispatch(self, log_event=True)`（`life_event.py:320-331`）：

```
1. super().dispatch()            -> EventManager.dispatch_event(self)：同步调用 type(self) 的精确监听器 + 任意监听器
2. if log_event:
     对每个 role（遍历 _roles 顺序）:
        若 role.log_event: role.gameobject.get_component(PersonalEventHistory).append(self)
     全局: GlobalEventHistory.append(self)   # dict[event_id] = event
     _logger.info("[%s] %s", timestamp, str(self))
3. self.execute()                # 副作用（可能内部再 dispatch 子事件）
```

关键语义：

- **历史记录先于副作用**：`GlobalEventHistory` 里父事件（如 `Retire`）在子事件（`LeaveJob`/`BusinessClosedEvent`）之前；且子事件 `execute` 中再嵌套的子事件依次排在后面。这是一种**隐式因果顺序**，但没有 `parent_event_id` 字段，事后只能靠"相邻 + 角色重叠 + 时间戳"猜父子关系（[推断]）。
- **`log_event` 双层开关**：参数 `log_event=False` 时分派仍会执行 `execute()`，但**不写个人史、不写全局史、不打日志**。全仓 **零调用**（grep `log_event=False` 无命中；`dispatch()` 调用点全是默认参数）。因此所有被 `execute` 内部调用的 `ChangeResidenceEvent`、`LeaveJob`、`DepartSettlement`、`BusinessClosedEvent`、`LaidOffFromJob`、阶段跃迁事件、`BirthEvent` 等**结构性事件虽会执行副作用，却从不进入 GlobalEventHistory**（除非其自身调用时显式 dispatch 已定义——它们确实都走 `dispatch()` 默认参数，但见 `events/defaults.py` 里 `LifeEvent.dispatch` 的 override？复核：`events/defaults.py` 中 `ChangeResidenceEvent`/`DepartSettlement` 等类**没有覆写 `dispatch`**，只有 `EventRole(..., log_event=False)` 默认值——所以它们**会**进 `GlobalEventHistory`，因为 `LifeEvent.dispatch` 的 `log_event=True` 默认会写全局史，只是 `role.log_event=False` 使其不进任何角色的 `PersonalEventHistory`！**这一点极易误读**，务必区分两层：
  - 全局史：**所有通过 `LifeEvent.dispatch()` 派发的事件都会进入**（包括结构事件）；
  - 个人史：只有 `EventRole.log_event=True` 的角色所属 GameObject 的 `PersonalEventHistory` 才会记录。
  - 例：`ChangeResidenceEvent` 的 `subject` 角色是 `EventRole("subject", subject)`（`events/defaults.py:236`，默认 False）→ 搬家**在全局史里**，但**不在该角色的个人史里**；`DepartSettlement`（479 行默认 False）同理；`DepartDueToUnemployment`（`default_events.py:951` `EventRole("subject", subject)` 也默认 False！）→ 连"因失业离村"都不进本人个人史。`FormCrush` 的 `other` 角色 `log_event=False`（1440-1441）→ 被暗恋对象个人史里没有这条。`GetPregnant` 的 `partner` 默认 False（758）→ 男方个人史里没有怀孕事件。
- **`event_id` 稀疏**：候选构造时就分配（`ecs.py:170-172`），未过线或未被抽中的候选同样占号。全局史 `dict[int, LifeEvent]` 用 `event_id` 为键（`life_event.py:444-473`），键稀疏；`to_dict` 把键转字符串。**事件在全局史中的插入顺序 = 执行顺序**（Python dict 保序），所以读取时用 `for event in GlobalEventHistory`（迭代 `values()`）可拿到按执行序排列的事件，而不是按 ID 排序。
- **`__eq__` 与 `to_dict`**：`LifeEvent.to_dict()`（333-339）输出 `{**Event.to_dict(), timestamp, roles:[{name, gameobject}]}`；**丢失 `_data`、丢失 `log_event`、丢失 `__str__` 文本**。若你在事件里用 `_data` 存 payload（目前内置事件只有 `DepartSettlement`/`DepartDueToUnemployment` 的 `reason`、`ChangeResidenceEvent` 的 `is_owner`、`LeaveJob` 的 `reason` 等逃生舱[推断：events/defaults.py 中 kwargs 用法见 §1.8]），JSON 导出**看不到**。

### 1.7 17 个随机事件逐个拆解（公式 · 触发 · 算例）

记号：`r` 为 `romance.normalized`（范围 0..1，因 romance bounds=(-100,100)），`rep` 为 `reputation.normalized`，`b/rel/s/st` = boldness/reliability/stewardship/…的 `normalized`；`f` 为 fertility.value（0..1）。`P = (base + Σ正项) / (1 + #正项)`。未标 base 的类走默认 0.5（`life_event.py:226`）。

| # | 事件（类） | base | consideration（返回值） | 过线条件（P≥0.5）与典型值 |
|---|---|---|---|---|
| 1 | `StartANewJob`（`default_events.py:43-208`） | 0.7 | `number_children`（有孩子→min(1,c/5)，否则 -1）；`boldness`(b)；`reliability`(rel)；`time_unemployed`（有 `Unemployed`→min(1,月数/6)，否则 -1）；`relationship_with_owner`（owner 非空→owner→subject 的 rep.normalized，否则 -1）；`life_stage`（CHILD/ADOLESCENT→**0 否决**；YA/A→0.9；SENIOR→0.1）；`retired`（有 retired trait→0.2，否则 -1） | 例：YA、无孩、失业 6 月、b=rel=0.5、与雇主 rep 0.5（norm=0.75）→ (0.7+0.9+0.5+0.5+1.0+0.75)/6 = **0.725**。若刚失业 0 月且 b=rel=0.3、无雇主关系 → (0.7+0.9+0.3+0.3)/4=0.55。`instantiate` 仅要求无 `Occupation`，从随机打乱的 `(Business, OpenForBusiness, Active)` 里找任一有空缺且 `check_requirements` 为真的职位（**恒真**，见 §1.7 坑） |
| 2 | `StartBusiness`（211-335） | 0.5（默认） | `has_job`（有 Occupation→**0 否决**，否则 -1）；`boldness`(b)；`reliability`(rel)；`time_unemployed`（有 Unemployed→min(1,月数/6)，否则 -1） | 例：无业 6 月、b=rel=0.7 → (0.5+0.7+0.7+1.0)/5=**0.58**；在职者被否决。`instantiate`：life_stage ≥ ADOLESCENT；从 `(Business, Active, PendingOpening)` 中等概率挑一个 `owner_role.check_requirements` 为真的（恒真）→ 每个待开业企业都等着被某个"想创业"的成年人接手 |
| 3 | `StartDating`（338-462） | 0.5 | `subject_has_crush`（有 crush→0.7，否则 0.2）；`other_has_crush`（同上）；`romance_to_partner` = r_self²；`romance_to_subject` = r_other²；`partner_already_dating`（对方有 dating 或 spouse→0.05，否则 -1） | 无 crush：P=(0.5+0.2+0.2+r1²+r2²)/5，需 r1²+r2²≥1.6（双方 r≥0.894 才可能）；双方都有 crush：P=(0.5+0.7+0.7+r1²+r2²)/5，r1=r2=0.6 → (0.5+1.4+0.72)/5=**0.524**；一方 crush、r=0.8/0.8 → (0.5+0.7+0.2+0.64+0.64)/5=0.536。**对方已婚/已恋不是否决**（0.05 仍计入分母）→ 允许三角恋（`GetMarried` 端也不查对方婚姻状态，见 #4） |
| 4 | `GetMarried`（465-605） | 0.5（默认） | `life_stage`（任一 < YA→**0 否决**；任一 > ADULT→0.05；否则 -1）；`romance_to_partner`（r01）；`romance_to_subject`（r10）。**仅 3 项** | 双方 YA/ADULT：P=(0.5+r01+r10)/3，需 r01+r10≥1.0（如 0.8+0.8→**0.70**）；含 SENIOR：P=(0.5+0.05+r01+r10)/4，需 r01+r10≥1.45（0.8+0.8→0.5375）。`instantiate`：subject ≥ YA 且无 spouse；从 `dating` 关系里 `rng.shuffle` 后取第一个 partner（≥ YA、Active）→ **不检查 partner 是否已有 spouse** → 若 #3 的 0.05 路径导致与已婚者 dating，可重婚[推断，未找到阻止路径的代码]；`execute` 双向加 spouse、移居到 subject_0 的住所、把 subject_1 的 `(child, live_together)` 子女一起搬入、互相加 step_sibling/sibling、加 step_child/step_parent |
| 5 | `GetDivorced`（607-681） | 0.5（默认） | `romance_to_spouse` = 1 − r（**单向**，subject→ex_spouse） | P=(0.5+1−r)/2 = **0.75 − 0.5r**；过线 ⇔ r ≤ 0.5（即 romance ≤ 0，因为 normalized 0 对应 -100）。**复核主报告**：主报告写"`(0.5 + (1−r))/2 ≥ 0.5` 恒成立"，算术有误——该式范围 [0.25, 0.75]，仅在 r ≤ 0.5 时成立。`instantiate`：从 spouse 关系里 `shuffle` 取第一个 active 且对方 active；`execute`：双方 spouse→ex_spouse，对方 romance.base -= 25，发起方搬去 `vacant_housing[0]`（若无可搬房屋则 `ChangeResidenceEvent(None)` + `DepartSettlement`） |
| 6 | `BreakUp`（684-743） | 0.5（默认） | `romance_to_partner` = 1 − r | P = **0.75 − 0.5r**，过线 ⇔ r ≤ 0.5；`instantiate` 从 `dating` 关系 `rng.choice` 一个（active 才返回）；`execute` 双方 dating→ex_partner，对方 romance.base -= 15 |
| 7 | `GetPregnant`（746-827） | 0.5 | `check_if_pregnant`（有 `Pregnant`→**0 否决**，否则 -1.0）；`proper_sex`（subject 为 MALE 或 partner 为 FEMALE→**0 否决**，否则 -1）；`fertility`(f_s)；`partner_fertility`(f_p) | P=(0.5+f_s+f_p)/3，过线 ⇔ f_s+f_p ≥ 1.0。**关键数值**：`fertility` 初值 `round(rng.uniform(0,1))` 经 round 后**只有 0 或 1**（`defs/defaults.py:643-647`）；之后 ADULT 女性 ×0.4、ADULT 男性 ×0.8、SENIOR 男 ×0.5、SENIOR 女 =0（689-703）。故天然 F-ADULT=0.4（掷到 1 时）、M-ADULT=0.8 → 求和 1.2 → P=(0.5+1.2)/3=**0.5667**；只要任一方基值 0（概率 50%）就不满足；SENIOR 男 0.5 + F 0.4 = 0.9 不够 → 老年男性自然生育不可能（需 trait 补）。带 `lustful`（fertility +0.3）可让 F=0.7/M=1.0 → P=0.733。`instantiate`：subject 必须有 `spouse` 且 partner 为 MALE 且 active（所以 subject 是女方）；`execute` 给 subject 加 `Pregnant(partner, due_date=now+9 月)` |
| 8 | `Retire`（829-941） | 0.4 | `life_stage`（< SENIOR→0.01；否则 0.8） | 非老年 (0.4+0.01)/2=**0.205**；老年 (0.4+0.8)/2=**0.60**。`instantiate`：有 Occupation 即可。`execute`：加 `retired` trait；**若为店主**：遍历 employees 构造 `PromotedToBusinessOwner` 并以 `get_probability()` 打分，取 ≥0.6 的候选加权抽签；有继任者→`LeaveJob(reason="retired")` + 派发继任；无→`LeaveJob` + `BusinessClosedEvent("owner retired")`。员工→只 `LeaveJob` |
| 9 | `DepartDueToUnemployment`（944-1034） | 0.3 | `employment_spouse`（有 spouse→0.7，否则 -1）；`employment_children`（有孩子→min(1,c/5)，否则 -1）；`has_occupation`（有 Occupation→**0 否决**）；`reliability`(rel)；`time_unemployed`（有 Unemployed→min(1,月数/6)，否则 -1）；`spouse_employment`（任一 spouse 有 Occupation→**0 否决**） | 例：已婚独居无孩、非在职、非失业（如家庭主妇）、rel=0.5 → (0.3+0.7+0.5)/3=0.50 过线；单身失业 6 月 rel=0.5 → (0.3+0.5+1.0)/3=**0.60**。**新发现**：`instantiate` 无条件返回实例（954-956），且考虑项**不检查是否 Unemployed、不检查 life_stage** → 从未工作过的 CHILD 只要 `reliability.normalized ≥ 0.7` 就有 P=(0.3+rel)/2 ≥ 0.5，可能被抽中并 `DepartSettlement`（拖家带口式离开，见 §1.8）；这是逻辑漏洞[推断：从数据看儿童被产生时 reliability 均匀分布 0..255，约 30% 会过线；与 `StartBusiness` 的 `life_stage < ADOLESCENT` 守卫对比可知是遗漏] |
| 10 | `BecomeFriends`（1037-1158） | **0.0** | `other_friend_count`=(1−min(n_other/8,1))²；`friend_count`=(1−min(n_self/8,1))²；`other_reputation` = rep_o→s.normalized²；`subject_reputation` = rep_s→o.normalized²；`are_enemies`（对方→己方有 enemy trait→0.01，否则 -1） | 双方无朋友、rep 均为 0.8（norm=0.9）→ (0+1+1+0.81+0.81)/5 = **0.724**；各已有 4 个朋友（(1−0.5)²=0.25）且 rep=0.8 → (0.25+0.25+0.81+0.81)/5=**0.424** 不过线。`instantiate`：候选 = outgoing 中 target 是 Character、active、非 friend、`reputation.value > 0`，权重 = rep.normalized；`execute` 双向加 friend trait |
| 11 | `DissolveFriendship`（1161-1245） | **0.0** | `other_reputation`=1−rep_o→s.normalized²；`subject_reputation`=1−rep_s→o.normalized² | 双方 rep=0.2（norm=0.6）→ (0+1−0.36+1−0.36)/3=**0.64**；rep=0.8（norm=0.9）→ (0+0.19+0.19)/3=**0.127** 不过线。`instantiate`：候选 = outgoing 中 target 是 Character、有 friend trait、active，权重 = 1−rep.normalized；`execute` 双向移除 friend |
| 12 | `BecomeEnemies`（1248-1343） | 0.5 | `are_friends`（对方→己方有 friend→0.01，否则 -1）；`other_reputation`=(1−rep_o→s.normalized)²；`subject_reputation`=(1−rep_s→o.normalized)² | 非朋友、双方 rep=-0.8（norm=0.1）→ (0.5+0.81+0.81)/3=**0.707**；rep=-0.5（norm=0.25）→ (0.5+0.5625+0.5625)/3=**0.542**。`instantiate`：候选 = outgoing 中 target 是 Character、active、非 enemy、`reputation.value < 0`，权重=1−rep.normalized；`execute` 双向加 enemy |
| 13 | `DissolveEnmity`（1346-1428） | 0.2 | `other_reputation`=rep_o→s.normalized²；`subject_reputation`=rep_s→o.normalized² | (0.2 + r_s² + r_o²)/3 ≥ 0.5 ⇔ r_s²+r_o² ≥ 1.3（r 为 norm）；rep=+0.8 双方（norm 0.9）→ (0.2+0.81+0.81)/3=0.607；rep=+0.6（norm 0.8）→ (0.2+0.64+0.64)/3=**0.493** 刚好不过线。`instantiate`：候选 = outgoing 中 target 是 Character、有 enemy trait、active，权重=rep.normalized；`execute` 双向移除 enemy |
| 14 | `FormCrush`（1431-1520） | 0.2 | `current_crush`（已有 active crush→1−该 crush 关系的 r，否则 -1）；`romance` = r² | 无 crush：P=(0.2+r²)/2 ≥ 0.5 ⇔ r ≥ 0.894；有 crush（r_cur）时：P=(0.2+(1−r_cur)+r²)/3 ≥ 0.5 ⇔ r² ≥ 0.3 + r_cur（r_cur=0.5 时需 r≥0.894；r_cur=1 时永不过线）。`instantiate`：候选 = outgoing 中 target 是 Character、active、非 crush、`romance.value > 0`，权重=romance.normalized；`execute` 先移除自己全部 crush trait，再给 `(subject→other)` 加 crush（**单向**边，other 的 outgoing 不受影响） |
| 15 | `TryFindOwnPlace`（1523-1583） | 0.4 | `boldness`(b) **与** `reliability`(rel)（注解错写成 `StartANewJob`） | P=(0.4+b+rel)/3，过线 ⇔ b+rel ≥ 1.1（如 0.55+0.55）。`instantiate`：subject ≥ YOUNG_ADULT 且 `get_relationships_with_traits(subject, "parent", "live_together")` 非空 且 `Resident.residence` 不是 owner；`execute` 同 GetDivorced 的搬家逻辑：有 vacant 就搬入并 `is_owner=True`，否则 ChangeResidence(None)+DepartSettlement |
| 16 | `FiredFromJob`（1806-1897） | 0.1 | `stewardship` = 1 − st.normalized；`reliability` = 1 − rel.normalized² | P=(0.1+(1−st)+(1−rel²))/3；过线 ⇔ st + rel² ≤ 0.6。例 st=0.8、rel=0.8 → (0.1+0.2+0.36)/3=**0.22** 不过线；st=0.3、rel=0.4 → (0.1+0.7+0.84)/3=**0.547** 过线。`instantiate`：有 Occupation 且不是店主；`execute`→`LeaveJob(reason="fired")`，若 `owner` 非空则 relationship 的 reputation：subject→owner −20、owner→subject −10、subject→owner 的 romance −30（单向） |
| 17 | `JobPromotion`（1685-1803） | 0.4 | `relationship_with_owner`（owner 非空→owner→subject 的 rep.normalized，否则 -1）；`boldness`(b)；`reliability`(rel) | 有 owner：P=(0.4+o+b+rel)/4，需 o+b+rel ≥ 1.6；无 owner：P=(0.4+b+rel)/3 需 b+rel ≥ 1.1。`instantiate`：有 Occupation 且不是店主、business 有空缺且存在 `job_level > 当前` 且 `check_requirements` 为真的岗位（**恒真**）→ 随机选一个；`execute` 旧 Occupation 移除+`remove_employee` 后加新 Occupation+`add_employee`（**不调用 `set_owner`，故不涉及所有权**） |

未注册但可抽签到的同类：**`PromotedToBusinessOwner`**（1586-1682）base 0.4，consideration = `owner→subject` 的 rep.normalized²、`boldness³`、`reliability²`；继任门槛固定 0.6（`Retire.execute` 901 行直接与 0.6 比，与全局阈值解耦）。有 owner 时 P=(0.4+o²+b³+rel²)/4 ≥ 0.6 ⇔ o²+b³+rel² ≥ 2.0；无 owner 代理时（owner 为 None）P=(0.4+b³+rel²)/3 ≥ 0.6 ⇔ b³+rel² ≥ 1.4。`execute` 的 `LeaveJob` 用的是**新 owner 自己的** `occupation.job_role` 但把 `business` 设为目标企业（若其原本就在该企业，`LeaveJob` 会把原职位腾出来再被同企业 `add_employee` 覆盖[推断]——`LeaveJob` 详见 §1.8）。

> **概率表使用提示**：以上算式均假定所有 consideration 返回值 ∈[0,1] 且 `normalized` 不发生无界异常。`Stat.normalized` 在 `not _is_bounded` 时 `raise ValueError`（`components/stats.py:203-209`）；`compatibility`/`romantic_compatibility` 无界，因此任何直接对它们取 `.normalized` 的 consideration/规则都会炸——内置事件都避开了它们，只对 `reputation`/`romance`/`boldness`/`reliability` 等有界 stat 取 normalized。

### 1.8 13 个结构性事件（不进抽签、由代码/事件派发）

| 事件 | 锚点 | 触发者 | 角色/log | 副作用要点 |
|---|---|---|---|---|
| `Death` | `events/defaults.py:37-104` | `DeathSystem`（`systems.py:675-681`）对 `(Active, Character)` 中 `health.value <= 0` 的角色 `Death(...).dispatch()` | subject(True) | 移出常去地点；`character.deactivate()`（递归失活子对象，不销毁）；加 `deceased` trait；`deactivate_relationships`；若 Resident→`ChangeResidenceEvent(None)`，然后 `if len(owners)==0` 遍历住户调用 `DepartSettlement(resident, "death in family")` —— **代码没有调用 `.dispatch()`**，构造完就丢弃：本应全家离村的逻辑实际上不执行（新发现，见 §8）；dating→ex_partner、spouse→ex_spouse（双向），且**只在死者的 outgoing 关系上**加 `widow` trait（活着的配偶 outgoing 侧没有 widow）；若有 Occupation→`LeaveJob(reason="died")`（店主分支只把 `owner` 置 None，不关店 → "僵尸企业"，主报告已列）。**`execute` 里对 `DepartSettlement`、`LeaveJob` 的调用都有 `.dispatch()`，唯独 `DepartSettlement(resident, "death in family")` 漏了** |
| `JoinSettlementEvent` | 107-130 | `SpawnNewResidentSystem` 新居民生成后（`systems.py:240-291`） | subject(True), settlement(False) | **`execute` 为空**（纯记录/文本事件）：只落个人+全局史并打日志，文本 `"{name} immigrated to {settlement}."`；真正的入住由 `SpawnNewResidentSystem` 随后派发 `ChangeResidenceEvent(is_owner=True)` 完成 |
| `BecomeAdolescentEvent` / `BecomeYoungAdultEvent` / `BecomeAdultEvent` / `BecomeSeniorEvent` | 133-222 | `AgingSystem`（`systems.py:572-602`）按 Species 阈值 13/20/30/65 派发 | subject(True) | 更新 `Character.life_stage`；不改 stats/fertility（**fertility 的年龄修正是创建时一次性算进 base 的**，见 §1.7 #7 → 角色一生 fertility 不随年龄衰减到 0，除 SENIOR 女性创建时即 0；主流程里唯一再改是分娩 `-= 0.2`，`systems.py:777`） |
| `ChangeResidenceEvent` | 225-318 | 大量：SpawnNewResident、GetMarried、ChildBirthSystem、TryFindOwnPlace、GetDivorced、Death、DepartSettlement 等 | subject(默认 False), new_residence(默认 False)；`data["is_owner"]` | 先清旧居（移 Resident、owner、与旧室友的 `live_together` trait、旧 district.population−1、空则加 `Vacant`），再加新居（owner/Resident、移除 `Vacant`、与每个 co-resident 双向加 `live_together`——**若关系不存在会 `get_relationship` 自动创建**、新 district.population+1）。**搬家本身不进个人史** |
| `BirthEvent` | 321-342 | `ChildBirthSystem`（`systems.py:779` 附近） | subject(True) | 仅日志/历史，无副作用（`execute` 空[推断：按类结构]）；`base_probability = 0` |
| `HaveChildEvent` | 345-378 | `ChildBirthSystem` | 两个 `subject`(True) + `child`(False) | `execute` 空；文本模板 `"{p0} and {p1} welcomed a new child, {child}."` |
| `LeaveJob` | 381-471 | Fired/Retire/DepartSettlement/Death/BusinessClosed/PromotedToBusinessOwner（`JobPromotion` **不走** LeaveJob，它直接 remove/add Occupation） | subject(True), business(True), job_role(False)；`reason` 存 `_data` | `instantiate` 有 Occupation 才返回。`execute`：先 `remove_frequented_location(subject, business)`；**店主分支**：`business_comp.set_owner(None)`、遍历 employees 移除双向 boss/employee trait、加 `Unemployed(now)`、移除 `Occupation`（**不关店**，企业保持 OpenForBusiness 却无 owner → "僵尸企业"）；**员工分支**：`remove_employee`、若有 owner 移除 boss/employee trait、对所有同事移除双向 coworker trait；分支之后**统一**再执行一次 `add_component(Unemployed)` + `remove_component(Occupation)`（412-455 存在重复的 add/remove 两段，属复制粘贴残留，但幂等无害）。`__str__` 读取 `self.data["reason"]`，reason 非空时文本带 `"due to {reason}"` |
| `DepartSettlement` | 474-536 | 多个事件内部 | subject(默认 False)；`reason` 存 `_data`（`__init__` 以 kwargs 传给 `LifeEvent`） | 清常去地点；加 `departed` trait；`deactivate()`；`deactivate_relationships`；若有 Occupation：店主→`BusinessClosedEvent(subject, business)`；员工→`LeaveJob(reason="departed settlement")`；若 Resident：`ChangeResidenceEvent(subject, None)` 后遍历原住所 `residents`，对 outgoing 关系含 `spouse` 或 `child` 且未 `departed` 的住户递归 `DepartSettlement(resident).dispatch()`（注释自承这里只查一层，未来应改 BFS；递归时 `reason` 为空串；孙辈/姻亲是否被带走取决于是否直接与 `character` 有 spouse/child 边） |
| `LaidOffFromJob` | 539-606 | `BusinessClosedEvent.execute` 对每个 employee | subject(True), business(False), job_role(False) | 有 Occupation 才可；`LeaveJob(reason="laid off")`；加 `Unemployed` |
| `BusinessClosedEvent` | 609-676 | Retire（无继任）、DepartSettlement（店主）、`BusinessClosedEvent.instantiate`（未注册，外部可手动调用）；**Death 的店主分支不会调用它** | subject(True), business(True)；`reason` 存 `_data` | 移除 OpenForBusiness、加 ClosedForBusiness；遍历 `list(employees.items())` 对每个员工派发 `LaidOffFromJob(subject, business, job_role)`；若还挂着 owner→`LeaveJob(reason="business closed")`；`BusinessSpawnTable.decrement_count(definition_id)`、`district.remove_business(business)`、`remove_all_frequenting_characters(business)`、`business.deactivate()`。**注意**：`BusinessClosedEvent.instantiate` 会返回实例（若有 Occupation 且是 owner）——与 `DepartSettlement`/`LeaveJob`/`LaidOffFromJob` 一样，均属"可构造但未注册" |

**结构性事件的链路示例（端到端）**：`AgingSystem`→`BecomeSeniorEvent`（个人+全局史）→ 之后某月 `LifeEventSystem` 抽到 `Retire`（`default_events.py:829-941`）→ `execute` 加 `retired` → `LeaveJob(reason="retired")`（全局史一条，角色 log=True）→ 若为店主：构造 n 个 `PromotedToBusinessOwner` 候选打分→有 ≥0.6 者：`LeaveJob` + `chosen_succession.dispatch()`（新 owner 获得 Occupation、旧 owner 变 employee 列表关系）；无：`LeaveJob` + `BusinessClosedEvent`→ 员工 `LaidOffFromJob`→ `LeaveJob` → 若员工是 resident 且仍是住户则不受影响（只是失业，不会自动 `DepartDueToUnemployment` 直到下月抽签）；企业 `deactivate()` 但 GameObject 仍在 `gameobject_manager` 中（`destroy_gameobject` 未调用）。整条链在 `GlobalEventHistory` 中顺序为：`Retire` → `LeaveJob` → `BusinessClosedEvent` → `LaidOffFromJob` → `LeaveJob` → …。因 `Retire.execute` 在 `dispatch` 的 `execute` 阶段执行，故父事件先入史（`life_event.py:321-331`）。

### 1.9 月步进中的执行顺序

- `Simulation.step()`（`simulation.py:511-514`）：`self._world.step()` → `self.date.increment_month()`。**日期在系统更新之后才递增**（`datetime.py` 的 `SimDate.increment_month`），所以本月所有事件的时间戳 = 本月月初，而判断"失业月数"用的是未递增的 `current_date.total_months`（导致 0 月起点：`Unemployed.timestamp` 为失业当月月初，当月 `months_unemployed=0`）。
- `World.step()`（`ecs.py:1537-1540`）：`clear_dead_gameobjects()` → `system_manager.update_systems()`。`clear_dead_gameobjects` 只在 `len(get_components()) > 0` 时 `delete_entity`（`ecs.py:1323-1335`）——实体已无组件，实际几乎从不 `delete_entity`（主报告已列），但 `destroy_gameobject` 时移除了 `Active` 与组件，所以不会参与后续系统。
- 系统组注册顺序（`simulation.py:151-155`）：`InitializationSystems → DataCollectionSystems → EarlyUpdateSystems → UpdateSystems → LateUpdateSystems`。`DataCollection`/`Early`/`Late` 默认**为空**；官方文档 `docs/source/ecs.rst:50-54` 把 EarlyUpdate 写在 DataCollection 之前的顺序与代码不符（**复核文档漂移**）。
- `InitializationSystems` 子顺序（`simulation.py:157-184`）：`InstantiateTraitsSystem → InstantiateJobRolesSystem → InstantiateSkillsSystem → CompileDistrictDefsSystem → CompileSettlementDefsSystem → CompileResidenceDefsSystem → CompileCharacterDefsSystem → CompileBusinessDefsSystem → InitializeSettlementSystem`；跑完后组被 `set_active(False)`（`simulation.py:505-509`）。
- `UpdateSystems` 子顺序（`simulation.py:186-225`，优先级排序由 `SystemGroup.add_child` 按 priority 降序，`ecs.py:844-855`；以下为声明的实际执行次序）：
  1. `SpawnNewResidentSystem`
  2. `SpawnResidentialBuildingsSystem`
  3. `SpawnNewBusinessesSystem`
  4. `UpdateFrequentedLocationSystem`
  5. `AgingSystem`
  6. `HealthDecaySystem`
  7. `ChildBirthSystem`
  8. `MeetNewPeopleSystem`
  9. **`LifeEventSystem`**
  10. `PassiveReputationChange`
  11. `PassiveRomanceChange`
  12. `JobRoleMonthlyEffectsSystem`
  13. `DeathSystem`
- 这个顺序带来的耦合要点：
  - 新居民在当月 1 号生成、进入聚落并占房，随后就能被 4~9 的系统处理，并在本月 `LifeEventSystem` 里立刻参与抽签（新居民第一个月就可能 `StartANewJob`/`StartDating`/`DepartDueToUnemployment`）；
  - `ChildBirthSystem` 先于 `LifeEventSystem`：本月出生的婴儿在当月就参与抽签（可被 `DepartDueToUnemployment` 抽中——若 reliability≥0.7；`StartBusiness`/`StartDating`/`GetMarried` 有 life_stage 守卫挡住，见 §8）；
  - 关系漂移（10/11）在 `LifeEventSystem` 之后：本月事件写进的关系值下个月才被漂移消费（被动漂移自己每月 10% 概率触发，增量是 compatibility/romantic_compatibility 的**当前**值，即 base += value）；
  - `DeathSystem` 最后：本月因 `FiredFromJob` 等原因累积的 health 衰减/生老病死到月底才结算；死亡触发的 `DepartSettlement` 级联会在月底发生，新孤儿/鳏夫下月才进入正常抽签；
  - `JobRoleMonthlyEffectsSystem`（`systems.py:892-906`）在事件之后：对每个有 Occupation 的 Active 角色，遍历其 `job_role.monthly_effects` 逐个 `effect.apply(character.gameobject)`，**永久性**（无"每月移除"逻辑）——若 monthly_effect 是 `StatBuff`，效果会每月叠加（[推断] 由 `StatBuff.apply` 添加带 source 的 modifier 且不去重：`effects/effects.py:27-76`；这意味着"月薪式"stat 增长线性膨胀）。

---

## 2. 角色内部状态：数值、特质、技能、职业与"无日程"

### 2.0 先划清"不存在的东西"

全仓 grep（`src/neighborly/` 全部 `.py`）确认 **不存在** 以下组件/类/系统：`Thought`、`Intention`、`Goal`、`Need`、`Emotion`、`Mood`、`Routine`、`Schedule`、`Memory`、`Career`、`Job`（`Occupation` 之外）。`CHANGELOG.md` 记录了它们被删除的时间线：

- 2.0.0：移除 Goal 系统（`CHANGELOG.md:138`）、grid map（`CHANGELOG.md:133`）、server 与 CLI；
- 1.0.0：移除 Routine / OperatingHours（`CHANGELOG.md:153-155, 210-212`）。

因此 Neighborly **不是"作息/意图驱动的生活模拟"，而是"月度社会事件抽签器"**：角色的"内部状态"= 6 个有界性格 stat + 2 个健康/生育 stat + trait 集合 + skill 集合 + 1 个可选 `Occupation`（或 `Unemployed`）+ 可选 `Pregnant` + 常去地点集合 + 出/入关系索引；角色"做什么"完全由 §1 的 17 个事件在每月末投票式抽签决定。`[推断]` 这也是为什么所有角色行为都发生在月粒度、没有位置/路径/位移，且 `StartANewJob` 能在同一个月内让角色"瞬间"上任。

### 2.1 Stats：属性与修正管线

`src/neighborly/components/stats.py:24-219` 的 `Stat` 是带缓存的修正器管线：

| 字段（`__slots__`） | 类型 | 语义 |
|---|---|---|
| `_base_value` | float | 基础值；事件/系统直接改它（如 `romance.base_value -= 25`） |
| `_value` | float | 缓存的计算值；访问 `.value` 时若 `_is_dirty` 才 `recalculate_value()` |
| `_modifiers` | list[StatModifier] | 按 `order` 升序排序；`order` 缺省 = `int(modifier_type)`（`FLAT=100 < PERCENT_ADD=200 < PERCENT_MULTIPLY=300`，`stats.py:120-126, 240-257`） |
| `_is_dirty` | bool | `base_value` setter、加/删 modifier 时置 True |
| `_min_value` / `_max_value` / `_is_bounded` | float / float / bool | 有界则计算后 clamp |
| `_is_discrete` | bool | 计算后 `float(math.trunc(value))`（**向零截断**，非四舍五入） |

`recalculate_value`（`stats.py:166-202`）算法：

```
final = base_value; pct_add = 0
for i, m in enumerate(modifiers):                     # 已按 order 升序
    if m.type == FLAT:           final += m.value
    elif m.type == PERCENT_ADD:  pct_add += m.value
         if i+1 == len or next.type != PERCENT_ADD:
             final *= (1 + pct_add); pct_add = 0      # 连续 PERCENT_ADD 合并后乘一次
    elif m.type == PERCENT_MULTIPLY: final *= (1 + m.value)
if bounded: final = clamp(final, min, max)
if discrete: final = trunc(final)
```

`.normalized`（`stats.py:204-209`）：有界时 `(value - min)/(max - min)`，**无界直接 `raise ValueError`**。

**角色默认 stat 表**（`src/neighborly/defs/defaults.py:635-703`，`DefaultCharacterDef.initialize_character_stats`）：

| stat | 初值 | bounds | 离散 | 实际消费者（全仓 grep） |
|---|---|---|---|---|
| `health` | 1000，再减 `age * health_decay.value` | (0, 999_999) | 否 | `DeathSystem` 判 `<=0`（`systems.py:680`）；`HealthDecaySystem` 扣减（`systems.py:605-618`） |
| `health_decay` | `1000.0 / species.lifespan`（人类 80 → 12.5/月） | (0, 999_999) | 否 | `HealthDecaySystem`：`health -= health_decay * elapsed_time`（`systems.py:617`）；`immortal` trait 给 −100 FLAT → 人类基础 12.5−100 被下界 0 钳住 → 永久不死[推断：负值 clamp 到 0] |
| `fertility` | `round(uniform(0,1))` → **0 或 1（近似 50/50）** | (0, 1) | 否 | 然后按 `sex × life_stage` 乘系数写回 base：MALE SENIOR ×0.5、MALE ADULT ×0.8、FEMALE SENIOR = 0、FEMALE ADULT ×0.4（`defaults.py:689-703`）；`GetPregnant` 两项取 `.value`；分娩后 `base -= 0.2`（`systems.py:771`） |
| `boldness` | `randint(0,255)` | (0, 255) | 是 | `StartANewJob`、`StartBusiness`、`TryFindOwnPlace`、`PromotedToBusinessOwner`（幂 3）、`JobPromotion` |
| `stewardship` | `randint(0,255)` | (0, 255) | 是 | 仅 `FiredFromJob` |
| `sociability` | `randint(0,255)` | (0, 255) | 是 | 仅 `MeetNewPeopleSystem`（`systems.py:855`）；`extroverted`/`introverted` 加减 20/… |
| `attractiveness` | `randint(0,255)` | (0, 255) | 是 | **无消费者（死属性）** |
| `intelligence` | `randint(0,255)` | (0, 255) | 是 | **无消费者（死属性；`intelligent`/`genius`/`simpleminded` trait 只改它）** |
| `reliability` | `randint(0,255)` | (0, 255) | 是 | `StartANewJob`、`StartBusiness`、`DepartDueToUnemployment`、`TryFindOwnPlace`、`PromotedToBusinessOwner`（幂 2）、`JobPromotion`、`FiredFromJob`（1−norm²） |

> 设计点评：性格只有 6 维，其中 2 维（attractiveness/intelligence）完全没接线；真正驱动事件概率的只有 boldness / reliability / stewardship / sociability + 健康/生育。`normalized` 把 0..255 的 randint 均匀映射到 [0,1]，因此**新角色的每个性格值都近似 Uniform(0,1)**——`FiredFromJob` 过线条件 `st + rel² ≤ 0.6` 在独立均匀分布下概率约 0.38[推断：积分 ∫∫ 1{st+rel²≤0.6} dst drel = ∫₀^√0.6 (0.6−rel²) drel ≈ 0.6·0.775 − 0.775³/3 ≈ 0.465−0.155 = 0.31]，配合 base 0.1 导致相当比例的雇员会进入解雇候选池。
>
> **属性只做"概率参数"，不做"行为约束"**：没有任何事件要求 `boldness >= 某值` 才可做；所有性格影响都通过 consideration 的线性/幂次项进入均值，权重被分母稀释（例如 StartANewJob 的 boldness 从 0 变到 1 只改变 P 约 1/6≈0.167，而阈值是固定的 0.5 差距）。`[推断]` 若要强化性格对行为的影响，应改为 logistic 而非算术平均，或对考虑项加权。

### 2.2 Traits：作为"可插拔的属性/规则载体"

- `Trait` GameObject（`components/traits.py:17-121`）：`definition_id`、`display_name`、`description`、`effects: list[Effect]`、`conflicting_traits: OrderedSet[str]`。`apply(target)` / `remove(target)` 遍历 effects 调 `effect.apply(target)` / `effect.remove(target)`（`traits.py:87-107`）；`Trait.apply` 的目标 `target` 是持有此 trait 的 GameObject（角色本身或关系 GameObject）。
- `Traits` 组件（`traits.py:124-235`）：`_traits: OrderedSet[GameObject]`、`_conflicting_traits: set[str]`；`add_trait(trait_id)` 先判冲突（`_conflicting_traits` 命中则拒绝[推断：150-174 检查逻辑]），再 `trait.apply(self.gameobject)`；`remove_trait` 重算冲突并 `trait.remove`。`to_dict` 输出 trait uid 列表（非 id）。
- **Effect 类型**（`effects/effects.py`）：`StatBuff`（27-76，给目标 stat 加 `StatModifier(source=self)`；`remove` 用 `remove_modifiers_from_source(self)` 精确撤销——**这就是"trait 给关系加 buff"能干净撤销的机制**）、`IncreaseSkill`（79-115，永久加 skill，`remove` 是 no-op）、`AddLocationPreference`（118-177，给角色 `LocationPreferences` 加规则）、`AddSocialRule`（180-249，给角色 `SocialRules` 加规则；`instantiate` 读 `"outgoing"` 默认 True，见 §3.1 的丢失 bug）。
- **Precondition 类型**（`preconditions/defaults.py:15-177`，全部是 `callable(GameObject)->bool` 的 attrs 类）：`HasTrait`、`TargetHasTrait`（取目标的 `Relationship.target` 再判 trait）、`SkillRequirement`、`AtLeastLifeStage`、`TargetIsSex`、`TargetLifeStageLT`。用于（a）`SocialRule.preconditions`（在 `add_relationship` / `add_social_rule` 时对 relationship 调 `check_preconditions`）与（b）`LocationPreferenceRule.preconditions`（对 location 调）。
- **`traits.json` 全量盘点**（`src/neighborly/plugins/data/traits.json`，1,008 行，51 条 = 50 个 trait + `human` species `DefaultSpeciesDef` at line 997）：
  - effects 总数：`StatBuff` 53、`AddSocialRule` 16、`AddLocationPreference` 1；
  - `spawn_frequency` 分布：`1: 30 条`、`2: 1 条`、`3: 2 条`、`0: 18 条` → **33 条有正权重**可被生成抽中；
  - 24 条声明 `conflicts_with`（如 `extroverted ↔ introverted`、`gullible ↔ skeptical`）；30 条带 `inheritance_chance_single/both`（**代码零读取 → 无遗传**）；47 条有 `description`（但 `Trait.__str__`/事件文本不用它）；
  - 16 条 `AddSocialRule` 全是 `outgoing` 缺省（JSON 中**没有任何** `"outgoing"` 键）→ 全部作用于"持有者的 outgoing 关系"。其中带 precondition 的只有 3 条：`attracted_to_men`（`TargetIsSex: MALE` → romance+15、romantic_compatibility+5）、`attracted_to_women`（`TargetIsSex: FEMALE` → romance+5、romantic_compatibility+5）、`betraying`（`HasTrait: friendly` → reputation−3 FLAT）。其余 13 条无 precondition 直接改关系 stat：`gullible`（rep+5, compat+3）、`flirtatious`（romance+30, rom_compat+4）、`loyal`（compat+3）、`traitorous`（rep−5, compat−5, rom_compat−3）、`introverted`（rep−2）、`extroverted`（rep+4, compat+3）、`compassionate`（rep+5, compat+4）、`callous`（rep−10, compat−3）、`adventurous`（compat+2）、`cautious`（compat−2）、`charismatic`（rep+15）、`awkward`（rep−2）、`friendly`（rep+20 FLAT）。
  - **规则依赖的 trait 是否可达**：`attracted_to_*` 是角色级 trait（spawn 可抽到）；`friendly` **没有任何代码添加**（grep 全仓无 `add_trait(..., "friendly")`）→ `betraying` 的 precondition 永远为假，`betraying` 实际上永远不生效（**新发现**）；`family` trait 同样从未被 `add_trait` 使用 → 其 `romance−30, reputation+10` 永不生效（**新发现**）。`spouse`/`dating`/`ex_spouse`/`ex_partner`/`child`/`parent`/`sibling`/`boss`/`employee`/`coworker` 等关系级 trait 由事件代码加/删（§3.3 表）；它们的 StatBuff 影响关系 stat 的 `base`/modifier 层。
  - **关系 trait 的数值语义**：`spouse` → romance+15, rom_compat+3, rep+20, compat+4；`dating` → romance+10, rom_compat+2, rep+15, compat+4；`ex_spouse` → romance−20, rep−8；`ex_partner` → romance−10, rep−5；`child`（A 的 outgoing 指向父母 B）→ romance−50, rom_compat−5, rep+20；`parent` → interaction_score+1, romance−50, rep+10, rom_compat−3；`sibling` → romance−50, rep+15；`boss`/`employee` → interaction_score+1；`coworker` → interaction_score+2；`immortal` → health_decay−100 FLAT；`lustful` → fertility+0.3 FLAT（spawn_frequency=0）；`energetic` → fertility+0.2；`lethargic` → fertility−0.2；`human` → adolescent_age 13 / young_adult_age 20 / adult_age 30 / senior_age 65 / lifespan 80 / `can_physically_age: true` / `definition_type: "DefaultSpeciesDef"`（`traits.json:997` 附近）。
  - **注册顺序覆盖**（`simulation.py:263-463`）：`_init_traits` 程序化注册 20 个 trait（`employee, coworker, departed, deceased, retired, family, parent, child, sibling, spouse, dating, crush, live_together, friend, enemy, widow, step_parent, step_child, step_sibling, biological_parent`），随后 `load_traits` 从 `traits.json` 加载（`plugins/default_traits.py`）。两者 id 重叠 11 个（`child, coworker, dating, deceased, departed, employee, family, parent, retired, sibling, spouse`）→ **JSON 覆盖程序定义**（JSON 的定义带 effects，程序定义空 effects，所以最终这些关系 trait 都有 JSON 的 stat buff）。JSON 缺、程序独有的 9 个（`biological_parent, crush, enemy, friend, live_together, step_child, step_parent, step_sibling, widow`）只有名称无 effects → `friend`/`enemy`/`crush`/`live_together` 等纯标签。**`family`** 两边都有定义但从未添加。
  - **`drinks_too_much`**：唯一带 `AddLocationPreference` 的 trait，precondition `HasTrait: serves_alcohol`（location 侧判断）、probability 0.8 → 由 `LocationPreferences` 消费（§3.2）。

### 2.3 Skills 与职业

- `Skills`（`components/skills.py:66-135`）：`dict[GameObject, Stat]`，`add_skill(skill_id, base_value)` 创建 `Stat(base_value, bounds=(0,255))`（第 101 行），相同 skill 再加会覆盖或叠加[推断：按 `add_skill` 实现]；`Skill` 定义持有 `display_name`/`description`/`effects`（`skills.py:13-63`）。**技能无消费者**：全仓 grep `get_skill` 只在 helpers 与 inspection 中使用，`SkillRequirement` 在事件 consideration 里**零命中** → 技能系统目前是"装饰性数据"，对行为零影响。
- `Occupation`（`components/business.py:18-80`）：`job_role: JobRole`（组件实例，非定义）、`business: GameObject`、`start_date: SimDate`。互斥性由约定维持：`StartANewJob.instantiate` 检查无 `Occupation`；`JobPromotion`/`LeaveJob`/`LaidOffFromJob` 手动 remove/add。**没有全局"一个角色只能一个 Occupation"的运行时约束**。
- `JobRole` 组件（`business.py:261-318`）：`display_name`、`description`、`job_level`、`requirements`、`effects`、`monthly_effects`、`definition_id`。`check_requirements(gameobject)` 有致命写法（`business.py:308-310`）：

```python
def check_requirements(self, gameobject: GameObject) -> bool:
    return all([req(gameobject)] for req in self.requirements)
```

`req(gameobject)` 是 bool；`[bool]` 是**非空列表**，恒为真 → `all(...)` 恒为 `True`。再叠加 `DefaultJobRoleDef.instantiate` 把 `requirements=[]` 写死（`defs/defaults.py:760`），`requirements`/`effects` 两条来自 JSON 的字段都成了死数据；`monthly_effects` 是唯一生效的 JobRole 效果（`JobRoleMonthlyEffectsSystem`，`systems.py:892-906`，**每月 apply 且从不撤销**，见 §1.9）。这意味着 `StartANewJob`/`StartBusiness`/`JobPromotion` 的"资格"检查全部放行；任何失业成年人可以立刻应聘任何空缺职位。
- `Business`（`business.py:83-221`）：`name`、`owner_role: JobRole`、`employee_roles: dict[JobRole, int]`（**剩余空位数**，`get_open_positions()` 返回剩余 >0 的 role 列表，209-213）、`district`、`owner: Optional[GameObject]`、`employees: dict[GameObject, JobRole]`；标签组件 `OpenToPublic`/`PendingOpening`/`OpenForBusiness`/`ClosedForBusiness`（224-237）。`Unemployed(timestamp)`（240-258）。
- 职业生命周期图（状态机）：
  - **生成**：`SpawnNewBusinessesSystem`（`systems.py:294-353`）在 district 有空位、`instances < max`、`min_population <= population` 时从 `BusinessSpawnTable` 抽定义 → `instantiate` 出带 `PendingOpening` 的 Business（没有 owner）；
  - **开业**：`StartBusiness`（待开业企业 → 角色加 Occupation(owner_role)、`set_owner`、移 PendingOpening、加 OpenForBusiness/OpenToPublic）；
  - **受雇**：`StartANewJob`（从 `(Business, OpenForBusiness, Active)` 的 `get_open_positions()` 找岗）、`JobPromotion`（同企业内 `job_level > 当前` 的空缺岗，`remove_employee` 旧岗 + `add_employee` 新岗，**不改变 boss/employee/coworker trait**）、`PromotedToBusinessOwner`（仅由 `Retire` 内部调用）；
  - **失业**：`FiredFromJob`→`LeaveJob(reason="fired")`；`LaidOffFromJob`（企业关闭）；`LeaveJob`（自离/退休/死亡/离村）；`DepartSettlement`（离村前清职业）；
  - **离开**：`BusinessClosedEvent`（Retire 无继任 / 店主离村 / 手动）；注意 **Death 的店主分支只 `LeaveJob` → owner=None 不关店**，`Business` 仍是 `OpenForBusiness`，员工不失业，`owner_role` 空缺可能被 `StartBusiness` 的"待开业"路径绕开（它只看 PendingOpening）→ 企业无主运营；
  - **克隆/重名陷阱**：`DefaultBusinessDef.initialize_name`（`defs/defaults.py:814-826`）在 `name` 为空时用 `name_factory`，但 `elif self.name:` 分支写成 `business.get_component(Business).name = options.name`（应为 `self.name`），且 `name_factories` 默认 `{}`、默认 factory `"default"` → 若定义省略 `name` 且未注册 factory 会 `KeyError`（**新发现**）；`OpenToPublic` 被 `DefaultBusinessDef`（806-807）与 `StartBusiness.execute`（`default_events.py:284`）各加一次。
  - `BusinessClosedEvent` 反向操作：它 `business.deactivate()`，并 `district.remove_business(business)`；`remove_all_frequenting_characters` 只清 `FrequentedBy` 里的角色（即雇员/店主，见 §3.2）。

### 2.4 关系图：有向边的存储与不变量

**核心表示**：每一条有向关系 `owner → target` 是一个独立 GameObject，组件：

| 组件 | 字段 | 语义 |
|---|---|---|
| `Relationship`（`components/relationship.py:20-62`） | `owner: GameObject`、`target: GameObject` | 边的两端；`owner` 与 `target` 的 `Relationships` 组件互引 |
| `Stats` | `reputation` base 0 bounds (−100,100)；`romance` base 0 bounds (−100,100)；`compatibility` base 0 **无界**；`romantic_compatibility` base 0 **无界**；`interaction_score` base 0 bounds (0,10)（`helpers/relationship.py:46-50`） | 关系数值；**复核文档** `docs/source/relationships.rst:15-19` 称 compatibility 与 romantic_compatibility 在 ±100 内——代码无界，`normalized` 对它们会 raise（§1.7 提示） |
| `SocialRules` | `_rules: list[SocialRule]` | 来自 owner/target 特质在关系创建时"快照式"应用的规则（§3.1）；`to_dict` 返回 `{}`（`relationship.py:325-328`）→ **SQL/JSON 导出看不到规则** |
| `Traits` | trait GameObject 集合 | 关系类型标签与 buff：`friend`/`enemy`/`crush`/`dating`/`spouse`/`ex_partner`/`ex_spouse`/`widow`/`live_together`/`child`/`parent`/`biological_parent`/`step_child`/`step_parent`/`sibling`/`step_sibling`/`boss`/`employee`/`coworker` |

`Relationships` 组件（`relationship.py:65-251`）：`_outgoing: dict[GameObject, GameObject]`（键 = target，值 = 关系 GameObject）、`_incoming: dict[GameObject, GameObject]`（键 = owner，值 = 同一条关系 GameObject）。提供 `outgoing`/`incoming` 只读 mapping、`add_outgoing_relationship`（110-116）、`remove_*`、`get_relationship(target)`。**`get_relationship` 语义**：`helpers/relationship.py:74-97` 的 `get_relationship(owner, target)` 若不存在会**自动创建**（单边 `add_relationship(owner, target)`）→ 任何"查询"都可能变成"写入"，并触发 `add_relationship` 的 5 stat 初始化与规则快照。**这是该代码库最容易踩的隐形写路径**（`GetMarried.execute`、`GetDivorced`、`ChildBirthSystem`、`ChangeResidenceEvent` 都依赖它建缺失的关系）。
- `has_relationship(owner, target)`：`target in owner.Relationships.outgoing`（100-116）。
- `get_relationships_with_traits(subject, *traits)`（144-167）：遍历 `Relationships.outgoing`，返回"其 `Traits` 包含全部指定 trait id"的关系 GameObject；**不检查 `Active`**（调用方需自己过滤；`Death`/`GetMarried` 有检查，`ChildBirthSystem` 的 `get_relationships_with_traits(other_parent, "child")` 不过滤 active → 死亡/离村子女（关系被 deactivate 但仍在 outgoing）仍会被算作 sibling 来源[推断]）。
- **创建**：`add_relationship(owner, target)`（18-71）→ `spawn_gameobject` 一个带 4 组件的关系对象 → 建 5 个 stat → `name = f"{owner.name} -> {target.name}"`（owner.name 已含 `(uid)`，再经 setter 又追加关系自身 uid）→ 双向登记进 `Relationships` → 应用 owner 的 outgoing 规则（`rule.is_outgoing and rule.check_preconditions(relationship)` → `rule.apply(relationship)` 并记录到关系的 `SocialRules`）→ 应用 target 的 incoming 规则。
- **失活而非销毁**：`deactivate_relationships(gameobject)`（242-251）把该对象所有 outgoing+incoming 关系 `deactivate()`（移除 `Active` 组件，`ecs.py:302-315`）。**关系的 `destroy_relationship`（119-141）在核心代码中零调用** → 关系只增不减，全生命周期对象数可达角色间交互的平方级（[推断] 大量 `get_relationship` 自动建边使实际图接近每个角色×所有交互过的角色）。
- `PassiveReputationChange`/`PassiveRomanceChange` 只处理 `(Relationship, Active)`（`systems.py:627-630, 654-657`）→ 失活关系不再漂移。

**关系演化的数学**（月度，见 §1.9 系统顺序）：

1. **被动漂移**：对每条 active 关系，独立以 `final_chance = 0.05 * (1 + interaction_boost)` 触发；`interaction_boost ≡ 1.0`（bug，见 §0-5）→ 概率 0.10。触发时 `reputation.base_value += compatibility.value` 或 `romance.base_value += romantic_compatibility.value`。由于 base 无界而 value 有界（[推断] `Stat.value` 只在 `recalculate` 内 clamp 到 bounds，`base_value` 本身无界），**长期漂移的期望方向由 compatibility/romantic_compatibility 的符号决定**：`compatibility` 来自 `extroverted`/`compassionate`/`loyal`/`flirtatious` 等 trait 在关系创建时加的 FLAT（+3、+4 等）以及关系 trait（`spouse` +4、`dating` +4）→ 正向关系每个月以 10% 概率累计 +2~+4 的 reputation；而 `reputation` 自身 bounds 只在读取 value 时被 clamp 到 ±100。**注意**：drift 只改 `base_value`，不设 cap → `base_value` 可以无限增长，但 `.value` 读取仍是 clamp 后的 ±100；`normalized` 用的也是 clamp 后的 value。**负向的 compatibility**（`traitorous` −5、`callous` −3、`cautious` −2）使 reputation 每月 10% 概率下降。
2. **事件冲击**（离散的大步）：`GetDivorced`：ex_spouse→initiator 的 romance −25（单向）；`BreakUp`：ex_partner→initiator 的 romance −15（单向）；`FiredFromJob`：subject→owner rep −20、owner→subject rep −10、subject→owner romance −30。
3. **关系 trait 的 stat 修正**：添加/移除 trait 自动 apply/remove `StatBuff`（modifiers），不直接改 base（`Trait.apply`）。多个同类 buff 叠加（例如同时 `spouse` 与 `friendly` 规则给的 rep+20+20）。
4. **`interaction_score`**：唯二写入点是 `MeetNewPeopleSystem` 每次初见 +共享常去地点数（`systems.py:879-888`）；其 `.value` 被 clamp 到 (0,10) → `interaction_boost` 恒 ≥1 且恒为 1.0、`normalized` 恒为 1.0。所以 **`interaction_score` 只在 `inspection.py` 里被打印，对任何行为零影响**（主报告/ESSENCE 说它放大漂移概率是错误的，那需要 `min(1.0, score/10)` 而非 `max(1.0, ...)`）。

**`MeetNewPeopleSystem` 的完整逻辑与致命不对称**（`systems.py:838-889`）：

```
for (Character, Active, FrequentedLocations):
    if rng.random() < sociability.normalized:
        scores = defaultdict(int)
        for loc in frequented_locs:
            for other in loc.get_component(FrequentedBy):
                if other != self and not has_relationship(self, other):
                    scores[other] += 1                      # 共享地点数
        if scores:
            other = rng.choices(keys, weights=values, k=1)[0]
            add_relationship(self, other); add_relationship(other, self)
            interaction_score(self→other).base += scores[other]
            interaction_score(other→self).base += scores[other]
```

**新发现（严重）**：`FrequentedBy` 只由 `helpers/location.py:9-20` 的 `add_frequented_location(character, location)` 维护（它同时写 `character.FrequentedLocations.add_location(loc)` 与 `loc.FrequentedBy.add_character(character)`）。而 `UpdateFrequentedLocationSystem.on_update`（`systems.py:538-569`）每月按偏好重算常去地点时，**在 567-569 行直接 `frequented_locations.add_location(location)`**，从未调用 helper，也从未把角色写入 `location.FrequentedBy`。于是：

- `FrequentedBy` 仅包含三类被 helper 写入的角色：`StartANewJob`（`default_events.py:157`）、`StartBusiness`（278）、`PromotedToBusinessOwner`（1665）——也就是**企业的店主与雇员**；
- 普通居民按偏好选出的常去地点（酒吧、公园、商店…）**在 location 侧不可见**；
- `MeetNewPeopleSystem` 的候选池因此只有"我常去的那些地方的员工/店主"——两个普通顾客永远无法在酒吧相遇；`FrequentedLocations` 数据仍正确，`FrequentedBy` 与 `FrequentedLocations` 互逆不变量被破坏。
- 附带后果：`remove_frequented_location` / `remove_all_frequented_locations` / `remove_all_frequenting_characters` 都只动 `FrequentedBy` 里存在的角色 → 对普通居民"移出常去地点"是空操作（`FrequentedLocations` 里的旧地点只能靠每月重算覆盖）；`BusinessClosedEvent` 的 `remove_all_frequenting_characters(business)` 也只清雇员侧。
- `UpdateFrequentedLocationSystem` 的参数是构造器参数（`systems.py:502-504`）：`ideal_location_count=4`（文档 `docs/source/location-preferences.rst:42` 写 "five"，**文档漂移**）、`location_score_threshold=0.4`；另在 `on_update` 内联判断 `character.life_stage < LifeStage.YOUNG_ADULT` 则跳过（546-547）。选地算法（`score_locations`，506-536 + `on_update`，538-569）：候选 = 全部 `(Business, OpenToPublic, Active)` 企业（**"地点"只来自企业**，默认内容没有其他 location 实体）；对每个候选调 `score_location`，过滤 `>= 0.4`；**仅当 `len(frequented_locations) < 4` 时**取 `places_to_find = 4 − len`，对通过阈值的候选（**未按分数排序**，直接传原序列表）做 `rng.choices(..., weights=scores, k=places_to_find)` **有放回**抽样，再 `if location not in frequented_locations` 去重后 `add_location`（直接写，**不写 `FrequentedBy`**）。已读完整 `on_update`（483-569）：**没有任何"移除过期地点"的逻辑**（没有 clear、没有 `remove_location`）——角色常去地点集合只增不减，到达 4 个后永远不再更新；已关闭企业（`BusinessClosedEvent` 只清 `FrequentedBy` 与恢复其自身状态，不碰普通居民的 `FrequentedLocations`）会永久留在居民常去列表里，新开张的店也永远无法进入已达 4 个地点的居民的列表。有放回抽样+去重还可能使一次更新少于缺口数（同一地点被重复抽中后被 `if not in` 跳过）。

**LocationPreferences 打分公式**（`components/location.py:137-229`）：

```
score_location(location):
    cumulative = 0.5; count = 1                   # BASE_LOCATION_SCORE
    for rule in rules:                            # LocationPreferenceRule(preconditions, probability)
        if all(p(location) for p in rule.preconditions):
            p = rule.probability                  # 0..1
            if p > 0: cumulative += p; count += 1
            elif p == 0.0: return 0.0             # 否决
        # 不满足前置条件：忽略（不加不除）
    return cumulative / count
```

`LocationPreferences.add_rule` / `score_location`（`location.py:193-226`）；`to_dict` 返回 `{}`。测试 `tests/test_location_preferences.py` 给出 `drinks_too_much` 特质 + `serves_alcohol` 酒吧 → `(0.5+0.8)/2 = 0.65` 的断言（与公式一致）。

### 2.5 关系类型、强度与"恋爱/婚姻/家庭/背叛"全脚本

**关系类型的生命周期表**（关系 trait → 写入方 / 移除方 / 是否双向）：

| 关系 trait（方向） | 添加者（锚点） | 移除者 | 备注 |
|---|---|---|---|
| 基础 acquaintance：`add_relationship` 自动建 | `MeetNewPeopleSystem`（systems.py:877-878）、`get_relationship` 自动建 | 不删 | 无 trait 标签；`interaction_score` +共享地点数 |
| `crush`（单向，subject→other） | `FormCrush.execute`（default_events.py:1507-1513） | 新的 `FormCrush.execute` 先清掉自己的全部 crush；`GetMarried` 不清 crush[推断] | `StartDating.subject_has_crush/other_has_crush` 读它；`FormCrush.instantiate` 要求 `romance.value>0` 且尚无 crush |
| `dating`（双向） | `StartDating.execute`（361-366） | `BreakUp`（717-722）→ 换 `ex_partner`；`GetMarried`（547-552）→ 换 `spouse` | `StartDating` 没有两情相愿校验：只检查发起方有 romance>0 的 outgoing 边（439-447），对对方是否愿意、是否已婚均不否决（0.05 弱惩罚） |
| `spouse`（双向） | `GetMarried.execute`（554-560） | `GetDivorced`（646-650）→ 换 `ex_spouse`；`Death`（79-85）→ ex_spouse + 死者 outgoing 的 `widow` | 没有婚礼/宾客/财产系统；只有搬进 subject_0 的住所 |
| `ex_spouse`（双向） | `GetDivorced`、`Death` | 无 | trait 自带 romance−20、rep−8 buff（关系永生） |
| `ex_partner`（双向） | `BreakUp`、`Death`（dating 分支） | 无 | romance−10、rep−5 |
| `widow` | `Death`（**仅死者 outgoing 的 spouse 关系上**；`get_relationship(target, character)` 那条没加 → 活着的配偶看不到 widow） | 无 | 无 effects（纯标签） |
| `friend`（双向） | `BecomeFriends.execute`（1150-1155） | `DissolveFriendship.execute`（1225-1230） | 不在 JSON → 无 stat buff |
| `enemy`（双向） | `BecomeEnemies.execute`（1325-1330） | `DissolveEnmity.execute`（1399-1404） | 无 buff |
| `child`（parent→child 方向：`get_relationship(parent, child)`） | `ChildBirthSystem`（母→婴、父→婴、母的配偶对婴、父的… 见 systems.py:766-830）、`GetMarried` 的继父母脚本（`default_events.py:566-600`） | 无 | JSON：romance−50、rep+20；语义：A 的 outgoing `child` 关系 = "A 的孩子" |
| `parent`（child→parent） | `ChildBirthSystem`、`GetMarried` 的 step 脚本 | 无 | romance−50、rep+10、interaction+1 |
| `biological_parent`、`step_parent`、`step_child`、`step_sibling`、`sibling` | `ChildBirthSystem`、`GetMarried` | 无 | `sibling` 有 buff（rep+15），其余纯标签 |
| `live_together`（双向） | `ChangeResidenceEvent` 对每个 co-resident（`events/defaults.py:225-318`） | `ChangeResidenceEvent` 搬出时对旧室友移除 | 是 `TryFindOwnPlace` 的判定条件（与 `parent` 同时要求）与 `GetMarried` 搬入子女的筛选条件 |
| `boss`（employee→owner）/ `employee`（owner→employee） | `StartANewJob`（163-170）对已有 owner；`PromotedToBusinessOwner`（1676-1678，**方向与 StartANewJob 相反**：`(new_owner→employee) "employee"`、`(employee→new_owner) "boss"`，而 StartANewJob 是 `(employee→owner) "boss"`、`(owner→employee) "employee"` —— **新发现**） | `LeaveJob`（414-420, 431-440）、`LaidOffFromJob`（~575-590，按 StartANewJob 的方向清除，因此对"继任老板"场景清不掉错方向的 trait） | `boss`/`employee` 均 interaction_score+1 |
| `coworker`（双向） | `StartANewJob`（168-170）对每个现有 employee | `LeaveJob`/`LaidOffFromJob` 对每个同事移除 | interaction_score+2 |
| `retired` | `Retire.execute`（867） | 无 | 无 effects；`StartANewJob` 的 `retired_consideration` 读它（有 retired → 0.2 而不是 -1）→ 退休者仍可能再就业 |
| `deceased` / `departed` | `Death` / `DepartSettlement` | 无 | 纯标签；对象被 `deactivate` |
| `family` / `friendly` / `betraying` | **无添加者** | — | `family`/`friendly` 是 traits.json 的孤儿；`betraying` 的 precondition 永假 |

**"背叛"在 Neighborly 里是什么？**：没有独立的背叛事件/关系；只有 `traitorous`（−5 rep / −5 compat / −3 rom_compat）与 `betraying`（precondition 永假）两个特质，以及 `GetDivorced`/`BreakUp`/`FiredFromJob` 的数值惩罚。关系可以单方面变负（`PassiveReputationChange` 的负 compatibility 漂移，或 `BecomeEnemies`）而不存在"背叛事件"的类型化记录。`[推断]` 若要"背叛"作为叙事母题，需要把"承诺关系 + 单方负向行为"显式建模（现版本做不到，因为连 `StartDating` 都不检查对方已有 spouse）。

**恋爱/婚姻图的完整链路（以两角色 A、B 为例，时间序）**：

1. 月 N：A、B 在 `MeetNewPeopleSystem` 中因共享常去地点（现为同一企业雇员/店主）建立双向关系；`interaction_score` += 共享地点数。
2. 月 N+k：`PassiveRomanceChange` 10% 触发 → `romance.base += romantic_compatibility.value`；`romantic_compatibility` 来自 `flirtatious`(+4)、`attracted_to_men/women`(+5)、`spouse`(+3)、`dating`(+2)、`parent/child/sibling` 负项等。**若双方都没有 `flirtatious` 或 `attracted_to_*` 特质，`romantic_compatibility` 恒 0 → romance 永远为 0 → 永不恋爱**（[推断] 初始 base 全为 0，关系 trait 的 buff 只在 trait 存在后才加，而 `dating`/`spouse` 本身要靠恋爱才能添加，形成死锁：只有带初始 `flirtatious`/`attracted_to_*` 的角色能开启恋情）。
3. `FormCrush` 过线需 `romance.normalized ≥ 0.894` → romance ≥ 78.8。
4. `StartDating` 需 `romance > 0`（instantiate 只把 romance>0 的 outgoing 列为候选），且 P 过线（无 crush 时需双方 r² 和 ≥1.6）。`execute` 对**双向**关系都加 `dating` trait。
5. `GetMarried`：需 subject 无 spouse、有 dating 关系、双方 ≥ YOUNG_ADULT；P=(0.5+r01+r10)/3 ≥ 0.5 ⇔ r01+r10 ≥ 1.0；`execute`：dating→spouse（双向）、B 搬到 A 住所（`ChangeResidenceEvent(B, A.residence, is_owner=True)`）、B 的 `(child, live_together)` 子女随迁、双方子女互加 sibling/step_sibling、对对方子女加 child/step_child 与 parent/step_parent。
6. 生育：`GetPregnant`（要求 A 是女性且有 MALE spouse 且 active；f 之和 ≥ 1.0；due +9 月）→ `ChildBirthSystem` 创建婴儿（`create_character(world, character.metadata["definition_id"], CharacterGenOptions(last_name=母姓))`，**不继承父母 traits/skills/stats**；`inheritance_chance_*` 无人读；婴儿 `life_stage` 默认 CHILD、`age=0`；`ChangeResidenceEvent(baby, mother.residence, is_owner=False)`；双向 parent/child/biological_parent + 与母/父的子女 sibling；`HaveChildEvent`、`BirthEvent` 进全局史）。
7. 解体：`GetDivorced`（r ≤ 0.5 过线；r 是 subject→ex_spouse 单向）→ ex_spouse、对方 romance −25、发起方搬去 `vacant_housing[0]`（**全局第一个空置住宅**，不考虑距离/邻里）或离村；`BreakUp`（r ≤ 0.5）→ ex_partner、对方 romance −15。
8. 死亡：`Death` → 见 §1.8；`deceased` + `deactivate` + 关系失活 + 死亡事件本身仍留在全局史与相关角色个人史。

> **主报告复核 2**：主报告与 APPENDIX 写 `GetDivorced/BreakUp` 的概率 "`(0.5 + (1-r))/2 ≥ 0.5` 恒成立"。数学上该式 = 0.75−0.5r，范围 [0.25, 0.75]，仅当 r ≤ 0.5（即 romance 值 ≤ 0）时 ≥0.5。也就是说**在 romance 为正时，多数婚姻/恋爱不会主动解体**（除非 r 很低），这与"关系改善 → 更稳定"的直觉一致；报告原句应为笔误。

---

## 3. 社会规则、地点与聚落

### 3.1 SocialRule 数据模型与生命周期

- 模型（`components/relationship.py:254-292`）：

```python
@attrs.define
class SocialRule:
    preconditions: list[Precondition]     # 对 relationship 对象调 callable(GameObject)->bool
    effects: list[Effect]                 # 对 relationship 对象调 effect.apply/remove
    is_outgoing: bool = True
    source: Optional[object] = None       # 来源 Effect（用于 remove_all_social_rules_from_source）
    def check_preconditions(self, relationship): return all(p(relationship) for p in self.preconditions)
    def apply(self, relationship): for e in self.effects: e.apply(relationship)
    def remove(self, relationship): for e in self.effects: e.remove(relationship)
```

- 规则有两种载体：角色级 `SocialRules`（由 `AddSocialRule` effect 从 trait 添加，`effects/effects.py:216-222`）、关系级 `SocialRules`（`add_relationship` 时把通过前置条件的规则**登记到关系的 `SocialRules`** 并 `apply` 到关系上；`helpers/relationship.py:57-69`）。`Traits.add_trait` 触发 `Trait.apply` → `AddSocialRule.apply(character)` → `add_social_rule(character, rule)`。
- **生命周期缺陷（叠加）**：
  1. **`AddSocialRule.apply` 丢失 `is_outgoing`**（`effects/effects.py:216-222`）：`SocialRule(preconditions=..., effects=..., source=self)` 没有传 `is_outgoing=self.is_outgoing` → 永远默认 `True`。`instantiate` 从 JSON 读的 `"outgoing"`（第 231 行，默认 True）在应用时被丢弃；当前 traits.json 没有任何 `"outgoing"` 键 → 实际影响为零，但对"希望加 incoming 规则的 mod 作者"是陷阱。
  2. **`remove_social_rule` 第一行调用 `add_rule` 而不是 `remove_rule`**（`helpers/relationship.py:206`）：`gameobject.get_component(SocialRules).add_rule(rule)` 把同一规则再加一次（重复入列），然后对关系移除、最后才 `remove_rule(rule)`（只移除一个实例）→ 只要 `remove_social_rule` 被调用，角色规则列表就会永久多出一条重复项。`remove_all_social_rules_from_source`（224-239）先 `list(rules)` 再遍历，每轮调 `remove_social_rule`：`add_rule` 追加到尾部，`remove_rule` 按 `@attrs.define` 的值相等删除第一个匹配项 → **净数量不变，规则移除永远不收敛**（[推断：若原列表有 k 条同值规则，调用后仍 k 条；`Trait.remove` → `AddSocialRule.remove` → 此路径，因此移除带 SocialRule 的 trait 无法真正撤销规则）。
  3. **规则是创建时快照，不随后来的 trait 变化重估**：`add_relationship` 只在建边那一刻对 owner/target 的规则跑 `check_preconditions`；之后再 `add_trait`（如 `Retire` 加 `retired`、`Death` 加 `deceased`）不会重算；若某特质是"后来获得"的，其 `AddSocialRule` 的 `add_social_rule` 只作用于**已存在**的 outgoing 关系（`helpers/relationship.py:184-193`），对之后创建的关系则由 `add_relationship` 应用。反之，某规则的前置条件（如 `TargetIsSex`）在建边时为假，之后永远不再检查 → 永不应用[推断]。
  4. `SocialRules.to_dict()` 返回 `{}`（`relationship.py:325-328`）→ 导出/SQL 看不到任何规则（调试困难）。

### 3.2 地点模型与常去地点维护

`components/location.py`：

| 类 | 锚点 | 字段/方法 | 语义 |
|---|---|---|---|
| `FrequentedBy` | 19-75 | `_characters: OrderedSet[GameObject]`；`add_character`/`remove_character`/`__iter__`/`__contains__` | 地点侧"谁常来"索引（**由 helper 维护，但只有雇员/店主进入**，§2.4 的 bug） |
| `FrequentedLocations` | 78-134 | `_locations: OrderedSet[GameObject]`；`add_location`/`remove_location`/`__iter__`/`__contains__` | 角色侧"我常去哪"集合；被 `UpdateFrequentedLocationSystem` 每月重算 |
| `LocationPreferenceRule` | 137-166 | `preconditions: list[Precondition]`、`probability: float` | attrs 类；`check_preconditions`（all）、`to_dict`（{}） |
| `LocationPreferences` | 169-229 | `_rules: list[LocationPreferenceRule]`；`add_rule`/`remove_rule`/`score_location(location)`/`to_dict()->{}` | 评分规则集；`score_location` 公式见 §2.4 |

`UpdateFrequentedLocationSystem`（`systems.py:483-569`）：
- 构造参数：`ideal_location_count: int = 4`、`location_score_threshold: float = 0.4`（502-504）；`on_update` 内联 `if character.life_stage < LifeStage.YOUNG_ADULT: continue`（546-547）。
- 对每个 `(FrequentedLocations, LocationPreferences, Character, Active)` 且 life_stage ≥ YOUNG_ADULT、且 `len(frequented_locations) < ideal_location_count` 的角色：`score_locations`（506-536）遍历 `world.get_components((Business, OpenToPublic, Active))`，对每个企业调 `LocationPreferences.score_location`，保留 `>= location_score_threshold`（0.4）的；`places_to_find = 4 − len`；`rng.choices(population=locations, weights=scores, k=places_to_find)`（**有放回**，列表未排序）→ `for location in chosen_locations: if location not in frequented_locations: frequented_locations.add_location(location)`（564-569，**直接 add，未调 helper，未写 `FrequentedBy`**）。
- **结构性缺陷**：整个 `on_update` **没有清除/移除旧地点的逻辑**（无 clear、无 `remove_location`）；当角色已常去 4 个地点后系统什么都不做 → 常去列表永久冻结：新企业永远进不来，已关闭企业永远出不去；有放回抽样 + `not in` 去重可能让一次更新只加进少于缺口数的地点。
- 企业关闭清理：`BusinessClosedEvent` 调 `remove_all_frequenting_characters(business)` 只清 `FrequentedBy`（即雇员/店主），**不清普通居民的 `FrequentedLocations`** → 员工侧干净了，顾客侧残留。

**地点偏好如何由 trait 获得**：`drinks_too_much` trait 的 `AddLocationPreference`（`effects/effects.py:118-177`）在 `Trait.apply(character)` 时调用 `character.LocationPreferences.add_rule(rule)`；rule 的 precondition `HasTrait("serves_alcohol")` 在打分时对 **location** 对象调用 → 检查地点是否有 `serves_alcohol` trait（由 `BusinessDef.traits` 在 `DefaultBusinessDef.instantiate` 中加到企业 GameObject 上）。也就是说：**trait → 偏好规则 → 地点打分**是一条完整的"数据驱动偏好链"；`HasTrait` 前缀实现是 `has_trait(obj, id)`，直接对传入的 location 调用（`preconditions/defaults.py:15-37`）。

### 3.3 聚落与人口

`components/settlement.py` + `components/residence.py`：

| 类 | 字段 | 语义/维护 |
|---|---|---|
| `District`（settlement.py:14-191） | `name`/`description`/`settlement: GameObject`/`_population: int`/`residential_slots`/`business_slots`/`businesses: OrderedSet[GameObject]`/`residences: OrderedSet[GameObject]` | `add_business`/`remove_business` 调槽位计数；`population` 由 `ChangeResidenceEvent` 手动 ±1（不是从 resident 组件统计——存在漂移风险）；`add_residence`/`remove_residence` 同理。构造时直接设 `_name` 而未同步 `gameobject.name`（[推断] 从代码看 District.__init__ 只赋 `_name`）。 |
| `Settlement`（194-271） | `display_name`/`_districts: list[GameObject]`；`population` property = 各 district.population 之和；`districts` | 聚落只做聚合；`JoinSettlementEvent` 并无"成员名单"字段 |
| `ResidentialUnit`（residence.py:14-129） | `_owners: OrderedSet[GameObject]`、`_residents: OrderedSet[GameObject]`；`is_owner`/`add_owner`/`add_resident`/`remove_*`、`__len__` | 一个住宅 GameObject 上一个 `ResidentialUnit`；`owners` 与 `residents` 的差 = 租客/家属；`ChangeResidenceEvent` 按 `is_owner` 决定加 owner 还是只 resident |
| `ResidentialBuilding`（132-170） | `units`[推断：多单元列表] | 住宅楼，`is_multifamily` 见 ResidenceDef |
| `Resident`（172-198） | `residence: GameObject` | 反向引用；`ChangeResidenceEvent` 增删 |
| `Vacant`（200-201） | 无字段（Tag） | 标记空置 `ResidentialUnit`；由 `ChangeResidenceEvent` 在最后一名住户搬出时加上、新住户搬入时移除；`GetDivorced`/`TryFindOwnPlace` 用 `world.get_components((ResidentialUnit, Vacant))` 取 `vacant_housing[0]` |

**聚落初始化与生成流程**（`systems.py:105-480`）：
1. `CompileDistrictDefsSystem`/`CompileSettlementDefsSystem`/`CompileResidenceDefsSystem`/`CompileCharacterDefsSystem`/`CompileBusinessDefsSystem`（413-480）在初始化阶段把 `ContentDefinition` 经 `Default*Def` 变成定义对象/注册（`Compile*` 调 `library.create_from_obj`/`instantiate`[推断]）。
2. `InitializeSettlementSystem`（105-120）：按 `SimulationConfig.settlement`（str 或 list[str]）实例化聚落：`SettlementDef.instantiate` → `DefaultSettlementDef`（defs/defaults.py:328-377）→ 建 settlement GameObject + 每个 district（`DefaultDistrictDef.instantiate` 158-187）→ 初始化 spawn tables（Polars DataFrame）。
3. `SpawnResidentialBuildingsSystem`（123-237）：每个 district 每月按 `ResidenceSpawnTable` 抽（先 multifamily 再 single-family）：过滤 `instances < max_instances` 且 `required_population <= district.population` 且 `residential_slots > 0`；`rng.choices` 加权 `spawn_frequency`；建 building/residential unit；`instances += 1`、slot 扣减。
4. `SpawnNewResidentSystem`（240-291）：对每个 `(ResidentialUnit, Vacant)` 每月以 `CHANCE_NEW_RESIDENT = 0.5`（243）概率迁入一名新居民：从 `CharacterSpawnTable` 加权 `spawn_frequency` 抽定义 → `create_character(world, definition_id, CharacterGenOptions())` → `JoinSettlementEvent`（纯记录）→ `ChangeResidenceEvent(new_resident, residence, is_owner=True)`。新居民 life_stage 权重：`YOUNG_ADULT 5 / ADULT 2 / SENIOR 1`（269-273）——**没有 CHILD/ADOLESCENT 的移民**（出生是唯一儿童来源）。
5. `SpawnNewBusinessesSystem`（294-353）：对每个 district 每月从 `BusinessSpawnTable` 抽：过滤 `instances < max_instances`、`min_population <= population`、`business_slots > 0`；建 Business（`PendingOpening`）；`instances += 1`、slot 扣减。
6. **人口记账**：`District.population` 只在 `ChangeResidenceEvent` 里 ±1（搬入 +1 / 搬出 −1）；`Death`/`DepartSettlement` 都通过 `ChangeResidenceEvent(None)` 减少。`District.residential_slots`/`business_slots` 只在 `add_residence`/`add_business`/`remove_*` 里调整；`BusinessClosedEvent` 调 `district.remove_business`（slot 归还）→ 企业可被再生成，而 `BusinessSpawnTable.instances` 由 `increment_count/decrement_count` 维护。

**复杂度要点**：`World.get_components(*types)`（`ecs.py:1468-1535`）按组件类型取 uid 集合交集；`LifeEventSystem` 每角色 × 17 事件类型 × 每个 consideration 都访问 world（`get_stat`/`get_relationship`），且 `get_relationship` 在缺失时会 **spawn GameObject**（写操作 + 分配 uid）→ 事件循环是 O(角色数 × 事件数 × 关系访问)，且查询可能改图。无空间索引、无网格（grid map 在 2.0.0 删除）——"地点"不是坐标，而是带 `FrequentedBy`/`OpenToPublic`/`LocationPreferences` 的普通 GameObject，所有"在场"关系是集合运算。

### 3.4 World 与四个 Manager（事件/社会模拟的宿主）

- `World`（`ecs.py:1348-1540`）：`resource_manager`、`system_manager`、`event_manager`、`gameobject_manager`；`step()` = `clear_dead_gameobjects()` + `update_systems()`（1537-1540）。
- `EventManager`（1102-1180）：`on_event(event_type, listener)`、`on_any_event(listener)`、`dispatch_event(event)`（按 `type(event)` 精确匹配监听列表，先类型监听器再任意监听器，1127-1174）；**同步调用**；`get_next_event_id()` 递增计数（1176-1180）。全仓 `on_event`/`on_any_event` **零注册** → 事件总线是完全未使用的地基，是为插件/Story Sifting 预留的。
- `ResourceManager`（1008-1099）：按类型单例资源（`SimulationConfig`、`random.Random`、`SimDate`、`DataTables`、各 Library、`Tracery`、`GlobalEventHistory`、`EventConsiderations`，`simulation.py:122-146`）。
- `SystemManager`（890-1005）：`update_systems()` 遍历激活的 SystemGroup 并调 `on_update(world)`。
- `GameObjectManager`（1183-1335）：`spawn_gameobject(components, name, ...)`（1224-1260）、`destroy_gameobject`（延迟到 `_dead_gameobjects`，1295-1321）、`clear_dead_gameobjects`（1323-1335，条件 `len(get_components())>0` 几乎恒假 → `delete_entity` 永不调用[主报告已列]）。
- `GameObject.name` setter 强行加 `(uid)`（`ecs.py:297-300`）：所有事件文本里的角色名/企业名/聚落名都带 `(uid)`；`Character.full_name` 属性只拼 first/last（`components/character.py:66-164`），因此**日志里是 `John Smith(42)`，inspection/数据表里可能是 `John Smith`**——做文本挖掘时要先 strip `\(\d+\)$`。
