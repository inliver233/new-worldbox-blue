# Agent Note: 多父 YAML 原型继承与下游 Partial Prototype 覆盖

Status: implemented

## Problem

SS14 的内容（实体、反应、施工图、HTN 任务、实体表、Shader 等）以大量 YAML 原型表达，并由上游持续更新。上游与下游 fork（乃至 fork of fork）都需要修改同一批原型，但不能每次合并都产生冲突。另一方面，实体种类之间存在大量“共享一组组件与字段”的复用需求（如所有毛绒玩具共享 `Item`/物理/声音组件，只改 `Sprite.state`）。需要一个既有复用能力、又能让下游在不编辑原文件的前提下增删改内容的原型系统（`src/en/ss14-by-example/yaml-inheritance-guide.md:1-130`；`src/en/robust-toolbox/partial-prototypes.md:3-21`）。

## Decision

原型系统采用“可多父继承的 YAML 原型 + 继承开关属性 + 独立 Partial Prototype 合并层”。

- **多父继承规则**（`yaml-inheritance-guide.md:116-130`）：原型可无父、单父或列表多父；未在 YAML 设置的字段取 C# 定义默认值；多父时组件与字段分别继承；**每个字段取第一个在 YAML 中设置了该字段的父原型**；子原型重设字段即覆盖，且是整体替换（List/HashSet/Dictionary 不合并）；**不能删除继承来的组件**，只能另建不含该组件的抽象父。`abstract: true` 的原型不可生成、不进 F5 生成菜单、被集成测试忽略；仅想在生成菜单隐藏但仍可代码生成则用 `categories: [HideSpawnMenu]`（`yaml-inheritance-guide.md:132-185`）。
- **继承行为注解**：`[AlwaysPushInheritance]` 使映射条目级下推、List/HashSet/Dictionary 合并（代价是无法在子类删除条目）；`[NeverPushInheritance]` 禁止下推（用于 `abstract` 等）；`[DataDefinition]`/`[ImplicitDataDefinitionForInheritors]`/`[MeansDataDefinition]`（如 `[Prototype]`）决定哪些类参与数据定义与合并（`src/en/robust-toolbox/serialization.md:52-102,200-205`；`yaml-inheritance-guide.md:256-293`）。自定义可继承原型实现 `IInheritingPrototype`，提供 `Parents` 与 `Abstract` 数据字段（`yaml-inheritance-guide.md:187-239`）。
- **Partial Prototype 层**：`/Resources/PartialPrototypes/partialPrototypes.yml` 按顺序列目录/文件，按序应用到原始原型；fork of fork 可各自追加（`partial-prototypes.md:13-21,309-310`）。节点合并规则：Mapping 增/改键，`!Remove` 删键（可带值匹配）、`!Clear` 清空后加；Sequence 追加，`!Index`/`!CombineIndex` 可定位；值与序列混合按序列处理（`partial-prototypes.md:59-207`）。
- **实体 `components` 特例**：内部按字典处理，支持 `- !Remove type: MyComponent` 删除组件、`- type: MyComponent` 追加、给出字段则合并修改，且组件顺序无关（`partial-prototypes.md:209-239`）。其他标签：`!PartialOnly`（无原版时不创建、不受 `partialNoOriginalError` 影响）、`!Partial:n`（标记外部文件为 partial）、`!PartialModified`（引擎内部，禁止手写）（`partial-prototypes.md:241-290`）。
- **校验**：`IPrototypeManager.ValidateDirectory(partialNoOriginalError)` 可把“悬空 partial”视为错误，`Content.YAMLLinter` 可开启（默认关闭以兼容多 fork 共享内容）；YAML Linter 会尝试反序列化并校验所有原型与字段（`partial-prototypes.md:286-290`；`src/en/general-development/tips/debugging-tools.md:33-37`）。

## Alternatives considered

- **下游直接编辑上游 YAML 文件** — 最强理由：无需额外合并语义，工具链最简单，所有 YAML 工具都能处理。被否原因：上游更新必然与下游修改冲突，fork 越多冲突越重；Partial Prototype 正是为了“不修改原文件、不产生合并冲突”而引入（`partial-prototypes.md:3-5`）。
- **只允许单父继承 + 复制整份原型覆盖** — 最强理由：继承语义简单可预测，不会出现多父顺序困惑。被否原因：大量内容（如毛绒玩具、门、武器）需要组合来自不同父原型的属性；复制整份会导致上游改动无法流入且重复膨胀。系统改为多父 + 首父优先规则（`yaml-inheritance-guide.md:49-121`）。
- **用 YAML merge key / 简单字典深合并统一所有字段** — 最强理由：符合直觉，列表与字典自动合并，减少下游重复书写。被否原因：对多数游戏数据“列表语义是替换而非合并”更合理（如 tags 覆盖），统一深合并会让子类无法移除继承条目、也会令 `components` 删除组件变得困难；因此默认整体替换，只用 `AlwaysPushInheritance` 显式选择合并，并对 `components` 单独走字典特例（`yaml-inheritance-guide.md:122-130,256-279`；`partial-prototypes.md:209-239`）。

## Consequences

- **收益**：内容复用高（引用“第一个在 YAML 设置该字段的父”即可组合）；上游与下游内容可分离；Partial 原型支持增/删/改组件、改字段、插入列表、复用原型变体与热重载，并支持 fork of fork；校验工具可发现悬空 partial 与反序列化错误。
- **代价与已知上限**：继承规则反直觉——列表字段覆盖不合并、`tags` 常被遗漏、不能删除父组件、多父顺序敏感；Partial 依赖 `!CombineIndex` 改上游列表会在上游重排时静默破坏、`!Clear` 会屏蔽上游未来新增、不能删除整个原型、`parent` 未 `!Clear` 可能产生重复父导致加载卡住；Partial 的“部分合并”语义让最终原型更难静态推理；`ValidateDirectory(partialNoOriginalError)` 默认关闭会隐藏过期 partial。
- **重访信号**：上游引入更细粒度的“逐字段选择继承行为”的 YAML 语法（文档链接的 RobustToolbox issue #5141 等讨论）后，应重新评估 `AlwaysPushInheritance` 与 `!Clear` 的使用规范；若下游 fork 数量增长导致 partial 悬空增多，应开启 `partialNoOriginalError` 并在 CI 中检查。

## Verification

- 继承行为与示例：`yaml-inheritance-guide.md:6-113`（TestItem1-6 例子）、`:116-130`（规则）、`:187-293`（自定义可继承原型与继承开关）。
- Partial 行为与标签：`partial-prototypes.md:13-56`（应用顺序示例）、`:58-120`（节点规则）、`:209-251`（特例与标签）、`:253-316`（使用边界与 FAQ）。
- 校验入口：`debugging-tools.md:33-37`、`partial-prototypes.md:286-290`。
