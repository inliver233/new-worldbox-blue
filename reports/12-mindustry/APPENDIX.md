# 12-mindustry 附录（APPENDIX）

> 对应主报告 `reports/12-mindustry/REPORT.md`。所有锚点基于 `repos/12-mindustry` commit `19a0f40d44514f4802a8b79770456e7e32e34da0`。

## A. 核心数据结构字段表

### A1. `EntityGroup<T>`（`core/src/mindustry/entities/EntityGroup.java:18-35`）

| 字段 | 类型 | 语义 | 布局/容器说明 |
|---|---|---|---|
| `lastId` | `static int` | 全局实体 ID 分配器；≥ `Integer.MAX_VALUE-2` 回绕 | 静态，跨组共享 |
| `array` | `final Seq<T>` | 组内实体引用数组 | `new Seq<>(false, 32, type)`：连续引用数组、初始容量 32 |
| `intersectArray` | `final Seq<T>` | `intersect(x,y,w,h)` 返回缓冲 | 复用，避免每次查询分配 |
| `tree` | `QuadTree<T>`（可空） | 空间索引 | 仅 `spatial=true` 的组创建 |
| `map` | `IntMap<T>`（可空） | ID → 实体 | 仅 `mapping=true` 的组创建 |
| `indexer` | `EntityIndexer` | 生成代码回调，交换位置时同步 `index__<group>` | 函数式接口 |
| `index` | `int` | 当前迭代下标；`removeIndex` 时 `if(index>=position) index--` | 保证遍历中删除安全 |
| `fixedCounter/timeCounter/lastTimeAccess` | `double/float/long` | `fixedUpdate` 的内部时钟 | 默认未启用 |
| `timeRuns` | `Seq<DelayRun>` | 该组独立的延迟任务队列 | `fixedUpdate` 临时替换 `Time.runs` |

### A2. `BuildingComp`（`core/src/mindustry/entities/comp/BuildingComp.java:56-108, 274-282`）

| 字段 | 类型 | 语义 | 备注 |
|---|---|---|---|
| `tile` / `block` | `Tile` / `Block` | 所属瓦片与方块定义 | `transient`，不序列化 |
| `proximity` | `Seq<Building>` | 4/8 邻接可交互方块 | `new Seq<>(true, 6, Building.class)`，初始 6 |
| `power/items/liquids` | `@Nullable PowerModule/ItemModule/LiquidModule` | 可选能力模块 | 无该能力时为 `null` 节省内存 |
| `efficiency` | `float` | 实际效率（所有必选消耗者效率最小值；不可工作时 0） | `transient`，存档/同步量化成 `byte/255` |
| `optionalEfficiency` | `float` | 可选消耗者（增强剂）效率 | 同上 |
| `potentialEfficiency` | `float` | 若 `shouldConsume()` 为真时的效率 | 用于 UI 显示“缺料停机”状态 |
| `shouldConsumePower` | `boolean` | 非电力消耗是否满足（决定是否计入电网需求） | `updateConsumption` 第一遍设置 |
| `enabled` | `boolean` | 是否启用 | 存档 version≥1 持久化 |
| `lastDisabler` | `Building`（可空） | 最近禁用者 | 存档 `bit 1<<5` |
| `sleeping/sleepTime` | `boolean/float` | 空闲计时，≥60 帧移出组 | `transient` |
| `timeScale/timeScaleDuration` | `float` | 单建筑倍速与剩余时间 | 存档 `bit 1<<4` |
| `cdump/dumpAccum` | `int/float` | 物品/液体倒出轮转状态 | 存取时写 |
| `rotation` | `int` | 朝向 0..3 | 与 `health` 合写进 `writeBase` |
| `visibleFlags` | `long` | 每队 1 bit 的可见标记（仅 64 队） | `transient`，`TODO` 注“不支持服务器” |
| `wasVisible/wasDamaged/indexerBuildIndex/indexerBuildTypeIndex` | 各类 | 渲染/AI 索引缓存 | 仅本地 |

### A3. `Tile`（`core/src/mindustry/world/Tile.java:34-45`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `data, floorData, overlayData` | `byte` | 楼层/覆盖/方块的 1 字节额外数据；注释建议“楼层只读写自己类别，但必要时可重叠” |
| `extraData` | `int` | 4 字节扩展数据，利用 Java 对象 8 字节对齐空隙 |
| `build` | `Building`（可空） | 该格的建筑实体；多方块只中心格持有真实实体 |
| `x, y` | `short` | 坐标（地图边长上限 32767） |
| `block` | `Block` | 墙/建筑层，空为 `Blocks.air` |
| `floor / overlay` | `Floor` | 地面层 / 覆盖层（矿石、苔藓等） |
| `changing` | `boolean` | 重入保护 |

### A4. `Flowfield`（`core/src/mindustry/ai/Pathfinder.java:610-640`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `team` / `cost` | `Team` / `PathCost` | 归属队伍与代价函数 |
| `weights` | `int[]` | 每格当前（或计算中）代价，长度 `width*height` |
| `searches` | `short[]` | 搜索代数戳（`short` 省内存；`path.search` 与 `weights[newPos]` 配合增量重算） |
| `completeWeights` | `int[]` | 已完成的稳定副本，主线程读取 |
| `resolution` | `final int` | 缩放倍数（默认 1；2 表示两格当一格） |
| `width, height` | `final int` | `ceil(wwidth/resolution)` 等 |
| `frontier` | `PathfindQueue` | 前沿最小堆（`int` 索引 + `float` 权重） |
| `targets` | `IntSeq` | 目标格集合（代价 0），读取/更新需 `synchronized` |
| `dirty / search / initialized` | `boolean/int/boolean` | 状态标记 |
| `lastRefreshTime / refreshRate` | `long/float` | 可选周期刷新 |

### A5. `TeamData`（`core/src/mindustry/game/Teams.java:270-320`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `team` | `Team` | 所属队伍 |
| `cores` | `final Seq<CoreBuild>` | 存活核心列表 |
| `units` / `players` / `buildings` | `Seq<Unit>` / `Seq<Player>` / `Seq<Building>` | 每帧重算的成员缓存 |
| `unitsByType` | `@Nullable Seq<Unit>[]` | 按 `UnitType.id` 索引的单位组（逻辑块 `UnitBind` 用） |
| `plans` | `Queue<BlockPlan>` | 幽灵重建计划队列（结构被摧毁时自动排队） |
| `buildAi / rtsAi` | `@Nullable BaseBuilderAI / RtsAI` | 敌方 AI，惰性创建 |
| `coreEnemies` | `Team[]` | 有核心或出生点的敌对队伍 |
| `lastCore` | `CoreBuild` | 最近的/最后的中心 |
| `unitCap` / `typeCounts` | `int` / `int[]` | 单位上限与按类型计数（动态扩容） |
| `hasCore/cores/units/...` | 方法 | 便捷查询 |

### A6. `Rules` 字段分组（`core/src/mindustry/game/Rules.java:25-165`，节选）

| 组 | 字段示例 | 默认/说明 |
|---|---|---|
| 模式开关 | `waves, pvp, pvpAutoPause, attackMode, editor, canGameOver, fog, lighting` | 布尔 |
| 波次 | `waveSpacing=2*Time.toMinutes, initialWaveSpacing=0, winWave=0, waitEnemies, waveTimer, waveSending` | 间隔以 tick 计 |
| 建造 | `infiniteResources, instantBuild, buildCostMultiplier=1, buildSpeedMultiplier=1, ghostBlocks=true, placeRangeCheck, derelictRepair=true, cleanupDeadTeams=true` | 倍率/开关 |
| 战斗倍率 | `blockHealthMultiplier=1, blockDamageMultiplier=1, unitDamageMultiplier=1, unitHealthMultiplier=1, unitBuildSpeedMultiplier=1, unitCostMultiplier=1, unitMineSpeedMultiplier=1, unitCrashDamageMultiplier=1, reactorExplosions` | 浮点 |
| AI | `buildAi, rtsAi, prebuildAi, unitCap=0, disableUnitCap, unitCapVariable=true, unitFactoryActivationDelay=0` | 敌方 AI 开关 |
| 逻辑 | `logicUnitControl=true, logicUnitBuild=true, logicUnitDeconstruct=false, worldProcessorPlayerLink=true, allowEditWorldProcessors=false, disableWorldProcessors=false` | 权限 |
| 环境/地图限制 | `env=defaultEnv, limitMapArea, limitX/Y/Width/Height, staticFog, dropZoneRadius=300, enemyCoreBuildRadius=400` | 环境与边界 |
| 内容白名单 | `blockWhitelist, unitWhitelist, bannedBlocks, bannedUnits, researched` | 集合 |
| 时间 | `unitActivationDelay`（方法）、`objectiveTimerMultiplier=1` | — |

### A7. 其他关键小结构

- `PowerModule`（`core/src/mindustry/world/modules/PowerModule.java:7-37`）：`float status`、`boolean init`、`PowerGraph graph`、`IntSeq links`。
- `ItemModule`（`core/src/mindustry/world/modules/ItemModule.java:14-29`）：`protected int[] items`（长度 = `content.items().size`）、`int total`、`int takeRotation`、`@Nullable WindowedMean[] flow`；静态共享 `cacheFlow/cacheSums/displayFlow/cacheBits/flowTimer`。
- `LiquidModule`（`core/src/mindustry/world/modules/LiquidModule.java:14-36`）：`float[] liquids`、`Liquid current`、`flow`；静态 `flowWindowSize=6`。
- `BuildPlan`（`core/src/mindustry/entities/units/BuildPlan.java`）：`x,y,rotation,block,breaking,config,progress,initialized,stuck,animScale` 等；`BlockPlan` 为其简化版（`x,y,rotation,block,config,removed`）。
- `Schematic.Stile`（`core/src/mindustry/game/Schematic.java:120-140`）：`Block block`、`short x,y`、`Object config`、`byte rotation`。
- `NetConnection`（`core/src/mindustry/net/NetConnection.java:13-37`）：`address, uuid, usid, player, kicked, connectTime, lastReceivedClientSnapshot, lastReceivedClientTime, rejectedRequests, chatRate, packetRate, localEntities, hasConnected, hasBegunConnecting, determiningAssets, receivingAssets, hasDisconnected, viewX/Y/Width/Height`。

## B. 关键常量与参数表

| 常量/参数 | 值 | 定义位置 | 用途/说明 |
|---|---|---|---|
| `tilesize` | `8` | `Vars.java:135` | 1 瓦片 = 8 世界像素 |
| `maxDeltaClient/maxDeltaServer` | `4f` | `Vars.java:181` | `Time.delta` 上限（防低帧率跳步） |
| `maxTcpSize` | `1100` | `Vars.java:171` | 分块流的单块上限 |
| `turnDuration` | `2 * Time.toMinutes`（=7200 tick=120 秒） | `Vars.java:127` | 战役宏观回合周期 |
| `baseInvasionChance` | `1f / 100f` | `Vars.java:129` | 每回合入侵基础概率 |
| `invasionGracePeriod` | `20` | `Vars.java:131` | 占领后免入侵的“分钟数”门槛 |
| `unitCollisionRadiusScale` | `0.6f` | `Vars.java:121` | 单位碰撞半径 = `hitSize * 0.6` |
| `maxPlayerPreviewPlans` | `1000` | `Vars.java:107` | 单个玩家预览计划上限 |
| `maxSchematicSize` | `64` | `Vars.java:189` | 蓝图最大边长 |
| `maxSnapshotSize` | `800`（字节） | `NetServer.java:40` | 快照切包阈值（压缩后高于 UDP 安全线） |
| `blockSyncTime / healthSyncTime / planPreviewSyncTime` | `6s / 0.5s / 0.5s` | `NetServer.java:41-44` | 方块状态/血量/计划预览同步周期 |
| `correctDist` | `tilesize * 14f` = 112 | `NetServer.java:53` | 严格模式位置纠偏阈值 |
| `maxMove` 系数 | `elapsed/1000 * 60 * maxSpeed * 1.1`，`elapsed ≤ 1500ms` | `NetServer.java:848-851` | 客户端位置最大允许位移 |
| 快照健康打包上限 | `healthSeq.size * 4 >= 800` | `NetServer.java:1365` | 血量批量包大小 |
| 计划预览分块 | `chunkSize = 900 / 12 = 75` | `NetServer.java:1402`；`NetClient.java` 同 | 每包约 75 条建造计划 |
| `entitySnapshotTimeout` | `1000 * 20` ms | `NetClient.java:40` | 20 秒无 UDP 快照断开 |
| `dataTimeout` | `60 * 30` s | `NetClient.java:41` | 连接阶段总超时 |
| 客户端上调节奏 | `playerSyncTime=66ms, planSyncTime=0.5s, pingTime=1s` | `NetClient.java:43-45` | 输入快照约 15Hz |
| `maxSyncedPlans` / 计划 config 总长 | `20` / `500` | `TypeIO.java:69, 596-604` | 防包体溢出 |
| `maxArraySize / maxByteArraySize` | `1000 / 40_000` | `TypeIO.java:69` | 序列化数组尺寸 |
| LZ4 压缩阈值 | `length < 36 || StreamChunk` 不压 | `ArcNetProvider.java:570` | 小包直发 |
| `Flowfield` 缓存维数 | `[256][maxCosts=8][maxFields=10]` | `Pathfinder.java:38, 52, 98, 217` | 队伍×代价×目标类型 |
| `Pathfinder` 刷新/线程参数 | `refreshIntervalMs=100`, `updateFPS=30`（`updateInterval=33`）, `maxUpdate=12ms` | `Pathfinder.java:29, 82, 111` | 后台预算寻路 |
| `Pathfinder` 代价常量 | ground: 1 基础 + 近固 2 + 近液 2 + 血×3；hover: `health*5` 等 | `Pathfinder.java:60-92` | 流场代价 |
| `ControlPathfinder` 簇与线程 | `clusterSize=12`, `updateFPS=30`, `updateInterval=33ms`, `invalidateCheckInterval=1000ms`, `maxUpdate=12ms` | `ControlPathfinder.java:82-88` | HPA* 参数 |
| `ControlPathfinder` 代价 | `wallImpassableCap=1_000_000`, `solidCap=7000`, 近固 6, 近液 8, 深水 6000, 伤害 50, 腿近深 8, 腿近固 3 | `ControlPathfinder.java:26-62` | 代价整型权重 |
| `EntityGroup` 初始容量 | `32` | `EntityGroup.java:51` | 组数组初始 |
| `BuildingComp.timeToSleep` | `60f`（1 秒） | `BuildingComp.java:56` | 空闲休眠阈值 |
| `BuildingComp.recentDamageTime` | `60f * 5f` = 300 | `BuildingComp.java:56` | 近期受损窗口 |
| 方块效率量化 | `byte = clamp(eff)*255`；读取 `/255f` | `BuildingComp.java:211-212, 263-266` | 存档省空间 |
| 模块位掩码 | items=1, power=2, liquids=4, oldConsume=8, timeScale=16, lastDisabler=32 | `BuildingComp.java:274-282` | `readBase` 按位读 |
| `Conveyor` 参数 | `capacity=3`, `itemSpace=0.4f` | `Conveyor.java:27-29` | 归一化槽位 |
| `Router.speed` | `8f` | `Router.java:17` | 每物品节流 |
| `GenericCrafter.craftTime` | 默认 `80`（tick） | `GenericCrafter.java:41` | 合成周期 |
| `ItemModule` 流速 | `flowWindowSize=12`, `flowPollInterval=10`, `flowVisualRefreshInterval=15` | `ItemModule.java:17-21` | 窗口平均流速统计 |
| `LiquidModule` 流速 | `flowWindowSize=6` | `LiquidModule.java:19` | 同上 |
| `PowerGraph` 功率平衡窗口 | `WindowedMean(60)` | `PowerGraph.java:21` | 60 样本平滑 |
| `LogicBlock` 参数 | `instructionsPerTick=1`, `maxInstructionScale=5`, `maxInstructionsPerTick=40` | `LogicBlock.java:45-48` | 算力上限 |
| `LExecutor` 上限 | `maxInstructions=1000`, `maxGraphicsBuffer=256`, `maxDisplayBuffer=1024`, `maxTextBuffer=400` | `LExecutor.java:40-44` | 程序长度/缓冲上限 |
| `PhysicsProcess` | `layers=4`, `desktopIterations=mobileIterations=1`, `scl=1.25f` | `PhysicsProcess.java:19-25, 166` | 物理层与软化系数 |
| `FloorRenderer` | `chunksize=30`, `maxSprites=30*30*9`, `vertexSize=3`, `packPad=tilesize*8`, `dynamic=false` | `FloorRenderer.java:35-45` | 地块分块缓存 |
| `BlockRenderer` | `chunkSize=30`, `maxSpritesPerCacheTile=6`, `crackRegions=8`, `maxCrackSize=7`, `initialRequests=32*32` | `BlockRenderer.java:30-35` | 静态建筑缓存/裂纹 |
| 建筑缓存页容量 | `SpriteCache(16382 - (16382 % required), true)` | `BlockRenderer.java:184` | 尽量整页容纳块 |
| `LightRenderer.scaling` | `4` | `LightRenderer.java:17` | 光照 1/4 分辨率 |
| `BlockIndexer.quadrantSize` | `20` | `BlockIndexer.java:29` | 矿石象限 |
| `WaveSpawner` | `margin=0`, `coreMargin=tilesize*2`, `maxSteps=30`, 出生间隔 `spread=tilesize*2`, 出生后 `spawning` 121 tick 复位，出生效果 `unmoving 30f + invincible 60f` | `WaveSpawner.java:24, 84-95, 106, 225-226` | 波次生成 |
| `RtsAI` | `squadRadius=60`, `maxTargetsChecked=15`, `Interval(10)`、2 秒调度、7 秒核心刷兵 | `RtsAI.java:29-38, 77-88` | 敌方 RTS AI |
| `Universe` 自动存档 | `seconds % 10 == 1` | `Universe.java:80-83` | 每 10 秒保存 |
| `SaveIO` 头/版本 | `MSAV` + `int`；最新 `Save13` | `SaveIO.java:21-23` | 存档格式 |
| `Schematic` 上限 | `maxSchematicSize=64` | `Vars.java:189` | 蓝图尺寸 |
| `Team` 数量 | `256` | `Team.java:29` | 硬编码上界 |
| `Vars` 版本门槛 | `minModGameVersion=136`, `minJavaModGameVersion=154` | `Vars.java:53-55` | Mod 兼容版本 |
| `player.deathDelay` | `Player.deathDelay`（见 `PlayerComp`） | `NetServer.java:1025` | 重生延迟 |

## C. 核心算法伪代码 / 公式

### C1. 网络插值（`EntityIO.writeInterpolate`，`annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:207-231`）

```text
// 由 @SyncField 生成，每个同步 float 字段具有 last / target / current 三份
onSync(read):
    if lastUpdated != 0: updateSpacing = Time.timeSinceMillis(lastUpdated)
    lastUpdated = Time.millis()
    for each sync field f:
        f_last = f_current                  // 备份旧值
        f_target = read.f()                 // 新目标值
    afterSync()

interpolate():                              // 客户端非本地实体 / 服务端远端玩家
    if lastUpdated != 0 and updateSpacing != 0:
        dt = Time.timeSinceMillis(lastUpdated)
        alpha = min(dt / updateSpacing, 2.0)
        for each field:
            v = lerp(f_last, f_target, alpha)        // 或 slerp（角度）
            if clamped: v = clamp01(v)
            f_current = v
    else if lastUpdated != 0:
        f_current = f_target
```

### C2. 流场前沿扩展与查询（`Pathfinder.updateFrontier` 与 `getTargetTile`，`core/src/mindustry/ai/Pathfinder.java:382-437, 498-548`）

```text
// 后台线程：每次最多消耗 nsToRun 纳秒
updateFrontier(field, nsToRun):
    start = nanoTime()
    while field.frontier not empty and nanoTime()-start < nsToRun:
        tile = field.frontier.poll()               // 当前最小代价格（PathfindQueue 二叉堆）
        cost = field.weights[tile]
        if cost == impassable: continue
        for each neighbor n (4/8 方向, 视代价类型):
            otherCost = field.getCost(tiles, n)    // 来自压缩的 PathTile int[] 位图
            if otherCost == impassable: continue
            newCost = cost + otherCost
            if (field.weights[n] > newCost || field.searches[n] < field.search):
                field.weights[n] = newCost
                field.searches[n] = field.search
                field.frontier.add(n, newCost)
    // 前沿耗尽时：completeWeights = weights.clone(); dirty = false
// 主线程查询（O(邻居数)）
getTargetTile(tile, path, diagonals, avoidanceId):
    for each neighbor n (8 or 4):
        avoid = (avoidanceId<=0 || avoidance==null) ? 0 : avoidance[packed] > MAX-avoidanceId ? 1 : 0
        cost = path.completeWeights[n] + avoid
        if cost < best and avoid==0 and passable(n): best = n
    if best == none or (groundCost && currentDangerous && !tileDangerous): return tile
    return best
```

### C3. HPA* 控制寻路请求（`ControlPathfinder.getPathPosition`，`core/src/mindustry/ai/ControlPathfinder.java:1134-1212`）

```text
getPathPosition(unit, destination, mainDestination):
    costId = unit.type.pathCostId; cost = idToCost(costId)
    tileOn = unit.tileOn(); start = packArray(tileOn); dest = toTile(mainDestination)
    if !world.isInMapArea(dest): return {move=false, unreachable=true}
    request = unitRequests[unit]                    // 每单位一个请求缓存
    // 1) 直线可达性（raycast 结果按“上次位置/世界变更计数”缓存）
    if request==null || lastRaycastTile != pos || world.tileChanges != request.lastWorldUpdate:
        rayOk = within(destination, tilesize*2.5) ? !raycastRect(...) : !raycast(team,cost,start,dest)
        request.lastRaycastTile = pos; request.lastRaycastResult = rayOk; request.lastWorldUpdate = world.tileChanges
    if rayOk: return {move=true, dest=destination}    // 快路径
    // 2) 取目标字段：LongMap<FieldCache> fields，键 = FieldIndex.get(destPos, costId, team)
    fieldKey = FieldIndex.get(destPos, costId, team)
    field = fields.get(fieldKey) (try/catch 容错)
    if field == null: 提交到后台线程 recalculatePath(request) 并在旧缓存 oldCache 上退化跟随
    else: 沿 field 局部流场取下一步 dest 并 move=true
    // 1 秒失效检查：旧前沿完成后才 remove 并在后台重建；替换期间 oldCache 平滑
```

### C4. 电力图结算（`PowerGraph.update/distributePower`，`core/src/mindustry/world/blocks/power/PowerGraph.java:95-257`）

```text
update():
    if consumers.first().cheating(): set all power.status = 1; return
    needed   = Σ_{c in consumers, c.shouldConsumePower} c.block.consPower.requestedPower(c) * c.delta()
    produced = Σ_{p in producers} p.getPowerProduction() * p.delta()
    lastScaledPowerIn  = (produced + energyDelta) / Time.delta     // energyDelta 来自二极管等
    lastScaledPowerOut = needed / Time.delta
    balance.add((produced - needed + energyDelta) / Time.delta); energyDelta = 0
    if needed != produced:
        if needed > produced: produced += useBatteries(needed - produced)   // 按 stored 比例掉电
        else: produced -= chargeBatteries(produced - needed); charged = true // 按缺失比例充电
    coverage = (needed==0 && produced==0 && !charged && lastPowerStored==0) ? 0 : needed==0 ? 1 : min(1, produced/needed)
    for c in consumers:
        if c.consPower.buffered:
            c.power.status = clamp(c.power.status + requestedPower(c)*coverage*c.delta() / capacity)
        else if c.shouldConsumePower: c.power.status = coverage
        else: c.power.status = min(1, produced / (needed + usage*c.delta()))  // 预估“假如要开”
```

### C5. 两段式消耗效率（`BuildingComp.updateConsumption`，`core/src/mindustry/entities/comp/BuildingComp.java:1950-2011`）

```text
updateConsumption():
    if !block.hasConsumers || cheating():
        potentialEfficiency = (enabled && productionValid()) ? 1 : 0
        efficiency = optionalEfficiency = shouldConsume() ? potentialEfficiency : 0
        shouldConsumePower = true; updateEfficiencyMultiplier(); return
    if !enabled: potentialEfficiency = efficiency = optionalEfficiency = 0; shouldConsumePower = false; return
    update = shouldConsume() && productionValid()
    minEff = 1; efficiency = optionalEfficiency = 1; shouldConsumePower = true
    for cons in block.nonOptionalConsumers:
        r = cons.efficiency(self())           // 各 Consume 子类返回 [0,1]
        if cons != consPower && r <= 1e-7: shouldConsumePower = false
        minEff = min(minEff, r)
    for cons in block.optionalConsumers: optionalEfficiency = min(optionalEfficiency, cons.efficiency(self()))
    efficiency = minEff; optionalEfficiency = min(optionalEfficiency, minEff); potentialEfficiency = efficiency
    if !update: efficiency = optionalEfficiency = 0
    updateEfficiencyMultiplier()              // 可再乘倍率（如超速/冷却液）
    if update && efficiency > 0:
        for cons in block.updateConsumers: cons.update(self())   // 真正扣料
```

### C6. 战役回合结算（`Universe.runTurn`，`core/src/mindustry/game/Universe.java:151-267`）

```text
runTurn():
    turn++
    newSecondsPassed = int(turnDuration / 60)          // 120
    for planet in content.planets() where 与当前星球同组:
        if legacyLaunchPads:
            for sector with base && !playing: sector.info.lastImported.clear()
            for sector with base && !playing && !attacked:
                if destination != null && destination.hasBase(): to.addItems(export.mean * newSecondsPassed); lastImported.add(...)
        for sector with base:
            if isAttacked(): minutesCaptured = 0  else  minutesCaptured += turnDuration / 60 / 60
            if !isAttacked():
                if !isBeingPlayed():
                    for each item: items += min(production.mean * newSecondsPassed, storageCapacity - items)
                    items.checkNegative(); saveInfo()
                if planet.campaignRules.sectorInvasion && minutesCaptured > invasionGracePeriod && hasSpawns:
                    count = near().count(hasEnemyBase && !hasBase && (preset==null || !preset.requireUnlock))
                    if count > 0 && chance(baseInvasionChance * (0.8 + (count-1)*0.3)):
                        waveMax = max(winWave, playing ? state.wave : info.wave) + random(2,4)*5
                        if isBeingPlayed(): state.rules.winWave = waveMax; waves=true; attackMode=false; planet.campaignRules.apply(...); if server: Call.setRules
                        else: info.winWave=waveMax; info.waves=true; info.attack=false; saveInfo()
                        Events.fire(SectorInvasionEvent(sector))
    Events.fire(TurnEvent()); save()
```

### C7. 传送带槽位推进（`Conveyor.ConveyorBuild.updateTile`，`core/src/mindustry/world/blocks/distribution/Conveyor.java:254-306`）

```text
updateTile():
    minitem = 1; mid = 0
    if len == 0 && timeScale == 1: clogHeat = 0; sleep(); return     // 空带休眠
    nextMax = aligned ? 1 - max(itemSpace - nextc.minitem, 0) : 1
    moved = speed * edelta()
    for i from len-1 down to 0:                    // 从最前面的物品开始
        nextpos = (i == len-1 ? 100 : ys[i+1]) - itemSpace
        ys[i] += clamp(nextpos - ys[i], 0, moved)
        ys[i] = min(ys[i], nextMax)
        if ys[i] >= 1 && pass(ids[i]):             // 到达出口且下一方块 acceptItem
            if aligned: nextc.xs[nextc.lastInserted] = xs[i]
            items.remove(ids[i], len - i); len = min(i, len)
        else: minitem = min(minitem, ys[i])
    noSleep()
```

## D. 端到端调用链（玩家放置一个方块，含网络/事件/存档落点）

1. **输入→本地计划**：客户端 `InputHandler/PlacementFragment` 根据 `player.selectedBlock/selectedRotation` 与光标位置生成 `BuildPlan`，在 `BuilderComp`（玩家单位）的 `plans` 队列中排队；`NetClient.sync()` 每 66ms 调 `Call.clientSnapshot(..., building, player.selectedBlock, selectedRotation, unit.plans, camera...)`（`core/src/mindustry/core/NetClient.java:760-781`）。
2. **服务端接收与校验**：`NetServer.clientSnapshot`（`core/src/mindustry/core/NetServer.java:755-903`）用 `admins.allowAction(player, ActionType.placeBlock, tile, ...)` 校验每条 `BuildPlan`，通过则 `player.unit().plans().addLast(req)`（`826-837`），不通过 `Call.removeQueueBlock(...)` 驳回（`832`）。
3. **单位建造循环**：服务端/本地主机在该玩家单位 `BuilderComp.update()` 中：`buildCounter += edelta()`，挑选范围内合法计划，校验 `Build.validPlaceIgnoreUnits` 与 `Build.checkNoUnitOverlap`、核心库存足够（`core/src/mindustry/entities/comp/BuilderComp.java:111-180`），调 `Call.beginPlace(self(), block, team, x, y, rotation, config)`（`173`）。
4. **世界变更**：生成的 `Call.beginPlace` 在服务端本地执行 `Build.beginPlace`（`@Remote(called = Loc.server)`，`core/src/mindustry/world/Build.java:70-160`）：再校验 `validPlace`，放 `ConstructBlock` 占位（`tile.setBlock(sub, team, rotation)`，`149`），`Events.fire(new BlockBuildBeginEvent(...))`（`157`）；随后 `ConstructBuild.updateTile` 按进度 `edelta` 推进，完成后 `ConstructBlock.constructFinish`（`core/src/mindustry/world/blocks/ConstructBlock.java:72`）→ `tile.setBlock(result, team, rotation, ...)`。
5. **瓦片事件广播**：`Tile.setBlock`（`core/src/mindustry/world/Tile.java:240-299`）→ `preChanged()` 发 `TilePreChangeEvent`（`BlockIndexer` 移除旧索引、`Pathfinder` 清邻居标志）→ `changeBuild()`（旧建筑 `remove()`、邻接 `updateProximity()`、新建筑 `init` 并 `add()` 进 `Groups.build`）→ `changed()` 发 `TileChangeEvent`（`BlockIndexer` 建索引、`Pathfinder.updateTile` 打包位图并 `needsRefresh`→100ms 后后台刷新流场、`ControlPathfinder.updateTile` 标脏簇、`BlockRenderer.recacheBuilding` 标脏渲染块、`FloorRenderer.recacheTile`）。
6. **同步到其他客户端**：`NetServer.sync()`（每 `snapshotInterval`）→ `writeBlockSnapshots()`/实体快照；新建筑若带 `BlockFlag.synced` 会在 6 秒周期方块快照中发出（`NetServer.java:1103-1128, 1347-1349`），血量改动走 `buildHealthUpdate` 0.5s 批量（`1351-1377`），实体（如炮塔）走 `entitySnapshot`（`1153-1176`）。
7. **表现层**：客户端 `Renderer.draw()`（`core/src/mindustry/core/Renderer.java:304-444`）→ `blocks.processBlocks()` 收集可见块并重缓存脏块 → `blocks.drawBlocks()` 用 `SpriteCache` 批量绘制（`BlockRenderer.java:667-706`）→ `Groups.draw.draw(Drawc::draw)` 绘制动态实体。
8. **存档落点**：之后保存时 `SaveVersion.writeMap` 的 blocks 网格写中心格 `out.b(tile.build.version()); tile.build.writeAll(out)`（`core/src/mindustry/io/SaveVersion.java:261-271`），`writeBase` 写 `health/rotation/team/version/enabled/moduleBitmask/各模块/效率`（`BuildingComp.java:185-218`），`ConstructBlock`/`LogicBlock` 等自定义 `write/read`（`LogicBlock.java:781, 857` 带 revision）；联机换图/新玩家加入时同一套写入代码经 `NetworkIO.writeWorld` 发送（`NetworkIO.java:63-71`）。
9. **拆除反向链**：`Call.beginBreak` → `Build.beginBreak`（`Build.java:24-67`）→ `ConstructBlock.deconstructFinish` → `Tile.setBlock(Blocks.air)` → `preChanged()` 中 `build.onRemoved(); removeFromProximity()` → `changeBuild()` 中 `build.remove()`（生成代码：从所有组移除、入 `freeQueue`）→ `changed()` 通知索引/渲染；若 `rules.ghostBlocks` 为真，`BlockDestroyEvent` 监听者会把该块 `addPlan(true)` 加入 `TeamData.plans` 以便自动重建（`Logic.java:41-51`）。

## E. 证据锚点索引（符号 + `路径:行号`，≥30 条）

| # | 符号 | 锚点 | 一句话证据 |
|---|---|---|---|
| 1 | `Logic.update()` | `core/src/mindustry/core/Logic.java:502-621` | 帧内主循环与暂停/客户端分支 |
| 2 | `Logic.updateEntities()` | `core/src/mindustry/core/Logic.java:464-500` | 帧内实体更新顺序 |
| 3 | `Logic.runWave()` | `core/src/mindustry/core/Logic.java:319-325` | 波次推进 |
| 4 | `Logic.play()` | `core/src/mindustry/core/Logic.java:269-297` | 开局初始物品/状态 |
| 5 | `ClientLauncher.update()` | `core/src/mindustry/ClientLauncher.java:226-283` | `asyncCore.begin/end` 包裹、帧率限制、PerfCounter |
| 6 | `Time.setDeltaProvider` | `core/src/mindustry/ClientLauncher.java:84-87` | delta 换算与钳制 |
| 7 | 模块注册顺序 | `core/src/mindustry/ClientLauncher.java:177-182` | logic→control→renderer→ui→netServer→netClient |
| 8 | `ServerLauncher.init()` | `server/src/mindustry/server/ServerLauncher.java:40-84` | 无头服务端装配 |
| 9 | `Vars.init()` | `core/src/mindustry/Vars.java:311-394` | 全局系统构造顺序 |
| 10 | `GameState.State` | `core/src/mindustry/core/GameState.java:119-121` | paused/playing/menu |
| 11 | `AsyncCore.begin/end` | `core/src/mindustry/async/AsyncCore.java:40-91` | 异步任务提交与等待 |
| 12 | `PhysicsProcess.begin()` | `core/src/mindustry/async/PhysicsProcess.java:52-120` | 四层物理与位移回写 |
| 13 | `PhysicsWorld.update()` | `core/src/mindustry/async/PhysicsProcess.java:186-251` | 四叉树圆碰撞推开 |
| 14 | `EntityGroup.removeIndex` | `core/src/mindustry/entities/EntityGroup.java:297-327` | O(1) 交换删除与游标修复 |
| 15 | `EntityGroup.fixedUpdate` | `core/src/mindustry/entities/EntityGroup.java:101-145` | 未被调用的固定步长能力 |
| 16 | `GroupDefs` | `core/src/mindustry/entities/GroupDefs.java:7-16` | 10 个全局实体组 |
| 17 | `@EntityDef/@Component/@Remote` | `annotations/src/main/java/mindustry/annotations/Annotations.java:57-114, 184-253` | 注解元语义 |
| 18 | `EntityProcess.process` | `annotations/src/main/java/mindustry/annotations/entity/EntityProcess.java:60-148, 231-430, 663-826` | 三轮生成实体/Groups/EntityMapping |
| 19 | `EntityIO.Revision` | `annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:327-351` | 历史字段表即版本 |
| 20 | `EntityIO.writeInterpolate` | `annotations/src/main/java/mindustry/annotations/entity/EntityIO.java:207-231` | `alpha=min(dt/spacing,2)` 插值公式 |
| 21 | `PosComp.x/y` | `core/src/mindustry/entities/comp/PosComp.java:14-20` | `@SyncField(true) @SyncLocal` |
| 22 | `SyncComp.update()` | `core/src/mindustry/entities/comp/SyncComp.java:34-41` | 何时插值/删除登记 |
| 23 | `BuildingComp.writeBase/readBase` | `core/src/mindustry/entities/comp/BuildingComp.java:185-282` | 模块位掩码 + 版本 0..4 |
| 24 | `BuildingComp.sleep/noSleep` | `core/src/mindustry/entities/comp/BuildingComp.java:655-672` | 60 帧空闲休眠 |
| 25 | `BuildingComp.updateConsumption` | `core/src/mindustry/entities/comp/BuildingComp.java:1950-2011` | 两级效率取最小 |
| 26 | `Tile.setBlock` | `core/src/mindustry/world/Tile.java:240-299` | 瓦片替换与多方块 |
| 27 | `Tile.preChanged/changed` | `core/src/mindustry/world/Tile.java:609-705` | 双事件广播 |
| 28 | `Build.beginPlace` | `core/src/mindustry/world/Build.java:70-160` | `@Remote(called=Loc.server)` 建造入口 |
| 29 | `Build.validPlaceIgnoreUnits` | `core/src/mindustry/world/Build.java:183-273` | 建造合法性全量校验 |
| 30 | `PowerGraph.update()` | `core/src/mindustry/world/blocks/power/PowerGraph.java:216-257` | 发电/用电/电池/覆盖 |
| 31 | `Conveyor.updateTile` | `core/src/mindustry/world/blocks/distribution/Conveyor.java:254-306` | 归一化槽位推进 |
| 32 | `Router.getTileTarget` | `core/src/mindustry/world/blocks/distribution/Router.java:103-134` | 按物品轮转出口 |
| 33 | `GenericCrafter.updateTile` | `core/src/mindustry/world/blocks/production/GenericCrafter.java:237-335` | 效率驱动进度/产物倒出 |
| 34 | `LogicBlock.updateTile` | `core/src/mindustry/world/blocks/logic/LogicBlock.java:481-571` | 算力累积与单步执行 |
| 35 | `LExecutor.runOnce` | `core/src/mindustry/logic/LExecutor.java:110-121` | 单指令执行与回绕 |
| 36 | `Pathfinder.run()` | `core/src/mindustry/ai/Pathfinder.java:324-355` | 后台 33ms 循环与 12ms 预算 |
| 37 | `Pathfinder.packTile` | `core/src/mindustry/ai/Pathfinder.java:221-278` | 压缩瓦片位图 |
| 38 | `ControlPathfinder.getPathPosition` | `core/src/mindustry/ai/ControlPathfinder.java:1134-1212` | 直线快路径 + 字段缓存 |
| 39 | `ControlPathfinder.fields` | `core/src/mindustry/ai/ControlPathfinder.java:126-130` | 跨线程使用 TODO 警示 |
| 40 | `PathfindQueue` | `core/src/mindustry/ai/PathfindQueue.java:10-88` | 原始数组二叉堆 |
| 41 | `BlockIndexer.flagMap` | `core/src/mindustry/ai/BlockIndexer.java:44-50, 314-321` | 按队伍×标志索引方块 |
| 42 | `WaveSpawner.spawnEnemies` | `core/src/mindustry/ai/WaveSpawner.java:62-109` | 波次生成与出生点 |
| 43 | `AIController.updateUnit` | `core/src/mindustry/entities/units/AIController.java:48-60` | AI 模板方法 |
| 44 | `CommandAI.commandQueue` | `core/src/mindustry/ai/types/CommandAI.java:24-50` | 命令队列/姿态/编队 |
| 45 | `UnitComp.update` | `core/src/mindustry/entities/comp/UnitComp.java:663-872` | 单位每帧逻辑与 AI 调用 |
| 46 | `Net.handleServerReceived` | `core/src/mindustry/net/Net.java:340-368` | 校验失败静默忽略 |
| 47 | `NetServer.clientSnapshot` | `core/src/mindustry/core/NetServer.java:755-903` | 输入/位置/计划校验 |
| 48 | `NetServer.sync()` | `core/src/mindustry/core/NetServer.java:1310-1423` | 状态/实体/方块/血量/计划快照周期 |
| 49 | `NetClient.readSyncEntity` | `core/src/mindustry/core/NetClient.java:523-557` | 客户端按 id 建/读实体 |
| 50 | `NetClient.stateSnapshot` | `core/src/mindustry/core/NetClient.java:614-655` | 写回波次/种子/核心物品 |
| 51 | `NetworkIO.writeWorld/loadWorld` | `core/src/mindustry/net/NetworkIO.java:30-118` | 世界流格式 |
| 52 | `ArcNetProvider.PacketSerializer` | `core/src/mindustry/net/ArcNetProvider.java:479-592` | 包 ID + LZ4 阈值 36 |
| 53 | `NetConnection.sendStream` | `core/src/mindustry/net/NetConnection.java:108-129` | StreamBegin + 1100 字节块 |
| 54 | `SaveIO header/versions` | `core/src/mindustry/io/SaveIO.java:21-33, 126-185` | MSAV 头 + Save1..13 派发 + 备份回退 |
| 55 | `SaveVersion.read/write` | `core/src/mindustry/io/SaveVersion.java:64-88` | 7 区段读写 |
| 56 | `SaveVersion.writeMap` | `core/src/mindustry/io/SaveVersion.java:213-290` | 游程压缩 + 中心格建筑 |
| 57 | `SaveVersion.readWorldEntities` | `core/src/mindustry/io/SaveVersion.java:495-531` | 跳过缺失实体/重复 ID 重分配 |
| 58 | `SaveVersion.readContentHeader` | `core/src/mindustry/io/SaveVersion.java:627-644` | 内容名字重映射 |
| 59 | `TypeIO.writeObject` | `core/src/mindustry/io/TypeIO.java:72-184` | 带类型字节的对象序列化 |
| 60 | `TypeIO.writeController/readController` | `core/src/mindustry/io/TypeIO.java:776-937` | 控制器类型码与历史分支 |
| 61 | `Universe.runTurn` | `core/src/mindustry/game/Universe.java:151-267` | 回合结算/入侵/保存 |
| 62 | `Sector.saveInfo/addItems` | `core/src/mindustry/type/Sector.java:101-103, 188-236` | 扇区 JSON 持久化与物品增删 |
| 63 | `Team.all` | `core/src/mindustry/game/Team.java:29-64` | 256 队与随机种子补偿 |
| 64 | `Schematics.writeBase64` | `core/src/mindustry/game/Schematics.java:454-458` | 蓝图文本编码 |
| 65 | `ContentLoader.getByID` | `core/src/mindustry/core/ContentLoader.java:242-259` | temporaryMapper 优先 |
| 66 | `Mods.loadContent` | `core/src/mindustry/mod/Mods.java:836-938` | Mod 内容加载顺序 |
| 67 | `ContentParser.parse` | `core/src/mindustry/mod/ContentParser.java:1023-1051` | JSON→Content 对象 |
| 68 | `DataPatcher` 自评 | `core/src/mindustry/mod/DataPatcher.java:31` | “awful / proof of concept” |
| 69 | `BlockRenderer.drawBlocks` | `core/src/mindustry/graphics/BlockRenderer.java:667-706` | SpriteCache 批量绘制 |
| 70 | `BlockRenderer.cacheChunk` | `core/src/mindustry/graphics/BlockRenderer.java:171-232` | 分块容量计算与缓存 |
| 71 | `FloorRenderer.cacheChunk` | `core/src/mindustry/graphics/FloorRenderer.java:264-330` | 30×30 ChunkMesh 缓存 |
| 72 | `LightRenderer.draw` | `core/src/mindustry/graphics/LightRenderer.java:190-226` | 1/4 分辨率 + Gl.max 加法 |
| 73 | `Layer` 常量 | `core/src/mindustry/graphics/Layer.java:1-112` | 全局 z 序 |
| 74 | `PlanetGenerator.generate` | `core/src/mindustry/maps/generators/PlanetGenerator.java:182-203` | 种子 = seedOffset+baseSeed；球面投影 |
| 75 | `BaseGenerator.generate` | `core/src/mindustry/maps/generators/BaseGenerator.java:47-100` | 社区蓝图按难度拼基地 |
| 76 | `Rules` 字段 | `core/src/mindustry/game/Rules.java:25-165` | 规则数据化 |
| 77 | `World.getDarkness` | `core/src/mindustry/core/World.java:484` | 战役黑暗度影响建造 |

## F. 术语 / 枚举速查

| 术语 | 含义 | 锚点 |
|---|---|---|
| `ContentType` | 内容大类枚举（item/block/bullet/liquid/status/unit/weather/sector/planet/team/unitCommand/unitStance；`*_UNUSED` 保留空位） | `core/src/mindustry/ctype/ContentType.java:10-25` |
| `BlockFlag` | 方块功能标签（如 `core/defense/factory/battery/drill/synced`），用于 `BlockIndexer` 按队伍索引 | `core/src/mindustry/world/meta/BlockFlag.java`；`BlockIndexer.java:44-47, 315-321` |
| `BlockGroup` | 方块 UI 分类（transportation/production/power/...） | `Block.java:252`；`Router.java:23` |
| `BuildingCacheLayer` | 建筑渲染缓存层：`under(Layer.block-0.5)`, `normal(Layer.block)` | `core/src/mindustry/graphics/BuildingCacheLayer.java:4-5` |
| `CacheLayer` | 地块渲染层顺序：water/mud/cryofluid/tar/slag/arkycite/space/normal/walls | `core/src/mindustry/graphics/CacheLayer.java:9-14` |
| `Consume` | 方块消耗者的抽象基类（item/liquid/power/payload 等） | `core/src/mindustry/world/consumers/Consume.java:8-62` |
| `Syncc` | 生成接口，表示带 `SyncComp` 的“可网络同步实体”；`Groups.sync` 为其集合 | `GroupDefs.java:13`；`NetServer.java:1158` |
| `Drawc` | 可绘制实体接口，`Groups.draw` 集合 | `GroupDefs.java:14`；`Renderer.java:433` |
| `Posc` / `Teamc` / `Healthc` / `Rotc` / `Velc` | 位置/队伍/生命/朝向/速度组件接口（编译生成） | `entities/comp/PosComp.java:15` 等 |
| `Hook`/`Trigger` | 每帧固定事件（`Trigger.update/beforeGameUpdate/afterGameUpdate/draw/...`） | `core/src/mindustry/game/EventType.java` |
| `MSAV` | 存档与地图统一文件头的 4 字节魔数 | `SaveIO.java:21` |
| `msch` | 蓝图（Schematic）文件扩展名 | `Vars.java:258` `schematicExtension` |
| `PlanetGrid` / `Ptile` | 星球球面测地网格与其瓦片；`Sector` 映射到 `Ptile` | `Planet.java:49-53`；`Sector.java:26-46` |
| `SectorRect` | 扇区在球面上的中心/半径/基向量，用于 `project(x,y)` 到 3D | `Sector.java:264-304` |
| `TurnEvent` / `SectorInvasionEvent` | 战役回合结束/扇区入侵事件 | `Universe.java:256, 264` |
| `Quantum`/None | （无此术语） | — |
| `LExecutor` / `LInstruction` / `LStatement` / `LogicIO` | 游戏内逻辑 VM / 运行期指令 / 文本语句 / 生成文本互转器 | `LExecutor.java:40-60`；`LogicStatementProcessor.java:13-60` |
| `LogicAI` | 让逻辑块控制单位的控制器 | `core/src/mindustry/ai/types/LogicAI.java`；`TypeIO.java:781-783, 849-861` |
| `UnitCommand` / `UnitStance` | 单位命令/姿态（数据内容，可被 Mod 添加） | `ContentType.java:17-25`；`CommandAI.java:37-47` |
| `Rule` 的 `cheating` | 队伍 `TeamRule` 是否“作弊”（无限资源等）导致电网直接满功率 | `PowerGraph.java:217-225`；`BuildingComp.java:1952` |
| `Value` 的 `ValidateException` | 服务端校验不通过时抛出，由 `Net.handleServerReceived` 忽略 | `net/ValidateException.java`；`Net.java:356-367` |
| `StreamBegin/StreamChunk/Streamable` | 分块流协议（世界/资产/纹理） | `Packets.java`；`Streamable.java`；`NetConnection.java:108-129` |
| `Rating`/`threat` | 扇区威胁值 0..1，按邻近敌方基地计算；显示 low/medium/high/extreme/eradication | `Sector.java:24, 39, 80-86`；`Planet.java:386-402` |
| `RtsAI` / `BaseBuilderAI` | 敌方阵营的 RTS 指挥与基地建造 AI（`Rules.rtsAi/buildAi` 开关） | `Logic.java:563-571`；`RtsAI.java:29-88` |

## G. 未验证项与待核验清单

1. **Arc 框架内部实现**：`Seq/IntMap/QuadTree/Events/Time/Net/ApplicationCore/Graphics` 等来自 `arc.*`（不在仓库）；本报告对其行为的描述基于调用方式与命名，属推断，未读 Arc 源码核验（例如 `Events.fire` 是否允许监听器在回调中注销、`QuadTree.fill` 的具体分配策略、`Interval.get` 的语义）。
2. **逻辑块的双端执行语义**：已确认 `LogicBlock.updateTile` 无 `net.client()` 守卫、多条有副作用的指令内有 `if(net.client()) return;`（`LExecutor.java:520, 1586, 1633, 1767, 2024, 2174`），但“是否所有副作用指令都有该守卫”“客户端逻辑块状态如何与服务器同步（变量值/显示）”未逐一核验，标 `[推断]`。
3. **`ConstructBlock`/`UnitFactory`/`UnitAssembler`/`Turret`/payload 与炮塔 AI**：仅读了 `Build`/`GenericCrafter`/`UnitComp` 等公共路径；未精读这些具体方块内部实现，报告中未对其算法下断言。
4. **性能数字**：所有阈值/预算来自源码常量，未做基准/剖析运行；`maxSnapshotSize=800` 是压缩前还是压缩后（源码注释说“snapshots are compressed, so the max snapshot size here is above the typical UDP safe limit”，指写缓冲大小，压缩后更小 `[推断]`）。
5. **确定性**：`NetClient.stateSnapshot` 注释承认种子同步不保证一致；未分析“在固定帧率、低延迟、无丢包”下客户端与服务端模拟是否会完全一致（理论上仍有浮点/顺序差异）。
6. **Mod/数据补丁的完整字段映射与兼容策略**：`ContentParser`(1496 行) 与 `DataPatcher`(920 行) 仅读入口与部分实现；未覆盖每种 `ContentType` 的 JSON 解析器与补丁操作码。
7. **渲染层**：`g3d` 星球渲染（`MultiPacker`、`GenericMesh`、`CubemapMesh` 等）、`FogRenderer`、`MinimapRenderer`、`Pixelator`、`Shaders` GLSL 源码未精读；`FloorRenderer` 只覆盖到缓存构建层，未逐行核对 `ChunkMesh` 的 GL 上传路径。
8. **移动端/主机平台**：Android/iOS 的后端与触摸输入未读；`OS.isIos` 的线程/线程池差异（`Net.java:40-42` 提到 iOS 限制 ping 线程池 32）只读到此一处。
9. **测试与工具**：`tests/` 10 个测试文件与 `tools/` 7 个工具类只看了文件名；未确认其断言覆盖范围。
10. **`tests` 与 `tools` 中的 `SchemaGenerator`/`ScriptMainGenerator`**：角色为按文件名推断，未读实现。
11. **版本历史**：本地为浅克隆单提交，无法核对各机制引入时间与作者演进意图；只能依据代码注释中的 TODO/issue 编号（如 `#12471`、`#11041`、`#12776`）。

## H. 补充数据结构与公式（增补）

### H1. `SpawnGroup` 字段表（`core/src/mindustry/game/SpawnGroup.java:20-64`）

| 字段 | 类型 | 默认 | 语义 |
|---|---|---|---|
| `type` | `UnitType` | `UnitTypes.dagger` | 生成的单位类型 |
| `end` / `begin` | `int` | `never = Integer.MAX_VALUE` / `0` | 生效波次范围闭区间 |
| `spacing` | `int` | `1` | 每隔几波生成一次（`spacing == 0` 时当 1 处理） |
| `max` | `int` | `40` | 单次生成数量上限 |
| `unitScaling` | `float` | `never` | 每经过多少波数量 +1；除以它后取整 |
| `shields` / `shieldScaling` | `float` | `0f` / `0f` | 初始护盾与每波护盾增量 |
| `unitAmount` | `int` | `1` | 初始数量（无缩放） |
| `spawn` | `int` | `-1` | 限定出生点打包坐标；-1 不限 |
| `payloads` | `@Nullable Seq<UnitType>` | `null` | 出生时携带的载荷单位 |
| `effect` | `@Nullable StatusEffect` | `null` | 出生时施加的永久状态效果（`unit.apply(effect, 999999f)`） |
| `items` | `@Nullable ItemStack` | `null` | 出生时携带物品 |
| `team` | `@Nullable Team` | `null` | 指定生成队伍；null 则用 `rules.waveTeam` |

数量公式（`SpawnGroup.getSpawned(int wave)`，`SpawnGroup.java:66-72`）：

```text
if spacing == 0: spacing = 1
if wave < begin or wave > end or (wave - begin) % spacing != 0: return 0
return min( unitAmount + (int)( ((wave - begin) / spacing) / unitScaling ), max )
getShield(wave) = max( shields + shieldScaling * (wave - begin), 0 )
```

### H2. `BuildPlan` / `ClientBuildPlans`（`core/src/mindustry/entities/units/BuildPlan.java:14-34`；`core/src/mindustry/io/TypeIO.java:1409-1417`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `x, y, rotation` | `int` | 目标格与朝向（放置计划会被 `block.planRotation(rotation)` 规范化） |
| `block` | `@Nullable Block` | 放置的方块；`breaking=true` 时可为空（拆除计划用 `new BuildPlan(x, y)` 记当前 `tile.block()`） |
| `breaking` | `boolean` | 拆除计划标志 |
| `config` | `Object` | 方块配置（物品/方块/字符串/字节数组等，经 `TypeIO.writeObject` 序列化） |
| `progress` | `float` | 施工进度（视觉/状态） |
| `initialized stuck cachedValid worldContext` | `boolean` | 是否已入世界、是否被阻塞、缓存合法性、是否在世界上下文（false 表示蓝图预览） |
| `animScale` | `float` | 仅渲染 |

`ClientBuildPlans extends Seq<BuildPlan>`（`TypeIO.java:1409-1417`）是专门用于网络预览计划发送的序列类型（`Seq<>(true, capacity, BuildPlan.class)`，有序）。

### H3. `LExecutor` 字段表（`core/src/mindustry/logic/LExecutor.java:39-72`）

| 字段 | 类型 | 语义 |
|---|---|---|
| `instructions` | `LInstruction[]` | 已汇编指令数组（空数组表示未初始化） |
| `vars` | `LVar[]` | 非编译期常量变量，用于网络/存档同步 |
| `counter, unit, thisv, ipt, queryResult` | `LVar` | 内置变量：`@counter`、绑定单位、`@this`、`@ipt`、查询结果 |
| `binds` | `int[]` | 每种单位类型的轮询绑定游标（`UnitBindI` 按 `content.units().size` 懒分配） |
| `yield / stop` | `boolean` | 本帧让出 / 停止执行 |
| `graphicsBuffer` | `LongSeq` | 图形绘制指令缓冲（上限 `maxGraphicsBuffer=256`） |
| `textBuffer` | `StringBuilder` | 文本输出缓冲 |
| `links` / `linkIds` | `Building[]` / `IntSet` | 已链接方块数组与 ID 集（用于反查/去重） |
| `build` | `@Nullable LogicBuild` | 宿主逻辑方块 |
| `team` / `privileged` | `Team` / `boolean` | 操作队伍 / 是否世界处理器（特权） |
| `nameMap` | `@Nullable ObjectIntMap<String>` | 变量名→下标，懒初始化 |
| `unitTimeouts` | `static IntFloatMap` | 全局单位超时表（键 `unit.id`，源码注释自认“minor memory leak”，`ResetEvent` 时清空） |

### H4. 文本→对象与蓝图格式的补充

- 逻辑程序文本经 `LAssembler.assemble(code, privileged)` 汇编为指令与变量，`LExecutor.load(builder)` 重置变量/缓冲后装入（`LExecutor.java:123-135`）；`LExecutor.runLogicScript(code, maxInstructions=100_000, loop=false)` 是服务端/调试用的受限执行入口（`77-98`）。
- 蓝图二进制读取：文件头 4 字节 `header = {'m','s','c','h'}`（`core/src/mindustry/game/Schematics.java:50`），随后 1 字节版本（大于当前 `version` 直接报“Unknown version”），其后是 `InflaterInputStream` 压缩的正文：宽高 `short`（`limitSchematicSize` 时最大 128×128）、标签数 `unsignedByte` + UTF 键值对，再是可选 `contentMap`（名字→内容重映射）、方块表、总块数 `int` 与每个 `Stile`（`Schematics.java:570-625`）。Base64 文本恒以 `bXNjaAB` 开头（`Schematics.writeBase64` 注释，`Schematics.java:453-458`；`Vars.java:71` `schematicBaseStart`）。本地文件与 Steam 预览复用 PNG 载体（`Schematics.java:142-179`）。

### H5. 自研 WorldBox-like 映射速查表

| Mindustry 概念 | WorldBox-like 对应物 | 可复用机制 | 主要锚点 |
|---|---|---|---|
| `Tile` + floor/overlay/block | 地形格 + 地表 + 建筑/植被 | 单一格模型 + 双事件 | `Tile.java:240-299, 609-705` |
| `@Component` + `@EntityDef` | 生物/居民/建筑/物品实体能力拼装 | 编译期组件生成 + 版本化 IO | `EntityProcess.java:60-430`；`EntityIO.java:37-124` |
| `BuildingComp.sleep()/Groups.build` | 无人空建筑/空闲农田休眠 | 空闲移出活跃集合 | `BuildingComp.java:655-672` |
| `PowerGraph` | 魔力网/道路连通/贸易网 | 连通分量每帧聚合 + 拓扑变化 BFS 重组 | `PowerGraph.java:216-377` |
| `Universe.runTurn` + `Sector` | 国家/文明/区域离线演化 | 回合结算 + 区域独立 JSON | `Universe.java:151-267`；`Sector.java:101-103` |
| `Pathfinder` 流场 | 怪物/军队/动物向目标群体移动 | 多源流场后台预算计算 | `Pathfinder.java:284-355, 382-437` |
| `ControlPathfinder` HPA* | 玩家指挥小队/使徒移动 | 分层 A* + 直线快路径 | `ControlPathfinder.java:88, 1130-1212` |
| `@Remote` + `Call` + `ValidateException` | “上帝手指/灾难/祝福”服务端指令 | 注解生成 RPC 包 + 统一校验通道 | `Annotations.java:229-253`；`Net.java:340-368` |
| `SaveVersion` 区段 + `content header` | 存档/地图 + Mod 兼容 | 分块 + 长度校验 + 名字重映射 | `SaveVersion.java:64-88, 627-676` |
| `LogicBlock`/`LExecutor` | 玩家脚本/魔法阵自动化 | 单步 VM + 每实体算力上限 | `LogicBlock.java:45-48, 556-571`；`LExecutor.java:110-121` |
| `Schematic` + `BaseGenerator` | 遗迹/村庄/城市模板生成 | 蓝图件按难度拼装 + 寻路连通 | `Schematic.java:120-140`；`BaseGenerator.java:47-100` |

### H6. 待核验清单（补充）

12. **`StepEvent`/`Trigger` 与 `Events` 回调线程**：网络线程（ArcNetProvider）收到包后如何投递到主线程，只从 `Net.java` 与 `Core.app.post` 调用点推断，未读 `ArcNetProvider` 的读线程实现细节。
13. **`LogicBlock` 客户端状态同步**：`LogicBuild.write/read` 仅存 `code/links/vars/accumulator` 等（`LogicBlock.java:781, 857`），网络同步变量值的方式未逐项核对（`writeSync/readSync` 是否由 `LogicBuild` 或生成的实体基类提供）。
14. **`NetServer.writeBlockSnapshots` 的 `BlockFlag.synced` 方块范围**：哪些方块带该 flag 未逐一统计（如逻辑显示、炮塔配置等）。
15. **`AvoidanceProcess` 的完整算法**：只读了 1-60 行与接口（双缓冲 + `getAvoidance`），未读计算避让势场的后半部分（`process()`），因此无法给出其具体扩散公式。
