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
| 1 | `StartANewJob`（`default_events.py:43-208`） | 0.7 | `number_children`（有孩子→min(1,c/5)，否则 -1）；`boldness`(b)；`reliability`(rel)；`time_unemployed`（有 `Unemployed`→min(1,月数/6)，否则 -1）；`relationship_with_owner`（owner 非空→owner→subject 的 rep.normalized，否则 -1）；`life_stage`（CHILD/ADOLESCENT→**0 否决**；YA/A→0.9；SENIOR→0.1）；`retired`（有 retired trait→0.2，否则 -1） | 例：YA、无孩、失业 6 月、b=rel=0.5、owner→subject 的 rep 值 0.5（normalized=0.5025）→ (0.7+0.9+0.5+0.5+1.0+0.5025)/6 = **0.684**。若刚失业 0 月且 b=rel=0.3、无雇主关系 → (0.7+0.9+0.3+0.3)/4=0.55。`instantiate` 仅要求无 `Occupation`，从随机打乱的 `(Business, OpenForBusiness, Active)` 里找任一有空缺且 `check_requirements` 为真的职位（**恒真**，见 §1.7 坑） |
| 2 | `StartBusiness`（211-335） | 0.5（默认） | `has_job`（有 Occupation→**0 否决**，否则 -1）；`boldness`(b)；`reliability`(rel)；`time_unemployed`（有 Unemployed→min(1,月数/6)，否则 -1） | 例：无业 6 月、b=rel=0.7 → (0.5+0.7+0.7+1.0)/5=**0.58**；在职者被否决。`instantiate`：life_stage ≥ ADOLESCENT；从 `(Business, Active, PendingOpening)` 中等概率挑一个 `owner_role.check_requirements` 为真的（恒真）→ 每个待开业企业都等着被某个"想创业"的成年人接手 |
| 3 | `StartDating`（338-462） | 0.5 | `subject_has_crush`（有 crush→0.7，否则 0.2）；`other_has_crush`（同上）；`romance_to_partner` = r_self²；`romance_to_subject` = r_other²；`partner_already_dating`（对方有 dating 或 spouse→0.05，否则 -1） | 无 crush：P=(0.5+0.2+0.2+r1²+r2²)/5，需 r1²+r2²≥1.6（双方 r≥0.894 才可能）；双方都有 crush：P=(0.5+0.7+0.7+r1²+r2²)/5，r1=r2=0.6 → (0.5+1.4+0.72)/5=**0.524**；一方 crush、r=0.8/0.8 → (0.5+0.7+0.2+0.64+0.64)/5=0.536。**对方已婚/已恋不是否决**（0.05 仍计入分母）→ 允许三角恋（`GetMarried` 端也不查对方婚姻状态，见 #4） |
| 4 | `GetMarried`（465-605） | 0.5（默认） | `life_stage`（任一 < YA→**0 否决**；任一 > ADULT→0.05；否则 -1）；`romance_to_partner`（r01）；`romance_to_subject`（r10）。**仅 3 项** | 双方 YA/ADULT：P=(0.5+r01+r10)/3，需 r01+r10≥1.0（如 0.8+0.8→**0.70**）；含 SENIOR：P=(0.5+0.05+r01+r10)/4，需 r01+r10≥1.45（0.8+0.8→0.5375）。`instantiate`：subject ≥ YA 且无 spouse；从 `dating` 关系里 `rng.shuffle` 后取第一个 partner（≥ YA、Active）→ **不检查 partner 是否已有 spouse** → 若 #3 的 0.05 路径导致与已婚者 dating，可重婚[推断，未找到阻止路径的代码]；`execute` 双向加 spouse、移居到 subject_0 的住所、把 subject_1 的 `(child, live_together)` 子女一起搬入、互相加 step_sibling/sibling、加 step_child/step_parent |
| 5 | `GetDivorced`（607-681） | 0.5（默认） | `romance_to_spouse` = 1 − r（**单向**，subject→ex_spouse） | P=(0.5+1−r)/2 = **0.75 − 0.5r**；过线 ⇔ r ≤ 0.5（即 romance ≤ 0，因为 normalized 0 对应 -100）。**复核主报告**：主报告写"`(0.5 + (1−r))/2 ≥ 0.5` 恒成立"，算术有误——该式范围 [0.25, 0.75]，仅在 r ≤ 0.5 时成立。`instantiate`：从 spouse 关系里 `shuffle` 取第一个 active 且对方 active；`execute`：双方 spouse→ex_spouse，对方 romance.base -= 25，发起方搬去 `vacant_housing[0]`（若无可搬房屋则 `ChangeResidenceEvent(None)` + `DepartSettlement`） |
| 6 | `BreakUp`（684-743） | 0.5（默认） | `romance_to_partner` = 1 − r | P = **0.75 − 0.5r**，过线 ⇔ r ≤ 0.5；`instantiate` 从 `dating` 关系 `rng.choice` 一个（active 才返回）；`execute` 双方 dating→ex_partner，对方 romance.base -= 15 |
| 7 | `GetPregnant`（746-827） | 0.5 | `check_if_pregnant`（有 `Pregnant`→**0 否决**，否则 -1.0）；`proper_sex`（subject 为 MALE 或 partner 为 FEMALE→**0 否决**，否则 -1）；`fertility`(f_s)；`partner_fertility`(f_p) | P=(0.5+f_s+f_p)/3，过线 ⇔ f_s+f_p ≥ 1.0。**关键数值**：`fertility` 初值 `round(rng.uniform(0,1))` 经 round 后**只有 0 或 1**（`defs/defaults.py:643-647`）；之后 ADULT 女性 ×0.4、ADULT 男性 ×0.8、SENIOR 男 ×0.5、SENIOR 女 =0（689-703）。故天然 F-ADULT=0.4（掷到 1 时）、M-ADULT=0.8 → 求和 1.2 → P=(0.5+1.2)/3=**0.5667**；只要任一方基值 0（概率 50%）就不满足；SENIOR 男 0.5 + F 0.4 = 0.9 不够 → 老年男性自然生育不可能（需 trait 补）。带 `lustful`（fertility +0.3）可让 F=0.7/M=1.0 → P=0.733。`instantiate`：subject 必须有 `spouse` 且 partner 为 MALE 且 active（所以 subject 是女方）；`execute` 给 subject 加 `Pregnant(partner, due_date=now+9 月)` |
| 8 | `Retire`（829-941） | 0.4 | `life_stage`（< SENIOR→0.01；否则 0.8） | 非老年 (0.4+0.01)/2=**0.205**；老年 (0.4+0.8)/2=**0.60**。`instantiate`：有 Occupation 即可。`execute`：加 `retired` trait；**若为店主**：遍历 employees 构造 `PromotedToBusinessOwner` 并以 `get_probability()` 打分，取 ≥0.6 的候选加权抽签；有继任者→`LeaveJob(reason="retired")` + 派发继任；无→`LeaveJob` + `BusinessClosedEvent("owner retired")`。员工→只 `LeaveJob` |
| 9 | `DepartDueToUnemployment`（944-1034） | 0.3 | `employment_spouse`（有 spouse→0.7，否则 -1）；`employment_children`（有孩子→min(1,c/5)，否则 -1）；`has_occupation`（有 Occupation→**0 否决**）；`reliability`(rel)；`time_unemployed`（有 Unemployed→min(1,月数/6)，否则 -1）；`spouse_employment`（任一 spouse 有 Occupation→**0 否决**） | 例：已婚独居无孩、非在职、非失业（如家庭主妇）、rel=0.5 → (0.3+0.7+0.5)/3=0.50 过线；单身失业 6 月 rel=0.5 → (0.3+0.5+1.0)/3=**0.60**。**新发现**：`instantiate` 无条件返回实例（954-956），且考虑项**不检查是否 Unemployed、不检查 life_stage** → 从未工作过的 CHILD 只要 `reliability.normalized ≥ 0.7` 就有 P=(0.3+rel)/2 ≥ 0.5，可能被抽中并 `DepartSettlement`（拖家带口式离开，见 §1.8）；这是逻辑漏洞[推断：从数据看儿童被产生时 reliability 均匀分布 0..255，约 30% 会过线；与 `StartBusiness` 的 `life_stage < ADOLESCENT` 守卫对比可知是遗漏] |
| 10 | `BecomeFriends`（1037-1158） | **0.0** | `other_friend_count`=(1−min(n_other/8,1))²；`friend_count`=(1−min(n_self/8,1))²；`other_reputation` = rep_o→s.normalized²；`subject_reputation` = rep_s→o.normalized²；`are_enemies`（对方→己方有 enemy trait→0.01，否则 -1） | 双方无朋友（(1−0)²=1）、rep.normalized 均为 0.8 → (0+1+1+0.64+0.64)/5 = **0.656**；各已有 4 个朋友（(1−0.5)²=0.25）且 rep.normalized=0.8 → (0.25+0.25+0.64+0.64)/5=**0.356** 不过线。`instantiate`：候选 = outgoing 中 target 是 Character、active、非 friend、`reputation.value > 0`，权重 = rep.normalized；`execute` 双向加 friend trait |
| 11 | `DissolveFriendship`（1161-1245） | **0.0** | `other_reputation`=1−rep_o→s.normalized²；`subject_reputation`=1−rep_s→o.normalized² | 双方 rep.normalized=0.2 → (0+1−0.04+1−0.04)/3=**0.64**；rep.normalized=0.8 → (0+0.36+0.36)/3=**0.24** 不过线。`instantiate`：候选 = outgoing 中 target 是 Character、有 friend trait、active，权重 = 1−rep.normalized；`execute` 双向移除 friend |
| 12 | `BecomeEnemies`（1248-1343） | 0.5 | `are_friends`（对方→己方有 friend→0.01，否则 -1）；`other_reputation`=(1−rep_o→s.normalized)²；`subject_reputation`=(1−rep_s→o.normalized)² | 非朋友、双方 rep.normalized=0.1（即 rep 值 −80）→ (0.5+0.81+0.81)/3=**0.707**；rep.normalized=0.25（值 −50）→ (0.5+0.5625+0.5625)/3=**0.542**。`instantiate`：候选 = outgoing 中 target 是 Character、active、非 enemy、`reputation.value < 0`，权重=1−rep.normalized；`execute` 双向加 enemy |
| 13 | `DissolveEnmity`（1346-1428） | 0.2 | `other_reputation`=rep_o→s.normalized²；`subject_reputation`=rep_s→o.normalized² | (0.2 + r_s² + r_o²)/3 ≥ 0.5 ⇔ r_s²+r_o² ≥ 1.3（r 为 rep.normalized）；双方 rep.normalized=0.9 → (0.2+0.81+0.81)/3=**0.607**；双方 rep.normalized=0.8 → (0.2+0.64+0.64)/3=**0.493** 刚好不过线。`instantiate`：候选 = outgoing 中 target 是 Character、有 enemy trait、active，权重=rep.normalized；`execute` 双向移除 enemy |
| 14 | `FormCrush`（1431-1520） | 0.2 | `current_crush`（已有 active crush→1−该 crush 关系的 r，否则 -1）；`romance` = r² | 无 crush：P=(0.2+r²)/2 ≥ 0.5 ⇔ r ≥ 0.894；有 crush（r_cur）时：P=(0.2+(1−r_cur)+r²)/3 ≥ 0.5 ⇔ r² ≥ 0.3 + r_cur（r_cur=0.5 时需 r≥0.894；r_cur=1 时永不过线）。`instantiate`：候选 = outgoing 中 target 是 Character、active、非 crush、`romance.value > 0`，权重=romance.normalized；`execute` 先移除自己全部 crush trait，再给 `(subject→other)` 加 crush（**单向**边，other 的 outgoing 不受影响） |
| 15 | `TryFindOwnPlace`（1523-1583） | 0.4 | `boldness`(b) **与** `reliability`(rel)（注解错写成 `StartANewJob`） | P=(0.4+b+rel)/3，过线 ⇔ b+rel ≥ 1.1（如 0.55+0.55）。`instantiate`：subject ≥ YOUNG_ADULT 且 `get_relationships_with_traits(subject, "parent", "live_together")` 非空 且 `Resident.residence` 不是 owner；`execute` 同 GetDivorced 的搬家逻辑：有 vacant 就搬入并 `is_owner=True`，否则 ChangeResidence(None)+DepartSettlement |
| 16 | `FiredFromJob`（1806-1897） | 0.1 | `stewardship` = 1 − st.normalized；`reliability` = 1 − rel.normalized² | P=(0.1+(1−st)+(1−rel²))/3；过线 ⇔ st + rel² ≤ 0.6。例 st=0.8、rel=0.8 → (0.1+0.2+0.36)/3=**0.22** 不过线；st=0.3、rel=0.4 → (0.1+0.7+0.84)/3=**0.547** 过线。`instantiate`：有 Occupation 且不是店主；`execute`→`LeaveJob(reason="fired")`，若 `owner` 非空则 relationship 的 reputation：subject→owner −20、owner→subject −10、subject→owner 的 romance −30（单向） |
| 17 | `JobPromotion`（1685-1803） | 0.4 | `relationship_with_owner`（owner 非空→owner→subject 的 rep.normalized，否则 -1）；`boldness`(b)；`reliability`(rel) | 有 owner：P=(0.4+o+b+rel)/4，需 o+b+rel ≥ 1.6；无 owner：P=(0.4+b+rel)/3 需 b+rel ≥ 1.1。`instantiate`：有 Occupation 且不是店主、business 有空缺且存在 `job_level > 当前` 且 `check_requirements` 为真的岗位（**恒真**）→ 随机选一个；`execute` 旧 Occupation 移除+`remove_employee` 后加新 Occupation+`add_employee`（**不调用 `set_owner`，故不涉及所有权**） |

未注册但可抽签到的同类：**`PromotedToBusinessOwner`**（1586-1682）base 0.4，consideration = `owner→subject` 的 rep.normalized²、`boldness³`、`reliability²`；继任门槛固定 0.6（`Retire.execute` 901 行直接与 0.6 比，与全局阈值解耦）。有 owner 时 P=(0.4+o²+b³+rel²)/4 ≥ 0.6 ⇔ o²+b³+rel² ≥ 2.0；无 owner 代理时（owner 为 None）P=(0.4+b³+rel²)/3 ≥ 0.6 ⇔ b³+rel² ≥ 1.4。`execute`：若继任者当前有 `Occupation`，先 `LeaveJob(subject=继任者, business=目标企业, job_role=其原 job_role)`——此时 `Retire` 已先把原 owner 置 None，所以走的是员工分支（`remove_employee` + 清 boss/employee/coworker trait）；然后给继任者 `add_component(Occupation(owner_role))`、`set_owner(继任者)`、`add_frequented_location`，并对剩余 employee 加 `(继任者→employee) "employee"`、`(employee→继任者) "boss"`（方向与 `StartANewJob` 相反，见 §8 第 16 条）。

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

> 设计点评：性格只有 6 维，其中 2 维（attractiveness/intelligence）完全没接线；真正驱动事件概率的只有 boldness / reliability / stewardship / sociability + 健康/生育。`normalized` 把 0..255 的 randint 均匀映射到 [0,1]，因此**新角色的每个性格值都近似 Uniform(0,1)**——`FiredFromJob` 过线条件 `st + rel² ≤ 0.6` 在独立均匀分布下概率约 0.31[推断：积分 ∫∫ 1{st+rel²≤0.6} dst drel = ∫₀^√0.6 (0.6−rel²) drel ≈ 0.6·0.775 − 0.775³/3 ≈ 0.465−0.155 = 0.31]，配合 base 0.1 导致相当比例的雇员会进入解雇候选池。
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

---

## 4. 定义/数据驱动：JSON/YAML → Pydantic v2 编译、校验与导出

### 4.1 没有 TOML：数据格式与 `ContentDefinition` 基类

仓库中唯一的 `.toml` 是构建配置 `pyproject.toml`；**所有内容定义都是 JSON（或 YAML）**——`loaders.py` 全部用 `yaml.safe_load`（`loaders.py:17-210`；JSON 是 YAML 子集，所以同一 loader 能读 JSON 与 YAML）。入口函数：`load_districts` / `load_residences` / `load_settlements` / `load_businesses` / `load_job_roles` / `load_characters` / `load_traits` / `load_skills` / `load_tracery`，每个把文件读成 `dict` 后逐 key 调 `library.add_definition_from_obj({"definition_id": key, **params})`（`loaders.py:38-42` 等）。

`ContentDefinition`（`src/neighborly/defs/base_types.py:35-47`）是 Pydantic v2 基类：

| 字段 | 类型 | 默认 | 语义 / 问题 |
|---|---|---|---|
| `definition_id` | str | 必填 | 全局 id（也是 library 的 dict key、district entry 的 `with_id` 引用名） |
| `variants` | `list[dict]` | `Field(default_factory=dict)`（**bug**：返回 `{}` 而非 `[]`，`base_types.py:40`） | 编译期展开的变体列表（§4.2）；省略时得到 dict，后续 `for variant in ...` 会遍历空 dict（无害）但类型不符 |
| `extends` | `list[str]` | `[]` | 父定义 id 列表，编译期合并 |
| `is_template` | bool | `False` | 仅作标记，**任何代码都不读它**（不阻止实例化、不参与选择） |
| `tags` | `set[str]` | `set()` | `get_with_tags` 选择的依据；编译期与父/变体并集 |

各子类补充字段（`base_types.py`）：

| 定义类 | 追加字段（锚点） |
|---|---|
| `CharacterDef`（467-516） | `first_name_factory="default"`, `last_name_factory="default"`, `sex=""`（**代码不读取，见 §4.4**）, `species=""`, `traits: list[CharacterDefTraitEntry]`, `skills: list[CharacterDefSkillEntry]`, `stats: list[CharacterDefStatEntry]`；重声明 `variants/extends/is_template/tags`（481-488）延续 `default_factory=dict` bug |
| `CharacterDefTraitEntry`（397-411） | `with_id: str=""`, `with_tags: list[str]=[]`；`model_validator(mode="after")` 要求二选一，否则 `ValueError("Must specify 'with_tags' or 'with_id'")` |
| `CharacterDefSkillEntry`（431-449） | `with_id`/`with_tags` + `value: Optional[int]` / `value_range: str`（同款 validator；`value_range` 被 `initialize_character_skills` 以 `"min-max"` 解析[推断：由 defaults.py:706-735 实现，本文未逐行核对 range 解析]） |
| `CharacterDefStatEntry`（414-428） | `stat`, `max_value=255`, `min_value=0`, `is_discrete=True`, `value`, `value_range` |
| `CharacterGenOptions`（452-464） | `first_name=""`, `last_name=""`, `age: int=-1`（**从未被读取**）, `life_stage: str=""`, `traits: list[str]=[]` |
| `JobRoleDef`（519-566） | `display_name`, `description`, `job_level`, `requirements`（legacy?）, `effects`（legacy）, `monthly_effects`, `stat_modifiers`, `periodic_stat_boosts`, `periodic_skill_boosts`（`DefaultJobRoleDef.instantiate` 只消费 `job_level`/`monthly_effects`，其余见 §4.4） |
| `BusinessDef`（576-629） | `name`, `name_factory="default"`, `owner_role`, `employee_roles: dict[str,int]`, `traits`, `open_to_public=True`, `spawn_frequency`, `min_population`, `max_instances` |
| `DistrictDef`（122-182） | `name`, `name_factory`, `description`（标注 Deprecated）, `business_types: list[DistrictDefBusinessEntry]`, `residence_types`, `character_types`, `business_slots`, `residential_slots`；三个 entry 类（`base_types.py:50-112`）都只有 `with_id`/`with_tags` + 各自可选覆盖项：`DistrictDefCharacterEntry` 仅 `spawn_frequency=1`；`DistrictDefBusinessEntry` `spawn_frequency=1`/`max_instances=999`/`min_population=0`；`DistrictDefResidenceEntry` `spawn_frequency=1`/`max_instances=999`/`min_population=0`；均有 `check_id_or_tags` validator 要求二选一 |
| `SettlementDef`（303-339） | `display_name`, `name_factory`, `districts: list[DistrictDefDistrictEntry]`（with_id/with_tags） |
| `ResidenceDef`（346-394） | `display_name`, `spawn_frequency`, `residential_units`, `required_population`, `max_instances`, `property is_multifamily`（`residential_units > 1`，370-373） |
| `TraitDef`（229-277） | `display_name`, `description`, `effects`（`Field(default_factory=dict)` **bug**，238 行）, `stat_modifiers`, `skill_modifiers`, `conflicts_with`, `spawn_frequency`, `inheritance_chance_single`, `inheritance_chance_both`（后两个**无消费者**） |
| `SkillDef`（185-218） | `display_name=""`, `description=""`（**没有 `effects` 字段**，与 TraitDef 不同；`DefaultSkillDef` 69-82 简单包装） |

**Pydantic 校验的宽严**：全仓 `src/neighborly/` **没有** `model_config` / `extra=` 设置（grep 验证）→ 默认 `extra="ignore"`：**JSON 里拼错/多余的字段被静默丢弃**（例如把 `spawn_frequency` 写成 `spawn_freqency` 不会报错，只是用默认值）；`definition_type` 缺省用 library 的 `default_definition_type`。`TraitLibrary` 的默认 type 是 `DefaultSpeciesDef`？实际上 `simulation.py:137-139` 把 `DefaultSpeciesDef` 以 alias 注册进 TraitLibrary，而物种 JSON（traits.json 的 `human`）显式写 `"definition_type": "DefaultSpeciesDef"`；官方文档 `docs/source/characters.rst:37` 写 `"definition_type": "species"` → **文档漂移**。

### 4.2 编译流程：`extends` / `variants` / `tags`

`src/neighborly/defs/definition_compiler.py:26-118`：

`compile_definitions(definitions, base_types)`（26-51）把定义列表按 `definition_id` 建成 `unprocessed_defs` dict，对每个定义调 `_process_definition(def, unprocessed_defs, result)`，最后返回 `result` 列表。`_process_definition`（54-118）步骤（按代码结构转述）：

1. **父合并**：对 `def.extends` 中每个 `parent_id`：取 `parent = unprocessed_defs[parent_id]`，递归 `_process_definition(parent, ...)` 先确保父定义已处理；`final_definition_data.update(parent_def.model_dump(exclude_unset=True))`（子字段在下一步再覆盖）；`final_tags |= parent.tags`。**注意**：`update` 是浅合并——父的 `traits` 列表会被子的 `traits` 整个替换而不是拼接；`extends` 无环检测（环 → `RecursionError`），缺父 → `KeyError`。
2. **自身合并**：`final_definition_data.update(def.model_dump(exclude_unset=True))`；`final_tags |= def.tags`。
3. **校验**：用 `def` 的具体 Pydantic 类 `model_validate(final_definition_data)` 得到 `final_definition`；存入结果（按 `definition_id`）。
4. **变体展开**：`for variant_def in final_definition.variants:`（每个是 dict）：必须含 `"name"`，否则 `raise ValueError`；`variant_id = f"{def.definition_id}.{variant_name}"`；`variant_data = final_definition.model_dump(exclude_unset=True)` 再 `update(variant_def)`；tags 取并集；用同一 Pydantic 类 `model_validate`；以 `variant_id` 存入结果。
5. **收尾**：把已处理定义（父结果）的 `extends` / `variants` 清空（避免结果里残留待展开项）。

**实际使用情况**：`tests/data/*.json` 与 `src/neighborly/plugins/data/*.json` 中**没有任何定义使用 `extends` 或 `variants`**（grep 零命中）→ 这段编译器是"有实现、无用例、无测试"的。`is_template` 在编译器中只是被合并/传递，没有"模板不实例化"的分支。`tags` 是实际在用的（district 的 `business_types`/`character_types` 可用 `with_tags`，见 §4.3）。

### 4.3 `get_with_tags` 与生成表（Spawn Table）

`helpers/content_selection.py:10-57` 的 `get_with_tags(options, tags)`：`options` 是 `(definition, tags)` 列表；规则：**不带 `~` 前缀的 tag 是必需 tag（必须全部命中）**；带 `~` 前缀的是可选加分项；返回"可选命中数最大"的全部定义。`ContentDefinitionLibrary.get_definition_with_tags(tags)`（`libraries.py:72-77`）把 library 里的所有定义喂给它。

**消费点**（`defs/defaults.py`）：
- `DefaultCharacterDef.initialize_traits`（583-609）：`with_tags` 分支取候选后过滤 `spawn_frequency >= 1`，`rng.choices(weights=spawn_frequency, k=1)` 选一个；若候选为空直接 `continue`。
- `DefaultCharacterDef.initialize_character_skills`（706-735）：同款，`with_id` 直接加、`with_tags` 加权抽。
- `DefaultDistrictDef` 三张生成表（`initialize_business_spawn_table` 189-229、`initialize_character_spawn_table` 231-270、`initialize_residence_spawn_table` 272-318）：把 district 的 entry 解析成 **Polars DataFrame**，并封装为组件挂在 district 上：`BusinessSpawnTable`（列：`name, spawn_frequency, max_instances, min_population, instances`）、`CharacterSpawnTable`（`name, spawn_frequency`）、`ResidenceSpawnTable`（`name, spawn_frequency, required_population, is_multifamily, instances, max_instances`）（`components/spawn_table.py:1-228`）；`increment_count` / `decrement_count` 通过 `df.with_columns(pl.when(col == name).then(col +/- 1).otherwise(col))` 实现；三个组件的 `to_dict()` 都返回 `{}` → **实例计数不进入任何导出/SQL**（只活在内存）。

**生成表的两个 bug（新发现）**：
1. `initialize_character_spawn_table`（231-270）中 241 行 `if entry.with_id:` 正常处理了 id 路径，但 252 行第二个分支写成 `elif entry.with_id:`（**与 241 行重复**）而不是 `elif entry.with_tags:` → **`character_types` 里用 `with_tags` 的条目被静默跳过**（这些角色定义永远不会被生成为居民）。对比：business 表在 198/202 行、residence 表在 282 行都有正确的 `with_tags` 分支。
2. business / residence 的 `with_id` 分支把 `spawn_frequency`/`max_instances`/`min_population` 直接取**定义本身**的值（如 199-210 行用 `business_def.spawn_frequency`），**忽略 entry 上的覆盖字段**；而 `with_tags` 分支用的是 entry 字段。`tests/data/districts.json` 的 `farming_district.business_types` 里 `{"with_id": "farm", "max_instances": 2, "spawn_frequency": 2}` 正是覆盖用例 → 覆盖被丢弃（farm 按定义值 spawn_frequency=1、max_instances=默认 1 参与生成）。`residence` 的 `with_id` 路径同样忽略 entry 的 `required_population`/overrides。

### 4.4 `defaults/` 与 `plugins/` 内容清单

- `plugins/data/traits.json`：50 traits + `human` species，详见 §2.2（51 条、33 条可抽、16 条 `AddSocialRule`、1 条 `AddLocationPreference`）。
- 名称库：`plugins/data/character_names.tracery.json`：规则 `first_name`（2 条）、`first_name::feminine`（1000 条）、`first_name::masculine`（1000 条）、`last_name`（14356 条）；`plugins/data/settlement_names.tracery.json`：`settlement_name`（503 条）。`tracery.py:1-65` 包装 `tracery3`，`Tracery(seed)` 用同一 seed 初始化；`generate_any_first_name` 从 pattern 中 `rng.choice`；`DefaultCharacterDef.first_name_factories` 有三种工厂（`default`/`masculine`/`feminine`，`defaults.py:457-463`），`last_name_factories` 只有 `default`（464）。`initialize_name`（509-531）当 `options.first_name` 为空时按 `self.first_name_factory` 取名。
- 失败/被忽略的定义字段（`DefaultCharacterDef`）：
  - `CharacterDef.sex`：**不读取**；`instantiate` 用 `rng.choice((Sex.MALE, Sex.FEMALE))`（`defaults.py:488`）→ `tests/data/characters.json` 全都写 `"sex": "Male"` 但生成的男女约各半；
  - `CharacterGenOptions.age`：**不读取**；`initialize_character_age`（533-570）只在 `options.life_stage` 非空时按 species 年龄段 `rng.randint` 取岁数；且判断写成 `if options.life_stage is not "":`（542 行，**用 `is not` 做字符串身份比较**——CPython 下空字符串字面量通常被 intern 所以默认值能走"跳过"分支，但若调用方传一个非 intern 的空串会进入分支并把 `""` 当 `LifeStage[""]` 查 → `KeyError`）；默认 `life_stage=""` 时 `life_stage` 保持 `Character` 组件默认值（CHILD）、age 保持 0[推断]。
  - `CharacterDef.stats`：`CharacterGenOptions` 不读；`CharacterDef.stats` 的条目是否被 `initialize_character_stats` 读取？`initialize_character_stats`（611-704）只按硬编码的 9 个 stat 初始化，**不遍历 `self.stats`**（代码里没有 `for entry in self.stats`——**新发现**：`CharacterDef.stats`/`CharacterDefStatEntry` 是死字段）。
  - `initialize_traits` 在 576 行再 `character.add_component(Traits())` 一次（`instantiate` 已在 492 行加过）→ `GameObject.add_component` 会替换实例并再 append 类型到 `_component_types`（主报告已列的 add_component 问题），使该角色的组件类型表出现重复项。
- `defaults.py` 中其余：`DefaultSkillDef`（69-82）、`DefaultTraitDef`（85-108）、`DefaultSpeciesDef`（111-141）、`DefaultDistrictDef`（151-318，含 instantiate 158-187）、`DefaultSettlementDef`（328-377）、`DefaultResidenceDef`（380-409）、`DefaultCharacterDef`（455-735）、`DefaultJobRoleDef`（737-766）、`DefaultBusinessDef`（769-826）。
- `simulation.py:227-261`：`_init_effects` 注册 4 个 Effect（StatBuff, IncreaseSkill, AddLocationPreference, AddSocialRule）；`_init_preconditions` 注册 6 个 Precondition（HasTrait, TargetHasTrait, SkillRequirement, AtLeastLifeStage, TargetIsSex, TargetLifeStageLT）。`EffectLibrary`/`PreconditionLibrary` 的 `create_from_obj` 按 `{"type": "..."}` 查名实例化（`effects/base_types.py:1-39`、`libraries.py:176-235`）。

### 4.5 加载 → 校验 → 实例化全链（错误处理）

1. `load_*(sim, path)`：`open` → `yaml.safe_load` → 逐 key 构造 `{"definition_id": key, **params}` → `library.add_definition_from_obj(obj)`（`loaders.py:38-42` 等）。
2. `ContentDefinitionLibrary.add_definition_from_obj`（`libraries.py:94-118`）：读 `definition_type`（缺省 `default_definition_type`）→ 从 `self.definition_types[name]` 取类（**不存在的 type 名 → `KeyError`，未被 catch**）→ `definition_type.model_validate(obj)` → `add_definition` 覆盖同名 id。捕获 `pydantic.ValidationError` 与 `TypeError` 并 `raise RuntimeError(f"Error while parsing definition: {err!r}.\n{json.dumps(obj, indent=2)}")`（把原始 JSON 带进错误信息——便于定位）。
3. 语义校验缺失：Pydantic 只校验类型/validator；**引用完整性不校验**——`species` 指向不存在的 trait id、`with_id` 指向不存在的 trait/skill、`districts[].with_id` 指向不存在的 district、`business.owner_role`/`employee_roles` 指向不存在的 job_role、`extends` 指向不存在的父 id：都要等到 `instantiate`/`get_definition` 时才 `KeyError`。`SkillRequirement` 等 precondition 的 `"type"` 名字错误也是运行时 `KeyError`。
4. 实例化期：`DefaultCharacterDef.instantiate` 等直接 `library.get_trait(self.species)`、`trait_library.get_definition(id)`；`DefaultJobRoleDef.instantiate` 把 `requirements` 写死为 `[]`（760）、`effects` 来自 `effect_instances`（761，从定义里的 legacy effects 实例化但**无消费者**）、`monthly_effects`（762）；`DefaultBusinessDef.instantiate`（783-802）建 Business 组件、给 `employee_roles` 建空位（`dict[JobRole, int]`）、加 traits（`AddSocialRule` 之外的 `serves_alcohol` 等直接 `add_trait`）、按 `open_to_public` 加 `OpenToPublic`（806-807）。
5. 测试覆盖：`tests/test_loaders.py` 存在；没有针对 `definition_compiler`（extends/variants）与 ValidationError 报错的测试；`tests/data/` 共 9 个 JSON 文件（businesses 7、characters 4、districts 4、job_roles 12、residences 5、settlements 1、skills 2、traits 1、sample.tracery 1）。

### 4.6 输出/导出：JSON、Polars/SQL、时间线、story

**(a) 整库 JSON**：`Simulation.to_json(indent=None)`（`simulation.py:516-546`）→ `{"seed": ..., "gameobjects": {str(uid): g.to_dict()}, "events": GlobalEventHistory.to_dict(), "data_tables": DataTables.to_dict()}`。`GameObject.to_dict`（`ecs.py:566-585`）输出 `id/name/active/parent/children/components`（每个组件 `to_dict()`）。`LifeEvent.to_dict` 只给 `event_id/event_type/timestamp/roles[{name, gameobject uid}]`——**无 `_data`、无 `str(event)`、无 `log_event`、无父事件**。没有反序列化/读档函数（`to_json` 是单向导出）。

**(b) SQL/Polars 分析库**：`data_analysis.create_sql_db(sim)`（`data_analysis.py:558-634`）返回 `pl.SQLContext`：
- 表 1：`gameobjects`（`_build_component_table` 每组件一张表：`{**c.to_dict(), "uid": c.gameobject.uid}`）——覆盖组件 `FrequentedLocations, Skills, Stats, Relationships(Relationship), Traits, Character, District, Settlement, Occupation, Business, JobRole, Pregnant, Resident, ...`，跳过 `CharacterSpawnTable/BusinessSpawnTable/ResidenceSpawnTable/Active/Relationships` 等；`Stats.to_dict` 只给 `value`（不给 base/modifiers）；`Traits.to_dict` 给 trait uid 列表；`SocialRules.to_dict` 为 `{}`（关系规则不可见）；`CharacterSpawnTable` 等为 `{}`。
- 表 2：`events(event_type: str, event_id: int, timestamp: str)` + `event_roles(event_id: int, role: str, gameobject: int)`（`_tabulate_event_data`，`data_analysis.py:128-178`）——**没有 `data` 列、没有文本、没有父事件、没有地点**。`events` 的行序 = `GlobalEventHistory` 的迭代序（dict 插入序 = 执行序）。
- 表 3：合并 `DataTables` resource 里的自定义表（`for name, df in sim.world.resource_manager.get_resource(DataTables)`，627-630 行附近）。
- 典型查询（`notebooks/basic_simulation.ipynb`）：`SELECT * FROM events WHERE event_type='StartDating'`；`SELECT ... FROM event_roles JOIN ...`。
- 自定义表：`DataTables.add_data_row(table_name, row_data)`（`data_collection.py:87-...`）与 `DataCollectionSystems` 系统组（默认空）。示例 notebook 的 `TrackPopulationSystem` 每月向 `"population"` 表写一行；`DataTables.to_dict`（125-…）把 dict[str, dict[str, list]] 转列式。
- 批量实验：`BatchRunner(factory, n_instances, years)` + `Metric` ABC（`data_analysis.py`）；`batch_runner_example.ipynb` 的 `EventCountsMetric` 统计事件类型计数。没有事件监听器/事件导出增强。

**(c) 时间线 / 人物故事**：
- 时间线只有"按 timestamp（YYYY-MM 字符串）排序的事件表"；`GlobalEventHistory` 内的事件**没有按 timestamp 显式排序**（迭代序 = 执行序；因为 `date.increment_month()` 在系统之后，同一月的事件 timestamp 相同；跨月执行序单调）。
- `inspection.inspect(sim, uid)`（`inspection.py:646-...`）打印对象检查器各 section；`_get_personal_history_table(obj)`（432-450）把 `PersonalEventHistory` 做成 `(timestamp, str(event))` 的表格——这是**唯一把 `str(event)` 文本带出来的官方途径**。内置 section 列表 `_obj_inspector_sections`（579-598），可用 `add_inspector_section_fn(name, fn, after=...)` 插入自定义（617-626）。
- notebook 的"个人故事"单元：`personal_story = "\n".join(str(entry) for entry in personal_histories[6])`——直接对 `GlobalEventHistory`（或该角色的 `PersonalEventHistory`）里的对象调 `str()`，得到像 `"John Smith(42) started a new job as a Farmer at Farm(17)."` 的英文句串。**没有段落/章节/标题/因果连接/命名实体替换**，也**没有"story 文件导出"**；`__str__` 模板合计约 30 句（17 随机 + 13 结构事件 + 阶段/出生/死亡/搬离）。
- **缺口清单**（对故事/分析落地至关重要）：`event_roles` 无 `log_event` 标记；`data` payload 丢失；`str(event)` 只在 Python 侧可得；`GameObject.name` 含 `(uid)`；关系类型（spouse/friend/…）在 `events` 表里要靠 `Traits` 表 + `Relationships` 表自 join（且 `Relationships` 被跳过 → 好在 `Relationship` 组件表保留 owner/target，可自 join）；'`events`' 中无法区分"随机抽签事件"与"结构事件"（只能按 `event_type` 列表枚举，17 个名称硬编码）；没有 `location`/`district` 列（要自己从 role 名称与 `Business`/`District` 表推）。

---

## 5. 涌现叙事与 Story Sifting 评估

### 5.1 项目现状：事件史 + 字符串模板，没有故事筛选

- **明确没有 Story Sifting**：全仓 grep `sift` 只命中 `CHANGELOG.md:336`（0.9.4 版对旧 `Building` 类的一句"when it is archived within the ECS for story sifting"——那指的是"把对象归档以供事后筛选"的泛泛说法，不是实现）。没有 `Sifter`/`Story`/`Thread`/`Salience`/`Pattern` 之类的类或模块；没有查询 DSL、没有模式匹配、没有重要性打分、没有故事线组装。
- 项目对"叙事"的全部供给是：`LifeEvent.__str__` 的单句模板（约 30 句，见 §6.7）+ `GlobalEventHistory`/`PersonalEventHistory` 事件史 + `inspect()` 的人物检查器 + `create_sql_db` 的事件两表（`events`/`event_roles`）。`README.md:23-25` 把"涌现叙事（emergent narrative）"作为项目灵感来源并提到 *Talk of the Town*；`docs/source/life_events.rst:6` 说"narratives are sequences of life events + observations"——**理念上**承认事件序列是故事原料，**工程上**只做到"把事件按发生顺序存下来"。
- 从事件到"故事"的链路止步于：`str(event)` 一句一句打印（notebook 的 `personal_story = "\n".join(str(entry) for entry in personal_histories[6])`）。没有：主角/配角识别、因果串联、时间窗聚合、冲突/转折检测、章节/摘要、自然语言润色、以及"给读者的筛选（哪些事件值得讲）"。
- 这符合项目定位：一个"以事件为行为原语的月步社会模拟库"（作者文档称 `LifeEventSystem` 是 "core of character behavior"），它把"讲什么故事"留给了使用模拟结果的分析者。

### 5.2 若要做 sifting：手头可用的原料与缺口

**可用原料（现状）**：

| 原料 | 位置 | 可 sifting 的用途 |
|---|---|---|
| `GlobalEventHistory`（`dict[event_id, LifeEvent]`，保序） | `life_event.py:444-473` | 全局时间线（插入序 = 执行序，含全部派发事件，含结构事件） |
| `PersonalEventHistory`（每角色事件列表） | `life_event.py:351-386` | 角色主视角故事线；但只含 `log_event=True` 角色的事件（§5.2 缺口表） |
| `str(event)`（约 30 个模板） | 各事件 `__str__` | 可直接作为"故事原子句"，或做模板 slot 抽取 |
| `event_roles`（`event_id, role, gameobject`） | `data_analysis.py:128-178` | 事件参与者（主角/对手/见证）——多角色事件如 `GetMarried` 两个 subject、`HaveChildEvent` 两父母+孩子 |
| `events(event_type, event_id, timestamp)` | 同上 | 时间窗、事件类型序列、频次 |
| 对象快照（`gameobjects` + 各组件表） | `data_analysis.py:558-634` | 事件发生后的最终状态（角色职业/关系/特质）可 join；**不是事件发生时点的状态**（没有事件溯源快照） |
| `DataTables` + 自定义 System | `data_collection.py:49-136` | 每月追加自定义指标/事件行 → 可做在线聚合 |
| `EventManager.on_any_event` / `on_event`（未使用） | `ecs.py:1127-1174` | 在线采集器/触发器 |
| `inspection.add_inspector_section_fn` | `inspection.py:617-626` | 为"被筛选出的故事线"增加人物面板段落 |

**缺口（做 sifting 前必须补）**：

1. **无 payload**：`is_owner`、`reason`（`died`/`fired`/`retired`/`departed settlement`/`business closed`/`unemployment`）都在 `LifeEvent._data`，而 `to_dict` 与 `_tabulate_event_data` 都丢弃 `_data` → 例如 `LeaveJob` 无法从 SQL 分辨是退休、被炒还是离村。
2. **无事件文本导出**：`str(event)` 只在 Python 侧可得；SQL/JSON 没有 `text` 列。
3. **无因果链接**：子事件（`LeaveJob`、`BusinessClosedEvent`、`ChangeResidenceEvent`、`BirthEvent`…）与父事件（`Retire`、`FiredFromJob`、`GetMarried`、`ChildBirthSystem`）之间没有 `parent_event_id`；只能靠"相邻 + 角色重叠 + 时间戳"猜（[推断]）。
4. **无地点/场景**：没有 `location` 列；角色无坐标（grid 已删）；"相遇/同处"只能从共享常去地点（`FrequentedLocations`）事后推，而由于 §2.4 的 `FrequentedBy` 缺陷，实际只有同企业关系。
5. **事件粒度 = 月**：同一个月内多个角色的多个事件 timestamp 相同；月内顺序只在 `GlobalEventHistory` 迭代序里（执行序），`events` 表按 `event_id` 或 `timestamp` 排都会丢失月内序（`event_id` 稀疏且被候选构造污染）。
6. **个人史不完整**：`ChangeResidenceEvent`、`DepartSettlement`、`DepartDueToUnemployment`、`GetPregnant` 的 partner、`FormCrush` 的 other 等角色的 `log_event=False` → 从"主角视角"看故事会缺搬家、离村、被暗恋、为人父等关键节点；`Death`、`BirthEvent`、`HaveChildEvent` 有 log=True 的角色。
7. **无状态快照/版本**：要判断"事件发生时 A 是否已婚"，只能用事件史重建（例如在它之前是否有 `GetMarried` 且之后是否有 `GetDivorced`）或读最终状态；没有"事件发生时的组件快照"。
8. **没有 salience / importance 概念**：事件无权重、无稀有度、无戏剧性度量；`event_type` 的"重大程度"需要自己定义（如 `Death`/`GetDivorced`/`BusinessClosedEvent` 高）。
9. **未注册事件类**（如 `PromotedToBusinessOwner` 虽会被 `Retire.execute` 派发并进入全局史，但不在 library；其事件类型名仍会出现在 events 表里）——按"17 个注册事件"做白名单会漏掉它。

### 5.3 若要加 Story Sifting：挂点对比（7 个候选）

| # | 挂点 | 锚点 | 能看到的事件 | 优点 | 代价/限制 |
|---|---|---|---|---|---|
| A | `EventManager.on_any_event(fn)`（或 `on_event` 精确按类） | `ecs.py:1127-1174` | 所有经 `Event.dispatch()` 的 `Event`；**在 `LifeEvent.dispatch` 的第一步**（`life_event.py:321` `super().dispatch()`）触发，**早于**写入历史与 `execute()` | 零核心修改；拿到的是活对象（可读 `_data`/`str()`/角色）；候选未抽中者不会触发；插件友好 | 监听器在 `execute()` **之前**被调 → 看到的是副作用前状态；子事件在父 `execute()` 内派发时也会逐个打到监听器（可重建因果但需自己维护栈）；监听器异常会中断整个模拟；核心零注册 → 无任何现成示例 |
| B | 改 `LifeEvent.dispatch`（在 `GlobalEventHistory.append` 之后、`execute` 之前或之后插入回调/资源） | `life_event.py:320-331` | 同上 | 能精确控制"执行前/后"、可携带父事件上下文（dispatch 栈 → `parent_event_id`）；一行级改动 | 改核心；需处理 `log_event=False` 分支（目前无调用方） |
| C | 包装/替换 `GlobalEventHistory.append` 或订阅其增长（自定义 resource 子类） | `life_event.py:444-473`；`simulation.py:122-146` 资源注入 | 所有被 `dispatch()` 的事件（含结构事件），带 `event_id` 与 `timestamp` | 不需改 dispatch；拿到的是已入史事件；可与 `DataTables` 对接 | 仍在 `execute()` 之前（append 在 execute 前）→ 看不到副作用结果；拿不到"是否被个人史记录"的标记；替换 resource 需要自定义 Simulation 初始化流程 |
| D | 新 System 插到 `UpdateSystems` 的 `LifeEventSystem` 附近（前或后） | `simulation.py:186-225`；`systems.py:782-835` | 每月读 `GlobalEventHistory` 增量（按已处理计数或 event_id 游标） | 与模拟同频；可读全量世界状态；System 可配置开关 | 要改 `simulation.py` 的系统装配；每月只跑一次（"故事线"延迟一个月）；需处理同月内多事件与跨月顺序（迭代序仍是执行序，可保留游标） |
| E | `DataCollectionSystems` 系统组（默认空） | `simulation.py:151-155`（`SystemGroup` 构造于 151-155；`DataCollectionSystems` 空组）；`data_collection.py:49-136` | 同上（每月），但**在 `UpdateSystems` 之前执行** → 读到的是上月末以来的事件 | 不改系统装配，只需 `sim.add_system(...)` 之类注册（[推断] 按 `SystemManager` 的 `add_child` 机制）；写 `DataTables` 自动进 SQL 导出 | 执行时机早于本月事件（月的"次日"才看到）；无父事件/数据 payload（除非单独改 `_data` 导出） |
| F | `LateUpdateSystems` 系统组（默认空） | `simulation.py:151-155`；`simulation.py:186-225` 的 `LateUpdateSystems` | 本月 `UpdateSystems` 执行完之后、`date.increment_month()` 之前 | **在线 sifting 最自然的挂点**：每月所有事件（含 `DeathSystem` 的死亡、`LifeEventSystem` 的抽签）都执行完再扫；可写 `DataTables` 到 `"story_threads"` 表 | 组是空的、要注册；同 D 的游标问题；仍无 payload（若未改 `_data` 导出） |
| G | 事后分析层：`create_sql_db` / `_tabulate_event_data` 扩展 + Polars/SQL | `data_analysis.py:128-178, 558-634` | 离线全量事件 + 组件快照 | 零核心风险；可用 SQL 窗口函数/时序模式；易迭代 sifting 规则；不拖慢模拟 | 受缺口表限制（payload/文本/父子/地点全要另补）；无在线触发；要自己补 `events` 列（`data`/`text`/`parent_event_id`） |

**建议**：如果目标是"研究/离线故事筛选"，选 **G + 小改 `to_dict`/`_tabulate_event_data`**；如果目标是"运行时给玩家推送故事线/触发剧情钩子"，选 **F（`LateUpdateSystems`）+ A（`on_any_event` 采集结构化 ledger）+ 修 `log_event` 缺口**。A 与 F 可以并用：A 负责"捕获每个事件及其 payload、维护父事件栈"，F 负责"每月对新增记录跑 sifting 规则"。

### 5.4 推荐落地架构：三层（Ledger → Index → Sift）

**Layer 0：结构化事件账本（ledger）**。不要复用 `GlobalEventHistory` 的活对象做 sifting（它在内存里持有所有事件对象、无序列化字段），而应加一个 append-only 的 `EventRecord`（dataclass/namedtuple），由 A 或 B 在 dispatch 时写入：

```
EventRecord(
  seq: int,                 # 单调执行序号（真实执行顺序，不受 event_id 稀疏影响）
  event_id: int,            # LifeEvent 自带 id
  event_type: str,          # 类名
  timestamp: str,           # "YYYY-MM"
  parent_seq: int | None,   # 由 dispatch 栈维护的父事件 seq
  roles: list[(role_name, uid)],
  data: dict,               # event._data（reason/is_owner/...）
  text: str,                # str(event)（可选，脱敏/去 (uid)）
  location_uid: int | None  # 若能从 roles/业务推得（如 business 角色）
)
```

改动清单（最小集）：
1. `LifeEvent.to_dict()`（`life_event.py:333-339`）追加 `"data": self._data`、`"text": str(self)`、`"parent_event_id"`（可选）；`_tabulate_event_data`（`data_analysis.py:128-178`）相应把 `data` 展平/JSON 列、加 `text`/`seq` 列。
2. `LifeEvent.dispatch`（`life_event.py:320-331`）维护一个模块级/世界级 dispatch 栈，把 `parent_event_id` 传给 `Event` 构造或写入 `EventRecord`。
3. 给结构事件的 `EventRole` 补 `log_event=True`（或改默认）——否则个人史重建不出搬家/离村/失业/怀孕。
4. 若走在线路线：新建 `StorySiftingSystem` 注册到 `LateUpdateSystems`，带 `cursor_seq`，每月取 `seq > cursor` 的记录跑规则，把命中的 `(thread_id, event_seq, salience, rule_name)` 写进 `DataTables`（自动被 `create_sql_db` 合并为表）。

**Layer 1：索引**。按角色 uid 建"事件倒排表"（参与过的事件 seq 列表）——这一步在 SQL 侧就是 `event_roles` 的 `(gameobject, event_seq)` 索引；在内存侧就是 `dict[uid, list[int]]`。另建关系时间线（哪些关系 trait 在哪些 seq 被加/删——目前需要解析 `str(event)` 或重建 `Traits` 表；[推断] 可在 ledger 里复用 `event_type` 已知结构）。时间窗查询用 `timestamp`（月）或 `seq`。

**Layer 2：sifting 规则**。建议把规则写成"带变量绑定的序列模式 + 时间窗 + 谓词"，例如：

```yaml
name: rise_from_nothing
window_months: 120
match:
  - event: StartANewJob        bind: {subject: A, business: F, job_role: R}
    then: JobPromotion         where: subject == A and business == F
    repeat: ">= 1"
    then: Retire               where: subject == A
  - event: PromotedToBusinessOwner   where: subject == A and business == F
salience: 0.9
```

在 Polars 里等价于：`events JOIN event_roles er ON event_id WHERE er.role='subject'` 得到 `(uid, event_type, timestamp, seq)` 的角色-事件长表，再按 uid 排序做窗口/自连接匹配（"A 的 StartANewJob 之后 N 月内 A 的 JobPromotion"等），完全可用 SQL 完成。**注意项目当前能匹配的"戏剧冲突"类型有限**：没有背德/欺骗/暴力/犯罪的显式事件；最接近"背叛"的只有 `GetDivorced`/`BreakUp`/`FiredFromJob` 的数值冲击与 trait 标签（§2.5）。若想要更丰富的故事母题，先补事件（例如"出轨"、"争吵"、"债务"、"事故"）再谈 sifting。

**Salience（重要性）建议**：项目没有现成概念，但事件类型天然可分层（`[推断]`，基于 §1 的数值冲击）：
- 高：`Death`、`GetDivorced`、`BreakUp`、`GetMarried`、`BirthEvent`/`HaveChildEvent`、`BusinessClosedEvent`、`Retire`、`PromotedToBusinessOwner`、`DepartSettlement`；
- 中：`StartDating`、`StartBusiness`、`StartANewJob`、`FiredFromJob`、`JobPromotion`、`DepartDueToUnemployment`、`BecomeEnemies`、`DissolveEnmity`、`FormCrush`；
- 低：`BecomeFriends`、`DissolveFriendship`、`JoinSettlementEvent`、`ChangeResidenceEvent`、阶段跃迁、`LeaveJob`、`LaidOffFromJob`（后者常是大事的"子事件"，宜并入父线）。
综合公式可参考：`salience(thread) = Σ w_e·type_weight(e) + α·(主角数跨度) + β·(时间跨度) + γ·(罕见事件稀有度) + δ·(涉及关系类型数)`；再按阈值输出 top-k thread 供上层模板或 LLM 润色。

### 5.5 评估结论

- **项目的"涌现叙事"是真实的**：17 个事件 + 关系 stat 漂移 + 关系 trait 的联动确实会在种子驱动下长出无法手工枚举的事件序列（恋爱→结婚→生子→配偶死亡→鳏居、就业→晋升→创业→破产等）。`docs/source/design-tips.rst`、`README` 反复强调"you don't write stories, you write rules that generate them"。
- **但它只做到"事件史"这一层**：没有筛选/结构/表达；所谓 "story" 就是 `str(event)` 串行。主报告"无 Story Sifting"的判断**复核为真**。
- 事件史本身对 sifting 是合格的"事实层"：有类型、时间戳、角色绑定；但 payload/因果/文本/个人史完整性/地点五个字段缺失，需要 §5.4 的小改才能支撑真正的 sifting。挂点上**零核心侵入选 G（事后）+ A（监听）**，**在线选 F**；不推荐 B/C（改核心/替换资源）除非要做官方级功能。

---

## 6. 关键数据结构字段表（速查）

> 字段的详细语义与坑见前文章节；本表供施工时直接对照（数量、类型、默认值均来自源码）。

### 6.1 `LifeEvent` 与 `EventRole`（`life_event.py:37-53, 223-348`；`ecs.py:160-196`）

| 结构 | 字段 | 类型/默认 | 说明 |
|---|---|---|---|
| `Event` | `_world` | World | 所在世界（事件派发与资源访问入口） |
| `Event` | `_event_id` | int | 构造时 `world.event_manager.get_next_event_id()` 分配（**候选构造即消耗**） |
| `EventRole` | `name` / `gameobject` / `log_event` | str / GameObject / bool=False | `.to_dict()` 只给 `{name, gameobject(uid)}` |
| `LifeEvent` | `_roles` | EventRoleList | 可取 `roles["x"]`（第一个）、`get_all("x")`（全部）、`get_first_or_none("x")` |
| `LifeEvent` | `_data` | dict（kwargs） | 如 `reason`、`is_owner`；**不进 to_dict** |
| `LifeEvent` | `_timestamp` | SimDate（copy） | 构造时当前月 |
| `LifeEvent` | `base_probability` | ClassVar float=0.5（226-228） | 基准项；子类覆写 |
| `LifeEvent` | `_considerations` | tuple[wrapper]（元类填） | 本类定义的 `@event_consideration` |
| `LifeEvent` | `event_id`（property） | int | — |
| `PersonalEventHistory` | `_history` | list[LifeEvent] | append 顺序；`to_dict()` → `{"events": [event_id...]}` |
| `GlobalEventHistory` | `_history` | dict[int, LifeEvent] | 键 event_id；插入序 = 执行序；`to_dict()` 键转 str |
| `EventConsiderations` | `_considerations_by_type` | dict[Type, OrderedSet[fn]] | `add_consideration(event_type, fn)` / `get_event_considerations(event_type)` |

### 6.2 关系与统计（`relationship.py:20-328`；`stats.py:24-346`；`helpers/relationship.py:18-71`）

| 结构 | 字段 | 类型/默认/约束 |
|---|---|---|
| `Relationship` | `owner` / `target` | GameObject / GameObject（有向边 owner→target） |
| `Relationships` | `_outgoing` / `_incoming` | dict[GameObject, GameObject]（键=对方，值=关系对象） |
| `SocialRule` | `preconditions` / `effects` / `is_outgoing=True` / `source=None` | list[Precondition] / list[Effect] / bool / object |
| `SocialRules` | `_rules` | list[SocialRule]；`to_dict() → {}` |
| 关系 `Stats` | `reputation` | base 0, bounds (−100, 100) |
| | `romance` | base 0, bounds (−100, 100) |
| | `compatibility` | base 0, **无界** |
| | `romantic_compatibility` | base 0, **无界** |
| | `interaction_score` | base 0, bounds (0, 10)（**effectively 无用**） |
| `Stat` | `_base_value` / `_value` / `_modifiers` / `_is_dirty` / `_min_value` `_max_value` / `_is_bounded` / `_is_discrete` | float / float / list[StatModifier]（按 order 升序）/ bool / float / float / bool / bool |
| `StatModifier` | `value` / `modifier_type` / `order` / `source` | float / FLAT=100, PERCENT_ADD=200, PERCENT_MULTIPLY=300 / int（默认 int(type)）/ object |

### 6.3 角色、职业、企业（`character.py`；`business.py`；`skills.py`；`traits.py`）

| 结构 | 字段 | 类型/默认 | 说明 |
|---|---|---|---|
| `Character` | `first_name`, `last_name`, `sex`, `species`, `age`, `life_stage` | str,str,Sex,GameObject,int,LifeStage | setter 同步 `gameobject.name`；`full_name` property 不含 uid |
| `LifeStage` | CHILD=0, ADOLESCENT=1, YOUNG_ADULT=2, ADULT=3, SENIOR=4 | IntEnum（character.py:15-22） | 阈值来自 Species：13/20/30/65 |
| `Species` | `adolescent_age`, `young_adult_age`, `adult_age`, `senior_age`, `lifespan`, `can_physically_age` | int×5, bool | `to_dict` 空{}？[推断：按 33-63 节] |
| `Pregnant` | `partner` / `due_date` | GameObject / SimDate | 到期 9 个月；`to_dict` 给 partner uid 与日期串 |
| `Occupation` | `job_role`（JobRole 组件）/ `business` / `start_date` | JobRole / GameObject / SimDate | 无全局唯一约束 |
| `Unemployed` | `timestamp` | SimDate | 失业起点（用于月数计算） |
| `JobRole`（组件） | `display_name`, `description`, `job_level`, `requirements`, `effects`, `monthly_effects`, `definition_id` | str,str,int,list,list,list,str | `requirements`/`effects` 无效；`monthly_effects` 每月永久 apply |
| `Business` | `name`, `owner_role`, `employee_roles`(dict[JobRole,int] 剩余岗), `district`, `owner`, `employees`(dict[GameObject, JobRole]) | — | 标签：OpenToPublic/PendingOpening/OpenForBusiness/ClosedForBusiness |
| `Skills` | `_skills` | dict[GameObject, Stat] | Stat bounds (0,255)；无消费者 |
| `Traits` | `_traits`(OrderedSet[GameObject]) / `_conflicting_traits`(set[str]) | — | `to_dict` 输出 trait uid 列表 |

### 6.4 住所、聚落、地点（`residence.py`；`settlement.py`；`location.py`）

| 结构 | 字段 | 类型/说明 |
|---|---|---|
| `ResidentialUnit` | `_owners`, `_residents`（OrderedSet[GameObject]） | `is_owner(g)`、`add_owner`、`add_resident`、`remove_*`；空置由 `Vacant` tag 标记 |
| `ResidentialBuilding` | 多单元容器 | 楼→unit 引用 [推断：按 132-170 节] |
| `Resident` | `residence` | GameObject（住所） |
| `District` | `name`, `description`, `settlement`, `population`(int), `residential_slots`, `business_slots`, `businesses`(OrderedSet), `residences`(OrderedSet) | 人口由事件手动 ±1；槽位由 add/remove 维护 |
| `Settlement` | `display_name`, `districts`(list[GameObject])；`population`（property = 各 district 之和） | — |
| `FrequentedBy` | `_characters`（OrderedSet[GameObject]） | **只有 helper 写入者（雇员/店主）** |
| `FrequentedLocations` | `_locations`（OrderedSet[GameObject]） | 只增不减；上限 4（到 4 冻结） |
| `LocationPreferenceRule` | `preconditions: list[Precondition]`, `probability: float` | `to_dict` {} |
| `LocationPreferences` | `_rules: list[LocationPreferenceRule]` | `score_location` 均值-否决；`to_dict` {} |
| `CharacterSpawnTable` | Polars DF：`name, spawn_frequency` | `to_dict` {} |
| `BusinessSpawnTable` | `name, spawn_frequency, max_instances, min_population, instances` | `to_dict` {} |
| `ResidenceSpawnTable` | `name, spawn_frequency, required_population, is_multifamily, instances, max_instances` | `to_dict` {} |

### 6.5 事件定义字段（`defs/base_types.py`、`defs/defaults.py`）

见 §4.1 表；补充 `Default*Def` 的 `instantiate` 行为：`DefaultCharacterDef` 加 9 个组件（Character, Traits, Skills, Stats, FrequentedLocations, Relationships, LocationPreferences, SocialRules, PersonalEventHistory）(`defaults.py:489-502`)，`DefaultBusinessDef` 给企业 GameObject 加 `Business`、`Traits`、`FrequentedBy`、`PersonalEventHistory`、`Stats`、`Relationships`、`SocialRules`（`defaults.py:783-802`），再 `initialize_name`、按 `open_to_public` 加 `OpenToPublic`、对 `self.traits` 逐个 `add_trait`；`DefaultResidenceDef` 加住宅组件（`defaults.py:380-409`）；`DefaultTraitDef` 用 `self.effects` 实例化 Effect（`defaults.py:85-108`，所以 `TraitDef.effects` 虽标 Deprecated 但仍在生效），`DefaultJobRoleDef` 则把 `requirements` 置 `[]` 而只保留 `effects`/`monthly_effects` 实例（`defaults.py:737-766`）。

### 6.6 关键常量与参数总表

| 常量/参数 | 值 | 锚点 | 用途 |
|---|---|---|---|
| `EVENT_PROBABILITY_THRESHOLD` | 0.5 | `systems.py:795` | 抽签候选门槛 |
| `base_probability` 默认 | 0.5 | `life_event.py:226` | 概率基准项 |
| 注册事件数 | 17 | `default_events.py:1900-1919` | 抽签类型数（未含 `PromotedToBusinessOwner`） |
| 结构事件数 | 13 | `events/defaults.py` | 不进 library |
| `CHANCE_NEW_RESIDENT` | 0.5 / 空置 unit / 月 | `systems.py:243` | 新移民概率 |
| 移民 life_stage 权重 | YA 5 / ADULT 2 / SENIOR 1 | `systems.py:269-273` | 无 CHILD/ADOLESCENT 移民 |
| 常去地点理想数 / 阈值 | 4 / 0.4 | `systems.py:502-504` | 文档写 "five"（漂移） |
| 地点打分基准 | 0.5 | `location.py`/文档 | `BASE_LOCATION_SCORE` |
| 被动关系漂移 CHANCE_OF_CHANGE | 0.05；`final = 0.05×(1+boost)`；boost≡1 → 0.10 | `systems.py:625-639, 652-666` | 每月每关系 |
| 生育健康/寿命（human） | adolescent 13 / young_adult 20 / adult 30 / senior 65 / lifespan 80 | `traits.json:997` 附近 | 阶段阈值 |
| 怀孕期 | 9 个月 | `default_events.py:813-820` | `due_date = now + 9 months` |
| 分娩后 fertility 变化 | base −0.2 | `systems.py:771` | 唯一自然 fertility 变化 |
| 退休继任门槛 | 0.6 | `default_events.py:901` | 与全局 0.5 阈值不同 |
| 离婚浪漫惩罚 | ex_spouse→initiator −25 | `default_events.py:662` | 单向 |
| 分手浪漫惩罚 | ex_partner→initiator −15 | `default_events.py:735`（约） | 单向 |
| 解雇声望/浪漫惩罚 | subject→owner −20/rep、−30/romance；owner→subject −10/rep | `default_events.py` FiredFromJob.execute | — |
| 失业月数归一 | min(1, months/6) | 多处 | `Unemployed.timestamp` 起算 |
| 朋友上限归一 | `min(n/8, 1)` | `BecomeFriends` | 朋友越多越难交新朋友 |
| 解雇条件 | `st + rel² ≤ 0.6`（过线） | `FiredFromJob` | 过线概率约 0.3（均匀假设） |
| health 初值 | 1000 − age×decay；decay=1000/lifespan | `defaults.py:635-641` | 人类：80 岁 0 血 |
| 默认系统顺序 | 13 个 Update 系统 | `simulation.py:186-225` | 见 §1.9 |

### 6.7 事件文本模板（`__str__`）——"故事原子句"清单

| 事件 | 模板（`{...}` 为角色/对象名，实际带 `(uid)` 后缀） | 锚点 |
|---|---|---|
| StartANewJob | `{subject} started a new job as a {job_role} at {business}.` | 200-208 |
| StartBusiness | `{subject} opened a new business, {business}, in the {district} district of {settlement}.` | 325-335 |
| StartDating | `{subject_0} and {partner} started dating.` | 459-462 |
| GetMarried | `{subject_0} and {subject_1} got married.` | 601-605 |
| GetDivorced | `{initiator} divorced from {ex_spouse}.` | 677-681 |
| BreakUp | `{initiator} broke up with {ex_partner}.` | 739-743 |
| GetPregnant | `{subject} got pregnant by {partner}.` | 822-827 |
| Retire | `{character} retired from their position as a {job_role} at {business}.` | 933-941 |
| DepartDueToUnemployment | `{subject} decided to depart from the settlement due to unemployment.` | 1030-1034 |
| BecomeFriends | `{subject} and {other} became friends.` | 1155-1158 |
| DissolveFriendship | `{subject} and {other} stopped being friends.` | 1242-1245 |
| BecomeEnemies | `{subject} and {other} became enemies.` | 1340-1343 |
| DissolveEnmity | `{subject} and {other} stopped being enemies.` | 1425-1428 |
| FormCrush | `{subject} formed a crush on {other}`（无句号） | 1517-1520 |
| TryFindOwnPlace | `{subject} moved out of their parent's home.` | 1581-1583 |
| PromotedToBusinessOwner | `{subject} was succeeded {former_owner} as the owner of {business}`（语法错误、无句号） | 1674-1682 |
| JobPromotion | `{subject} was promoted from {old_role} to {new_role} at {business}.` | 1794-1803 |
| FiredFromJob | `{subject} was fired from their role as a {job_role} at {business}.` | 1889-1897 |
| Death | `{character} died.` | 102-104 |
| JoinSettlementEvent | `{character} immigrated to {settlement}.` | 126-130 |
| BecomeAdolescent / YoungAdult / Adult / Senior | `{subject} became an adolescent.` / `… a young adult.` / `… an adult.` / `… a senior.` | 152-153, 175-176, 198-199, 221-222 |
| ChangeResidenceEvent | `{subject} moved into a new residence ({new_residence}) in the {district} district of {settlement}.` / `{subject} moved out of their residence.` | 304-318 |
| BirthEvent | `{subject} was born.` | 341-342 |
| HaveChildEvent | `{parent_0} and {parent_1} welcomed a new child, {child}.` | 372-378 |
| LeaveJob | `{subject} left their job as a {job_role} at {business} due to {reason}.`（无 reason 时省略 due to） | 456-471 |
| LaidOffFromJob | `{subject} was laid off from their job as a {job_role} at {business}`（无句号） | 599-606 |
| BusinessClosedEvent | `{subject}'s business {business} has closed for business.` | 673-676 |

> 模板里的"名字"来自 `GameObject.name`（带 `(uid)`），`job_role` 是 JobRole 组件的 GameObject（名字由 `DefaultJobRoleDef.initialize_name`? 见 defaults.py:737-766；其 `display_name` 是否用于文本——按代码文本用的是 `job_role` 的 `.name`，即 GameObject 名）。**若要做干净叙事文本，必须在导出层剥掉 `(uid)` 并把"名字"统一成 `Character.full_name`。**

---

## 7. 对自研 WorldBox-like 的可迁移设计

### 7.1 值得抄的 8 个模式（附代价）

1. **"考虑项均值 + 0 否决"的可解释概率模型**。优点：每个 consideration 是独立纯函数、易写易调、0 表示硬否决（与"不适用 -1"区分）、可外部注入；缺点：分母随正项数增长导致稀释、不是概率的严格校准（阈值 0.5 是门控）。迁移建议：保留"返回 [-1, 1] 的考虑函数"协议，但把聚合改成 `w0*base + Σ w_i*s_i` 后 `sigmoid`；或保留均值但**按权重**（分母用权和）并允许 0 否决。伪代码：

```
score = 0.5; total_w = 1.0
for c in considerations:
    s = c(ev);  if s == VETO: return 0.0
    if s > 0: score += w_c * s; total_w += w_c
p = score / total_w
if p < THRESHOLD: discard
weight = p ** GAMMA      # 抽签权重，放大高概率者
```

2. **"事件对象 = 可执行数据 + 有角色绑定的 GameEvent"**。`EventRole(name, gameobject, log_event)` 的多角色命名列表（`get_all("subject")`）让一个事件模板能同时绑定 2 个主角（婚姻、生育）——非常适合"关系事件"。迁移建议：事件定义里直接声明 roles（role 名 + 选取策略），把 `instantiate` 的"选角"逻辑数据化（选角策略：随机朋友/最高好感/同住者/同事…），这样新增事件零代码或极少代码。
3. **"关系 = 一等公民对象，带 stats + traits + rules"**。把 `spouse`/`friend`/`enemy`/`crush` 做成**边上的 trait**（可叠加、可移除、每个 trait 带 stat 修正与规则），比"关系类型枚举 + 单一强度值"表达力强得多（同一条边可同时是 spouse + colleague + enemy）。迁移建议：边用 struct + 类型化数组（不要每边一个 GameObject/entity，Neighborly 这样做导致 GC/内存/检索成本）；边的 trait 用位集或 id 列表；stat 修正用 `(source_id, stat_id, type, amount)` 表。
4. **"trait 作为可组合的规则束"（StatBuff / AddSocialRule / AddLocationPreference）**。数据驱动 + 可撤销（`remove_modifiers_from_source`）是好设计。迁移建议：保留"effect 有 apply/remove 对、remove 按 source 精确撤销"；给 effect 加优先级与堆叠策略（stacking rule）。
5. **"模板继承/变体 + 标签选择"的内容定义层**（`ContentDefinition` 的 extends/variants/tags + `get_with_tags` 的必需/可选标签）。迁移建议：用"必需 tags + 加权可选 tags"做加权随机选择很实用；但要（a）显式 `extra="forbid"` 或至少校验未知键；（b）extends 合并要做深度合并或列表拼接策略；（c）环检测；（d）变体 id 生成可并入 registry；（e）加引用完整性校验（species/job_role/with_id 等）。
6. **"事件史 + SQL 导出 + 批量实验"**（`GlobalEventHistory`、`create_sql_db`、`BatchRunner`、`DataTables`）。迁移建议：从第一天就把事件账本做成结构化（含 payload/父事件/文本/地点/序号），导出为 Parquet/SQLite；这比事后补要好一个数量级。
7. **可复现单一 RNG 种子 + 显式系统顺序**。`SimulationConfig.seed` → `random.Random(seed)` + 全局 `random.seed`；`UpdateSystems` 的固定顺序＝确定性。迁移建议：给每个子系统独立 RNG 流（子种子）以避免"插入一个新系统就打乱所有随机结果"；Neighborly 用单一 RNG，任何系统顺序/候选构造顺序变化都会改变全盘结果——调试/回放很痛苦。
8. **把"知识"（trait/social rule）与"机制"（consideration）分离成数据层**。Neighborly 的 personality traits → social rules → relationship stats 漂移，是一个完整的"性格→关系倾向"的极简链路（约 50 行 JSON + 1 个漂移系统）。自研可以把这条链路扩展成"性格→偏好→行为权重→关系演化"。

### 7.2 不要照抄的 8 个反模式

1. **查询即写入**：`get_relationship` 自动创建关系（§2.4）→ 一个只读判断会触发建边、规则应用、uid 分配。必须改 `try_get_relationship`（返回 None）与显式 `get_or_create`。
2. **事件 execute 里的隐式副作用链 + 无因果记录**：`Retire` → `LeaveJob` → `BusinessClosedEvent` → `LaidOffFromJob` → `LeaveJob` 递归嵌套，无父 id；且 `Death` 里 `DepartSettlement(...)` 漏 `.dispatch()` 静默失效。自研：每个 `dispatch` 必须带 `cause`；用统一 `execute_effects` 管线（幂等、可重放、可回滚到月末快照）；对"构造而未派发"的设置 lint/测试。
3. **同一语义散落多处**：职业变更在 7 个事件里手写 remove/add；关系 trait 增删在 10+ 处；`boss/employee` 方向在 `StartANewJob` 与 `PromotedToBusinessOwner` 相反。自研：用领域服务（`JobService.employ/fire/promote`、`RelationService.set_trait`）集中状态迁移与不变量检查，不要每个事件各写一份。
4. **没有类型约束的散装组件查询字符串**：`get_stat(obj, "reputation")`、`has_trait(obj, "friend")` 用字符串找组件；没有编译期检查。自研：枚举/常量/静态类型；至少用常量集中管理 id。
5. **"失活不销毁" + 永不回收**：`destroy_gameobject` 有 bug、`delete_entity` 几乎不调用、关系永不销毁、死亡/离村角色只在内存里 deactivate；长期运行会泄漏。自研：定期压缩（墓碑 → 真正删除/归档到列式存储）；关系用稳定 ID 的边表。
6. **枚举/标记导致的不变量靠约定**：房主/住户、population 计数、槽位计数、spawn table `instances` 计数都是手动维护，任一路径漏改就漂移（如 Death 不关店、不 decrement）。自研：能派生的数不要存（或做校验和/审计），关键计数走事务化服务。
7. **没有存档读档，也没有迁移**：`to_json` 单向，无版本字段（除 `__version__`）、无 schema 版本。自研：存档 = 事件账本（source of truth）+ 周期快照；或全量快照 + 迁移版本号。
8. **模板/文案硬编码在类里，且名字带 uid**：要本地化/换名字得改 Python；`__str__` 的 `(uid)` 污染。自研：叙事模板放数据（tracery/模板引擎），实体显示名与内部 id 分离。

### 7.3 自研"社会模拟/事件系统"蓝图（分层）

```
┌─────────────────────────────────────────────────────────────────┐
│ 时间层：Tick(日/周/月) → 阶段(Phases) 固定顺序（配置化，可开关）      │
│  Phase 0 环境/资源 → 1 需求/状态衰减 → 2 微观行为/移动 → 3 社交漂移  │
│  → 4 事件候选+抽签 → 5 事件结算(副作用/子事件) → 6 生命周期(生/死)   │
│  → 7 派生指标/导出 → 8 故事线 sifting/收集                         │
├─────────────────────────────────────────────────────────────────┤
│ 实体层：EntityId(稳定, 可复用代际) + 稀疏组件存储 (SoA)               │
│  角色: 需求(n) 特质(位集) 技能(映射) 职业(状态机) 位置(格/节点) 情绪(可选) │
│ 关系: 邻接表 (a,b,type,strength,attrs[],flags) 而不是每边一个实体     │
├─────────────────────────────────────────────────────────────────┤
│ 规则层：数据驱动事件定义(TOML/JSON)                                 │
│  event: id, phases, roles[{name, selector}], soft[{consideration, w}], │
│         hard[preconditions], outcomes[{effect}], text_template, cooldown │
│  聚合: p = sigmoid(b + Σ w_i s_i) ; 候选 = p ≥ τ ; 抽签权重 = p^γ      │
├─────────────────────────────────────────────────────────────────┤
│ 账本层：EventLedger（append-only, 结构化、带 seq/parent_seq/地点/文本）  │
│  → Parquet/SQLite → 分析/回放/故事筛选；快照 = 月度物化             │
├─────────────────────────────────────────────────────────────────┤
│ 叙事层：Sifter（离线规则/时序模式）+ Salience + 模板/LLM 润色         │
└─────────────────────────────────────────────────────────────────┘
```

- **事件定义的推荐字段**（自研示例，JSON/TOML 均可）：

```toml
[event.marry]
base = 0.0
roles = ["a:character", "b:character"]
[[event.marry.soft]]
id = "romance_toward"      # (a→b 的 romance.normalized)
weight = 2.0
[[event.marry.soft]]
id = "both_adult"          # 0/1
weight = 1.0
[event.marry.hard]
# 硬条件：二者都是成年人、非近亲、a 未婚
[event.marry.outcomes]
set_rel_trait = ["spouse"]
move_to = "a.residence"
[event.marry.text]
en = "{a.full_name} and {b.full_name} got married."
```

- **选角**：事件的 role selector 建议内置（随机/最亲近/同住/同事/最富/最敌对），并允许权重（如 `StartDating` 的"按 romance 加权选对象"）。

### 7.4 落地优先级（P0/P1/P2）

- **P0（地基，必须对）**：事件账本结构（seq/parent/roles/payload/text/location）；统一 `dispatch` 因果栈；关系边表 + 显式 trait/stat；确定性 RNG 分流；每个领域只一个状态迁移入口；测试用"事件史快照对比"。
- **P1（可玩性/深度）**：考虑项协议（加权 + 否决 + 外部注册）；硬/软条件分离；事件冷却与每个角色每月事件预算；关系漂移与事件冲击的数值调参（见 §1.7 表）；地点/常出没（修好双向索引，写进 FrequentedBy / 从 FrequentedLocations 对称维护）；事件文本模板数据化。
- **P2（叙事）**：Sifting 引擎（规则 DSL/时序查询）+ salience + 故事线存储与检视面板；模板/LLM 润色；多视角摘要（角色主视角/聚落史/世界编年史）。

---

## 8. 避坑清单（证据化，逐条带锚点与触发条件）

> 每条格式：**症状/触发** → **锚点** → **修复建议**。

1. **consideration 继承静默失效**：定义子类事件想复用父类考虑项时，`_detect_considerations` 用 `getattr(base_class, "considerations", [])`（少下划线）读不到 `_considerations` → 子类只收集自己的。`life_event.py:208, 220`。修：`getattr(base_class, "_considerations", ())`。
2. **职位要求恒真**：`return all([req(gameobject)] for req in self.requirements)` 把 bool 包成单元素列表 → 任何职位对任何人开放；叠加 `DefaultJobRoleDef.instantiate` 硬编码 `requirements=[]`。`components/business.py:308-310`；`defs/defaults.py:760`。修：`all(req(gameobject) for req in self.requirements)` 并让 `JobRoleDef.requirements` 真正实例化。
3. **被动漂移的互动加成恒为 1**：`interaction_boost = max(1.0, interaction_score.value/10.0)`，而 `interaction_score` bounds (0,10) → 恒 1.0，`final_chance` 恒 0.10；`interaction_score` 对行为零影响（主报告/ESSENCE 对此的描述有误）。`systems.py:633-639, 660-666`；`helpers/relationship.py:46-50`。修：`min(1.0, ...)` 或 `value/10.0` 去掉 floor；给 interaction_score 加消费方。
4. **FrequentedBy 与 FrequentedLocations 不互逆**：`UpdateFrequentedLocationSystem` 直接 `frequented_locations.add_location(location)`（564-569），从不写入 `location.FrequentedBy`；`MeetNewPeopleSystem` 只扫描 `FrequentedBy` → 候选池只剩企业雇员/店主；`remove_*_frequented_location` 对普通居民无效。`systems.py:561-569` vs `helpers/location.py:9-20`；`systems.py:838-889`。修：所有常去地点增删都走 `add_frequented_location`/`remove_frequented_location` 双向 helper。
5. **常去地点冻结**：`UpdateFrequentedLocationSystem` 只在 `len < 4` 时追加、从不移除旧地点；达到 4 后新店永不进入、关门企业永不退出；有放回 `rng.choices` + `not in` 去重可能少加。`systems.py:538-569`。修：每期重算候选（先移除不再满足阈值/已关闭的地点；`rng.sample`/无放回）。
6. **Death 的家庭驱逐静默失效**：`DepartSettlement(resident, "death in family")` 未调用 `.dispatch()` → 只构造不执行；本应"无 owner 的住所全员离村"不生效。`events/defaults.py:66-67`。修：`.dispatch()`；并加单元测试断言事件史中出现 `DepartSettlement`。
7. **重婚路径**：`StartDating.partner_already_dating` 对"对方已婚/已恋"只返回 0.05（不否决）；`GetMarried.instantiate` 只检查发起方无 spouse、不检查 partner 的 spouse。`plugins/default_events.py:408-417, 516-542`。修：已婚视为否决或把 partner 的 spouse 检查加入 `instantiate`。
8. **儿童可"因失业离村"**：`DepartDueToUnemployment.instantiate` 无条件返回；considerations 不检查 `life_stage` 也不要求持有 `Unemployed` → 从未工作的儿童在 `reliability.normalized ≥ 0.7` 时 P=(0.3+rel)/2 ≥ 0.5 可被抽中并 `DepartSettlement`（还会按 `Death` 式级联？不，`DepartSettlement` 只带走出走者的 spouse/child）。`default_events.py:954-956, 958-1024`。修：`instantiate` 要求 `Unemployed` 且 life_stage ≥ YOUNG_ADULT。
9. **离婚/分手概率算错**：主报告称 `(0.5+(1−r))/2 ≥ 0.5` 恒成立；实际 = 0.75−0.5r ∈ [0.25,0.75]，仅 r ≤ 0.5 过线。`default_events.py:620-625, 695-703`。修：更正文档；如果设计本意是"任何婚姻都有不低解体概率"，应改公式。
10. **生育是二值的**：`fertility = round(uniform(0,1))` → 0 或 1；年龄/性别系数只在创建时乘一次（`×0.4/×0.8/×0.5/=0`），`AgingSystem` 不更新 fertility；唯一后续变化是分娩 `−0.2`。导致"自然受孕"只发生在双方都掷到 1 的 ADULT（0.4+0.8=1.2）时，老年男性几乎无生育可能；且女性 SENIOR 的 fertility 恒 0（创建时即 0）。`defs/defaults.py:643-647, 689-703`；`systems.py:771, 572-602`。修：`uniform(0,1)` 不 round；年龄每阶段重算 fertility。
11. **`character_types` 的 `with_tags` 被丢弃**：`initialize_character_spawn_table` 的 `elif entry.with_id:`（252）应为 `with_tags`。`defs/defaults.py:241-269`。修：改条件并加测试。
12. **business/residence 的 `with_id` 条目覆盖字段被忽略**：`with_tags` 用 entry 值，`with_id` 用定义值（`tests/data/districts.json` 的 farm 覆盖失效）。`defs/defaults.py:198-210, 282-...`。修：两条路径统一用 entry 覆盖值（`entry.x or def.x`）。
13. **`AddSocialRule.apply` 丢 `is_outgoing`**：构造 `SocialRule(...)` 时未传 `is_outgoing=self.is_outgoing` → 永远 outgoing。`effects/effects.py:216-222` 与 231。修：补传。
14. **`remove_social_rule` 调 `add_rule`**：第一行把规则再加一次，导致规则移除不收敛/残留。`helpers/relationship.py:206`。修：`remove_rule(rule)` 并测试。
15. **社会规则只在建边时快照**：`add_relationship` 才跑 `check_preconditions`；之后 target 换 sex/加 trait 不重算；`retired` 等后加特质不回溯；`friendly` 无人添加 → `betraying` 永假；`family` 孤儿。`helpers/relationship.py:57-69`；`plugins/data/traits.json`；`plugins/default_events.py`（无 add_trait friendly/family）。修：规则改为"查询时评估"或关系 trait 变更时重估；清理孤儿 trait。
16. **继任者 boss/employee 方向反了**：`PromotedToBusinessOwner.execute` 给 `(new_owner→employee) "employee"`、`(employee→new_owner) "boss"`，而 `StartANewJob` 约定 `(employee→owner) "boss"`、`(owner→employee) "employee"`；`LeaveJob`/`LaidOffFromJob` 按后者清理 → 继任后 trait 清不掉。`default_events.py:1676-1678` vs 163-170；`events/defaults.py:414-440`。修：统一方向并抽 `set_boss_employee(owner, employee)`。
17. **店主死亡/离职不关店（僵尸企业）**：`LeaveJob` 店主分支只 `set_owner(None)`；`Death` 调 `LeaveJob` 不调 `BusinessClosedEvent` → 企业保持 `OpenForBusiness` 且没有 owner，员工继续上班；不 decrement `BusinessSpawnTable`。`events/defaults.py:423-429, 89-96`。修：`LeaveJob` 或 `Death` 对 owner 分支派发 `BusinessClosedEvent`（或另设 succession 流程）。
18. **`DefaultBusinessDef.initialize_name` 写错目标**：`elif self.name: ... = options.name`（空串）而非 `self.name`；且 `name_factories` 默认 `{}`、默认 factory `"default"` → 定义省略 name 会 KeyError。`defs/defaults.py:814-826`。修：赋 `self.name`；补全 name_factories。
19. **`CharacterDef.sex` / `stats` / `CharacterGenOptions.age` 是死字段**：`instantiate` 随机 sex（488）；`initialize_character_stats` 不读 `self.stats`（611-704）；无代码读 `options.age`。`defs/defaults.py:470-507, 533-570, 611-704`。修：要么实现，要么在文档标 dead。
20. **`options.life_stage is not ""` 身份比较**：`defs/defaults.py:542`。传非 intern 空串时 `LifeStage[""]` → `KeyError`；应 `!= ""` 或 `if options.life_stage:`。
21. ** Traits() 加两次**：`DefaultCharacterDef.instantiate` 492 行与 `initialize_traits` 576 行各 `add_component(Traits())` → `_component_types` 重复；依赖 `add_component` 的先删再加未去重。`defs/defaults.py:492, 576`；`ecs.py`（`add_component`）。修：删掉 576 行。
22. **个人史缺关键事件**：`EventRole.log_event` 默认 False；`ChangeResidenceEvent`、`DepartSettlement`、`DepartDueToUnemployment`、`GetPregnant.partner`、`FormCrush.other` 不记入个人史。`events/defaults.py:236-241, 479`；`default_events.py:758, 951, 1440-1441`。修：给应该被记住的结构事件设 `log_event=True`（并评估历史体积）。
23. **event_id 稀疏且非执行序**：候选构造就分配 id；被丢弃的候选占号。`ecs.py:170-172`；`systems.py:809-818`。修：给 `dispatch` 时分配 `seq`；或只在 dispatch 时 set id。
24. **导出的 payload 丢失**：`LifeEvent.to_dict` 不输出 `_data` 与文本；`_tabulate_event_data` 只取 type/id/timestamp/roles。`life_event.py:333-339`；`data_analysis.py:128-178`。修：补 `data`/`text`/`parent_event_id`/`location`。
25. **EventManager 监听只是精确类型匹配、无异常隔离、零核心使用**：`on_event` 仅按 `type(event)` 查表；`on_any_event` 可用但无注册；任一监听器异常冒泡中断模拟。`ecs.py:1127-1174`。修：自研用类型继承匹配 + try/except 隔离 + 事件优先级。
26. **`Event.__eq__` 与非 Event 比较直接抛 TypeError**：把事件放入集合/比较混排会炸。`ecs.py:193-196`。修：返回 NotImplemented。
27. **名字带 `(uid)` 污染文本**：`GameObject.name` setter 强行 `f"{value}({uid})"`；事件文本与关系名都用它。`ecs.py:297-300`。修：显示名与内部键分离；导出时 strip。
28. **多个 `to_dict` 返回 `{}` 导致导出缺失**：`SocialRules`、`LocationPreferences`、`SocialRule?`、三张 SpawnTable。`relationship.py:325-328`；`location.py`（`to_dict` 空）；`components/spawn_table.py`。修：导出真实字段或至少在文档说明。
29. **Pydantic `extra="ignore"` + 无引用校验 + 无环检测的 extends**：拼错字段静默；`extends` 环 → RecursionError；缺父 → KeyError；variants 缺 `name` → ValueError；`variants`/`TraitDef.effects` 的 `default_factory=dict` 类型错。`base_types.py:40, 238`；`definition_compiler.py:54-118`；`libraries.py:94-118`。修：`model_config = ConfigDict(extra="forbid")`；加引用校验与环检测；修 default_factory。
30. **关系只增不减 & 查询自动建边**：`get_relationship` 自动 `add_relationship`；`destroy_relationship` 零调用；`get_relationships_with_traits` 不过滤 Active。`helpers/relationship.py:74-97, 119-141, 144-167`。修：只读查询返回 None；`deactivate_relationships` 之外做周期清理。
31. **`GlobalEventHistory` 无限增长**：持有全部 LifeEvent 强引用（含 `_data` 与角色对象引用 → 阻止 GC）。`life_event.py:444-473`。修：历史改为轻量记录（seq, type, timestamp, role uids, data）并可溢出到磁盘。
32. **`business.owner_role` 空置时 `get_open_positions`**：owner_role 不在 employee_roles 里（[推断] 按 `get_open_positions` 实现返回剩余 >0 的 employee_roles），所以无主企业不会自动被 `StartANewJob` 补 owner；只有 `StartBusiness`（PendingOpening 路径）会设 owner → 僵尸企业永不恢复。
33. **`JobRole.monthly_effects` 永久叠加**：`JobRoleMonthlyEffectsSystem` 每月 `effect.apply(character)` 不去重、不撤销 → 若是 StatBuff 则每月加一次；`JobRole.effects` 完全没被应用。`systems.py:892-906`；`defs/defaults.py:761-762`。
34. **`StartBusiness` 无 base 覆盖（0.5）**：文档/主报告若称其 base 为 0 是错的；且其 `has_job_consideration` 对有职业者 0 否决，`instantiate` 只看 life_stage ≥ ADOLESCENT。`plugins/default_events.py:211-335`。
35. **`PromotedToBusinessOwner` 未注册**：类有 base 0.4 与 considerations，但 `instantiate` 恒 None，且不在 `load_plugin` 列表；只由 `Retire` 直接构造；若误注册进 library，抽签时也永远 `instantiate() is None`。`default_events.py:1589, 1636-1638, 1900-1919`。修：明确文档或删除伪路径。
36. **`StartDating` 不检查对方意愿**：`instantiate` 仅按 subject→target 的 romance>0 选人；`subject_has_crush/other_has_crush` 是对称的 0.7/0.2，但 target 对 subject 的 romance 低也可被选为候选并可能过线（P 含 r_other² 但 base 0.5+crushes 可抵消）→ 单向逼婚式匹配。`default_events.py:419-457, 360-406`。修：instantiate 过滤 target→subject romance>0 或加互惠项权重。
37. **`GetDivorced`/`BreakUp` 只由发起方驱动**：共用同一个 `romance(subject→partner)` 单向值，且 `execute` 只扣对方 romance 单向（−25/−15），发起方的 romance 不变（改的是 `ex_spouse` trait 带来的 −20 修正）。`default_events.py:620-681, 695-743`。设计取舍而非 bug，但要做"关系是双向的"时注意。
38. **`FiredFromJob` 惩罚方向与量纲**：只写 subject→owner 与 owner→subject 的 reputation/romance base，不创建/升级 enemy trait；`owner==subject` 被 `instantiate` 排除（不能自炒）。`default_events.py:1860-1897`。
39. **儿童/婴儿参与抽签**：`LifeEventSystem` 对所有 `(Character, Active)`（含 0 岁婴儿）；除 `DepartDueToUnemployment` 外还有哪些事件能对婴儿过线？`TryFindOwnPlace`/`StartDating`/`GetMarried`/`StartBusiness`/`StartANewJob`（life_stage 守卫 + 0.9? StartANewJob 的 CHILD→0.0 否决；StartBusiness CHILD→instantiate None；StartDating ≤ADOLESCENT→None；GetMarried <YA→None；TryFindOwnPlace <YA→None）；`FormCrush`/`BecomeFriends`/`BecomeEnemies`：instantiate 无 life_stage 守卫，任何有 outgoing 关系的 Active 角色（含婴儿）都可被选中并过线（`BecomeFriends` 需要 rep>0，婴儿没关系则无候选；一旦被 `get_relationship` 建了边，就可能被抽中）。`plugins/default_events.py:1100-1158, 1280-1343, 1431-1520`。修：给婴儿/儿童加年龄守卫或排除。
40. **`SystemGroup.add_child` 排序与文档不符**：`ecs.rst:50-54` 把 EarlyUpdate 写在 DataCollection 之前；代码顺序为 Initialization → DataCollection → Early → Update → Late（`simulation.py:151-155`）。且 Early/Late/DataCollection 默认空。修：以代码为准。

---

## 9. 未验证项 / 待核验清单（诚实边界）

- `Become*Event` 与 `ChangeResidenceEvent` 的 `execute` 细节：我只核对了 `__str__` 与已知副作用；`AgingSystem` 如何更新 `life_stage`（`systems.py:572-602`）未逐行重读，`Departed/Deceased` 的 trait 集合依赖声明来自前一轮阅读。
- `DefaultBusinessDef.instantiate` 的完整组件组合（是否给 Business GameObject 也加 `Stats`/`Traits` 之外的 `JobRole` 等）见 `defs/defaults.py:783-802` 未逐行重读；本文只引用了 `Business` 字段与 `open_to_public`/`traits` 的结论。
- `initialize_character_skills` 对 `value_range` 的解析方式（`"min-max"` 字符串如何拆）未逐行核对（§4.1 标注了 [推断]）。
- `District.__init__` 是否把 `_name` 同步到 `gameobject.name`：据前轮阅读只设 `_name`；未在 §6 给出强断言。
- `JobRole`/`Skill`/`Species`/`Trait` 定义对象的 `name` 与 `display_name` 的初始化（`DefaultJobRoleDef.initialize_name` 等）未逐行核对；§6.7 的"文本用 GameObject.name"基于事件模板里 `job_role.name` 的调用形态。
- `UpdateFrequentedLocationSystem` 已重读全文（483-569），确认无旧地点清除逻辑；但"达到 4 个后永不更新"的行为是否被其它系统（如 `ChangeResidenceEvent`/`BusinessClosedEvent`）绕过——`BusinessClosedEvent` 只清雇员侧，居民侧不清；[推断] `ChangeResidenceEvent` 也不改 `FrequentedLocations`（其 execute 未见相关调用）。
- `DataTables`/`BatchRunner`/`Metric` 的完整 API 行号未逐条列出（本文引用 `data_collection.py:49-136` 与 `data_analysis.py` 的入口级锚点）。
- 各个 `Default*Def` 在 `Compile*Systems` 中究竟何时实例化（是编译期 instantiate 还是仅注册定义）——我引用时标了 [推断]，需要逐行看 `systems.py:413-480` 才能确认，不影响 §1/§2 的结论。
- 文档与主报告核对：本文只复核了主报告的 `GetDivorced/BreakUp` 概率句、`interaction_score` 作用、`DepartSettlement.instantiate` 一律 None 的表述、`LifeEventMeta` 继承文档；其他与主报告重复的机制（GC bug、add_component、Event 总线等）已直接标注"主报告已列"，未另起证明。
