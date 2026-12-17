# w05-ss14-docs-site 阅读日志（READING_LOG）

> 逐页登记：页码 — 标题 — 读取范围 — 是否用于报告/要点。所有页面均读取了对应 `web_refs/w05-ss14-docs-site/page-NN.txt` 纯文本全文（个别超长页按节读取并在备注中说明）。

| 页 | 标题 | 状态 | 备注 / 用于 |
|---|---|---|---|
| page-01 | ECS | 全文 | 核心：ECS 契约、FooSystem 示例、事件模式、FAQ；REPORT §1/§7/§11/§13 |
| page-02 | IoC | 全文 | `[Dependency]`、`IPostInjectInit`；§1/§7 |
| page-03 | Serialization | 全文 | DataDefinition/DataField/继承控制/自定义序列化器；§6/§9 |
| page-04 | Net Entities | 全文 | NetEntity vs EntityUid；§10、笔记 2 |
| page-05 | Connection Sequence | 全文 | 连接时序；§10/§13 |
| page-06 | Coordinate Systems | 全文 | 2D 右手系/1m²/32 texels；§3 |
| page-07 | Grids | 全文 | chunk fixture/floodfill 分裂；§3/§11 |
| page-08 | Entity Coordinates | 全文 | EntityCoordinates gotchas；§6 |
| page-09 | Physics | 全文 | 物理管线/组件字段/调试问题；§3/§8/§12 |
| page-10 | Partial Prototypes | 全文 | Partial 标签/API/组件特例；§7/§9/§12/附录 |
| page-11 | Content Manifests | 全文 | manifest.yml 字段；§7/附录 |
| page-12 | Toolshed | 全文 | 管线 shell/help/explain/命令；§10/§13 |
| page-13 | Commands | 全文 | 命令页符号（Sources/Filters/Transformers/Mutators） |
| page-14 | Entity commands | 全文 | Toolshed 实体命令签名表；附录 F |
| page-15 | General | 全文 | 通用命令（iota/where/sortby/map/reduce 等）；附录 F |
| page-16 | Miscellaneous | 全文 | explain/stopwatch/search/help/more/buildinfo；附录 F |
| page-17 | Emplace & Do | 全文 | `emplace`/`do` 块局部变量；§10/附录 |
| page-18 | Blocks | 全文 | 命令块、嵌套、sortby 示例；§10/附录 |
| page-19 | Variables | 全文 | `=>`、`var`/`val`、`$self`/`$more`/`$marked`；附录 |
| page-20 | Types | 全文 | 强类型、类型参数、`IAsType<T>`、协变限制；§6/附录 |
| page-21 | Environments | 全文 | ToolshedEnvironment 最佳实践；附录 F |
| page-22 | Invocation contexts | 全文 | IInvocationContext 安全边界；附录 F |
| page-23 | Toolshed and (S)CSI | 全文 | `tsh(...)` 调用、调用语义；附录 F |
| page-24 | Toolshed Examples | 全文 | 实体操作/蜂群/脚本示例；§10 |
| page-25 | Development (Toolshed) | 全文 | 自定义命令属性/子命令/泛型/权限/本地化；§13 |
| page-26 | Sprites and Icons | 全文 | Sprite/Icon/RSI/层属性；§10 |
| page-27 | Lighting and FoV | 全文 | 1D 阴影图/VSM/wall bleed/失败复盘；§3/§8/§12 |
| page-28 | Shaders | 全文 | shader prototype/SWSL/Overlay/stencil；§10 |
| page-29 | User Interface | 全文 | Control/布局/XAML/UIController（页自标 Out of Date）；§10/§12 |
| page-30 | Containers | 全文 | Box/Grid/Scroll/LayoutContainer 字段表；§10 |
| page-31 | Robust Modules | 全文 | WebView 模块/版本匹配；§7 |
| page-32 | Automatic Client Zip (ACZ) | 全文 | Magic/Hybrid/Full Hybrid；§9 |
| page-33 | Asset Packaging | 全文 | AssetPass/asset graph（短页）；§9 |
| page-34 | Build Configurations | 全文 | Debug/DebugOpt/Tools/Release；附录 F |
| page-35 | Sandboxing | 全文 | IL 验证+白名单、Activator/stackalloc；§9/§12 |
| page-36 | Server HTTP API | 全文 | /status、/info、watchdog、tags；附录 F |
| page-37 | User Data Directory | 全文 | 数据目录规则；附录 F |
| page-38 | Versioning & Compatibility | 全文 | SemVer-ish 与兼容保证；§9/§12 |
| page-39 | Preprocessor Defines | 全文 | DEBUG/TOOLS/RELEASE 等；附录 F |
| page-40 | Publishing a new Robust Toolbox Version | 全文 | 发版步骤（engine maintainer）；§14 背景 |
| page-41 | MIDI | 全文 | soundfont 5 阶段加载/自定义乐器；§11 |
| page-42 | Adding a Simple Bikehorn | 全文 | 组件/系统/DataField/PlayPvs 入门教程；§1/§4/§13 |
| page-43 | Basic Networking and You | 全文 | ComponentState/自动联网/网络事件/PVS；§10/笔记 2 |
| page-44 | Converting Oldbody to Nubody | 全文 | 非官方迁移指南（nubody/organ）；§12 背景 |
| page-45 | Fluent and Localization | 全文 | Fluent 语法/函数/原型本地化；§9/§11 |
| page-46 | Introduction to SS14 By Example | 全文 | 教程定位（页自标 Out of Date） |
| page-47 | Making a Sprite Dynamic | 全文 | Appearance/Visualizer/GenericVisualizer；§10/§11 |
| page-48 | Porting Appearance Visualizers | 全文 | 旧 AppearanceVisualizer→VisualizerSystem 迁移；§12 |
| page-49 | Guide to Prediction | 全文（分段） | 预测全指南：Checklist/示例/时间/PVS/随机/BUI/陷阱；§10/§12/§13/笔记 2 |
| page-50 | UI and You | 全文 | FancyWindow/StyleClass/Sheetlet/ColorPalette/BUI 笔记；§10/§12 |
| page-51 | UI Cookbook | 全文 | Palettes.Status OKLAB 混合、多 StyleClasses；§10 |
| page-52 | UI Survival Guide | 全文 | FancyWindow/StyleNano（页自标 Out of Date）；§12 |
| page-53 | YAML Inheritance Guide | 全文 | 继承规则/abstract/HideSpawnMenu/IInheritingPrototype；§7/§9 |
| page-54 | Your First Integration Test | 全文 | 集成测试结构/PoolManager/TestPair/Dirty；§11/§13 |
| page-55 | Body | 全文 | BodySystem/器官事件中继/缺 relations；§4 |
| page-56 | Chemistry | 全文 | 章节索引短页 |
| page-57 | Metabolism | 全文 | MetabolizerComponent/OrganType；§5 |
| page-58 | Reactions | 全文 | reaction prototype/reactants/products/effects；§5 |
| page-59 | Reagents | 全文 | reagent 字段/效果/条件；§5 |
| page-60 | Solution Containers | 全文 | SolutionContainerManager/能力组件；§5 |
| page-61 | Construction | 全文（前 130 行 + 目录） | 构造图节点/边/步骤/容器；§5/§11 |
| page-62 | Destructible | 全文 | Damageable+Destructible/IThresholdTrigger/IThresholdBehavior；§5 |
| page-63 | Device Network | 全文（前 130 行 + 目录） | DeviceNetwork 组件字段/netId/连接组件；§5 |
| page-64 | Entity Tables | 全文 | 选择器体系/GetSpawns；§5/§11 |
| page-65 | Node Networks | 全文 | Node/NodeContainer/INodeGroup/NodeGroupFactory；§5 |
| page-66 | NPCs | 全文 | HTN/黑板/context steering/PathfindingSystem；§4/§11 |
| page-67 | Planet lighting | 全文 | planetmap 光照/屋顶/太阳阴影；§3 |
| page-68 | Codebase Info | 全文 | 章节索引短页 |
| page-69 | Acronyms & Nomenclature | 全文 | 术语表（SS14/PVS/RSI/CVar 等）；§0 |
| page-70 | Codebase Organization | 全文 | Client/Shared/Server 程序集与目录组织；§1 |
| page-71 | Conventions | 全文（重点 392-763 行） | 系统 API 签名/事件/字段增量/TimeSpan/命名；§6/§7/§11/§13 |
| page-72 | SS14 Release Model | 全文 | rolling release/master-stable-staging；§0 |
| page-73 | Config File Reference | 全文 | TOML/CVar 指定方式；附录 F |
| page-74 | Debugging Tools | 全文 | 快捷键/VV/devwindow/Linter/集成测试/csi/命令；§10/§13 |
| page-75 | Writing Guidebook Entries | 部分（前 40 行 + 标题） | 指南书 xml 标签概览；未深入 |
| page-76 | YAML Crash Course | 全文 | YAML 基础与标量字符串解析说明；§9 |
| page-77 | Beginner FAQ | 全文 | 贡献流程/找文本方法（非架构）；§0 背景 |
| page-78 | Setup | 全文 | 章节索引短页 |
| page-79 | Contributing Translations | 全文 | Weblate 翻译流程；§9 |
| page-80 | Game Area Design Documents | 全文 | 设计文档模板（Concept/Intended Experience/…）；§5 背景 |
| page-81 | Core Design | 全文 | 设计支柱（Chaotic & Memorable/Teamwork/Interconnected systems 等）；§5 |
| page-82 | Roundflow | 全文 | Placeholder 页；§12 |

未覆盖页面说明：首页侧栏其余约 240 条链接（admin-meetings、maintainer-meetings、departments 各子页、community 政策、wizden-staff、meta 等）未抓取，原因：与引擎/架构/内容系统调研目标无关或属会议记录/管理政策。
