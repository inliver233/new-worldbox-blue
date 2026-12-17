# 12-mindustry 精炼摘要

- 项目：Mindustry | 来源：https://github.com/Anuken/Mindustry | commit：`19a0f40d44514f4802a8b79770456e7e32e34da0`（2026-11-18） | 许可证：GPL-3.0
- 技术栈：Java 17 + libGDX + Arc 框架 + 自研 javac 注解处理器（javapoet）+ Rhino JS（Mod 脚本）+ LZ4 | 规模：4265 文件；`core/src` 823 个 Java 文件 173,089 行，`annotations/` 18 个 Java 文件 3,721 行；内容含约 498 方块、65 单位、54 逻辑指令；205 个实体 revision JSON
- 架构范式：混合——编译期“组件拼装实体”（非运行时 ECS）+ OOP 内容对象 + 事件总线 + 注解生成 RPC/序列化 + 全局静态 `Vars` 服务定位
- 一句话定位：网格化工厂/物流/电力 + 可编程逻辑块 + 波次塔防 + 星球战役，支持桌面/移动/无头服务端与多人联机的 Java RTS
- 成熟度：活跃（提交 2026-11；`.github/workflows` 有 PR/push/deploy 流水线；`gradle.properties:29` 记录 Arc 依赖哈希）

## 五大精华

1. **编译期组件拼装实体 + 自动生成 IO/同步/池化/分组**：48 个 `@Component` 与 `@EntityDef` 声明由 `EntityProcess` 三轮生成 `mindustry.gen.*` 实体类、`Groups`、`EntityMapping`（`annotations/.../entity/EntityProcess.java:60-430, 663-826`）；`@SyncField` 生成 `_TARGET_/_LAST_` 与 `interpolate()`（`EntityIO.java:131-231`）。
2. **revision JSON 驱动的字段级存档迁移**：实体历史字段表存 `annotations/src/main/resources/revisions/<Entity>/<n>.json`，字段变化构建期自动加新版本并告警；`read` 按 `short REV` 分支读取并跳过缺失字段（`EntityIO.java:47-80, 98-123`）。构建期把迁移变成自动产物，是该项目最值得抄的决策。
3. **服务端权威快照 + 输入合并 + 字段级插值**：客户端 66ms 发一次 `clientSnapshot`（位置/输入/计划/视野），服务端校验 `maxMove = elapsed/1000*60*maxSpeed*1.1` 与建造计划后广播 ≤800 字节/包的 `entitySnapshot`（UDP）；客户端 `alpha=min(dt/spacing,2)` 做 `lerp/slerp`（`NetClient.java:523-655, 760-790`；`NetServer.java:755-903, 1310-1423`）。作者注释承认“同步随机种子不能保证一致”（`NetClient.java:630-633`）——它不是锁步确定性，而是状态同步。
4. **后台预算制寻路 + 四层异步物理**：`Pathfinder` 流场由守护低优先级线程每场 12ms 预算推进，完成后发布 `completeWeights`（`Pathfinder.java:82, 284-355, 610-640`）；`ControlPathfinder` 用 12×12 簇 HPA* + 直线 raycast 快路径（`ControlPathfinder.java:88, 1130-1212`）；`PhysicsProcess` 四层碰撞各自并行、主线程按位移回写（`PhysicsProcess.java:19-31, 52-120, 186-251`）。
5. **宏观回合结算 + 微观实时分层**：`Universe.runTurn()` 每 2 分钟（`turnDuration = 2*Time.toMinutes`）结算扇区产出/出口、`minutesCaptured`、按邻近敌方基地数掷骰触发入侵并写 `winWave`；扇区状态独立存 JSON（`Universe.java:151-267`；`Sector.java:101-103`）。

## 可复用设计 Top 5（Must/Should）

- [Must] 编译期实体组合 + revision 版本化 IO：新增实体只声明注解，同步/存档/迁移自动获得（`EntityProcess.java:60-430`；`EntityIO.java:37-124`）。
- [Must] 单一 `Tile` + `TilePreChange/TileChange` 双事件驱动渲染缓存/寻路/AI 索引（`Tile.java:240-299, 609-705`；`BlockIndexer.java:56-80`）。
- [Must] 区域分块 + 长度校验 + 备份回退的存档容器，`content header` 写名字实现 Mod/更新后的内容重映射（`SaveIO.java:39-52`；`SaveVersion.java:64-88, 627-676`）。
- [Must] `Consume` 组合式消耗 + 两级效率取最小 + `edelta()` 进度模型（`BuildingComp.java:1950-2011`；`Consume.java:8-62`）。
- [Should] 30×30 分块渲染缓存（`ChunkMesh` 地块 + `SpriteCache` 静态建筑）+ 空闲建筑 `sleep()` + 延迟池回收（`FloorRenderer.java:35-58`；`BlockRenderer.java:30, 171-232`；`BuildingComp.java:655-672`）。

## 避坑与不要照抄 Top 3

1. `ControlPathfinder.fields` 主线程读、寻路线程写且 `catch(Exception ignored)` 掩盖偶发崩溃（`ControlPathfinder.java:126-130, 1205-1210`）——后台缓存应用发布式不可变快照或双缓冲。
2. 以“同步随机种子”当确定性同步不成立；`Team.java:49-59` 的 `setSeed(8)+3 次 random` 补丁说明全局 RNG 调用次数已是脆弱契约；`EntityGroup.fixedUpdate` 定义了却全仓未调用。
3. `BuildingComp.writeBase/readBase` 自认“legacy mess”的版本递增 if 与 `TypeIO.writeController` 的 type 4/6/7/8/9 历史分支堆叠——可选模块/控制器状态应从一开始就设计 TLV/位图表或版本化结构体。

## 独特亮点（其他项目没有的）

- 单一 `Tile` 网格上同时承载工厂物流、电力网络、单位物理与玩家建造网格，并用中心/代理多方块和 `moduleBitmask` 兼容旧档。
- 游戏内可编程逻辑块（`LogicBlock`/`LExecutor`）：玩家脚本以单步 VM 在服务端更新循环里按块计费（`ipt=1, maxInstructionScale=5`），指令文本互转由 `@RegisterStatement` 生成。
- 蓝图（`Schematic`）既用于玩家分享和核心发射 loadout，又被 `BaseGenerator` 切件拼装成按难度生成的敌方基地——用社区建造样本作为程序化生成语料。
- 数据补丁 + 内容资产按 32 字节 SHA-256 哈希随地图/存档/联机按需下发（`DataPatcher`、`NetworkIO.java:120-176`、`NetClient.java:156-214`）。
- `@Remote` 注解生成 `Call` 方法 + `*CallPacket`，`ValidateException` 由网络层静默吞掉，服务端校验代码与业务方法同址。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 实体层优先落“编译期组件拼装 + 字段级版本化 IO”，不要先上运行时 ECS；WorldBox 的生物/建筑/粒子组合极多，这条收益最大。
- 世界模拟采用“宏观回合结算（区域产出/人口/事件掷骰）+ 聚焦区域实时模拟”双层结构，区域状态拆成独立 JSON/存档，正对应 WorldBox 的文明演化与玩家聚焦。
- 多人/回放若要求确定性，必须固定步长 + 每系统命名 RNG；否则直接学本项目“服务端权威 + 快照插值 + 输入合并校验”，不要在全局随机种子上碰运气。
- 地形/建筑变更走单一入口 + Pre/Change 双事件，渲染用 30×30 分块缓存 + 集中层序常量；批量生成/读档时用 `isGenerating` 静默事件。
- 寻路与物理用“后台预算 12ms + 只读完成副本/位移回写”的发布式并发，禁止跨线程共享可变 Map；空闲实体（建筑/生物群体）要有 sleep/active 集合。

## 局限与未验证项

- 未运行/构建/实测：所有常量（800 字节快照、12ms 寻路预算、30×30 分块等）来自源码字面值，无实测帧率/带宽/体量数据。
- `ui/`、`input/` 大部分、具体炮塔/工厂/payload 方块、`tests/`、`tools/`、平台层（Steam/Android/iOS）未逐文件精读；`Arc` 框架不在仓库，相关行为按调用点推断并已标 `[推断]`。
- Mod JSON 解析器与 `DataPatcher` 的完整字段映射未逐个核对；逻辑块双端执行的细节仅确认了部分指令的 `if(net.client()) return;` 守卫。

## 关键源码路径

- `core/src/mindustry/core/Logic.java:502-621` — 主循环与帧内顺序
- `core/src/mindustry/ClientLauncher.java:84-87, 177-182, 257-261` — 启动装配/delta/asyncCore
- `annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60-430, 663-826` — 实体/Groups/EntityMapping 生成
- `annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:37-124, 131-231` — revision 迁移与同步插值生成
- `core/src/mindustry/entities/EntityGroup.java:46-145, 258-327` — Seq+QuadTree+IntMap、swap-remove
- `core/src/mindustry/entities/comp/BuildingComp.java:185-282, 655-672, 1950-2011` — 方块 IO/休眠/消耗效率
- `core/src/mindustry/world/Tile.java:240-299, 609-705` — 瓦片变更双事件
- `core/src/mindustry/world/Build.java:70-160, 183-273` — @Remote 建造入口与合法性校验
- `core/src/mindustry/ai/Pathfinder.java:82, 284-355, 382-437` — 流场后台预算寻路
- `core/src/mindustry/ai/ControlPathfinder.java:26-150, 1130-1212` — HPA* 控制寻路
- `core/src/mindustry/core/NetServer.java:754-903, 1103-1259, 1310-1423` — clientSnapshot 校验与周期快照
- `core/src/mindustry/core/NetClient.java:523-655, 760-790` — 快照读取/插值/上报
- `core/src/mindustry/io/SaveVersion.java:64-88, 213-290, 398-553, 627-676` — 存档区段/游程压缩/内容重映射
- `core/src/mindustry/game/Universe.java:63-97, 151-267` — 战役宏观回合结算
- `core/src/mindustry/graphics/FloorRenderer.java:20-58` 与 `BlockRenderer.java:30, 667-706` — 分块渲染缓存
- `core/src/mindustry/async/PhysicsProcess.java:19-31, 52-120, 186-251` — 四层后台物理
- `core/src/mindustry/world/blocks/power/PowerGraph.java:216-330` — 电网结算/重组
- `core/src/mindustry/world/blocks/logic/LogicBlock.java:45-48, 556-571` — 逻辑块算力与单步执行

## 置信度与推荐精读指数

- 置信度：高（核心主循环/网络/存档/实体生成/寻路/渲染缓存/异步物理均读到主路径与关键常量；未实测性能与少数子系统已列为局限） | 精读指数：★★★★★ | 原文报告：`reports/12-mindustry/REPORT.md`（约 18,456 中文字）；配套 `APPENDIX.md`、`ESSENCE.md`（18 条+3 警示）、`READING_LOG.md`（84 条）、`notes/`（6 篇）
