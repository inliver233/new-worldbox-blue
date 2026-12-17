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
