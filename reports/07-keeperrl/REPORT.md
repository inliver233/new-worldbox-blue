# 07-keeperrl 深度调研报告：KeeperRL

> 调研对象：`repos/07-keeperrl`（只读）。本报告所有 `路径:行号` 均对应仓库工作树，符号名可用 `rg` 复核；推断处标 `[推断]`/`[归纳]`。配套材料：`SUMMARY.md`（导航摘要）、`ESSENCE.md`（精华卡）、`APPENDIX.md`（数据结构/常量/公式/锚点索引）、`READING_LOG.md`（逐文件台账）、`notes/`（7 篇 Agent Note）。

## 0. 元信息与仓库速览

- **项目**：KeeperRL（Steam AppID 329970，`steam_appid.txt`）。来源：https://github.com/miki151/keeperrl。本地路径：`E:\新worldbox项目调查\参考项目\repos\07-keeperrl`。
- **commit**：`95d2be4e97db2243210a71918e36a533ad94dcd1`，提交时间 `2025-10-27T20:49:58+01:00`，提交信息 `Add witch adventurer`。`git rev-list --count HEAD` 结果为 **1**——上游把历史压成了一个提交，因此本报告无法用 `git log` 还原演化过程，只能依赖代码内注释（如 `collective.h:336` 的 `// Remove after alpha 27`）与遗留标记判断历史。
- **许可证**：GPL-2.0（`COPYING.txt` / `LICENSE` 各 18365 字节；`COPYING-MEDIA.txt` 对美术另述；`LICENSE_THEORAPLAY.txt` 为视频解码库许可）。仓库根 `README.md` 仅 980 字节，只给编译说明（且含 `gcc-4.8.2 OR clang-3.5`、Ubuntu 14.4 等明显过期内容），不含设计文档——本报告全部结论来自源码与数据文件，不引用 README 宣传语。
- **版本号**：`appconfig.txt` 写明 `"save_version" "8104"`、`"mod_version" "Alpha37"`、`"steamworks" "1"`、`"upload_url" "http://keeperrl.com/~retired/37"`（`appconfig.txt:1-4`）。`save_version` 以“主版本×100+小版本”管理存档兼容，兼容窗口为 `loadedVersion / 100 == saveVersion / 100`（`main_loop.cpp:96-98`）。
- **规模**（去除 `extern/` 后）：`*.cpp` 248 个、`*.h` 372 个、`*.hpp` 47 个；`wc -l` 合计 **110502** 行（根目录 `.cpp` 83081 行、`.h/.hpp` 27634 行）。**所有 C++ 源文件扁平放在仓库根目录**，没有 `src/` 子目录或命名空间分包；`extern/` 仅含 `cereal`、`lodepng`、`cxxopts.h`、`ProgramOptions.h`、`expected.hpp`、`optional.h`、`variant.hpp` 等轻量第三方/自研头文件。
- **数据规模**：`data_free/game_config` 有 41 个顶层条目（38 个 `.txt` + `map_layouts/` + `translations/`），文本合计 37115 行：`names.txt` 14191、`creatures.txt` 5659（268 个顶层定义）、`enemies.txt` 2959（128）、`furniture.txt` 2682（284）、`items.txt` 2201（153）、`random_layouts.txt` 1267（布局组合子 DSL）、`spells.txt` 1056（117）、`tiles.txt` 1027、`immigration.txt` 1025、`build_menu.txt` 633、`item_lists.txt` 584、`buffs.txt` 528（76）、`workshops_menu.txt` 429、`biomes.txt` 399、`keeper_creatures.txt` 319（16）、`endless_enemies.txt` 311、`technology.txt` 197（42）。`data_free/ui` 有 39 个 UI 脚本与图标；`data_free/game_config/map_layouts` 仅 8 个 PNG（预设建筑平面图，如 `castle1/castle1_1.png`）；大量美术/音效/额外布局位于付费目录 `data/`，仓库中不存在（`main.cpp:284-290` 区分 `paidDataPath` 与 `freeDataPath`）。
- **一句话定位**：Steam 商业发行的单人《地下城守护者（Dungeon Keeper）+ 矮人要塞 + Roguelike》混合体——玩家扮演 Keeper 经营多层地牢、派仆从挖掘/建造/生产/训练，同时可附身单个冒险者回合制探索，并与大地图上的村庄、反派与“其他玩家退休的地牢”互动；C++14 + SDL2 + OpenGL 2.1 + OpenAL，纯 2D 精灵/ASCII，无网络多人实时同步，只有 HTTP/Steam Workshop 的异步内容交换。
- **维护状态**：活跃的商业项目（2025-10 仍在提交新内容 `Add witch adventurer`），代码风格与架构保持 2013 年左右的形态（`Copyright (C) 2013-2014 Michal Brzozowski`），属于“长期演化、单体、高耦合但可运行”的 C++ 游戏代码库样本。

## 1. 项目定位与架构总览

### 1.1 设计目标与要解决的问题

从源码看，项目要同时满足五个互相拉扯的目标：(1) **实时经营 + 回合制冒险两种节奏共用一套模拟**（`Game::isTurnBased()` 仅由“玩家是否附身生物”决定，`game.cpp:210-212`）；(2) **Roguelike 的确定性可存档**——几乎所有世界状态都走 cereal 序列化，连 `ContentFactory`、`Task` 回调、`EventGenerator` 监听者与 `Behaviour` 都能进存档；(3) **内容可被 mod 覆盖且无需重新编译**（39 类文本配置 + PNG 布局）；(4) **商业内容的“付费/免费”拆分**（`data_free` 与 `data` 目录分离，`main.cpp:284-290`）；(5) **零服务器算力的持久世界**（退休地牢 `.sit` 文件与 Steam/HTTP 分发，`main_loop.cpp:160-189`、`game.cpp:270-322`）。

[归纳] 这是一套典型的“以对象图为中心、以数据表为内容、以变体与回调替代继承层次”的 C++ 游戏架构：没有 ECS、没有脚本虚拟机、没有消息队列线程；用全局单例随机数、静态暂存表与大量 `CHECK` 换取开发速度和确定性。

### 1.2 顶层模块与目录职责（全模块覆盖表）

| 模块/目录（或根目录文件群） | 规模 | 职责 | 关键文件 | 是否精读 | 核心机制 | 可借鉴点 |
|---|---|---|---|---|---|---|
| 入口与主循环 | `main.cpp`(547)、`main_loop.*`(141/1541)、`clock.*`(48/87)、`options.*`(约400) | 命令行、数据目录、窗口/音频初始化、菜单、`playGame` 帧循环、存档/读档、Mod 管理 | `main_loop.cpp`、`main.cpp` | 是 | `Intervalometer(3ms)` 换算 step；`getGameSpeed` 四档；退出时自动存档/退休上传 | 主循环与模拟解耦；版本兼容窗口；mod 目录叠加 |
| 全局游戏层 | `game.h/.cpp`(182/1004) | 多 `Model` 站点表、`GlobalTime`、tick、玩家/反派索引、太阳、统计、联盟总攻、退休 | `game.cpp` | 是 | `Game::tick` 五件事；`updateModel` 20ms 预算；`prepareSiteRetirement` | 多站点世界用 `Table<PModel>` + 坐标；模型各自 `localTime` |
| 模型与关卡 | `model.h/.cpp`(160/443)、`level.h/.cpp`(234/762)、`square.h`/`square_array.h`/`furniture_array.h`/`furniture.*`/`position.*`(186/1374) | 单站点模拟单元：层、方格、家具、光照、可见性、连通性、生物列表、墓地 | `model.cpp`、`level.cpp`、`position.cpp` | 是 | `Model::tick` 五阶段；稀疏 `SquareArray`；`Sectors` 按 `MovementType` 惰性维护；`DirtyTable` | 稀疏格 + 版本号脏表 + 派生连通索引 |
| 生物与属性 | `creature.h/.cpp`(483/3061)、`creature_attributes.*`、`body.*`(1083)、`equipment.*`、`item*.*`、`creature_status.h`、`health_type.h` | 生物属性/经验/装备/身体部位/伤势/战斗/死亡/掉落/Buff/随从 | `creature.cpp`、`body.cpp` | 是（分段） | 防御链公式 `getDamage`；1.07 幂侧翼；击杀经验由 `highestAttackValueEver` 差决定；`Body::takeDamage` 部位伤势 | 数据化属性名（`AttrType` 字符串）；身体部位与伤势；经验/晋升分离 |
| 控制器与 AI | `controller.h/.cpp`、`monster_ai.h/.cpp`(70/1390)、`player_control.*`(312/4033)、`minion_controller.*`、`warlord_controller.*`、`behaviour` 内嵌于 `monster_ai.cpp` | 玩家输入控制器、怪物/野兽/小队/军阀 AI、仆从活动 | `monster_ai.cpp`、`player_control.cpp` | 是 | 效用行为栈 + 权重降序剪枝；`ByCollective` 首命链；`WarlordBehaviour` 团队命令 | 行为打分 + 惰性任务拉取 |
| 任务与活动 | `task.h/.cpp`(138/2118)、`task_map.*`(81/334)、`minion_activity.*`(67/约400)、`minion_activity_map.*`、`collective_teams.*`、`team_order.h`、`task_callback.h` | 跨回合任务对象、任务池多索引、活动枚举与生成器、队伍 | `task.cpp`、`task_map.cpp` | 是 | 30+ 任务工厂；`chain/withTeam/allianceAttack/duelTask`；`TaskMap::getClosestTask` 抢占与冷却 | 任务即对象、组合子表达复合行为 |
| 阵营与生产 | `collective.h/.cpp`(351/1861)、`collective_config.h`、`workshops.*`、`furnace.*`、`zones.h`、`territory.h`、`known_tiles.h`、`construction_map.h`、`minion_equipment.*`、`immigration.*`(105/685)、`technology.*`、`dancing.*`、`automaton_part.h`、`promotion_info.h` | 阵营成员/领地/建造计划/生产队列/科技/移民/装备/区域/士气/监狱 | `collective.cpp`、`workshops.cpp`、`immigration.cpp` | 是（分段） | `Collective::tick` 分层周期（每 tick/5 tick/40 tick）；`Workshops::Type` 队列与债务；`ConstructionMap` 计划→任务→扣资源 | 玩家与 AI 共用 `Collective`，策略放 `CollectiveControl` |
| 敌对村庄与外部敌人 | `village_control.*`(75/464)、`village_behaviour.*`(44/256)、`attack_trigger.h`、`attack_behaviour.h`、`external_enemies.*`(52/153)、`endless_enemies.txt`、`enemy_factory.*`、`enemy_info.h`、`conquer_condition.h`、`villain_type.h` | 村庄触发器概率、组队突袭/伏击/赎金/决斗、无尽波次、征服条件 | `village_behaviour.cpp`、`village_control.cpp`、`external_enemies.cpp` | 是 | 13 种 `AttackTrigger` 概率上界取 max；`updateFreq=0.1` 抽帧；`launchAttack` 跨模型；`CampAndSpawn` 营地 | 无中央导演的触发器生态；阈值/分段函数 |
| 事件与消息 | `game_event.h`、`event_generator.*`、`event_listener.h`、`player_message.*`、`message_generator.*`、`msg_type.*`、`statistics.h`、`highscores.*` | 领域事件广播（24 种）、玩家消息/优先级、统计与高分 | `game_event.h`、`event_generator.cpp` | 是 | `variant` 事件 + 弱引用监听者同步分发；`EventListener<T>` RAII | 事件总线简单直接；注意重入与漏分支 |
| 存档与序列化 | `serialization.h`、`parse_game.h`、`check_serial.sh`、`gen_version.sh`、`pretty_archive.*`(541/567)、`pretty_printing.*`、`key_verifier.h`、`main_loop.cpp` 存档函数 | 二进制存档（gzip+cereal）、文本配置解析（槽宏/继承）、键校验、构建期一致性门禁 | `serialization.h`、`pretty_archive.cpp`、`check_serial.sh` | 是 | 同一 `serialize()` 双 archive；`Def…End` 宏；`inherit/append`；`SERIAL`↔`ar` diff | 一套 struct 两种序列化；构建期自检 |
| 数据与内容 | `content_factory.h/.cpp`(122/512)、`game_config.h/.cpp`(68/86)、`data_free/game_config/*`、`data/free` UI/图像、`translations.*`、`t_string.*` | 39 类内容表、PNG 预设布局、随机布局 DSL、文本本地化、启动校验 | `content_factory.cpp`、`game_config.cpp` | 是 | 目录顺序叠加；`ContentFactory::merge`；加载期交叉校验；`Def`/`inherit` 宏 | 配置即 mod；校验前置 |
| 风险/魔法/效果 | `effect.h`/`effect_type.h`(63/562)、`effect.cpp`(2999)、`spell.h/.cpp`、`spell_map.*`、`spell_school*`、`lasting_effect.*`(1425)、`buff_id.h`、`buffs.txt`、`spells.txt` | 80+ 效果变体 DSL、法术/法术学校/冷却、内置 `LastingEffect`、数据驱动 Buff | `effect_type.h`、`effect.h`、`buff_info.h` | 分段 | `EffectType` 变体组合树；`BuffInfo` 的 `start/tick/endEffect`；`Creature::processBuffs` | 可序列化的规则组合树 |
| 世界生成 | `level_maker.h/.cpp`(58/3331)、`layout_generator.h/.cpp`(213/403)、`layout_canvas.h`、`map_layout.*`、`map_layouts.*`、`campaign_builder.*`(49/417)、`campaign.*`(107/325)、`biome_info.h`、`z_level_info.h`、`resource_counts.h`、`settlement_info.h`、`perlin_noise.*`、`dungeon_level.*`、`external_enemies_type.h` | 单层生成器组合、随机布局 DSL、预设 PNG 布局、Z 层表、世界地图地形与反派放置 | `level_maker.cpp`、`layout_generator.cpp`、`campaign_builder.cpp` | 是（分段） | `MakerQueue` 顺序管线；`RandomLocations` 放置；`NoiseMap` 分位派发；`Connector` 最短路连通 | 生成器即函数组合；失败重试 `LevelGenException` |
| 寻路与空间 | `shortest_path.*`(119/430)、`sectors.*`(56/215)、`field_of_view.*`(62/164)、`vision.*`(36/31)、`bucket_map.*`、`creature_bucket_map.*`、`position_matching.*`、`territory.*`、`zones.h`、`construction_map.h`、`known_tiles.h`、`map_memory.*` | A*、反向受限搜索、连通分量、可见性、空间分桶、位置匹配、区域/领地/记忆 | `shortest_path.cpp`、`field_of_view.cpp`、`sectors.cpp` | 是 | 误差启发式 + 15 步反向 + 15 边距；四象限 FOV；扇区并查集 | 可达性索引 + 加权改造代价 |
| 渲染与 UI | `renderer.*`(189/1037)、`map_gui.*`(238/1598)、`window_view.*`(253/1183)、`view.*`、`view_object.*`、`view_index.*`、`view_layer.h`、`gui_elem.*`(369/3393)、`gui_builder.*`(341/5392)、`scripted_ui.*`(100/1397)、`tileset.*`、`texture.*`、`animation.*`、`fx_*.*`、`framebuffer.*`、`fontstash.*` | OpenGL 2.1 精灵/文字绘制、每格视图缓存、分层渲染、数据驱动 UI 脚本、粒子特效 | `renderer.cpp`、`map_gui.cpp`、`window_view.cpp` | 分段 | `deferredSprites` 按纹理 flush；`ViewIndex` 脏格缓存 + 1 秒兜底；`ScriptedUI` 文本布局 | 视图快照接口 + 批量绘制 |
| 音频/视频 | `audio_device.*`、`sound_library.*`、`music.*`、`jukebox.*`、`sound.*`、`theoraplay.*`、`play_video` | OpenAL 音效、Ogg 音乐、Theora 开场视频 | `music.h`、`audio_device.h` | 检索 | 音频独立线程 + 互斥；`SoundQueue` | 音频异步化 |
| 网络/Steam/服务 | `file_sharing.*`(821)、`steam_*.*`、`highscores.*`、`server/*.php`(8 文件)、`unlocks.*` | 上传/下载退休站点与 mod、Steam Workshop/UGC、排行榜、留言板、bug 报告、解锁 | `file_sharing.h`、`server/upload_scores.php` | 检索 | `AsyncLoop` 上传队列；CURL/Steam 双通道；`GAME_EVENTS` 埋点 | 服务端只做文件与榜单 |
| 基础设施/容器 | `util.h`(1919)、`util.cpp`、`my_containers.h`(514)、`owner_pointer.h`(332)、`unique_entity.h`、`entity_*/`、`hashing.*`、`debug.h`、`enum_variant.h`、`gen_variant*.h`、`serialize_optional.h`、`stdafx.h`、`mem_usage_counter.*`、`progress.*`、`file_path.*`、`directory_path.*`、`gzip`/`gzstream.h`、`unzip.*` | 容器、所有权智能指针、ID、枚举变体宏、日志/断言、进度条、路径 | `util.h`、`owner_pointer.h`、`serialization.h` | 分段 | `Table<T>` 列主序（x 为主序）连续 `unique_ptr<T[]>`；`DirtyTable`；`OwnerPointer`=`shared_ptr` | 轻量容器与强类型 ID |
| 构建/平台 | `CMakeLists.txt`、`Makefile`、`Makefile-steam`、`Makefile-win`、`cmake/`、`mac/`、`.github/` | CMake/Make 两套构建、Steam 链接、mac 工程 | `CMakeLists.txt`、`Makefile` | 是 | `check_serial.sh` 自定义命令；PCH `stdafx.h`；`RELEASE` 宏裁剪 | 构建期门禁 |

> 说明：根目录 248 个 `.cpp` 全部处于同一目录，上表按“职责簇”归并；“是否精读”指本报告是否读过全文或 ≥50% 关键函数（详见 `READING_LOG.md`）。

### 1.3 模块依赖方向与分层边界

- **自底向上依赖（头文件包含）**：`util.h`/`serialization.h` → `position.h`/`square.h`/`level.h` → `model.h` → `game.h` → `main_loop.h`。`Creature` 与 `Level` 互相前向声明但通过 `Position` 双向访问（`position.h:166-183` 持 `Level*`；`level.h:199` 持 `Creature*` 列表）；`Collective` 通过 `TaskCallback` 接口回调任务完成（`task_callback.h`、`collective.h:55`）。
- **边界并不严格**：`Level` 直接调用 `getGame()->getContentFactory()` 取家具数据（`level.cpp:590`）；`PlayerControl` 直接读写 `Collective` 的 `Constructions/TaskMap/Zones`（`player_control.cpp:2606-2650`）；`Creature` 在 `dieWithAttacker` 里直接调 `game->getStatistics()`、`getTribe()->onMemberKilled()` 并触发 `game->addEvent`（`creature.cpp:2033-2090`）。[归纳] 架构是“单个可执行文件内的紧密对象图”，而非按层隔离的领域驱动设计；换来的好处是每条调用链都很短、没有跨模块编排层。
- **数据边界**：模拟代码只通过 `ContentFactory` 访问内容（`getGame()->getContentFactory()`），不直接读文件；mod 目录在 `MainLoop` 层合并进 `ContentFactory`，并随存档/退休模型一起序列化（`content_factory.h:47-118`、`content_factory.cpp:475-492`）。这是全项目最清晰的一条边界。

### 1.4 一次典型运行的数据流 / 控制流

```mermaid
flowchart TD
  A[SDL Event] -->|WindowView 事件回调| B[SyncQueue&lt;UserInput&gt; inputQueue]
  B --> C[Game::updateInput -> PlayerControl::processInput]
  C -->|改任务/建造/附身| D[Collective / TaskMap / ConstructionMap]
  E[MainLoop::playGame 每帧] -->|Intervalometer 3ms * getGameSpeed| F[Game::update step]
  F --> G[Game::tick GlobalTime]
  G --> H[updateSunlightMovement + Collective::update + considerAllianceAttack]
  F --> I[Game::updateModel currentModel]
  I --> J[Model::update: TimeQueue.getNextCreature]
  J -->|补齐整数 tick| K[Model::tick: creatures.tick / levels.tick / collectives.tick / territory / externalEnemies]
  J --> L[Creature::makeMove -> Controller::makeMove]
  L --> M[MonsterAI: Behaviour 评分 -> CreatureAction::perform]
  M -->|移动/攻击/建造/施法| N[Level::placeCreature / setFurniture / Game::addEvent]
  N --> O[EventGenerator -> Collective::onEvent / PlayerControl::onEvent]
  N --> P[renderUpdates[pos]=true]
  E --> Q[WindowView::refreshView -> refreshScreen -> MapGui::render]
  Q --> R[MapGui::updateObjects: needsRenderUpdate 或 >1s -> getViewIndex]
  R --> S[Renderer::drawSprite 追加 deferredSprites]
  S --> T[renderDeferredSprites: glDrawArrays 按纹理 flush -> SwapWindow]
```

## 2. 核心模拟循环与时间调度

### 2.1 发现 1：主循环把“真实帧时间”换算为逻辑步长，并处理暂停动画

`MainLoop::playGame`（`main_loop.cpp:273-354`）是唯一的游戏内循环：`while (1)` 中先看 `exitTime`（`maxTurns` 基准测试用），随后按 `game->isTurnBased()` 分支：

- 实时模式：`gameTimeStep = view->getGameSpeed() / stepTimeMilli.count()`，`count = meter.getCount(view->getTimeMilli())`，`step = min(1.0, double(count) * gameTimeStep)`（`main_loop.cpp:301-312`）。`Intervalometer` 每次累加 `diff * frequency` 并返回跨过几个周期（`clock.cpp:71-81`），因此帧率抖动不会漏时间，也不会把多帧合并成超过 1 的逻辑步。
- 暂停时 `view->isClockStopped()` 为真（`window_view.cpp:936-938` ← `Clock::isPaused`）：仍以 `pausingMeter` 推进 `step`，但把 `localTime` 的小数部分钳在 `pauseAnimationRemainder = 0.99` 以内（`main_loop.cpp:313-319`、`game_time.h:96`），让生物动画停在当前帧而不是冻在任意进度。
- 每帧末尾再处理 `game->getExitInfo()`（`ExitAndQuit` / `GameSaveType`：`KEEPER`、`AUTOSAVE`、`RETIRED_SITE`、`RETIRED_CAMPAIGN`、`WARLORD`）、`exitCondition`、音乐切换（`gameTime > lastMusicUpdate`）、自动存档（默认 `AUTOSAVE2=1500`，`options.cpp:40`）以及 `view->refreshView()`（`main_loop.cpp:323-352`）。四个速度档 0.015/0.025/0.04/0.06 与 3ms 频率配合，最高档每个 3ms 周期约推进 0.06/3 ≈ 0.02 可见时间单位（即每秒约 6.7 个可见时间单位；`[推断]` 具体手感取决于帧率与 `count` 累积）。

### 2.2 发现 2：三层时钟（`GlobalTime` / `LocalTime` / `TimeQueue`）与“整 tick 边界”规则

`GameTime<Tag>` 是带标签的 `int` 模板（`game_time.h:41-80`），`LocalTime` 与 `GlobalTime` 不可混淆；`TimeInterval` 支持 `+ - *` 与 `_visible` 字面量。`Game::update`（`game.cpp:388-409`）先消费输入，再 `considerRealTimeRender()`，然后：

```
while (!lastTick || currentTime >= *lastTick + 1) { if (!lastTick) lastTick = (int)currentTime; else *lastTick += 1; tick(GlobalTime(*lastTick)); }
if (!updateModel(currentModel, localTime[currentId] + timeDiff, endTime)) { localTime[currentId] += timeDiff; increaseTime(timeDiff); }
```

其中 `localTime` 是 `map<LevelId, double>`，以地面层 `uniqueId` 为键（`game.cpp:140`、`game.cpp:369-372`、`game.cpp:397-402`）。`Game::tick` 在整 tick 边界执行所有“慢系统”：`turnEvents` 埋点上报、`updateSunlightMovement()`（仅在太阳状态变化时刷新所有模型并通知玩家控制器的光照可见性）、遍历 `collectives` 中 `isVillainActive(col)` 者调用 `col->update(col->getModel() == getCurrentModel())`（只有主模型或处于玩家影响范围内的站点是“active”）、`considerAllianceAttack()`（`game.cpp:462-485`、`game.cpp:447-448`）。

`Model::update` 把整数 tick 补齐责任放在生物行动之前：`while (totalTime > lastTick.getDouble()) { lastTick += 1_visible; tick(lastTick); }`，因此即使帧很卡、`step` 被限制为 1，同一帧里也会先推进若干个完整的 `Model::tick`，再让该生物行动（`model.cpp:116-141`）。[推断] 这意味着高倍速/掉帧时 `Creature::tick` 与 `Level::tick` 的调用次数不变，只是每帧一次 `Model::update` 里连续执行更多 tick，不会出现“时间跳跃跳过 tick”。

### 2.3 发现 3：`TimeQueue` 的分桶、玩家优先、额外行动与比较排序

`TimeQueue::getNextCreature(double maxTime)`（`time_queue.cpp:195-216`）的算法是：

1. 丢弃空桶直到 `queue.begin()` 非空；
2. 若最早桶时间 > `maxTime` 返回 `nullptr`（本帧没有生物可行动）；
3. 若最早桶不是 `extraTurn`，检查下一个桶：若同时间、非空且其队首是玩家，则**先返回玩家桶队首**（保证同时间玩家先手）；
4. 否则返回当前桶 `q.front()`。

`Queue::push` 用 `orderMap` 给玩家从 0 起、非玩家从 1,000,000,000 起递增编号（`time_queue.cpp:52-64`）；`front()` 永远先取 `players` 再取 `nonPlayers`（`time_queue.cpp:82-88`）。`increaseTime(c, diff)` 擦除旧桶、加时间、清 `extraTurn`、压入新桶（`time_queue.cpp:107-115`）；`makeExtraMove(c)` 首次把 `extraTurn` 置真（`ExtendedTime::getDouble()` 加 0.5，`time_queue.cpp:230-237`、`time_queue.cpp:99-101`），第二次才推进 `1_visible`（`time_queue.cpp:117-128`）。`compareOrder` 用于回合制下队伍/行动的稳定排序：未在本回合行动者按 `lastMoveCounter`，本回合按 `ExtendedTime` 再按桶内 `orderMap`（`time_queue.cpp:153-163`）。

### 2.4 发现 4：`Creature::spendTime` 决定速度与时间推进，`Model::tick` 固定五阶段

`Creature::spendTime(t, speedModifier)`（`creature.cpp:390-430`）是生物消耗时间的唯一入口：先 `getBody().affectPosition(position)`；若被骑乘则直接 `return none`（由坐骑代行）；否则构造 `MovementInfo{Vec2(0,0), localTime, localTime+t, 0, MOVE}`；`FAST && t==1_visible` 时若已有额外行动则 `tBegin += 0.5` 否则 `tEnd -= 0.5` 并 `makeExtraMove`；`FAST` 其余情况 `t -= 1_visible`，`SLOW` 则 `t *= 2`；最后 `increaseTime(this, t)`、`m->increaseMoveCounter()`、清 `hidden`（`creature.cpp:400-425`）。`moveCounter` 被 `Creature::getCurrentMoveId()` 用作可见性缓存键（`creature.h:451-453`），也用于 `MapGui` 的平滑移动（`newTurn = currentMoveCounter != newMoveCounter`，`map_gui.cpp:1564-1578`）。

`Model::tick(LocalTime)`（`model.cpp:143-163`）的顺序是硬编码的：

1. `for (Creature* c : timeQueue->getAllCreatures()) c->tick();`
2. `for (PLevel& l : levels) l->tick();`
3. `for (PCollective& col : collectives) col->tick();`
4. 清空所有 `Level::territory` 表，再按 `collectives` 顺序重填（PLAYER 领地不可被覆盖：`if (!value || value->getVillainType() != VillainType::PLAYER) value = col.get();`）
5. `externalEnemies->update(getGroundLevel(), time)`；最后 `stairNavigation.clear()`。

为什么是这个顺序：生物先 tick 才能让本 tick 的时限效果/饥饿/死亡影响后续 Level 与 Collective；领地重建放在 Collective tick 之后，让本 tick 的 `claimSquare` 生效；`stairNavigation` 每 tick 清空是因为 `Position::updateConnectivity`/建造可能改变楼梯连通（`model.cpp:161-162`、`model.cpp:284-288`）。

### 2.5 发现 5：暂停、退出与“离屏模型”的推进规则

- `Model::tick` 对非当前模型照样执行（`Game::initializeModels` 会先对所有非当前模型调用 `updateModel(model, localTime[id], none)`，`game.cpp:354-375`），但 `Collective::update(currentlyActive)` 与 `VillageControl::update` 对 `!currentlyActive` 有降级处理（例如把领外生物拉回领地、跳过攻击判定，`village_control.cpp:413-419`）。
- `ExternalEnemies` 的波次只在 `startTime` 设定后推进；`FROM_START` 立即开始，`AFTER_WINNING` 在 `game->gameWon()` 后才把 `startTime` 设为当前局部时间（`external_enemies.cpp:30-31`、`external_enemies.cpp:102-107`）。
- `Game::updateModel` 的 20ms 预算（`Clock::getRealMillis() + milliseconds{20}`，`main_loop.cpp:322`、`game.cpp:427-441`）保证：一帧内尽量让一个模型多推进几个生物，但不会因为生物极多而卡死主循环；超时返回 `true` 后仍由下帧继续。玩家死亡时 `!model->update()` 返回 `true`，立刻停止该模型（`game.cpp:436-441`）。

[归纳] 整体时间调度是一个**单线程、确定性、整数时间、按行动时刻分桶**的系统：没有固定频率的“系统 update 列表”，而是把慢系统挂在 `Game::tick`/`Model::tick`/`Level::tick`/`Collective::tick` 四个整 tick 边界上；这也解释了为什么它不依赖线程、可自然存档与（在单线程下）确定性回放。
## 3. 世界生成与环境模拟

### 3.1 发现 1：地表 `topLevel` 是一条显式的“生成器队列”管线，所有子步骤都是 `LevelMaker` 对象

`LevelMaker` 是只有一个 `virtual void make(LevelBuilder*, Rectangle area)` 的抽象类，30 多个具体生成器（`RoomMaker`、`Connector`、`Furnitures`、`Inhabitants`、`Creatures`、`Items`、`River`、`MountainRiver`、`Blob`/`UniformBlob`/`FurnitureBlob`/`Lake`、`Buildings`、`Mountains`、`Roads`、`SetSunlight`、`RandomLocations`、`PlaceCollective`、`Stairs`、`ShopMaker`、`LevelExit`、`Division`、`DestroyRandomly`、`AddWildlife` 等，`level_maker.cpp:274-1956`）。`MakerQueue` 把多个 `LevelMaker` 顺序组合（`level_maker.cpp:1053-1072`），失败通过 `LevelGenException`/`failGen()` 抛出并由上层 `CHECK` 或重试处理（`level_maker.cpp:60-67`）。

`LevelMaker::topLevel(...)`（`level_maker.cpp:2868-2986`）的固定顺序（摘要）：

1. 创建 `MakerQueue queue` 与 `RandomLocations locations`；若在 Keeper 模式，把 `StartingPos`（必要时包一层 `RandomLayoutMaker` 使用 `keeperInfo.layout` 与 `layoutMapping["default"]`）加入 `locations`，`size = keeperInfo.size`，并把 `minMargin` 设为 `20 - 10 = 10`（`level_maker.cpp:2870-2902`）。
2. 对每个 `SettlementInfo`：用 `getSettlementMaker()` 生成村庄/城堡/矿镇等；若 `settlement.closeToPlayer` 则与 `startingPos` 距离 `20..40`，否则 `>= 40`（`level_maker.cpp:2904-2942`）。
3. 放置 `crops`（田地图养成块，强制清空居民/楼梯/商店后铺布局）与湖泊 `Lake`（水类型可被 biome 覆盖，`mapWidth < 100` 时限制湖泊数与大小，`level_maker.cpp:2943-2965`）。
4. `generateResources(...)` 在 `mountainType`（默认 `MOUNTAIN2`）上生成资源斑块（`level_maker.cpp:2966-2971`）。
5. 依次追加：`Empty(WATER)` 全图水底 → `getMountains(biomeInfo.mountains, …)` → `MountainRiver`（山间河）→ 给低地/丘陵加 `CONNECT_CORRIDOR` 属性 → `getForrest(biomeInfo)` → 随机地形家具 `Furnitures(…, 0.003, "randomTerrain")` → `Margin(locationMargin, locations)` → `Roads` → `TransferPos(transferLanding)` → `DestroyRandomly(RUIN_WALL, 0.3)` → `Connector(dig=5, CONNECT_CORRIDOR && !NO_DIG, 标记 CONNECTOR)` → `Items` → `AddMapBorder(2)` → `AddWildlife`（`level_maker.cpp:2972-2985`）。

[归纳] 这种“先生成内容物（村庄/资源），再生成背景（山/河/林），最后用 `Connector`/`Roads` 把彼此连通、加边界与野生生物”的顺序，保证了连通性修正在地形定型之后执行；`Margin` 是最后才把内容区域与不可用边缘隔开的保险。

### 3.2 发现 2：`Mountains` 用 Perlin 噪声 + 分位数切分三分地形，并回填山体高度以支持 Z 层

`Mountains::make`（`level_maker.cpp:1433-1492`）：`genNoiseMap(random, area, noiseInit, varianceM=0.45)` → `raiseLocalMinima()`（按高度优先队列做“注水”式抬升，消除局部极小值，`level_maker.cpp:1362-1384`）→ `sortedValues()` 排序 → 以 `hillRatio + lowlandRatio` 的分位数作为 `cutOffHill`、`lowlandRatio` 分位作为 `cutOffLowland`；`cutOffDarkness = (hillRatio + lowlandRatio + 1.0) * 0.5` 分位决定山内光照衰减终点；再按 `numMountainLevels` 在 `[cutOffHillIndex, last]` 之间线性插值出每一级 `mountainLevelCutoffs`：

- `wys[v] >= cutOffHill`：铺 `mountainFloor` 与 `mountain`（带 `SquareAttrib::MOUNTAIN`），`setSunlight = max(0, 1 - (wys - cutOffHill)/(cutOffDarkness - cutOffHill))`，`setCovered(true)`，并按 `mountainLevelCutoffs` 写 `setMountainLevel(v, i+1)`；
- `>= cutOffLowland`：`HILL`；否则 `LOWLAND`；
- 最后 `removeEdge(isMountain, 20)` 去掉山缘过薄的 `MOUNTAIN2` 深岩（BFS 距离 ≤20 的边界层），再把剩余山体改铺 `mountainDeep`。

这套 `mountainLevel` 被上层生成器 `UpLevelMaker` 直接消费：`if (ground->mountainLevel[v] < thisHeight)` 则设为不可用/露空，`== thisHeight` 铺丘陵，`>` 铺山体与 `mountainDeep`（`level_maker.cpp:3263-3303`）。也就是说地表的“山高”不是装饰，而是**挖穿后上方高层露天地形的每格高度图**——这是 `Level::tick` 中 `above->unavailable[v]` 变可用时给上层补 `ROOF` 家具的原因（`level.cpp:611-636`）。

### 3.3 发现 3：`Connector` 用“带改造代价的 `ShortestPath` + Dijkstra 补连”保证生成关卡连通

`Connector::getValue`（`level_maker.cpp:373-393`）给格子赋通行代价：可走 1；`NO_DIG` 为 ∞；`LAKE`/`RIVER` 为 15；若邻接 8 邻域中只有一个对角可走（`numCorners == 1`）返回 1000（避免锯齿单格连接）；`numTotal - numCorners > 1` 返回 `diggingCost + 5`；否则 `diggingCost`（默认 3，村庄门 1，跨区域 5 或 18）。`connect(p1, p2)` 调用 `ShortestPath(area, entryFun=getValue, lengthFun=p2.dist4, directions4, p1, p2)`，沿路径拆除阻碍家具：若墙在 `ROOM_WALL` 且 `door->prob` 命中则放门，若地面有 `defaultBridge` 则架桥，最后 `CHECK(canNavigate)` 并 `failGen()` 兜底（`level_maker.cpp:395-420`）。`make()` 先随机选 30 对点连接，再循环 `Dijkstra(area, {p1}, 10000, …)` 找未连通的可连接点逐个连上，直到全部连通（`level_maker.cpp:421-448`）。`Roads` 用类似但以 `1 + pow(1 + heightMap, 2)` 为代价、可走/可游泳为条件，沿 `CONNECT_ROAD` 点连路或桥（`level_maker.cpp:1494-1545`）。

### 3.4 发现 4：随机布局 DSL（`random_layouts.txt` → `LayoutGenerator`）与两种建筑布局来源

建筑/村庄布局有三种来源（`getSettlementMaker`，`level_maker.cpp:2812-2864`）：

1. **`RandomLayout`**：`ContentFactory::randomLayouts.at(id)` 得到的 `LayoutGenerator`（`level_maker.cpp:2801-2809` 外面包 `AddAttrib(NO_DIG)`、`RandomLayoutMaker`、`PlaceCollective`、`Inhabitants`）。`LayoutGenerator` 是 19 种组合子的 `gen_variant`（`layout_generator.h:115-150`）：`Set/SetFront/Reset/Remove` 改格子的 token 列表；`Filter(predicate, gen, alt)` 条件生成；`Margins/MarginImpl/SplitH/SplitV/Position` 切分区域；`Place` 在区域内随机摆放若干子生成器（占用位图 + 最多 10 万次尝试，`layout_generator.cpp:202-244`）；`NoiseMap` 生成噪声图后按值排序，用 `lower/upper` 分位区间派发子生成器（`layout_generator.cpp:246-277`）；`Chain` 顺序执行；`Connect` 用 `ShortestPath` 按代价把 `predicate` 匹配的区域连到 `toConnect`（`layout_generator.cpp:355-368`）；`Repeat/Choose/FloodFill/Fail`。DSL 本身用 `Def Name(args) body End` 宏（如 `AnyWall()`、`Connector()`、`Building(WallType, FloorType)`，`data_free/game_config/random_layouts.txt:1-60`）。
2. **`Predefined`**：`ContentFactory::mapLayouts`，由 `readMapLayouts()` 读取 `map_layouts/<id>/*.png`，用 `SDL_IMG_Load` 逐像素把颜色映射为 `LayoutPiece`：白=走廊、黑=墙、绿=室内地板、棕(80,40,0)=室外地板、蓝=水、品红=装饰地板、橙(160,80,0)=桥、红=门、黄=上楼梯、青=下楼梯、灰(128)=忽略，其它颜色报错（`content_factory.cpp:228-262`）。
3. **`Builtin`**：`village2/village/castle2/cottage/temple/tower/mineTownMaker/antNestMaker/vaultMaker/spiderCaveMaker/islandVaultMaker/cemetery/mountainLake/emptyCollective` 等 C++ 手工生成器（`level_maker.cpp:2018-2445`、`2812-2864`）。

### 3.5 发现 5：资源分布、Z 层配置校验、地下层生成与气体/光照环境模拟

- **资源**：`generateResources`（`level_maker.cpp:2473-2506`）对每种 `ResourceCounts::Elem`：在 `mountainType && !NO_RESOURCES` 上用 `FurnitureBlob` 放 `countStartingPos` 个、`maxDist=30` 的斑块；对 `surroundWithResources` 的村庄强制在附近放 1 个（可用 `extraResources` 指定或按顺序循环 `resourceCounts`，并加 `addTerritory(collective)`）；剩余 `countFurther` 以 `mapWidth/2` 为上限散布。
- **Z 层**：`getFullZLevel`（`level_maker.cpp:3061-3083`）以 `Floor + MOUNTAIN2` 为底，叠加 `underground()`（随机洞穴、河流或湖泊、对应水/冰/熔岩生物组，`level_maker.cpp:2989-3036`），再放 `settlement`（若配置）与 `generateResources`；`ContentFactory::readZLevels` 在加载时强制每个 keeper 的 `zLevelGroups` 展开后对 `depth = 0..999` 都能找到层与资源分布（`content_factory.cpp:298-327`），否则拒绝启动——这是把“无限深地牢”的规则做成启动期约束的典型做法。
- **气体**：`TileGas::tick`（`tile_gas.cpp:54-86`）每 tick 对每种气体：`total > 0.01 && Random.chance(total)` 时应用 `TileGasInfo::effect`；若 `total - permanent < 0.1` 直接回落；否则按 `info.spread` 随机顺序向 8 邻域扩散（正交传 `spread`，对角 `spread/2`，转移量 `min(total-permanent, t, (total - v.total)/2)`），最后 `total = max(permanent, permanent + (total-permanent) * decrease)`；跨越 `getFogVisionCutoff() = 0.2` 时触发 `pos.updateVisibility()` 与 `pos.updateConnectivity()`。`tile_gas_types.txt` 定义了 `FOG`（`blocksVision=true`、spread 0.95、decrease 0.0）、`POISON_GAS`、`BLACK_SMOKE` 等并内嵌 Effect 链。
- **光照/太阳**：`Level::getLight(pos)` 合成 `covered ? 1 : lightCapAmount` 与 `lightAmount + sunlight * sunlightInfo.getLightAmount()`（`level.cpp:267-271`）；`addLightSource` 对 `getVisibleTilesNoDarkness(pos)` 中距离 ≤ radius 的格子按 `min(1, 1 - dist/radius) * numLight` 增减（`level.cpp:195-218`）；`SunlightInfo` 状态变化时 `Game::updateSunlightMovement` 遍历所有模型调用 `m->updateSunlightMovement()` 并让 `PlayerControl::onSunlightVisibilityChanged()`（`game.cpp:450-460`），`Level::updateSunlightMovement` 只擦除“受阳光影响”的 `sectors` 缓存（`level.cpp:683-687`）。

## 4. 实体、AI 与任务系统

### 4.1 发现 1：实体是 OOP 对象 + 强类型 ID + 哈希索引，不是 ECS

- 所有“可被引用”的实体继承 `UniqueEntity<T>`，内部 `Id{GenericId key; int hash}`（`unique_entity.h:24-54`）；`EntitySet<T>`/`EntityMap<T,V>` 是用 `Id` 做键的开放寻址哈希容器（`entity_set.h:21-58`）。`Creature` 同时继承 `Renderable`、`UniqueEntity<Creature>`、`OwnedObject<Creature>`、`EventListener<Creature>`（`creature.h:63`）。
- 所有权约定：`OwnerPointer<T>` 内部是 `std::shared_ptr<T>`（可 `giveMeSharedPointer()` 在回调中保活，`owner_pointer.h:9-100`），`WeakPointer<T>` 基于 `OwnedObject` 的弱引用；`P*` 别名（如 `PCreature`、`PTask`）均为 `OwnerPointer`。`Creature::makeMove` 特意在栈上持有 `shared_ptr<Controller>`，防止控制器在生物自杀时被销毁（`creature.cpp:597-604`）。
- 空间索引：`Level` 维护 `creatures: vector<Creature*>` 与 `creatureIds: EntitySet<Creature>`，另用 `CreatureBucketMap bucketMap` 做范围查询（`Level::getAllCreatures(Rectangle)`，`level.cpp:437-439`），以及 `swarmMaps` 给 `SWARMER` 特性做“虫群”计数。`Position::getCreature()` 走 `Square::creature` 指针；`Level::placeCreature/unplaceCreature` 同步更新 bucketMap、光照、`onEnter` 效果、flanking 缓存与 `moveCounter`（`level.cpp:483-528`）。
- 生物的状态容器 `CreatureAttributes` 使用 `HashMap<AttrType,int>` 等稀疏映射（`creature_attributes.h:149-189`），属性名是字符串 `AttrType`（数据 `attributes.txt` 定义，`attr_info.h`），因此 mod 可新增属性并自动进入 `getAttr`/`getBestAttack`/`updateViewObject` 的属性列表。

### 4.2 发现 2：控制器与三层决策（Controller → Behaviour 效用栈 → Task 对象）

`Controller` 只有 `makeMove()` 与 `isPlayer()` 两个纯虚函数以及 `sleeping/onKilled/onItemsGiven/giveWish/setDragTask/getDragTask` 钩子（`controller.h:26-56`）。实现有：`PlayerControl`（玩家附身/经营）、`Monster`（包装 `MonsterAI`）、`DoNothingController`、`WarlordController`、`Spectator`、`Player` 等。

- **怪物/野兽**：`MonsterAIFactory::monster()` 组装 `{AvoidFire(10), EffectsAI(5), Fighter(3), GoldLust(1), MoveRandomly(1)}`（`monster_ai.cpp:1275-1289`）；`wildlifeNonPredator()` = `{Wildlife(6), FighterStandGround(5), MoveRandomly(1)}`（`monster_ai.cpp:1339-1348`）；`summoned(leader)` 加 `Summoned(6)`；`warlord(team, orders)` 用 `WarlordBehaviour(6)`（`monster_ai.cpp:1367-1390`）。评分/剪枝算法见 §2 与精华 3：`value = clamp(getMove().value, 0, 1) * weights[i]`，若 `value > weights[i+1]` 跳过后续行为；物品拾取由每个行为的 `itemValue(item)` 额外计分（`monster_ai.cpp:1224-1262`）。`Fighter`（376-695 行）负责：选最近可见敌人、近战/远程攻击（`archeryRangeDistance = 5`，`task.h:74`）、追击/撤退（`shouldAIChase`/`shouldAIAttack`）、`addCombatIntent` 供对方做“被攻击记忆”，并在 `WarlordBehaviour` 里受 `TeamOrder = STAND_GROUND/FLEE` 约束（`team_order.h`）。
- **仆从**：`MonsterAIFactory::collective(col)` = `{AvoidFire(10), AdoxieSacrifice(9), EffectsAI(6), ByCollective(2), ChooseRandom(Rest/MoveRandomly, {3,1})(1)}`，`pickItems=false`（`monster_ai.cpp:1290-1301`）。`ByCollective::getMove()` 用 `getFirstGoodMove` 固定顺序：先 `equipOwnedItems`（自动穿戴归属于自己的装备）、`getFighterMove`（有队伍时优先战斗/按队令）、`steedOrRider`（上下马）、`followTeamLeader`、`priorityTask`、`goToAlarm`、`normalTask`、`newEquipmentTask`、`newStandardTask`（`monster_ai.cpp:817-1108`）。`newStandardTask` 在 `cantPerformTasks(creature)` 为真时直接 `return NoMove`，否则 `getStandardTask()`：
  - 当前活动为 `IDLE` 或不再合法 → `setMinionActivity(IDLE)` → `setRandomTask()`：遍历 `canChooseRandomly` 的活动，收集“已有任务或 IDLE”及 `generate()` 结果，`Random.choose` 一个并切换活动；
  - 当前活动 `finishTime < localTime` → 重置为 IDLE；
  - 先尝试 `MinionActivities::generateDropTask()`（非 HAULING 活动且背包有该存回的物品时优先）→ `getExisting()` → `generate(activity)`；失败则 `creature->wait()`（`monster_ai.cpp:960-1040`）。
- **敌对村庄**：`VillageControl`（见 §4.4），其成员也走 `MonsterAIFactory::collective` 的同一套 `ByCollective`，只是被 `Collective::setPriorityTask` 注入 `Task::withTeam/duelTask/allianceAttack` 等长任务。

### 4.3 发现 3：`Task` 组合子与 `TaskMap` 多索引是“矮人要塞式工作调度”的核心

- 任务工厂（`task.h:52-135`、`task.cpp`）：`construction(166)`、`destruction(253)`、`pickAndEquipItem(288)`、`equipItem(292)`、`applySquare(468)`（按 `SearchType = LAZY/RANDOM_CLOSE/CONFESSION` 在候选家具中搜索并执行 `APPLY/NONE`）、`archeryRange(558)`、`kill(611)`、`torture(615)`、`disassemble(619)`、`sacrifice`、`disappear(642)`、`chain(704/708/712)`、`explore(748)`、`abuseMinion(789)`、`attackCreatures(827)`、`stealFrom(831)`、`campAndSpawn(916)`、`killFighters(965)`、`consumeItem(992)`、`copulate(1038)`、`consume(1075)`、`eat(1155)`、`goTo(1195)`、`goToTryForever(1199)`、`dance(1232)`、`stayIn(1282)`、`idle(1305)`、`activitySuccess(1329)`、`alwaysDone(1378)`、`doneWhen(1382)`、`follow(1418)`、`transferTo(1458)`、`goToAndWait(1520)`、`wait(1552)`、`whipping(1589)`、`dropItems*(1614-1708)`、`pickUpItem(1803)`、`spider(1853)`、`withTeam(1899)`、`allianceAttack(1939)`、`duelTask(2028)`。每个任务返回 `MoveInfo{ double value; function<void(Creature*)> action; }`，`value` 默认 1，特殊任务可能给出更低分以便等待。
- 关键组合语义：`Chain` 顺序执行并在某步 `isDone()` 后推进；`AlwaysDone` 永远不标记完成（用于持续跟随）；`DoneWhen(task, predicate)` 用 `TaskPredicate`（`outsidePositions`/`always`）判定完成；`WithTeam(col, teamId, task)` 让队员受队伍状态约束；`AllianceTask` 在盟军全部进入 `targetArea`（敌方领地扩展 10 格）前原地 `wait()`，之后才委派主任务（`task.cpp:1906-1953`）；`DuelTask` 用 `DuelState` 同步双方是否接受决斗；`CampAndSpawnTask` 在目标领地外沿选营地，等 `attackCountdown`（30–60）后 `CreatureList::generate` 召唤 `attackTeam` 去打 `target->getLeaders()`，可重复 `numAttacks` 次（`task.cpp:840-963`）。`AttackCreatures::getNextCreature` 里可见性判断被“Temporarily disabled”（`task.cpp:807`、`task.cpp:930`），攻击者会朝任何已知目标位置寻路。
- `TaskMap`（`task_map.h:60-79`、`task_map.cpp`）：`addTask` 同时写 `positionMap`、`taskById`、`taskByActivity`、`activityByTask`、`tasks`；`addTaskFor` 额外绑定 `taskByCreature/creatureByTask`；`removeTask` 必须清理全部索引并用 `CHECK(taskByCreature.getSize() == creatureByTask.getSize())` 防漏；`tick()` 移除 `isDone()` 任务，对 `!canPerformByAnyone()` 的任务在 `taskByActivity` 与 `cantPerformByAnyone` 之间迁移（例如资源不足/条件消失），恢复后再迁回（`task_map.cpp:39-62`）。`getClosestTask`（`task_map.cpp:64-123`）在 `priorityOnly` 时只扫 `priorityTaskByActivity[activity]`，否则扫 `taskByActivity[activity]`；候选必须 `canPerform(creature, movementType)`、未完成、非延迟、`pos->canNavigateToOrNeighbor(...)`，且若已有 owner，必须 `task->canTransfer() && 新距离 < 旧距离 && 新距离 <= 6` 才能抢。

### 4.4 发现 4：敌对村庄的“触发器概率 → 组队 → 跨模型突袭 → 伏击/赎金/决斗”完整链路

`VillageBehaviour`（`village_behaviour.h:18-44`）持 `minPopulation/minTeamSize/triggers/attackBehaviour/ransom/ambushChance/duelChance`。`getTriggerValue(trigger, self)`（`village_behaviour.cpp:169-241`）先用 `game->passesMaxAggressorCutOff(self->collective->getModel())` 与“MAIN 反派需先击败 3 个 LESSER”做节奏闸门（`SelfVictims/StolenItems` 可越过），然后按触发器返回概率上界 × 分段响应：`powerClosenessFun`（比值 <0.4 为 0，0.4–1 立方上升，1–2 三次下降，>2 为 0.5/(a-1)；`village_behaviour.cpp:73-86`）、`victimsFun`（1/2/≤3/≤5/>5 → 0/0.1/0.3/0.7/1.0）、`populationFun`（超出 `minPopulation` 比例分档）、`goldFun`、`finishOff`（`maxEnemyPower` 与当前 power 比值）、`roomTrigger = probPerSquare × 已建数量`、`MiningInProximity = entryMaxProb(1/20) × entries`、`Proximity` 仅当两模型 `dist8 == 1`、`Timer` 比较全局时间、`NumConquered` 按已征服的 LESSER/MAIN 数。`getAttackProbability` 取所有触发器最大值（`village_behaviour.cpp:243-256`）。

`VillageControl::update`（`village_control.cpp:413-462`）每 tick 做：非 active 时把领外成员拉回领地；`considerAcceptingPrisoners()`（领地内被 STUN 的敌人转为囚犯，否则中止）；`considerCancellingAttack()`；`acceptImmigration()`；`healAllCreatures()`；给所有人形战士挂 `BRIDGE_BUILDING_SKILL` 永久 Buff；清理已无任务的队伍（注意此处 `return` 在循环体内，只处理第一个队伍，见 §12）；对 `DEMON_DEN` 的特殊脱困；最后以 `Random.chance(updateFreq=0.1)` 抽帧，`prob = behaviour->getAttackProbability(this) / updateFreq`，命中后 `Random.chance(prob)`，再判 `duel = 有 LEADER && 敌方只有 1 个 LEADER && Random.chance(duelChance)`，`getAttackers()` 返回 `minTeamSize` 到 `min(空闲战士数, 总人数 - minPopulation)` 的随机子集。`launchAttack(attackers, duel)`（`village_control.cpp:185-217`）：对骑手强制上马 → `game->transferCreature(c, enemy->getModel())` 传送 → 若 `ransom` 且敌方金币达标则计算 `max(ransom.second, Random.getDouble(ransom.first*0.6, ransom.first) * hisGold)` → 建 `TeamId`、`activate`、`freeTeamMembers` → 每人 `Task::withTeam(col, team, behaviour->getAttackTask(this))`（必要时包 `Task::duelTask`）并 `setPriorityTask` → 向敌方 `control->addAttack(CollectiveAttack{attackTasks, collective, attackers, ransom})`。`considerVillainAmbush(travellers)`（`village_control.cpp:219-283`）以 `ambushChance` 在旅行者周围 `maxDist=3` 的 BFS 环上选“在旅行者视野内且可站”的格子，要求格子数 ≥ 攻击者数，把攻击者直接 `moveCreature`/`transferCreature` 到环上并给一个旅行者 `addCombatIntent(CHASE)`。`launchAllianceAttack` 用 `Task::allianceAttack(allies, enemy, getKillLeaderTask(enemy))` 给全员派任务（`village_control.cpp:285-308`）。

### 4.5 发现 5：寻路、空间查询与视野——代价感知 A* + 惰性扇区 + 四象限 FOV

- **寻路**：`LevelShortestPath::makeShortestPath`（`shortest_path.cpp:259-302`）在 `Level` 上按 `MovementType` 取 `sectors` 与“去掉架桥/拆墙能力”的 `movementSectors`，构造 `entryFun`：`from` 格 1.0；不在扇区 ∞；否则 `Position::getNavigationCost`：扇区内有生物 5.0、无生物 1.0；可拆墙 `1 + strength/10`；可架桥且地面非己方 10；其余 ∞（`position.cpp:1158-1170`）。`directionsFun` 在 8 方向外，若当前格有 `PORTAL` 用途家具且配对传送门在同层，则追加“跳到传送门”的额外方向（`shortest_path.cpp:276-282`）。前向 `lengthFun = 2 * min(dist8 + 0.01*distD, dist1 + dist2)`（到最近传送门距离），`mult != 0` 时先精确搜到 `revShortestLimit = 15`，再以 `mult * dist` 为初值反向搜到 `from`，搜索区域裁剪为起终点外扩 `margin = 15` 的矩形（`shortest_path.cpp:283-300`、`shortest_path.cpp:159-187`）。A* 用 `priority_queue<QueueElem>`（按 `value` 小顶、同值按坐标字典序保证确定性），`DistanceTable` 用版本计数器实现 O(1) 清空（`shortest_path.cpp:34-57`、`shortest_path.cpp:110-157`）。`Dijkstra`（多源，带 `maxDist`）用于 `Connector`、`RandomLocations` 等生成与“附近可达点”查询（`shortest_path.cpp:350-399`），`BfSearch` 用于布尔可达集。
- **空间索引**：`CreatureBucketMap`（`bucket_map.h`）按格子分桶支持矩形范围取生物；`Territory` 维护 `PositionSet` 与 `extendedCache`（半径区间 → 扩展点集，`territory.h:11-37`）；`PositionMatching` 给工作点/物品找匹配位置；`KnownTiles` 维持 `known` 与 `border`（战争迷雾边缘）两个集合（`known_tiles.h:26-38`）。
- **视野**：`FieldOfView` 按 `VisionId`（NORMAL/ELF/ARCHER）各存一张 `blocking: Table<bool>` 与每格的 `Visibility`（61×61 bitset + `visibleTiles: vector<SVec2>`，`field_of_view.h:34-60`）。`Visibility` 构造对 4 个象限各调用一次递归 `calculate()`（DDA 式扫描，处理阻挡后递归下一行，`field_of_view.cpp:88-124`），`canSee(from,to)` 先判 `(from-to).lengthD() > 30` 再查位图，按需懒创建（`field_of_view.cpp:58-66`）。`squareChanged(pos)` 更新 `blocking[pos]`，并让周围 `sightRange` 内能看到该格的 `Visibility` 缓存失效重建（`field_of_view.cpp:67-76`）。`Level::canSee` = `isWithinVision`（距离 ≤ `Level::sightRange=100` 且 `vision.canSeeAt(getLight(to), dist)`，其中 `light>=0.8 || dist<=5 || nightVision`，`vision.cpp:12-27`）且 `FOV.canSee`。
- **扇区与连通性**：见精华 5 与 §3。`Position::updateConnectivity()` 在每次可通行性变化（建/拆墙、门、桥、气体跨阈值、传送门）后被调用，遍历 `level->sectors` 中所有已有 `MovementType`，`canNavigateCalc(elem.first)` 真则 `add(coord)` 否则 `remove(coord)`；`WALK` 扇区成员资格变化时广播 `EventInfo::MovementChanged`，`Collective::onEvent` 借此调用 `positionMatching->updateMovement(info.pos)` 刷新“可达工作点”缓存（`position.cpp:1062-1077`、`collective.cpp:838-840`）。

### 4.6 发现 6：AI 从感知到完成任务的完整决策链（以“矿工在领地内挖墙”为例）

1. `Model::update` 从 `TimeQueue` 取出该矿工 → `Creature::makeMove` 调栈顶 `Controller`（`Monster`）→ `MonsterAI::makeMove`。
2. 行为评分：`ByCollective::getMove()` 先 `equipOwnedItems`（把归属自己的镐穿上）→ 无骑乘、非战斗、无队伍 → `priorityTask` 检查该生物是否有 priority 任务（通常无）→ 遍历 `ENUM_ALL(MinionActivity)` 找 `isAvailable` 且 `getClosestTask` 命中者（如 `DIGGING`）→ `takeTask` → `task->getMove(creature)`。
3. 任务生成：`MinionActivities::generate(col, c, DIGGING)` 在 `CollectiveConfig::getActivityInfo` 的 `FURNITURE` 分支里找家具位置，生成 `Task::applySquare(col, squares, searchType, APPLY)` 或施工/挖掘专用任务（`minion_activity.cpp:261-300`）；若 `TaskMap` 中已有同活动任务则由 `getClosestTask` 直接复用。
4. 每回合的执行：`Task::getMove` 内部可能需要 `moveTowards(target)`（触发 `LevelShortestPath` 寻路）或对相邻墙调用 `destroy(direction, DestroyAction)`；`CreatureAction::perform` 执行，`spendTime` 推进时间，`Level::destroy` 移除家具并触发 `FurnitureRemoved`/`Position::updateConnectivity`/`renderUpdates`，`Collective::onEvent` 回收建造计划并按条件完成/取消任务（`task.cpp`、`collective.cpp:763-860`、`position.cpp:1062`）。

## 5. 宏观系统

### 5.1 发现 1：世界地图是 `100×65` 的站点表，地形由随机布局 DSL 的 token 生成

`Campaign`（`campaign.h:22-106`）的 `sites: Table<SiteInfo>` 大小来自 `campaign_info.txt`：`size = {100 65}`、`mapZoom = 2`、`minimapZoom = 2`、`maxMainVillains = 12`、`maxLesserVillains = 12`、`maxMinorVillains = 16`、`maxAllies = 8`、`initialRadius = 14`。`CampaignBuilder::getTerrain()`（`campaign_builder.cpp:68-91`）用 `ContentFactory::randomLayouts.at(worldMapId)`（来自 `world_maps.txt` 的 `WORLD_MAPS "world_map"` / `WORLD_MAPS1 "world_map_test"`）在 `LayoutCanvas` 上最多重试 20 次生成 token 表，再逐格解释：`blocked` → 不可通行；等于某个 `tilePaths.definitions` 的 `viewId` → 记录 `viewId`；等于某 `BiomeId` → 记录 `biome`。`setPlayerPos` 清空旧格的 `dweller` 并写入 `KeeperInfo{playerViewId, tribe}`，并 `updateInhabitants()` 生成该格“居民预览”（`campaign_builder.cpp:65-72`）。

### 5.2 发现 2：反派/盟友/退休站点按“类型 × 距离带”放置，形成难度梯度

`CampaignBuilder::placeVillains`（`campaign_builder.cpp:201-249`）与 `placeVillains(… villains, count, Range playerDist)`（`:144-190`）：先构造 `blocked` 表（地形 `blocked` + 玩家周围 5 格半径不可放），把 `allMainVillains` 分为 `alwaysPresent`（终局反派）与普通；若有 `RetiredGames`，把最多 `min(getNumActive(), min(numMain, maxRetired=10))` 个退休玩家地牢作为 `RetiredInfo` 追加进 `endGameVillains`。放置顺序与距离带：

- MAIN：从 `Range(0, 1000)` 随机（打乱后取 `counts.numMain - numAlwaysPresent`）；
- LESSER：前 3 个放在 `Range(1, initialRadius=14)`，其余放在 `Range(16, 1000)`；
- MINOR / ALLY：`Range(0, 1000)`；
- `endGameVillains`：距离 `Range((width - mapMargin)/2 - 5, 1000)`，即世界地图中线以后（`mapMargin=10`）。

每个站点放置时以 `Rectangle::centered(v, 5)` 标记占用，且要求该格有 `biome` 并与反派 `enemyInfo.getBiome()` 匹配（若指定）。`prepareCampaign`（`campaign_builder.cpp:292-412`）是一个大循环：生成地形 → 随机选 `isGoodStartPos` 的玩家起点（避开 `initialRadius+1` 边距）→ `placeVillains`（失败超过 300 次 `USER_FATAL`）→ 进入 `view->prepareCampaign(...)` 菜单交互，用户可 `REROLL_MAP`、`UPDATE_MAP`、`SET_POSITION`、`CHANGE_WORLD_MAP`、`UPDATE_OPTION`（改主/次/小反派与盟友数量、经验倍率、无尽敌人、侵略等级）、`CONFIRM`/`CANCEL`；每次重掷都重新 `getTerrain` 与 `refreshInfluencePos`。

### 5.3 发现 3：宏观与微观的耦合点是 `Model` 与 `campaign` 的“影响范围/侵略上限/战役难度”

- 模型间**距离**：`Game::getModelDistance(c1, c2) = c1->getModel()->position.dist8(c2->getModel()->position)`（`game.cpp:550-552`）；`Campaign::getBaseLevelIncrease(Vec2)` 与 `passesMaxAggressorCutOff(Vec2)` 基于 `belowMaxAgressorCutOff` 表，`refreshMaxAggressorCutOff()` 在确认战役时刷新（`campaign.h:82-96`、`campaign_builder.cpp:400`）。
- **站点活跃度**：`Game::isVillainActive(col)` = 该模型是主模型，或 `campaign->isInInfluence(m->position)`（`game.cpp:443-448`）；`campaign->refreshInfluencePos()` 维护 `influencePos: set<Vec2>`。只有活跃反派在 `Game::tick` 里执行 `Collective::update`；非活跃模型的村庄靠 `VillageControl::update(false)` 的降级逻辑维持。
- **突袭与同盟**：`Game::considerAllianceAttack()`（`game.cpp:901-923`）每 tick `Random.roll(1000)`，当 MAIN 反派 ≥2、且其中至少 `size-1` 个的触发器 `value > 0` 时，所有候选互相 `launchAllianceAttack(其他候选)` 并给玩家 `addAllianceAttack(candidates)` 播报；`allianceAttackPossible` 初始在 RELEASE 下 `Random.roll(3)` 才为真（`game.cpp:146-150`），每局最多一次。
- **全局太阳**：`Game` 持 `SunlightInfo` 与 `sunlightTimeOffset`（若 Keeper 有 `SUNLIGHT_VULNERABLE` 则偏移 `1501_visible` 让开局在夜晚，`game.cpp:166-170`），每个模型有 `defaultMusic` 与 `biomeId`，在 `Game::tick` 统一更新；`Game::getCurrentMusic` 根据昼夜/战斗切换（`game.cpp:570-576`、`main_loop.cpp:333-336`）。
- **无尽敌人**：`ExternalEnemies` 构造时预生成 500 波 `EnemyEvent{enemy, attackTime, viewId}`：`attackTime = 1800 + max(0, i * 1200 + random(-450, 451))`，对每个波次随机选一个 `maxOccurences > 0` 且 `attackRange.contains(attackTime)` 的敌人；`combatExperience = max(0, attackTime/1000 - 10)` 随波次提升（`external_enemies.cpp:25-52`）。`update` 在 `startTime` 后把 `localTime` 归一化，`popNextWave` 到达时刻即按 `behaviour`（`KillLeader/KillMembers/StealResource/CampAndSpawn/HalloweenKids`）生成生物在 `StairKey::transferLanding()` 落地、以 `MonsterAIFactory::singleTask(task)`（非 `HalloweenKids` 时）驱动并 `addAttack(CollectiveAttack)`（`external_enemies.cpp:102-129`、`external_enemies.cpp:54-86`）。

### 5.4 发现 4：村庄是“有经济、有领地、有领袖、有士气”的完整阵营

`Collective` 统一承载玩家与 AI（见 §1.2 与精华 12）：AI 村庄同样有 `workshops`、`immigration`、`technology`、`constructions`、`zones`、`minionEquipment`、`teams`、`dungeonLevel`、`config`。AI 不造东西？不：`Collective::tick` 的 `updateConstructions`（`collective.cpp:1328-1343`）和 `updateGuardTasks`（`:565-587`）对 AI 也生效，AI 的建造计划来自 `level_maker.cpp` 的 `CollectiveBuilder`（如堡垒/村庄布局会在建图时直接放好家具与 `ImmigrantInfo`）。AI 村庄的“经济”体现在 `Workshops::Type::updateState` 自动为队列中可支付的物品扣资源（`workshops.cpp:53-60`）、`Immigration::update` 根据吸引力/领地/家具/定居者产生候选（`immigration.cpp:652-685`）、`VillageControl::acceptImmigration` 自动接受（`village_control.cpp:361-365`）。士气与叛逃：`Collective::onEvent` 中 `CreatureKilled` → `decreaseMoraleForKill(killer, victim)` / `addMoraleForKill`（`collective.cpp:763-860`、`collective.cpp:860-905`）；`considerRebellion` 每 tick 以 `getRebellionProbability()/1000` 概率让玩家囚犯挣脱、改为 `Monster` 控制器朝 `transferLanding` 逃跑并 `disappear`（`collective.cpp:540-556`）。`Collective::getDangerLevel()` = 所有 `FIGHTER` 的 `getDifficultyPoints()` 之和 + 150 × 已建 `IMPALED_HEAD` 数，带缓存并在 `tick` 中清零（`collective.cpp:1374-1385`、`collective.cpp:621`）。

### 5.5 发现 5：政治/外交是极简的“阵营类型 + 触发器 + 同盟攻击”，没有持续外交状态机

`Tribe` 只有 `isEnemy`、`addEnemy`、`getFriendlyTribes`、`onMemberKilled`、`onItemsStolen`（`tribe.h:88-105`），`TribeSet` 是 `bitset<32>`；`TribeId` 是一组预定义常量（monster/pest/wildlife/human/elf/…/retiredKeeper 共 17 种，`tribe.h:26-43`）。`VillainType` 决定大地图身份（MAIN/LESSER/MINOR/ALLY/PLAYER/NONE/RETIRED），`EnemyAggressionLevel`（NONE/MODERATE/EXTREME）只是对 `VillageBehaviour::triggers` 做增删（`village_control.cpp:170-184`）；`ConquerCondition` 决定“怎样算征服一个阵营”（`KILL_LEADER`/`KILL_FIGHTERS_AND_LEADER`/`DESTROY_BUILDINGS`/`NEVER`，`conquer_condition.h`）。玩家与 AI 的“外交”通过 `PlayerControl::onEvent` 的 `ConqueredEnemy`/`Alarm`/`CreatureStunned` 等事件与 `CollectiveWarnings` 呈现，没有强制的停战/结盟协议——唯一的“同盟”是 `ALLY` 类型反派与 `allianceAttack`。
## 6. 关键数据模型与数据结构

### 6.1 发现 1：`Table<T>` 是“带任意原点的列主序一维数组”，是全项目最底层的空间容器

```cpp
// util.h:896-1022（节选）
template <class T>
class Table {
  Table(const Rectangle& rect) : bounds(rect), mem(new T[rect.w * rect.h]) { ... }
  T& operator[](const Vec2& vAbs) {
    CHECK(vAbs.inRectangle(bounds)) << "Table index out of bounds " << bounds << " " << vAbs;
    return mem[(vAbs.x - bounds.px) * bounds.h + vAbs.y - bounds.py];   // x 为主序（列主序）
  }
  RowAccess operator[](int ind) {   // t[x][y]
    return RowAccess(mem.get() + (ind - bounds.px) * bounds.h, bounds.py, bounds.h);
  }
  ...
  Rectangle bounds;
  unique_ptr<T[]> mem;
};
```

- **布局**：`bounds` 记录原点 `(px, py)` 与 `w/h`；`mem` 是一段连续的 `unique_ptr<T[]>`，索引 `(x - px) * h + (y - py)`，即**先 x 后 y 的列主序**，同一列的格子连续。`Table<T>` 拷贝是深拷贝（`util.h:901-906`）；序列化 `save/load` 按 `bounds` 顺序逐格写读（`util.h:985-1005`），因此 `Table` 可以带负坐标原点（例如 `upLevel` 的 `depth` 为负、`Rectangle::centered` 扩展）而不必平移。
- **选型原因**：网格访问占绝对多数（`SquareArray.modified`、`Level::territory`、`renderUpdates`、光照、FOV blocking、sectors 表、`PositionMap` 内部表），连续数组比 `vector<vector>` 少一层指针、序列化简单、`memcpy` 友好；列主序对“按列扫描”的生成算法（`for x: for y`）更友好。代价是越界只靠 `CHECK`（发布版也保留，见 `debug.h` 的 `CHECK` 宏）。
- **派生结构**：`DirtyTable<T>{ Table<T> val; Table<int> dirty; T dirtyVal; int counter; }` 用版本号让 `clear()` 为 O(1)（`util.h:1023-1055`）；`PositionMap<T>` 是 `map<LevelId, Table<heap_optional<T>>>` + 少量 `outliers` 的按层稀疏表（`position_map.h:9-33`）；`EnumMap<T,U>` 是固定长度 `vector<U>`（按 `EnumInfo<T>::size` 下标，`util.h:441-500`），`EnumSet` 是位集；`HashMap` 是 `std::unordered_map` 配自定义 `CustomHash`（`hashing.h:105`）；`IndexedVector<T,Id>` 用于 `priorityTaskByActivity` 的 O(1) 增删。
- **家具存储**：`FurnitureArray` 用 `EnumMap<FurnitureLayer, ReadWriteArray<Furniture, FurnitureParams>>`（每层一个稀疏数组，内部是 `Table<optional<T>>` + `dirty` 风格，供 `ReadWriteArray<Furniture, FurnitureParams>` 模板复用），施工中的计划另存 `EnumMap<FurnitureLayer, HashMap<Vec2, Construction{type, time}>>`（`furniture_array.h:12-37`）。

### 6.2 发现 2：核心结构字段表（摘要；完整表见 `APPENDIX.md` §A）

**`TimeQueue`**（`time_queue.h:35-85`）：`vector<PCreature> creatures`（所有权）/ `map<ExtendedTime, Queue> queue` / `EntityMap<Creature, ExtendedTime> timeMap`；`Queue { deque<Creature*> players, nonPlayers; EntityMap<Creature,int> orderMap; }`。

**`Model`**（`model.h:131-160`）：`vector<PLevel> levels` / `vector<Level*> mainLevels, upLevels` / `PLevel cemetery` / `vector<PCollective> collectives` / `Game* game` / `LocalTime lastTick` / `HeapAllocated<TimeQueue> timeQueue` / `vector<PCreature> deadCreatures` / `double currentTime` / `HashMap<MovementType, HashMap<StairKey,int>> stairNavigation` / `OwnerPointer<EventGenerator> eventGenerator` / `heap_optional<ExternalEnemies> externalEnemies` / `HeapAllocated<Portals> portals` / `Vec2 position` / `BiomeId biomeId`。

**`Level`**（`level.h:160-234`）：`HeapAllocated<SquareArray> squares` / `HeapAllocated<FurnitureArray> furniture` / `Table<bool> memoryUpdates` / `Table<bool> renderUpdates(init=true)` / `Table<bool> unavailable` / `unordered_map<StairKey, vector<Position>> landingSquares` / `set<Vec2> tickingSquares` / `HashMap<pair<Vec2,FurnitureLayer>, double> tickingFurniture` / `HashSet<...> burningFurniture` / `vector<Creature*> creatures` / `EntitySet<Creature> creatureIds` / `Model* model` / `mutable EnumMap<VisionId, FieldOfView> fieldOfView` / `Table<double> sunlight, lightAmount, lightCapAmount` / `Table<bool> covered` / `HeapAllocated<CreatureBucketMap> bucketMap` / `mutable HashMap<MovementType, Sectors> sectors` / `Table<Collective*> territory` / `Level *below, *above` / `Table<int> mountainLevel`。

**`Creature`**（`creature.h:360-480`）：`HeapAllocated<CreatureAttributes> attributes` / `Position position` / `HeapAllocated<Equipment> equipment` / `heap_optional<LevelShortestPath> shortestPath` / `TribeId tribe` / `vector<PController> controllerStack` / `EnumSet<CreatureStatus> statuses` / `HeapAllocated<Vision> vision` / `HeapAllocated<SpellMap> spellMap` / `vector<pair<BuffId, GlobalTime>> buffs` + 两个计数哈希 / `double combatExperience, teamExperience` / `vector<CompanionGroup> companions` / `vector<KillInfo> kills` / `optional<CombatIntentInfo> lastCombatIntent` / `optional<DuelInfo> duelInfo` / `optional<PhylacteryInfo> phylactery` / `PCreature steed`。

**`Collective`**（`collective.h:227-350`）：`vector<Creature*> creatures` / `EnumMap<MinionTrait, vector<Creature*>> byTrait` / `EntityMap<Creature, CurrentActivity> currentActivity` / `HeapAllocated<TaskMap> taskMap` / `HeapAllocated<MinionEquipment> minionEquipment` / `HeapAllocated<ConstructionMap> constructions` / `HeapAllocated<Technology> technology` / `unique_ptr<Workshops> workshops` / `HeapAllocated<Zones> zones` / `PImmigration immigration` / `HeapAllocated<Territory> territory` / `HeapAllocated<KnownTiles> knownTiles` / `PCollectiveControl control` / `HeapAllocated<CollectiveConfig> config` / `EntitySet<Creature> kills, banished` / `HashMap<Position, LocalTime> delayedPos` / `VillainType villainType` / `optional<EnemyId> enemyId`。

**`TaskMap`**（`task_map.h:60-79`）：`EntityMap<Creature, Task*> taskByCreature` ↔ `EntityMap<Task, Creature*> creatureByTask`；`EntityMap<Task, Position> positionMap` ↔ `HashMap<Position, vector<Task*>> reversePositions`；`vector<PTask> tasks`；`EntityMap<Task, Task*> taskById`；`HashMap<Position, Task*> marked`；`HashMap<Position, HighlightType> highlight`；`EntityMap<Task, CostInfo> completionCost`；`EntityMap<Task, LocalTime> delayedTasks`；`EntitySet<Task> priorityTasks`；`EnumMap<MinionActivity, vector<Task*>> taskByActivity`；`EnumMap<MinionActivity, IndexedVector<Task*, UniqueEntity<Task>::Id>> priorityTaskByActivity`；`EnumMap<MinionActivity, vector<Task*>> cantPerformByAnyone`；`EntityMap<Task, MinionActivity> activityByTask`。

**`Campaign`**（`campaign.h:96-105`）：`Table<SiteInfo> sites` / `Vec2 playerPos, originalPlayerPos` / `string worldName` / `Table<bool> defeated` / `set<Vec2> influencePos` / `CampaignType type` / `int mapZoom, minimapZoom` / `Table<bool> belowMaxAgressorCutOff` / `int expIncrease=3`。

### 6.3 发现 3：强类型 ID、`OwnerPointer` 与“全对象图可序列化”的内存/所有权约定

- `UniqueEntity<T>::Id{GenericId key; int hash}`（`unique_entity.h:24-54`），`GenericId = long long`；`EntityMap/EntitySet` 以 `Id.getHash()` 为桶。`offsetForSerialization(offset)` 为退休模型里的生物/物品 ID 统一加随机偏移，避免与目标存档已有 ID 冲突（`unique_entity.h:44-46`、`game.cpp:319-321`）。
- 所有权：`OwnerPointer<T>`（`P*`）内部 `shared_ptr<T>`（`owner_pointer.h:9-100`）；`OwnedObject<T>` 提供 `getThis()` 弱引用；`HeapAllocated<T>` 是 `unique_ptr<T>` 的包装，用于必须序列化的值成员（如 `attributes`、`equipment`、`vision`）；`heap_optional<T>` 是可序列化的 `optional`。
- 序列化：每个类手写 `template<class Archive> void serialize(Archive&, unsigned)` 并用 `SERIALIZE_ALL(...)`/`SERIALIZE_DEF(...)`/`SERIALIZE_TMPL(...)` 显式实例化（`serialization.h:94-118`）；`OwnerPointer` 与 `unique_ptr` 都通过 cereal 的 `shared_ptr` 支持保存对象图（注意循环引用由 `WeakPointer` 打破，例如 `Collective::control` 持 `PlayerControl*` 不拥有、`Model::game` 裸指针）。`CHECK(!serializationLocked)` 在 `Model/Level/Collective::serialize` 开头，`discardForRetirement` 之后禁止再保存（`model.cpp:67`、`level.cpp:54-55`、`collective.cpp:61-62`）。
- `CEREAL_CLASS_VERSION` 出现在 `Level(1)`、`Creature(2)`、`ContentFactory(1)`、`Campaign(1)`、`BuffInfo(2)`、`CreatureAttributes(2)`、`LayoutGenerators::Place(1)`、`Effects::Summon(1)` 等（`level.h:234`、`creature.h:482`、`content_factory.h:118`、`campaign.h:106`、`buff_info.h:60`、`creature_attributes.h:184`）；版本分支写在 `serialize` 内（如 `Game::serialize` 的 `version == 1` 读 `enemyAggressionLevel`，否则默认 `NONE`，`game.cpp:56-60`；`Level::serialize` 的 `version == 0` 迁移旧 `tickingFurniture` 集合，`level.cpp:61-64`）。

### 6.4 发现 4：`RICH_ENUM` 与 `gen_variant.h` 两套代码生成宏是“枚举/变体”的基础设施

- `RICH_ENUM(Name, A, B, …)` 生成 `enum class Name : int` 与特化 `EnumInfo<Name>`：`size`、`getString`、`fromString/fromStringSafe/fromStringWithException`，并提供 `ENUM_ALL(Name)` 遍历（`util.h:356-389`）。所有 `MinionActivity`/`LastingEffect`/`VillainType`/`ZoneId`/`FurnitureLayer` 等都用它，因此数据文件里可直接写枚举名的字符串。
- `gen_variant.h`/`gen_variant_serialize.h`/`gen_variant_serialize_pretty.h`：通过 `VARIANT_TYPES_LIST`（`X(Type, index)` 列表）生成 `variant` 式的 `AttackTrigger`、`GameEvent`、`EffectType`、`LayoutGenerator`、`AttackBehaviour`、`VillainGroup` 等，并生成 `visit<Ret>(lambda…)` 与 `contains<T>()` 以及文本/二进制序列化。新增一个事件或效果只需在列表加一行并实现其结构体——这是项目“低仪式感扩展”的关键。

## 7. 架构范式与解耦机制

### 7.1 发现 1：范式配比——OOP 对象图（约 70%）+ 数据驱动表（约 20%）+ 变体/回调（约 10%），ECS 缺席

- **OOP**：`Creature/Level/Model/Collective/Game/Task/Controller` 都是带虚函数或 RTTI 风格的类；继承层次很浅（`Controller`、`Behaviour`、`Task`、`LevelMaker`、`CollectiveControl`、`PlayerControl : CreatureView, CollectiveControl, EventListener`），主要靠组合与工厂。
- **数据驱动**：内容层全部在 `ContentFactory` 的约 40 个表里（`content_factory.h:47-118`），运行时代码通过 `getGame()->getContentFactory()` 访问；`Effect`/`CreaturePredicate`/`LayoutGenerator`/`AttackTrigger`/`BuffInfo` 把规则写进数据；`tiles.txt`/`glyphs.txt`/`ui/*.txt`/`translations` 把表现与本地化也数据化。
- **变体/回调**：`std::function` 在 `CreatorAction`、`Task` 回调、`ScriptedUIData::Callback`、`Breed` 等随处可见；`variant` 用于事件/效果/触发器/布局。
- **无 ECS**：没有组件类型注册表、没有 archetype、没有系统调度表；`Creature` 的“组件”是 `attributes/equipment/vision/spellMap/companion` 等强类型成员。

### 7.2 发现 2：避免“系统爆炸”的四种手段

1. **把慢系统集中到固定 tick 边界**：全局 `Game::tick`、模型 `Model::tick`、层 `Level::tick`、阵营 `Collective::tick` 各有固定职责；新增“每 tick 要做的事”优先往 `Level::tick`（tickingSquares/tickingFurniture）或 `Collective::tick`（按 `Random.roll(N)` 抽样）挂，而不是新建 System（`level.cpp:571-609`、`collective.cpp:616-660`）。
2. **内容与逻辑分离**：新增生物/物品/法术/家具/触发器/Buff/布局都是改 `.txt`（或加 Effect 变体），不改引擎；`ContentFactory::readData` 的加载顺序与校验集中在一处（`content_factory.cpp:329-470`）。
3. **工厂 + 模板方法**：`MonsterAIFactory` 的十余个静态工厂把行为数组与权重组合成“物种模板”；`LevelMaker::topLevel/settlementLevel/getFullZLevel` 把生成器组合成管线；`CollectiveConfig::keeper()`/`noImmigrants()` 把阵营行为模板化。
4. **惰性一切**：`Sectors` 按需生成、`FieldOfView` 按格按需生成、`Task` 在生物需要时由 `MinionActivities::generate` 现场生成、`ShortestPath` 在第一次 `moveTowards` 时计算并缓存到 `Creature::shortestPath`。

### 7.3 发现 3：真实存在的解耦接口/事件/存储边界

- **`Controller` / `CollectiveControl`**：`Controller::makeMove()` 让玩家、怪物、军阀、演示者互换；`CollectiveControl`（`collective_control.h`）把 `PlayerControl` 与 `VillageControl` 的差异隔离为 `tick/update/onMemberKilledOrStunned/onConquered/acceptDuel/canPerformAttack/launchAllianceAttack/getAllTriggers` 等虚接口。
- **`CreatureView`（`creature_view.h:35-75`）**：`MapGui`/`WindowView` 只依赖 `getViewIndex(Vec2, ViewIndex&)`、`getMemory()`、`refreshGameInfo(GameInfo&)`、`getPathTo(...)` 等只读接口；`PlayerControl` 与 `Spectator` 两种视图共享渲染。
- **`EventListener<T>` + `EventGenerator`**：`subscribeTo(Model*)` 在构造后调用，弱指针避免生命周期问题；`Collective`、`PlayerControl`、`VillageControl`、`Creature`、`GameListener` 订阅不同事件子集。
- **`TaskCallback`**：`Task` 不直接操作 `Collective` 的私有字段，而是通过 `onConstructed/onDestructed/onAppliedSquare/onCopulated/isConstructionReachable/containsCreature` 回调（`collective.h:55`、`collective.cpp` 中对应 override）。
- **`ContentFactory` + `GameConfig`**：模拟层唯一的“配置外设”。
- **`PrettyInputArchive` 与 cereal**：内容与存档共享 `serialize()`。

### 7.4 发现 4：真实存在的强耦合与“漏抽象”（迁移时应避免照抄）

- `Level` 直接依赖 `Game::getContentFactory()` 与 `PlayerControl::addToMemory()`（`level.cpp:628-629`：上层 ROOF 生成时直接调玩家控制器）；`Creature::dieWithAttacker` 直接调 `game->getStatistics()`、`getTribe()->onMemberKilled()`；`Game::prepareSiteRetirement` 直接写死 `VillageBehaviour` 字段（`game.cpp:280-291`）；`PlayerControl::getViewIndex` 内嵌大量玩法规则（监狱封闭、猪圈围栏、光照效率、可取用家具高亮，`player_control.cpp` `getViewIndex`）；`VillageControl::update` 对 `EnemyId("DEMON_DEN")` 有硬编码特判（`village_control.cpp:441-447`）。
- [归纳] 这些耦合让原型阶段非常高效，但也是 `creature.cpp` 3061 行、`player_control.cpp` 4033 行、`collective.cpp` 1861 行的直接原因；自研项目应保留其“短调用链 + 数据驱动”的优点，但把规则判定（如视野高亮、征服判定、退休行为）下沉到可测试的纯函数或数据表。

## 8. 性能优化、并发与 GPU

### 8.1 发现 1：模拟单线程，线程只用于音频、加载/上传与进度条

- 搜索显示没有对模拟的并行化：`std::thread` 只出现在 `audio_device.cpp`（音频线程 + `recursive_mutex`/`atomic`）、`music.h`（`recursive_mutex`）、`view.cpp:39-60`（`doWithSplash` 把耗时 `fun` 放到线程里跑、主线程刷新进度条）、`file_sharing.h:69`（`AsyncLoop uploadLoop` 上传队列）、`main.cpp:458-486`（加载 SoundLibrary 的后台线程）、`util.cpp:1020-1030`（`makeThread`）。
- 选项 `SINGLE_THREAD` 默认 `0`（`options.cpp:58`），但它的作用只是 `MainLoop::loadFromFile` 是否用 `try/catch` 包住读档异常（`main_loop.cpp:110-132`），并非“单线程模拟开关”。
- 确定性与随机：全局 `RandomGen Random`（`util.h:888`）是单个 `std::mt19937`，`Random.init(int(time(nullptr)))`（`main.cpp:354`）按墙上时钟播种，且**其内部状态没有序列化进存档**（`RandomGen` 无 `serialize`，`util.cpp:22-36`）。因此本作是“逻辑值确定（整数时间、无并发写）”而非“可回放确定”：读档后随机序列与保存时不同。这是与“确定性锁步/回放”需求的明确差距（见 §12、§15）。

### 8.2 发现 2：渲染的批处理与缓存策略

- **按纹理批处理**：`Renderer::drawSprite` 记录 `currentTexture`，换纹理即调用 `renderDeferredSprites()`；后者把所有四边形展开为 6 顶点 × (x,y,u,v,r,g,b,a) 的客户端顶点数组，`glVertexPointer/glTexCoordPointer/glColorPointer` + 一次 `glDrawArrays(GL_TRIANGLES, 0, n)`（`renderer.cpp:32-93`）。使用 OpenGL 2.1 兼容上下文（`renderer.cpp:703-705`），没有 VBO/VAO/shader/instancing；顶点缓冲是函数内 `static vector` 复用。
- **每格视图缓存**：`MapGui::objects: Table<optional<ViewIndex>>` + `lastSquareUpdate: Table<optional<milliseconds>>`；`updateObjects` 仅对可见屏内 `level->needsRenderUpdate(pos)` 或超过 `1000ms` 未更新的格调用 `updateObject` → `view->getViewIndex(pos, index)` 并 `level->setNeedsRenderUpdate(pos, false)`（`map_gui.cpp:1432-1450`、`map_gui.cpp:1550-1556`）。`updateObject` 同时维护 `connectionMap[pos]`（自动拼接墙/路/河的图块连接）与 `shadowed` 集合（`tile.wallShadow` 向下投影一行）。
- **分层绘制**：`renderAndInitFoW` → `renderFloorObjects` → `renderHighObjects`（先 `FLOOR_BACKGROUND < layer < CREATURE`，再 `layer >= CREATURE`，按 `ypos` 外层、`xpos` 内层，使 2.5D 前后遮挡正确，`map_gui.cpp:1157-1198`）→ 高亮/动画/文字。每格最多 1 个 `Renderable` 对象按 `ViewLayer` 分层合成到 `ViewIndex`，`drawObjectAbs` 再叠加血条、家具裂纹、朝向、武器偏移（`map_gui.cpp:579-716`）。
- **降帧/节流**：`Renderer::drawAndClearBuffer` 若设置 `fpsLimit` 则用 `SDL_GetPerformanceCounter` 测耗时并 `SDL_Delay` 补足（默认 `FPS_LIMIT=0` 不限，`options.cpp:32`）；`setVsync(true)` 默认开启（`renderer.cpp:714`）。`Game::considerRealTimeRender()` 以 10ms 间隔节流 `playerControl->render(view)`（`game.cpp:411-419`）。

### 8.3 发现 3：寻路/可见性/扇区的素材级优化

- `DistanceTable`（`shortest_path.cpp:34-55`）与 `DirtyTable` 的版本号复位让每次 A* 无需 `memset 130k` 级别数组；`navigationCostCache` 缓存 `entryFun` 结果，只在构造 `ShortestPath` 时 `clear()` 一次（`shortest_path.cpp:57-70`、`shortest_path.cpp:84-85`）。
- `FieldOfView` 把每个观察点的可见集合缓存为 `bitset<61>` × 61 行 + `vector<SVec2>`（`field_of_view.h:48-52`），`Level::updateVisibility` 只在格子变动时对周围可见点重算并刷新光照贡献（先减后加，`level.cpp:237-254`）；`vision.update()` 只在 `Creature::tick` 与 `makeMove` 调，不是每帧。
- `TileGas` 仅对 `tickingSquares` 中的格子执行；`Level::tick` 对 `tickingFurniture` 的 `chance` 缓存默认值，`Random.chance(chance)` 不命中便跳过 `f->tick`（`level.cpp:588-602`）。
- `Collective::tick` 用 `Random.roll(5)`/`Random.roll(40)` 把抓取物品、检查警告、敌人位置、装备分配的频率降到 1/5、1/40（`collective.cpp:628-656`）；`Creature::tick` 用 `Random.roll(30)` 缓存 `getDifficultyPoints()`（`creature.cpp:1413`）。
- `MonsterAI` 的权重剪枝使大多数回合只调用 1–2 个行为；`Creature::getVisibleEnemies/getVisibleCreatures` 以 `(moveCounter, LevelId)` 为键缓存（`creature.h:451-453`）。
- 构建期开关：`EASY_PROFILER` 编译定义启用 `EASY_FUNCTION/EASY_BLOCK`（`profiler.h:9-20`，`CMakeLists.txt:118-121`）；`PROFILE`/`PROFILE_BLOCK` 与 `MEASURE(exp, text)` 在 `debug.h:32-43`；`MEM_USAGE_TEST` 下 `MemUsageArchive` 可统计存档内存（`serialization.h:50-60`、`main_loop.cpp:263-270` 的 `dumpMemUsage`）。

### 8.4 发现 4：性能瓶颈与“作者已知的性能取舍”证据

- **线性扫描热点**：`TimeQueue::contains/removeCreature`（`time_queue.cpp:165-185`）；`TaskMap::getClosestTask` 对每个活动遍历全部任务并逐个 `pos->canNavigateToOrNeighbor`（最坏会做 BFS/寻路，`task_map.cpp:64-123`）；`Collective::getAllItems` 在 `Collective::tick` 的装备维护中每 40 tick 调一次（`collective.cpp:653-658`）；`Position::updateConnectivity` 对所有 `MovementType` 逐个 `Sectors::add/remove`（`position.cpp:1062-1077`）；`Level::getAllPositions()` 每次构造 `vector<Position>`（`level.cpp:561-566`），在 `getSectors` 生成与 `updateVisibility` 路径上被反复调用。
- **明确的取舍注释**：`shortest_path.cpp:290` “Use a suboptimal, but faster pathfinding.”；`game.cpp:361` “Ticking crashes if it's a player and it dies. It was most likely only an optimization”；`task_map.cpp:79-80` 的 `PROFILE_BLOCK("Task check")`；`fx_draw_buffers.h:25` “TODO: group elements by TextureName”；`fx_draw_buffers.cpp:24` “TODO: sort particles by texture?”；`fx_emission_source.h:26` “TODO(opt): sample multiple points at once”。
- **未使用的残留**：`creature.cpp:1765` 声明了 `const double hitPenalty = 0.95;` 却未参与任何计算；`time_queue.cpp` 的 `contains` 线性扫描在生物上千时是明显的 O(n) 热点；`Level::getMaxBounds()` 的 `360×360` 静态预分配（`shortest_path.cpp:56-57`、`sectors.cpp:98`）意味着 mod 无法超过该尺寸。

### 8.5 发现 5：FX 子系统的分层与 framebuffer 混合

`FXRenderer` 注释（`fx_renderer.h:17-30`）：**有序特效**（`orderedParticles`）分别画入 framebuffer 以便与游戏对象正确合成；**无序特效**画入屏幕大小的 framebuffer 后统一贴屏；`Layer` 提供额外分层（back layer 永远按无序处理）。`DrawBuffers` 存 `positions/texCoords/colors` 与按纹理的 `Element{firstVertex, numVertices, texName}`（`fx_draw_buffers.h:4-28`）。当前实现按 `TextureName` 分组仍是 TODO，说明粒子绘制尚未达到理想批处理。`fx_manager.cpp:127` 注释 `ss.randomSeed = ctx.randomSeed(); // TODO: save random state properly?` 再次印证“随机状态未正确入档”。

## 9. 存档、序列化、数据驱动与 Mod

### 9.1 发现 1：存档是“gzip 压缩的 cereal 二进制 + 头信息”，带主版本兼容窗口

- **写档**：`CompressedOutput`（`StreamCombiner<ogzstream, OutputArchive>`，`parse_game.h:10`）先写 `saveVersion`、`name`、`SavedGameInfo`，再 `<< game`（`std::shared_ptr<Game>`，cereal 自动遍历对象图），先写 `.tmp` 再 `copyTo` 目标并删除临时文件（`main_loop.cpp:135-146`、`main_loop.cpp:167-182`）。`SavedGameInfo` 记录 `minions`（最多 4 个最强者，含 `MinionInfo::get(factory, c)`）、`retiredEnemyInfo{enemyId, villainType}`、`name`、`progressCount`、`spriteMods`（`game.cpp:873-915`）。
- **读档**：`loadFromFile<T>` 读头并丢弃，再 `>> obj`（`main_loop.cpp:115-132`）；`loadGame` 用 `loadSavedGameInfo` 显示进度条（`main_loop.cpp:1346-1355`）；失败（非 `SINGLE_THREAD`）返回 `none`，由 `loadOrNewGame` 过滤。
- **后缀与目录**：`GameSaveType` → `.kep`（KEEPER）、`.sit`（RETIRED_SITE）、`.cam`（RETIRED_CAMPAIGN）、`.war`（WARLORD）、`.aut`（AUTOSAVE）；存档在 `userPath` 下以 `gameIdentifier + suffix` 命名（`main_loop.cpp:101-108`、`main_loop.cpp:208-213`）。`eraseAllSavesExcept` 在退出/读档后清理其余类型存档（`main_loop.cpp:358-363`）。
- **兼容性**：`isCompatible(loadedVersion)` 要求 `>2 && <= saveVersion && loadedVersion/100 == saveVersion/100`（`main_loop.cpp:96-98`）；退休站点额外要求 `version >= 8101`（`main_loop.cpp:1311`）；`getRetiredGames` 列出本地 `.cam`/`.sit` 与线上站点并用同一兼容判断（`main_loop.cpp:365-395`）。

### 9.2 发现 2：版本迁移靠 `serialize()` 内分支 + `CEREAL_CLASS_VERSION` + 加载后重建派生数据

- 分支迁移示例：`Game::serialize` 对 `version == 1` 读 `enemyAggressionLevel`，否则默认 `NONE` 并 `sunlightInfo.update(getGlobalTime() + sunlightTimeOffset)`（`game.cpp:52-68`）；`Level::serialize` 对 `version == 0` 读旧 `set<Vec2> tickingFurniture`（`level.cpp:61-64`），加载完成时强制 `getSectors({MovementType::WALK})` 并 `updateTickingFurniture()` 重建不序列化的派生索引（`level.cpp:77-84`）；`FieldOfView::serialize` 在加载时重建 `visibility` 表（`field_of_view.cpp:22-26`）；`TaskMap::serialize` 在保存时把 `cantPerformByAnyone` 合并回 `taskByActivity`，加载时重建 `priorityTaskByActivity`（`task_map.cpp:16-34`）；`Collective::serialize` 显式读写 `SUBCLASS(TaskCallback), SUBCLASS(UniqueEntity<Collective>), SUBCLASS(EventListener)`（`collective.cpp:59-72`）。
- 构建期门禁：`check_serial.sh` 对 `SERIAL(...)` 与 `ar/SERIALIZE_ALL/...` 做集合 diff，再对 `HASH` 与 `HASH_ALL/HASH_DEF` 做 diff，接入 `CMakeLists.txt:57-67` 的自定义命令；详见 notes `2026-12-17-build-time-serialization-guard.md`。
- `MainLoop::prepareTutorial`、`splashScreen`、`warlordGame` 等入口都会创建 `Game` 对象；`Game::warlordGame` 把军阀英雄转为 `WarlordController`，`getWarlordInfo()` 只导出 `leaders + fighters` 并 `removeGameReferences()` 后 `shared_ptr` 保存（`game.cpp:614-630`）——说明序列化边界可以是“子图”。

### 9.3 发现 3：文本配置管线（`PrettyArchive`）与数据目录叠加是 Mod 的全部机制

- **格式**：`PrettyInputArchive` 构造时把多个文件内容拼接为 `allInput`：`removeFormatting()` 去 `#` 注释（引号内除外）、把 `{ } , ( ) +` 加空格分离、记录每个字符的 `{filename, line, column}`；`preprocess()` 展开 `Def Name(args) body End` 宏（支持参数替换，宏可嵌套调用但禁止定义在定义内），然后用 `std::istringstream` 解析 token 流（`pretty_archive.cpp:130-290`）。解析中 `prettyEpilogue()` 处理 `inherit "BASE"`（`loadInherited` 设 `inherited=true`，字段缺省时保留基类值，`append` 才追加）并校验字段存在性与重复定义（`pretty_archive.cpp:378-436`）。
- **键校验**：`KeyVerifier::verifyContentId<T>(pos, id)` 记录所有对 `CreatureId/EnemyId/TechId/ItemId/...` 的引用位置，解析结束后统一检查是否在对应表中存在或重复（`key_verifier.h:18-60`）。
- **目录叠加**：`GameConfig::readObject` 收集 `dirs` 中同名 `<name>.txt` 并按顺序拼接（`game_config.h:56-66`）；`MainLoop::getGameConfig(mods)` 顺序为 `{data_free/game_config} + {userPath/mods/<mod1>} + ...`（`main_loop.cpp:921-924`）。因此 mod 是“同名文件整体替换/追加”的覆盖模型：后列文件的值会覆盖前面的同名键（`prettyEpilogue` 中“值重复定义”错误在单文件内生效，跨文件则由 `parseObject` 的合并顺序决定）。`createContentFactory` 在加载失败时打印错误并回退到 vanilla（非 RELEASE），`RELEASE` 下直接 `USER_FATAL`（`main_loop.cpp:926-948`）。
- **加载顺序与交叉校验**（`ContentFactory::readData`，`content_factory.cpp:329-470`）：`storage_ids` → `technology` → `map_layouts`(PNG) → `world_maps` → `workshops_menu` → `immigration`(组数检查) → `build_menu` → `villains` → `intro_text` → `endless_enemies` → `keeper_creatures`(科技/工坊/移民/建造/无尽/反派类型齐备检查，`content_factory.cpp:150-185`) → `workshop_info` → `items` → `equipment_groups` → `resource_info` → `campaign_info`（唯一 `default`；`maxAllies/maxMainVillains/maxLesserVillains` 1..20；`initialRadius≥2`；`mapZoom 1..3`）→ `resources` → `zlevels`（0..999 全深度覆盖，`content_factory.cpp:298-327`）→ `building_info` → `enemies` → `help` → `creatures+spells+spell_schools+names` → `furniture` → `biomes` → `item_lists` → `tiles`（`tilePaths` 含 mod 名）→ `layout_mapping` → `random_layouts` → `tile_gas_types` → `attributes` → `buffs` → `body_materials` → `keys` → `promotions` → `dance_positions` → `achievements` 等。
- **Mod 分发**：`file_sharing` 通过 HTTP 或 Steam Workshop（`steam_ugc.cpp`）上传/下载 mod 压缩包到 `modsDir/<name>`，`ModInfo` 含 `versionInfo{version, steamId}`、`details{author, description}`、投票/评分、`isActive`、`actions`（`main_loop.cpp:589-606`、`file_sharing.h:48-76`）；本地 mod 目录含 `version_info` 文件（`main_loop.cpp:534-548`），`updateLocalModVersion` 以 `compatibilityTag == modVersion` 判断是否需迁移（`main_loop.cpp:536-543`）。

### 9.4 发现 4：UI 与本地化同样数据化

- `data_free/ui/*.txt` 39 个脚本定义菜单/对话/面板布局，语法是 `PrettyArchive` 的超集（`Def IconButton(Id, Text)`、`Vertical/Horizontal/Position/Using/Window/Height/Width/FocusKeysHorizontal` 等，`data_free/ui/exit_menu.txt:1-38`）；`ScriptedUI` 通过 `REGISTER_SCRIPTED_UI(CLASS)` 注册控件类并在解析时生成对象（`scripted_ui.h:52-70`）。`game.cpp` 的 `exitAction()` 把 `save/abandon/options/retire` 回调注入 `"exit_menu"` 脚本（`game.cpp:490-521`）。
- `Translations` 管理 `data_free/game_config/translations` 下的语言文件，`TString/TStringId/TSentence` 用于文本与参数化句子；`options.cpp` 的选项名/说明也是 `TStringId`。
## 10. 表现层与交互 / 网络

### 10.1 发现 1：视图层是“WindowView（窗口/输入/时间）→ GuiBuilder/GuiElem 控件树 → MapGui（地图）+ FXViewManager”的组合

- `WindowView::createDefaultView(params)`（`window_view.cpp:50-104`）把 `Renderer`、`GuiFactory`、`Clock`、`Options`、`SoundLibrary`、`FileSharing`、`userPath`、`installId` 注入视图；构造时建立 `SyncQueue<UserInput> inputQueue` 作为“输入线程/回调 → 游戏线程”的唯一队列（`window_view.cpp:98`、`util.h:1709-1746`）。
- 输入：`WindowView` 在 SDL 事件回调和 GUI 控件的 `onClick/onKeyPressed` 里把动作封装成 `UserInput(UserInputId, payload)` 压入 `inputQueue`（如 `RECT_SELECTION`、`TILE_CLICK`、`CREATURE_DRAG_DROP`、`TEAM_DRAG_DROP`、`WORKSHOP_ADD` 等，`window_view.cpp:146,183,196,1041-1150`）；`Game::updateInput` 非回合制时循环 `view->getAction()` 直到 `IDLE` 并调用 `playerControl->processInput(view, input)`（`game.cpp:328-349`、`window_view.cpp:1158-1166`）。回合制时输入由 `PlayerControl::getMove` 直接在 `Creature::makeMove` 中通过 `View` 的阻塞询问获取（如 `chooseDirection` 使用 `SyncQueue` 返回队列 + `TempClockPause`，`window_view.cpp:624-640`）。
- 快照：`PlayerControl` 实现 `CreatureView::getViewIndex(Vec2, ViewIndex&)`，把 `Square/Furniture/物品/生物` 的 `ViewObject` 按 `ViewLayer` 合成到 `ViewIndex`，并叠加天气/光照（`nightAmount`）、战争迷雾记忆（`mergeFromMemory`）、领地块高亮（`CLICKABLE_FURNITURE/CLICKED_FURNITURE/CREATURE_DROP/INSUFFICIENT_LIGHT/PRISON_NOT_CLOSED/PIGSTY_NOT_CLOSED`）与拖动高亮（`player_control.cpp` `getViewIndex`、`map_gui.cpp:1432-1450`）。
- 渲染：`WindowView::drawMap()` 调 `getAllGuiElems()` 中所有 `GuiElem::render(renderer)`（`window_view.cpp:591-604`），`MapGui::render` 再调 `renderMapObjects`；`Renderer` 把 sprite 延迟到 `drawAndClearBuffer()`（`window_view.cpp:608-622`、`renderer.cpp:837-855`）。`PlayerControl::render(View*)` 负责触发首次教程提示、消息与 `updateView`（`player_control.cpp:399-440`）；实时渲染被 `Game::considerRealTimeRender` 以 10ms 节流（`game.cpp:411-419`）。

### 10.2 发现 2：UI 是数据脚本 + 代码回调的“声明式布局”，调试/作弊入口也在其中

- `ScriptedUI` 把 `data_free/ui/<name>.txt` 解析为 `ScriptedUIData` 树（Record/List/Callback/…），`ScriptedUIInterface` 的 `render/getSize/onClick/onScroll/onKeypressed` 由 `REGISTER_SCRIPTED_UI` 注册的类实现（`scripted_ui.h:27-70`）。调用方只给一个 `Record` 填数据与回调，例如主菜单 `view->scriptedUI("main_menu", data, uiState)`（`main_loop.cpp:1015-1047`）、退出菜单 `exit_menu`（`game.cpp:490-521`）、`multi_choice/yesOrNoPrompt/presentText`（`view.cpp`）。
- 调试/作弊：当 `debug_options`（`appconfig-dev.txt` / `appconfig.txt`）为真时，`WindowView::keyboardAction` 响应 F10 `APPLY_EFFECT`（弹出文本输入框直接输入 Effect 字符串）、F11 `CREATE_ITEM`、F12 `SUMMON_ENEMY`、F9 `CHEAT_ATTRIBUTES`（`window_view.cpp:1117-1134`、`user_input.h:41,103-105`），这些 `UserInputId` 在 `PlayerControl::processInput` 中被解释为直接构造 `Effect`/`ItemType`/`CreatureFactory`。这是“最小侵入加新玩法/上帝能力”的现成通道（见 §15 第 10 题）。
- 其它诊断：`--run_tests`、`--worldgen_test N --worldgen_maps`、`--battle_level/--battle_enemy/--battle_rounds`、`--gen_z_levels`、`--export_translatable_strings`、`--translate_sentences`、`--layout_name/--layout_size`、`--new_game/--quick_game`（`main.cpp:124-170`）；`bugReportSave` 在游戏内“report bug”按钮触发：调用 `saveGame` 写临时存档并上传（含截图 `dungeonScreenshot`，`window_view.cpp:956-1000`、`main_loop.cpp:246-255`）。`Renderer::startMonkey()` 是自动乱点测试模式（`renderer.cpp:998-1000`）。

### 10.3 发现 3：网络/在线能力全部是异步 HTTP 或 Steam Workshop，没有多人同步

- `FileSharing`（`file_sharing.h:12-100`）构造参数含 `uploadUrl`（`appconfig.txt` 的 `http://keeperrl.com/~retired/37`）、`modVersion`、`saveVersion`、`Options`、`installId`；通过 `CURL` 或 Steam（`steam_ugc.cpp` / `steam_client.cpp`）实现：`uploadSite/downloadSite/listSites`（退休地牢）、`getOnlineMods/downloadMod/uploadMod`（mod）、`getBoardMessages/uploadBoardMessage`（留言板）、`uploadBugReport`、`uploadGameEvent`（分析埋点）、`getPersonalMessage`。`uploadLoop` 是 `AsyncLoop` 后台线程消费 `SyncQueue<function<void()>>`（`file_sharing.h:68-71`）。
- 埋点：`Game::tick` 在 `turnEvents = {0,10,50,100,300,500,1000,2000,…}` 到达时调用 `uploadEvent("campaignStarted"/"turn", …)`（`game.cpp:91-93`、`game.cpp:463-479`）；`addAnalytics` 收集 `retired_villains/biome/alliance/gameAbandoned` 等；是否上传由 `OptionId::GAME_EVENTS`/`ONLINE` 控制（`options.cpp:34-35` 默认均为 1）。
- 服务器端只有 `server/*.php`（`upload_scores.php`、`upload_site.php`、`get_sites.php`、`get_messages.php`、`highscores.php`、`game_event.php`、`upload_scores.html`）与 `tables_alpha19.sql`——一个纯 PHP + 数据库的文件/榜单/留言服务，不运行游戏逻辑。`highscores.cpp:22-40` 的 `Highscores` 用 `CompressedOutput` 存本地高分。`unlocks.cpp:17-28` 同理保存解锁/成就进度到 `userPath/unlocks.txt`。
- **没有**多端同步、预测回滚、锁步或回放文件：`Save`/`Load` 是唯一状态持久化；`Replay` 无实现；`Random` 状态不入档（见 §8.1）。所有“异步世界交互”都靠文件（`.sit`/`.cam`）或服务器列表完成。

## 11. 可直接迁移到自研 WorldBox-like 的设计清单

> 每条：机制 — 为什么 — 落地要点 — 来源锚点 — 适配代价。分组：**Must**（强烈建议第一版就做）、**Should**（第二版/规模上来后）、**Nice**（特定需求）。

### Must

1. **按行动时刻分桶的事件队列 + 整数标签时间**
   - 为什么：实时/回合制/变速/额外行动共用一套写法和存档；避免“固定 60Hz 全量 update”的浪费。
   - 落地：`TimeKey = int64 逻辑 tick`；`map<TimeKey, Bucket>` 按 `(tick, extraFlag)` 排序；每实体 `nextActionTick`；`step` 由真实帧时间 × 速度换算并 clamp 到 1；整数时间避免浮点漂移。
   - 锚点：`time_queue.h:35-85`、`time_queue.cpp:195-237`、`main_loop.cpp:291-320`。
   - 代价：低。需要给“每 N tick 的慢系统”单独挂整 tick 边界（对应 `Game::tick`/`Model::tick`）。

2. **稀疏格网 + 版本号脏表**
   - 为什么：大量未修改格、每回合清缓存、可存档的小体积。
   - 落地：`SparseGrid<T>{ vector<optional<T>> cells; T defaultVal; }` 或 `Table<unique_ptr<T>>` + 共享只读默认；`DirtyTable<T>{ Table<T> val; Table<int> dirty; int counter; }`，`clear()` 只 `++counter`。
   - 锚点：`square_array.h:8-37`、`util.h:1023-1055`、`shortest_path.cpp:34-57`。
   - 代价：低；注意 `getNumTotalSquares()` 口径（`square_array.h:33-35` 实际返回修改数）。

3. **数据驱动内容层 + “文本配置/二进制存档同构”的序列化**
   - 为什么：Mod、快速迭代、避免两套 schema 漂移；错误可定位。
   - 落地：C++ struct 手写 `serialize(Archive&, version)`；`TextArchive` 带行列号、`#` 注释、`Def…End` 宏、`inherit/append`；`readObject` 按目录顺序叠加；加载后 `KeyVerifier` 校验引用并做跨表检查。
   - 锚点：`pretty_archive.cpp:130-290,378-436`、`content_factory.cpp:329-470`、`game_config.h:56-66`。
   - 代价：中。需要自己写约 500 行文本 archive（参考 `pretty_archive.*`），并接受“mod 只能配置既有结构体”。

4. **效用行为栈（每回合评分）+ 惰性任务池（跨回合对象）双层 AI**
   - 为什么：Roguelike 生物多、行为可叠加、任务需要跨回合推进且可存档。
   - 落地：`Behaviour{ getMove()->ScoredAction{score, fn}; itemValue(item); }`，权重必须降序并实现支配剪枝；`Task{ getMove(actor); canPerform; isDone; }`，`TaskMap` 用生物↔任务、位置→任务、活动→任务三层索引；活动到任务用 `generate(actor, activity)` 惰性工厂。
   - 锚点：`monster_ai.cpp:1224-1262`、`monster_ai.cpp:811-1108`、`task_map.cpp:64-123`、`task.cpp:166-2028`。
   - 代价：中；需要团队约束（权重排序 `CHECK`、TaskMap 索引一致性）。

5. **按移动剖面惰性维护的连通分量（Sectors）作为寻路/可达性前置索引**
   - 为什么：WorldBox 的陆军/海军/飞行/架桥/挖洞等多通行剖面若每次寻路现场 BFS 代价大；扇区还能复用为房间/领地/隔离判定。
   - 落地：`MovementProfile = bitset<traits>`；每 `(Level, Profile)` 一个 `unordered_map/CellId → SectorId` + 每扇区位置集；`add/remove` 增量并检测分裂；格子变化时广播“MovementChanged”。
   - 锚点：`sectors.h:15-56`、`sectors.cpp:38-135,198-209`、`level.cpp:661-676`、`position.cpp:1062-1077`。
   - 代价：中；务必用 32 位 SectorId、避免全局暂存表以便未来并行。

6. **带“改造代价”的加权寻路 + 视线/光照模型**
   - 为什么：寻路要体现打墙/架桥/绕人的玩法权衡；Roguelike 需要 FOV 与光照阈值。
   - 落地：`entryCost(cell)`（空地 1/有单位 5/拆墙 1+强度/10/架桥 10/∞）；`getSectors` 剪枝；远距离用误差启发式（乘 2、加道路/传送网络距离），近距精确；FOV 用 `bitset<(2R+1)^2>` 每观察点缓存 + 格子变动失效。
   - 锚点：`position.cpp:1158-1170`、`shortest_path.cpp:259-302`、`field_of_view.cpp:88-142`、`vision.cpp:12-27`。
   - 代价：低-中。

7. **事件总线 + 可序列化事件变体作为跨系统唯一通信方式**
   - 为什么：死亡/偷窃/拆墙/警报影响士气、任务、触发器、UI 与统计；避免互相直接调用导致的网格状依赖。
   - 落地：`variant<Event…>` + `EventBus`（监听者弱引用，同步分发）；事件字段只放 ID/位置/指针（指针由序列化器恢复）；系统在 `onEvent` 用 `visit` 全覆盖（未知分支打日志，不要静默）。
   - 锚点：`game_event.h:143-172`、`event_generator.cpp:5-8`、`event_listener.h:8-46`、`collective.cpp:763-860`。
   - 代价：低-中；注意重入（事件处理里可能触发死亡/新事件）。

### Should

8. **`Faction = 共享数据 + 可替换 Control 策略`（玩家与 AI 同一套阵营代码）**
   - 锚点：`collective.h:55-350`、`collective_control.h`、`player_control.h:68-90`、`village_control.h:20-75`、`collective_config.h:60-133`。
   - 落地：`Faction{Territory, Economy, BuildQueue, TaskPool, Technology, Teams}` + `FactionControl` 接口；玩家控制与 AI 控制只提供“本 tick 派什么任务/是否开战/是否接移民”。代价：设计成本高，但避免两套规则长期分叉。
9. **触发器概率生态（无中央导演）**
   - 锚点：`attack_trigger.h:41-72`、`village_behaviour.cpp:73-256`、`village_control.cpp:413-462`、`game.cpp:901-923`。
   - 落地：每派系一组 `Trigger`（Power/Victims/Resource/Stolen/Proximity/Timer/…），`getAttackProbability = max(triggerValue)`，按 `updateFreq` 放大抽样；组队受 `minTeamSize` 与 `minPopulation` 约束；`AggressionLevel` 只加/删触发器。
10. **生产/建造的“计划–任务–债务”闭环**
    - 锚点：`collective.cpp:1328-1343`、`construction_map.h:24-72`、`workshops.cpp:22-133`、`task.cpp:113-252`。
    - 落地：`ConstructionMap{Plans, Built, Debt}`；下达计划即扣资源（记负债务），任务完成时落地家具；取消/销毁时回滚；每 tick `checkDebtConsistency()` 断言。
11. **退休/快照式 UGC 世界**
    - 锚点：`game.cpp:270-322`、`main_loop.cpp:160-189,1284-1343`、`campaign_builder.cpp:201-235`。
    - 落地：只序列化主站点模型 + 内容 schema；`RetiredModelInfo{model, contentFactory}` 存 `.sit`；版本不兼容就丢弃；服务端仅存文件与元数据。
12. **模型内五阶段 tick 顺序 + 每帧时间预算**
    - 锚点：`model.cpp:143-163`、`game.cpp:427-441`、`main_loop.cpp:322`。
    - 落地：固定顺序 `creatures.tick → levels.tick → factions.tick → rebuild derived table → external events`；每帧对当前模型设 `deadline=now+20ms`，避免怪物多时卡死。

### Nice

13. **Effect/Predicate 变体 DSL 作为“神力/事件/祝福”规则层**
    - 锚点：`effect_type.h:435-543`、`effect.h:34-63`、`creature_predicate.h:24-120`、`buff_info.h:28-55`。
    - 落地：`Effect = variant<Damage, Heal, Summon, Lasting, Area, Filter, Chain, Chance, Message, ModifyAttr, SpawnFurniture…>` + `Predicate`；数据表写组合树；执行器提供 `apply(Pos, caster)`/`applyToCreature`、`isOffensive/scale/getColor` 供 AI/UI 用。
14. **布局生成器组合子 DSL + 预设位图布局**
    - 锚点：`layout_generator.h:111-150`、`layout_generator.cpp:56-403`、`content_factory.cpp:228-262`、`level_maker.cpp:2868-2986`。
    - 落地：`LayoutNode = Set/Filter/Margins/Split/Place/NoiseMap/Connect/Repeat`；预置建筑用 PNG 调色板；生成失败抛 `GenerationFailed` 重试。
15. **数据驱动 UI 脚本**
    - 锚点：`scripted_ui.h:27-70`、`data_free/ui/exit_menu.txt`、`game.cpp:490-521`。
    - 落地：UI 定义文本化（布局/图标/文本），回调由代码注入；Mod 可改布局文本。
16. **视图快照接口（`getViewIndex`）与按纹理分批渲染**
    - 锚点：`creature_view.h:35-75`、`map_gui.cpp:1432-1456,1508-1560`、`renderer.cpp:32-93`。
    - 落地：每格 `ViewIndex`（按层 `ViewObject`）+ 脏标记 + 1 秒兜底刷新；精灵按纹理分批画；逻辑坐标整数格 + 插值动画。
17. **构建期/启动期一致性门禁**
    - 锚点：`check_serial.sh`、`content_factory.cpp:150-185,298-327`、`main_loop.cpp:926-948`。
    - 落地：配置加载后做引用/范围/深度覆盖校验；序列化字段集 diff 进 CI；`--run_tests`、`--worldgen_test` 批量回归。

## 12. 避坑、失败教训与未竟之处

### 12.1 真实证据的坏味道

1. **扁平根目录 + 巨型文件**：248 个 `.cpp` 全在根目录；`gui_builder.cpp` 5392 行、`player_control.cpp` 4033 行、`gui_elem.cpp` 3393 行、`level_maker.cpp` 3331 行、`creature.cpp` 3061 行、`effect.cpp` 2999 行、`task.cpp` 2118 行、`collective.cpp` 1861 行。没有命名空间/目录边界，编译与代码导航成本高；[归纳] 这是 12 年快速迭代、单作者习惯的直接结果，自研项目第一天就应按 `sim/ worldgen/ render/ content/ net/` 分目录。
2. **god class**：`Collective`（351 行头、1861 行实现、60+ 公有方法）同时管领地、任务、建造、生产、科技、移民、装备、队伍、监狱、士气、舞蹈、自动机、附魔；`PlayerControl`（4033 行）同时管输入、HUD、选区、建造、装备、外交、教程；`Creature`（3061 行）同时管属性、装备、Buff、AI 调用、死亡、随从、决斗、命匣。任何改动都可能触碰不相关行为。
3. **全局可变状态**：`RandomGen Random` 单例（`util.h:888`）按 `time(nullptr)` 播种（`main.cpp:354`）且状态不入档；文件级静态 `distanceTable`/`navigationCostCache`（`shortest_path.cpp:56-57`）、`bfsTable`（`sectors.cpp:98`）、`Level::progressMeter`（`level.cpp:87`）；`TribeId::switchForSerialization` 全局切换（`tribe.h:64-67`、`main_loop.cpp:160-168`）；`Collective::blockingTasks` 无。它们让并行化、重入与确定性回放几乎不可能。
4. **注释掉的代码与“暂时禁用”**：`Level::getPhylacteries()` 主体 30+ 行被 `/* ... */` 注释并直接 `return ret;`（`level.cpp` 文件尾部）；`Game::initializeModels` 注释 `//c->tick(); Ticking crashes if it's a player and it dies. It was most likely only an optimization`（`game.cpp:361`）；`AttackCreatures::getNextCreature` 的可见性判断被 `// Temporarily disabled...`（`task.cpp:807`、`task.cpp:930`）；`testTimeQueue()` 整段断言被注释（`test.cpp:59-82`）；`effect.cpp` 等亦有若干 `TODO`。这类注释说明“当时有问题但没修”，接手者应把它当缺陷而非设计。
5. **未使用的声明与死分支**：`creature.cpp:1765` `const double hitPenalty = 0.95;` 从未使用；`VillageControl::update` 的 `for (auto team : teams.getAll()) { for (...) { if (...) { cancel; break; } } return; }`——`return` 写在 `for` 第一轮内（`village_control.cpp:433-440`），只清理第一个队伍；`Sectors::getDisjoint` 的 `lastNeighbor` 逻辑只在无邻居时提前返回；`Level::getNumTotalSquares()` 名不副实（`square_array.h:33-35`）。
6. **硬编码规则散落在逻辑中**：玩家退休后的 `VillageBehaviour` 完全写死在 `game.cpp:280-291`；`DEMON_DEN` 特判（`village_control.cpp:441-447`）；`VillageBehaviour` 所有概率上界写死在 `village_behaviour.cpp:176-187`；`prodMult = 0.15`（`workshops.cpp:77`）；`sightRange=100` 与 `FOV=30` 两套（`level.h:173`、`field_of_view.h:33`）。mod 无法调整这些。
7. **性能陷阱（带条件）**：
   - `TimeQueue::contains()` 与 `removeCreature()` 线性扫描 `creatures`（`time_queue.cpp:165-185`）——生物数 > 1000 且频繁 `addCreature/landCreature` 时是热点。
   - `TaskMap::getClosestTask()` 对每个活动线性扫描任务并逐个 `canNavigateToOrNeighbor`（`task_map.cpp:64-123`）——仆从/任务数上升时 O(活动×任务×可达性)。
   - `Position::updateConnectivity()` 对所有 `MovementType` 逐个 `add/remove`（`position.cpp:1062-1077`）——每拆一堵墙、每跨一次气体阈值触发；`MovementType` 组合多时放大。
   - `Model::tick` 每 tick `timeQueue->getAllCreatures()`（返回新 `vector`，`time_queue.cpp:187-189`）与 `Level::tick` 每 tick `getAllPositions()`（构造 `vector<Position>`，`level.cpp:561-566`）——大地图/多生物时分配压力大。
   - `Collective::tick` 每 40 tick `getAllItems(ItemIndex::MINION_EQUIPMENT, true)`（`collective.cpp:653-658`）——物品多时全量扫描。
   - `TileGas::tick` 每次对 8 邻域构造 `pos.neighbors8(Random)`（`tile_gas.cpp:68-78`）——大面积持续毒气/烟雾会热。
   - 所有寻路共用静态表与全局 `Random`——任何并行化都会先踩数据竞争。
8. **读档/版本迁移的脆弱性**：`isCompatible` 只认同主版本（`main_loop.cpp:96-98`），每个 Alpha 迭代都换 `save_version`；`serialize()` 内用 `if (version == N)` 手写迁移（`game.cpp:56-60`、`level.cpp:61-64`）；`TribeId::switchForSerialization` 是读退休模型前的全局切换 hack；`check_serial.sh` 只比字段名集合（顺序/类型/条件分支不查）。自研项目应把“存档迁移”做成显式 `migrate_vN_to_vN+1(doc)` 链，并为关键结构保留更长的兼容周期。
9. **随机性/回放不可复现**：`Random` 不序列化、按时间播种（`main.cpp:354`），`fx_manager.cpp:127` 注释 `// TODO: save random state properly?`。若要做“确定性回放/多人同步”，必须把 RNG 状态纳入存档并把所有随机数调用集中到一个可序列化 RNG。
10. **网络信任与明文 URL**：`appconfig.txt` 的 `upload_url` 与 `main.cpp:521` 的 `bugreportSharing("http://retired.keeperrl.com/~bugreports", …)` 都是明文 HTTP；上传内容（退休地牢/Mod/截图）在服务器端的校验未审；`FileSharing` 有 `// TODO: thread safety`（`file_sharing.cpp:439`）。这只是单人异步功能，不能当安全设计参考。
11. **测试腐化与单测盲区**：`testAll()` 是手写列表（`test.cpp:1298` 起），`testTimeQueue` 被注释；`worldgen_test`/`battle_*` 是统计式/无断言回归；没有覆盖 `VillageBehaviour` 概率、`TaskMap` 一致性（仅 `CHECK`）、渲染/输入路径的自动化测试。
12. **文档与代码脱节**：`README.md` 的编译器/依赖版本（gcc-4.8.2、Ubuntu 14.4）与 `CMakeLists.txt`/`Makefile` 中的本机路径（`/home/michal/keeperrl/extern/steamworks/...`、`/home/michal/Downloads/osxcross/...`）表明构建说明长期未整理；`fx_factory.cpp`/`fx_curve.cpp` 等文件保留波兰语 TODO（如 `fx_curve.cpp:10` “TODO: to chyba nie jest poprawne”）。

### 12.2 “不要照抄”清单

- 不要照抄扁平 250 文件根目录与 3000–5000 行单文件；不要照抄 `PlayerControl` 把 HUD/输入/建造/装备/外交塞在一类。
- 不要照抄全局 `Random` 单例 + 静态暂存表；不要照抄“不序列化 RNG 状态”。
- 不要照抄“把规则写死进 `Game::prepareSiteRetirement` / `VillageBehaviour` 常量”；应进数据表。
- 不要照抄 `// Temporarily disabled` 式的禁用与注释掉的测试；应删代码或写 issue/断言。
- 不要照抄 `TribeId::switchForSerialization` 这类全局状态 hack 来迁移存档。
- 不要照抄“只按字段名集合检查序列化”的门禁作为唯一保护；至少加编译期 `static_assert` 或代码生成/反射，或在测试里做一次全字段往返（round-trip）测试。

## 13. 关键源码导读路径

1. `main.cpp:254-560` — `keeperMain`：命令行、数据目录、`Random.init`、音频线程、`Renderer/WindowView/MainLoop` 的装配。
2. `main_loop.cpp:273-354` — `MainLoop::playGame`：帧循环、step 换算、暂停动画余数、退出/自动存档；再看 `main_loop.cpp:96-98,135-189,215-241` 的存档/退休。
3. `game.cpp:388-485` — `Game::update`/`updateModel`/`increaseTime`/`tick`：全局时间与 active 阵营。
4. `model.cpp:116-163` — `Model::update` 与 `Model::tick` 的五阶段顺序；`model.cpp:76-90` 退休清理。
5. `time_queue.h:35-85`、`time_queue.cpp:117-237` — 时间桶、玩家优先、`extraTurn` 半回合、`getNextCreature`。
6. `level.h:160-234`、`level.cpp:237-271,455-609,661-676` — 关卡字段、光照/可见性、移动与 tick、扇区。
7. `square_array.h:8-37`、`util.h:896-1055` — 稀疏格与 `Table/DirtyTable` 布局。
8. `position.cpp:1062-1077,1158-1170` — 连通性增量更新与寻路代价。
9. `shortest_path.cpp:31-187,259-302` — 误差启发式、反向受限搜索、静态距离表。
10. `field_of_view.h:20-62`、`field_of_view.cpp:58-142` — 四象限 FOV 与缓存失效。
11. `sectors.cpp:38-135,198-209` — 扇区并查集增删与分裂检测。
12. `creature.cpp:390-430,588-608,1167-1278,1389-1438,1708-1815,2033-2090` — 时间/行动/属性/经验/tick/伤害/死亡。
13. `creature_attributes.h:64-189`、`buff_info.h:28-55`、`body.cpp:835-920` — 属性模板、数据 Buff、身体伤势与恢复。
14. `monster_ai.cpp:811-1108,1224-1262,1275-1390` — `ByCollective` 首命链、效用评分剪枝、`MonsterAIFactory`。
15. `task_map.cpp:39-123,131-168`、`task.h:52-137`、`task.cpp:166-252,748-963,1899-1953` — 任务池索引、施工/探索/偷窃/营地/盟军任务。
16. `collective.cpp:327-337,515-660,763-860,1328-1372` — 活动锁定、阵营 tick 周期、事件处理、施工任务生成与危险延迟。
17. `village_behaviour.cpp:73-256`、`village_control.cpp:185-310,380-462` — 触发器概率、组队、突袭/伏击/同盟。
18. `campaign_builder.cpp:68-91,144-249,292-412`、`level_maker.cpp:2868-2986`、`layout_generator.cpp:56-403` — 世界地图、反派放置、地表管线、随机布局 DSL。
19. `content_factory.cpp:228-266,329-492`、`game_config.h:51-66`、`pretty_archive.cpp:130-290,378-436`、`check_serial.sh` — 数据加载、PNG 布局、文本 DSL、构建期门禁。
20. `renderer.cpp:32-93,726-746,837-855`、`map_gui.cpp:1432-1456,1508-1560,1134-1198`、`window_view.cpp:575-622,1168-1175` — 批量渲染、每格视图缓存、帧刷新与速度档。
21. `game_event.h:143-172`、`event_generator.cpp:5-17`、`event_listener.h:8-46` — 事件变体与同步总线。
22. `external_enemies.cpp:25-129`、`attack_trigger.h:41-72`、`game.cpp:901-923` — 无尽波次与联盟总攻。

## 14. 局限与未验证项

- **未编译/未运行**：只读分析；所有性能判断来自源码结构（循环、容器、注释），没有实测帧耗时/内存数据。`CMakeLists.txt` 含开发者本机路径与 Steamworks 依赖，能否在当前环境构建未验证。
- **未精读的大文件**：`effect.cpp`(2999)、`fx_*`(约 3000+)、`gui_builder.cpp`(5392)、`gui_elem.cpp`(3393)、`scripted_ui.cpp`(1397)、`body.cpp`(1083)、`position.cpp`(1374) 只做分段/检索；`effect.cpp` 里各效果的具体数值与边界未逐条核实。
- **未审服务器/Steam 代码**：`server/*.php`、`steam_ugc.cpp`、`file_sharing.cpp` 只读头文件与关键调用点；上传校验、鉴权、数据库表（`tables_alpha19.sql`）未分析。
- **git 历史缺失**：仓库只有 1 个压缩提交，无法验证哪些设计是“演化/被否/重构”的产物；`Remove after alpha 27`、`Save version 8104` 等只能说明存在版本化迭代，不能给出时间线。
- **付费数据缺失**：`data/` 不在仓库，地图布局/贴图/音乐总数与最终内容平衡无法评估；`data_free` 的统计仅代表开源部分。
- **推断项**：如 `getGameSpeed` 与 `Intervalometer` 配合下“每秒可见时间单位”的换算、`Collective` 与 `Level` 之间“领地重建成本随地图尺寸”的量级、`TaskMap::getClosestTask` 的最坏复杂度上界，均为基于代码的 `[推断]`，未经 profiling 验证。
- **文档不一致**：`README.md` 的编译说明过期；`Sectors::getDisjoint` 的 `lastNeighbor` 等细节逻辑只做了静态阅读；`test.cpp` 有被注释的用例，`testAll()` 实际通过率未运行确认。
- **数据文件抽样为主**：`creatures.txt`/`enemies.txt`/`items.txt`/`furniture.txt` 只读了开头与典型条目；`grep -c '^"'` 的计数是顶层定义数，不等于继承后实际可生成条目数。

## 15. 架构自测：十个必须能回答的问题

**(1) 入口到第一帧模拟的完整调用链？**
`main()` → `keeperMain(flags)`（`main.cpp:254`）：解析命令行/数据目录（`main.cpp:283-290`）、`Random.init(int(time(nullptr)))`（`main.cpp:354`）、`Renderer` 构造并 `initOpenGL`（`renderer.cpp:700-718`）、`GuiFactory/TileSet/WindowView` 创建（`main.cpp:505-533`）、`MainLoop` 构造（`main.cpp:525-527`）→ `MainLoop::start(true)`（`main_loop.cpp:1001`）：播放开场视频、创建 vanilla 内容、用 `view->scriptedUI("main_menu", …)` 循环；用户点“play” → `loadOrNewGame()`（`main_loop.cpp:1390`）→ 读档 `loadGame()` 或 `prepareCampaign()`（`main_loop.cpp:449`：`createContentFactory` → `CampaignBuilder::prepareCampaign` → `prepareCampaignModels` → `Game::campaignGame`，`game.cpp:156`）→ `playGame(std::move(game), true, false)`（`main_loop.cpp:273`）：`game->initialize(...)` → `game->initializeModels(meter)`（`game.cpp:354`，对非当前模型先跑 `updateModel`）→ `while(1)` 中首次 `game->update(step, now+20ms)`（`game.cpp:388`）→ `Game::tick(GlobalTime)`（首次 `lastTick` 为空时设为当前 `currentTime` 再 `tick`）→ `updateModel(currentModel, …)` → `Model::update` 从 `TimeQueue` 取首个生物并 `while totalTime > lastTick` 补 `Model::tick` → 生物 `makeMove()` → 帧尾 `view->refreshView()` → `WindowView::refreshScreen` → `MapGui::render` → `Renderer::drawAndClearBuffer`。

**(2) 一次 tick/step 的状态变化顺序与系统依赖？**
`Game::tick`（`game.cpp:462-485`）：(a) 处理到期的 `turnEvents`（上报 `campaignStarted`/`turn`）；(b) `updateSunlightMovement()`：`SunlightInfo` 状态变化 → 每模型 `updateSunlightMovement()`（清受阳光影响的 `sectors`）→ `PlayerControl::onSunlightVisibilityChanged()`；(c) 对每个 `isVillainActive` 的 `Collective` 调 `update(col->getModel() == getCurrentModel())`：`updateTeamExperience()` → 升级 Keeper 视图 → `control->update(currentlyActive)` →（player 且 `hasImmigrantion`）`immigration->update()`；(d) `considerAllianceAttack()`。`Model::tick`（`model.cpp:143-163`）：全部 `Creature::tick()`（永久 Buff 入列、命匣、私敌过期、`vision->update`、`equipment->tick`、`tickCompanions`、按 `ENUM_ALL(LastingEffect)` 超时/`tick`、`processBuffs`、`updateViewObject`、`Body::tick`、坐骑 tick）→ 全部 `Level::tick()`（`tickingSquares` → `tickingFurniture`（概率缓存）→ `burningFurniture` → `addedWildlife` 过滤与 1/50 生成 → 上层 Z 层 ROOF 补全）→ 全部 `Collective::tick()`（边界、叛乱、守卫、晋升、`control->tick`、`zones/taskMap` tick、警告/敌人位置/抓取/装备的抽样、`updateConstructions`、工坊 `updateState`、自动机、坐骑分配）→ 重建 `territory` 表 → `externalEnemies->update()` → `stairNavigation.clear()`。依赖：生物先于 Level（时限效果可改格子/死亡）；Collective 在 Level 后（可用本 tick 变化的格子）；领地重建最后（用本 tick 的 claim）。

**(3) 新增元素/物种/建筑/物品/事件要改哪些文件、走什么注册或数据流程？**
- **新物种/NPC**：在 `data_free/game_config/creatures.txt` 加 `"ID" {…}`（`viewId`、`body`、`attr`、`permanentEffects`、`aiType`、`spellSchools/spells`、`inventory`、`maxLevelIncrease` 等；可用 `inherit`/`Def` 宏，`creatures.txt:1-120`），并确保 `viewId` 在 `tiles.txt` 定义、所需 `CreatureId`/`SpellId`/`Item` 存在（`KeyVerifier` 在加载后校验）；若放进某村庄/敌人组，改 `enemies.txt` 或 `immigration.txt`/`keeper_creatures.txt`/`build_menu` 引用；若需新 AI 模板则改 `MonsterAIFactory`（C++）。
- **新建筑/家具**：`furniture.txt` 加定义（层、`tickType`、`usageType`、`storageIds`、`maxTraining`、`workshopSpeedBoost` 等），在 `build_menu.txt` 加 `BuildInfo`（成本/前置科技/高亮），必要在 `technology.txt` 加科技，在 `furniture_lists.txt`/`item_lists.txt` 引用；`data_free/game_config/workshops_menu.txt`/`workshop_info.txt` 决定工坊产出。若要让仆从使用，把家具类型映射进 `MinionActivity`（`minion_activity.cpp` 的 `MinionActivities` 构造，`minion_activity.cpp:196-220`）并可能新增 `MinionActivity` 枚举值（`minion_activity.h:8-42`）与 `CollectiveConfig::getActivityInfo` 分支。
- **新物品**：`items.txt`（`ItemAttributes`）、`item_lists.txt`（生成列表/概率），可选 `equipment_groups.txt`、`workshops_menu.txt` 的 `WorkshopItemCfg`（`cost/work/tech/requireIngredient`）。
- **新法术/Buff**：`spells.txt`（`effect` 直接写 Effect DSL，`cooldown`/`range`/`targetSelf`，`upgrade` 成链）、`buffs.txt`（`startEffect/tickEffect/endEffect`）、`spell_schools.txt`/`attributes.txt`（新属性需 `attrInfo`，`isAttackAttr` 决定是否参与 `getBestAttack`）。
- **新事件/效果/触发器（改 C++）**：事件加到 `game_event.h` 的 `VARIANT_TYPES_LIST`（如 `X(NewEvent, 24)`，`game_event.h:143-172`），在产生处 `game->addEvent(EventInfo::NewEvent{...})`，在 `Collective::onEvent`/`PlayerControl::onEvent` 等 `visit` 中处理；效果加到 `effect_type.h` 的 `EFFECT_TYPES_LIST`（`effect_type.h:435-543`）并实现结构体、`effect.cpp` 的 `apply` 与 `serialize`；触发器加到 `attack_trigger.h` 的 `ATTACK_TRIGGERS_LIST`（`attack_trigger.h:41-55`）并在 `VillageBehaviour::getTriggerValue` 加分支。新增后运行 `check_serial.sh` 校验 `SERIAL/HASH`。

**(4) 典型智能体从感知到行动/完成任务的完整决策链？**
`Creature::tick()` 中 `vision->update(this, time)` 更新视野类型/夜视（`creature.cpp:1411`、`vision.cpp:18-27`）→ `makeMove()` 再 `vision->update` 后调控制器（`creature.cpp:588-608`）→ `MonsterAI::makeMove()` 调各 `Behaviour::getMove()`（`monster_ai.cpp:1224-1262`）→ 仆从进入 `ByCollective::getMove()` 首命链（装备→战斗→骑乘→跟队长→priorityTask→警报→normalTask→新装备任务→新标准任务，`monster_ai.cpp:1081-1096`）→ `TaskMap::getClosestTask` 选任务（距离/优先级/可达/冷却，`task_map.cpp:64-123`）或 `MinionActivities::generate` 新生成（`minion_activity.cpp:261`）→ `Task::getMove`/`Creature::moveTowards` 触发 `LevelShortestPath` 寻路（`shortest_path.cpp:259`）→ `CreatureAction::perform` 执行 → `spendTime()` 推进时间（`creature.cpp:390`）→ 完成时 `Collective::onEvent`（如 `FurnitureRemoved`/`CreatureKilled`）或任务回调 `TaskCallback::onConstructed` 更新 `ConstructionMap`/资源/士气/触发器等 → `Level::placeCreature/setFurniture` 置 `renderUpdates`。

**(5) 实体如何存储、索引、查找、销毁？**
存储：`PCreature`（`OwnerPointer<Creature>`）由 `TimeQueue::creatures`（`time_queue.cpp:38-41`）与 `Level::creatures`/`Collective::creatures` 等分别持有引用；`Creature` 有 `UniqueEntity<Id>`（`unique_entity.h`）。索引：`Level::creatureIds: EntitySet<Creature>`、`bucketMap: CreatureBucketMap`（矩形范围）；`TimeQueue::timeMap`（ID→ExtendedTime）；`Collective::byTrait`（`MinionTrait`→列表）与 `EntityMap<Creature, CurrentActivity>`；`TaskMap::taskByCreature/creatureByTask`；`Square::creature` 指针（格→生物）。查找：`Position::getCreature()` 走 `Square`；`Creature::getVisibleEnemies/getVisibleCreatures` 以 `(moveCounter, LevelId)` 缓存（`creature.h:451-453`）；`Game::getPlayerCreatures` 等为向量查找。销毁：`Creature::dieWithAttacker`（`creature.cpp:2033-2090`）→ 掉落/尸体/事件/部落回调 → `getLevel()->killCreature(this)` → `Level::eraseCreature`（`creatures.removeElement`, `unplaceCreature`, `creatureIds.erase`，`level.cpp:428-432`）→ `Model::killCreature` 把 `PCreature` 从 `TimeQueue` 移除（`time_queue.cpp:174-185`）并 `landCreature` 到 `cemetery`，或存入 `deadCreatures`（`model.cpp:359-366`）；`setController(DoNothingController)` 防止悬挂控制。`UniqueEntity::Id` 冲突通过 `offsetForSerialization` 在退休模型上处理。

**(6) 寻路/空间查询怎么做、复杂度与缓存？**
寻路：`LevelShortestPath` → `ShortestPath` 从目标出发的 A*（二叉堆 `priority_queue`，每次弹出最小 `dist+length`）；`entryFun` 用 `Sectors` 做 O(1) 不可达剪枝、`getNavigationCost` 编码改造代价；`lengthFun` 是加权启发式（`2*min(dist8+0.01*distD, 到传送门距离和)`）；`mult != 0` 时先限定 `revShortestLimit=15` 再反向搜索并裁剪 `margin=15`；`DistanceTable` 版本号 O(1) 清零；`Creature::shortestPath` 缓存路径，`getNextMove` 弹栈式推进并在目标变化/`shortestPath.clear()` 时重算。空间查询：`bucketMap`（分桶矩形查询）、`Territory`（`PositionSet` + 扩展半径缓存）、`Sectors::getWholeSector/getLargest`、`PositionMap`（按 `LevelId` 的 `Table<heap_optional<T>>`）、`Level::getClosestLanding`（多源 BFS）。视野：`FieldOfView` 每观察点 61×61 bitset + `visibleTiles` 缓存，O(1) 查询，格子变化时失效周围 30 格内可见该格的缓存。复杂度：A* 最坏 O(V log V)，但因扇区/边界裁剪通常远小；`TaskMap::getClosestTask` 是 O(任务数 × 可达性检查)；`Sectors::remove` 最坏 O(扇区大小)。

**(7) 世界如何生成、随机性/种子如何管理？**
生成：`CampaignBuilder::prepareCampaign` 用 `getTerrain`（`LayoutGenerator` 生成世界地图 token：`blocked`/`viewId`/`BiomeId`）→ `Campaign(terrain, type, worldName, getExpIncrease(options))` → 选玩家起点 → `placeVillains` 分层放反派/盟友/退休站点 → 用户菜单重掷/调选项 → `CampaignSetup`。站点模型在 `MainLoop::prepareCampaignModels`（`main_loop.cpp:1284-1343`）中构建：`ModelBuilder::campaignSiteModel(...)`（`model_builder.cpp`）调 `LevelMaker::topLevel`/`getFullZLevel`/`upLevel` 等生成 `Level`；地表管线顺序见 §3.1；地下用 `getFullZLevel` → `underground()`（洞穴 `UniformBlob`、河/湖、水生物）→ 定居点/资源；Z 层由 `zlevels.txt` 与 `resources.txt` 按深度选择。随机性：全局 `RandomGen Random`（`util.h:888`），`main.cpp:354` 用 `int(time(nullptr))` 播种；生成过程中 `RandomLocations`、`MakerQueue`、`LayoutGenerator` 直接使用全局 `Random`；失败通过 `LevelGenException`/`failGen()` 传播，`Connector`/`Place` 内部有重试上限（`Connector` 30 次、`Place` 100000 次）；`--worldgen_test N` 可批量统计生成失败率（`main.cpp:369-379`）。`UpLevelMaker` 复用 `ground->mountainLevel` 保持上下层地形一致。

**(8) 存档/读档/版本迁移覆盖哪些状态、如何一致？**
覆盖：`Game` 的 `models/models表/visited/localTime/baseModel/villainsByType/collectives/statistics/campaign/players/turnEvents/sunlightTimeOffset/allianceAttackPossible/contentFactory/enemyAggressionLevel/…`（`game.h:138-181`、`game.cpp:52-68`）；每个 `Model` 的全部 `levels/collectives/timeQueue/deadCreatures/currentTime/lastTick/stairNavigation/eventGenerator/externalEnemies/portals`（`model.cpp:66-72`）；每个 `Level` 的 `squares/landingSquares/tickingSquares/creatures/fieldOfView/sunlight/bucketMap/lightAmount/unavailable/swarmMaps/territory/furniture/covered/name/depth/wildlife/addedWildlife/mainDungeon`（`level.cpp:53-90`），**不存**派生数据 `renderUpdates`、`visibility`（加载重建）、`sectors`（`mutable` 非序列化，加载时建 `WALK`）、`navigationCostCache/distanceTable`；`Collective` 全部字段（`collective.cpp:59-72`）与 `Task`/`TaskMap`/`Workshops`/`Immigration`/`Technology` 等；`Creature` 的属性/装备/Buff/队伍/控制器栈/随从/生平等（`creature.h:360-480`）；`ContentFactory` 整个数据注册表与 `PrettyInputArchive` 解析出的内容（存档携带内容，支持退休模型/Mod）。一致性：加载后 `Level::serialize` 重建 `WALK` sectors 与 `updateTickingFurniture()`（`level.cpp:79-84`）；`FieldOfView::serialize` 重建 `visibility`（`field_of_view.cpp:22-26`）；`Game::serialize` 刷新 `sunlightInfo`（`game.cpp:63-64`）；`TaskMap::serialize` 合并/重建活动索引（`task_map.cpp:16-34`）；`Game::initializeModels` 为每个模型补 `localTime` 并预热 sectors。迁移：`CEREAL_CLASS_VERSION` + `serialize` 内 `version` 分支（`game.cpp:56-60`、`level.cpp:61-64`）+ `isCompatible` 主版本窗口 + `check_serial.sh` 门禁。**不一致点**：`Random` 状态不入档；`renderUpdates` 不存（加载后为全 `true` 可接受）；`FieldOfView::visibility` 首次查询懒重建；`TribeId::switchForSerialization` 在退休模型加载时做全局 ID 映射。

**(9) 最大性能瓶颈在哪、作者用什么手段解决（证据）？**
候选瓶颈（按证据）：(a) 任务/AI 调度——`TaskMap::getClosestTask` 线性扫描 + 逐任务可达性检查（`task_map.cpp:64-123`），`MonsterAI::makeMove` 每生物每回合重新评分；作者用权重剪枝（`monster_ai.cpp:1234-1240`）、`getClosestTask` 的 priority 快速路径与 `canTransfer` 距离 ≤6 的局部抢夺、`TaskMap::tick` 维护 `canPerformByAnyone` 分组来缓解，但没有空间索引。(b) 地图变更——`Position::updateConnectivity` 对所有 `MovementType` 全量 `Sectors::add/remove`（`position.cpp:1062-1077`），每次拆墙/架桥/气体跨阈值；作者用“按需生成 sectors”减少剖面数，且 `Sectors` 用 `short` + 并查集避免全图重算。(c) 寻路——全图 A* 不可承受，采用误差启发式、反向 15 步、边距 15 裁剪、传送门项与 `DirtyTable` O(1) 重置（`shortest_path.cpp:31,56-57,283-300`），注释明确“suboptimal, but faster”。(d) 渲染——每帧重绘全部屏幕格太贵，采用 `ViewIndex` 每格缓存 + `needsRenderUpdate` + 1 秒兜底刷新（`map_gui.cpp:1550-1556`）+ 按纹理批处理 `deferredSprites`（`renderer.cpp:32-93`）。(e) 单线程——模拟完全单线程，靠 `Game::updateModel` 的 20ms 截止时间（`main_loop.cpp:322`、`game.cpp:440`）与 `step` 上限 1 保帧；`PROFILE/PROFILE_BLOCK`（`profiler.h`）与 `MEASURE` 用于定位；(f) 分配压力——`Model::tick` 每 tick 取 `getAllCreatures()` 返回的新 `vector`（`time_queue.cpp:187-189`）、`Level::getAllPositions()` 每次新建 `vector`（`level.cpp:561-566`），没有对象池；作者用稀疏格与版本号表减少重置成本，但没有解决每 tick 临时容器分配。

**(10) 若要在该项目加“上帝权力/新玩法”，最小侵入扩展点在哪？**
- **零 C++ 改动**：新增 Effect 组合进现有数据——在 `buffs.txt`/`spells.txt`/`furniture.txt`/`tile_gas_types.txt` 里写 `Chain/Area/Filter/Chance/Summon/Lasting/IncreaseAttr/Message` 等组合（`effect_type.h:435-543`）；新物品/家具/生物走 `.txt`（`content_factory.cpp:329-470`）；新触发器数值走 `enemies.txt`/`campaign_villains.txt` 的 `VillageBehaviour` 字段（`village_behaviour.h:18-33`）；新随机布局走 `random_layouts.txt` 并挂到 `biome`/`world_maps`。
- **小 C++ 改动**：加一个 `UserInputId` 分支到 `PlayerControl::processInput`（`player_control.cpp:2667-…`、`user_input.h`）并复用 `WindowView` 的 `debugOptions` 快捷键（`window_view.cpp:1117-1134` 的 `APPLY_EFFECT/CREATE_ITEM/SUMMON_ENEMY/CHEAT_ATTRIBUTES` 已是现成“神力通道”）；加一个 `Effect` 变体到 `EFFECT_TYPES_LIST`（`effect_type.h:435-543`）；加一个 `GameEvent` 到 `game_event.h:143-172`；加一个 `MinionActivity`/`MinionActivityMap` 映射；加一个 `Task` 工厂到 `task.h:52-135` 并在 `MinionActivities::generate` 分派；在 `Game::tick`（`game.cpp:462-485`）加全局周期系统，在 `Game::updateInput`/`PlayerControl::processInput` 加按键与面板回调（`scripted_ui` 在 `data_free/ui/*.txt` 加按钮、在 `Game::exitAction` 式代码里注入回调）。
- **不建议**：直接在 `Creature::dieWithAttacker`/`Level::placeCreature`/`PlayerControl::getViewIndex` 里堆规则——这些是耦合热点（§7.4）。若要“上帝视角但可撤销/可回放”，还需先把 `Random` 入档并把全局静态暂存表改为可实例化对象（§8.1、§12.1）。

## 16. 补充深读：生物属性、成长、装备、技能与身体系统

> 本章补充 §4 未展开的“数值链”，回答“一只生物从数据定义到战力如何被计算与成长”。

### 16.1 属性与技能：`AttrType` 字符串 + `CreatureAttributes` 稀疏映射

- `CreatureAttributes` 的核心是 `HashMap<AttrType, int> attr`（基础值）、`HashMap<AttrType, double> expLevel`（训练/经验带来的等级）、`HashMap<AttrType, int> maxLevelIncrease`（可训练上限）与 `EnumMap<LastingEffect, int> permanentEffects` / `EnumMap<LastingEffect, GlobalTime> lastingEffects`（`creature_attributes.h:149-189`）。`AttrType` 是字符串类型（数据文件 `attributes.txt` 定义 `AttrInfo{name, viewId, adjective, absorptionCap, modifierVariation, wishedItemIncrease, isAttackAttr, meleeFX, help, bodyPartInjury, onAttackedEffect}`，`attr_info.h:9-23`），可被 mod 扩展；`isAttackAttr` 决定它是否参与 `getBestAttack` 的“最强攻击属性”扫描（`creature.cpp:2183-2195`）。
- `CreatureAttributes::getRawAttr(type)` = `attr[type] + (int)expLevel[type]`，且 `DEFENSE` 额外加上所有经验等级中的最大值（`creature_attributes.cpp:148-158`）。`increaseExpLevel(type, inc)` 先 `min(inc, maxLevelIncrease[type] - expLevel[type])` 截断，超过整数即触发升级、通知 `spellMap->onExpLevelReached`、播放升级音效与 `CIRCULAR_SPELL` 特效（`creature_attributes.cpp:176-180`、`creature.cpp:2163-2177`）；`isTrainingMaxedOut` 比较 `expLevel >= maxLevelIncrease`（`creature_attributes.cpp:181-183`）。训练家具通过 `Furniture::getMaxTraining()` 与 `Furniture.getMaxTraining(AttrType)` 限制每种属性可练到的等级，`Collective` 的 `TRAIN` 活动据此选择训练设施（`furniture.h:120-123`、`minion_activity.cpp`）。
- 与战斗属性叠加：`Creature::getAttrWithExp(type, combatExp, includeWeapon)` = `max(0, raw + getAttrBonus(type, raw, includeWeapon))`；`getRawAttr(type, combatExp)` 当 `maxLevelIncrease` 含该属性、或 `type == DEFENSE`、或 `ret > 0 && !fixedAttr.count(type)` 时 `ret += combatExp`（战斗经验等级直接加到多数属性、但 `fixedAttr` 固定的属性除外，`creature.cpp:1167-1214`）。`getAttrBonus`：`def = min(killTitles.size(), rawAttr)`（击杀头衔给等级加成，封顶为基础值）；遍历已装备物品，非武器或非近战攻击属性时加 `item->getModifier(type)`；若 `includeWeapon` 且第一把武器的近战攻击属性等于 `type`，再加武器修正；最后加 `LastingEffects::getAttrBonus(this, type)`（`creature.cpp:1153-1165`）。
- **特性（SpecialTrait / MinionTrait / LastingEffect / Buff）**：`SpecialTrait`（`special_trait.h/.cpp`）用于移民/随从的个体附加效果；`MinionTrait` 是阵营内身份；`LastingEffect` 是引擎硬编码 60 种；`BuffId` 是数据驱动 76 种（`buffs.txt`）。`Creature::getSpecialAttr(type, against)` 会把三类来源的“带谓词条件属性”相加：`attributes->specialAttr` 中 `(value, CreaturePredicate)` 对 `against` 位置成立者、已装备物品的 `specialModifiers`、以及 `buffs` 中的 `BuffInfo::specialAttr{attr, value, predicate}`（`creature.cpp:1180-1198`、`creature_attributes.h:120`、`buff_info.h:52`）。这是“对某某种族/状态加成”的数据化实现。
- **自动属性**：`CreatureAttributes::randomize()`（`creature_attributes.h:105`）用于冒险者/随机生成；`CATTR(c.name = …; c.speed = …;)` 函数式构造宏（`creature_attributes.h:49`）写单测与运行时临时属性。

### 16.2 经验、晋升与地下城等级（DungeonLevel）

- **战斗经验**：`updateCombatExperience(victim)` 仅在 `getBody().hasBrain(factory) && victim->attributes->grantsExperience` 时增长，`attackDiff = victim->highestAttackValueEver - highestAttackValueEver`（击杀更强敌人获得更多，但上下限由 `maxLevelGain=3.0/minLevelGain=0.02/equalLevelGain=0.5/maxLevelDiff=10` 夹住；`creature.cpp:1250-1263`）。注意 `highestAttackValueEver` 在 `Creature::tick` 里每 tick 用 `getBestAttackWithExp(factory, getCombatExperience(false,false)).value` 更新（`creature.cpp:1397`），它是“该生物曾经达到过的最大攻击值”，使经验曲线不随临时 Buff 抖动。
- **团队经验**：`Collective::updateTeamExperience()`（`collective.cpp:497-513`）每 tick 把所有成员 `teamExperience` 先清零，再按活跃队伍：若队内有 `BuffId("LEADERSHIP")` 者则**全队取该领袖经验**（`leadershipExp=true`），否则取队内最大值；`getCombatExperience(true, true)` 在 `leadershipExp` 时用领袖经验（`creature.cpp` `getCombatExperience`）。于是“领导力 Buff”把队伍拉到领袖水平，是训练/战斗经验分配的核心。
- **晋升（Promotion）**：数据在 `promotions.txt` → `ContentFactory::promotions: map<string, vector<PromotionInfo>>`，`PromotionInfo{Effect applied; TString name; ViewId viewId; optional<TStringId> message; optional<ScriptedUIId> descriptionUI}`（`promotion_info.h:6-16`）；生物由 `attributes->promotionGroup` 指定可晋升组（`creature_attributes.h:127-130`），`promotionCost` 控制消耗。`PlayerControl::processInput` 的 `CREATURE_PROMOTE` 分支取出 `factory->promotions.at(group)[index]`，`c->addPromotion(promotion)` 并把 `collective->getDungeonLevel().consumedPromotions += promotionCost`（`player_control.cpp:2918-2931`）；`fillPromotions` 计算 `canAdvance = c->getPromotions().size() < attributes->maxPromotions && dungeonLevel.numPromotionsAvailable() > 0` 与 `availablePromotions = int(0.001 + numPromotionsAvailable()/promotionCost)`（`player_control.cpp:588-601`）。`DungeonLevel`（`dungeon_level.h:6-25`、`dungeon_level.cpp`）以 `level/consumedLevels/consumedPromotions/progress` 记录“击杀反派/波次获得的等级点数”：`ALLY→3`、`MINOR/NONE→1.5`、`LESSER→6`、`RETIRED/MAIN→12`，升级所需进度 `2*level+1`，`numResearchAvailable = level - consumedLevels`、`numPromotionsAvailable = level - consumedPromotions`；`Collective::update` 中 `leader->upgradeViewId(getKeeperUpgradeLevel(dungeonLevel.level))` 按 dungeonLevel 升级 Keeper 外观（`collective.cpp:515-525`）。晋升带来的具体能力来自 `Effect applied`（可能是 `IncreaseAttr/AddBodyPart/AddIntrinsicAttack/Lasting/…`）。
- **随从/召唤**：`CreatureAttributes::companions: vector<CompanionInfo>`（`summonFreq`、`count`、`creatures`、`statsBase`、`spawnAway`、`getsKillCredit`、`hostile`），`Creature::tickCompanions` 每 tick 以 `Random.chance(summonFreq)` 补足数量（`creature.cpp:1512-1545`）；`statsBase` 非空时用主人对应属性同步随从的 `DEFENSE` 与所有 `isAttackAttr` 属性。死亡/退休时随从进入 `CompanionGroup` 并在 `Game::transferCreature` 时递归跟随（`game.cpp:532-548`）。

### 16.3 装备、前缀与符文（Item / Equipment / ItemUpgrade）

- **槽位**：`EquipmentSlot` 11 个（WEAPON、RANGED_WEAPON、SHIELD、HELMET、GLOVES、BODY_ARMOR、BOOTS、AMULET、RINGS、PRAYER_BOOK、DEVOTIONAL_ITEMS，`equipment_slot.h:5-17`）。`Equipment` 内部 `Inventory inventory` + `EnumMap<EquipmentSlot, vector<Item*>> items` + `vector<Item*> equipped`（`equipment.h:45-56`）；`getMaxItems(slot, creature)` 与 `canEquip` 做槽位/体型/特殊限制；`addItem/equip/unequip/removeItems` 维护 `equipped` 列表与重量。
- **物品修正**：`Creature::getAttrBonus` 遍历 `equipment->getAllEquipped()` 取 `item->getModifier(type)`（`creature.cpp:1156-1163`）；`getBestAttackWithExp` 在 `AttrType` 上取最大 `getAttrWithExp(a, combatExp)`；`getFirstWeapon()` 与 `getEquipedViewId()` 决定渲染的武器图层（`creature.cpp:1847-1889` 的 `updateViewObject`）。
- **前缀（Prefix）与符文（Runes）**：`Workshops::Type::addWork` 生成物品时若 `prefix` 存在则 `ret->applyPrefix(*prefix, factory)`，并 `ret->upgrade(std::move(product.runes), factory)`（`workshops.cpp:120-126`）。`ItemUpgradeInfo{ItemUpgradeType type; HeapAllocated<ItemPrefix> prefix; optional<pair<string,double>> diminishModifier}`（`item_upgrade_info.h:25-35`），`ItemUpgradeType` 有 `WEAPON/ARMOR/BALSAM/BODY_PART/RANGED_WEAPON/AUTOMATONS_UPPER/AUTOMATONS_LOWER`（`item_upgrade_info.h:5-13`）。`WorkshopItem` 的 `upgradeType/maxUpgrades/requiresUpgrades` 与 `WorkshopQueuedItem.runes` 把“宝石/符文镶嵌”做成了生产队列的一部分（`workshop_item.h:30-56`）。`MinionEquipment` 负责“哪件装备归哪个仆从、自动分配与锁定”，`ByCollective::equipOwnedItems` 只穿 `isOwner` 的装备（`monster_ai.cpp:895-907`）；`Collective::tick` 每 40 tick 重建归属并丢弃不可用装备（`collective.cpp:653-658`）。
- **怪物自带攻击**：`Body::addIntrinsicAttack(BodyPart, IntrinsicAttack)` / `Body::initializeIntrinsicAttack(factory)` 把爪/牙/喙/吐息等作为“部位攻击”参与 `getBestAttack`（`body.h:47-53`、`item_type.h:16-24` 的 `legs/claws/beak/fangs/spellHit`）；`getMaxSimultaneousWeapons()` 与 `getRandomWeapons()` 让多武器生物按 `MULTI_WEAPON` 属性随机多段攻击（`creature.h:213-218`）。

### 16.4 身体、伤势与尸体

- **身体模型**：`Body` 由 `bool humanoid`、`BodyMaterialId material`、`BodySize{SMALL,MEDIUM,LARGE,HUGE}`、每部位数量 `EnumMap<BodyPart,int> bodyParts`（部位：HEAD/TORSO/ARM/WING/LEG/BACK，`body_part.h:5-12`）、受伤/失去部位表与整体 `health ∈ [0,1]` 等构成（`body.h:29-120`）。`BodyMaterial`（`body_materials.txt`）决定 `intrinsicallyAffected/immuneTo/canLoseBodyParts/losingHeadsMeansDeath/undead/flamable/hasBrain/healthType/deathDescription/bodyPartItem` 等（`body_material.h:12-24`）。
- **伤害落点**：`Body::takeDamage(attack, creature, damage)`（`body.cpp:781-815`）：先 `bleed(creature, damage)` 扣整体生命（若 `hasAnyHealth`；`LEADER` 受伤会发 `EventInfo::LeaderWounded`，`body.cpp:890-899`）；再 `getBodyPart(factory)` 按概率/伤害挑部位，`isPartDamaged` 命中则 `youHit` 并 `injureBodyPart(creature, part, CUT/BITE && bodyPartCanBeDropped)`；若致命则 `dieWithAttacker` 返回 `KILLED`，否则给 `BuffId("BLEEDING")` 50 回合并把 `health` 下限抬到 0.1（防止部位伤直接判死，`body.cpp:790-802`）；未命中部位时按 `health<=0` 判死、`<0.5` 重创提示。`injureBodyPart`（`body.cpp:374-415`）在 `drop` 时对 LEG/ARM/WING 记 `StatId::CHOPPED_LIMB`、HEAD 记 `CHOPPED_HEAD`，掉落部位物品（若 `abomination_upgrades` 且 FLESH 可带升级），部分生物 `looseBodyPart` 致死；失去 HEAD 加 `BLIND`、LEG 加 `COLLAPSED`、WING 移除 `FLYING`，并 `dropUnsupportedEquipment()`；非 drop 时 `injureBodyPart(part, factory)` 递增受伤计数。`Body::tick` 每秒检查 `fallsApartDueToLostBodyParts`（`body.cpp:835-842`）；`getBodyPartHealth()` = `1 - min(20, gone) / min(20, total)`（`body.cpp:844-851`），用于没有整体血量（如 SPIRIT / 骷髅）时的血条显示（`updateViewObject`）。
- **尸体**：`generateCorpse(factory, game, instantlyRotten)` 在 `dieWithAttacker` 里掉落（`creature.cpp:2050-2054`），`Body::getCorpseItems` 决定尸体携带的部位物品与腐烂（`body.cpp:560`）；`Body::bleed(creature, amount)` 用于 `captureDamage`（抓俘虏时先扣血，`creature.cpp:1724-1743`），打死/抓捕后 `Creature::captureDamage` 根据 `isInstantPrisoner` 决定直接改部落或 `STUNNED 300_visible` 并 `heal(1.0)`。`Body::getBadAdjectives` 把 `WOUNDED`、各部位 `INJURED_BODY_PART`/`LOST_BODY_PART` 汇入生物描述（`body.cpp:818-833`）。

## 17. 补充深读：动画、特效、音频、本地化、选项与构建细节

### 17.1 动画与特效

- 动画：`data/.../images/animations` 目录由 `Renderer::setAnimationsDirectory/loadAnimations()` 加载为 `EnumMap<AnimationId, optional<AnimationInfo{Texture tex; int numFrames}>>`（`renderer.h:121-125`、`main.cpp:65-68`）；`drawAnimation(id, pos, state, squareSize, dir, color)` 按 `state` 选帧（`renderer.cpp:443-452`）；`MapGui::addAnimation` 维护 `PAnimation` 列表并在 `renderAnimations()` 中按 `currentTimeGame` 绘制（`map_gui.h:50-52`、`map_gui.cpp:989-1006`）；`Creature::addFX(const FXInfo&)` 通过 `EventInfo::FX` 事件把特效广播给监听者（`creature.cpp:654-658`）。
- 特效：`fx_defs.h` 定义粒子/发射器/曲线（`fx_curve.h`、`fx_defs.h`），`fx_factory.cpp`（1914 行）数据化地构造各类法术/命中/环境特效；`FXManager` 单例管理粒子系统；`FXRenderer` 用 `orderedBlendFBO/orderedAddFBO/blendFBO/addFBO` 两套 framebuffer 做有序/无序、混合/叠加（`fx_renderer.h:17-30`、`framebuffer.h`）。美术贴图在付费目录 `data/images/particles`，不存在时 `fxManager` 为空、`MapGui::fxesAvailable()` 返回假（`main.cpp:511-518`、`map_gui.cpp:505-507`）。[推断] 免费版的 ASCII 模式与付费版差异主要体现在此与 `tileSet` 贴图（`-free_mode` 使 `tilesPresent=false`，`main.cpp:285`）。

### 17.2 音频与音乐

- `Sound{id, optional<Position> position, pitch=1.0, volume=1.0}`（`sound.h:6-27`）可带位置；`Position::addSound` 把声音入队到当前视图（`WindowView::addSound` 推入 `soundQueue`，`window_view.cpp:1181`）；`SoundLibrary` 按 `SoundId` 管理 `Sound` 资源，由 `AudioDevice`（OpenAL，独立线程 + `recursive_mutex`/`atomic`）播放（`audio_device.cpp:30-85`、`main.cpp:461-474`）。音乐由 `Jukebox` 按 `MusicType`（MAIN/PEACEFUL/DESERT/SNOW/BATTLE/NIGHT/ADV_BATTLE/ADV_PEACEFUL，`main.cpp:76-113`）切换，`MainLoop::playGame` 在 `gameTime > lastMusicUpdate` 时调用 `jukebox->setType(game->getCurrentMusic(), true)`（`main_loop.cpp:333-336`、`music.h:22-50`）；`PlayerControl::tick` 在 `notifiedAttacks.empty()` 时 `setDefaultMusic()`（`player_control.cpp:3849-3885`、`game.cpp:570-576`）。`playVideo(path)` 用 `theoraplay` 播开场 `.ogv`（`main_loop.cpp:1003`）。

### 17.3 本地化与选项

- `Translations`（`translations.h:10-36`）从 `data_free/game_config/translations` 与各 mod 目录加载语言文件（`loadFromDir`、`setCurrentMods`），以 `HashMap<string, HashMap<TStringId, TranslationInfo{primary, tags, otherForms}>>` 存储；`TString`/`TSentence`/`TStringId` 在 `t_string.h` 中实现“文本 id + 参数/复数/性别形式”，`TString::enableExportingStrings` 在 `--export_translatable_strings` 时导出待翻译字符串（`main.cpp:186-190`）。`--translate_sentences` 可用外部文件批量翻译 `sentences.txt`（`main.cpp:412-436`）。`Options` 用 `EnumMap<OptionId, Value>` 存 `int/double/string/vector<string>`，默认值表在 `options.cpp:24-66`；每个 `OptionId` 有名称/描述/取值/触发器的 switch（`options.cpp:70-160`），`addTrigger` 允许音量等变化即时回调（`main.cpp:470-474`）。`KeybindingMap` 从 `data_free/default_keybindings.txt` 与用户文件加载 `HashMap<Keybinding, SDL_Keysym>`，并提供手柄映射（`steam_input`、`controller_*.vdf`）与按键图标显示（`keybinding_map.h:12-34`）。

### 17.4 构建、数据目录与发布形态

- 构建：`CMakeLists.txt` 找 SDL2/SDL2_image/OpenGL/Threads/CURL/ZLIB/OpenAL/Vorbis/Ogg/VorbisFile/Theora；`file(GLOB SOURCES "*.cpp" "extern/*.cpp")` 一次性编译根目录全部 `.cpp`（`CMakeLists.txt:69-71`），因此**文件名不能重复且新增 `.cpp` 无需改构建脚本**；调试构建生成 `stdafx.h.gch` 预编译头（`CMakeLists.txt:98-112`）；`check_serial.sh` 作为自定义命令依赖（`:57-67`）；`gen_version.sh` 生成 `version.h`（`:47-55`）；`RELEASE` 宏影响 `#ifdef RELEASE` 分支（如 `main.cpp` 的 `ifndef RELEASE` 日志/控制台、`collective.cpp` 的调试分支、`campaign_builder.cpp` 的 `minMainVillains` 在 RELEASE 为 1、非 RELEASE 为 0）。`Makefile` 为 clang++ 主路径，`Makefile-steam` 链接 Steamworks，`Makefile-win` 为 MinGW/Windows，`mac/` 为 Xcode 工程。`extern/` 提供 `cereal`、`lodepng`（仅截图编码，`renderer.cpp:1027`）、`cxxopts.h`、`ProgramOptions.h`、`variant.hpp`、`optional.h`、`expected.hpp` 与 `variant_serialize.h`。
- 数据目录：`DATA_DIR` 默认 `.`（`main.cpp:62-64`），运行时分为 `data_free/`（随源码 GPL 发布：`game_config/`、`ui/`、`images/`、`glyphs.txt`、`credits.txt` 等）与 `data/`（付费：贴图、音乐、音效、动画、粒子、intro.ogv、额外地图布局）；`-free_mode` 或 `data/` 不存在时 `tilesPresent=false`，走 ASCII 字体渲染（`main.cpp:285`、`MainLoop::considerFreeVersionText`）。`appconfig.txt` 与 `appconfig-dev.txt` 决定 `upload_url/save_version/mod_version/steamworks/debug_options`（`main.cpp:218-240`）。`--user_dir` 或 `USER_DIR` 指定用户目录（存档、`options`、`keybindings`、`mods/`、`unlocks.txt`、`installId.txt`、`highscores`、`sokoban_state.txt`，`main.cpp:291-313`）。
- 平台：支持 Windows/Linux/macOS；`steaminput`/`controller_*.vdf` 做手柄；`isChristmas()/isHalloween()` 依据系统日期在特定节日追加装饰/敌人（`clock.cpp:42-53`）；`--monkey`（`Renderer::startMonkey`）是自动随机点击的冒烟测试模式。
