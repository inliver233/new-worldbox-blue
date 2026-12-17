# 10-project-porcupine 精炼摘要

- 项目：Project Porcupine（TeamPorcupine） | 来源：https://github.com/TeamPorcupine/ProjectPorcupine | commit：`6625ffe769acc18a54168818a8c30de950e38167`（2017-11-19，本地 git 仅 1 个压平提交） | 许可证：代码 GPL v3.0 / 非代码资产 CC BY-NC-SA 3.0
- 技术栈：Unity 5.4.2 + C#（`Assets/Scripts` 37746 行 / 253 个 .cs 文件）+ MoonSharp Lua + Mono.CSharp 运行时编译 + Newtonsoft.Json + FMOD；数据在 `StreamingAssets`（24 个家具 XML 原型、12 个 Lua 脚本、5 个 C# 热脚本） | 规模：1413 文件约 44MB；17 个 NUnit 测试文件
- 架构范式：OOP 管理器 + 数据驱动原型（XML）+ 家具级可组合组件（`BuildableComponent`）+ 字符串事件钩子（Lua/C#）+ C# 事件驱动的表现层同步
- 一句话定位：quill18 发起的教学型“太空基地建设 / Dwarf Fortress-RimWorld 风”开源骨架，用极小核心演示了气密房间、气体/温度模拟、居民状态机与任务队列、可脚本化家具与 Mod
- 成熟度：停滞/已迁移（README 声明迁往 `OrderOfThePorcupine`，无提交历史可查；多个系统为可演示未接线状态，如 `RoomBehavior.Update`、`QuestController.Update`）

## 五大精华

1. **房间级环境模型**：`RoomManager.DoRoomFloodFill/ActualFloodFill` 用 BFS 识别被 `EnclosesRooms` 家具包围的区域（`RoomManager.cs:203-389`、`:456-556`）；`AtmosphereComponent` 以“气体字典 + ThermalEnergy”守恒温度（`AtmosphereComponent.cs:92-176`、`:202-211`）；`TemperatureDiffusion` 用房间对稀疏矩阵做 `k·ΔT·√P1·√P2·dt` 传热（`TemperatureDiffusion.cs:228-253`）。
2. **“XML 原型 + 字符串参数树 + 可组合组件 + Lua 事件钩子”四件套**：`oxygen_generator`、`fission_reactor` 等没有专属 C# 类，完全由 `Furniture.xml` 组合 `PowerConnection/FluidConnection/GasConnection/Workshop/Visuals` 与 `Furniture.lua` 回调生成（`Furniture.xml:199-276`、`:320-402`、`Furniture.cs:676-805`、`BuildableComponent.cs:304-325`、`EventAction.cs:102-111`）。
3. **三路分流 JobQueue + 链式 State**：`JobQueue` 以 `SortedList<JobPriority,Job>` + `jobsWaitingForInventory` + `unreachableJobs` 调度（`JobQueue.cs:16-27`、`:47-94`），居民用 `JobState→HaulState→MoveState` 的 `NextState` 链完成备料与施工（`State.cs:14-61`、`HaulState.cs:110-145`），库存用 120 秒 TTL 的 `InventoryClaim` 软预留（`Inventory.cs:102-164`）。
4. **时间管线**：`TimeManager` 5 相位事件 + `GameTickPerSecond=5` 定频 tick + 10 桶慢速更新（累计 deltaTime）分摊家具脚本成本（`TimeManager.cs:19-37`、`:175-250`）；`World.TickFixedFrequency` 统一驱动温度/电网/液网（`World.cs:548-554`）。
5. **Mod 目录与双脚本运行时**：`StreamingAssets/Data/Mods/<Mod>/` 镜像目录，`ModsManager.LoadTextFile` 先基础后 Mod 同名追加；XML 原型按 `type` 覆盖，Lua 用 MoonSharp、C# 用 Mono.CSharp 运行期编译（`ModsManager.cs:204-221`、`PrototypeMap.cs:147-190`、`LuaFunctions.cs:19-47`、`CSharpFunctions.cs:63-114`）。

## 可复用设计 Top 5（Must/Should）

- [Must] 房间泛洪 + 封闭家具标记 + 漏气判定：`RoomManager.ActualFloodFill`、`Tile.HasClearLineToBottom`（`RoomManager.cs:456-556`、`Tile.cs:473-488`）
- [Must] 原型克隆 + 参数树 + 组件特性反射注册：`PrototypeMap<T>`、`BuildableComponent.Deserialize`（`PrototypeMap.cs:147-190`、`BuildableComponent.cs:108-131`）
- [Must] 任务队列三路分流 + 链式状态机：`JobQueue.Enqueue`、`State.Finished`（`JobQueue.cs:47-94`、`State.cs:57-61`）
- [Should] 相位事件 + 定频 + 慢更分桶时间器：`TimeManager.Update/ProcessUpdatables`（`TimeManager.cs:175-250`）
- [Should] 内能/质量分离的气体模型与两级寻路（房间图+瓦片图、Goal 委托）：`AtmosphereComponent.MoveGasTo`、`Pathfinder.FindPathToInventory`（`AtmosphereComponent.cs:145-176`、`Pathfinder.cs:74-135`）

## 避坑与不要照抄 Top 3

- `JobQueue.GetJob` 先 `RemoveAt(i)` 再判断且不满足条件不回插，会静默丢任务并跳项（`JobQueue.cs:114-153`）；应“先匹配后移除”。
- 存档与参数序列化有实锤缺陷：`Parameter.ToJson` 首键即返回（`Parameter.cs:242-255`）、`Character.ToJSon` 把 stats 写进 needs 且读档不恢复属性/需求（`Character.cs:371-408`、`CharacterManager.cs:119-160`）、无版本迁移（`World.cs:24`）。
- 数据驱动缺加载期校验：字符串函数名契约、原型失败仍注册、`ModsManager` 文件名拼写错（`ModsManager.cs:127`）、需求驱动死分支 `NeedState`（`NeedState.cs:19-47`）、`WorldGenerator.GeneratePoints` 循环变量 bug（`WorldGenerator.cs:116`）；另外每瓦片一个 GameObject（`TileSpriteController.cs:42-61`）与无缓存寻路/每帧数组分配在万级规模不可取。

## 独特亮点（其他项目没有的）

- 房间行为 `RoomBehavior`：把“2 扇压力门 + 气泵 + 面积”的复合体做成房间级脚本对象，气闸门 Lua 直接调其 `PumpIn/PumpOut`（`RoomBehavior.cs:387-420`、`RoomBehavior.xml:3-21`、`Furniture.lua:46-111`）。
- 组件状态寄存在家具 `Parameters` 字符串树里，一套 `ToJson` 与 Lua 读写通道通吃存档/脚本/条件触发/动画（`PowerConnection.cs:394-428`、`Furniture.cs:817-842`）。
- 飞船模板 `Ship.UnwrapAtBerth/Wrap` 把二维蓝图瞬间合成为普通瓦片/家具，落地后直接复用全部模拟（`Ship.cs:289-333`、`Ships.xml`）。
- 覆盖层由 Lua 每格函数 + 调色板纹理 5 秒节流烘焙，新增数据层零 C# 改动（`OverlayMap.cs:253-305`、`:470-500`、`Overlay.xml:9-16`）。
- 电网集总平衡：稳定/可变生产者 + 可变消费效率 + 储能充放一趟 Tick（`Grid.cs:162-264`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 环境场先按“区域/房间/区块”建模（BFS 泛洪 + 区域级气体/温度/能量），把瓦片级梯度留作后续升级口，复杂度与玩法粒度对齐。
- 玩法内容走“强类型 schema 原型 + 可组合组件 + 脚本钩子”，但必须在加载期校验函数与字段、存档带版本迁移；不要把字符串当唯一契约。
- 居民调度保留“全局任务队列 + 角色私有状态机”分层，但任务要有显式状态与索引（queued/blocked/claimed/working），并用事件驱动重评，禁止扫描即出队。
- 时间系统用相位事件 + 定频 tick + 分桶慢更 + 累计 dt；视图层事件驱动、合批渲染而非每对象 GameObject。
- 存档同时保存种子、随机状态、模拟时间与调度器，模板与存档同构；用稳定 ID 而非数组下标，并为任务/状态补齐可序列化。

## 局限与未验证项

- 纯静态阅读，未运行 Unity；缺陷均为代码推理（部分 `[推断]`：`TemperatureDiffusion` 对角邻居下标、`PrioritizeJob` 双重占用、室外房除零风险）。
- UI/对话框、命令实现、本地化下载器、部分控制器与第三方 DLL/场景接线未逐行精读；`_World.unity` 的 Inspector 引用未解析。
- 无性能实测数据；本地 git 仅 1 个提交，无法核对贡献历史；不覆盖迁移后仓库与其他 fork。

## 关键源码路径

- `Assets/Scripts/Models/Area/RoomManager.cs:203-389`、`:456-556` — 房间泛洪与气密
- `Assets/Scripts/Models/Area/AtmosphereComponent.cs:78-211` — 气体与内能守恒
- `Assets/Scripts/Models/Area/TemperatureDiffusion.cs:145-271` — 房间级传热
- `Assets/Scripts/Models/Area/WorldGenerator.cs:46-208` — 小行星生成（含 `:116` 缺陷）
- `Assets/Scripts/Models/Time/TimeManager.cs:19-37`、`:175-250` — 时间管线
- `Assets/Scripts/Models/Job/JobQueue.cs:47-153` — 任务三路分流与派工
- `Assets/Scripts/State/HaulState.cs:37-145`、`MoveState.cs:36-102` — 搬运/移动状态
- `Assets/Scripts/Models/Buildable/Furniture.cs:427-564`、`:676-805` — 放置、更新与 XML 解析
- `Assets/Scripts/Models/Buildable/Components/Workshop.cs:177-288` — 工坊生产
- `Assets/Scripts/UtilityNetwork/Grid.cs:162-264` — 电网平衡
- `Assets/Scripts/Models/InputOutput/ModsManager.cs:204-244` — Mod 加载
- `Assets/StreamingAssets/Data/Furniture.xml:199-402`、`Assets/StreamingAssets/LUA/Furniture.lua:46-130` — 数据+脚本合流

## 置信度与推荐精读指数

- 置信度：高（核心模型/循环/算法/数据格式已全文精读并用 1000+ 条锚点自检，未读部分已在 `READING_LOG.md` 声明） | 精读指数：★★★★☆（4/5，教学骨架完整但系统完成度有缺口） | 原文报告：`reports/10-project-porcupine/REPORT.md`（中文字符约 1.3 万字，含代码/表格共约 8.4 万字符）；配套：`ESSENCE.md`、`APPENDIX.md`、`READING_LOG.md`、`BUG_CATALOG.md`、`DEEP_DIVE_JOBS_AND_AI.md`、`notes/`（5 篇 Agent Note）
