# w05-ss14-docs-site 精炼摘要

- 项目：Space Station 14 官方文档站 | 来源：https://docs.spacestation14.com | commit：不可用（mdBook 在线站，源为 space-wizards/docs master） | 许可证：页面未明示 [自述]
- 技术栈：mdBook 静态站，面向 C#/.NET（Robust Toolbox + SS14 内容） | 规模：侧栏 325 链接；抓取 82 正文页
- 架构范式：ECS（组件纯数据+EntitySystem 持逻辑）+ 事件总线 + IoC 注入 + YAML 原型 + 服务端权威与客户端预测/PVS
- 一句话定位：SS14/Robust Toolbox 官方开发文档，覆盖架构契约、内容系统、网络、UI/渲染、调试工具与约定
- 成熟度：活跃（含 2025–2026 新特性；但多页自标 Out of Date/WIP/TODO）

## 五大精华
1. **ECS 契约**：组件只存 `[DataField]` 数据（`sealed partial` + `[RegisterComponent]`），逻辑全在 `EntitySystem` 单例；API 首参 `Entity<T?>` 并先 `Resolve`；事件优先定向 `RaiseLocalEvent`，含 Cancellable/Handled/Ensuring 模式，Method Event 被禁（`page-01.txt:105-385`、`page-71.txt:424-565`）。
2. **网络复制与预测**：`Dirty()` 触发下 tick 的 `ComponentGetState/HandleState`；`[AutoGenerateComponentState]` 自动联网，`fieldDeltas`+`DirtyField` 省 80–90% 流量；预测需 Shared 化 + 预测版 API + `ApplyingState` 守卫 + 共享随机（`page-43.txt`、`page-49.txt`）。
3. **时间调度**：Update 用 `NextUpdate`(TimeSpan) 与 `CurTime` 比较，`+= Interval` 不丢余量；`AutoPausedField` 处理暂停，`TimeOffsetSerializer` 存相对时间（`page-49.txt:434-553`、`page-71.txt:697-763`）。
4. **AI**：NPC 用 HTN（compound/primitive、黑板、分支索引、时间切片规划）+ context steering 12 方向避障 + chunk 多边形图 A*/BFS 寻路（`page-66.txt:4-143`）。
5. **表现与数据**：服务端只发 Appearance 键值，客户端 `VisualizerSystem<T>`/`GenericVisualizer` 改精灵层；YAML 原型多继承 + Partial Prototypes 标签（`!Remove/!Clear/!Index/!CombineIndex`）供 fork 补丁（`page-47.txt`、`page-53.txt`、`page-10.txt`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 组件纯数据 + System 持逻辑 + EventBus 解耦（`page-01.txt:105-127, 293-385`）
- [Must] DataDefinition/DataField 序列化 + 多继承原型与 abstract/HideSpawnMenu（`page-03.txt:64-209`、`page-53.txt:117-191`）
- [Must] 集成测试池（TestPair 复用、SpawnTarget/Interact、Dirty 标记）（`page-54.txt:7-250`）
- [Should] 时间戳式周期 Update + 暂停顺延（`page-49.txt:434-553`）
- [Should] 实体表（All/Group/Nested + Weight/Prob/Rolls，可传随机种子）与构造图（`page-64.txt`、`page-61.txt`）

## 避坑与不要照抄 Top 3
- 旧 `AppearanceVisualizer` 与 StyleNano 单文件样式已被 `VisualizerSystem`、Sheetlet 取代（`page-48.txt`、`page-50.txt:87-94`）。
- 预测陷阱：每 tick dirty 大组件、忘 `ApplyingState`、Shared 里用 `IRobustRandom`、给纯服务端组件加 `[NetworkedComponent]` 静默破坏联网（`page-49.txt:699-821`）。
- 多页自认过时/占位：ECS 页「TODO: finish this」、Toolshed「WIP」、UI 页与 By Example 首页「Out of Date」、Roundflow「Placeholder」（`page-01.txt:100-113`、`page-12.txt:5-6`、`page-29.txt:5-6`、`page-82.txt`）。

## 独特亮点（其他项目没有的）
- 用 3D 深度投影/1D 极坐标阴影图做 2D 光影与 FoV 的失败复盘（`page-27.txt`）。
- Toolshed 强类型管线调试语言（`page-12.txt`–`page-25.txt`）。
- Partial Prototypes：fork 不改上游 YAML 按序叠加修改（`page-10.txt`）。
- 预测工程契约与反模式清单（`page-49.txt`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 不必照搬预测与 PVS，但「组件数据+系统逻辑+事件」与「数据定义+YAML 原型继承」可低成本落地。
- 周期系统用时间戳而非累加 frameTime，天然适配暂停/倍速/存档一致。
- NPC 可借鉴 HTN 的可复用任务与 context steering。
- 表现层只订阅小键值（Appearance 模式），便于回放与 LOD。
- YAML Linter 式校验与短场景集成测试是防退化的高杠杆工具。

## 局限与未验证项
- 未与 docs 仓库 HEAD 及源码逐项比对，API 名可能落后；未抓 meetings/departments/政策页，PR/issue 外链未验证。
- 性能数字（>250 玩家@20tick、80–90% 流量节省等）为自述未复测；站点无程序化世界生成、宏观文明/经济文档。

## 关键"源码"路径（文档锚点）
- `web_refs/w05-ss14-docs-site/page-01.txt:140-385` — ECS/EntitySystem/事件模式
- `web_refs/w05-ss14-docs-site/page-49.txt:23-821` — 预测全指南与陷阱
- `web_refs/w05-ss14-docs-site/page-71.txt:424-763` — 约定：API 签名/事件/字段增量/TimeSpan
- `web_refs/w05-ss14-docs-site/page-66.txt:4-143` — HTN/避障/寻路
- `web_refs/w05-ss14-docs-site/page-10.txt`、`page-53.txt` — Partial Prototypes 与 YAML 继承

## 置信度与推荐精读指数
- 置信度：中高（一手官方自述、带页码锚点；部分页自标过时、未比对源码） | 精读指数：★★★☆☆ | 原文报告：`reports/w05-ss14-docs-site/REPORT.md`（约 5300 中文字）
