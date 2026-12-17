# 01-ashfolk 附录（APPENDIX）

> 本附录与 `REPORT.md` 配套：A 字段表、B 常量参数表、C 公式/伪代码、D 端到端调用链、E 证据锚点索引（≥30 条）、F 枚举与术语速查、G 未验证项。所有路径相对 `repos/01-ashfolk/`。

## A. 核心数据结构字段表

### A.1 `WorldState`（`src/simulation/world/world-state.ts:150-230`）

| 字段 | 类型 / 内存布局 | 容器选型与说明 |
|---|---|---|
| `grid` | `WorldGrid` | 固定尺寸、提供 `index/columnOf/rowOf/cellAt/neighborIndex/cellsInRadius` |
| `terrain` | `TerrainData`（12 个 typed array） | `height/baseTemperature/carving/coastDistance/dryness/moisture/variation/woodland/waterSurface` 为 Float32Array；`biome/ground/riverStrength` 为 Uint8Array；索引 = `row*cellsPerSide+column` |
| `fields` | `SurfaceFields`（8×Float32Array） | `crop, fire, fuel, heat, scorch, snow, trodden, wetness` |
| `canopyFuel`, `initialCanopyFuel`, `disturbedDay` | Float32Array(cellCount) | 树冠燃料、着火/扰动前基准、最后扰动日 |
| `occupancy` | Int32Array(cellCount) | 默认 `NO_BUILDING=-1`；建筑格为建筑 id；负常量 `MONUMENT_GROUND=-2, SPRING_GROUND=-3, PLOT_GROUND=-4, CROSSING_GROUND=-5` |
| `cropCodes` | Uint8Array(cellCount) | 作物码 + 围栏偏移（`FENCED_CROP_OFFSET=16`） |
| `recovering` | `CellSet`（Int32Array + Uint8Array 成员位） | 待演替格子集合 |
| `vegetation` | `VegetationStore` | SoA 通道 + 格链表 + 空闲栈（§A.3） |
| `water` | `WaterFeatures`（对象数组） | `{lakes[], rivers[], springs[], waterfalls[]}`，非逐格 |
| `crossings` | `readonly Crossing[]` | 木桥/旧浅滩；`CrossingIndex` 网格索引 |
| `monuments` / `monumentConditions` | 数组 | 遗迹位置/格子；`{damage, isDrowned}` |
| `deposits` | `readonly Deposit[]` | 铜/锡/铁/黏土点 |
| `obstacles` | `ObstacleMap` | 建筑 Map + 植物格链表查询 |
| 变更追踪 | `RowChangeTracker`×3、`RegionChangeTracker`×3 | `surfaceChanges, surfaceEdits, groundChanges, heightChanges, waterLevelChanges, footingChanges` |
| `heightVersion`, `waterVersion` | number | 版本号，缓存失效依据 |
| `generationFingerprint`, `legacyFingerprint` | number / number? | 生成指纹与旧版兼容指纹 |
| `seed`, `shape`, `bridgeBankClearance` | number / `IslandShapeKind` / number | 生成信息 |
| `#generatedTerrain` | 6 层 Float/Uint 数组 | 生成基础层副本，用于稀疏差分（`SAVED_TERRAIN_LAYERS` = baseTemperature, carving, ground, height, riverStrength, waterSurface） |
| `#lowestHeight`, `#shrubDensity`, `#crossingIndex`, `#hasSuddenHeightEdit` | — | 编辑下限、灌木密度、桥索引、突变标记 |

### A.2 `WorldSnapshot`（`src/simulation/world/world-state.ts:85-100`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `canopyFuel` | `SparseValues` | 相对植被通道重算的差分 |
| `cropCodes` | `SparseValues` | 稀疏差分 |
| `crossings` | `(Crossing \| LegacyCrossing)[]` | 旧档兼容 `kind:"ford" \| "log"`（`legacy.legacy` 类型，`:82-83`） |
| `disturbedDay` | `SparseValues` | — |
| `fields` | `{crop,fire,fuel,heat,scorch,trodden: SparseValues; snow,wetness: Float32Array}` | 6 稀疏 + 2 稠密 |
| `heightVersion`, `waterVersion` | number | — |
| `initialCanopyFuel` | `SparseValues` | — |
| `monumentConditions` | `MonumentCondition[]` | — |
| `occupancy` | `SparseValues` | 相对 `NO_BUILDING` 的差分 |
| `recovering` | `Int32Array` | `CellSet.snapshot()` |
| `terrain` | `Record<layer, SparseValues>` | 6 层分别相对 `#generatedTerrain` 差分 |
| `vegetation` | `VegetationSnapshot` | 全量通道数组 + `cell/nextInCell/freeSlots/burntQueue*/aliveCount`（`world/vegetation-store.ts:55-63`） |
| `water` | `WaterFeatures` | 结构化克隆 |

`SparseValues` 由 `sparseDifference/applySparse` 生成与恢复（`simulation/world/sparse-values.ts`，未读实现），形态为 `{cells: Int32Array, values: Float64Array}`（见 `saved-world.ts:85` 的 zod schema）。

### A.3 `VegetationStore`（`src/world/vegetation-store.ts:86-129`）

| 字段 | 类型 | 说明 |
|---|---|---|
| `bornDay, fruit, height, rotation, seed, x, z` | Float32Array(capacity) | 每槽一个植物；`capacity = round(cellCount*1.25)` |
| `species, state` | Uint8Array(capacity) | 物种码；`PlantState{Alive:0, Burnt:1, Removed:2, Fallen:3}` |
| `cell` | Int32Array(capacity) | 植物所在格（`NO_PLANT=-1`） |
| `#firstInCell` | Int32Array(cellCount) | 每格链表头 |
| `#nextInCell` | Int32Array(capacity) | 侵入式链表 next |
| `#freeSlots` | number[] | 空闲槽栈 |
| `#count`, `#aliveCount` | number | 最高水位 / 存活数 |
| `#burntDay`, `#burntQueue`, `#burntQueueStart` | Float32Array / `{day,index}[]` / number | 燃烧/倒伏清理队列 |
| `#changed` | Set<number> | 待同步到渲染的索引 |
| `#berryBushes` 等 | Int32Array + 计数 | 浆果灌木 O(1) 增减 |
| `#capacity` | number | 固定容量（满了 `#allocate` 行为未细读） |

### A.4 实体字段

**`Person`**（`src/simulation/society/person.ts:47-74`）：`age, appearanceSeed, carrying{amount,item,resource}, causeOfDeath, dangerCheckSeconds, deathSeconds, energy, health, homeId, hunger, id, isAlive, isFemale, job, lastBirthDay, lifespan, mover, name, phase, pose, rethinkSeconds, speed, strandedDay, tribeId, warmth, weapon{kind,material}|null`。

**`Tribe`**（`src/simulation/society/tribe.ts:69-98`）：`armory, births, buildings{campfireId, constructionSiteId, shelterIds[], storehouseId, structureIds[], totemId}, campX, campZ, claimedPlants:Set<number>, color, deaths, eraIndex, faith, fields:Field[], furColor, id, isMigrating, knowledge, lastScarcity:Record<ScarceResource, number>, memberCount, migrationStartDay, name, originId, plots:Plot[], postponed, stall{kind,since}, stalled, stock:Stock, technologies:Set<TechnologyId>, timers{birthDays,cropDays,dailyDays,fieldSeason,planningSeconds,plotDays}, tools`。

**`Field`**（`tribe.ts:19-28`）：`cell, crop, growth, isFenced, isSown, plantings, previousGround, tending`。**`Plot`**（`:40-44`）：`cells[], kind:"orchard"|"woodlot", spots[{plant, plantedDay, species, x, z}]`。

**`Building`**（`src/simulation/society/buildings.ts:34-53`）：`burningSeconds, cell, cells[], depositId, extent, fuel, health, id, isRetiring, kind, progress, replacesId, rotation, seed, style, tribeId, x, z`。

**`Animal`**（`src/simulation/fauna/fauna.ts:68-90`）：`appearanceSeed, causeOfDeath, deathSeconds, fear, fleeFromX/Z, health, herdId, id, isAlive, kind, lifeDays, mover, offsetX/Z, phase, pose, poseSeconds, speed, threatCheckSeconds, youth`。

**`Mover`**（`src/simulation/agents/movement.ts:29-50`）：见正文表 4-2。

**`Job`**（`src/simulation/society/jobs/job.ts:77-84`）：`cancel?(tribe), claimedPlant?: number, isExpedition?: boolean, kind: JobKind, label?: string, update(tick): Job|null`。

**`Relation`**（`src/simulation/society/rivalry/relations.ts:25-42`）：`envoyId, feudStartDay, first/second: {deaths, grievance, tribeId, weariness}, isKin, lastGrudge, stance, standing, truceUntilDay`。

**`Raid`**（`raid-campaigns.ts:197-272` 构造处可见字段）：`aim, attackerId, burned[], defenderId, fallenDefenders[], fallenRaiders[], id, isAlarmRaised, loot: Stock, phase, phaseSeconds, rally, routedIds:Set, struckIds:Set, target, warriorIds[]`。**`RaiderState`**：`{leg, loot, personId, raidId, rations, slot}`（`:130-137`）。

### A.5 帧与存档顶层

**`SimulationFrame`**（`src/simulation/frame.ts:136-168`）：`animalCount, animals:Float32Array, buildings:BuildingView[], burningCells:Int32Array, burningIntensity:Uint8Array, calendar:CalendarView, chronicle:ChronicleEntry[], effects:SimulationEffect[], groundRows:PackedRows[], hasRealTimeWork, heightPatch:RegionPatch|null, held, inspection, isBusy, isPaused, lava:LavaView|null, notices:string[], people:Float32Array, personCount, rivalry:RivalryView, rules, secondsSinceTick, speed, surfaceRows:PackedRows[], tick, tribes:TribeSummary[], vegetation:VegetationPatch|null, volcanoes:VolcanoView[], water:WaterUpdate|null, waterLevels:RegionPatch|null, weather:WeatherView`。

**`TribeSummary`**（`frame.ts:96-117`）：`births, buildings:BuildingCount[], campX, campZ, children, color, deaths, era:EraView, eraName, faith, farmland, furColor, goal:GoalView|null, id, isMigrating, name, population, stock, technologies:string[], tools`。

**`SavedWorldState`**（`src/simulation/saved-world.ts:217-224`）：`generationFingerprint, plantSpecies:readonly string[], request:WorldRequest, simulation:SimulationSnapshot, summary:WorldSummary, version:number`。

**`WorldSummary`**（`saved-world.ts:75-83`）：`day, eraIndex, eraName, population, seasonName, tribeCount, year`。

**`SimulationSnapshot`**（`src/simulation/simulation.ts:73-100`）：`blackHoles?, buildings, calendar, chronicle, embers, fallingBombs?, fauna, fire, hazards, identifiers, isPaused, random, rivalry, rules, society, speed, surfaceRow, tick, tickBacklog, tornadoes?, vegetationGrowth, viewFocus, volcanoes?, waterRecomputation, weather, world`。

### A.6 通道、帧增量与命令结构

**地表/地面通道**（`src/world/terrain-data.ts:1-32`）：`SURFACE_CHANNELS = 4`，`SurfaceChannel = {Snow:0, Wetness:1, Scorch:2, Fire:3}`；`GROUND_CHANNELS = 4`，`GroundChannel = {Ground:0, Crop:1, Trodden:2, CropKind:3}`。打包帧时每格用 4 字节：1 字节地面通道 + 1 字节地表通道 + 2 字节附加（`src/simulation/frame-packing.ts:44-130`）。

**地形 12 通道**（`src/world/terrain-data.ts:19-32`）：`baseTemperature, carving, coastDistance, dryness, moisture, variation, woodland, height, waterSurface`（Float32Array）与 `biome, ground, riverStrength`（Uint8Array），全部按 `row*cellsPerSide+column` 线性索引。其中 `carving`（河道挖深）、`dryness`、`woodland` 只用于生成/水文拟合，不进入 `TerrainSnapshot`（`src/simulation/frame.ts:170`）。

**帧增量类型**（`src/simulation/frame.ts:23-44, 172-184`）：

| 类型 | 字段 | 用途 |
|---|---|---|
| `PackedRows` | `data: Uint8Array, firstRow: number, rowCount: number` | 连续若干行打包的地表/地面（4 字节/格） |
| `RegionPatch` | `region: CellRegion, values: Float32Array` | 高度补丁或水位补丁，单包围盒 |
| `WaterUpdate` | `crossings, features, riverStrength, waterSurface` | 水体特征变化时的全量更新 |
| `LavaView` | `cells: Int32Array, heat: Uint8Array` | 熔岩格列表（稀疏） |
| `InitialWorld` | `crossings, dimensions, frame, ground, monuments, seed, shape, surface, terrain(TerrainSnapshot), vegetation(VegetationBuffers), water` | 连接/重载后的首帧全量快照 |

**`Command`（21 种）字段**（`src/simulation/commands.ts:49-95`）：`usePower/beginStroke` 共享 `{powerId, x, z, parameters}`；`moveStroke` 为 `{x,z}`，`endStroke` 无参；抓手为 `grab{target}`、`carry{x,z}`、`drop`、`cancelGrab`；时间控制为 `setSpeed{speed:0..16}`、`setPaused{isPaused}`、`setWeather{weather:WeatherKind|"automatic"}`、`setWind`、`setTemperatureOffset`（±30）、`setHours`、`setSeason`、`setDaySeconds`（60–1800）、`setDaysPerSeason`（1–30）、`setTimeFrozen`；另有 `setWorldRules`、`setViewFocus`、`setSelection`（动物/建筑/人/部落/格 5 选 1）。非法命令在 worker 边界只 `console.warn` 后丢弃，不抛异常（`:95` 附近）。

**`WorldRules`**（`src/content/world-rules.ts:4-60`）：5 组共 21 个可调参数（20 个倍率乘数 + 1 个 0–100 百分比）——`fire`(6: burnDuration, embers, flammability, slopeInfluence, spreadSpeed, windInfluence)、`life`(4: birthRate, hungerRate, learningSpeed, rivalry)、`nature`(4: animalBirthRate, beastBoldness, berryGrowth, forestRegrowth)、`storms`(3: lightningFrequency, lightningIgnition 0–100 默认 75, windStrength)、`water`(4: drying, rainStrength, snowfall, snowMelt)。每个参数用 zod `multiplier/rangeParameter` 声明默认值、范围与 0–3 或 0–5 的倍率上限（`:1-60`）；存档与帧里以 `rules` 整体传递。

### A.7 主线程与渲染侧关键结构

- **`WorldMirror`**（`src/game/world-mirror.ts:114-193`）：主线程侧的 `WorldState` 只读镜像，`apply(frame)` 把增量行、区域补丁、植被变化与水体特征写入；`MirroredVegetation`（`:44-91`）用与 worker 相同的 SoA 通道并支持按 2 倍扩容。人物/动物位置允许 ≤`0.1s` 外推（`:23`）。
- **`ViewInput` / `ViewFocus`**：相机、工具状态与选择由 `features/*` 发命令进入 worker；HUD 以 `TribeSummary`、`building`、`ChronicleEntry`、`GoalView` 为准，不反推模拟对象。
- **`WorldChangeReader`**（`src/rendering/world-changes.ts:22-37`）把镜像的变更批量交给 `WorldRenderer` 的各个视图（地形补丁、水、植被块、人物/建筑实例）。
- **`QualityLevel`**：`low, medium, high`（`src/rendering/render-quality.ts:1, 17-51`）；`ResolutionGovernor` 以 60 帧滚动均值在 22ms/18ms 阈值间调分辨率缩放（0.5–1.0，步进 0.85），并在 1500ms 稳定 / 6000ms 恢复后缓慢回升（`src/game/resolution-governor.ts:1-9`）。
- **`SavedTime`** 与 `WorldSaver`：保存状态四态 `saved / unchanged / busy / failed`；`busy` 时每 500ms 重试，最多 6 次（`src/features/saves/world-saver.ts:6-7, 40-76`）。

## B. 关键常量参数表

### B.1 时间与网格

| 常量 | 值 | 位置 |
|---|---|---|
| `TICK_SECONDS` | 0.1 | `simulation/tick.ts:1` |
| `SIMULATION_SPEEDS` | [1,2,4,8,16] | `simulation/tick.ts:3` |
| `MAXIMUM_REAL_SECONDS` | 0.25 | `simulation/simulation.ts:45` |
| `MAXIMUM_TICKS_PER_ADVANCE` | 40 | `simulation.ts:46` |
| `NAVIGATION_CHECK_TICKS` | 50 | `simulation.ts:47` |
| `CROWDING_TICKS` | 2 | `simulation.ts:48` |
| `FIRST_STROKE_SECONDS` | 1/30 | `simulation.ts:49` |
| `STARTING_TRIBES` / `STARTING_TRIBE_SIZE` | 3 / 7 | `simulation.ts:52-53` |
| `HERDS_PER_SQUARE_KILOMETER` / `SMALL_GAME_GROUPS_PER_SQUARE_KILOMETER` | 0.49 / 0.74 | `simulation.ts:50-51` |
| `DEFAULT_GRID_DIMENSIONS` | cellSize 10, cellsPerSide 640 | `world/world-grid.ts:10` |
| `ISLAND_SIZES` | small 512 / normal 640 / large 768 | `world/island-size.ts:7-11` |
| `DEFAULT_DAY_SECONDS` / 范围 | 240 / 60–1800 | `simulation/nature/calendar.ts:4-6` |
| `DEFAULT_DAYS_PER_SEASON` / 范围 | 3 / 1–30 | `calendar.ts:7, 10` |
| `DIURNAL_AMPLITUDE` / `WARMEST_HOUR` | 4.5 °C / 15 | `calendar.ts:13-14` |
| 夜 | 21:00–5:30 | `calendar.ts:76-78` |
| `SEASONAL_TEMPERATURE_SWING` | ±10 °C | `content/seasons.ts:7` |
| `MINIMUM/MAXIMUM_TEMPERATURE_OFFSET` | ±30 °C | `content/weather.ts:15-16` |
| `MAXIMUM_WIND_SPEED` | 90 | `content/weather.ts:17` |
| `SNOWFALL_TEMPERATURE` | 0.5 °C | `content/weather.ts:18` |
| `MINIMUM_DAY_SECONDS`/`MAXIMUM_DAY_SECONDS` | 见上 | `calendar.ts:5-6` |
| `DEFAULT_GENERATION_OPTIONS` | erosionStrength 1, shape round, shrubDensity 0.6, slopeRounding 0.82, bridgeBankClearance 32 | `generation/generation-options.ts:31-38` |

### B.2 生成

| 参数 | 值 | 位置 |
|---|---|---|
| 布局原型 | rim, spine, twin, crown, lowland, plateau | `generation/island-layout.ts:13` |
| 粗糙/最终坡度松弛迭代 | 24 / 72 | `world-generator.ts:51-52` |
| `STEEPEST_SLOPE`（生成限坡） | 1.25 | `world-generator.ts:46` |
| 土壤/基岩/冠岩休止角 | 0.78 / 0.92 / 1.15 | `world-generator.ts:41-43` |
| 液滴侵蚀 | CAPACITY 4, DEPOSITION_SPEED 0.3, EROSION_SPEED 0.32, EVAPORATION 0.012, GRAVITY 4, HEIGHT_SCALE 1600, INERTIA 0.06, MAX_STEPS 60 | `generation/erosion.ts:5-15` |
| 侵蚀尺度 | 40m、20m（可整除时）+ 1 格；液滴/格 1.6、1.2 | `world-generator.ts:56-58, 75-87` |
| 湖阈值 | 最小面积 3000 m²、汇水 420,000 m²、深度 1.6 m | `generation/drainage.ts:25-32` |
| 河阈值 | 汇水 200,000 m²；运行时改造地 500 m² | `drainage.ts:31, 34` |
| 气候直减率 | 0.0095 °C/m；山顶 800–1150m 再降 5.5°C | `generation/climate.ts:23-26` |
| 冰川/树线温度 | -2.4 °C / 1.6 °C | `climate.ts:27, 38` |
| 初始植被容量倍率 | 1.25 × 格数 | `world-generator.ts:40, 297` |
| 群系混合半径 | 8 格 | `generation/vegetation.ts:24` |
| `TREE_SPACING` | 5 m | `content/plants.ts:32` |
| 植被放置抽取数 | 5 次/次放置 | `generation/vegetation.ts:25` |
| 矿藏 | 黏土 1.15/km² r28 reach900；铜 1.15 r30 reach1500；铁 1.15 r34 reach1500；锡 0.92 r26 reach1500 | `content/deposits.ts:23-60` |

### B.3 火/地表/生态

| 参数 | 值 | 位置 |
|---|---|---|
| 点燃强度 / 熄灭阈值 / 烧尽阈值 | 0.14 / 0.02 / 0.01 | `simulation/nature/fire.ts:9-12` |
| 热衰减 / 点燃最低热 | HEAT_RETENTION 0.99 / HEAT_FLOOR 0.002 | `fire.ts:13-14` |
| 冠火比例 | 0.55 | `fire.ts:15` |
| 风满速 / 最大风强 | 45 / 1.4 | `fire.ts:17-18` |
| 下风格数 / 权重 | 2 / 0.35 | `fire.ts:19-20` |
| 燃料消耗率 地面/冠层 | 0.085 / 0.08 | `fire.ts:31-32` |
| 燃点系数 | `0.3*ignitionMultiplier*coldResistance*moistureResistance/flammability`，ignitionMultiplier=1.5-0.8*drought | `fire.ts:161, 388-401` |
| 余烬 | 冠层>0.8 且强度>0.55；概率 `0.04*I*(0.3+wind)*dt*rules`；60% 发光；落地点燃 0.35 / 加热 0.22 | `fire.ts:24-25, 343-353`；`embers.ts:6`；`simulation.ts:70-71` |
| 余烬阻尼/速度 | 0.35 / 14–40×(0.4+风强)；横向散布 ±8m | `embers.ts:5-7, 62-86` |
| 地表行切片 | 32 行/tick；段 32 格；雪容量 1.2 | `surface.ts:8-10`；`world-state.ts:40` |
| 雪/冰 | 冰点 -2°C；冰生长 0.002/s、融化 0.004/s×max(1,T)；永久雪 0.45 | `surface.ts:13-16, 69-70` |
| 蒸发 | `0.0012 + max(0,T)*0.00025 + sunlight*0.001` /s × drying | `surface.ts:362-364` |
| 火后恢复 | 燃料 +groundFuel×0.35×days×growthRate；焦痕 -0.22×days；暖 1 / 冷 0.2 | `surface.ts:15, 76, 123-139` |
| 演替 | 每格 2 次访问/天；灌木延迟 2 天、树延迟 4 天；烧焦阈值 灌木0.55/树0.25；种子 0.25/0.05；4 格内熟树；最迟恢复 72 天；树生长 14 天、灌木 3 天；焦立木寿命 4 天 | `succession.ts:18-33`；`vegetation-growth.ts:12` |
| 返绿 | 76.3 次/km²/天；斑块草甸概率 0.15；烧焦阻挡 0.3 | `vegetation-growth.ts:14-17` |
| 浆果季增长 | 0–0.2 季 0；<2.4 季 +0.8/天；<3 季 -0.2；冬季 -2 | `vegetation-growth.ts:33-47` |

### B.4 人物、工作、建筑、经济

| 参数 | 值 | 位置 |
|---|---|---|
| `NEED_SECONDS` / `YEARS_PER_DAY` | 240 / 1 | `society/person.ts:10-11` |
| 寿命 | 38 + rand×22 | `person.ts:13-14` |
| 步行速度 童/长/成 | 2 / 1.8 / 2.5 m/s（奔跑 3.8 / 5.2） | `person.ts:15-19` |
| 饥饿速率 童/成 | 0.75 / 0.95 | `needs.ts:6-7` |
| 睡眠恢复 / 疲惫 | +2.8/天 / -1/天 | `needs.ts:8-9` |
| 饥饿致死/掉血 | 0.95 / 0.9 per 240s | `needs.ts:12-13` |
| 冻伤/致死 | 0.06 / 0.8 每天 | `needs.ts:14-15` |
| 回血 | 饥饿<0.7 且体温>0.3 时 +0.5/天 | `needs.ts:16-18` |
| 火伤 | 0.12/s ×(0.5+火强)，地面火>0.2 | `needs.ts:19-20, 80-84` |
| 死亡原因 | age/battle/beast/blast/cold/earthquake/fire/gravity/hunger/lava/lightning/mammoth/tornado | `person.ts:21-34` |
| 重思考 | 5 + rand×4 秒；危险检查 0.5s；篝火逃逸半径 40 | `decisions.ts:25-28` |
| 饥饿阈值 | 0.75（紧急）0.5（普通）0.55（路上） | `decisions.ts:29-31` |
| 冻僵阈值 | 0.3 / 0.45 | `decisions.ts:32-33` |
| 采集年龄 | 7 | `decisions.ts:34` |
| 归营距离 / 起步认领 | 220m / 90m | `decisions.ts:36-37` |
| 工作地点容差/到达 | 3m / 0.3m；干地搜索 40m | `jobs/job.ts:13-16` |
| 工作权重 | build 6, tend 9, gather 4×foodNeed, hunt 3.2×foodNeed(+1.5冬), fish 2.6×, farm 3.6/2.6/1, chop 3.4×woodNeed, pray 2/0.4, clay 2.2, mine 2.4, craft 0.8–2.6, plant 1.3, pick 3×+0.6；长者重活×0.25 | `work-planner.ts:24-36, 38-185, 229`；`era-work.ts:129-138` |
| foodNeed | `max(0.15, 1 - food/(members×daysOfFood+6))`，冬前 daysOfFood=7 | `work-needs.ts:7-38` |
| 稀缺耐心 | berries 0.3d, clay 1d, fish 0.5d, game 0.4d, wood 0.4d | `work-needs.ts:12-18` |
| 建筑节奏 | 规划 3s；停工搁置 1.5d；最长停滞 2.5d；存钱计划 3；选址 36 次；间距 3m（篝火 1m）；清地 4m | `tribe-life.ts:23`；`construction.ts:17-25` |
| 农田 | 上限 12；每 2 初始+犁地 2+人口×0.5；坡度≤0.3；肥力≥0.4；距离 34–80m；40 次尝试；照料+45%，衰减 0.5/天 | `farming.ts:23-39, 47-51` |
| 作物 | wheat/barley/flax/carrots/turnips/beans；growSeasons 0.9–1.2；yield 8–22 | `content/crops.ts:4-70` |
| 仓储 | 开放容量 40；仓库腐烂 ×0.35、粮仓 ×0.4、陶器每 10 件拉向 0.75；超容 ×4 | `tribe-life.ts:22`；`stock.ts:11-15, 114-139` |
| 建筑表（15 种） | campfire{木3,work4}, tent{木6,cap3,work10}, hut{木16,cap5,work22}, storehouse{木8,stor60,work12}, totem{木12,work18}, granary{黏土4+陶2+木12,stor120,work24}, kiln{黏土10,work18}, workshop{青铜2+木20,work26}, longhouse{木36,cap10,work50}, mine{木18,work30}, smelter{黏土16,work26}, palisade{木60,work90,health200}, stoneHouse{黏土24+木10,cap8,work60}, forge{青铜2+黏土14+木10,work36}, stoneWall{黏土60,work140,health400} | `content/buildings.ts:44-240` |
| 配方 | 陶器 黏土3+木1→陶2/14s；铜 铜矿3+木2→铜2/16s；青铜 铜矿2+锡矿1+木2→青铜2/18s；铁 铁矿3+木3→铁2/20s；长矛 木2→矛2/10s；弓 木3→弓1/12s；箭 木1→箭12/10s；工具 金属6 | `content/recipes.ts:19-92`；`workshops.ts:72-80` |
| 科技（19 项，cost） | fire 40, shelter 60, spear 90, fishing 125, storage 160, archery 190, huts 220, pottery 250, farming 280, totem 330, weaving 370, orchards 410, mining 450, copper 510(铜矿6), ploughing 570, bronze 630(锡矿4), forestry 700, iron 780(铁矿6), masonry 880 | `content/technologies.ts:40-174` |
| 时代 | Wanderers(无) → Stone Age(fire) → Neolithic(farming) → Copper Age(copper) → Bronze Age(bronze) → Iron Age(iron) | `content/eras.ts:14-45` |
| 学习 | 24 + 4.5×成人 + 5×长者 + 0.05×faith + 4 作坊 + 2 图腾；发现扣 15% | `tribe-life.ts:17-21, 84-112` |
| 出生 | 每 0.25 天；概率 `elapsedDays×(0.4+faith×0.004)×min(4,母亲数)×birthRate`；母亲 15–45 岁；间隔 2 天；每人 2.5 粮；儿童≤成人 | `tribe-life.ts:24-37, 177-232` |
| 信仰 | 初始/基线 30，上限 100，日漂移 0.05 | `tribe.ts:10-11`；`tribe-life.ts:29, 269-273` |
| 分家 | 人口≥16、成人≥8、部落<10、季≤2.3；带 40% 人（2 男 2 女 + 青年）、35% 粮、30% 木、40% 矛、50% 知识；邻居距 650m；搜索 1500m | `settlement.ts:16-34, 179-299` |
| 迁徙 | 搜索 900m；已到达 70%（60m 内）或超过最长天数结束；分家新部落初始迁徙 | `settlement.ts:17, 36-53, 148-177` |
| 关系 | standing ±100；敌对≤-50（离 -35）、警惕≤-15（离 -8）、友好≥30（离 22）；基线 亲属25/陌生-5/停战20；衰减 0.06/0.12/0.06 每天 | `rivalry/relations.ts:4-19, 59-73, 105-116` |
| 袭击 | 触发 grievance>18、standing<-60；urgency 公式；rate 2.2/天；休整 3+1.5×阵亡；进攻人口≥9、防守≥8；距离 1600m；季节<2.5；哀悼 0.45 天 | `raid-campaigns.ts:30-50, 96-102, 273-299, 331-359` |

### B.5 寻路与移动

| 参数 | 值 | 位置 |
|---|---|---|
| 区域尺寸 | 40 m | `land-areas.ts:13` |
| 坡度代价 | >0.9 → 7；>0.55 → 3.4；否则 1；不可走=0 | `land-areas.ts:18-20, 44-54` |
| 可行走坡度上限 | 1.15 | `world/footing.ts:8` |
| 可达判定 | 直线寻路长 ≤ 直线×1.5 + 80m | `navigation.ts:9-10, 91-95` |
| 吸附半径 / 区域搜索半径 | 120m / [40,120,300] | `land-areas.ts:24-25` |
| 拉直前视 | 32 点 | `land-areas.ts:23` |
| 溪跳代价 / 桥面采样 | +4 / 0.5m | `land-areas.ts:21-22` |
| 移动 | 到达 1.2m；路点 6m/0.4m；游泳 0.45×；探测 2.5m；偏转 ±0.6/1.2/1.9；卡 2.5s；上坡阻力 1.6；重规划 3 次；跳偏转 0.7；半径 0.3m；障碍前视 1m/扫描 4m | `movement.ts:9-27` |
| 海岸搜寻半径 | 120m | `navigation.ts:7` |

### B.6 神力/水体重算/渲染/音频

| 参数 | 值 | 位置 |
|---|---|---|
| 水体重算 | 静默 0.7s；填充 5s/步 0.25s；可见上升 0.5m；沉降 0.5m；补丁边距 2 格 | `water-recomputation.ts:11-16` |
| 地形神力 | raise/lower 14 m/s + 0.25×半径；flatten 3/s；smooth 4/s；默认 strength 0.6；种植 4/s | `land-powers.ts:20-26, 63-65` |
| 爆炸/陨石/核弹 | 核心 0.85R；坑深 0.3R（power>1.5 时 ×1.25 加深）；点燃 0.9→0.12；建筑伤 120；人 1.6；动物 3；惊跑 8R；危险区 4R/6s | `explosions.ts:8-35` |
| 闪电 | 点燃半径 20m、强度 0.65；焦 0.5；击杀 14m（人 3/动物 6）；建筑点燃 18m；惊跑 200m；教火 300m；湿>0.5 且自然时按降水概率浇灭 | `lightning.ts:9-26, 35-59, 89-114` |
| 龙卷风 | 风速 0.45 倍；游走 0.35；风拉 0.25；核心 0.55R；拔树 2.4/s；人伤 0.45/s；动物 0.9/s；建筑 60/s；惊跑 4R；危险区 2.5R；旋速 14、内吸 4、甩出 26 | `tornadoes.ts:11-28, 99-122` |
| 火山 | 隆起 6s；喷发 20+50×strength；冷却 40s；2–6 条熔岩舌；峰值 0.55R、火山口 0.2R；熔岩热 0.8、伤害 6、建筑 400；飞弹 1.6/s | `volcanoes.ts:9-45` |
| 黑洞 | 核心 0.14R；拉速 1.3→0.55×R/s；5 阶段；持续 10–20s；半径 240–1400（默认 750） | `effects.ts:1`；`black-holes.ts:17-50`；`content/powers.ts:38-58` |
| 核弹下落 | 44 tick（旧 28），即 4.4s / 2.8s | `falling-bombs.ts:6-7` |
| 画质 | high/medium/low：agentDetail 1.3/1/0.6；云 64/46/28；草 288/208/0；阴影 4096/2048/1024；DPR 2/1.5/1；terrain 1.3/1/0.6；veg 1.3/1/0.55 | `render-quality.ts:17-51` |
| 帧率 | 失焦 30fps；空闲 60fps；活动无上限；提前 2ms | `frame-pacer.ts:1-4, 30-40` |
| 分辨率 | 22ms 降、18ms 升、×0.85、最低 0.5/0.75DPR、1.5s/6s | `resolution-governor.ts:1-9` |
| 云/草/角色距离 | 云 64/46/28；角色 70/120/420×scale；植被 16 格块、稀疏 1/3 | `people-view.ts:57-58`；`vegetation-chunks.ts:25-28` |
| 音频 | 24 声部；4 总线；预加载 8；发射器 80m 桶；环境间隔 0.5s；音高 ±0.05 | `sound-engine.ts:6-13`；`world-sounds.ts:20-40` |
| 存档/节流 | 自动保存 60s；重试 6×500ms；HUD 125ms；通知 4 条/7s；编年史 300 条 | `saves-store.ts:7`；`world-saver.ts:6-7`；`world-store.ts:9-11`；`game-session.ts:13` |

## C. 算法伪代码 / 公式

### C.1 火强度、风因子与燃点（`simulation/nature/fire.ts:97-103, 177-194, 238-251, 388-401`）

```
// 风因子（每次风向/风速/规则变化时预计算）
strength  = min(1.4, windSpeed / 45)
for each neighbor offset i (8 dirs):
  alignment = (dx*windX + dz*windZ) / dist
  push      = exp(strength * 1.6 * windInfluence * alignment)
  windFactor[i] = push * (dist>1 ? 0.72 : 1) / (1 + 0.3*strength)
downwindCol = round(windX * 2); downwindRow = round(windZ * 2)
downwindWeight = 0.35 * strength * windInfluence

// 每 tick 燃烧格
dampness = max(0, 1 - wetness*1.1) * (1 - min(1, snow*4))
availableFuel = min(1, fuel*0.75 + canopyFuel*0.3)
target = min(1, (0.25 + availableFuel) * (0.6 + 0.4*ground.flammability)) * dampness
flamingPhase = 0.18 + 0.82*smoothstep(0,1,(fuelShareLeft-0.12)/0.5)
nextIntensity = intensity + (target*flamingPhase - intensity) * 0.3

// 传热
emittedHeat = intensity * (0.75 + 0.1*min(1.5, canopyFuel*0.35)) * 0.05 * dt * spreadSpeed
for neighbor i (not burning):
  rise = (h[neighbor]-h[cell]) / (cellSize*dist)
  slopeFactor = clamp(exp(1.5*slopeInfluence*rise), 0.4, 3)
  heat[neighbor] += emittedHeat * windFactor[i] * slopeFactor
heat[downwind] += emittedHeat * downwindWeight

// 受热格点燃阈值
temperature = baseTemperature + airTempOffset
coldResistance = temperature < 0 ? 1.6 : 1
moistureResistance = (1 + 3*wetness) * (1 + 10*snow)
flammability = (max(0.25, ground.flammability) + (canopyFuel>0 ? -0.2 : 0)) * rules.fire.flammability
threshold = 0.3 * (1.5 - 0.8*drought) * coldResistance * moistureResistance / flammability
if heat > threshold: ignite(intensity=0.14)
```

### C.2 顶极群落与恢复（`simulation/nature/succession.ts:72-124, 147-211`）

```
climaxOf(cell):
  biome = terrain.biome[cell]
  for (ruleIndex, rule) in PLANTING_SLOTS[biome]:
    if rule is chance-slot (number) or !canGrowAt(rule, baseTemp): continue
    salt = 61.7 + ruleIndex*7
    if hashToUnit(col,row,salt) >= plantingChance(rule, clearingAt(cell), ground.holdsTrees): continue
    if !world.canGrowWild(cell, rule.species): continue
    placement = { height: lerp(hRange, hashToUnit(col,row,salt+1))*heightScale,
                  rotation: hashToUnit(...,salt+2)*2π, seed: hashToUnit(...,salt+3),
                  x/z: cellCenter + (hashToUnit(...)-0.5)*0.8*cellSize }
    push to shrubs or trees

update(days, day, pace):
  if recovering.size == 0: return
  visitBudget += days * recovering.size * 2 * pace
  while visitBudget >= 1:
    visitBudget -= 1
    cell = recovering[random.int(0, recovering.size)]
    if visit(cell, day): mark recovered
  remove recovered from recovering

visit(cell, day):
  if off-island or water: return recovered
  age = (day - disturbedDay[cell]) * ground.regrowth
  if age > 72: return recovered
  if age < 2 or burning or occupancy != NO_BUILDING: return not recovered
  climax = climaxOf(cell); cover = count alive plants in cell
  if cover.shrubs < climax.shrubs.length and scorch <= 0.55 and chance(0.3*regrowth):
     nursery.plant(climax.shrubs[cover.shrubs], 3 days)
  if age >= 4 and scorch <= 0.25:
     nextTree = climax.trees[cover.trees]
     if nextTree and !hasTreeWithin(nextTree, 5m):
        chance = hasSeedTreeNear(cell, 4 cells, born <= day-8) ? 0.25 : 0.05
        if random.chance(chance*regrowth): nursery.plant(nextTree, 14 days)
  return (no room for tree) and (shrubs complete) and scorch <= 0
```

### C.3 工作选择（`simulation/society/work-planner.ts:38-185, 216-250`）

```
chooseWork(tick):
  construction = constructionNeeds(tribe, context)   // 前 3 个未搁置计划的成本和
  offers = []
  for option in WORK_OPTIONS:
    offer = option.offer(tick, construction)         // null 或 {weight, start}
    if offer == null or offer.weight <= 0: continue
    w = isElder(person) && option.kind in {chop,hunt,mine} ? offer.weight * 0.25 : offer.weight
    offers.push({start: offer.start, weight: w}); total += w
  if total <= 0: return null
  r = random.next() * total
  for o in offers: r -= o.weight; if r <= 0: return o.start()
  return null
```

### C.4 加权随机与个人决策链（`simulation/society/decisions.ts:43-69, 185-268`）

```
updateMind(tick):
  reactToDanger(tick)                  // 火/危险区 → FleeJob；每 0.5s respondToFoes
  if person.job == null: assignJob(decideJob(tick)); return
  person.rethinkSeconds -= dt
  if person.rethinkSeconds > 0: return
  person.rethinkSeconds = 5 + random.next()*4
  if isOnTheRoad(job) and hunger > 0.75 and hasFood: eatProvisions()
  if shouldInterrupt(job): assignJob(decideJob(tick))

shouldInterrupt(job):
  if job.kind in {flee, raid}: false
  if job.kind in {defend, envoy, fight, hide, migrate}: return isStarving()
  if job.kind != "eat" and isStarving(): true
  if isNight and job.kind not in NIGHT_JOBS and !job.isExpedition: true
  if job.isExpedition and !isExpeditionSeason(season): true
  if job.kind in {"eat","warm"}: false
  return isFreezingOnTheWay()
```

### C.5 分层寻路（`simulation/agents/land-areas.ts:204-234, 286-330, 341-391, 434-541, 705-842`）

```
route(from, to):
  goal = onLand(to); if null return null
  if crossing at from and !walkable(fromCell): return routeOffDeck(from, goal, crossing)
  start = onLand(from); if null return null
  found = routeOnLand(start, goal); if null return null
  return [start?] + found.waypoints + [to?]

routeOnLand(from, to):
  startArea = areaOfCell[cellAt(from)], goalArea = areaOfCell[cellAt(to)]
  if regionOfArea[startArea] != regionOfArea[goalArea]: return null
  steps = searchAreas(startArea, goalArea)          // A* over CSR area graph (cost * anchor heuristic)
  waypoints = []; legFrom = from; legAreas = [startArea]; prev = startArea
  for step in steps[1:]:
    if step.crossing == NO_CROSSING: legAreas.push(step.area); prev = step.area; continue
    [entry, exit] = endsFrom(crossings[step.crossing], prev)
    waypoints += refineLeg(legFrom, entry, legAreas) + [exit]
    legFrom = exit; legAreas = [step.area]; prev = step.area
  waypoints += refineLeg(legFrom, to, legAreas)

refineLeg(from, to, areas):
  stamp++; for a in areas: areaAllowed[a] = stamp
  cells = searchCells(cellAt(from), cellAt(to))      // A* 8-dir + hop edges, only allowed areas
  if cells == null: return [to]
  return straighten(from, cellCenters(cells[1:-1]) + [to])  // farthest visible within 32 lookahead
```

### C.6 水域重算与湖面缓升（`simulation/world/water-recomputation.ts:101-193, 241-329`）

```
update(realSeconds):
  if heightVersion != observedHeightVersion: observed = heightVersion; quiet = 0; if sudden: return "none"
  if quiet == null: return fill(realSeconds)         // 正在填充湖面
  quiet += realSeconds
  if quiet < 0.7: return "none"
  return recompute()

recompute():
  uncarved[c] = height[c] + carving[c]
  previousLevels = 对每个已沉降低于 settledHeights-0.5 的格置 NO_WATER
  hydrology = computeHydrology(uncarved.copy(), grid, dryness, coastDistance, RESHAPED_LAND_HYDROLOGY)
  crossings = planCrossings(...); gradeBridgeApproaches(...)
  changedRegion = applyCarving(hydrology.carving, uncarved)   // setHeight → heightVersion++
  waterSurface = hydrology.waterSurface; riverStrength = ...
  filling = startFilling(lakes where 新水位 > 旧水位+0.5)
  settleWater()   // 水格清植物/灭火/湿=1；邻水植物清除
  replaceWater(hydrology.features, crossings)
  if hasNewWater: waterVersion++
  return hasNewWater ? "features" : "settled"

fill(dt):
  elapsed += dt; sinceStep += dt
  if elapsed >= 5: applyFill(1); filling = null; return "features"
  if sinceStep < 0.25: return "none"
  sinceStep = 0; applyFill(easeOut(elapsed/5)); markWaterLevelsChanged(region); return "levels"
// applyFill: level = lerp(floor, lake.level, easeOut(progress)); waterSurface = max(kept, level)
```

### C.7 袭击紧迫度与触发（`simulation/society/rivalry/raid-campaigns.ts:96-102, 273-299`，`relations.ts:105-116`）

```
daily settle (for each relation):
  recovery = 1 - exp(-0.06 * days)
  standing += (restingStanding(isTruce?20 : isKin?25 : -5) - standing) * recovery
  grievance *= exp(-0.12 * days); weariness *= exp(-0.06 * days)

consider(relation, days, context):
  if stance != "hostile" or isTruce or envoyId != null: return
  for side in sides sorted by grievance desc:
    if !canRaid(attacker, defender): continue
    anger1 = clamp((grievance - 18) / 40, 0, 1)
    anger2 = clamp((-60 - standing) / 80, 0, 0.5)
    urgency = (anger1 + anger2) * clamp(1 - weariness/70, 0, 1)
    chance = 1 - exp(-2.2 * urgency * rules.life.rivalry * days)
    if urgency > 0 and random.chance(chance): launch(attacker, defender)
```

### C.8 存档/读档流程（`game-session.ts:132-145`、`world-saver.ts:40-116`、`workers/simulation-worker-api.ts:160-194`、`saved-world.ts:284-344`、`simulation.ts:375-410`）

```
// 保存
WorldSaver.save():
  if pending: return pending
  if session.changes == savedChanges: return "unchanged"
  state = await session.saveWorld()           // whenIdle → 若有新命令 update(0) → whenIdle → rpc.saveWorld
  if state == null: return "busy"             // worker: snapshot() 在 hasPendingEdits 时返回 null
  writeSavedWorld(record, state, chronicle)   // IndexedDB: worlds + states 两个 store
// worker saveWorld:
  snapshot = simulation.snapshot()            // sparse diffs + structuredClone
  saved = { generationFingerprint, plantSpecies: PLANT_SPECIES_NAMES, request, simulation: snapshot, summary, version: 1 }
  return transfer(saved, buffersWithin(snapshot))
// 读档
loadWorld(saved):
  state = savedWorldStateSchema.parse(saved)
  loaded = generateWorld(state.request.seed, state.request.options, ..., needsLegacyFingerprint(state))
  restoreSavedWorld(loaded, state)            // 植物名称重映射 + 资源迁移 + loaded.restore(snapshot)
  return { hasLandChanged: hasLandChanged(loaded, state), world: loaded.initialWorld() }
// loaded.restore 顺序见 simulation.ts:375-410
```

### C.9 日历、环境与天气公式（`simulation/nature/calendar.ts:4-15, 76, 126-140`；`weather.ts:9, 45-88, 141-193`；`environment.ts:28-60`）

```
// 日历（calendar.ts）
days = gameSeconds / daySeconds;  day += days           // isTimeFrozen 或 gameSeconds<=0 时不推进
timeOfDay = frac(date);  hours = timeOfDay * 24;  date = anchorDate + (day - anchorDay)
season = (date / daysPerSeason) % 4;  year = floor(date / (daysPerSeason*4)) + 1
isNight = hours >= 21 || hours < 5.5
diurnalTemperatureOffset = 4.5 * cos(2π * (hours - 15) / 24)     // 15 点最暖，振幅 ±4.5°C
seasonalTemperatureOffset = seasonTemperatureOffset(season)      // content/seasons.ts
// 默认：daySeconds=240（4 分钟/天），daysPerSeason=3 → 12 天/年，start 0.36 天

// 环境（environment.ts）
drought = clamp(0.42 + 0.35*max(0, cos(2π*(season-1.6)/4)) - 0.7*precipitation + (heatwave?0.35:0), 0, 1)
airTemperatureOffset = seasonal + diurnal + weather.temperatureOffset + weather.userTemperatureOffset
sunlight = max(0, sunDirection(hours, season).y) * (1 - cloudCover)

// 天气（weather.ts）
pickSeasonalWeather: 按 WEATHER[kind].seasonalOdds[season] 权重，random.next()*sum 轮盘抽签
easing = 1 - exp(-elapsedSeconds * 0.12)
cloudCover/storm/gust 以 easing 缓动；fog 用 easing*0.7；temperatureOffset 用 easing*0.5
precipitation 上升 ×0.6、下降 ×1.2；gustTarget = windFactor * (0.85 + 0.3*sin(day*40))
windVector: towards = (windDirection + 180)°, x = sin(towards), z = -cos(towards)
闪电：storm > 0.5 且 lightningFrequency > 0 时按 countdown 概率触发（:208 起）
```

## D. 端到端调用链

### D.1 玩家用“Raise”笔刷抬高河岸 → 水位重算 → 新湖淹没建筑 → 渲染与存档

1. **输入**：`PointerControls` 捕获按下/拖动，`GameEngine` 的 `PowerTool` 发送命令 `{type:"beginStroke", powerId:"raise", parameters:{radius, strength}, x, z}`，随后拖动发 `moveStroke`（`game/game-engine.ts:156-192, 377-421`；`simulation/commands.ts:49-53`）。
2. **主线程队列**：`GameSession.send` 记录 `#commandTimes.push(#pendingSeconds)` 并 `connection.send(command)` 入队（`game/game-session.ts:111-130`）；`GameSession.update(realSeconds)` 满足“有命令”条件后调用 `connection.advance(seconds, commandTimes)`（`game-session.ts:147-164, 214-229`）。
3. **Worker 接收**：`WorkerSimulationConnection.advance` 把命令数组 `splice(0)` 作为 RPC 参数发给 `Simulation.advance(realSeconds, commands, commandTimes)`（`game/simulation-connection.ts:44-48`；`workers/simulation-worker-api.ts:144-154`）。
4. **时间切片与执行**：`advance` 按命令时刻区间推进时钟，执行 `Simulation.execute(cmd)` → `readCommand`（zod）→ `runCommand` → `beginStroke` 建立 `#stroke` 并立即以 `FIRST_STROKE_SECONDS=1/30` 调用 `applyPower("raise", ...)`（`simulation.ts:412-420, 434-452`）；`raisePower` 调 `raiseTerrain` → 对圆内每格 `world.setHeight(h + lift*falloff)`（同时修正 `baseTemperature`），最后 `world.finishHeightEdit(region)` 使 `heightVersion++` 并标记 `heightChanges/footingChanges`（`powers/land-powers.ts:63-78`、`world/terrain-editing.ts:91-113`、`world-state.ts:510-534`）。
5. **墙钟实时工作**：同一帧的 `#advanceClocks(wallSeconds, gameSeconds)` 先调 `#recomputeWaterWhenSettled(wallSeconds)`（`simulation.ts:644-659, 778-800`）。`WaterRecomputation.update` 发现高度版本变化后重置 `#quietSeconds`，静默满 0.7s 后 `recompute()`：重跑 `computeHydrology`（新河道/水位/湖），`planCrossings` 重新规划桥，`applyCarving` 把新河床写回高度，`#startFilling` 识别新湖并在接下来 5 秒内按 0.25 秒步长 `easeOut` 抬升 `waterSurface`（`water-recomputation.ts:101-193, 241-329`）。返回 `"features"` 时 `Simulation` 重建导航并生成 `WaterUpdate`，随后 `#settleNewWater` 移除被淹建筑、给被淹纪念碑写编年史（`simulation.ts:785-818`）。
6. **帧构建**：`step()` 运行游戏 tick（火/地表/植被/建筑/部落/动物等看到新地形与新水），然后 `FrameBuilder.build()`（`simulation/frame-builder.ts:28-72`）：
   - `heightPatch = packRegion(world, terrain.height, heightChanges.takeRegion())`；
   - `waterLevels = packRegion(world, terrain.waterSurface, waterLevelChanges.takeRegion())`；
   - `water = takeWaterUpdate()`（当帧有 `features` 时带全量 `waterSurface/riverStrength/crossings/features`）；
   - `groundRows/surfaceRows/vegetation` 为增量；`people/animals/buildings/...` 为当前快照；`effects/chronicle` 为本帧事件。
7. **传输**：`frameBuffers(frame)` 收集 buffer 并 `transfer`（`simulation-worker-api.ts:70-105, 151-153`）。
8. **镜像**：`GameSession.#receive` → `mirror.apply(frame, now)`（`game/world-mirror.ts:168-193`）：`applyRows` 写 surface/ground 并标记行；`#applyRegion` 把 heightPatch 写入 `terrain.height`、waterLevels 写入 `waterSurface`；`#applyWater` 更新 `water`/`crossings` 并 `waterVersion++`；植被 patch 按索引写并扩容；`landVersion++`。
9. **渲染**：`GameEngine.#frame` 调 `world.render({camera, effects: session.takeEffects(), ...})`（`game/game-engine.ts:343-352`）→ `WorldRenderer.render`：`#changes.take()`（`rendering/world-changes.ts:22-37`）拿到 `heightRegion/waterLevelRegion/hasWaterChanged/vegetationIndices/groundRuns/surfaceRuns` → `#textures.update` → `#applyChanges`：`#terrain.heightsChanged(region)` 只 `remeasure` 受影响 patch；`#water.waterChanged(null|region)`；`#waterfalls/#springs` 视变化重建；植被 `plantsChanged(indices)`（`world-renderer.ts:428-462`）。
10. **存档**：60 秒自动保存或手动保存时，`WorldSaver` → `GameSession.saveWorld` 等空闲/冲刷命令 → worker `Simulation.snapshot()`：`world.snapshot()` 对 `#generatedTerrain` 求稀疏差分（包含 `terrain.height`、`waterSurface`、`carving`、`riverStrength` 等），`waterRecomputation.snapshot()` 保存 `settledHeights`（若仍在 `isPending` 会抛错，`snapshot()` 提前在 `#hasPendingEdits` 返回 null）→ 经 `transfer` 到主线程 → IndexedDB `states` 存整份 `SavedWorldState`、`worlds` 存摘要（`features/saves/world-saver.ts:78-116`、`features/saves/save-database.ts:116-124`）。

### D.2 部落从发现“ Farming”到建成粮仓、分家的宏观链

`tribe-life.updateTribe`（每 tick）→ `learnAndDiscover` 累计知识 → 满足 `farming` 的 cost 280 且无材料需求 → `discover` 写入 `technologies`、编年史、若跨时代则 `announceEra`（Neolithic）→ `planConstruction` 每 3 秒跑 `buildingPlans`：`granary` 规划器检查 `hasFields`（田≥2）、`knows("farming")`、未建、未推迟 → 产出计划，`savingGoals` 将其成本告知 `constructionNeeds` → 伐木/采黏土工作权重上升（`woodNeed/clayWanted`）→ 资源足够后 `placeBuilding` 在营地 10–22m 环带试 36 次并整平 → `startBuilding` 一次扣成本并置 `constructionSiteId` → `WORK_OPTIONS.build` 提供 6 权重，最多 4 人前往 `BuildJob` 累进度 → `completeConstruction` 清空工地、写编年史、`assignHomes`、`learn(+2)` → 粮仓使 `spoilFood` 系数乘 0.4（耐储食物）、容量 +120（`tribe-life.ts:115-148`）→ 人口增长至 ≥16 且成人 ≥8 → `considerSplit` 在 1500m 内找点、创建 `offshoot.originId = tribe.id`、分出 40% 人/食物/木/矛/知识（`settlement.ts:239-299`）→ 两部落建交时 `areKin` 为真（`relations.ts:52-57`），初始 standing 60 而非 0。

### D.3 读档并恢复一个正在进行的袭击

`loadWorld`（`simulation-worker-api.ts:160-170`）→ `restoreSavedWorld` 先映射植物物种再 `simulation.restore(migrateSavedResources(snapshot))` → `Simulation.restore`（`simulation.ts:375-410`）顺序恢复 `world`（稀疏 apply + 重建桥索引/河源占位/遗迹占位）→ `waterRecomputation.restore` → `navigation.rebuild()` → 日历/天气/编年史/ID/随机 → 火/余烬/危险区/地表行/植被生长 → 建筑（`buildings.restore` 重新把建筑放入障碍图与 occupancy）→ 部落（`societyToRestore` 复制袭击者 person 对象，`society.restore` 重建 `#peopleById/#tribesById`）→ 动物（`faunaToRestore` 对正在跨桥的动物重新寻路）→ `rivalry.restore(snapshot.rivalry, society)` 其中 `RaidCampaigns.restore` 调 `rejoinRaids` 给每个 `RaiderState` 的尸体/活人重新挂上 `new RaidJob(state, weapon, hash)`（`raid-campaigns.ts:130-138`）→ 火山/规则/环境/时间字段 → 黑洞/核弹/龙卷风恢复并重放特效（`falling-bombs.ts:45-51` 的 `restore` 会重新 `showFall` 让渲染层看到空中核弹）→ `frame-builder.initialWorld()` 把全量地形/植被/初始帧 transfer 给主线程 → 主线程若 `hasLandChanged` 弹 `LandChangedDialog` 暂停并标记存档（`features/saves/land-changed-dialog.tsx:35-55`）。

### D.4 新建世界：从种子到可交互首帧

1. **UI 发起**：`openSession`/`WorldStore` 调 `connection.createWorld(request, onProgress)`（`src/game/simulation-connection.ts` 四方法代理）。
2. **Worker 生成**：`createSimulationWorkerApi().createWorld`（`simulation-worker-api.ts:145-149`）→ 默认工厂 `generateSimulation`（`:46-51`）→ `generateIsland`（`:38-44`）→ `Simulation.generate(seed, options, onProgress)`（`simulation.ts:249-256`）→ `generateWorld(seed, options, onProgress)`（`world-generator.ts:173-330`：relief→多尺度侵蚀→水文/填洼→河湖雕刻→气候与群系→植被撒布→桥/遗迹/矿→`generationFingerprint`）。
3. **填充生态与部落**：`Simulation.populate()`（`simulation.ts:314-338`）按 `STARTING_SPOTS` 两轮尝试 `#spawnTribe`（最多 `STARTING_TRIBES`，失败回退 (0,0)），再 `fauna.populate(HERDS_PER_SQUARE_KILOMETER*km²)` 与 `populateSmallGame(...)`，并清空初始编年史。
4. **首帧打包**：`startWorld` 调 `simulation.initialWorld()` → `InitialWorld`（`frame.ts:172-184`）；`initialWorldTransferables` 汇总 `ground/surface`、`terrain` 各通道、`vegetation` 通道与 `frameBuffers(frame)`（`simulation-worker-api.ts:118-130`）并 `transfer` 回主线程。
5. **主线程镜像**：`GameSession.create` 用 `new WorldMirror(initial, performance.now())`（`game-session.ts:76`）建镜像；`WorldRenderer` 初次建 `PatchGrid`/`VegetationChunks`/水网格，随后进入 `advance` 主循环（见 D.1 第 2–9 步）。

## E. 证据锚点索引（≥30 条，符号 + 路径:行号）

| # | 符号 / 常量 | 路径:行号 | 说明 |
|---|---|---|---|
| 1 | `TICK_SECONDS`, `SIMULATION_SPEEDS` | `src/simulation/tick.ts:1-3` | 0.1s / [1,2,4,8,16] |
| 2 | `Simulation.advance` | `src/simulation/simulation.ts:578-614` | 命令时间戳切片 + 双时间预算 |
| 3 | `Simulation.step` | `src/simulation/simulation.ts:622-638` | tick 顺序与 50 tick 导航检查 |
| 4 | `Simulation.#advanceClocks` | `src/simulation/simulation.ts:644-659` | 墙钟任务 + 游戏钟积压/40 tick |
| 5 | `Simulation.snapshot` / `restore` | `src/simulation/simulation.ts:340-410` | pending 拒绝 / 恢复顺序 |
| 6 | `Simulation.#updateNature` / `#updateLife` | `src/simulation/simulation.ts:854-917` | 系统调用顺序 |
| 7 | `Simulation.#createServices` | `src/simulation/simulation.ts:665-690` | PowerServices 注入 |
| 8 | `Simulation.#recomputeWaterWhenSettled` | `src/simulation/simulation.ts:778-818` | 水位结算/导航/淹没处理 |
| 9 | `this.random = createRandom(seed*5+17)` | `src/simulation/simulation.ts:226` | 根随机种子派生 |
| 10 | `SimulationWorkerApi` | `src/workers/simulation-worker-api.ts:20-25` | Worker 四方法 |
| 11 | `frameBuffers` | `src/workers/simulation-worker-api.ts:70-105` | transferables 清单 |
| 12 | `createSimulationWorkerApi` | `src/workers/simulation-worker-api.ts:131-196` | advance/create/load/save 实现 |
| 13 | `DEFAULT_GRID_DIMENSIONS` | `src/world/world-grid.ts:10` | 640×640, 10m |
| 14 | `WorldGrid.#walk` | `src/world/world-grid.ts:210-265` | 穿格遍历 |
| 15 | `CellSet` | `src/world/cell-set.ts:3-87` | 活跃集 |
| 16 | `RowChangeTracker` / `RegionChangeTracker` | `src/world/change-tracking.ts:54-133` | 变更追踪 |
| 17 | `WorldState` 字段区 | `src/simulation/world/world-state.ts:150-230` | 世界状态总表 |
| 18 | `WorldState.snapshot` | `src/simulation/world/world-state.ts:232-272` | 稀疏差分 |
| 19 | `WorldState.setHeight` | `src/simulation/world/world-state.ts:510-521` | 高度/温度联动 |
| 20 | `generateWorld` | `src/generation/world-generator.ts:173-330` | 生成管线 |
| 21 | `erosionPlan` / 侵蚀常量 | `src/generation/erosion.ts:5-15, 89-99` | 多尺度液滴 |
| 22 | `DEFAULT_HYDROLOGY` / `RESHAPED_LAND_HYDROLOGY` | `src/generation/drainage.ts:25-34` | 湖河阈值 |
| 23 | `generationFingerprint` | `src/generation/generation-fingerprint.ts:45-111` | 32 位指纹 |
| 24 | `FireSystem.update` | `src/simulation/nature/fire.ts:148-175` | 火更新与活跃集 |
| 25 | `FireSystem.#spreadHeat` | `src/simulation/nature/fire.ts:304-331` | 风/坡度传热 |
| 26 | `FireSystem.#ignitionThreshold` | `src/simulation/nature/fire.ts:388-401` | 燃点公式 |
| 27 | `EmberSystem.launch` | `src/simulation/nature/embers.ts:62-86` | 余烬弹道 |
| 28 | `SurfaceSystem.update` | `src/simulation/nature/surface.ts:178-194` | 32 行切片 |
| 29 | `SurfaceSystem.#isSettled` | `src/simulation/nature/surface.ts:277-316` | 稳定段跳过 |
| 30 | `Succession.update` / `visit` | `src/simulation/nature/succession.ts:147-211` | 恢复预算与顶极 |
| 31 | `climaxOf` | `src/simulation/nature/succession.ts:72-124` | 哈希顶极群落 |
| 32 | `VegetationGrowthSystem.#regrow` | `src/simulation/nature/vegetation-growth.ts:107-122` | 返绿预算 |
| 33 | `Calendar` 常量与 `advance` | `src/simulation/nature/calendar.ts:4-15, 80-90` | 日/季/年 |
| 34 | `WeatherSystem.update` | `src/simulation/nature/weather.ts:147-153` | 天气缓动/闪电 |
| 35 | `droughtLevel` / `describeEnvironment` | `src/simulation/nature/environment.ts:28-60` | 环境聚合 |
| 36 | `updateMind` / `shouldInterrupt` / `decideJob` | `src/simulation/society/decisions.ts:43-69, 185-213, 225-268` | 个人 AI |
| 37 | `updateNeeds` | `src/simulation/society/needs.ts:22-41` | 需求公式 |
| 38 | `chooseWork` | `src/simulation/society/work-planner.ts:216-250` | 加权工作 |
| 39 | `WORK_OPTIONS` | `src/simulation/society/work-planner.ts:38-185` | 13 类工作 offer |
| 40 | `ERA_WORK_OPTIONS` | `src/simulation/society/era-work.ts:21-123` | 时代工作 |
| 41 | `Job` 接口 / `Errand` | `src/simulation/society/jobs/job.ts:77-84, 198-256` | 任务状态机 |
| 42 | `updateTribe` / `learnAndDiscover` | `src/simulation/society/tribe-life.ts:48-113` | 部落日循环 |
| 43 | `chooseMother` / `giveBirth` | `src/simulation/society/tribe-life.ts:197-267` | 出生概率 |
| 44 | `discover` / `tribeGoal` | `src/simulation/society/progress.ts:41-90` | 发现/科技目标 |
| 45 | `planConstruction` / `placeBuilding` | `src/simulation/society/construction.ts:36-72, 114-153` | 规划/选址 |
| 46 | `PLANNERS` | `src/simulation/society/camp-plan.ts:36-49` | 12 规划器顺序 |
| 47 | `FieldTask` / `fieldTask` | `src/simulation/society/farming.ts:37-39, 265-279` | 农田任务 |
| 48 | `spoilFood` | `src/simulation/society/stock.ts:130-139` | 腐烂模型 |
| 49 | `considerMoving` / `considerSplit` | `src/simulation/society/settlement.ts:105-123, 239-299` | 迁徙/分家 |
| 50 | `raidUrgency` / `consider` | `src/simulation/society/rivalry/raid-campaigns.ts:96-102, 273-299` | 袭击紧迫度 |
| 51 | `RaidCampaigns.launch` / `#canRaid` | `src/simulation/society/rivalry/raid-campaigns.ts:197-272, 331-359` | 袭击条件/出征 |
| 52 | `stanceFor` / `settle` / `aggrieve` | `src/simulation/society/rivalry/relations.ts:59-73, 91-116` | 关系动力学 |
| 53 | `LandAreas.route` / `walkLength` | `src/simulation/agents/land-areas.ts:168-234` | 分层路由 |
| 54 | `LandAreas.#findAreas` / `#linkAreas` | `src/simulation/agents/land-areas.ts:434-541` | 区域图构建 |
| 55 | `LandAreas.#searchAreas` / `#searchCells` | `src/simulation/agents/land-areas.ts:705-842` | 两级 A* |
| 56 | `NavigationGrid.rebuildIfChanged` | `src/simulation/agents/navigation.ts:52-73` | 增量重建判定 |
| 57 | `moveAlong` / `stepTowards` / `replan` | `src/simulation/agents/movement.ts:174-247, 352-393, 562-594` | 移动 steering |
| 58 | `PowerHandler` / `PowerServices` | `src/simulation/powers/power-handler.ts:9-31` | 神力契约 |
| 59 | `POWER_HANDLERS` | `src/simulation/powers/power-registry.ts:36-66` | 29 神力映射 |
| 60 | `raiseTerrain` / `brushFalloff` | `src/simulation/world/terrain-editing.ts:74-113` | 地形编辑 |
| 61 | `WaterRecomputation.recompute` | `src/simulation/world/water-recomputation.ts:119-193` | 水文重算 |
| 62 | `WaterRecomputation.#fill` | `src/simulation/world/water-recomputation.ts:241-329` | 湖面缓升 |
| 63 | `strikeLightning` / `teachFire` | `src/simulation/powers/lightning.ts:51-59, 89-114` | 闪电与教火 |
| 64 | `TornadoSystem` `rage` | `src/simulation/powers/tornadoes.ts:99-122` | 龙卷风效果 |
| 65 | `VolcanoSystem` 常量 | `src/simulation/powers/volcanoes.ts:9-45` | 火山时间线 |
| 66 | `explode` 统一爆炸 | `src/simulation/powers/explosions.ts:37-130` | 陨石/爆炸/核爆 |
| 67 | `FallingBombs` | `src/simulation/powers/falling-bombs.ts:6-80` | tick 计时核弹 |
| 68 | `BlackHoleSystem.pull` | `src/simulation/powers/black-holes.ts:37-50` | 黑洞引力 |
| 69 | `SAVE_VERSION` / `savedWorldStateSchema` | `src/simulation/saved-world.ts:14, 204-213` | 存档格式 |
| 70 | `restoreSavedWorld` / `hasLandChanged` | `src/simulation/saved-world.ts:284-344` | 读档/指纹判定 |
| 71 | `migrateSavedResources` | `src/simulation/saved-resources.ts:7-80` | 旧资源迁移 |
| 72 | `GameSession.update` / `saveWorld` | `src/game/game-session.ts:132-164, 214-241` | 主线程调度 |
| 73 | `WorkerSimulationConnection` | `src/game/simulation-connection.ts:19-121` | 连接层 |
| 74 | `GameEngine.#frame` | `src/game/game-engine.ts:321-359` | 渲染帧总入口 |
| 75 | `WorldMirror.apply` | `src/game/world-mirror.ts:168-193` | 镜像应用 |
| 76 | `MirroredVegetation.apply` | `src/game/world-mirror.ts:70-91` | 植被增量/扩容 |
| 77 | `WorldRenderer.render` | `src/rendering/world-renderer.ts:320-396` | 渲染总流程 |
| 78 | `WorldChangeReader.take` | `src/rendering/world-changes.ts:22-37` | 渲染变更消费 |
| 79 | `PatchGrid.update` | `src/rendering/terrain/patch-grid.ts:123-142` | LOD 选择 |
| 80 | `RENDER_QUALITY` | `src/rendering/render-quality.ts:17-51` | 三档画质 |
| 81 | `ResolutionGovernor.record` | `src/game/resolution-governor.ts:37-62` | 动态分辨率 |
| 82 | `FramePacer.isFrameDue` | `src/game/frame-pacer.ts:14-40` | 帧率节拍 |
| 83 | `VegetationChunks` 常量/稀疏 | `src/rendering/vegetation/vegetation-chunks.ts:25-28, 70-111` | 植被 LOD |
| 84 | `SoundEngine` 常量 | `src/audio/sound-engine.ts:6-16` | 声部/总线 |
| 85 | `WorldSaver.save` / `saveSoon` | `src/features/saves/world-saver.ts:40-76` | 保存状态机 |
| 86 | IndexedDB 仓库 | `src/features/saves/save-database.ts:13-16, 116-124` | worlds/states |
| 87 | `connectWorldStore` | `src/features/world/world-store.ts:127-199` | HUD 订阅/节流 |
| 88 | `noRestrictedImports` | `biome.jsonc:44-104` | 分层边界强制 |
| 89 | `TimeControls` | `src/features/time/time-controls.tsx:59-107` | 暂停/倍速 UI |
| 90 | `DOCS-DELTA` 未竟提案 | `DOCS-DELTA.md:84-86` | 路线图未落地清单 |
| 91 | `InitialWorld` / `PackedRows` / `RegionPatch` | `src/simulation/frame.ts:23-44, 172-184` | 首帧全量与增量帧类型 |
| 92 | `TerrainData` 12 通道与通道常量 | `src/world/terrain-data.ts:1-32` | 地表/地面打包通道 |
| 93 | `commandSchema` / `selectionSchema` | `src/simulation/commands.ts:39-46, 49-95` | 21 命令与 5 类选择 |
| 94 | `worldRulesSchema` | `src/content/world-rules.ts:4-60` | 5 组 21 个可调参数 |
| 95 | `Simulation.populate` / `STARTING_SPOTS` | `src/simulation/simulation.ts:50-66, 314-338` | 开局部落与动物撒布 |
| 96 | `Simulation.generate` / `initialWorld` | `src/simulation/simulation.ts:249-256, 640-642` | 生成与首帧导出 |
| 97 | `generateIsland` / `generateSimulation` | `src/workers/simulation-worker-api.ts:38-51` | 生成工厂与填充 |
| 98 | `Calendar.diurnalTemperatureOffset` | `src/simulation/nature/calendar.ts:76, 133-137` | 昼夜/季节温度与夜判定 |
| 99 | `droughtLevel` / `describeEnvironment` | `src/simulation/nature/environment.ts:28-60` | 干旱、阳光与风聚合 |
| 100 | `pickSeasonalWeather` / `WeatherSystem.update` | `src/simulation/nature/weather.ts:45-88, 141-193` | 季节天气抽取与缓动 |
| 101 | `WorldMirror` 构造与 `apply` | `src/game/world-mirror.ts:23, 114-193` | 主线程镜像与外推上限 |
| 102 | `WorldRenderer.#applyChanges` | `src/rendering/world-renderer.ts:428-462` | 按区域刷新增量渲染 |
| 103 | `ISLAND_SHAPES` / `LAYOUT_ARCHETYPES` | `src/world/island-shape.ts:6`；`src/generation/island-layout.ts:13` | 岛屿外形与布局原型 |
| 104 | `CultivatedSpecies` | `src/content/cultivated-plants.ts:4-11` | 6 种栽培植物 |
| 105 | `GameSession.create/load` | `src/game/game-session.ts:74-88` | 主线程会话入口 |
| 106 | `AUTOSAVE_MILLISECONDS` | `src/features/saves/saves-store.ts:7` | 60s 自动保存 |

## F. 术语 / 枚举速查

- **Era**：`wanderers, stoneAge, neolithic, copperAge, bronzeAge, ironAge`（`content/eras.ts:3`）。
- **Technology（19）**：`fire, shelter, spear, fishing, storage, archery, huts, pottery, farming, totem, weaving, orchards, mining, copper, ploughing, bronze, forestry, iron, masonry`（`content/technologies.ts:3-23`）。
- **BuildingKind（15）**：`campfire, tent, hut, storehouse, totem, granary, kiln, workshop, longhouse, mine, smelter, palisade, stoneHouse, forge, stoneWall`（`content/buildings.ts:4-20`）。Role：`craft, dwelling, enclosure, fire, mine, shrine, store`（`:28`）。
- **ResourceKind（19）**：食物 `berries, fruit, meat, fish, grain, vegetables`；材料 `wood, clay, linen, pottery, copperOre, tinOre, ironOre, copper, bronze, iron`；武装 `spears, bows, arrows`（`content/resources.ts:1-24`）。分组 `food, material, ore, metal, arms`（`:28-30`）。
- **Recipe（8）**：`pottery, copper, bronze, iron, spears, bows, arrows, tools`（`content/recipes.ts:5`）。
- **Crop（6）**：`wheat, barley, flax, carrots, turnips, beans`（`content/crops.ts:4`）。
- **AnimalKind（5）**：`deer, mammoth, ibex, wolf, hare`（`content/animals.ts:3`）。
- **Biome（13）**：`Water 0, Glacier 1, Alpine 2, Tundra 3, Taiga 4, Forest 5, Meadow 6, Steppe 7, Scrub 8, Desert 9, Swamp 10, Beach 11, Mesa 12`（`content/biomes.ts:1-15`）。
- **Ground（19）**：`Meadow 0, Steppe 1, Forest 2, Scrub 3, Sand 4, Rock 5, Snow 6, Tundra 7, Swamp 8, Dirt 9, Farm 10, RedRock 11, CopperOre 12, TinOre 13, IronOre 14, Clay 15, Bog 16, Ash 17, Basalt 18`（`content/grounds.ts:4-24`）。
- **WeatherKind（9）**：`clear, cloudy, overcast, fog, rain, storm, snow, blizzard, heat`（`content/weather.ts:1-11`）。
- **Seasons（4）**：`Spring, Summer, Autumn, Winter`（`content/seasons.ts:3`）。
- **PlantSpecies（20 + cultivated）**：`Spruce 0, Pine 1, Oak 2, Birch 3, Willow 4, Maple 5, Bush 6, Cactus 7, Palm 9, Acacia 10, Poplar 11, DeadTree 12, DesertShrub 13, Cairn 14, Menhir 16, Dolmen 17, Idol 18, Pillar 19, Arch 20, Alder 27` + `CultivatedSpecies`（`content/plants.ts:6-28`）。
- **JobKind（27）**：`build, chop, clay, craft, defend, deliver, eat, envoy, farm, fight, fish, flee, gather, hide, hunt, idle, migrate, mine, mourn, pick, plant, play, pray, raid, sleep, tend, warm`（`society/jobs/job.ts:18-45`）。
- **DeathCause（13）**：`age, battle, beast, blast, cold, earthquake, fire, gravity, hunger, lava, lightning, mammoth, tornado`（`society/person.ts:21-34`）。
- **AnimalDeathCause**：`age, blast, fire, gravity, hunt, lightning, prey, tornado`（`fauna/fauna.ts:66`）。
- **ChronicleCategory（18）**：`arrival, beast, birth, building, death, discovery, era, feud, fire, food, gift, hunt, migration, peace, raid, split, warning, weather`（`simulation/chronicle.ts:1-20`）。
- **CommandType（21）**：`usePower, beginStroke, moveStroke, endStroke, grab, carry, drop, cancelGrab, setSpeed, setPaused, setWeather, setWind, setTemperatureOffset, setHours, setSeason, setDaySeconds, setDaysPerSeason, setTimeFrozen, setWorldRules, setViewFocus, setSelection`（`simulation/commands.ts:49-77`）。
- **PowerId（29）**：`abundance, black-hole, deer, earthquake, explosion, fire, flatten, forest, hare, healing, ibex, inspiration, lightning, lightning-storm, lower, mammoth, meteor, meteor-shower, nuclear, paint, rain, raise, smooth, snow, tornado, tornado-swarm, tribe, volcano, wolf`（`simulation/powers/power-registry.ts:36-66`）。
- **GrabbableKind**：`animal, person, plant`（`simulation/hand/grab-target.ts:4`）。
- **PlantState**：`Alive 0, Burnt 1, Removed 2, Fallen 3`（`world/vegetation-store.ts:5-10`）。
- **Stance**：`friendly, hostile, neutral, wary`（`rivalry/relations.ts:21`）；**Grudge**：`blood, burning, hunting, land, plunder, trespass`（`:23`）。
- **Job 可打断分类**：`NIGHT_JOBS={clay,deliver,eat,mine,sleep,warm}`、`UNWAVERING={flee,raid}`、`STEADFACT={defend,envoy,fight,hide,migrate}`（`society/decisions.ts:39-41`）。
- **BuildingRole（7）**：`craft, dwelling, enclosure, fire, mine, shrine, store`（`content/buildings.ts:28`）。
- **SelectionKind（5）**：`animal, building, person, tribe, cell`（`simulation/commands.ts:39-46`）；**GrabbableKind（3）**：`animal, person, plant`（`simulation/hand/grab-target.ts:4`）。
- **SurfaceChannel（4）**：`Snow 0, Wetness 1, Scorch 2, Fire 3`；**GroundChannel（4）**：`Ground 0, Crop 1, Trodden 2, CropKind 3`（`world/terrain-data.ts:3-17`）。
- **IslandShapeKind（2）**：`round, square`（`world/island-shape.ts:6`）；**LayoutArchetype（6）**：`rim, spine, twin, crown, lowland, plateau`（`generation/island-layout.ts:13`）。
- **QualityLevel（3）**：`low, medium, high`（`rendering/render-quality.ts:1`）；**DepositKind（4）**：`copper, tin, iron, clay`（`content/deposits.ts:5-9`）。
- **CultivatedSpecies（6）**：`AppleTree 21, PearTree 22, PlumTree 23, Raspberry 24, Blueberry 25, Currant 26`（`content/cultivated-plants.ts:4-11`）。
- **开局群落参数**：`STARTING_TRIBES=3`、`STARTING_SPOTS` 13 个候选点、`HERDS_PER_SQUARE_KILOMETER=0.49`、`SMALL_GAME_GROUPS_PER_SQUARE_KILOMETER=0.74`（`simulation/simulation.ts:50-66`）。
- **术语**：`SurfaceFields`=每格软地表状态；`TerrainData`=地形基础层；`CellSet`=活跃格集合；`LandAreas`=40m 区域图；`Mirror`=主线程地形/植被/水镜像；`Fingerprint`=生成指纹；`Land changed`=生成器变化导致的存档地形不一致；`Grab`=抓起实体/植物；`Stroke`=持续笔刷；`Power`=神力；`WorldRules`=5 组 21 个可调参数（20 个乘数 + 1 个百分比）的规则。

## G. 未验证项

1. 未运行项目、未构建、未做性能基准；所有耗时/内存估算为 `[推断]`。
2. `fauna.ts`、`beast-instincts.ts`、`volcanoes.ts`、`tornadoes.ts`、`explosions.ts`、`black-holes.ts`、`terrain-editing.ts`、`water-contours.ts`、`cloud-deck.ts`、`models/*`、`audio/*`、`features/*` 多数只读了头部与接口（详见 `READING_LOG.md` 末尾）。
3. `society/hand`、`society/jobs/*` 单个任务实现、`rivalry` 子模块（`raid-phases/raid-job/peace/land-friction/territory/walls/strikes/defense-jobs` 等）未逐行核验，报告对其行为的描述主要来自 `work-planner/raid-campaigns/relations/rivalry-system` 的调用点与类型，属于 `[归纳]`。
4. `generation/` 的 `crossings/river-carving/springs/monuments/wetlands/deposits/relief/terrain-slopes` 未读，生成公式仅覆盖主控文件。
5. `content/plants.ts` 的 `PLANTING_RULES`（逐群系撒布规则）与 `grounds.ts` 后半地形属性未逐表抄录。
6. 测试与金种子值未核验；`tests/scenes.ts` 的具体场景 URL 未读。
7. 文档与代码版本差异：`docs/plan.md` 基于更早版本，其文件数/行数/“33 处 mirror 导入”等数字不能保证对应当前 0.15.0。
8. 音频版权：仅依据 `README.md:114-115` 的声明，未核对具体文件清单与许可证文件。
9. `WorldRules` 的 21 个参数字段在哪些系统里被逐项读取，只核验了 `fire`、`life`、`nature`、`storms`、`water` 的主要调用点（火、部落、动物增长、天气/闪电、地表干湿），未穷举全部引用（早期草稿曾误写为 16 个字段，已按 `content/world-rules.ts:4-60` 实测改为 21 个）。
10. `Building`/`Job`/`Animal` 的部分字段含义来自类型定义与调用点，未逐任务运行验证；`Job` 状态机各 `kind` 的边界条件（如 `hunt` 的围猎、`build` 的远征）未核验。
11. 存档的跨浏览器兼容性（structured clone 对 Map/Set/typed array 的实际行为）与 IndexedDB 配额只按代码与测试配置推断，未在真实浏览器复现；旧版 `legacyFingerprint` 的生成细节未读。
12. 音频文件与渲染着色器性能未实测；`cloud-deck.ts`（1637 行）等仅看了接口与常量，不构成性能判断依据。
