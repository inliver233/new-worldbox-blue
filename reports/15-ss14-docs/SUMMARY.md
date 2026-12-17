# 15-ss14-docs 精炼摘要

- 项目：Space Station 14 docs（Space Wizards Development Wiki） | 来源：https://github.com/space-wizards/docs | commit：e2497422b85f3e6f648234dd17439622642818ff（2026-12-14） | 许可证：MPL-2.0
- 技术栈：Markdown + mdBook（mermaid/admonish/template/emojicodes/embedify/linkcheck）+ Python 校验脚本 + GitHub Actions | 规模：611 文件，`src/` 下 340 篇 md（约 4.93 万行、41.7 万英文词）、约 33MB、218 张图片、93 篇会议纪要
- 架构范式：文档仓；所描述的 SS14/RobustToolbox 范式为 ECS（组件纯数据 + 系统承载逻辑 + 事件总线）+ IoC 依赖注入 + YAML 原型数据驱动 + 客户端预测
- 一句话定位：SS14 与 Robust Toolbox 官方开发者文档总站，覆盖 ECS/事件、网络与预测、原型与本地化、编码规范、调试/测试工具、物理渲染、运维与维护者流程；是源码调研的“设计意图与规范”互补材料
- 成熟度：活跃（最近提交 2026-12-14；会议纪要到 2026-11；CI 每次 PR 构建站点并检查目录/图片链接；但存在多处 TODO/Placeholder/Outdated）

## 五大精华
1. **ECS 硬边界与事件范式**：组件只存数据（可视为带数据的 tag）、逻辑全在 `EntitySystem`；`[Dependency]` 注入、`SubscribeLocalEvent` 订阅、定向事件优先于广播、ByRef struct 事件、`[Access]/[Friend]` 软封装；事件模式含 Cancellable/Handled/Ensuring，Method Event 默认禁用（`src/en/robust-toolbox/ecs.md:119-142,313-440`；`conventions.md:362-511`）。
2. **预测与网络体系**：`[NetworkedComponent, AutoGenerateComponentState]` + `[AutoNetworkedField]` 自动同步、`Dirty`/`DirtyField` 增量（-80–90% 流量）；预测“回卷-应用状态-重放输入”；`PlayPredicted/PopupPredicted/PredictedSpawn*/PredictedDelete*`、`ApplyingState` 守卫、预测随机按 `NetEntity+tick` 播种、`IRobustCloneable`；PVS 默认 25×25、nullspace、`SendOnlyToOwner/SessionSpecific`（`src/en/ss14-by-example/prediction-guide.md:15-50,292-387,433-570,572-697`；`basic-networking-and-you.md:17-325`）。
3. **数据驱动原型与下游覆盖**：多父 YAML 继承“首父优先、字段整体替换、列表不合并、不能删父组件”；`abstract`/`HideSpawnMenu`；下游 partial 用 `!Remove/!Clear/!Index/!PartialOnly` 修改上游且不产生合并冲突（`yaml-inheritance-guide.md:116-293`；`partial-prototypes.md:59-316`；`serialization.md:52-220`）。
4. **时间调度与确定性**：定时循环用 `TimeSpan NextUpdate` + 比较 `CurTime`（`NextUpdate += Interval` 保精度），配 `[AutoPausedField]` 与 `TimeOffsetSerializer` 防暂停/读档漂移；模拟内/外分层判据表（`prediction-guide.md:433-507`；`conventions.md:632-684,797-832`）。
5. **系统数据化设计**：HTN 复合/原始任务 + 黑板 + 时间切片规划 + Context Steering（12 方向 Interest−Danger）+ 网格 4×4 面包屑合并多边形寻路（A*+BFS、0.45s 图刷新）；EntityTable 递归随机选择器支持 `Random` 确定性；施工图以节点/边/动作/条件表达建造；设备/节点网络以子网/频率/地址与连通分量表达（`npcs.md:3-147`；`entity-tables.md:3-146`；`construction.md:23-413`；`device-network.md:5-285`；`node-networks.md:6-73`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 组件纯数据 + 系统纯逻辑 + `[Access]` 限改：行为靠组合与事件而非继承（`src/en/robust-toolbox/ecs.md:119-142`；`conventions.md:362-383`）
- [Must] 时间戳更新循环 + 暂停平移 + 时间偏移序列化：保精度、确定性、读档一致（`src/en/ss14-by-example/prediction-guide.md:433-507`）
- [Must] 可种子化嵌套随机选择器（EntityTable 风格）：`All/Group/Ent/NestedSelector` + `Constant/RangeNumberSelector`（`src/en/space-station-14/core-tech/entity-tables.md:31-146`）
- [Should] 原型多父继承 + partial 覆盖机制：内容/代码解耦且下游 mod 不冲突（`src/en/robust-toolbox/partial-prototypes.md:209-314`）
- [Should] 类型化管道调试控制台（Toolshed）+ ViewVariables + YAML Linter + 池化集成测试（`src/en/robust-toolbox/toolshed.md:29-126`；`src/en/general-development/tips/debugging-tools.md:11-127`）

## 避坑与不要照抄 Top 3
- **预测陷阱**：`IsFirstTimePredicted` 被滥用来掩盖 mispredict；引用类型字段需 `IRobustCloneable` 深拷贝；`WeakEntityReference` 缺失导致已删实体引用每天 >2 万条报错；预测随机不可用于重大随机；`[NetworkedComponent]` 误加静默破坏网络化（`prediction-guide.md:328,542-585,633-636,693-697`）。
- **旧式更新循环与网络滥用**：`Accumulator += frameTime` 每帧累加、每 tick `Dirty` 会毁掉预测性能；应时间戳 + 值变才 dirty + 字段增量（`prediction-guide.md:388-433,604-623`；`conventions.md:587-630`）。
- **数据/流程坑**：YAML 列表字段继承是替换不是合并；不能删继承组件；partial 未 `!Clear` 的 `parent` 可致加载卡死；文档自身的 `Outdated/Placeholder`（回合流程、管理员工具、旧设计原则、UI survival guide、19 个提案）不可当现行规范（`yaml-inheritance-guide.md:122-130`；`partial-prototypes.md:312-316`；`design-principles.md:1-3`；`round-flow.md:1-5`）。

## 独特亮点（其他项目没有的）
- 把“可预测性（Prediction）”作为一等约束贯穿编码规范：事件、随机、时间、UI(BUI)、实体生成/删除都有对应预测 API 与专门陷阱清单（`prediction-guide.md` 全文 697 行）。
- 面向 fork 生态的官方 partial 原型系统与 `!PartialOnly`/`ValidateDirectory(partialNoOriginalError)`，把“上游与下游内容合并”工程化。
- 完整调试工具链文化：Toolshed 类型化管道 shell（`help/explain` 由方法签名生成、命令强制声明权限并由集成测试检查）、ViewVariables、`csi/scsi`、`devwindow`、YAML Linter、Watchdog core dump 排障。
- 文档本身工程化：mdBook 多插件、模板状态标签（outdated/wip/legacy/proposal）、PR 自动构建并上传 artifact、Python 脚本检查 SUMMARY 覆盖与外链图片、Wiki.js 重定向表；另有 93 篇会议纪要与分级评审/月度发布治理。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 底层模拟采用“实体=ID、组件纯数据、系统纯逻辑”，事件总线解耦，数据变更统一走系统 setter 并置脏；这是可扩展与可优化的前提。
- 时间系统从第一天就用 `TimeSpan`/绝对时间戳 + 暂停平移 + 存档时间偏移，避免倍速/暂停/读档漂移。
- 内容（生物、建筑、配方、AI 任务、掉落表）全走可继承原型与部分覆盖机制，并配全量原型校验器与可种子化随机选择器，方便 mod 与确定性。
- 若做多人/回放，提前设计 PVS/兴趣管理、字段增量同步与预测随机（实体 ID+tick 播种）；若暂单机，可优先移植 Appearance/Visualizer 解耦、HTN+Context Steering 与调试控制台。
- 借鉴设计文档模板 + 决策记录（Agent Notes）+ 分级评审 + 稳定/开发分支提升协作；模拟规则（温度/传播/反应/更新顺序）要可查询、避免黑箱与顺序依赖。

## 局限与未验证项
- 本仓库无 C# 源码，所有引擎实现细节（SoA 与否、存档格式、线程细节、内存布局）无法验证；示例代码可能与当前 SS14/RobustToolbox 版本漂移；主循环调用链来自锁死文章的堆栈摘录。
- 世界生成（噪声/气候/群系）完全无文档；`round-flow.md`、`admin-tools.md` 仅为占位；DataRecords、动画、构建配置、Toolshed 错误报告等多处 TODO；`server-hosting/`、`mapping/`、`specifications` 之外多数提案与 93 篇会议纪要未逐篇精读。
- “20 TPS 下 >250 玩家”、PVS 25×25、网格 16×16、寻路 0.45s、12 方向 Context Steering 等为文档自述，未见独立基准；ECS“可全变 struct”为方向性表述 `[推断]`。

## 关键源码路径
- `src/en/robust-toolbox/ecs.md:18-142,313-439` — ECS 原则、事件通道/模式与 FAQ
- `src/en/ss14-by-example/prediction-guide.md:27-697` — 预测改造清单、API 限制、时间循环、随机、PVS、陷阱
- `src/en/ss14-by-example/basic-networking-and-you.md:17-325` — 自动/手工组件状态、网络事件权限校验、PVS
- `src/en/ss14-by-example/yaml-inheritance-guide.md:116-293` — 多父继承、抽象原型、`AlwaysPushInheritance`
- `src/en/robust-toolbox/partial-prototypes.md:59-290` — 部分原型的节点规则与全部标签
- `src/en/robust-toolbox/serialization.md:52-220` — DataDefinition/DataField/继承属性/类型序列化器
- `src/en/general-development/codebase-info/conventions.md:362-684,797-832` — 组件/系统规范、字段增量、时间与模拟内外分层
- `src/en/robust-toolbox/transform/physics.md:13-118` — 物理管线、组件与事件；`grids.md:7-29` — chunk fixture 与网格分裂
- `src/en/space-station-14/core-tech/npcs.md:3-147` — HTN、Context Steering、网格寻路
- `src/en/space-station-14/core-tech/entity-tables.md:31-146` — 实体表选择器
- `src/en/space-station-14/core-tech/device-network.md:5-285` — 设备网络字段/连接组件/事件
- `src/en/general-development/tips/debugging-tools.md:11-127` — VV、devwindow、YAML Linter、集成测试、控制台命令
- `src/en/robust-toolbox/toolshed/development.md:8-353` — Toolshed 命令开发、权限、本地化键
- `src/en/server-hosting/maintenance/debugging-server-lockups.md:9-44,103-137` — Watchdog 心跳与主循环堆栈
- `book.toml:1-126`、`tests/test_summary.py:17-82`、`tests/test_image_links.py:19-61`、`.github/workflows/test.yml` — 文档站构建与 CI

## 置信度与推荐精读指数
- 置信度：高（文档为一手官方规范，锚点经脚本校验 399 处全部真实存在且不越界；仅涉及实现细节处因无源码而标推断） | 精读指数：★★★★★ | 原文报告：`reports/15-ss14-docs/REPORT.md`（约 2.27 万中文字符，含第 15 章架构自测）；配套：`APPENDIX.md`（约 4900 字）、`ESSENCE.md`（12 条）、`READING_LOG.md`（94 行）、`notes/`（6 篇 Agent Notes）
