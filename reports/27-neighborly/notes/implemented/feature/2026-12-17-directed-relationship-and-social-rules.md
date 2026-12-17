# Agent Note: 以有向关系图、可逆特质效果束与社会规则建模人际社会

Status: implemented

## Problem

社会模拟需要表达大量不对称、带状态、可被规则修改的人际关系：A 可能暗恋 B 但 B 无感；同事关系会提升互动频率；亲属关系抑制恋爱倾向；性取向会改变对特定性别对象的好感。若把“好感、关系状态、来源修正”都写成角色上的固定字段或硬编码 if 分支，每增加一种关系状态或社会规范都要改角色类与所有相关系统，且无法由数据作者扩展。Neighborly 需要一种可组合、可撤销、数据可配置的关系模型。

## Decision

Neighborly 把每条有向人际边做成独立 GameObject，并把关系状态、数值修正与规则全部做成组件与可撤销效果：

- **有向关系实体**：`Relationship(owner, target)` 组件挂在独立实体上，`add_relationship` 为其挂 `Stats`、`SocialRules`、`Traits` 三个组件并建立 5 个有界/无界属性：`reputation`[-100,100]、`romance`[-100,100]、`compatibility`、`romantic_compatibility`、`interaction_score`[0,10]（`src/neighborly/helpers/relationship.py:18-71`、`src/neighborly/components/relationship.py:20-62`）。角色侧的 `Relationships` 组件用 `outgoing`/`incoming` 两个 `dict[GameObject, GameObject]` 做 O(1) 邻接索引（`src/neighborly/components/relationship.py:65-251`）。
- **关系状态即特质**：`dating`、`crush`、`spouse`、`parent`、`child`、`sibling`、`step_parent`、`boss`、`employee`、`coworker`、`friend`、`enemy`、`widow` 等全部是 `TraitLibrary` 中的特质实例，由事件增删（`src/neighborly/simulation.py:263-463`、`src/neighborly/plugins/default_events.py:352-357, 544-551`、`src/neighborly/plugins/data/traits.json`）。查询“某角色所有带某特质的关系”用 `get_relationships_with_traits(subject, *traits)`（`src/neighborly/helpers/relationship.py:144-167`）。
- **特质是可逆效果束**：`Traits.add_trait/remove_trait` 检查冲突特质并调用 `Trait.apply/remove`，后者对每个 `Effect` 执行 `apply/remove`（`src/neighborly/components/traits.py:87-107, 148-202`）。内置效果 `StatBuff` 用带 `source` 的 `StatModifier` 修改属性、`IncreaseSkill` 永久加技能、`AddLocationPreference` 加地点偏好规则、`AddSocialRule` 加社会规则（`src/neighborly/effects/effects.py:27-249`）。
- **社会规则数据化**：`SocialRule(preconditions, effects, is_outgoing, source)` 在创建新关系时按“拥有者出向规则 / 目标入向规则”自动套用，并可在规则新增时回溯应用到既有关系（`src/neighborly/helpers/relationship.py:57-71, 170-194`）。例如 `traits.json` 中 `gullible` 给所有关系 `reputation+5/compatibility+3`，`attracted_to_men` 用 `TargetIsSex: MALE` 只对男性目标给 `romance+15/romantic_compatibility+5`，`family/parent/child/sibling` 用负 `romance` 防止亲属间产生婚恋（`src/neighborly/plugins/data/traits.json`、`src/neighborly/preconditions/defaults.py:128-151`）。
- **关系随时间的被动演化**：`PassiveReputationChange` 与 `PassiveRomanceChange` 每月对每条活跃关系以 `0.05 × (1 + max(1, interaction_score/10))` 的概率，把 `compatibility` / `romantic_compatibility` 加到 `reputation` / `romance` 基础值上（`src/neighborly/systems.py:621-672`）；`MeetNewPeopleSystem` 每月按 `sociability.normalized` 概率让角色在共享常去地点的人中按共享地点数加权相识，并把共享数计入 `interaction_score`（`src/neighborly/systems.py:838-889`）。

## Alternatives considered

- **把好感度作为角色上的固定字典/数值**：实现简单、内存少；但无法给单条关系挂特质与来源可追踪的修正，也无法让规则按“关系目标是否具有某特质”动态生效；更无法自然表达“关系本身是实体、可独立被事件引用与序列化”（Neighborly 的事件角色、关系历史与导出都依赖关系是 GameObject）。
- **用静态种族/派系关系矩阵**：适合《王国风云》式固定文化/宗教关系；但关系会随职业、居住、婚姻、友谊不断变化，矩阵无法承载个体差异与历史状态，也无法让“新认识的人自动继承某特质带来的偏见”（Neighborly 通过在 `add_relationship` 时套用角色 `SocialRules` 解决）。
- **在系统代码里硬编码规则（如 `if has_trait(subject, "gullible")`）**：性能更好、调试直接；但每次新增社会规范都要改核心代码，违背“内容作者写 JSON 即可扩展”的目标，也无法让模组通过 `EffectLibrary/PreconditionLibrary` 注入新规则类型。

## Consequences

- **收益**：关系状态、数值修正与社会规范全部可数据化与组合；`add_trait`/`remove_trait` 的可逆契约有单测保障（`tests/test_relationship.py:93-115` 验证加 `gullible` 后既有/新建关系 reputation 变为 5、移除后既有关系回到 0）；`Stat` 的修正器排序与脏标记让属性叠加有确定公式（`src/neighborly/components/stats.py:169-201`）。
- **代价与已知上限**：每个“已认识的角色对”产生两条关系实体与大量组件，长跑下关系图 O(E) 增长且无剪枝；`remove_social_rule` 第一行误调 `SocialRules.add_rule(rule)`（`src/neighborly/helpers/relationship.py:206`），导致移除带 `AddSocialRule` 的特质后，角色 `SocialRules._rules` 仍残留该规则，既有关系效果虽被撤销，但之后新建的关系会再次套用——迁移时必须修正并补“移除后新建关系”的回归测试；`Remove_trait` 依赖 `source` 指针手工回溯，`StatBuff` 等效果的 `remove_modifiers_from_source` 是 O(修正器数) 线性扫描。
- **对自研项目的迁移要点**：保留“关系即边实体 + 特质表状态 + 规则数据化”的建模；但 WorldBox 级人口必须把关系对象改为纯 ID 对/列式存储并限制“认识”规模；`interaction_score` 的被动漂移公式与 `MeetNewPeopleSystem` 的共享地点加权可直接复用做轻量社交网络。与事件选择的配合见 [概率考虑式人生事件](../architecture/2026-12-17-event-driven-life-event-core.md)。
