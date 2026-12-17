# Agent Note: 退休地牢与持久化世界站点（单机游戏的异步 UGC 世界）

Status: implemented

## Problem

KeeperRL 是单人、离线可玩的商业游戏，但开发者希望玩家之间能互相“拜访/征服”对方经营出的地牢，并让每次通关在世界上留下痕迹。若服务器托管实时模拟，成本与作弊风险都不可控；若只预生成静态敌人地牢，玩家的建筑/仆从/领地又毫无意义。需要一个“把本地模拟状态冻结成可分发文件，再在另一局游戏里原样复活”的机制。

## Decision

核心机制是把一个已“退休”的模型做成可序列化、可上传、可在别人战役里加载的站点。

- **退休转换**：`Game::prepareSiteRetirement()`（`game.cpp:270-322`）在玩家选择退休时：对除 `baseModel` 外的所有站点调用 `Model::discardForRetirement()`（锁住序列化并清空 `deadCreatures`，`model.cpp:76-80`）；把玩家 `playerCollective` 的 `villainType` 从 `PLAYER` 改为 `RETIRED`，并用 `VillageControl::create()` 替换控制权，注入一个硬编码 `VillageBehaviour`：`minPopulation=24`、`minTeamSize=5`、触发器 `RoomTrigger{THRONE, 0.0003}`、`SelfVictims`、`StolenItems`、攻击行为 `KillLeader`、赎金 `(0.8, 500..700)`；随后 `playerCollective->retire()`、把训练 `SPELL_DAMAGE` 家具的中点设为领地中心、逐个生物 `c->retire()`、清空 `playerControl`，把跨模型的生物 `transferCreature` 回各自模型，最后 `mainModel->prepareForRetirement()`；`Model::prepareForRetirement()` 让所有生物 `clearInfoForRetiring()`、清空 `externalEnemies`、逐层 `Level::prepareForRetirement()`（`model.cpp:81-90`）。`UniqueEntity<Item>::offsetForSerialization(Random.getLL())` / `Creature` 同法设置随机偏移，避免再次加载时 ID 冲突（`game.cpp:319-321`）。
- **只存主模型**：`MainLoop::saveUI()` 对 `GameSaveType::RETIRED_SITE` 走 `saveMainModel()`：把 `RetiredModelInfoWithReference{game->getMainModel().giveMeSharedPointer(), game->getContentFactory()}` 写入 `.sit` 文件（`.kep/.sit/.cam/.war/.aut` 后缀见 `main_loop.cpp:101-108`），文件是 `ogzstream`（zlib gzip）+ `cereal::BinaryOutputArchive`，头部依次写 `saveVersion`、显示名、`SavedGameInfo`（`main_loop.cpp:160-189`、`parse_game.h:10-11`）。对非敌方站点还会回调 `uploadFile()` → `FileSharing::uploadSite()` 上传（`main_loop.cpp:215-241`）。
- **兼容窗口**：`MainLoop::isCompatible()` 只接受 `loadedVersion > 2 && loadedVersion <= saveVersion && loadedVersion / 100 == saveVersion / 100`（`main_loop.cpp:96-98`），即同主版本内的存档才被列出/加载；加载退休站点还要求 `version >= 8101`（`main_loop.cpp:1306-1313`）。
- **在新战役中复活**：`MainLoop::prepareCampaignModels()` 先下载缺失的退休站点，然后对地图每个 site：若是本地 `RetiredInfo` 则 `loadRetiredModelFromFile()` 反序列化成 `PModel` 并 `factories.push_back(std::move(info->factory))`；若失败则 `campaign.removeDweller(v)` 并把该站点留空；若是敌方 villain 且本地存在匹配 `RetiredEnemyInfo` 的 `.sit`，直接复用该模型并删除文件（`main_loop.cpp:1284-1343`）。`CampaignBuilder::placeVillains()` 把 `RetiredGames::getActiveGames()` 作为 `Campaign::RetiredInfo` 插入 `endGameVillains`，放在距玩家较远的位置（`campaign_builder.cpp:201-235`）。
- **模型隔离与合并**：加载出的退休模型自带 `ContentFactory`；`MainLoop::getBaseModel()` 建立主世界时将 `factories` 逐个 `contentFactory.merge()` 合并（`content_factory.cpp:475-492`、`main_loop.cpp:484-485`），`getTilePathsForAllMods()` 为所有已安装 mod 汇总贴图定义（`main_loop.cpp:427-448`）。读取文件时 `MainLoop::loadFromFile()` 在非 `SINGLE_THREAD` 模式下用 `try/catch` 把损坏存档降级为 `none`（`main_loop.cpp:115-132`）。

## Alternatives considered

- **云端实时托管地牢（服务器跑模拟）** — 可做到真正的多人在线征服；但开发者是单人团队，服务器成本、版本同步与作弊/审核都不可控。冻结模型 + 文件交换把服务器变成纯文件/元数据中转（`server/` 下只有 PHP 上传与榜单脚本）。
- **只保存统计快照、加载时用程序重新生成地牢** — 省存储、跨版本更稳；但玩家精心布局的家具、仆从装备、领地范围全部丢失，也失去了“遗迹”感。项目选择连同 `ContentFactory` 一起序列化，代价是存档体积大、版本兼容脆弱。
- **用独立脚本语言描述退休地牢** — 可跨版本迁移但需要重写整个模拟状态导出层；当前 `prepareSiteRetirement` 直接把活对象转成 `VillageControl` 的形式成本最低。

## Consequences

- **收益**：服务器只搬文件即可实现 UGC 持久世界；退休模型复用了全部现有 AI/触发器/战斗代码；`GAME_EVENTS` 埋点与 `retiredLoaded` 事件可度量加载次数（`game.cpp` 的 `considerRetiredLoadedEvent`）。
- **代价与已知上限**：兼容性由 `saveVersion` 主版本号硬切，每个 Alpha 更新大概率丢弃旧退休地牢（`appconfig.txt` 中 `save_version = 8104`、`mod_version = Alpha37` 为手工维护）；`TribeId::switchForSerialization` 是加载退休模型前“全局切换一个部落 ID”的 hack（`tribe.h:64-67`、`main_loop.cpp:160-168`），说明序列化边界并不干净；退休行为写死在 C++（`game.cpp:288-300`）而非数据表，mod 无法定制“玩家退休后 AI 会怎么打”。
