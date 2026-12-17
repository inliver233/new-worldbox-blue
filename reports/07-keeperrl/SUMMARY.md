# 07-keeperrl 精炼摘要

- 项目：KeeperRL | 来源：https://github.com/miki151/keeperrl | commit：`95d2be4e97db2243210a71918e36a533ad94dcd1`（2025-10-27，git 仅 1 个压缩提交） | 许可证：GPL-2.0（美术另述）
- 技术栈：C++14（`-std=c++1y`）、SDL2/SDL2_image、OpenGL 2.1 立即模式、OpenAL/Vorbis/Theora、cereal、zlib、CURL、Steamworks | 规模：248 `.cpp` + 372 `.h`/47 `.hpp` 扁平置于根目录，约 110.5k 行；`data_free/game_config` 38 个文本配置约 3.7 万行（268 生物/284 家具/153 物品/117 法术/76 Buff/128 敌人），另有 39 个 UI 脚本与 8 张预设 PNG 布局
- 架构范式：OOP 对象图 + 数据驱动内容表 + `gen_variant` 变体/回调；无 ECS、无脚本 VM、模拟单线程
- 一句话定位：Steam 商业发行的单人“地下城守护者 + 矮人要塞 + Roguelike”混合体：经营多层地牢、仆从任务调度、实时/回合双制、大地图村庄/反派/退休玩家地牢异步互动
- 成熟度：活跃（2025-10 仍提交内容；`appconfig.txt` 标 `save_version=8104`、`mod_version=Alpha37`），代码保持 2013 年形态

## 五大精华
1. **按行动时刻分桶的整数时间队列**：`TimeQueue` 以 `map<ExtendedTime,Queue>`（`time+extraTurn`）调度，玩家桶优先、`extraTurn` 半回合表达加速（`time_queue.h:35-85`、`time_queue.cpp:195-237`）；`MainLoop::playGame` 用 3ms `Intervalometer` × `getGameSpeed()`（0.015–0.06）换算 `step`（`main_loop.cpp:291-320`、`window_view.cpp:1168-1175`），暂停时把局部时钟小数推进到 0.99 冻结动画。`Model::tick` 固定五阶段：生物→关卡→阵营→重建领地→外部敌人（`model.cpp:143-163`）。
2. **效用行为栈 + 惰性任务池双层 AI**：`MonsterAI::makeMove` 对行为打分并乘权重，权重降序支配剪枝（`monster_ai.cpp:1224-1262`）；仆从 `ByCollective` 走固定首命链并从 `TaskMap` 拉取最近/可抢占任务（`monster_ai.cpp:811-1108`、`task_map.cpp:64-123`）；任务由 `MinionActivities::generate` 按活动惰性生成，可 `chain/withTeam/allianceAttack/campAndSpawn`（`task.cpp`）。
3. **稀疏地图 + 版本号脏表 + 按 `MovementType` 惰性扇区**：`SquareArray` 未写格共享只读默认格（`square_array.h:8-37`）；`DirtyTable` O(1) 复位（`util.h:1023-1055`）；`Sectors` 并查集式增删、格子变动时全剖面增量更新（`sectors.cpp:38-135,198-209`、`position.cpp:1062-1077`）；寻路用误差启发式 + 反向 15 步 + 15 格裁剪（`shortest_path.cpp:283-300`）。
4. **文本 DSL 与二进制存档同构的数据驱动层**：同一 `serialize()` 服务 `PrettyInputArchive` 与 cereal；支持 `#` 注释、`Def…End` 宏、`inherit/append`、`KeyVerifier`、按目录叠加 mod（`pretty_archive.cpp:130-290,378-436`、`content_factory.cpp:329-470`、`game_config.h:56-66`）；80+ Effect 变体可组合成 Buff/法术/陷阱/气体规则（`effect_type.h:435-543`）。
5. **退休地牢式持久世界**：`Game::prepareSiteRetirement` 把玩家阵营转 `VillageControl` 并注入硬编码触发器（`game.cpp:270-322`），`saveMainModel` 把 `Model+ContentFactory` 压成 `.sit` 上传，新战役反序列化为大地图站点（`main_loop.cpp:160-189,1284-1343`）；村庄攻击无中央导演，由 13 种触发器概率上界取 max（`village_behaviour.cpp:73-256`、`village_control.cpp:413-462`）。

## 可复用设计 Top 5（Must/Should）
- [Must] 按行动时刻分桶的整数时间队列 + 整 tick 边界慢系统（`time_queue.h:35-85`、`model.cpp:143-163`）
- [Must] 稀疏格网 + 版本号脏表 + 按通行剖面惰性维护连通扇区（`square_array.h:8-37`、`sectors.cpp:38-135`）
- [Must] 文本配置/二进制存档同构的 `serialize()` + `Def/inherit/append` + 键校验 + 目录叠加（`pretty_archive.cpp:130-290`、`content_factory.cpp:329-470`）
- [Must] 效用行为栈（权重降序剪枝）+ 惰性 Task 池 + 活动工厂（`monster_ai.cpp:1224-1262`、`task_map.cpp:64-123`）
- [Should] `Faction = 共享数据 + 可替换 CollectiveControl`（玩家与 AI 同一阵营代码）+ 触发器概率生态（`collective_control.h`、`village_behaviour.cpp:169-256`）

## 避坑与不要照抄 Top 3
- 不要照抄扁平 248 文件根目录与 3000–5000 行 god file（`gui_builder.cpp` 5392、`player_control.cpp` 4033、`level_maker.cpp` 3331、`creature.cpp` 3061、`effect.cpp` 2999、`collective.cpp` 1861），也不要把输入/HUD/建造/外交全塞进 `PlayerControl`。
- 不要照抄全局 `RandomGen Random` 单例（按 `time(nullptr)` 播种、状态不入档，`main.cpp:354`、`util.h:888`）与文件级静态暂存表（`shortest_path.cpp:56-57`、`sectors.cpp:98`）；它们使并行、重入和确定性回放都难以实现。
- 不要照抄 `TribeId::switchForSerialization` 全局切换、写死在 `Game::prepareSiteRetirement`/`VillageBehaviour` 的规则常量、注释掉的 `testTimeQueue`（`test.cpp:59-82`）与“Temporarily disabled”可见性检查（`task.cpp:807`）；`check_serial.sh` 只比字段名集合，不能防止顺序/条件分支漂移。

## 独特亮点（其他项目没有的）
- 退休地牢 `.sit` 文件 + Steam/HTTP 分发，服务器只存文件不跑模拟（`main_loop.cpp:160-189,1284-1343`）。
- “实时经营/回合制冒险”由 `Game::isTurnBased() = !players.empty()` 直接切换，同一 `Model`、同一任务池、同一存档（`game.cpp:210-212`）。
- `DirtyTable` 版本号 + 固定 `360×360` 上界静态表 + 按 `MovementType` 惰性扇区，组合出极简的“地图派生索引”体系。
- 数据驱动的 `Effect`/`CreaturePredicate`/`AttackTrigger`/`LayoutGenerator`/`BuffInfo` 组合子 DSL 复用同一文本 archive。
- 随机布局 DSL（`random_layouts.txt`）+ PNG 调色板预设布局 + 内置生成器三源，服务于同一 `LevelMaker` 管线。

## 对自研 WorldBox-like 的关键启示（≤5 条）
- 时间调度用“每实体下次行动时刻”的整数堆/分桶，把气候、政治、经济等慢系统挂在整 tick 边界，天然支持速度档与暂停。
- 单位 AI 用“每回合重新评分的 3–6 个行为 + 跨回合任务对象”，比行为树/GOAT 规划器省配置且可序列化；活动由家具/地点数据驱动。
- 地图层坚持“固定上界 + 稀疏格 + 版本号脏表 + 按通行剖面增量扇区”；寻路用改造代价加权 + 粗启发式，不追求严格最短路。
- 内容与规则数据化：文本文件按目录叠加做 Mod，Effect/Predicate 变体组合做神力/事件/祝福；存档与配置共用结构体定义。
- 若要“玩家作品互访/世界快照”，学退休地牢的“冻结模型 + 内容 schema + 版本窗口”，但从第一天就把 RNG 状态纳入存档并做显式迁移链。

## 局限与未验证项
- 只读分析，未编译/未运行；性能结论来自代码结构与注释，无实测帧时/内存。
- `effect.cpp`(2999)、`fx_*`、`gui_builder.cpp`(5392)、`gui_elem.cpp`(3393)、`scripted_ui.cpp`(1397)、`body.cpp`、`position.cpp` 只做分段/检索；`server/*.php`、Steam 代码未审。
- 付费 `data/` 不在仓库，内容/美术总量无法评估；git 历史仅 1 个压缩提交，演化时间线不可考。
- 推测量（每秒可见时间单位、任务扫描最坏复杂度、领地重建成本）未 profiling 验证。

## 关键源码路径
- `main_loop.cpp:273-354` — `MainLoop::playGame` 帧循环/步长/暂停/存档
- `game.cpp:388-485` — `Game::update/updateModel/tick` 全局调度
- `model.cpp:116-163` — `Model::update/tick` 五阶段
- `time_queue.cpp:117-237` — 时间桶、玩家优先、额外行动
- `monster_ai.cpp:1224-1262` — 效用评分与剪枝；`:811-1108` `ByCollective` 首命链
- `task_map.cpp:64-123` — `getClosestTask`；`task.cpp:166-2028` 任务工厂
- `sectors.cpp:38-135,198-209` — 扇区增删/分裂；`shortest_path.cpp:259-302` 寻路
- `level_maker.cpp:2868-2986` — 地表生成管线；`layout_generator.cpp:202-368` 布局 DSL
- `content_factory.cpp:329-492` — 数据加载/校验/合并；`pretty_archive.cpp:130-436` 文本 DSL
- `renderer.cpp:32-93` — 按纹理批渲染；`map_gui.cpp:1432-1560` 每格缓存与脏刷新
- `game.cpp:270-322` — 退休站点；`main_loop.cpp:1284-1343` 加载退休站点
- `village_behaviour.cpp:169-256`、`village_control.cpp:413-462` — 触发器生态与组队突袭

## 置信度与推荐精读指数
- 置信度：高（核心模拟/调度/任务/AI/寻路/存档/数据管线均通读核心文件并以 `路径:行号` 取证；仅 `effect.cpp`、FX、GUI 控件库、网络/服务端为抽样） | 精读指数：★★★★★ | 原文报告：`reports/07-keeperrl/REPORT.md`（约 15,700 中文字，全文 10.6 万字符）；配套 `APPENDIX.md`、`ESSENCE.md`、`READING_LOG.md`、`notes/`（7 篇）
