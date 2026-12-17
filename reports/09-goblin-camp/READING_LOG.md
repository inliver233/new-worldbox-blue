# 09-goblin-camp 精读台账（READING_LOG）

> 说明：行数为 `wc -l` 实际值；“阅读方式”分为“全文”（Read 逐段读完整个文件）、“分段”（Read 多段覆盖 ≥60% 或覆盖全部关键函数）、“检索/片段”（rg + 定向 Read，仅用于接口/常量/配置核对）。所有锚点均相对 `repos/09-goblin-camp/`。

| 文件 | 行数 | 阅读方式 | 覆盖子系统 | 提取的精华要点（1–3 条） | 关键锚点 |
|---|---|---|---|---|---|
| `Source/Util/GCamp.cpp` | 1,066 | 分段（约 95%） | 入口/主菜单/存档菜单/设置/瓦片集菜单 | 1) `MainLoop` 25Hz 固定步长 + 半渲染；2) `StartNewGame` 落点评分与初始实体；3) 主菜单/设置菜单全手写 libtcod 控制台 UI，`Script` 调用全部注释 | `GCamp.cpp:69-142, 144-180, 182-283, 614-798` |
| `Source/Util/Game.cpp` | 3,004 | 分段（约 95%） | 上帝类：初始化、主循环、建造、物品、水/火/污物/血、存档、GM | 1) `Game::Update` 分层调度与月度结算；2) `GenerateMap` 整条生成管线；3) `PlaceConstruction`/`StockpileItem` 的作业与预留；4) `ProgressScreen` 后台线程 | `Game.cpp:133-243, 673-748, 1079-1347, 1349-1462, 1555-1718, 2882-3004` |
| `Source/Entity/NPC.cpp` | 3,634 | 分段（约 80%） | NPC 状态、需求、反应 AI、任务执行、战斗、序列化 | 1) `Think()` 约 1000 行动作状态机；2) `StartJob` 工具任务前插与 `TaskFinished` 回滚；3) `UpdateStatusEffects` 疾病/自动找药/传染；4) `GetSquadJob` 装备与 GUARD/FOLLOW；5) `Hit/Damage` 公式与击飞；6) 寻路线程 `tFindPath` | `NPC.cpp:109, 208-266, 408-526, 528-651, 655-1654, 1656-1746, 1872-2113, 2260-2431, 2928-3012, 3495-3634` |
| `Source/Entity/Item.cpp` | 829 | 分段（约 75%） | 物品、可燃性、容器回调、弹道、存档 | 1) 可燃性由类别+组件推导；2) 生命周期钩子维护库存；3) 弹道与 `Impact` 掉耐久/变 debris；4) 类型按名称存档并兜底 debris | `Item.cpp:46-126, 147-182, 540-657, 661-679, 688-760` |
| `Source/Entity/Container.cpp` | 280 | 全文 | 容器容量/预留/监听者/水与污物 | 1) `capacity >= max(bulk,1)` 容量模型；2) 监听者裸指针 + `listenersAsUids` 读档重建；3) `AddWater` 以 Water 物品实现 | `Container.cpp:29-137, 139-180, 182-223, 262-280` |
| `Source/Entity/Tile.cpp` | 528 | 全文 | 瓦片状态、地形重置、`CacheTile` 移动代价 | 1) `ResetType` 用全局随机生成颜色/图形/地形代价；2) `SetWalkable(false)` 把格上实体 bump 走；3) `CacheTile::GetMoveCost` 门/陷阱/隧道/火/桥/水深规则 | `Tile.cpp:39-151, 153-189, 457-528` |
| `Source/Entity/Entity.cpp` | 156 | 分段（约 50%） | 实体基类与 uid | 1) `uid = uids++`，注释 `FIXME` 不回收；2) 预留/阵营/速度/弹道字段 | `Entity.cpp:25-70` |
| `Source/Task/Job.cpp` | 471 | 全文 | Job 预留/失败/工具/水作业/序列化 | 1) 析构统一释放预留与解除标记；2) `Attempt/Fail` 级联父作业；3) `OutsideTerritory/InvalidFireAllowance` 入队检查；4) `CreatePourWaterJob` 带水容器优先 | `Job.cpp:37-79, 161-225, 266-342, 344-394, 396-470` |
| `Source/Task/JobManager.cpp` | 589 | 全文 | 作业队列、解冻、Hungarian 指派、存读档 | 1) `AssignJobs` 每 tick、每类 ≤20 的 `10000-距离`（工具 -2000）矩阵；2) `Update` 每秒解冻前置完成作业；3) 用库存工具数限流 `toolJobs`；4) version 0 读档兼容 | `JobManager.cpp:44-99, 172-249, 376-518, 555-589` |
| `Source/Task/Task.cpp` | 33 | 全文 | Task 序列化 | 仅 5 字段的紧凑任务步 | `Task.cpp:7-32` |
| `Source/Task/KuhnMunkres.cpp` | 147 | 全文 | 匈牙利最大权匹配 | O(n³) 势函数 + slack 实现 | `KuhnMunkres.cpp:19-147` |
| `Source/Mechanism/StockManager.cpp` | 465 | 分段（约 85%） | 库存统计、最低库存派单、设计与存读档 | 1) `Init` 从建筑 products 与树 components 反推可生产物；2) `Update` 缺口 → 采集/工坊/倾倒作业；3) `UpdateQuantity` 解锁种子；4) 存读档 `version>=1` 增 barrelWaterJobs | `StockManager.cpp:62-128, 130-322, 323-351, 433-464` |
| `Source/Mechanism/Construction.cpp` | 1,189 | 分段（约 90%） | 建筑预设、Build/Use、配方绑定、生产作业、伤害/修理/拆除 | 1) `Build` 消耗材料并更新地形/工坊/营地；2) `Use` 进度 100 匹配组件、返还 fruits、批量产出；3) `ResolveProducts` 把物品配方绑到工坊；4) `SpawnProductionJob` 前置搬运作业 | `Construction.cpp:83-159, 201-270, 317-474, 707-793, 795-866, 921-1122` |
| `Source/Mechanism/Stockpile.cpp` | 898 | 分段（约 70%） | 堆积区查找、扩容、预留、需求、监听 | 1) `FindItemByCategory/Type` 带 flags（NOTFULL/MOSTDECAYED/APPLYMINIMUMS/EMPTY）查找；2) `Expand/FreePosition/Full` 动态扩容；3) `ItemAdded/Removed` 维护 `demand/amount` 并 `RebalanceStockpiles` | `Stockpile.cpp:108-347, 349-384, 456-554, 561-670, 809-838` |
| `Source/Mechanism/Squad.cpp` | 192 | 全文 | 小队成员/订单/装备 | 并行 `orders/targetCoordinates/targetEntities`；`GetOrder` 轮转；按健康度招募 | `Squad.cpp:29-75, 77-160, 168-192` |
| `Source/Mechanism/Faction.cpp` | 520 | 分段（约 85%） | 阵营目标机、陷阱可见性、关系、存读档 | 1) `FindJob` 按 goals 生成 destroy/kill/steal/patrol；2) `activeTime` 到期撤退；3) 陷阱发现递归告知友方（shared_mutex）；4) 存读档按阵营名/成员 uid | `Faction.cpp:38-145, 153-318, 367-441, 447-520` |
| `Source/Mechanism/Events.cpp` | 414 | 分段（约 85%） | 敌袭/良性动物/移民/迁徙 | 1) `Events` 构造按 tags 分类预设；2) tier 加权刷怪 + 边缘带生成 + `pauseOnDanger`；3) 迁徙首只领路 + 多端点寻路 | `Events.cpp:35-93, 95-187, 189-218, 220-414` |
| `Source/Mechanism/Water.cpp` | 401 | 分段（约 90%） | 水节点扩散/蒸发/回灌/流向迁移/污物 | 1) 邻域平均深度扩散 + 低洼流向；2) 远处河床回灌；3) 污物/物品按 `flow` 迁移；4) 浅水按地形 soakage 蒸发 | `Water.cpp:70-318, 324-354, 371-401` |
| `Source/Mechanism/Fire.cpp` | 264 | 分段（约 80%） | 火节点传播/遇水/点燃 | 1) 温度上限 800 与 1/10 自然衰减；2) 风向主导 spark 飞溅；3) 点燃 NPC/物品/建筑/堆放区；4) 遇无桥水面生成 steam | `Fire.cpp:35-41, 67-200` |
| `Source/Mechanism/Weather.cpp` | 237 | 分段（约 85%） | 风向、降雨、季节地表演变 | 1) 风向围绕主导风向游走；2) 季节切换设置温度与 `tileChangeRate`；3) `changeAll` 按行推进避免卡顿 | `Weather.cpp:35-96, 98-213, 215-237` |
| `Source/Mechanism/Camp.cpp` | 295 | 分段（约 80%） | 营地中心/领地/水区作业/疾病/存读档 | 1) 建筑坐标均值中心与包围盒领地；2) `UpdateWaterJobs` 火时 VERYHIGH、无火 LOW；3) `diseaseModifier` 公式；4) `UpdateTier` 声明但未实现 | `Camp.cpp:57-162, 167-223, 228-243, 245-289` |
| `Source/Mechanism/Farmplot.cpp` | 274 | 分段（约 85%） | 农田耕地/播种/生长/收获 | 1) `Use` 翻地并消耗种子作业；2) 2 个月生长阶段与 1/10 枯死；3) 成熟发 HIGH 收获作业 | `Farmplot.cpp:37-55, 89-135, 137-185` |
| `Source/Mechanism/Spell.cpp` | 266 | 全文 | 法术预设、弹道、命中、存档 | 1) `immaterial` 穿障碍；2) 火焰类命中生成火；3) 预设解析与名称存档兜底 | `Spell.cpp:38-55, 71-149, 163-266` |
| `Source/Mechanism/StatusEffect.cpp` | 477 | 分段（约 90%） | 状态效果硬编码表与序列化 | 1) 单一 switch 定义 cooldown/属性倍率/持续伤害/传染；2) `IsApplyableStatusEffect` 白名单；3) `StringToStatusEffectType` 映射 | `StatusEffect.cpp:26-310, 312-402, 404-477` |
| `Source/Mechanism/Attack.cpp` | 141 | 分段（约 70%） | 攻击骰子/冷却/伤害类型 | 冷却每 tick 递减；伤害类型字符串映射 | `Attack.cpp:47-116` |
| `Source/Mechanism/SpawningPool.cpp` | 376 | 分段（约 50%） | 刷怪池/腐败/扩张 | 污物/尸体换算刷怪与扩张；腐败扩散与随机“触手”涌动 | `SpawningPool.cpp:88-200` |
| `Source/Eden/Map.cpp` | 853 | 分段（约 95%） | 地图构造/行走代价/视线/自然物/流向场/存读档 | 1) 500×500 单层网格；2) `CalculateFlow` 两段流向与 O(1) 水缓存注释；3) `GetMoveModifier` 规则；4) `Map::load` 版本迁移与全图标脏 | `Map.cpp:37-58, 84-113, 290-387, 417-452, 510-726, 748-853` |
| `Source/Eden/NatureObject.cpp` | 267 | 检索/片段 | 植物预设与存档 | 树/野生植物组件、`Fell/Harvest` 进度与按名读档 | `NatureObject.cpp:130, 213-218` |
| `Source/Config/Serialization.cpp` | 267 | 分段（约 90%） | 存档格式头/压缩/payload/加载校验 | 1) 魔术字+格式版本+压缩标志+保留字段；2) zlib level 6 可选；3) payload 顺序固定；4) 读档后 `TranslateContainerListeners/ProvideMap` | `Serialization.cpp:45-97, 104-166, 169-267` |
| `Source/Config/Mods.cpp` | 226 | 分段（约 85%） | Mod 元数据/加载顺序/覆盖/解析后处理 | 1) 核心 `gcamp_core` 必加载 + 用户 mod 目录遍历；2) `ResolveContainers/ResolveProducts`；3) 同名覆盖；4) `apiVersion` 检查但脚本调用注释 | `Mods.cpp:91-181, 210-226` |
| `Source/Config/Data.cpp` | 356 | 分段（约 40%） | 存档文件枚举/保存加载/配置/截图 | `GetSavedGames`、`LoadGame/SaveGame` 拼接 `.sav`、`SanitizeFilename` 被注释 | `Data.cpp:106-137, 215-300` |
| `Source/Config/Config.cpp` | 181 | 分段（约 70%） | 配置 cvar/键位/持久化 | 默认 cvar/键位表；输出 `setCVar(...)` 行；加载配置依赖脚本的代码被注释 | `Config.cpp:50-108, 118-143` |
| `Source/Config/Paths.cpp` | 250 | 检索 | 数据/配置/存档路径与便携模式 | `goblin-camp.portable` 检测；`savesDir/config.py` 位置 | `Paths.cpp:156-177, 225-234` |
| `Source/Math/Random.cpp` | 344 | 全文 | 全局随机/掷骰/生成器 | 1) `boost::rand48` 封装（注释称 Mersenne Twister，文档与实现不一致）；2) `SetSeed(0)` 复用全局种子；3) 时间播种 | `Random.cpp:55-57, 142-157, 267-271` |
| `Source/Geometry/Coordinate.cpp` | 94 | 检索/片段 | 坐标/方向 | 方向→坐标映射（单测覆盖） | `Coordinate.cpp`（`TestCoordinate.cpp`） |
| `Source/Log/Logger.cpp` | 64 | 检索 | 日志 tee | 同时写文件与 stderr | `Logger.hpp:30-37` |
| `Source/Screen/StatisticsDisplay.cpp` | 89 | 检索 | 结束统计屏 | 展示 statistics | `StatisticsDisplay.cpp` |
| `Source/Util/Statistics.cpp` | 220 | 全文 | 统计计数与进度等级 | 1) `GetScore`；2) `GetProgressionLevel` 6 档阈值；3) `workshops/farmplots` 无写入口 | `Statistics.cpp:115-219` |
| `Source/User/Interface/SquadsDialog.cpp` | 325 | 分段（约 40%） | 小队对话框 | 创建/修改/删除/订单按钮/武器护甲选择 | `SquadsDialog.cpp:36-91, 230-245` |
| `Source/User/Interface/Announce.cpp` | 244 | 分段 | 消息队列/历史/点击定位/升级播报 | 1) 消息去重计数与 1000 条历史；2) 进度等级播报映射 | `Announce.cpp:56-105, 214-249` |
| `Source/User/Interface/Menu.cpp` | 349 | 分段 | 建造菜单与 tier 门槛 | `preset.tier <= Camp::GetTier()` 控制可用/可见 | `Menu.cpp:188-200` |
| `Source/Graphics/TCODMapRenderer.cpp` | 258 | 分段（约 50%） | libtcod 字符渲染 | 每帧逐格重绘，源码自认最大性能热点 | `TCODMapRenderer.cpp:60-140` |
| `Source/Graphics/Tile/TileSetRenderer.cpp` | 553 | 检索/接口 | 瓦片集渲染器 | 逐格 `DrawXxx` 渲染，`//TODO factorize all those DrawFoo` | `TileSetRenderer.cpp:344` |
| `Source/Graphics/Tile/OGL/OGLTilesetRenderer.cpp` | 858 | 检索/片段 | OpenGL 瓦片集渲染器 | GLSL 着色器把字符/瓦片 ID 打包纹理查表 | `OGLTilesetRenderer.cpp:47-150` |
| `Source/Scripting/Engine.cpp` | 207 | 分段（1-190） | Python 2.7 嵌入 | 初始化/路径/环境/异常提取；主程序未调用 | `Engine.cpp:71-145` |
| `Test/Unit/TestCoordinate.cpp` | 29 | 全文 | 单测 | 唯一单测：坐标默认值与方向映射 | `TestCoordinate.cpp:1-30` |
| `Library/gcamp_core/items.dat` | 2,158 | 分段 | 物品类别树与配方 | `category_type` 继承、`components/constructedin/multiplier/fitsin/containerSize/decay` | `items.dat:1-160, 448-620` |
| `Library/gcamp_core/constructions.dat` | 713 | 分段 | 建筑预设 | `tier/category/tags/tileReqs/materials/graphic` | `constructions.dat:1-80` |
| `Library/gcamp_core/creatures.dat` | 1,319 | 分段 | 生物预设 | orc/goblin 玩家单位、troll 移民、`AI/tags/attack/faction` | `creatures.dat:1-110` |
| `Library/gcamp_core/factions.dat` | 98 | 全文 | 阵营预设 | goals/goalSpecifiers/activeTime/friends/aggressive/coward 示例 | `factions.dat:1-98` |
| `Library/gcamp_core/spells.dat` | 39 | 全文 | 法术预设 | smoke/steam/spark/fireball/large fireball | `spells.dat:1-39` |
| `Library/gcamp_core/wildplants.dat` | 361 | 分段 | 植物预设 | 树/灌木/花的高度区间、rarity、cluster、components | `wildplants.dat:1-60` |
| `Library/gcamp_core/names.dat` | 16 | 全文 | 名字音节规则 | `syllablesPre/Start/Middle/End/Post` + `rules` | `names.dat:1-16` |
| `CMakeLists.txt` / `Source/CMakeLists.txt` | 45 / 48 | 全文 | 构建依赖与目标 | C++11/17、Boost/SDL/libtcod、Python 2.7 残留、未含 Scripting | `CMakeLists.txt:6-39`；`Source/CMakeLists.txt:1-18` |
| `Readme.md` / `BUILD.using_cmake.md` | 28 / 103 | 全文 | 项目自述、构建说明 | 项目已弃置；需 Debian chroot/旧依赖构建 | `Readme.md:1-24`；`BUILD.using_cmake.md:1-3` |
| `Documentation/dev-guide.rst` | 72 | 全文 | 开发指南 | 全部章节均 TODO | `dev-guide.rst` |
| `Goblin Camp/Readme.txt` | 342 | 前 200 行 | 版本说明 | 0.12–0.21 功能列表（[自述]） | `Readme.txt` |

**合计**：逐文件台账 56 行；其中 `Source/` 核心源文件精读（全文 11 个 + 分段 24 个）**35 个**；头文件与 `.dat` 另计。

**未读文件与原因**
- `Source/Graphics/Tile/TilesetParserV1.cpp`、`TilesetParserV2.cpp`、`Sprite*.cpp`、`OGLResources.cpp`、`OGLFunctionExt.cpp`、`SDLTilesetRenderer.cpp`：属于瓦片集渲染格式细节，与“宏观经济 + 军事调度”主题关联弱，仅读接口/常量。
- `Source/User/Interface/` 其余控件（`Button/Frame/TextBox/Spinner/Dialog/StockManagerDialog/SideBar/JobDialog/ConstructionDialog/DevConsole`）与 `Source/Graphics/UI.cpp`：手写 UI 实现细节，未逐行；已确认 `SquadsDialog/Menu/Announce` 关键交互。
- `Source/Mechanism/Trap.cpp`、`Door.cpp`、`Blood.cpp`、`Filth.cpp`、`StatusEffect` 之外的小机制、`Source/Eden/NatureObject.cpp` 后半、`Source/Platform/*`：平台/辅助代码，未精读。
- `Source/Scripting/API/*`、`Library/gcamp/*.py`、`tutorial.py`：脚本引擎已停用，仅确认签名与停用状态。
- `Test/Mock/FakeIt`、`vendor/libtcod`（第三方约 3 万行）、`tools/`、`Goblin Camp/crash-reporter`（C# WinForms）、`Documentation/Screenshots`、图片/二进制资源：非核心或第三方，未展开。
- `Source/Mechanism/SpawningPool.cpp` 后半（200–376）、`Source/Eden/NatureObject.cpp` 后半：与核心循环/调度无直接关系，未逐行。
