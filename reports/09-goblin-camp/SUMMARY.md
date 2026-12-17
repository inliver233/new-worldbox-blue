# 09-goblin-camp 精炼摘要

- 项目：Goblin Camp | 来源：https://github.com/Andres6936/GoblinCamp | commit：`20ab0f8af223a3e54a12964c15542ace65bfa1c7`（单提交快照） | 许可证：GPLv3
- 技术栈：C++11/17、CMake、Boost（thread/system/filesystem/serialization/iostreams）、SDL、OpenGL、libtcod（vendored + Doryen）、zlib；残留 Python 2.7 查找但脚本库未接入构建 | 规模：445 文件约 51MB；`Source` 32,169 行 + `Include` 10,165 行 C++；`Library/gcamp_core/*.dat` 4,704 行
- 架构范式：旧式 OOP + 全局单例（`Game/Map/JobManager/StockManager/Camp/Stats`）+ 数据驱动 `.dat` 预设 + 函数指针策略 + 访问者渲染；无 ECS/Actor/通用事件总线
- 一句话定位：受 Dwarf Fortress / Dungeon Keeper / Anno 1404 启发的 roguelike 殖民地建造游戏，玩家间接管理经济与军事（`Readme.md:3-5`）
- 成熟度：原始项目 2011 年后停更，本仓库为可构建的现代化快照（主菜单 "Goblin Camp V2021"，`Source/Util/GCamp.cpp:373`）；多处半成品/被注释功能（脚本引擎停用、tier/进度接线缺失）

## 五大精华

1. **Job 前置链 + 显式预留 + 有界匈牙利匹配**（最值得抄）：`Job` 以有序 `Task` 列表为执行单元，带 `preReqs/parent/reservedEntities/reservedSpot/reservedContainer/tool/attempts`（`Include/Goblin/Task/Job.hpp:45-160`）；生产/建造把搬运拆成 Pickup 子作业作为前置（`Source/Mechanism/Construction.cpp:795-866`、`Source/Util/Game.cpp:133-243`）；每秒解冻、每 tick 在每优先级/每类最多 20 个作业上用 `10000-距离`（工具不符 `-2000`）做匈牙利匹配（`Source/Task/JobManager.cpp:172-249, 376-518`、`Source/Task/KuhnMunkres.cpp:19-147`）。
2. **最低库存驱动的自动派单经济**：`StockManager` 从建筑 products 与树 components 反推可生产物（`Source/Mechanism/StockManager.cpp:62-128`）；每秒按 `difference = minimums - typeQuantities` 分母 `multiplier`、母工坊数限额 10，生成砍树/采沼铁/灌桶/工坊生产/倾倒作业（`StockManager.cpp:130-322`）；物品构造/销毁/转阵营经 `UpdateQuantity` 增量维护库存（`Source/Entity/Item.cpp:119-126, 540-547`）。
3. **25Hz 分层调度 + 抽样节流 + 延迟回调**：`UPDATES_PER_SECOND=25`、`MONTH_LENGTH=6000`（`Include/Goblin/Util/GCamp.hpp:18`、`Game.hpp:43`）；`MainLoop` 以 `sleepMilli` 对齐 40ms（`Source/Util/GCamp.cpp:144-180`）；`Game::Update` 按每 tick/每秒/每月分档，水 1/50 抽样、自由物品约 5 秒一次、Naturify 1/25、NPC 思考 5Hz（`Source/Util/Game.cpp:1079-1347`）。
4. **小队轮转订单 + 阵营目标机**：`Squad` 用并行 `orders/targetCoordinates/targetEntities` 与成员 `orderIndex` 轮转命令（`Include/Goblin/Mechanism/Squad.hpp:31-101`、`Source/Mechanism/Squad.cpp:70-75`）；`NPC::GetSquadJob` 自动按 `weapon/armor` 类别换装并执行 GUARD（远程找 RANGEDADVANTAGE 高地）/FOLLOW（`Source/Entity/NPC.cpp:1895-2014`）；敌对势力在 `factions.dat` 用 goals+goalSpecifiers+activeTime 数据化生成拆家/杀敌/偷窃/巡逻/到期撤退（`Source/Mechanism/Faction.cpp:203-318, 424-441`）。
5. **数据驱动配方/建筑/生物 + 同名 Mod 覆盖 + 版本化二进制存档**：`Mods::Load` 先核心 `gcamp_core` 再遍历 mod 目录，依序加载 7 类 `.dat`，同名定义重置覆盖，最后 `ResolveContainers/ResolveProducts`（`Source/Config/Mods.cpp:135-181, 210-226`、`Source/Mechanism/Construction.cpp:761-793`）；存档为 Boost 二进制 + 魔术字 `0x47434d50` + 格式版本 `0x01` + 可选 zlib level 6，逐类 `BOOST_CLASS_VERSION` 迁移，读档后重连容器监听者/阵营成员/地图指针（`Source/Config/Serialization.cpp:45-97, 148-262`、`Source/Util/Game.cpp:2882-3004`）。

## 可复用设计 Top 5（Must/Should）

- [Must] **Job/Task + 预留协议 + 有界匹配**：复合流程可回滚、避免抢物抢格（`Job.hpp:45-160`、`Job.cpp:64-79, 186-225`、`JobManager.cpp:376-518`）
- [Must] **最低库存自动派单**：玩家只设阈值，系统闭环采集—加工—入库（`StockManager.cpp:62-128, 130-322`）
- [Must] **配方与建筑解耦数据化**：`constructedin/multiplier/components/fruits` 自动绑定工坊与副产物（`Item.cpp:469-538`、`Construction.cpp:317-474, 761-793`）
- [Should] **小队订单轮转 + 装备类别补给**：低成本持续命令与自动换装（`Squad.hpp:31-101`、`NPC.cpp:1895-2014`）
- [Should] **脏瓦片只读缓存 `CacheTile` + 限额异步寻路**：规则集中、可并发读、门/陷阱/隧道/火/桥/水深统一代价（`Include/Goblin/Eden/Map.hpp:41-48`、`Source/Entity/Tile.cpp:488-528`、`Source/Eden/Map.cpp:778-799`）

## 避坑与不要照抄 Top 3

- **全局单例 + 上帝类/厚实体 + 无测试**：`Game.cpp` 3,004 行、`NPC.cpp` 3,634 行、`NPC::Think()` 约 1,000 行（`Source/Entity/NPC.cpp:655-1654`），唯一单测只测 `Coordinate`；重构漏接线导致 `Camp::UpdateTier()` 只有声明、`Statistics::workshops` 从不递增，进度与 tier 门槛失效（`Camp.hpp:67`、`Statistics.cpp:185-205`）。
- **半断线的可选能力**：`Source/Scripting`（Python 2.7 桥）未纳入构建、所有 `Script::*` 调用被注释（`GCamp.cpp:78, 127, 179, 327`、`Mods.cpp:176`、`Game.cpp:283, 763, 841`），但配置/文档/`apiVersion` 逻辑仍在；UI 有 Patrol 按钮而 AI 无分支（`SquadsDialog.cpp:71`、`NPC.cpp:1970-2011`）。
- **隐式编码与重容器**：`WAIT` 用 `Coordinate.x/5` 秒、`Entity::uid` 不回收（`Entity.cpp:36` FIXME）、每格两个 `std::set`（`Tile.hpp:62-63`）、每 tick 线性遍历所有堆积区（`Game.cpp:942` TODO）、按需创建寻路线程而非线程池（`NPC.cpp:1736-1745`）、抽签式随机不可复现。

## 独特亮点（其他项目没有的）

- 将“需求驱动内部作业 + 抢占”统一进 Job 队列：口渴/饥饿/疲劳/疾病自动生成 `internal` 作业，`hunger>48000` 打断当前工作甚至同类相食（`NPC.cpp:268-406, 314-356`）。
- 共享 `flow` 方向场统一水扩散、污物/血顺流、河中物品漂移；共享风向统一火/烟/蒸汽飞溅（`Map.cpp:510-726`、`Water.cpp:70-318`、`Fire.cpp:67-200`）。
- `FlightPath` 弹道框架统一箭矢、法术、烟、被击飞与建筑爆炸抛散，按高度决定命中概率（`Item.cpp:591-657`、`Spell.cpp:85-149`、`NPC.cpp:2288-2296`）。
- 堆区“容器需求 demand”记账与自动再平衡/动态扩容（`Stockpile.cpp:456-529, 596-645`）。
- 状态效果表以 `cooldown/statChanges[]/resistanceChanges[]/damage/contagionChance/applicableResistance` 建模（虽硬编码在 `Source/Mechanism/StatusEffect.cpp:28-310`），玩家友方 NPC 会自动找对应解药物品生成内部作业（`NPC.cpp:569-605`）。
- 存档头部有魔术字、格式版本、压缩标志与保留字段，读档后统一重连容器监听者/阵营成员/地图指针（`Serialization.cpp:64-97, 255-258`）。

## 对自研 WorldBox-like 的关键启示（≤5 条）

- 以“资源账本 + 最低保有量 + 自动作业”替代微观指挥，先把 Job/Task/预留/匹配做成独立可测内核。
- 用显式 `World` 上下文注入替代全局单例；用稳定 ID（字符串/哈希）替代预设数组下标，保证 Mod 与存档兼容。
- 用固定步长 + 显式分层调度/轮转 + 可序列化 RNG，换取确定性回放与抽帧调试能力，而非隐式概率抽签。
- 网格层与稀疏实体层分离（避免每格重容器），寻路读独立只读缓存、线程池预算化。
- 任何 UI 命令/数据枚举都要在 AI/规则端穷举接线并加集成测试；功能要么完整接入，要么删除。

## 局限与未验证项

未构建/运行；`Camp::tier` 无赋值、`UpdateTier` 无定义、`Statistics::workshops` 无写入、`GetSquadJob` 无 PATROL 分支为静态检索事实，其运行时后果为 [推断]；`DevConsole` 对 `Script::*` 引用是否真实断链未编译验证；`Tile::ResetType` 用全局随机导致 seed 不可完全复现 [推断]；`Readme.md` 与 `BUILD.using_cmake.md` 构建说明不一致；`Documentation/dev-guide.rst` 全为 TODO；`Tile::ResetType` 消耗全局随机，[推断] 相同 seed 无法复现完全相同的世界外观；`NPC::Damage` 第 2409 行运算符优先级使 PIEIRCE 的 Gib 判定不受 1/10 限制，属静态阅读发现的疑似 bug；`Camp::Update` 的疾病修正用整数除法，20–29 人时为 0 且 <20 人平方后为正。

## 关键源码路径

- `Source/Util/GCamp.cpp:69-180` — `GCMain` 与 25Hz `MainLoop`
- `Source/Util/Game.cpp:1079-1347` — `Game::Update` 分层调度与月度结算
- `Source/Util/Game.cpp:1555-1718` — `GenerateMap` 生成管线
- `Source/Task/JobManager.cpp:376-518` — Hungarian 指派与 20 上限
- `Source/Task/Job.cpp:64-79, 186-225` — 预留释放与失败级联
- `Source/Mechanism/StockManager.cpp:62-322` — 最低库存自动派单
- `Source/Mechanism/Construction.cpp:317-474, 795-866` — 生产完成与前置搬运
- `Source/Mechanism/Stockpile.cpp:456-645` — 堆区扩容/需求再平衡
- `Source/Entity/NPC.cpp:655-1654, 1895-2014` — `Think()` 状态机与小队命令
- `Source/Mechanism/Faction.cpp:203-318` — 阵营目标机
- `Source/Eden/Map.cpp:510-726, 778-799` — 流向场与脏缓存
- `Source/Config/Serialization.cpp:45-262` — 存档格式与版本迁移

## 置信度与推荐精读指数

- 置信度：高（核心源文件 35 个精读、锚点逐条核对；未运行验证运行时效果） | 精读指数：★★★★☆ | 原文报告：`reports/09-goblin-camp/REPORT.md`；精华卡 `ESSENCE.md`；台账 `READING_LOG.md`；附录 `APPENDIX.md`；笔记 `notes/`（7 篇）；额外索引 `EXTRA_INDEX.md`
