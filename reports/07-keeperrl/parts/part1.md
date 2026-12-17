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
